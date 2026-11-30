@echo off
cd /d "%~dp0"
if exist "bin\vievoice-studio.exe" (
    start "" "bin\vievoice-studio.exe"
) else (
    echo Khong tim thay bin\vievoice-studio.exe. Hay chay cargo build --release truoc.
    pause
)
