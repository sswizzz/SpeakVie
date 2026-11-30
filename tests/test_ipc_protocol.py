import json
import subprocess
import sys
from pathlib import Path


def test_sidecar_protocol_invalid_command_and_shutdown():
    root = Path(__file__).resolve().parent.parent
    proc = subprocess.Popen(
        [sys.executable, "-u", "-m", "worker.server"],
        cwd=str(root),
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    )
    assert proc.stdin and proc.stdout
    proc.stdin.write(json.dumps({"type": "unknown_cmd"}) + "\n")
    proc.stdin.write(json.dumps({"type": "shutdown"}) + "\n")
    proc.stdin.flush()

    line = proc.stdout.readline().strip()
    event = json.loads(line)
    assert event["type"] == "error"
    assert "unknown_cmd" in event["message"]

    rc = proc.wait(timeout=10)
    assert rc == 0


def test_preview_voice_before_init_returns_error():
    root = Path(__file__).resolve().parent.parent
    proc = subprocess.Popen(
        [sys.executable, "-u", "-m", "worker.server"],
        cwd=str(root),
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    )
    assert proc.stdin and proc.stdout
    proc.stdin.write(
        json.dumps(
            {
                "type": "preview_voice",
                "voice_id": "Trúc Ly",
                "text": "Xin chào",
                "output_wav": "preview.wav",
            }
        )
        + "\n"
    )
    proc.stdin.write(json.dumps({"type": "shutdown"}) + "\n")
    proc.stdin.flush()

    line = proc.stdout.readline().strip()
    event = json.loads(line)
    assert event["type"] == "error"
    assert "chưa sẵn sàng" in event["message"]

    rc = proc.wait(timeout=10)
    assert rc == 0
