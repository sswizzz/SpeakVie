"""Multi-source offline Voice Hub: video/audio segment extraction, Edge sample pull, and JSON voice packs."""

from __future__ import annotations

import asyncio
import json
import shutil
import subprocess
import tempfile
from pathlib import Path
from typing import Any

import numpy as np
import soundfile as sf

from .srt_timeline import time_stretch_ffmpeg

SUPPORTED_MEDIA_EXTS = {
    ".mp4",
    ".mov",
    ".mkv",
    ".webm",
    ".avi",
    ".wav",
    ".mp3",
    ".m4a",
    ".ogg",
    ".flac",
}

DEFAULT_CUSTOM_VOICES_PATH = (
    Path(__file__).resolve().parent.parent / "data" / "voices" / "custom_voices_v3.json"
)

EDGE_REVIEW_CATALOG: dict[str, dict[str, Any]] = {
    "review_nu_hoat_ngon": {
        "name": "Nữ Review Hoạt Ngôn",
        "gender": "Nữ",
        "voice": "vi-VN-HoaiMyNeural",
        "fallback_preset": "Trúc Ly",
        "tempo": 1.10,
        "pitch_semitones": 0.4,
        "style_tag": "Review phim",
        "sample_text": "Chào mừng các bạn quay lại kênh review phim với một siêu phẩm cực kỳ gay cấn.",
    },
    "review_nu_ke_chuyen": {
        "name": "Nữ Kể Chuyện Phim",
        "gender": "Nữ",
        "voice": "vi-VN-HoaiMyNeural",
        "fallback_preset": "Ngọc Huyền",
        "tempo": 0.96,
        "pitch_semitones": -0.7,
        "style_tag": "Kể chuyện",
        "sample_text": "Đêm hôm ấy, dưới ánh đèn vàng nơi góc phố cũ, cô gái trẻ lặng lẽ mở cuốn nhật ký.",
    },
    "review_nam_tin_tuc": {
        "name": "Nam Review Tin Tức",
        "gender": "Nam",
        "voice": "vi-VN-NamMinhNeural",
        "fallback_preset": "Hải Đăng",
        "tempo": 1.04,
        "pitch_semitones": 0.0,
        "style_tag": "Review phim",
        "sample_text": "Bộ phim mở đầu với nhịp điệu dồn dập khi nhân vật chính phát hiện ra bí mật lớn.",
    },
    "review_nam_tram": {
        "name": "Nam Trầm Review Phim",
        "gender": "Nam",
        "voice": "vi-VN-NamMinhNeural",
        "fallback_preset": "Thiện Minh",
        "tempo": 0.98,
        "pitch_semitones": -1.5,
        "style_tag": "Review phim",
        "sample_text": "Không ai ngờ rằng đằng sau vẻ ngoài điềm tĩnh đó lại là một kế hoạch trả thù.",
    },
    "review_nam_kich_tinh": {
        "name": "Nam Lồng Tiếng Kịch Tính",
        "gender": "Nam",
        "voice": "vi-VN-NamMinhNeural",
        "fallback_preset": "Adam bựa",
        "tempo": 1.08,
        "pitch_semitones": -0.3,
        "style_tag": "Lồng tiếng",
        "sample_text": "Chỉ còn đúng ba mươi giây nữa trước khi cánh cửa hầm đóng sập lại ngay trước mắt.",
    },
}


def load_custom_voices_json(path: Path = DEFAULT_CUSTOM_VOICES_PATH) -> dict[str, dict[str, Any]]:
    """Load saved custom voice embeddings from JSON."""
    if not path.is_file():
        return {}
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        presets = data.get("presets", {})
        return presets if isinstance(presets, dict) else {}
    except Exception:
        return {}


def save_custom_voices_json(
    presets: dict[str, dict[str, Any]],
    path: Path = DEFAULT_CUSTOM_VOICES_PATH,
) -> Path:
    """Persist custom voice embeddings in VieNeu v3 Turbo compatible JSON format."""
    path.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "meta": {
            "note": "VieVoice Studio custom offline voice embeddings (VieNeu-TTS v3 Turbo)",
        },
        "presets": presets,
    }
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")
    return path


