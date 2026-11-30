"""Audio stitching, crossfading, peak normalization, and WAV writing."""

from __future__ import annotations

from pathlib import Path
from typing import Sequence

import numpy as np
import soundfile as sf


def _to_mono_float32(chunk: np.ndarray) -> np.ndarray:
    arr = np.asarray(chunk, dtype=np.float32)
    if arr.ndim == 0:
        return np.zeros(0, dtype=np.float32)
    if arr.ndim > 1:
        arr = np.mean(arr, axis=-1, dtype=np.float32)
    return np.ascontiguousarray(arr.reshape(-1), dtype=np.float32)


def _apply_edge_fade(audio: np.ndarray, fade_samples: int) -> np.ndarray:
    if audio.size == 0 or fade_samples <= 0:
        return audio
    n = min(fade_samples, audio.size // 2)
    if n <= 0:
        return audio
    out = audio.copy()
    ramp = np.linspace(0.0, 1.0, n, dtype=np.float32)
    out[:n] *= ramp
    out[-n:] *= ramp[::-1]
    return out


def _crossfade_concat(a: np.ndarray, b: np.ndarray, fade_samples: int) -> np.ndarray:
    if a.size == 0:
        return b
    if b.size == 0:
        return a
    n = min(fade_samples, a.size, b.size)
    if n <= 1:
        return np.concatenate([a, b])
    t = np.linspace(0.0, 1.0, n, dtype=np.float32)
    blended = a[-n:] * (1.0 - t) + b[:n] * t
    return np.concatenate([a[:-n], blended, b[n:]])


def stitch_audio(
    chunks: Sequence[np.ndarray],
    sample_rate: int,
    is_paragraph_end: Sequence[bool] | None = None,
    sentence_pause_ms: int = 250,
    paragraph_pause_ms: int = 550,
    crossfade_ms: int = 15,
) -> np.ndarray:
    """Concatenate synthesized chunks cleanly with natural pauses and -1 dBFS normalization."""
    cleaned = [_to_mono_float32(c) for c in chunks]
    valid_indices = [i for i, c in enumerate(cleaned) if c.size > 0]
    if not valid_indices:
        return np.zeros(0, dtype=np.float32)

    edge_fade_samples = max(0, int(sample_rate * 0.005))  # 5ms edge ramp prevents pops
    crossfade_samples = max(0, int(sample_rate * (crossfade_ms / 1000.0)))

    pieces: list[np.ndarray] = []
    acc: np.ndarray | None = None

    for pos, idx in enumerate(valid_indices):
        chunk = _apply_edge_fade(cleaned[idx], edge_fade_samples)
        is_last_chunk = pos == len(valid_indices) - 1

        para_end = False
        if is_paragraph_end is not None and idx < len(is_paragraph_end):
            para_end = bool(is_paragraph_end[idx])

        pause_ms = 0 if is_last_chunk else (paragraph_pause_ms if para_end else sentence_pause_ms)

        if pause_ms <= 0 and not is_last_chunk:
            if acc is None:
                acc = chunk
            else:
                acc = _crossfade_concat(acc, chunk, crossfade_samples)
        else:
            if acc is not None:
                chunk = _crossfade_concat(acc, chunk, crossfade_samples)
                acc = None
            pieces.append(chunk)
            if pause_ms > 0:
                silence_samples = int(sample_rate * (pause_ms / 1000.0))
                if silence_samples > 0:
                    pieces.append(np.zeros(silence_samples, dtype=np.float32))

    if acc is not None:
        pieces.append(acc)

    combined = np.concatenate(pieces) if len(pieces) > 1 else pieces[0]
    combined = np.nan_to_num(combined, nan=0.0, posinf=1.0, neginf=-1.0).astype(np.float32, copy=False)

    peak = float(np.max(np.abs(combined))) if combined.size > 0 else 0.0
    if peak > 1e-4:
        target_peak = 0.891  # -1.0 dBFS
        if peak > target_peak or peak < 0.7:
            combined = combined * (target_peak / peak)

    return np.clip(combined, -1.0, 1.0).astype(np.float32, copy=False)


def save_wav(audio: np.ndarray, sample_rate: int, path: str | Path) -> Path:
    """Write mono float32 audio as PCM_16 WAV file."""
    out_path = Path(path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    mono = _to_mono_float32(audio)
    sf.write(str(out_path), mono, int(sample_rate), subtype="PCM_16")
    return out_path
