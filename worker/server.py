"""NDJSON IPC server for VieVoice Studio AI Sidecar."""

from __future__ import annotations

import io
import json
import logging
import os
import sys
import threading
import traceback
from pathlib import Path
from typing import Any

# Isolate stdout strictly for NDJSON protocol frames before importing third-party libs.
_PROTO_OUT = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", line_buffering=True)
sys.stdout = sys.stderr

os.environ.setdefault("PYTHONUTF8", "1")
os.environ.setdefault("HF_HUB_DISABLE_PROGRESS_BARS", "1")

logging.basicConfig(
    stream=sys.stderr,
    level=logging.INFO,
    format="[worker] %(asctime)s %(levelname)s: %(message)s",
)
logger = logging.getLogger("vievoice.server")

from .audio_stitcher import save_wav, stitch_audio  # noqa: E402
from .env_check import configure_espeak, configure_offline_cache  # noqa: E402
from .srt_timeline import assemble_srt_timeline  # noqa: E402
from .text_chunker import chunk_vietnamese_text  # noqa: E402
from .tts_engine import VieNeuEngine  # noqa: E402
from .voice_hub import (  # noqa: E402
    EDGE_REVIEW_CATALOG,
    SUPPORTED_MEDIA_EXTS,
    export_voice_pack,
    extract_segment_ffmpeg,
    import_voice_pack,
    pull_edge_voice_sample,
)

# Pre-configure environment and load heavy native C-extensions (torch/scipy) on main thread
# to avoid Windows DLL loader / OpenBLAS deadlock inside worker threads.
configure_offline_cache()
configure_espeak()
try:  # pragma: no cover
    import torch as _preload_torch  # noqa: F401
    import scipy.linalg as _preload_scipy_linalg  # noqa: F401
except Exception:
    pass

_emit_lock = threading.Lock()


def emit(event: dict[str, Any]) -> None:
    """Write a single NDJSON event line to the isolated protocol stdout."""
    line = json.dumps(event, ensure_ascii=False)
    with _emit_lock:
        _PROTO_OUT.write(line + "\n")
        _PROTO_OUT.flush()


