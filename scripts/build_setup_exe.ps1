param(
    [string]$Version = "1.1.0",
    [string]$ExePath = "bin\speak-vie.exe",
    [string]$OutDir = "dist"
)

$ErrorActionPreference = "Stop"

$ProjectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$ResolvedExe = if ([System.IO.Path]::IsPathRooted($ExePath)) { $ExePath } else { Join-Path $ProjectRoot $ExePath }
if (-not (Test-Path -LiteralPath $ResolvedExe -PathType Leaf)) {
    throw "Khong tim thay file .exe tai: $ResolvedExe"
}

$FfmpegExe = "C:\ffmpeg\bin\ffmpeg.exe"
if (-not (Test-Path -LiteralPath $FfmpegExe -PathType Leaf)) {
    throw "Khong tim thay ffmpeg.exe tai: $FfmpegExe"
}

$UvExe = (Get-Command uv -ErrorAction SilentlyContinue).Source
if (-not $UvExe) {
    $CandidateUv = Join-Path $env:LOCALAPPDATA "Programs\Python\Python314\Scripts\uv.exe"
    if (Test-Path -LiteralPath $CandidateUv -PathType Leaf) {
        $UvExe = $CandidateUv
    }
}
if (-not $UvExe) {
    throw "Khong tim thay uv.exe de tao moi truong Python 3.12 doc lap."
}

