from pathlib import Path
import numpy as np
import soundfile as sf

from worker.voice_hub import (
    export_voice_pack,
    extract_segment_ffmpeg,
    import_voice_pack,
    load_custom_voices_json,
    save_custom_voices_json,
)


def test_extract_segment_auto_best_selects_loud_window(tmp_path: Path):
    sr = 24000
    # 12s audio: 4s silence, 5s speech tone, 3s silence
    silence1 = np.zeros(sr * 4, dtype=np.float32)
    t = np.linspace(0, 5.0, sr * 5, endpoint=False, dtype=np.float32)
    speech = (0.4 * np.sin(2 * np.pi * 220 * t)).astype(np.float32)
    silence2 = np.zeros(sr * 3, dtype=np.float32)
    full = np.concatenate([silence1, speech, silence2])

    src = tmp_path / "long.wav"
    dst = tmp_path / "best.wav"
    sf.write(str(src), full, sr, subtype="PCM_16")

    dur = extract_segment_ffmpeg(src, dst, auto_best=True)
    assert 6.5 <= dur <= 7.2
    out, _ = sf.read(str(dst), dtype="float32")
    rms = float(np.sqrt(np.mean(np.square(out))))
    assert rms > 0.15


def test_voice_pack_roundtrip(tmp_path: Path):
    custom_json = tmp_path / "custom_voices_v3.json"
    pack_json = tmp_path / "shared_pack.json"

    presets = {
        "review_test": {
            "name": "Giọng Review Test",
            "style_tag": "Review phim",
            "source": "video",
            "wav_path": "",
            "duration_sec": 6.5,
            "speaker_emb": [0.1, -0.2, 0.3],
            "codes": [[1, 2, 3]],
        }
    }
    save_custom_voices_json(presets, custom_json)
    count = export_voice_pack(pack_json, custom_json)
    assert count == 1

    target_json = tmp_path / "target_custom.json"
    imported = import_voice_pack(pack_json, target_json)
    assert len(imported) == 1
    assert imported[0]["id"] == "review_test"
    reloaded = load_custom_voices_json(target_json)
    assert "review_test" in reloaded


def test_is_northern_preset_label():
    from worker.tts_engine import is_northern_preset_label

    assert is_northern_preset_label("⭐ Adam bựa — Nam · Bắc · Phong cách tự nhiên") is True
    assert is_northern_preset_label("⭐ Ngọc Huyền — Nữ · Bắc · Giọng đọc tự nhiên") is True
    assert is_northern_preset_label("⭐ Thùy Dung — Nữ · Nam · Phong cách tin tức") is False
    assert is_northern_preset_label("Thái Sơn — Nam · Nam · Phong cách kể chuyện") is False
    assert is_northern_preset_label("⭐ Quang Sơn — Nam · Trung · Phong cách tự nhiên") is False
    assert is_northern_preset_label("⭐ Ngọc Trân — Nữ · Trung · Phong cách tự nhiên") is False


def test_export_voice_pack_skips_builtin_presets(tmp_path: Path):
    import json

    custom_json = tmp_path / "custom_voices_v3.json"
    pack_json = tmp_path / "out_pack.json"
    presets = {
        "review_phim_nu": {
            "name": "Ngọc Huyền - Vbee",
            "builtin_preset": True,
            "style_tag": "Giọng thuyết minh",
            "source": "audio",
            "speaker_emb": [0.5, -0.5],
        },
        "user_voice_1": {
            "name": "Giọng Riêng",
            "builtin_preset": False,
            "style_tag": "Tự nhiên",
            "source": "mic",
            "speaker_emb": [0.1, 0.2],
        },
    }
    save_custom_voices_json(presets, custom_json)
    count = export_voice_pack(pack_json, custom_json)
    assert count == 1
    exported = json.loads(pack_json.read_text(encoding="utf-8"))["presets"]
    assert "user_voice_1" in exported
    assert "review_phim_nu" not in exported
