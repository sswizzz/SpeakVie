"""SRT timeline-synced audio fitting (FFmpeg rubberband) and master track assembly."""

from __future__ import annotations

import shutil
import subprocess
import tempfile
from pathlib import Path
from typing import Any, Sequence

import numpy as np
import soundfile as sf

from .audio_stitcher import _apply_edge_fade, _to_mono_float32


def _trim_edge_silence(
    audio: np.ndarray,
    sample_rate: int,
    threshold: float = 0.008,
    pad_ms: int = 25,
) -> np.ndarray:
    """Trim dead silence at start/end of a synthesized cue while keeping a soft pad."""
    mono = _to_mono_float32(audio)
    if mono.size == 0:
        return mono
    active = np.flatnonzero(np.abs(mono) >= threshold)
    if active.size == 0:
        return mono
    pad = int(sample_rate * (pad_ms / 1000.0))
    start = max(0, int(active[0]) - pad)
    end = min(mono.size, int(active[-1]) + 1 + pad)
    return np.ascontiguousarray(mono[start:end], dtype=np.float32)


def _has_ffmpeg_rubberband() -> bool:
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        return False
    try:
        creationflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        out = subprocess.check_output(
            [ffmpeg, "-hide_banner", "-filters"],
            text=True,
            timeout=5,
            creationflags=creationflags,
        )
        return "rubberband" in out
    except Exception:
        return False


_RUBBERBAND_AVAILABLE: bool | None = None


def time_stretch_ffmpeg(
    audio: np.ndarray,
    sample_rate: int,
    tempo: float = 1.0,
    pitch_semitones: float = 0.0,
) -> np.ndarray:
    """Time-stretch and/or pitch-shift a mono float32 cue using FFmpeg rubberband."""
    mono = _to_mono_float32(audio)
    if mono.size == 0:
        return mono

    tempo = float(np.clip(tempo, 0.5, 2.5))
    pitch_semitones = float(np.clip(pitch_semitones, -6.0, 6.0))
    if abs(tempo - 1.0) < 0.015 and abs(pitch_semitones) < 0.05:
        return mono

    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        return mono

    global _RUBBERBAND_AVAILABLE
    if _RUBBERBAND_AVAILABLE is None:
        _RUBBERBAND_AVAILABLE = _has_ffmpeg_rubberband()

    pitch_ratio = 2.0 ** (pitch_semitones / 12.0)

    def _build_filter(use_rubberband: bool) -> str:
        if use_rubberband:
            return f"rubberband=tempo={tempo:.4f}:pitch={pitch_ratio:.6f}"
        new_rate = round(sample_rate * pitch_ratio)
        tempo_comp = float(np.clip(tempo / pitch_ratio, 0.5, 2.0))
        return f"asetrate={new_rate},aresample={sample_rate},atempo={tempo_comp:.4f}"

    creationflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    with tempfile.TemporaryDirectory(prefix="speakvie_srt_") as tmpdir:
        in_wav = Path(tmpdir) / "in.wav"
        out_wav = Path(tmpdir) / "out.wav"
        sf.write(str(in_wav), mono, int(sample_rate), subtype="PCM_16")

        for use_rb in ([True, False] if _RUBBERBAND_AVAILABLE else [False]):
            af = _build_filter(use_rb)
            proc = subprocess.run(
                [
                    ffmpeg,
                    "-y",
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-i",
                    str(in_wav),
                    "-af",
                    af,
                    "-ar",
                    str(int(sample_rate)),
                    "-ac",
                    "1",
                    "-c:a",
                    "pcm_s16le",
                    str(out_wav),
                ],
                capture_output=True,
                text=True,
                creationflags=creationflags,
            )
            if proc.returncode == 0 and out_wav.is_file():
                stretched, _ = sf.read(str(out_wav), dtype="float32")
                if stretched.size > 0:
                    return _to_mono_float32(stretched)

    return mono