$IsccCandidates = @(
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe",
    (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")
)
$IsccExe = $IsccCandidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
if (-not $IsccExe) {
    throw "Khong tim thay Inno Setup 6 (ISCC.exe)."
}

$HfHubSrc = Join-Path $env:USERPROFILE ".cache\huggingface\hub"
$TurboSrc = Join-Path $HfHubSrc "models--pnnbao-ump--VieNeu-TTS-v3-Turbo"
$CodecSrc = Join-Path $HfHubSrc "models--OpenMOSS-Team--MOSS-Audio-Tokenizer-Nano-ONNX"
if (-not (Test-Path -LiteralPath $TurboSrc -PathType Container)) {
    throw "Khong tim thay cache model VieNeu-TTS-v3-Turbo tai: $TurboSrc"
}
if (-not (Test-Path -LiteralPath $CodecSrc -PathType Container)) {
    throw "Khong tim thay cache model MOSS-Audio-Tokenizer-Nano-ONNX tai: $CodecSrc"
}

$ResolvedOutDir = if ([System.IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $ProjectRoot $OutDir }
New-Item -ItemType Directory -Force -Path $ResolvedOutDir | Out-Null

$StageDir = Join-Path $ResolvedOutDir "_s"
if (Test-Path -LiteralPath $StageDir) {
    Remove-Item -Recurse -Force -LiteralPath $StageDir
}
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

function Resolve-LinkRealPath {
    param([System.IO.FileInfo]$Item, [string]$BaseDir)
    if ($Item.Target) {
        $rawTarget = [string](@($Item.Target) | Select-Object -First 1)
        if ($rawTarget) {
            if ([System.IO.Path]::IsPathRooted($rawTarget)) { return $rawTarget }
            return [System.IO.Path]::GetFullPath((Join-Path $BaseDir $rawTarget))
        }
    }
    return $Item.FullName
}

Write-Host "[1/7] Dang tao moi truong Python 3.12 ONNX doc lap (khong PyTorch)..."
& $UvExe python install 3.12 --managed-python | Out-Null
$ManagedPyExe = (& $UvExe python find 3.12 --managed-python).Trim()
if (-not (Test-Path -LiteralPath $ManagedPyExe -PathType Leaf)) {
    throw "Khong tim thay Python 3.12 managed tai: $ManagedPyExe"
}
$PyFi = Get-Item -LiteralPath $ManagedPyExe
$RealPyExe = Resolve-LinkRealPath -Item $PyFi -BaseDir (Split-Path -Parent $ManagedPyExe)
$ManagedPyDir = Split-Path -Parent $RealPyExe

$PyDst = Join-Path $StageDir "runtime\python"
New-Item -ItemType Directory -Force -Path $PyDst | Out-Null
Copy-Item -Recurse -Force -Path (Join-Path $ManagedPyDir "*") -Destination $PyDst

$StagePython = Join-Path $PyDst "python.exe"
if (-not (Test-Path -LiteralPath $StagePython -PathType Leaf)) {
    throw "Khong tim thay python.exe sau khi sao chep tu: $ManagedPyDir"
}
$env:PYTHONNOUSERSITE = "1"

# Allow bundled runtime\python to install/upgrade packages cleanly (e.g., optional GPU CUDA upgrade)
$ExternallyManaged = Join-Path $PyDst "Lib\EXTERNALLY-MANAGED"
if (Test-Path -LiteralPath $ExternallyManaged -PathType Leaf) {
    Remove-Item -Force -LiteralPath $ExternallyManaged
}

Write-Host "[2/7] Dang cai dat cac thu vien ONNX tinh gon vao runtime\python..."
$OnnxDeps = @(
    "onnxruntime>=1.20.0",
    "sea-g2p>=0.9.1",
    "edge-tts",
    "numpy",
    "soundfile",
    "soxr",
    "kaldi-native-fbank>=1.20",
    "tokenizers>=0.20",
    "huggingface-hub",
    "PyYAML",
    "pip"
)
& $UvExe pip install --python $StagePython --no-deps "vieneu>=3.8.5"
if ($LASTEXITCODE -ne 0) { throw "Cai dat vieneu (--no-deps) that bai." }
& $UvExe pip install --python $StagePython @OnnxDeps
if ($LASTEXITCODE -ne 0) { throw "Cai dat thu vien ONNX that bai." }

Write-Host "[3/7] Dang cat bo file thua trong runtime\python (tkinter, test, cache)..."
foreach ($rel in @("tcl", "include", "libs", "Lib\test", "Lib\tkinter", "Lib\idlelib", "Lib\turtledemo", "Lib\ensurepip", "Lib\pydoc_data")) {
    $p = Join-Path $PyDst $rel
    if (Test-Path -LiteralPath $p) {
        Remove-Item -Recurse -Force -LiteralPath $p
    }
}
Get-ChildItem -LiteralPath $PyDst -Directory -Recurse -Filter "__pycache__" -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
Get-ChildItem -LiteralPath $PyDst -File -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in ".pyc", ".pyo", ".pdb" } | Remove-Item -Force -ErrorAction SilentlyContinue

Write-Host "[4/7] Dang dong goi ung dung, FFmpeg, worker & data mac dinh..."
Copy-Item -Force -LiteralPath $ResolvedExe -Destination (Join-Path $StageDir "SpeakVie.exe")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "README.md") -Destination (Join-Path $StageDir "README.md")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "LICENSE") -Destination (Join-Path $StageDir "LICENSE")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "NOTICE") -Destination (Join-Path $StageDir "NOTICE")

$FfmpegDst = Join-Path $StageDir "runtime\ffmpeg"
New-Item -ItemType Directory -Force -Path $FfmpegDst | Out-Null
Copy-Item -Force -LiteralPath $FfmpegExe -Destination (Join-Path $FfmpegDst "ffmpeg.exe")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "scripts\install_gpu.bat") -Destination (Join-Path $StageDir "runtime\install_gpu.bat")

$WorkerDst = Join-Path $StageDir "worker"
New-Item -ItemType Directory -Force -Path $WorkerDst | Out-Null
Get-ChildItem -LiteralPath (Join-Path $ProjectRoot "worker") -Filter "*.py" -File | ForEach-Object {
    Copy-Item -Force -LiteralPath $_.FullName -Destination (Join-Path $WorkerDst $_.Name)
}

$DataDst = Join-Path $StageDir "data"
$VoicesDst = Join-Path $DataDst "voices"
New-Item -ItemType Directory -Force -Path $VoicesDst | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DataDst "outputs") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DataDst "previews") | Out-Null

Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "data\preset_voices_cache.json") -Destination (Join-Path $DataDst "preset_voices_cache.json")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "data\voices\custom_voices_v3.json") -Destination (Join-Path $VoicesDst "custom_voices_v3.json")
Copy-Item -Force -LiteralPath (Join-Path $ProjectRoot "data\voices\review_phim_nu.wav") -Destination (Join-Path $VoicesDst "review_phim_nu.wav")
[System.IO.File]::WriteAllText((Join-Path $VoicesDst "profiles.json"), "[]", (New-Object System.Text.UTF8Encoding($false)))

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

