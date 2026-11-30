param(
    [string]$Version = "1.0.0",
    [string]$ExePath = "bin\vievoice-studio.exe",
    [string]$OutDir = "dist"
)

$ErrorActionPreference = "Stop"

$ProjectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$ResolvedExe = if ([System.IO.Path]::IsPathRooted($ExePath)) { $ExePath } else { Join-Path $ProjectRoot $ExePath }
if (-not (Test-Path -LiteralPath $ResolvedExe -PathType Leaf)) {
    throw "Khong tim thay file .exe tai: $ResolvedExe"
}

$FfmpegExe = "C:\ffmpeg\bin\ffmpeg.exe"
$EspeakDir = "C:\Program Files\eSpeak NG"
$UvExe = (Get-Command uv -ErrorAction SilentlyContinue).Source
if (-not $UvExe) {
    $CandidateUv = Join-Path $env:LOCALAPPDATA "Programs\Python\Python314\Scripts\uv.exe"
    if (Test-Path -LiteralPath $CandidateUv -PathType Leaf) {
        $UvExe = $CandidateUv
    }
}

foreach ($req in @($FfmpegExe, (Join-Path $EspeakDir "libespeak-ng.dll"), $UvExe)) {
    if (-not $req -or -not (Test-Path -LiteralPath $req)) {
        throw "Thieu thanh phan runtime bat buoc: $req"
    }
}

$ResolvedOutDir = if ([System.IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $ProjectRoot $OutDir }
New-Item -ItemType Directory -Force -Path $ResolvedOutDir | Out-Null

$PackageName = "VieVoice-Studio-v$Version-win64"
$StageRoot = Join-Path $ResolvedOutDir "_staging"
$StageDir = Join-Path $StageRoot $PackageName
if (Test-Path -LiteralPath $StageRoot) {
    Remove-Item -Recurse -Force -LiteralPath $StageRoot
}
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

Write-Host "[1/5] Dang sao chep VieVoice-Studio.exe va ma nguon worker..."
Copy-Item -Force -LiteralPath $ResolvedExe -Destination (Join-Path $StageDir "VieVoice-Studio.exe")

$WorkerDst = Join-Path $StageDir "worker"
New-Item -ItemType Directory -Force -Path $WorkerDst | Out-Null
Get-ChildItem -LiteralPath (Join-Path $ProjectRoot "worker") -Filter "*.py" -File | ForEach-Object {
    Copy-Item -Force -LiteralPath $_.FullName -Destination (Join-Path $WorkerDst $_.Name)
}

Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "pyproject.toml") -Destination (Join-Path $StageDir "pyproject.toml")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "README.md") -Destination (Join-Path $StageDir "README.md")

Write-Host "[2/5] Dang chuan bi thu muc data mac dinh..."
$DataDst = Join-Path $StageDir "data"
$VoicesDst = Join-Path $DataDst "voices"
New-Item -ItemType Directory -Force -Path $VoicesDst | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DataDst "outputs") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DataDst "previews") | Out-Null

Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "data\preset_voices_cache.json") -Destination (Join-Path $DataDst "preset_voices_cache.json")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "data\voices\custom_voices_v3.json") -Destination (Join-Path $VoicesDst "custom_voices_v3.json")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "data\voices\review_phim_nu.wav") -Destination (Join-Path $VoicesDst "review_phim_nu.wav")
Set-Content -LiteralPath (Join-Path $VoicesDst "profiles.json") -Value "[]" -Encoding UTF8

