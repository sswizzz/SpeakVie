# SpeakVie

Ứng dụng desktop chuyển văn bản thành giọng nói (**Text-to-Speech**) và nhân bản giọng nói (**Voice Cloning**) tiếng Việt chạy **100% offline** trên Windows.

SpeakVie kết hợp giao diện native viết bằng **Rust** (`eframe 0.31` / `egui 0.31`) với tiến trình AI nền viết bằng **Python** (`VieNeu-TTS v3 Turbo`), giao tiếp qua giao thức **JSON-Lines stdin/stdout IPC** và tự động ưu tiên **GPU NVIDIA CUDA (PyTorch)** hoặc dự phòng **CPU ONNX** khi máy không có GPU.

---

## Tính năng chính

### 1. Đọc văn bản tiếng Việt offline
- Tách đoạn và chia câu tiếng Việt thông minh (`worker/text_chunker.py`), nối các đoạn bằng crossfade mượt và chuẩn hóa mức đỉnh âm lượng `-1 dBFS` (`worker/audio_stitcher.py`).
- Nhập trực tiếp văn bản hoặc mở file `.txt` (UTF-8).
- Điều chỉnh **Tốc độ** (`0.50x – 2.00x`), **Cao độ** (`-6.0` đến `+6.0` bán cung), **Nghỉ câu** (`100 – 800 ms`) và **Nghỉ đoạn** (`200 – 1200 ms`).

### 2. Đọc khớp timeline phụ đề `.srt`
- Nạp file phụ đề `.srt`, tự động loại bỏ thẻ HTML/ASS (`<i>`, `{\an8}`) và phân tích mốc thời gian từng câu (`src/srt.rs`).
- Căn chỉnh từng câu nói khớp với khung giờ trong `.srt` qua `FFmpeg` (`rubberband` hoặc `atempo` dự phòng), hỗ trợ chỉnh giới hạn **Nén tối đa** (`1.20x – 1.80x`) khi câu dài hơn khung giờ.
- Hiển thị trạng thái khớp từng dòng (`Khớp`, tốc độ đã nén `1.xx`, hoặc `Tràn`), bấm trực tiếp vào mốc thời gian trên từng câu để tua và nghe kiểm tra ngay tại vị trí đó.

### 3. Thư viện giọng miền Bắc & Nhân bản giọng nói (Voice Cloning)
- **Tab `Có sẵn`:**
  - Gồm **16 giọng miền Bắc** (`Ngọc Huyền - Vbee` cùng 15 giọng miền Bắc của VieNeu-TTS).
  - Danh sách và các mẫu nghe thử đã cache hiển thị tức thì lúc mở ứng dụng trong khi mô hình AI nạp ngầm vào GPU/CPU.
  - Hỗ trợ tìm kiếm và lọc nhanh theo nhóm: `Tất cả`, `Thuyết minh`, `Kể chuyện`, `Tin tức`, `Tự nhiên`, `Nữ`, `Nam`.
  - Mục **Mẫu Review (5)** thu gọn ở cuối tab `Có sẵn` cho phép tải thêm 5 mẫu giọng đọc/review về dùng offline khi cần.
