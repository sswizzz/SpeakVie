**English** | [Tiếng Việt](README.vi.md)

# SpeakVie

A **100% offline** Windows desktop application for Vietnamese **Text-to-Speech (TTS)** and **Voice Cloning**.

SpeakVie pairs a native **Rust** UI (`eframe 0.31` / `egui 0.31`) with a background **Python** AI sidecar (`VieNeu-TTS v3 Turbo`) over **JSON-Lines stdin/stdout IPC**, automatically prioritizing **NVIDIA CUDA GPU (PyTorch)** when installed or running on lightweight **CPU ONNX** out of the box.

---

## Key Features

### 1. Offline Vietnamese Text-to-Speech
- Smart Vietnamese paragraph and sentence chunking (`worker/text_chunker.py`), smooth crossfading, and `-1 dBFS` peak loudness normalization (`worker/audio_stitcher.py`).
- Type or paste text directly, or import `.txt` (UTF-8) files.
- Fine-tune **Speed** (`0.50x – 2.00x`), **Pitch** (`-6.0` to `+6.0` semitones), **Sentence pause** (`100 – 800 ms`), and **Paragraph pause** (`200 – 1200 ms`).

### 2. `.srt` Subtitle Timeline Sync
- Load `.srt` subtitle files with automatic HTML/ASS tag stripping (`<i>`, `{\an8}`) and timestamp parsing (`src/srt.rs`).
- Fit each spoken cue to its `.srt` time slot via `FFmpeg` (`rubberband` with `atempo` fallback), with configurable **Max SRT speed** (`1.20x – 1.80x`) when a cue runs longer than its slot.
- Inspect per-cue fit status (`Fit`, applied compression `1.xx`, or `Overflow`), and click any cue timestamp to seek and audition directly at that position.

### 3. Northern Vietnamese Voice Library & Voice Cloning
- **Presets Tab:**
  - Includes **16 Northern Vietnamese voices** (`Ngọc Huyền - Vbee` plus 15 VieNeu-TTS Northern voices).
  - Voice list and cached previews appear immediately on startup while the AI model loads in the background.
  - Instant search and filter pills (`All`, `Narration`, `Storytelling`, `News`, `Natural`, `Female`, `Male`).
  - A collapsible **Review Samples (5)** section at the bottom lets you download 5 extra reviewer/narration voice samples for offline use.
