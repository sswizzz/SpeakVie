@echo off
chcp 65001 >nul
setlocal EnableExtensions
cd /d "%~dp0.."

title VieVoice Studio - Thiet lap moi truong AI lan dau

echo ============================================================================
echo   VieVoice Studio - Thiet lap moi truong AI offline (chi chay 1 lan dau)
echo ============================================================================
echo.

if exist ".venv\Scripts\python.exe" (
    echo Moi truong AI (.venv) da san sang.
    exit /b 0
)

set "UV_BIN=runtime\uv\uv.exe"
if not exist "%UV_BIN%" (
    where uv >nul 2>&1
    if errorlevel 1 (
        echo [Loi] Khong tim thay runtime\uv\uv.exe trong goi cai dat.
        echo Hay giai nen day du thu muc VieVoice-Studio roi thu lai.
        pause
        exit /b 1
    )
    set "UV_BIN=uv"
)

echo [1/3] Dang tai Python 3.12 doc lap va tao moi truong .venv...
"%UV_BIN%" venv --python 3.12 .venv
if errorlevel 1 (
    echo.
    echo [Loi] Khong the tao moi truong Python 3.12 (.venv).
    echo Vui long kiem tra ket noi mang lan dau hoac quyen ghi thu muc hien tai.
    pause
    exit /b 1
)

echo.
echo [2/3] Dang kiem tra GPU NVIDIA va cai dat thu vien AI...
set "HAS_NVIDIA=0"
where nvidia-smi >nul 2>&1
if not errorlevel 1 (
    nvidia-smi >nul 2>&1
    if not errorlevel 1 (
        set "HAS_NVIDIA=1"
    )
)

if "%HAS_NVIDIA%"=="1" (
    echo Phat hien GPU NVIDIA. Dang cai PyTorch CUDA 12.8 ^(co the mat vai phut^)...
    "%UV_BIN%" pip install --python .venv\Scripts\python.exe torch --index-url https://download.pytorch.org/whl/cu128
    if errorlevel 1 (
        echo [Canh bao] Khong cai duoc PyTorch CUDA; se cai ban mac dinh / CPU ONNX...
    )
) else (
    echo Khong phat hien GPU NVIDIA. Se dung che do CPU ONNX.
)

echo.
echo Dang cai dat VieNeu-TTS va cac goi xu ly am thanh...
"%UV_BIN%" pip install --python .venv\Scripts\python.exe vieneu edge-tts numpy soundfile
if errorlevel 1 (
    echo.
    echo [Loi] Cai dat thu vien AI that bai.
    echo Hay kiem tra ket noi Internet va thu mo lai VieVoice-Studio.exe.
    pause
    exit /b 1
)

echo.
echo [3/3] Dang kiem tra thu vien AI...
".venv\Scripts\python.exe" -c "import vieneu, edge_tts, numpy, soundfile"
if errorlevel 1 (
    echo.
    echo [Loi] Khong the nap thu vien VieNeu-TTS sau khi cai dat.
    pause
    exit /b 1
)

echo.
echo ============================================================================
echo   Thiet lap hoan tat! Dang mo VieVoice Studio...
echo ============================================================================
echo (Lan khoi dong dau tien, app se tu tai trong so model VieNeu-TTS v3 Turbo;
echo  tu cac lan sau app se chay 100%% offline.)
timeout /t 2 >nul
exit /b 0