def _select_best_speech_window(
    audio: np.ndarray,
    sample_rate: int,
    target_sec: float = 7.0,
) -> np.ndarray:
    """Pick the highest-energy contiguous speech window (~7s) from a longer clip."""
    target_samples = int(round(target_sec * sample_rate))
    if audio.size <= target_samples or target_samples <= 0:
        return audio

    win = max(1, int(0.1 * sample_rate))  # 100ms RMS blocks
    n_blocks = audio.size // win
    if n_blocks <= 1:
        return audio[:target_samples]

    blocks = audio[: n_blocks * win].reshape(n_blocks, win)
    energies = np.mean(np.square(blocks), axis=1)
    # Ignore clipping bursts and prefer steady speech blocks
    speech_blocks = max(1, target_samples // win)
    if n_blocks <= speech_blocks:
        return audio[:target_samples]

    kernel = np.ones(speech_blocks, dtype=np.float32)
    window_scores = np.convolve(energies, kernel, mode="valid")
    best_block = int(np.argmax(window_scores))
    start_sample = best_block * win
    end_sample = min(audio.size, start_sample + target_samples)
    return np.ascontiguousarray(audio[start_sample:end_sample], dtype=np.float32)


def extract_segment_ffmpeg(
    src_path: str | Path,
    dst_wav: str | Path,
    start_sec: float | None = None,
    end_sec: float | None = None,
    auto_best: bool = False,
) -> float:
    """Extract clean 24kHz mono PCM_16 WAV from video/audio and return duration in seconds."""
    src = Path(src_path)
    dst = Path(dst_wav)
    if not src.is_file():
        raise FileNotFoundError(f"Không tìm thấy file nguồn: {src}")
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise RuntimeError("Không tìm thấy FFmpeg trong PATH để tách/cắt âm thanh.")

    dst.parent.mkdir(parents=True, exist_ok=True)
    cmd = [ffmpeg, "-y", "-hide_banner", "-loglevel", "error"]
    if start_sec is not None and start_sec > 0.0:
        cmd.extend(["-ss", f"{start_sec:.3f}"])
    if end_sec is not None and end_sec > 0.0:
        if start_sec is None or end_sec > start_sec:
            cmd.extend(["-to", f"{end_sec:.3f}"])
    cmd.extend(["-i", str(src), "-vn", "-ac", "1", "-ar", "24000", "-c:a", "pcm_s16le", str(dst)])

    creationflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    proc = subprocess.run(cmd, capture_output=True, text=True, creationflags=creationflags)
    if proc.returncode != 0 or not dst.is_file():
        raise RuntimeError(f"FFmpeg tách âm thanh thất bại: {proc.stderr.strip()}")

    data, sr = sf.read(str(dst), dtype="float32")
    if data.ndim > 1:
        data = np.mean(data, axis=-1, dtype=np.float32)
    dur_sec = float(data.size / sr) if sr > 0 else 0.0

    if auto_best and dur_sec > 9.0:
        best = _select_best_speech_window(data, sr, target_sec=7.0)
        sf.write(str(dst), best, sr, subtype="PCM_16")
        dur_sec = float(best.size / sr)

    return round(dur_sec, 2)


async def _generate_edge_mp3(text: str, voice: str, out_mp3: Path) -> None:
    import edge_tts

    communicate = edge_tts.Communicate(text=text, voice=voice)
    await communicate.save(str(out_mp3))


def pull_edge_voice_sample(template_id: str, dst_wav: str | Path) -> tuple[dict[str, Any], float]:
    """Generate a Vietnamese reference WAV from an Edge Neural voice preset and apply local FFmpeg timbre shaping."""
    if template_id not in EDGE_REVIEW_CATALOG:
        raise ValueError(f"Không tìm thấy mẫu giọng: {template_id}")

    tpl = EDGE_REVIEW_CATALOG[template_id]
    dst = Path(dst_wav)
    dst.parent.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="vievoice_edge_") as tmpdir:
        tmp_mp3 = Path(tmpdir) / f"{template_id}.mp3"
        last_exc: Exception | None = None
        for _attempt in range(2):
            try:
                asyncio.run(
                    _generate_edge_mp3(
                        text=str(tpl["sample_text"]),
                        voice=str(tpl["voice"]),
                        out_mp3=tmp_mp3,
                    )
                )
                last_exc = None
                break
            except Exception as exc:
                last_exc = exc
        if last_exc is not None:
            raise RuntimeError(
                f"Không tải được mẫu giọng từ Edge Neural (cần Internet lần đầu để kéo về offline): {last_exc}"
            ) from last_exc

        dur = extract_segment_ffmpeg(tmp_mp3, dst, auto_best=False)

    tempo = float(tpl.get("tempo", 1.0))
    pitch_st = float(tpl.get("pitch_semitones", 0.0))
    if abs(tempo - 1.0) >= 0.02 or abs(pitch_st) >= 0.05:
        data, sr = sf.read(str(dst), dtype="float32")
        shaped = time_stretch_ffmpeg(data, sample_rate=sr, tempo=tempo, pitch_semitones=pitch_st)
        sf.write(str(dst), shaped, sr, subtype="PCM_16")
        dur = round(float(shaped.size / sr), 2) if sr > 0 else dur

    return tpl, dur