Write-Host "[5/7] Dang sao chep trong so ONNX (loai bo PyTorch .safetensors) vao models\hf_hub..."
$ModelsHubDst = Join-Path $StageDir "models\hf_hub"

function Copy-HfSnapshot {
    param([string]$SrcRepo, [string]$DstRepo, [string[]]$IncludeRelFiles)
    $RefsSrc = Join-Path $SrcRepo "refs\main"
    if (-not (Test-Path -LiteralPath $RefsSrc -PathType Leaf)) {
        throw "Khong tim thay refs\main trong $SrcRepo"
    }
    $Sha = (Get-Content -LiteralPath $RefsSrc -Raw).Trim()
    $SnapSrc = Join-Path $SrcRepo "snapshots\$Sha"
    if (-not (Test-Path -LiteralPath $SnapSrc -PathType Container)) {
        throw "Khong tim thay snapshot $Sha trong $SrcRepo"
    }
    $RefsDst = Join-Path $DstRepo "refs"
    $SnapDst = Join-Path $DstRepo "snapshots\$Sha"
    New-Item -ItemType Directory -Force -Path $RefsDst, $SnapDst | Out-Null
    [System.IO.File]::WriteAllText((Join-Path $RefsDst "main"), $Sha, (New-Object System.Text.UTF8Encoding($false)))

    if ($IncludeRelFiles -and $IncludeRelFiles.Count -gt 0) {
        foreach ($rel in $IncludeRelFiles) {
            $srcItem = Join-Path $SnapSrc $rel
            $dstItem = Join-Path $SnapDst $rel
            if (Test-Path -LiteralPath $srcItem -PathType Container) {
                Copy-Item -Recurse -Force -LiteralPath $srcItem -Destination $dstItem
            } elseif (Test-Path -LiteralPath $srcItem -PathType Leaf) {
                $parent = Split-Path -Parent $dstItem
                New-Item -ItemType Directory -Force -Path $parent | Out-Null
                $fi = Get-Item -LiteralPath $srcItem
                $realPath = Resolve-LinkRealPath -Item $fi -BaseDir (Split-Path -Parent $srcItem)
                Copy-Item -Force -LiteralPath $realPath -Destination $dstItem
            }
        }
    } else {
        Get-ChildItem -LiteralPath $SnapSrc -File | ForEach-Object {
            $dstItem = Join-Path $SnapDst $_.Name
            $realPath = Resolve-LinkRealPath -Item $_ -BaseDir $SnapSrc
            Copy-Item -Force -LiteralPath $realPath -Destination $dstItem
        }
    }
}

$TurboDst = Join-Path $ModelsHubDst "models--pnnbao-ump--VieNeu-TTS-v3-Turbo"
$TurboSha = (Get-Content -LiteralPath (Join-Path $TurboSrc "refs\main") -Raw).Trim()
$TurboSnapSrc = Join-Path $TurboSrc "snapshots\$TurboSha"
$TurboSnapDst = Join-Path $TurboDst "snapshots\$TurboSha"
New-Item -ItemType Directory -Force -Path (Join-Path $TurboDst "refs"), (Join-Path $TurboSnapDst "onnx_update") | Out-Null
[System.IO.File]::WriteAllText((Join-Path $TurboDst "refs\main"), $TurboSha, (New-Object System.Text.UTF8Encoding($false)))