- **Tab `Của tôi`:**
  - Tạo giọng mới từ file **video hoặc audio** (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.wav`, `.mp3`, `.m4a`, `.ogg`, `.flac`) hoặc **ghi âm trực tiếp** qua micro (`cpal`).
  - Hỗ trợ cắt chọn khoảng thời gian mẫu (`Từ ...s` đến `...s`), nghe thử trước khi lưu, phân loại thẻ phong cách, **nhập hàng loạt cả thư mục** và **Nhập / Xuất gói giọng `.json`** để tái sử dụng hoặc chia sẻ.

### 4. Trình phát sóng âm & Tab `File đã tạo`
- Thanh phát âm thanh với nút icon vector **Play / Pause / Stop**, sóng âm tương tác (bấm hoặc kéo để tua), chỉnh âm lượng, và xuất file **WAV** hoặc **MP3**.
- **Tab `File đã tạo`:** Tự động liệt kê các bản audio đã tổng hợp trong `data/outputs/` kèm phân loại (`Văn bản` / `SRT`), thời lượng, dung lượng và thời gian tạo; hỗ trợ phát lại trực tiếp, mở thư mục chứa file hoặc chọn đúng file trong Windows Explorer (`/select`), xóa từng file hoặc dọn toàn bộ (có xác nhận 2 bước).

### 5. Cửa sổ Cài đặt giao diện & hệ thống
- Tùy chỉnh trực tiếp và lưu tự động vào `data/settings.json`:
  - **Chủ đề:** `Graphite`, `Obsidian`, `Warm Dark`, `Sáng`
  - **Màu nhấn:** `Đơn sắc`, `Xanh dương`, `Xanh lá`, `Vàng`, `Đỏ`
  - **Cỡ chữ soạn thảo**, **Mật độ** (`Gọn`, `Vừa`, `Thoáng`), **Bo góc** (`0 – 12 px`)
  - **Cột giọng:** Đổi bên `Trái` / `Phải` và kéo/chỉnh độ rộng (`300 – 480 px`)
  - **Hệ thống:** Chuyển thiết bị AI (`Tự động`, `GPU`, `CPU`) và mức nén SRT tối đa.

---

## Kiến trúc & Cấu trúc dự án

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

Cấu trúc thư mục chính:

```text
.
├── Cargo.toml                  # Cấu hình & dependencies phía Rust
├── pyproject.toml              # Cấu hình môi trường Python & pytest
├── run_app.bat                 # Launcher mở nhanh bin\speak-vie.exe
├── bin/                        # Chứa file thực thi release (gitignored)
├── src/
│   ├── main.rs                 # Entry point ứng dụng eframe
│   ├── app.rs                  # Vòng lặp UI, điều phối IPC & trạng thái ứng dụng
│   ├── srt.rs                  # Bộ phân tích & định dạng file phụ đề .srt
│   ├── audio/
│   │   ├── ffmpeg.rs           # Chỉnh tốc độ/cao độ, tách audio mẫu, xuất WAV/MP3
│   │   ├── player.rs           # Phát audio (rodio) & tính sóng âm (hound)
│   │   └── recorder.rs         # Thu âm từ micro (cpal)
│   ├── sidecar/
│   │   ├── client.rs           # Quản lý tiến trình con Python .venv & luồng đọc sự kiện
│   │   └── protocol.rs         # Định nghĩa SidecarCommand / SidecarEvent (serde)
│   ├── storage/
│   │   └── voices.rs           # Lưu trữ settings, profiles, cache giọng & danh sách outputs
│   └── ui/
│       ├── theme.rs            # Bảng màu, font tiếng Việt & nút icon vector Play/Pause/Stop
│       ├── editor_panel.rs     # Tab Văn bản, SRT & File đã tạo
│       ├── voice_panel.rs      # Tab Có sẵn & Của tôi
│       ├── player_bar.rs       # Thanh phát sóng âm & nút xuất WAV/MP3
│       └── settings_window.rs  # Cửa sổ cài đặt giao diện & thiết bị AI
├── worker/
│   ├── server.py               # Sidecar server nhận lệnh JSON-Lines từ Rust
│   ├── tts_engine.py           # Adapter VieNeu-TTS (CUDA / CPU ONNX fallback, lọc giọng Bắc)
│   ├── text_chunker.py         # Chia câu & đoạn văn bản tiếng Việt
│   ├── audio_stitcher.py       # Crossfade & chuẩn hóa âm lượng
│   ├── srt_timeline.py         # Căn tốc độ từng cue SRT & ghép master track
│   ├── voice_hub.py            # Tách mẫu FFmpeg, mẫu Edge Review & đóng gói JSON
│   └── env_check.py            # Tự cấu hình eSpeak NG & biến môi trường offline cache
├── tests/                      # Bộ unit test Python (pytest)
└── data/
    ├── settings.json           # Cài đặt người dùng & giao diện
    ├── preset_voices_cache.json# Cache danh sách giọng Có sẵn để mở app tức thì
    ├── voices/                 # Vector giọng offline (custom_voices_v3.json, profiles.json)
    ├── previews/               # Audio nghe thử đã cache (gitignored)
    ├── outputs/                # File âm thanh tạo thử chưa xuất (gitignored)
    └── worker.log              # Log tiến trình Python sidecar (gitignored)
```

---

## Yêu cầu hệ thống

- **Hệ điều hành:** Windows 10 / 11 (64-bit)
- **Với bản cài đặt sẵn (`Setup.exe`):** Không cần cài đặt thêm Python hay FFmpeg — toàn bộ runtime ONNX, FFmpeg (`rubberband`) và trọng số AI **100% offline** đã được đóng gói sẵn.
- **Phần cứng:** Mặc định chạy bản nhẹ **CPU ONNX** (không cần PyTorch, không cần GPU rời). Nếu máy có GPU NVIDIA (`>= 4 GB VRAM`), có thể bật tăng tốc GPU trực tiếp trong mục **Cài đặt → Tải hỗ trợ GPU (~8,2 GB)**.
- **Dành cho lập trình viên tự build:** Cần Python `>= 3.12`, `rustup` + `cargo`, và `FFmpeg` trong `PATH`.

---

## Cài đặt nhanh (Người dùng cuối)

1. Tải **`SpeakVie-v1.1.0-Setup.exe`** từ mục [Releases](https://github.com/sswizzz/SpeakVie/releases).
2. Chạy file `Setup.exe`, làm theo hướng dẫn cài đặt rồi mở **SpeakVie** — chạy ngay **100% offline** cả giọng có sẵn lẫn nhân bản giọng.
3. *(Tùy chọn)* Nếu muốn render tốc độ cao trên GPU NVIDIA, mở **Cài đặt → Tải hỗ trợ GPU (~8,2 GB)**.

---

## Hướng dẫn build từ mã nguồn (Dành cho lập trình viên)

### 1. Chuẩn bị môi trường Python (`.venv`)

```powershell
git clone https://github.com/sswizzz/SpeakVie.git
cd SpeakVie

py -3.12 -m venv .venv
.\.venv\Scripts\Activate.ps1
python -m pip install --upgrade pip
pip install -e .
```

*(Tùy chọn)* Nếu muốn phát triển ở chế độ **GPU NVIDIA CUDA**, cài thêm `torch` & `torchaudio` CUDA trước hoặc sau khi cài:

```powershell
pip install torch==2.8.0 torchaudio==2.8.0 --index-url https://download.pytorch.org/whl/cu128
pip install transformers safetensors
```

### 2. Build ứng dụng Rust & đóng gói bộ cài đặt

```powershell
cargo build --release
New-Item -ItemType Directory -Force -Path bin | Out-Null
Copy-Item -Force target\release\speak-vie.exe bin\speak-vie.exe
```

Sau khi copy xong, khởi chạy ứng dụng bằng [run_app.bat](run_app.bat) hoặc đóng gói `Setup.exe` qua `scripts\build_setup_exe.ps1` (yêu cầu Inno Setup 6).

> **Mẹo trên Windows dùng MinGW GNU (`x86_64-pc-windows-gnu`):** Nếu đường dẫn thư mục chứa ký tự Unicode có dấu (ví dụ `Tài liệu` / OneDrive), trình liên kết `ld.exe` có thể báo lỗi ghi file thực thi. Hãy trỏ `CARGO_TARGET_DIR` sang một thư mục ASCII trước khi build:
>
> ```powershell
> $env:CARGO_TARGET_DIR = "C:\temp\speakvie-target"
> cargo +stable-x86_64-pc-windows-gnu build --release
> Copy-Item -Force "$env:CARGO_TARGET_DIR\release\speak-vie.exe" "bin\speak-vie.exe"
> ```

---

## Hướng dẫn sử dụng

### Đọc văn bản thường
1. Mở app qua [run_app.bat](run_app.bat). Ở cột giọng, chọn giọng ở tab **Có sẵn** (hoặc **Của tôi**) — bạn có thể bấm nút **Play** nhỏ bên cạnh mỗi giọng để nghe thử ngay cả khi AI đang nạp ở nền.
2. Tại tab **Văn bản**, dán nội dung hoặc bấm **Mở .txt**.
3. Chỉnh **Tốc độ**, **Cao độ**, **Nghỉ câu**, **Nghỉ đoạn** theo nhu cầu.
4. Chờ chấm trạng thái góc trên chuyển xanh (`• GPU` hoặc `• CPU`), rồi bấm **Tạo giọng**.
5. Khi xong, audio tự phát ở thanh bên dưới; bạn có thể kéo tua trên sóng âm hoặc bấm **WAV** / **MP3** để lưu file về máy.

### Đọc khớp timeline phụ đề `.srt`
1. Chuyển sang tab **SRT** và bấm **Mở .srt**.
2. Kiểm tra danh sách câu và mốc thời gian; bạn có thể sửa trực tiếp lời thoại ngay trên từng dòng nếu cần.
3. Chỉnh **Tốc độ**, **Cao độ** và mức **Nén tối đa** (`1.20x – 1.80x`).
4. Bấm **Tạo theo SRT** — công cụ sẽ đọc từng câu, tự tăng tốc vừa đủ (trong ngưỡng `Nén tối đa`) đối với các câu dài để khớp đúng mốc thời gian của file `.srt`.
5. Sau khi hoàn tất, bấm **WAV** hoặc **MP3** để xuất track âm thanh đồng bộ sẵn với video gốc.

### Thêm giọng nói riêng (Voice Cloning)
1. Mở tab **Của tôi**.
2. Bấm **+ File** để chọn một đoạn video/audio có giọng nói sạch (khuyến nghị đoạn đơn thoại rõ ràng dài khoảng 5–10 giây), hoặc bấm **Ghi âm** để thu trực tiếp từ micro.
3. Nếu mẫu dài, kéo thanh trượt **Từ / Đến** để cắt đoạn sạch nhất và bấm **Play** kiểm tra.
4. Nhập **Tên**, chọn **Loại**, rồi bấm **Lưu giọng**. AI sẽ trích xuất embedding offline để lần sau sử dụng không cần nạp lại file gốc.
5. Nếu muốn xuất/nhập giọng giữa các máy, dùng nút **Xuất** / **Nhập** (`.json`).

### Quản lý các file đã tạo
- Mở tab **File đã tạo** để xem toàn bộ bản audio đã tạo trong `data/outputs/`.
- Bấm icon **Play / Pause** để nghe lại, bấm **Thư mục** để mở Windows Explorer trỏ đúng file, bấm **Xóa** hoặc **Xóa tất cả** để giải phóng dung lượng ổ đĩa.

---

## Kiểm thử (Testing)

Chạy bộ test phía Python:

```powershell
.\.venv\Scripts\pytest -v tests/
```

Chạy bộ test phía Rust:

```powershell
cargo test
```

---

## Lưu ý & Xử lý sự cố

- **Khi mở app thấy `• Đang nạp AI...`:** Mô hình AI đang được tải vào VRAM/RAM ở tiến trình nền. Trong lúc chờ vài giây, bạn vẫn có thể duyệt, chọn giọng, nghe thử các mẫu đã cache hoặc dán văn bản/nạp `.srt`.
- **File `.srt` thời lượng quá dài (3–4+ giờ):** Nên tách nhỏ file `.srt` thành từng phần khoảng **30–60 phút** -version`.để giữ mức RAM thấp, tránh treo/lag khi dựng sóng âm và dễ quản lý tiến độ.
- **Thiếu FFmpeg hoặc eSpeak NG:** Nếu thấy cảnh báo thiếu `FFmpeg` trong app hoặc lỗi phonemizer, kiểm tra lại biến `PATH` và thử mở terminal mới chạy `ffmpeg 
- **Kiểm tra nhật ký lỗi AI Sidecar:** Toàn bộ log chi tiết của tiến trình Python được ghi tại `data/worker.log`.


---

## Giấy phép (License)

Dự án được phát hành theo giấy phép **[PolyForm Noncommercial License 1.0.0](LICENSE)** (`PolyForm-Noncommercial-1.0.0`).

- **Được phép:** Sử dụng, nghiên cứu, sửa đổi và chia sẻ miễn phí cho mục đích cá nhân, học tập, nghiên cứu hoặc phi lợi nhuận.
- **Không được phép:** Sử dụng cho mục đích thương mại, bán lại, đóng gói kinh doanh, cung cấp dịch vụ thu phí (SaaS) hoặc kiếm tiền dựa trên dự án khi chưa có sự đồng ý bằng văn bản từ tác giả.

```text
Required Notice: Copyright 2026 SswiZz (https://github.com/sswizzz/SpeakVie)
```

*Lưu ý: Các thư viện và mô hình AI bên thứ ba đi kèm giữ nguyên giấy phép gốc của từng dự án.*