def import_voice_pack(
    pack_path: str | Path,
    custom_path: Path = DEFAULT_CUSTOM_VOICES_PATH,
) -> list[dict[str, Any]]:
    """Import a VieNeu-compatible JSON voice pack into custom_voices_v3.json."""
    src = Path(pack_path)
    if not src.is_file():
        raise FileNotFoundError(f"Không tìm thấy gói giọng: {src}")

    raw = json.loads(src.read_text(encoding="utf-8"))
    incoming = raw.get("presets", raw) if isinstance(raw, dict) else {}
    if not isinstance(incoming, dict) or not incoming:
        raise ValueError("File gói giọng .json không hợp lệ hoặc không có giọng nào.")

    existing = load_custom_voices_json(custom_path)
    imported_meta: list[dict[str, Any]] = []

    for key, val in incoming.items():
        if not isinstance(val, dict) or val.get("speaker_emb") is None:
            continue
        vid = str(key).strip()
        if not vid:
            continue
        name = str(val.get("name") or vid)
        style_tag = str(val.get("style_tag") or val.get("style") or "Review phim")
        source = str(val.get("source") or "pack")
        existing[vid] = {
            "name": name,
            "description": str(val.get("description") or f"{name} • {style_tag}"),
            "gender": str(val.get("gender") or ""),
            "style": style_tag,
            "style_tag": style_tag,
            "source": source,
            "wav_path": str(val.get("wav_path") or ""),
            "duration_sec": float(val.get("duration_sec") or 6.0),
            "speaker_emb": val["speaker_emb"],
            "codes": val.get("codes"),
        }
        imported_meta.append(
            {
                "id": vid,
                "name": name,
                "wav_path": existing[vid]["wav_path"],
                "duration_sec": existing[vid]["duration_sec"],
                "style_tag": style_tag,
                "source": source,
            }
        )

    if not imported_meta:
        raise ValueError("Không tìm thấy vector giọng hợp lệ trong file .json.")

    save_custom_voices_json(existing, custom_path)
    return imported_meta


def export_voice_pack(
    out_path: str | Path,
    custom_path: Path = DEFAULT_CUSTOM_VOICES_PATH,
) -> int:
    """Export user custom offline voices (excluding builtin presets) into a shareable VieNeu JSON voice pack."""
    presets = load_custom_voices_json(custom_path)
    user_presets = {
        vid: val
        for vid, val in presets.items()
        if isinstance(val, dict) and not val.get("builtin_preset")
    }
    if not user_presets:
        raise ValueError("Chưa có giọng cá nhân nào để xuất gói .json.")
    dst = Path(out_path)
    save_custom_voices_json(user_presets, dst)
    return len(user_presets)