$DefaultSettings = @{
    device_mode = "auto"
    speed = 1.0
    pitch_semitones = 0.0
    sentence_pause_ms = 250
    paragraph_pause_ms = 550
    last_voice_mode = "preset"
    last_preset_voice = "review_phim_nu"
    last_cloned_voice_id = $null
    ui = @{
        theme = "obsidian"
        accent = "mono"
        editor_font_size = 15.0
        density = "standard"
        corner_radius = 6
        sidebar_left = $false
        sidebar_width = 360.0
        max_auto_speed = 1.5
    }
} | ConvertTo-Json -Depth 5
[System.IO.File]::WriteAllText((Join-Path $DataDst "settings.json"), $DefaultSettings, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "[3/5] Dang dong goi FFmpeg, eSpeak NG va uv portable..."
$RuntimeDst = Join-Path $StageDir "runtime"
$FfmpegDst = Join-Path $RuntimeDst "ffmpeg"
$EspeakDst = Join-Path $RuntimeDst "espeak-ng"
$UvDst = Join-Path $RuntimeDst "uv"
New-Item -ItemType Directory -Force -Path $FfmpegDst, $EspeakDst, $UvDst | Out-Null

Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "scripts\setup_env.bat") -Destination (Join-Path $RuntimeDst "setup_env.bat")
Copy-Item -Force -LiteralPath $FfmpegExe -Destination (Join-Path $FfmpegDst "ffmpeg.exe")
Copy-Item -Force -LiteralPath (Join-Path $EspeakDir "libespeak-ng.dll") -Destination (Join-Path $EspeakDst "libespeak-ng.dll")
$EspeakExe = Join-Path $EspeakDir "espeak-ng.exe"
if (Test-Path -LiteralPath $EspeakExe -PathType Leaf) {
    Copy-Item -Force -LiteralPath $EspeakExe -Destination (Join-Path $EspeakDst "espeak-ng.exe")
}
$EspeakDataSrc = Join-Path $EspeakDir "espeak-ng-data"
if (Test-Path -LiteralPath $EspeakDataSrc -PathType Container) {
    Copy-Item -Recurse -Force -LiteralPath $EspeakDataSrc -Destination (Join-Path $EspeakDst "espeak-ng-data")
}
Copy-Item -Force -LiteralPath $UvExe -Destination (Join-Path $UvDst "uv.exe")

$GuideText = @"
VIEVOICE STUDIO v$Version - BAN PORTABLE (WINDOWS 64-BIT)
=========================================================

CACH CHAY NHANH:
1. Giai nen toan bo thu muc nay ra o dia (khuyen nghi duong dan ngan, vi du C:\VieVoice-Studio\).
2. Nhan dup vao file: VieVoice-Studio.exe

LUU Y LAN MO DAU TIEN:
- App se tu dong mo cua so thiet lap de tai Python 3.12 doc lap, PyTorch (tu chon CUDA neu co GPU NVIDIA)
  va mo hinh AI VieNeu-TTS v3 Turbo (~5-8 GB tren o dia, can ket noi Internet 1 lan dau).
- Sau khi thiet lap xong lan dau, toan bo chuc nang doc van ban, doc .srt va voice cloning chay 100% offline.
- Da tich hop san FFmpeg (rubberband) va eSpeak NG trong thu muc runtime\, khong can cai them ben ngoai.
- Neu chay lan dau gap loi cai eSpeak/DLL tren may Windows moi tinh, hay cai them Microsoft Visual C++ 2015-2022 Redistributable (x64).
"@
[System.IO.File]::WriteAllText((Join-Path $StageDir "HUONG_DAN_CHAY.txt"), $GuideText, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "[4/5] Dang nen goi portable (.zip)..."
$ZipName = "VieVoice-Studio-v$Version-win64-portable.zip"
$ZipPath = Join-Path $ResolvedOutDir $ZipName
if (Test-Path -LiteralPath $ZipPath) {
    Remove-Item -Force -LiteralPath $ZipPath
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory(
    $StageDir,
    $ZipPath,
    [System.IO.Compression.CompressionLevel]::Optimal,
    $true
)

Write-Host "[5/5] Dang tinh SHA-256..."
$Hash = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
$ShaPath = Join-Path $ResolvedOutDir "SHA256SUMS.txt"
[System.IO.File]::WriteAllText($ShaPath, "$Hash  $ZipName`n", (New-Object System.Text.UTF8Encoding($false)))

Remove-Item -Recurse -Force -LiteralPath $StageRoot

$ZipSizeMb = [math]::Round((Get-Item -LiteralPath $ZipPath).Length / 1MB, 2)
Write-Host "Hoan tat: $ZipPath ($ZipSizeMb MB)"
Write-Host "SHA256:   $Hash"
