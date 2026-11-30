"""VieNeu-TTS engine adapter with automatic GPU CUDA / CPU ONNX fallback."""

from __future__ import annotations

import gc
import inspect
import logging
from pathlib import Path
from typing import Any

import numpy as np

from .env_check import configure_espeak, configure_offline_cache, detect_hardware
from .voice_hub import DEFAULT_CUSTOM_VOICES_PATH, load_custom_voices_json, save_custom_voices_json

logger = logging.getLogger("vievoice.engine")


def is_northern_preset_label(label: str) -> bool:
    """Return True only when a VieNeu preset label belongs to Northern (Bắc) region."""
    clean = label.strip().lstrip("⭐").strip()
    if " — " in clean:
        _, meta = clean.split(" — ", 1)
        parts = [p.strip().lower() for p in meta.split("·")]
        if len(parts) >= 2:
            return "bắc" in parts[1]
    return "· bắc" in clean.lower()


class VieNeuEngine:
    """Thread-safe wrapper around VieNeu-TTS v3 Turbo supporting presets & voice cloning."""

    def __init__(self, device: str = "auto") -> None:
        self.offline_mode = configure_offline_cache()
        self.espeak_dll = configure_espeak()
        self.hardware = detect_hardware()

        requested = (device or "auto").strip().lower()
        if requested not in {"auto", "cuda", "cpu"}:
            requested = "auto"

        if requested == "auto":
            target_device = "cuda" if self.hardware.get("torch_cuda") else "cpu"
        else:
            target_device = requested

        from vieneu import Vieneu

        self.tts: Any = None
        self.active_device: str = "cpu"
        self.active_backend: str = "onnx"

        if target_device == "cuda" and self.hardware.get("torch_cuda"):
            try:
                self.tts = Vieneu(mode="v3turbo", device="cuda", backend="auto")
                self.active_device = "cuda"
                self.active_backend = getattr(self.tts, "backend", "pytorch")
            except Exception as exc:
                logger.warning("CUDA initialization failed (%s); falling back to CPU ONNX.", exc)
                self._cleanup_cuda()
                self.tts = Vieneu(mode="v3turbo", device="cpu", backend="onnx")
                self.active_device = "cpu"
                self.active_backend = getattr(self.tts, "backend", "onnx")
        else:
            if target_device == "cuda":
                logger.info("PyTorch CUDA not installed; running CPU ONNX backend.")
            self.tts = Vieneu(mode="v3turbo", device="cpu", backend="onnx")
            self.active_device = "cpu"
            self.active_backend = getattr(self.tts, "backend", "onnx")

        self.sample_rate: int = int(getattr(self.tts, "sample_rate", 48_000))
        self._infer_params = set(inspect.signature(self.tts.infer).parameters.keys())
        self._builtin_voice_ids: set[str] = {
            str(item[1]) if isinstance(item, (tuple, list)) and len(item) >= 2 else str(item)
            for item in self.tts.list_preset_voices()
        }
        self.load_custom_embeddings()

    def load_custom_embeddings(self) -> int:
        """Load persisted custom offline voices into self.tts._preset_voices."""
        presets = load_custom_voices_json(DEFAULT_CUSTOM_VOICES_PATH)
        loaded = 0
        for vid, v in presets.items():
            emb = v.get("speaker_emb")
            if emb is None:
                continue
            codes = v.get("codes")
            self.tts._preset_voices[vid] = {
                "description": str(v.get("description") or v.get("name") or vid),
                "gender": str(v.get("gender") or ""),
                "style": str(v.get("style_tag") or v.get("style") or "Review phim"),
                "speaker_emb": np.asarray(emb, dtype=np.float32),
                "codes": None if codes is None else np.asarray(codes, dtype=np.int64),
            }
            loaded += 1
        return loaded

    def enroll_custom_voice(
        self,
        voice_id: str,
        name: str,
        wav_path: str,
        style_tag: str = "Review phim",
        source_label: str = "audio",
        duration_sec: float = 0.0,
        builtin_preset: bool = False,
        description: str | None = None,
        gender: str = "",
    ) -> dict[str, Any]:
        """Extract & persist speaker_emb + codes so the voice runs 100% offline at preset speed."""
        desc = description or f"{name} • {style_tag}"
        self.tts.add_voice(
            voice_id,
            wav_path,
            denoise=True,
            use_ref_codes=True,
            description=desc,
            style=style_tag,
            save=False,
        )
        entry = self.tts._preset_voices[voice_id]
        emb = entry.get("speaker_emb")
        codes = entry.get("codes")

        presets = load_custom_voices_json(DEFAULT_CUSTOM_VOICES_PATH)
        presets[voice_id] = {
            "name": name,
            "description": desc,
            "gender": gender,
            "style": style_tag,
            "style_tag": style_tag,
            "source": source_label,
            "wav_path": str(wav_path),
            "duration_sec": round(float(duration_sec), 2),
            "builtin_preset": bool(builtin_preset),
            "speaker_emb": [round(float(x), 6) for x in np.asarray(emb).reshape(-1)]
            if emb is not None
            else None,
            "codes": np.asarray(codes, dtype=int).tolist() if codes is not None else None,
        }
        save_custom_voices_json(presets, DEFAULT_CUSTOM_VOICES_PATH)

        if self.active_device == "cuda":
            self._cleanup_cuda()

        return {
            "id": voice_id,
            "name": name,
            "wav_path": str(wav_path),
            "duration_sec": round(float(duration_sec), 2),
            "style_tag": style_tag,
            "source": source_label,
            "description": desc,
            "is_preset": bool(builtin_preset),
        }

    def delete_custom_voice(self, voice_id: str) -> None:
        presets = load_custom_voices_json(DEFAULT_CUSTOM_VOICES_PATH)
        if voice_id in presets:
            del presets[voice_id]
            save_custom_voices_json(presets, DEFAULT_CUSTOM_VOICES_PATH)
        if hasattr(self.tts, "_preset_voices") and voice_id not in self._builtin_voice_ids:
            self.tts._preset_voices.pop(voice_id, None)

    @staticmethod
    def _cleanup_cuda() -> None:
        gc.collect()
        try:
            import torch

            if torch.cuda.is_available():
                torch.cuda.empty_cache()
        except Exception:
            pass

    def list_preset_voices(self) -> list[dict[str, str]]:
        """Return built-in Northern preset voices + promoted offline presets as [{id, name, description}, ...]."""
        voices: list[dict[str, str]] = []
        added_ids: set[str] = set()
        loaded_presets = getattr(self.tts, "_preset_voices", {})

        custom_presets = load_custom_voices_json(DEFAULT_CUSTOM_VOICES_PATH)
        promoted_ids = [
            vid
            for vid, val in custom_presets.items()
            if isinstance(val, dict) and val.get("builtin_preset") and vid in loaded_presets
        ]
        if "review_phim_nu" in promoted_ids:
            promoted_ids.remove("review_phim_nu")
            promoted_ids.insert(0, "review_phim_nu")

        for vid in promoted_ids:
            val = custom_presets[vid]
            label = str(val.get("description") or val.get("name") or vid)
            voices.append({"id": vid, "name": label, "description": label})
            added_ids.add(vid)

        raw = self.tts.list_preset_voices()
        for item in raw:
            if isinstance(item, (tuple, list)) and len(item) >= 2:
                label, vid = str(item[0]), str(item[1])
            else:
                label = vid = str(item)
            if (
                vid in self._builtin_voice_ids
                and vid not in added_ids
                and is_northern_preset_label(label)
            ):
                voices.append({"id": vid, "name": label, "description": label})
                added_ids.add(vid)
        return voices

    def synthesize_chunk(
        self,
        text: str,
        voice_mode: str = "preset",
        voice_id: str | None = None,
        ref_audio: str | None = None,
        ref_text: str | None = None,
    ) -> tuple[np.ndarray, int]:
        """Synthesize one text chunk to a 1D float32 numpy array and sample rate."""
        kwargs: dict[str, Any] = {"text": text}

        if "max_chars" in self._infer_params:
            kwargs["max_chars"] = max(256, len(text) + 32)
        if "apply_watermark" in self._infer_params:
            kwargs["apply_watermark"] = False

        mode = (voice_mode or "preset").strip().lower()
        if mode == "clone":
            if voice_id and voice_id in getattr(self.tts, "_preset_voices", {}):
                kwargs["voice"] = voice_id
            else:
                if not ref_audio or not Path(ref_audio).is_file():
                    raise FileNotFoundError(f"Không tìm thấy file giọng mẫu: {ref_audio}")
                kwargs["ref_audio"] = str(ref_audio)
                if "denoise" in self._infer_params:
                    kwargs["denoise"] = True
                if "use_ref_codes" in self._infer_params:
                    kwargs["use_ref_codes"] = True
                if ref_text and "ref_text" in self._infer_params:
                    kwargs["ref_text"] = ref_text
        else:
            if voice_id:
                kwargs["voice"] = voice_id

        audio = self.tts.infer(**kwargs)
        arr = np.asarray(audio, dtype=np.float32)
        if arr.ndim > 1:
            arr = np.mean(arr, axis=-1, dtype=np.float32)
        arr = np.ascontiguousarray(arr.reshape(-1), dtype=np.float32)

        if self.active_device == "cuda":
            self._cleanup_cuda()

        return arr, self.sample_rate

    def close(self) -> None:
        try:
            if self.tts is not None and hasattr(self.tts, "close"):
                self.tts.close()
        except Exception:
            pass
        self.tts = None
        self._cleanup_cuda()
