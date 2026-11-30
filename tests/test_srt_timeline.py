import numpy as np

from worker.srt_timeline import assemble_srt_timeline


def _tone(sr: int, duration_s: float, amp: float = 0.35) -> np.ndarray:
    t = np.linspace(0, duration_s, int(sr * duration_s), endpoint=False, dtype=np.float32)
    return (amp * np.sin(2 * np.pi * 440 * t)).astype(np.float32)


def test_srt_timeline_exact_compressed_and_overflowed():
    sr = 24000
    cues = [
        {"index": 1, "start_ms": 500, "end_ms": 2000},   # slot 1500ms, audio 1000ms -> exact
        {"index": 2, "start_ms": 2500, "end_ms": 3700},  # slot 1200ms, gap to cue3 gives 1750ms, audio 2100ms -> compressed (~1.20x)
        {"index": 3, "start_ms": 4300, "end_ms": 5300},  # slot 1000ms (last cue budget 1400ms), audio 3000ms -> overflowed (capped 1.5x)
    ]
    cue_audios = [
        _tone(sr, 1.0),
        _tone(sr, 2.1),
        _tone(sr, 3.0),
    ]

    master, reports = assemble_srt_timeline(
        cue_audios=cue_audios,
        cues=cues,
        sample_rate=sr,
        base_speed=1.0,
        pitch_semitones=0.0,
        max_auto_speed=1.5,
    )

    assert len(reports) == 3
    assert reports[0]["status"] == "exact"
    assert reports[0]["placed_start_ms"] == 500

    assert reports[1]["status"] == "compressed"
    assert 1.1 <= reports[1]["applied_speed"] <= 1.5
    assert reports[1]["placed_start_ms"] == 2500

    assert reports[2]["status"] == "overflowed"
    assert reports[2]["applied_speed"] == 1.5

    # Verify leading 0..450ms is silent (cue 1 starts at 500ms)
    lead_rms = float(np.sqrt(np.mean(np.square(master[: int(sr * 0.45)]))))
    assert lead_rms < 1e-4

    # Verify cue 1 region (600ms..1400ms) has strong audio
    cue1_rms = float(np.sqrt(np.mean(np.square(master[int(sr * 0.6) : int(sr * 1.4)]))))
    assert cue1_rms > 0.1

    # Verify gap between cue 1 end (1500ms) and cue 2 start (2500ms) is silent
    gap_rms = float(np.sqrt(np.mean(np.square(master[int(sr * 1.6) : int(sr * 2.4)]))))
    assert gap_rms < 1e-4