class SidecarController:
    """Handles lifecycle, synthesis jobs, cancellation, and device switching."""

    def __init__(self) -> None:
        self.engine: VieNeuEngine | None = None
        self.engine_lock = threading.Lock()
        self.cancel_event = threading.Event()
        self.shutdown_event = threading.Event()
        self.active_thread: threading.Thread | None = None

    def handle_command(self, cmd: dict[str, Any]) -> None:
        cmd_type = str(cmd.get("type", "")).strip().lower()
        if cmd_type == "init":
            self._start_init(str(cmd.get("device", "auto")))
        elif cmd_type == "switch_device":
            self._start_switch(str(cmd.get("device", "auto")))
        elif cmd_type == "synthesize":
            self._start_synthesize(cmd)
        elif cmd_type == "synthesize_srt":
            self._start_synthesize_srt(cmd)
        elif cmd_type == "preview_voice":
            self._start_preview(cmd)
        elif cmd_type == "enroll_voice":
            self._start_enroll_voice(cmd)
        elif cmd_type == "pull_edge_voice":
            self._start_pull_edge_voice(cmd)
        elif cmd_type == "batch_import_folder":
            self._start_batch_import_folder(cmd)
        elif cmd_type == "import_voice_pack":
            self._start_import_voice_pack(cmd)
        elif cmd_type == "export_voice_pack":
            self._start_export_voice_pack(cmd)
        elif cmd_type == "delete_custom_voice":
            self._start_delete_custom_voice(cmd)
        elif cmd_type == "cancel":
            self.cancel_event.set()
        elif cmd_type == "shutdown":
            self.cancel_event.set()
            self.shutdown_event.set()
        else:
            emit({"type": "error", "job_id": cmd.get("job_id"), "message": f"Unknown command: {cmd_type}"})

    def _start_init(self, device: str) -> None:
        def _run() -> None:
            try:
                emit({"type": "status", "message": "Đang nạp mô hình VieNeu-TTS v3 Turbo vào GPU/RAM..."})
                with self.engine_lock:
                    if self.engine is not None:
                        self.engine.close()
                    self.engine = VieNeuEngine(device=device)
                    logger.info("VieNeuEngine initialized on device=%s", self.engine.active_device)
                    hw = self.engine.hardware
                    voices = self.engine.list_preset_voices()
                    emit(
                        {
                            "type": "ready",
                            "device": self.engine.active_device,
                            "backend": self.engine.active_backend,
                            "torch_cuda": bool(hw.get("torch_cuda", False)),
                            "gpu_name": hw.get("gpu_name"),
                            "vram_mb": hw.get("vram_mb"),
                            "preset_voices": voices,
                            "sample_rate": self.engine.sample_rate,
                        }
                    )
                    logger.info("Emitted ready event (%d preset voices)", len(voices))
            except Exception as exc:
                logger.error("Engine init error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": None, "message": f"Lỗi khởi tạo AI: {exc}"})

        threading.Thread(target=_run, daemon=True).start()

    def _start_switch(self, device: str) -> None:
        self.cancel_event.set()
        if self.active_thread and self.active_thread.is_alive():
            self.active_thread.join(timeout=5.0)
        self._start_init(device)

    def _start_synthesize(self, cmd: dict[str, Any]) -> None:
        if self.active_thread and self.active_thread.is_alive():
            emit(
                {
                    "type": "error",
                    "job_id": cmd.get("job_id"),
                    "message": "Đang có tiến trình tạo giọng nói khác chạy.",
                }
            )
            return

        self.cancel_event.clear()

        def _run() -> None:
            job_id = str(cmd.get("job_id", ""))
            try:
                text = str(cmd.get("text", "")).strip()
                if not text:
                    emit({"type": "error", "job_id": job_id, "message": "Văn bản trống."})
                    return

                chunks = chunk_vietnamese_text(text)
                if not chunks:
                    emit({"type": "error", "job_id": job_id, "message": "Không có nội dung hợp lệ để đọc."})
                    return

                with self.engine_lock:
                    if self.engine is None:
                        emit({"type": "error", "job_id": job_id, "message": "Mô hình AI chưa sẵn sàng."})
                        return

                    voice_mode = str(cmd.get("voice_mode", "preset"))
                    voice_id = cmd.get("voice_id")
                    ref_audio = cmd.get("ref_audio")
                    ref_text = cmd.get("ref_text")
                    sentence_pause_ms = int(cmd.get("sentence_pause_ms", 250))
                    paragraph_pause_ms = int(cmd.get("paragraph_pause_ms", 550))
                    output_wav = Path(str(cmd.get("output_wav", "output.wav")))

                    audio_parts = []
                    para_flags = []
                    total = len(chunks)
                    sr = self.engine.sample_rate

                    for idx, chunk in enumerate(chunks, start=1):
                        if self.cancel_event.is_set() or self.shutdown_event.is_set():
                            emit({"type": "cancelled", "job_id": job_id})
                            return

                        preview = chunk.text[:60] + ("..." if len(chunk.text) > 60 else "")
                        emit(
                            {
                                "type": "progress",
                                "job_id": job_id,
                                "current": idx,
                                "total": total,
                                "preview": preview,
                            }
                        )

                        wav_chunk, chunk_sr = self.engine.synthesize_chunk(
                            text=chunk.text,
                            voice_mode=voice_mode,
                            voice_id=voice_id,
                            ref_audio=ref_audio,
                            ref_text=ref_text,
                        )
                        sr = chunk_sr
                        audio_parts.append(wav_chunk)
                        para_flags.append(chunk.is_paragraph_end)

                    if self.cancel_event.is_set() or self.shutdown_event.is_set():
                        emit({"type": "cancelled", "job_id": job_id})
                        return

                    stitched = stitch_audio(
                        audio_parts,
                        sample_rate=sr,
                        is_paragraph_end=para_flags,
                        sentence_pause_ms=sentence_pause_ms,
                        paragraph_pause_ms=paragraph_pause_ms,
                    )
                    save_wav(stitched, sr, output_wav)
                    duration_sec = float(stitched.size / sr) if sr > 0 else 0.0

                    emit(
                        {
                            "type": "done",
                            "job_id": job_id,
                            "wav_path": str(output_wav),
                            "duration_sec": round(duration_sec, 3),
                            "sample_rate": sr,
                            "chunks_count": total,
                        }
                    )
            except Exception as exc:
                logger.error("Synthesis error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": job_id, "message": f"Lỗi tạo giọng nói: {exc}"})

        self.active_thread = threading.Thread(target=_run, daemon=True)
        self.active_thread.start()

    def _start_synthesize_srt(self, cmd: dict[str, Any]) -> None:
        if self.active_thread and self.active_thread.is_alive():
            emit(
                {
                    "type": "error",
                    "job_id": cmd.get("job_id"),
                    "message": "Đang có tiến trình tạo giọng nói khác chạy.",
                }
            )
            return

        self.cancel_event.clear()

        def _fmt_ms(ms: int) -> str:
            s = max(0, ms) // 1000
            return f"{s // 60:02d}:{s % 60:02d}"

        def _run() -> None:
            job_id = str(cmd.get("job_id", ""))
            try:
                cues = cmd.get("cues") or []
                if not cues:
                    emit({"type": "error", "job_id": job_id, "message": "Danh sách phụ đề trống."})
                    return

                with self.engine_lock:
                    if self.engine is None:
                        emit({"type": "error", "job_id": job_id, "message": "Mô hình AI chưa sẵn sàng."})
                        return

                    voice_mode = str(cmd.get("voice_mode", "preset"))
                    voice_id = cmd.get("voice_id")
                    ref_audio = cmd.get("ref_audio")
                    ref_text = cmd.get("ref_text")
                    base_speed = float(cmd.get("base_speed", 1.0))
                    pitch_semitones = float(cmd.get("pitch_semitones", 0.0))
                    max_auto_speed = float(cmd.get("max_auto_speed", 1.5))
                    output_wav = Path(str(cmd.get("output_wav", "srt_output.wav")))

                    cue_audios = []
                    sr = self.engine.sample_rate
                    total = len(cues)

                    for i, cue in enumerate(cues, start=1):
                        if self.cancel_event.is_set() or self.shutdown_event.is_set():
                            emit({"type": "cancelled", "job_id": job_id})
                            return

                        cue_text = str(cue.get("text", "")).strip()
                        start_ms = int(cue.get("start_ms", 0))
                        preview_txt = cue_text[:50] + ("..." if len(cue_text) > 50 else "")
                        emit(
                            {
                                "type": "progress",
                                "job_id": job_id,
                                "current": i,
                                "total": total,
                                "preview": f"[{_fmt_ms(start_ms)}] {preview_txt}",
                            }
                        )

                        if not cue_text:
                            import numpy as np

                            cue_audios.append(np.zeros(0, dtype=np.float32))
                            continue

                        if len(cue_text) > 260:
                            sub_chunks = chunk_vietnamese_text(cue_text, target_chars=200, max_chars=260)
                            sub_wavs = []
                            for sc in sub_chunks:
                                if self.cancel_event.is_set() or self.shutdown_event.is_set():
                                    emit({"type": "cancelled", "job_id": job_id})
                                    return
                                w, sr = self.engine.synthesize_chunk(
                                    text=sc.text,
                                    voice_mode=voice_mode,
                                    voice_id=voice_id,
                                    ref_audio=ref_audio,
                                    ref_text=ref_text,
                                )
                                sub_wavs.append(w)
                            cue_wav = stitch_audio(
                                sub_wavs,
                                sample_rate=sr,
                                sentence_pause_ms=100,
                                paragraph_pause_ms=150,
                            )
                        else:
                            cue_wav, sr = self.engine.synthesize_chunk(
                                text=cue_text,
                                voice_mode=voice_mode,
                                voice_id=voice_id,
                                ref_audio=ref_audio,
                                ref_text=ref_text,
                            )

                        cue_audios.append(cue_wav)

                    if self.cancel_event.is_set() or self.shutdown_event.is_set():
                        emit({"type": "cancelled", "job_id": job_id})
                        return

                    master, cue_reports = assemble_srt_timeline(
                        cue_audios=cue_audios,
                        cues=cues,
                        sample_rate=sr,
                        base_speed=base_speed,
                        pitch_semitones=pitch_semitones,
                        max_auto_speed=max_auto_speed,
                    )
                    save_wav(master, sr, output_wav)
                    duration_sec = float(master.size / sr) if sr > 0 else 0.0

                    emit(
                        {
                            "type": "srt_done",
                            "job_id": job_id,
                            "wav_path": str(output_wav),
                            "duration_sec": round(duration_sec, 3),
                            "sample_rate": sr,
                            "cue_reports": cue_reports,
                        }
                    )
            except Exception as exc:
                logger.error("SRT synthesis error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": job_id, "message": f"Lỗi tạo giọng SRT: {exc}"})

        self.active_thread = threading.Thread(target=_run, daemon=True)
        self.active_thread.start()

    def _start_preview(self, cmd: dict[str, Any]) -> None:
        if self.active_thread and self.active_thread.is_alive():
            emit(
                {
                    "type": "error",
                    "job_id": None,
                    "message": "Đang bận tạo giọng nói, vui lòng chờ giây lát.",
                }
            )
            return

        def _run() -> None:
            try:
                voice_id = str(cmd.get("voice_id", "")).strip()
                text = str(cmd.get("text", "")).strip()
                output_wav = Path(str(cmd.get("output_wav", "preview.wav")))
                if not voice_id or not text:
                    emit({"type": "error", "job_id": None, "message": "Thiếu thông tin giọng nghe thử."})
                    return

                with self.engine_lock:
                    if self.engine is None:
                        emit({"type": "error", "job_id": None, "message": "Mô hình AI chưa sẵn sàng."})
                        return
                    wav_chunk, sr = self.engine.synthesize_chunk(
                        text=text,
                        voice_mode="preset",
                        voice_id=voice_id,
                    )
                    stitched = stitch_audio([wav_chunk], sample_rate=sr)
                    save_wav(stitched, sr, output_wav)
                    emit(
                        {
                            "type": "preview_ready",
                            "voice_id": voice_id,
                            "wav_path": str(output_wav),
                        }
                    )
            except Exception as exc:
                logger.error("Preview error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": None, "message": f"Lỗi nghe thử giọng: {exc}"})

        self.active_thread = threading.Thread(target=_run, daemon=True)
        self.active_thread.start()

    def _start_enroll_voice(self, cmd: dict[str, Any]) -> None:
        if self.active_thread and self.active_thread.is_alive():
            emit({"type": "error", "job_id": None, "message": "Đang bận xử lý tác vụ khác."})
            return

        def _run() -> None:
            try:
                voice_id = str(cmd.get("voice_id", "")).strip()
                name = str(cmd.get("name", "")).strip() or voice_id
                wav_path = str(cmd.get("wav_path", "")).strip()
                style_tag = str(cmd.get("style_tag", "Review phim")).strip() or "Review phim"
                source = str(cmd.get("source", "audio")).strip() or "audio"
                duration_sec = float(cmd.get("duration_sec", 0.0))

                with self.engine_lock:
                    if self.engine is None:
                        emit({"type": "error", "job_id": None, "message": "Mô hình AI chưa sẵn sàng."})
                        return
                    info = self.engine.enroll_custom_voice(
                        voice_id=voice_id,
                        name=name,
                        wav_path=wav_path,
                        style_tag=style_tag,
                        source_label=source,
                        duration_sec=duration_sec,
                    )
                    emit({"type": "voice_enrolled", "voice": info})
            except Exception as exc:
                logger.error("Enroll voice error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": None, "message": f"Lỗi nạp vector giọng: {exc}"})

        self.active_thread = threading.Thread(target=_run, daemon=True)
        self.active_thread.start()

    def _start_pull_edge_voice(self, cmd: dict[str, Any]) -> None:
        if self.active_thread and self.active_thread.is_alive():
            emit({"type": "error", "job_id": None, "message": "Đang bận xử lý tác vụ khác."})
            return

        def _run() -> None:
            try:
                template_id = str(cmd.get("template_id", "")).strip()
                output_wav = str(cmd.get("output_wav", "")).strip()
                source_label = "edge_offline"
                try:
                    tpl, dur = pull_edge_voice_sample(template_id, output_wav)
                except Exception as edge_exc:
                    if template_id not in EDGE_REVIEW_CATALOG:
                        raise edge_exc
                    logger.warning("Edge pull failed (%s); synthesizing local shaped review voice.", edge_exc)
                    tpl = EDGE_REVIEW_CATALOG[template_id]
                    source_label = "local_shaped"
                    with self.engine_lock:
                        if self.engine is None:
                            raise RuntimeError("Mô hình AI chưa sẵn sàng.")
                        raw_wav, sr = self.engine.synthesize_chunk(
                            text=str(tpl["sample_text"]),
                            voice_mode="preset",
                            voice_id=str(tpl.get("fallback_preset") or "Thiện Minh"),
                        )
                    from .srt_timeline import time_stretch_ffmpeg

                    shaped = time_stretch_ffmpeg(
                        raw_wav,
                        sample_rate=sr,
                        tempo=float(tpl.get("tempo", 1.0)),
                        pitch_semitones=float(tpl.get("pitch_semitones", 0.0)),
                    )
                    save_wav(shaped, sr, output_wav)
                    dur = round(float(shaped.size / sr), 2) if sr > 0 else 0.0

                with self.engine_lock:
                    if self.engine is None:
                        emit({"type": "error", "job_id": None, "message": "Mô hình AI chưa sẵn sàng."})
                        return
                    gender = str(
                        tpl.get("gender") or ("Nữ" if template_id.startswith("review_nu") else "Nam")
                    )
                    desc = f"{tpl['name']} — {gender} · Bắc · {tpl['style_tag']}"
                    info = self.engine.enroll_custom_voice(
                        voice_id=template_id,
                        name=str(tpl["name"]),
                        wav_path=output_wav,
                        style_tag=str(tpl["style_tag"]),
                        source_label=source_label,
                        duration_sec=dur,
                        builtin_preset=True,
                        description=desc,
                        gender=gender,
                    )
                    emit({"type": "voice_enrolled", "voice": info})
            except Exception as exc:
                logger.error("Pull Edge voice error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": None, "message": f"Lỗi kéo giọng về Offline: {exc}"})

        self.active_thread = threading.Thread(target=_run, daemon=True)
        self.active_thread.start()

    def _start_batch_import_folder(self, cmd: dict[str, Any]) -> None:
        if self.active_thread and self.active_thread.is_alive():
            emit({"type": "error", "job_id": None, "message": "Đang bận xử lý tác vụ khác."})
            return

        def _run() -> None:
            try:
                folder = Path(str(cmd.get("folder_path", "")))
                voices_dir = Path(str(cmd.get("voices_dir", "data/voices")))
                style_tag = str(cmd.get("style_tag", "Review phim")).strip() or "Review phim"
                if not folder.is_dir():
                    emit({"type": "error", "job_id": None, "message": "Thư mục không tồn tại."})
                    return

                media_files = sorted(
                    p for p in folder.iterdir()
                    if p.is_file() and p.suffix.lower() in SUPPORTED_MEDIA_EXTS
                )
                if not media_files:
                    emit(
                        {
                            "type": "error",
                            "job_id": None,
                            "message": "Không tìm thấy file video/audio (.mp4, .mp3, .wav, .m4a...) trong thư mục.",
                        }
                    )
                    return

                enrolled_list = []
                total = len(media_files)
                with self.engine_lock:
                    if self.engine is None:
                        emit({"type": "error", "job_id": None, "message": "Mô hình AI chưa sẵn sàng."})
                        return
                    for idx, src_file in enumerate(media_files, start=1):
                        emit(
                            {
                                "type": "progress",
                                "job_id": "batch_import",
                                "current": idx,
                                "total": total,
                                "preview": f"Đang tách & nạp giọng: {src_file.name}",
                            }
                        )
                        slug = "".join(c if c.isalnum() else "_" for c in src_file.stem).strip("_") or f"voice_{idx}"
                        vid = f"batch_{slug}_{idx}"
                        dst_wav = voices_dir / f"{vid}.wav"
                        dur = extract_segment_ffmpeg(src_file, dst_wav, auto_best=True)
                        src_type = "video" if src_file.suffix.lower() in {".mp4", ".mov", ".mkv", ".webm", ".avi"} else "audio"
                        info = self.engine.enroll_custom_voice(
                            voice_id=vid,
                            name=src_file.stem,
                            wav_path=str(dst_wav),
                            style_tag=style_tag,
                            source_label=src_type,
                            duration_sec=dur,
                        )
                        enrolled_list.append(info)

                emit({"type": "batch_voices_imported", "voices": enrolled_list})
            except Exception as exc:
                logger.error("Batch import error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": None, "message": f"Lỗi nhập thư mục giọng: {exc}"})

        self.active_thread = threading.Thread(target=_run, daemon=True)
        self.active_thread.start()

    def _start_import_voice_pack(self, cmd: dict[str, Any]) -> None:
        def _run() -> None:
            try:
                pack_path = str(cmd.get("pack_path", "")).strip()
                imported = import_voice_pack(pack_path)
                with self.engine_lock:
                    if self.engine is not None:
                        self.engine.load_custom_embeddings()
                emit({"type": "batch_voices_imported", "voices": imported})
            except Exception as exc:
                logger.error("Import voice pack error:\n%s", traceback.format_exc())
                emit({"type": "error", "job_id": None, "message": f"Lỗi nhập gói giọng .json: {exc}"})

        threading.Thread(target=_run, daemon=True).start()

    def _start_export_voice_pack(self, cmd: dict[str, Any]) -> None:
        def _run() -> None:
            try:
                out_path = str(cmd.get("output_path", "")).strip()
                count = export_voice_pack(out_path)
                emit({"type": "pack_exported", "output_path": out_path, "count": count})
            except Exception as exc:
                emit({"type": "error", "job_id": None, "message": f"Lỗi xuất gói giọng: {exc}"})

        threading.Thread(target=_run, daemon=True).start()

    def _start_delete_custom_voice(self, cmd: dict[str, Any]) -> None:
        def _run() -> None:
            try:
                voice_id = str(cmd.get("voice_id", "")).strip()
                with self.engine_lock:
                    if self.engine is not None and voice_id:
                        self.engine.delete_custom_voice(voice_id)
            except Exception as exc:
                logger.warning("Delete custom voice warning: %s", exc)

        threading.Thread(target=_run, daemon=True).start()

    def close(self) -> None:
        self.cancel_event.set()
        self.shutdown_event.set()
        if self.active_thread and self.active_thread.is_alive():
            self.active_thread.join(timeout=3.0)
        with self.engine_lock:
            if self.engine is not None:
                self.engine.close()
                self.engine = None


def main() -> int:
    controller = SidecarController()

    try:
        while not controller.shutdown_event.is_set():
            raw_bytes = sys.stdin.buffer.readline()
            if not raw_bytes:
                break
            line = raw_bytes.decode("utf-8", errors="replace").strip()
            if not line:
                continue
            try:
                cmd = json.loads(line)
                if isinstance(cmd, dict):
                    controller.handle_command(cmd)
            except json.JSONDecodeError as exc:
                emit({"type": "error", "job_id": None, "message": f"Invalid JSON command: {exc}"})
    finally:
        controller.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
