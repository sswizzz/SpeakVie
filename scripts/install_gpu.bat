@echo off
chcp 65001 >nul
setlocal EnableExtensions
cd /d "%~dp0.."

title VieVoice Studio - Cai dat ho tro GPU NVIDIA CUDA

echo ============================================================================
echo   VieVoice Studio - Tai & cai dat ho tro GPU NVIDIA CUDA (~8,2 GB)
echo ============================================================================
echo.

where nvidia-smi >nul 2>&1
if errorlevel 1 (
    echo [Canh bao] Khong tim thay nvidia-smi. Hay dam bao may co card NVIDIA va driver moi.
) else (
    nvidia-smi --query-gpu=name,driver_version,memory.total --format=csv,noheader
    echo.
)

set "PY_BIN=runtime\python\python.exe"
if not exist "%PY_BIN%" set "PY_BIN=.venv\Scripts\python.exe"
if not exist "%PY_BIN%" (
    echo [Loi] Khong tim thay Python runtime trong ung dung.
    pause
    exit /b 1
)

echo [1/3] Dang tai PyTorch CUDA 12.8 ^(torch + torchaudio^)...
"%PY_BIN%" -m pip install --no-cache-dir torch==2.8.0 torchaudio==2.8.0 --index-url https://download.pytorch.org/whl/cu128
if errorlevel 1 (
    echo.
    echo [Loi] Khong the tai PyTorch CUDA 12.8. Kiem tra ket noi mang va dung luong o dia.
    pause
    exit /b 1
)

echo.
echo [2/3] Dang cai dat transformers & safetensors...
"%PY_BIN%" -m pip install --no-cache-dir transformers safetensors
if errorlevel 1 (
    echo.
    echo [Loi] Cai dat transformers / safetensors that bai.
    pause
    exit /b 1
)

echo.
echo [3/3] Dang tai trong so PyTorch GPU vao cache offline & kiem tra CUDA...
set "VIEVOICE_ALLOW_ONLINE=1"
set "HF_HUB_OFFLINE=0"
set "TRANSFORMERS_OFFLINE=0"
"%PY_BIN%" -c "import torch; print('CUDA san sang:', torch.cuda.is_available()); from worker.env_check import configure_bundled_models; configure_bundled_models(); from huggingface_hub import snapshot_download; snapshot_download('pnnbao-ump/VieNeu-TTS-v3-Turbo', allow_patterns=['update/*']); snapshot_download('OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano')"
if errorlevel 1 (
    echo.
    echo [Canh bao] Da cai PyTorch, nhung chua tai xong trong so PyTorch offline.
    echo Lan dau chay GPU, ung dung se tu tai not qua mang.
)

echo.
echo ============================================================================
echo   Cai dat GPU CUDA hoan tat! Dang quay lai VieVoice Studio...
echo ============================================================================
timeout /t 2 >nul
exit /b 0
