from pathlib import Path
import numpy as np
import soundfile as sf

from worker.audio_stitcher import save_wav, stitch_audio


def test_stitch_audio_pauses_and_normalization(tmp_path: Path):
    sr = 24000
    t = np.linspace(0, 0.2, int(sr * 0.2), endpoint=False, dtype=np.float32)
    c1 = 0.25 * np.sin(2 * np.pi * 440 * t).astype(np.float32)
    c2 = 0.25 * np.sin(2 * np.pi * 554 * t).astype(np.float32)
    c3 = 0.25 * np.sin(2 * np.pi * 659 * t).astype(np.float32)

    out = stitch_audio(
        [c1, c2, c3],
        sample_rate=sr,
        is_paragraph_end=[False, True, True],
        sentence_pause_ms=200,
        paragraph_pause_ms=500,
    )

    expected_min_samples = int(sr * (0.6 + 0.2 + 0.5)) - 10
    assert out.dtype == np.float32
    assert out.size >= expected_min_samples
    peak = float(np.max(np.abs(out)))
    assert 0.85 <= peak <= 0.92

    wav_path = tmp_path / "stitched.wav"
    save_wav(out, sr, wav_path)
    assert wav_path.is_file()
    data, read_sr = sf.read(str(wav_path))
    assert read_sr == sr
    assert data.size == out.size