- **My Voices Tab:**
  - Clone a new voice from **video or audio** files (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.wav`, `.mp3`, `.m4a`, `.ogg`, `.flac`) or **record directly** from a microphone (`cpal`).
  - Trim reference segments (`From` / `To`), preview before saving, assign style tags, **batch import an entire folder**, and **Import / Export `.json` voice packs** for backup or sharing.

### 4. Interactive Waveform Player & Generated Files Tab
- Audio player bar with vector **Play / Pause / Stop** controls, interactive seekable waveform, volume slider, and **WAV** / **MP3** export.
- **Generated Files Tab:** Lists synthesized outputs in `data/outputs/` with source tags (`Text` / `SRT`), duration, file size, and timestamps; supports direct playback, revealing the file in Windows Explorer (`/select`), deleting single items, or two-step clearing of all outputs.

### 5. Bilingual UI & Appearance / System Settings
- Live-editable settings persisted automatically to `data/settings.json`:
  - **Language:** Bilingual **Tiếng Việt / English** switcher (live UI & window title switching)
  - **Theme:** `Graphite`, `Obsidian`, `Warm Dark`, `Light`
  - **Accent:** `Mono`, `Blue`, `Emerald`, `Amber`, `Rose`
  - **Editor font size**, **Density** (`Compact`, `Standard`, `Comfortable`), **Corner radius** (`0 – 12 px`)
  - **Voice panel:** Switch between `Left` / `Right` side and adjust panel width (`300 – 480 px`)
  - **System:** Switch AI device (`Auto`, `GPU`, `CPU`), install optional NVIDIA CUDA GPU acceleration, and configure max SRT speed compression.

---

## Architecture & Project Structure

```text
Rust Desktop UI (eframe / egui)
   │
   ├── Audio I/O & Post-processing (rodio, cpal, hound, ffmpeg)
   └── JSON-Lines stdin/stdout IPC ──► Python AI Sidecar (worker/server.py)
                                          ├── VieNeu-TTS v3 Turbo (CUDA / ONNX)
                                          ├── Text Chunker & Audio Stitcher
                                          ├── SRT Timeline Fitting (FFmpeg rubberband)
                                          └── Offline Voice Hub (enroll & JSON packs)
```

Repository layout:

```text
.
├── Cargo.toml                  # Rust crate manifest & dependencies
├── pyproject.toml              # Python environment & pytest configuration
├── run_app.bat                 # Quick launcher for bin\speak-vie.exe
├── bin/                        # Release executable output (gitignored)
├── src/
│   ├── main.rs                 # eframe application entry point
│   ├── app.rs                  # UI loop, IPC orchestration & app state
│   ├── srt.rs                  # .srt subtitle parser & formatter
│   ├── audio/
│   │   ├── ffmpeg.rs           # Speed/pitch processing, sample extraction, WAV/MP3 export
│   │   ├── player.rs           # Audio playback (rodio) & waveform peaks (hound)
│   │   └── recorder.rs         # Microphone recording (cpal)
│   ├── sidecar/
│   │   ├── client.rs           # Python .venv subprocess manager & event reader
│   │   └── protocol.rs         # SidecarCommand / SidecarEvent serde schema
│   ├── storage/
│   │   └── voices.rs           # Settings, voice profiles, preset cache & outputs listing
│   └── ui/
│       ├── i18n.rs             # Bilingual Tiếng Việt / English UI strings
│       ├── theme.rs            # Theme palettes, Vietnamese fonts & vector media icons
│       ├── editor_panel.rs     # Text, SRT & Generated Files tabs
│       ├── voice_panel.rs      # Presets & My Voices tabs
│       ├── player_bar.rs       # Waveform player bar & WAV/MP3 export buttons
│       └── settings_window.rs  # Appearance & AI device settings window
├── worker/
│   ├── server.py               # JSON-Lines stdin/stdout AI sidecar server
│   ├── tts_engine.py           # VieNeu-TTS adapter (CUDA / CPU ONNX fallback, Northern filter)
│   ├── text_chunker.py         # Vietnamese sentence & paragraph splitter
│   ├── audio_stitcher.py       # Crossfade & loudness normalization
│   ├── srt_timeline.py         # Per-cue SRT time fitting & master track assembly
│   ├── voice_hub.py            # FFmpeg sample prep, Edge Review templates & JSON packs
│   └── env_check.py            # eSpeak NG & offline cache environment setup
├── tests/                      # Python unit test suite (pytest)
└── data/
    ├── settings.json           # User & UI settings
    ├── preset_voices_cache.json# Cached preset list for instant startup
    ├── voices/                 # Offline voice embeddings (custom_voices_v3.json, profiles.json)
    ├── previews/               # Cached voice preview WAVs (gitignored)
    ├── outputs/                # Synthesized audio outputs (gitignored)
    └── worker.log              # Python sidecar log (gitignored)
```

---

## System Requirements

- **OS:** Windows 10 / 11 (64-bit)
- **Installer (`Setup.exe`):** No Python or FFmpeg setup needed — the lean ONNX runtime, FFmpeg (`rubberband`), and AI weights are bundled **100% offline**.
- **Hardware:** Runs out of the box on lightweight **CPU ONNX** (no PyTorch or discrete GPU required). On machines with an NVIDIA GPU (`>= 4 GB VRAM`), you can optionally enable GPU acceleration in **Settings → Download GPU Support (~8.2 GB)**.
- **Building from source:** Requires Python `>= 3.12`, `rustup` + `cargo`, and `FFmpeg` on `PATH`.

---

## Quick Install (End Users)

1. Download **`SpeakVie-v1.2.0-Setup.exe`** from [**Releases**](https://github.com/sswizzz/SpeakVie/releases).
2. Run the installer, follow the setup wizard, and launch **SpeakVie** — both preset voices and voice cloning work **100% offline**.
3. *(Optional)* For faster synthesis on an NVIDIA GPU, open **Settings → Download GPU Support (~8.2 GB)**.

---

## Build from Source (Developers)

### 1. Set up the Python Environment (`.venv`)

```powershell
git clone https://github.com/sswizzz/SpeakVie.git
cd SpeakVie

py -3.12 -m venv .venv
.\.venv\Scripts\Activate.ps1
python -m pip install --upgrade pip
pip install -e .
```

*(Optional)* To develop with **NVIDIA CUDA GPU** acceleration, install CUDA `torch` & `torchaudio`:

```powershell
pip install torch==2.8.0 torchaudio==2.8.0 --index-url https://download.pytorch.org/whl/cu128
pip install transformers safetensors
```

### 2. Build the Rust App & Package the Installer

```powershell
cargo build --release
New-Item -ItemType Directory -Force -Path bin | Out-Null
Copy-Item -Force target\release\speak-vie.exe bin\speak-vie.exe
```

Launch the app via [run_app.bat](run_app.bat) or build the installer using `scripts\build_setup_exe.ps1` (requires Inno Setup 6).

> **Tip for Windows MinGW GNU (`x86_64-pc-windows-gnu`):** If your repo path contains accented Unicode characters (e.g., `OneDrive\Tài liệu\...`), `ld.exe` may fail to write the output binary. Point `CARGO_TARGET_DIR` to an ASCII path before building:
>
> ```powershell
> $env:CARGO_TARGET_DIR = "C:\temp\speakvie-target"
> cargo +stable-x86_64-pc-windows-gnu build --release
> Copy-Item -Force "$env:CARGO_TARGET_DIR\release\speak-vie.exe" "bin\speak-vie.exe"
> ```

---

## Usage Guide

### Plain Text Synthesis
1. Launch the app via [run_app.bat](run_app.bat). Choose a voice from **Presets** (or **My Voices**) — you can click the small **Play** icon next to any voice to preview it even while the AI engine loads in the background.
2. In the **Text** tab, paste your text or click **Open .txt**.
3. Adjust **Speed**, **Pitch**, **Sentence pause**, and **Paragraph pause** as needed.
4. Wait for the top-right status indicator to turn green (`• GPU` or `• CPU`), then click **Generate**.
5. Once complete, audio plays automatically in the bottom player bar; scrub the waveform or click **WAV** / **MP3** to export.

### `.srt` Subtitle Timeline Sync
1. Switch to the **SRT** tab and click **Open .srt**.
2. Review the cue list and timestamps; you can edit any cue's text inline if needed.
3. Adjust **Speed**, **Pitch**, and **Max SRT speed** (`1.20x – 1.80x`).
4. Click **Generate SRT** — SpeakVie synthesizes each cue and speeds up longer lines within your `Max SRT speed` limit to fit the subtitle slots.
5. Export the synchronized audio track as **WAV** or **MP3**.

### Custom Voice Cloning
1. Open the **My Voices** tab.
2. Click **+ File** to pick a clean speech video/audio clip (5–10 seconds of clear single-speaker audio recommended), or click **Record** to capture from your microphone.
3. Use the **From / To** sliders to trim the cleanest segment and click **Play** to check it.
4. Enter a **Name**, pick a **Style**, and click **Save voice** to enroll the offline embedding.
5. Use **Export** / **Import** (`.json`) to share or back up cloned voices across machines.

### Managing Generated Files
- Open the **Generated Files** tab to inspect all synthesized tracks in `data/outputs/`.
- Click **Play / Pause** to audition, **Folder** to highlight the file in Windows Explorer, or **Delete** / **Clear all** to free disk space.

---

## Testing

Run the Python test suite:

```powershell
.\.venv\Scripts\pytest -v tests/
```

Run the Rust test suite:

```powershell
cargo test
```

---

## Troubleshooting

- **App shows `• Loading AI...` on launch:** The AI model is loading into VRAM/RAM in the background. While waiting a few seconds, you can still browse voices, play cached previews, or prepare text / `.srt` files.
- **Very long `.srt` files (3–4+ hours):** Split long `.srt` files into **30–60 minute** parts to keep memory usage low, avoid waveform UI lag, and manage progress easily.
- **Missing FFmpeg or eSpeak NG:** If the app warns that `FFmpeg` is missing or phonemization fails, verify your `PATH` and run `ffmpeg -version` in a fresh terminal.
- **Inspecting AI Sidecar Logs:** Detailed Python sidecar logs are written to `data/worker.log`.

---

## License

This project is licensed under the [GNU Affero General Public License v3.0 (AGPL-3.0)](LICENSE).
