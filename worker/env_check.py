"""Environment discovery for eSpeak NG, FFmpeg, and NVIDIA GPU/CUDA."""

from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path
from typing import Any


def configure_bundled_models() -> Path | None:
    """Point HF_HUB_CACHE to bundled models/hf_hub if ONNX weights are shipped with the app."""
    project_root = Path(__file__).resolve().parent.parent
    bundled_hf_hub = project_root / "models" / "hf_hub"
    has_turbo = (bundled_hf_hub / "models--pnnbao-ump--VieNeu-TTS-v3-Turbo").is_dir()
    has_codec = (bundled_hf_hub / "models--OpenMOSS-Team--MOSS-Audio-Tokenizer-Nano-ONNX").is_dir()
    if has_turbo and has_codec:
        os.environ.setdefault("HF_HUB_CACHE", str(bundled_hf_hub))
        if os.environ.get("VIEVOICE_ALLOW_ONLINE") != "1":
            os.environ["HF_HUB_OFFLINE"] = "1"
            os.environ["TRANSFORMERS_OFFLINE"] = "1"
        return bundled_hf_hub
    return None


def configure_offline_cache() -> bool:
    """Enable HF offline mode immediately when models are already cached locally."""
    if os.environ.get("VIEVOICE_ALLOW_ONLINE") == "1":
        configure_bundled_models()
        return False

    if configure_bundled_models() is not None:
        return True

    if os.environ.get("HF_HUB_OFFLINE") == "1":
        return True

    hf_hub = Path(os.environ.get("HF_HUB_CACHE") or (Path.home() / ".cache" / "huggingface" / "hub"))
    has_backbone = (hf_hub / "models--pnnbao-ump--VieNeu-TTS-v3-Turbo").exists()
    has_tokenizer = (
        (hf_hub / "models--OpenMOSS-Team--MOSS-Audio-Tokenizer-Nano-ONNX").exists()
        or (hf_hub / "models--OpenMOSS-Team--MOSS-Audio-Tokenizer-Nano").exists()
    )
    if has_backbone and has_tokenizer:
        os.environ["HF_HUB_OFFLINE"] = "1"
        os.environ["TRANSFORMERS_OFFLINE"] = "1"
        return True

    if not has_backbone:
        return False

    import socket

    try:
        # Use raw IP to avoid blocking on Windows DNS lookup when offline
        with socket.create_connection(("1.1.1.1", 443), timeout=0.4):
            return False
    except OSError:
        os.environ["HF_HUB_OFFLINE"] = "1"
        os.environ["TRANSFORMERS_OFFLINE"] = "1"
        return True


def configure_espeak() -> str | None:
    """Locate libespeak-ng.dll on Windows and configure phonemizer / env vars."""
    project_root = Path(__file__).resolve().parent.parent
    candidates = [
        project_root / "runtime" / "espeak-ng" / "libespeak-ng.dll",
        Path(r"C:\Program Files\eSpeak NG\libespeak-ng.dll"),
        Path(r"C:\Program Files (x86)\eSpeak NG\libespeak-ng.dll"),
    ]

    espeak_exe = shutil.which("espeak-ng") or shutil.which("espeak")
    if espeak_exe:
        exe_dir = Path(espeak_exe).resolve().parent
        candidates.insert(0, exe_dir / "libespeak-ng.dll")

    env_lib = os.environ.get("PHONEMIZER_ESPEAK_LIBRARY")
    if env_lib:
        candidates.insert(0, Path(env_lib))

    found_dll: Path | None = None
    for candidate in candidates:
        if candidate.is_file():
            found_dll = candidate
            break

    if found_dll is None:
        return None

    dll_str = str(found_dll)
    dll_dir = str(found_dll.parent)

    os.environ["PHONEMIZER_ESPEAK_LIBRARY"] = dll_str
    espeak_data = found_dll.parent / "espeak-ng-data"
    if espeak_data.is_dir():
        os.environ["ESPEAK_DATA_PATH"] = str(espeak_data)
    current_path = os.environ.get("PATH", "")
    if dll_dir.lower() not in current_path.lower():
        os.environ["PATH"] = f"{dll_dir};{current_path}"

    if hasattr(os, "add_dll_directory"):
        try:
            os.add_dll_directory(dll_dir)
        except OSError:
            pass

    try:
        from phonemizer.backend.espeak.wrapper import EspeakWrapper

        EspeakWrapper.set_library(dll_str)
    except Exception:
        pass

    return dll_str


def query_nvidia_gpu() -> tuple[str | None, int | None]:
    """Return (gpu_name, vram_mb) using nvidia-smi if available."""
    smi = shutil.which("nvidia-smi")
    if not smi:
        return None, None
    try:
        creationflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        out = subprocess.check_output(
            [smi, "--query-gpu=name,memory.total", "--format=csv,noheader,nounits"],
            text=True,
            timeout=5,
            creationflags=creationflags,
        ).strip()
        if not out:
            return None, None
        first_line = out.splitlines()[0]
        parts = [p.strip() for p in first_line.split(",")]
        name = parts[0] if parts else None
        vram = int(float(parts[1])) if len(parts) > 1 else None
        return name, vram
    except Exception:
        return None, None


def detect_hardware() -> dict[str, Any]:
    """Inspect eSpeak NG, GPU/CUDA availability, and recommended device."""
    espeak_dll = configure_espeak()
    gpu_name, vram_mb = query_nvidia_gpu()

    torch_cuda = False
    try:
        import torch

        torch_cuda = bool(torch.cuda.is_available())
        if torch_cuda and not gpu_name:
            gpu_name = torch.cuda.get_device_name(0)
        if torch_cuda and not vram_mb:
            props = torch.cuda.get_device_properties(0)
            vram_mb = int(props.total_memory // (1024 * 1024))
    except Exception:
        torch_cuda = False

    ort_cuda = False
    try:
        import onnxruntime as ort

        ort_cuda = "CUDAExecutionProvider" in ort.get_available_providers()
    except Exception:
        ort_cuda = False

    cuda_available = torch_cuda or ort_cuda
    return {
        "espeak_found": espeak_dll is not None,
        "espeak_dll": espeak_dll,
        "gpu_name": gpu_name,
        "vram_mb": vram_mb,
        "torch_cuda": torch_cuda,
        "ort_cuda": ort_cuda,
        "cuda_available": cuda_available,
        "recommended_device": "cuda" if torch_cuda else "cpu",
    }