def assemble_srt_timeline(
    cue_audios: Sequence[np.ndarray],
    cues: Sequence[dict[str, Any]],
    sample_rate: int,
    base_speed: float = 1.0,
    pitch_semitones: float = 0.0,
    max_auto_speed: float = 1.5,
    gap_margin_ms: int = 50,
) -> tuple[np.ndarray, list[dict[str, Any]]]:
    """Fit each synthesized cue to its SRT timeline slot and mix into one master track."""
    if not cues or not cue_audios:
        return np.zeros(0, dtype=np.float32), []

    base_speed = float(np.clip(base_speed, 0.5, 2.0))
    max_auto_speed = float(np.clip(max_auto_speed, max(base_speed, 1.0), 2.0))
    edge_fade_samples = max(0, int(sample_rate * 0.005))

    placed_items: list[tuple[int, np.ndarray]] = []
    reports: list[dict[str, Any]] = []
    prev_placed_end_ms = 0
    max_end_ms = 0

    total = min(len(cue_audios), len(cues))
    for i in range(total):
        cue = cues[i]
        idx = int(cue.get("index", i + 1))
        start_ms = max(0, int(cue.get("start_ms", 0)))
        end_ms = max(start_ms + 200, int(cue.get("end_ms", start_ms + 1000)))
        slot_ms = end_ms - start_ms

        if i + 1 < total:
            next_start_ms = max(start_ms + 200, int(cues[i + 1].get("start_ms", end_ms)))
            gap_budget_ms = next_start_ms - start_ms - gap_margin_ms
            available_ms = max(slot_ms, gap_budget_ms) if gap_budget_ms >= 200 else slot_ms
        else:
            available_ms = slot_ms + 400

        trimmed = _trim_edge_silence(cue_audios[i], sample_rate)
        raw_dur_ms = (trimmed.size / sample_rate) * 1000.0 if sample_rate > 0 else 0.0

        if trimmed.size == 0 or raw_dur_ms <= 0.0:
            reports.append(
                {
                    "index": idx,
                    "start_ms": start_ms,
                    "end_ms": end_ms,
                    "placed_start_ms": start_ms,
                    "actual_duration_ms": 0,
                    "applied_speed": round(base_speed, 2),
                    "status": "exact",
                }
            )
            max_end_ms = max(max_end_ms, end_ms)
            continue

        est_at_base_ms = raw_dur_ms / base_speed
        if est_at_base_ms <= available_ms:
            effective_speed = base_speed
            status = "exact"
        else:
            needed_speed = raw_dur_ms / max(float(available_ms), 150.0)
            if needed_speed <= max_auto_speed:
                effective_speed = needed_speed
                status = "compressed"
            else:
                effective_speed = max_auto_speed
                status = "overflowed"

        fitted = time_stretch_ffmpeg(
            trimmed,
            sample_rate=sample_rate,
            tempo=effective_speed,
            pitch_semitones=pitch_semitones,
        )
        fitted = _apply_edge_fade(fitted, edge_fade_samples)
        actual_dur_ms = int(round((fitted.size / sample_rate) * 1000.0))

        # Keep locked to cue start_ms unless previous overflowed cue has not finished yet
        placed_start_ms = start_ms if i == 0 else max(start_ms, prev_placed_end_ms + 20)
        prev_placed_end_ms = placed_start_ms + actual_dur_ms
        max_end_ms = max(max_end_ms, end_ms, prev_placed_end_ms)

        start_sample = int(round((placed_start_ms / 1000.0) * sample_rate))
        placed_items.append((start_sample, fitted))
        reports.append(
            {
                "index": idx,
                "start_ms": start_ms,
                "end_ms": end_ms,
                "placed_start_ms": placed_start_ms,
                "actual_duration_ms": actual_dur_ms,
                "applied_speed": round(float(effective_speed), 2),
                "status": status,
            }
        )

    total_samples = int(round(((max_end_ms + 200) / 1000.0) * sample_rate))
    master = np.zeros(max(1, total_samples), dtype=np.float32)

    for start_sample, segment in placed_items:
        end_sample = start_sample + segment.size
        if end_sample > master.size:
            pad = np.zeros(end_sample - master.size, dtype=np.float32)
            master = np.concatenate([master, pad])
        master[start_sample:end_sample] += segment

    master = np.nan_to_num(master, nan=0.0, posinf=1.0, neginf=-1.0).astype(np.float32, copy=False)
    peak = float(np.max(np.abs(master))) if master.size > 0 else 0.0
    if peak > 1e-4:
        target_peak = 0.891  # -1.0 dBFS
        if peak > target_peak or peak < 0.7:
            master = master * (target_peak / peak)

    return np.clip(master, -1.0, 1.0).astype(np.float32, copy=False), reports
