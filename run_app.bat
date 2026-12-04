@echo off
cd /d "%~dp0"
if exist "bin\speak-vie.exe" (
    start "" "bin\speak-vie.exe"
) else (
    echo Khong tim thay bin\speak-vie.exe. Hay chay cargo build --release truoc.
    pause
)