foreach ($rel in @("config.json", "denoiser.onnx", "speaker_encoder.onnx")) {
    $fi = Get-Item -LiteralPath (Join-Path $TurboSnapSrc $rel)
    $realPath = Resolve-LinkRealPath -Item $fi -BaseDir $TurboSnapSrc
    Copy-Item -Force -LiteralPath $realPath -Destination (Join-Path $TurboSnapDst $rel)
}
$OnnxUpdateSrc = Join-Path $TurboSnapSrc "onnx_update"
$OnnxUpdateDst = Join-Path $TurboSnapDst "onnx_update"
Get-ChildItem -LiteralPath $OnnxUpdateSrc -File | ForEach-Object {
    $realPath = Resolve-LinkRealPath -Item $_ -BaseDir $OnnxUpdateSrc
    Copy-Item -Force -LiteralPath $realPath -Destination (Join-Path $OnnxUpdateDst $_.Name)
}

$CodecDst = Join-Path $ModelsHubDst "models--OpenMOSS-Team--MOSS-Audio-Tokenizer-Nano-ONNX"
Copy-HfSnapshot -SrcRepo $CodecSrc -DstRepo $CodecDst -IncludeRelFiles @()

# Fix path inside StageDir custom_voices_v3.json to relative
Write-Host "[6/7] Dang kiem thu chay 100% offline khong PyTorch tren runtime moi..."
Push-Location $StageDir
try {
    $env:HF_HUB_CACHE = (Join-Path $StageDir "models\hf_hub")
    $env:HF_HUB_OFFLINE = "1"
    $env:TRANSFORMERS_OFFLINE = "1"
    $env:PYTHONUTF8 = "1"
    $SmokeScript = @"
try:
    import torch
    raise AssertionError('torch MUST NOT exist in lean runtime')
except ImportError:
    pass

from worker.tts_engine import VieNeuEngine
eng = VieNeuEngine(device='cpu')
assert eng.active_backend == 'onnx', eng.active_backend
assert eng.hardware.get('torch_cuda') is False
voices = eng.list_preset_voices()
assert len(voices) == 16, f'Expected 16 voices, got {len(voices)}'
assert voices[0]['id'] == 'review_phim_nu', voices[0]
wav, sr = eng.synthesize_chunk('Xin chào, đây là kiểm thử bản cài đặt offline.', voice_mode='preset', voice_id='review_phim_nu')
assert sr == 48000 and wav.size > 10000, (sr, wav.size)
print(f'SMOKE OK: backend={eng.active_backend}, voices={len(voices)}, samples={wav.size}, sr={sr}')
"@
    & $StagePython -m pip --version
    if ($LASTEXITCODE -ne 0) {
        throw "Khong tim thay pip trong runtime\python!"
    }
    & $StagePython -c $SmokeScript
    if ($LASTEXITCODE -ne 0) {
        throw "Smoke test offline khong PyTorch that bai!"
    }
} finally {
    Pop-Location
}

# Remove any __pycache__ created during smoke test
Get-ChildItem -LiteralPath $StageDir -Directory -Recurse -Filter "__pycache__" -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue

Write-Host "[7/7] Dang bien dich bo cai dat SpeakVie-v$Version-Setup.exe (Inno Setup 6)..."
$IssPath = Join-Path $ProjectRoot "scripts\installer.iss"
& $IsccExe "/DAppVersion=$Version" "/DStageDir=$StageDir" "/DOutDir=$ResolvedOutDir" $IssPath
if ($LASTEXITCODE -ne 0) {
    throw "Bien dich Inno Setup that bai."
}

$SetupName = "SpeakVie-v$Version-Setup.exe"
$SetupPath = Join-Path $ResolvedOutDir $SetupName
if (-not (Test-Path -LiteralPath $SetupPath -PathType Leaf)) {
    throw "Khong thay file Setup dau ra: $SetupPath"
}

$Hash = (Get-FileHash -LiteralPath $SetupPath -Algorithm SHA256).Hash.ToLowerInvariant()
$ShaPath = Join-Path $ResolvedOutDir "SHA256SUMS.txt"
[System.IO.File]::WriteAllText($ShaPath, "$Hash  $SetupName`n", (New-Object System.Text.UTF8Encoding($false)))

Remove-Item -Recurse -Force -LiteralPath $StageDir

$SizeMb = [math]::Round((Get-Item -LiteralPath $SetupPath).Length / 1MB, 2)
Write-Host "Hoan tat Setup: $SetupPath ($SizeMb MB)"
Write-Host "SHA256:         $Hash"
