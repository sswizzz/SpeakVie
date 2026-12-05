#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLang {
    Vi,
    En,
}

impl AppLang {
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Self::En,
            _ => Self::Vi,
        }
    }

    pub fn as_code(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }
}

pub struct Strings {
    // Window & Header
    pub window_title: &'static str,
    pub nav_settings: &'static str,
    pub status_loading_ai: &'static str,
    pub status_loading_gpu: &'static str,
    pub status_switching: &'static str,
    pub status_installing_gpu: &'static str,
    pub status_gpu: &'static str,
    pub status_cpu: &'static str,
    pub hw_tip_offline: &'static str,

    // Settings window
    pub settings_title: &'static str,
    pub sec_appearance: &'static str,
    pub lbl_language: &'static str,
    pub lbl_theme: &'static str,
    pub theme_light: &'static str,
    pub lbl_accent: &'static str,
    pub accent_mono: &'static str,
    pub accent_blue: &'static str,
    pub accent_emerald: &'static str,
    pub accent_amber: &'static str,
    pub accent_rose: &'static str,
    pub lbl_font_size: &'static str,
    pub lbl_density: &'static str,
    pub density_compact: &'static str,
    pub density_standard: &'static str,
    pub density_comfortable: &'static str,
    pub lbl_corner_radius: &'static str,
    pub lbl_voice_panel: &'static str,
    pub side_right: &'static str,
    pub side_left: &'static str,
    pub lbl_panel_width: &'static str,
    pub sec_system: &'static str,
    pub lbl_ai_device: &'static str,
    pub device_auto: &'static str,
    pub tip_cuda_missing: &'static str,
    pub lbl_gpu_accel: &'static str,
    pub gpu_info_none: &'static str,
    pub gpu_installing: &'static str,
    pub btn_confirm_gpu_dl: &'static str,
    pub btn_cancel: &'static str,
    pub btn_download_gpu: &'static str,
    pub tip_download_gpu: &'static str,
    pub lbl_max_srt_speed: &'static str,
    pub btn_defaults: &'static str,
    pub btn_close: &'static str,

    // Editor panel
    pub tab_text: &'static str,
    pub tab_srt: &'static str,
    pub tab_outputs: &'static str,
    pub btn_clear: &'static str,
    pub btn_open_txt: &'static str,
    pub btn_open_srt: &'static str,
    pub btn_confirm_delete_all: &'static str,
    pub btn_clear_all: &'static str,
    pub btn_refresh: &'static str,
    pub btn_open_folder: &'static str,
    pub hint_enter_text: &'static str,
    pub lbl_speed: &'static str,
    pub lbl_pitch: &'static str,
    pub btn_reset: &'static str,
    pub lbl_sentence_pause: &'static str,
    pub lbl_paragraph_pause: &'static str,
    pub btn_generate: &'static str,
    pub btn_reapply_speed_pitch: &'static str,
    pub btn_pick_srt: &'static str,
    pub cue_exact: &'static str,
    pub cue_overflow: &'static str,
    pub btn_generate_srt: &'static str,
    pub empty_outputs: &'static str,
    pub tag_text: &'static str,
    pub btn_delete: &'static str,
    pub btn_folder: &'static str,
    pub tip_reveal_explorer: &'static str,
    pub tip_pause: &'static str,
    pub tip_play: &'static str,

    // Voice panel
    pub tab_presets: &'static str,
    pub tab_my_voices: &'static str,
    pub loading_presets: &'static str,
    pub hint_search_voice: &'static str,
    pub filter_all: &'static str,
    pub filter_narration: &'static str,
    pub filter_story: &'static str,
    pub filter_news: &'static str,
    pub filter_natural: &'static str,
    pub filter_female: &'static str,
    pub filter_male: &'static str,
    pub empty_filtered_voices: &'static str,
    pub tip_stop: &'static str,
    pub tip_preview: &'static str,
    pub tip_preview_sample: &'static str,
    pub review_samples_header: &'static str,
    pub lbl_downloaded: &'static str,
    pub btn_download: &'static str,
    pub btn_add_file: &'static str,
    pub tip_add_file: &'static str,
    pub btn_record: &'static str,
    pub btn_batch_folder: &'static str,
    pub tip_batch_folder: &'static str,
    pub btn_import: &'static str,
    pub tip_import_pack: &'static str,
    pub btn_export: &'static str,
    pub tip_export_pack: &'static str,
    pub lbl_from: &'static str,
    pub lbl_to: &'static str,
    pub lbl_name: &'static str,
    pub hint_voice_name: &'static str,
    pub lbl_style: &'static str,
    pub btn_save_voice: &'static str,
    pub empty_cloned_voices: &'static str,
    pub style_review: &'static str,
    pub style_dubbing: &'static str,
    pub style_story: &'static str,
    pub style_deep_male: &'static str,
    pub style_fast_female: &'static str,
    pub style_natural: &'static str,
    pub rev_nu_hoat_ngon_name: &'static str,
    pub rev_nu_hoat_ngon_desc: &'static str,
    pub rev_nu_ke_chuyen_name: &'static str,
    pub rev_nu_ke_chuyen_desc: &'static str,
    pub rev_nam_tin_tuc_name: &'static str,
    pub rev_nam_tin_tuc_desc: &'static str,
    pub rev_nam_tram_name: &'static str,
    pub rev_nam_tram_desc: &'static str,
    pub rev_nam_kich_tinh_name: &'static str,
    pub rev_nam_kich_tinh_desc: &'static str,

    // Player bar
    pub empty_waveform: &'static str,
    pub lbl_volume: &'static str,

    // App toasts, errors & file dialogs
    pub warn_no_ffmpeg: &'static str,
    pub err_open_folder_unsupported: &'static str,
    pub err_no_voice_selected: &'static str,
    pub err_no_clone_selected: &'static str,
    pub err_clone_not_found: &'static str,
    pub err_empty_text: &'static str,
    pub err_no_srt: &'static str,
    pub err_sidecar_not_running: &'static str,
    pub msg_processing: &'static str,
    pub msg_processing_srt: &'static str,
    pub msg_recording: &'static str,
    pub msg_cancelled: &'static str,
    pub msg_voice_deleted: &'static str,
    pub msg_file_deleted: &'static str,
    pub err_file_missing: &'static str,
    pub msg_gpu_installed: &'static str,
    pub msg_importing_folder: &'static str,
    pub msg_importing_pack: &'static str,
    pub msg_exporting_pack: &'static str,
    pub filter_media_label: &'static str,
    pub filter_text_label: &'static str,
    pub filter_srt_label: &'static str,
    pub default_new_voice_name: &'static str,
    pub default_recording_prefix: &'static str,
}

static VI: Strings = Strings {
    window_title: "SpeakVie — TTS Tiếng Việt & Voice Cloning Offline",
    nav_settings: "Cài đặt",
    status_loading_ai: "Đang nạp AI...",
    status_loading_gpu: "Đang nạp GPU...",
    status_switching: "Đang chuyển...",
    status_installing_gpu: "Đang cài GPU...",
    status_gpu: "GPU",
    status_cpu: "CPU",
    hw_tip_offline: "Chạy Offline trên máy",

    settings_title: "Cài đặt",
    sec_appearance: "Giao diện",
    lbl_language: "Ngôn ngữ",
    lbl_theme: "Chủ đề",
    theme_light: "Sáng",
    lbl_accent: "Màu nhấn",
    accent_mono: "Đơn sắc",
    accent_blue: "Xanh dương",
    accent_emerald: "Xanh lá",
    accent_amber: "Vàng",
    accent_rose: "Đỏ",
    lbl_font_size: "Cỡ chữ",
    lbl_density: "Mật độ",
    density_compact: "Gọn",
    density_standard: "Vừa",
    density_comfortable: "Thoáng",
    lbl_corner_radius: "Bo góc",
    lbl_voice_panel: "Cột giọng",
    side_right: "Bên phải",
    side_left: "Bên trái",
    lbl_panel_width: "Độ rộng cột",
    sec_system: "Hệ thống",
    lbl_ai_device: "Thiết bị AI",
    device_auto: "Tự động",
    tip_cuda_missing: "Chưa cài PyTorch CUDA — bấm nút Tải hỗ trợ GPU bên dưới",
    lbl_gpu_accel: "Tăng tốc GPU",
    gpu_info_none: "Đang chạy bản nhẹ CPU ONNX (không cài PyTorch)",
    gpu_installing: "Đang tải & cài hỗ trợ GPU CUDA (~8,2 GB)...",
    btn_confirm_gpu_dl: "Xác nhận tải ~8,2 GB?",
    btn_cancel: "Hủy",
    btn_download_gpu: "Tải hỗ trợ GPU (~8,2 GB)",
    tip_download_gpu: "Tải PyTorch CUDA (~8,2 GB) để chạy bằng GPU NVIDIA",
    lbl_max_srt_speed: "Nén SRT tối đa",
    btn_defaults: "Mặc định",
    btn_close: "Đóng",

    tab_text: "Văn bản",
    tab_srt: "SRT",
    tab_outputs: "File đã tạo",
    btn_clear: "Xóa",
    btn_open_txt: "Mở .txt",
    btn_open_srt: "Mở .srt",
    btn_confirm_delete_all: "Xác nhận xóa?",
    btn_clear_all: "Xóa tất cả",
    btn_refresh: "Làm mới",
    btn_open_folder: "Mở thư mục",
    hint_enter_text: "Nhập văn bản...",
    lbl_speed: "Tốc độ",
    lbl_pitch: "Cao độ",
    btn_reset: "Đặt lại",
    lbl_sentence_pause: "Nghỉ câu",
    lbl_paragraph_pause: "Nghỉ đoạn",
    btn_generate: "Tạo giọng",
    btn_reapply_speed_pitch: "Áp dụng tốc độ/cao độ",
    btn_pick_srt: "Chọn file .srt",
    cue_exact: "Khớp",
    cue_overflow: "Tràn",
    btn_generate_srt: "Tạo theo SRT",
    empty_outputs: "Chưa có file nào được tạo.",
    tag_text: "Văn bản",
    btn_delete: "Xóa",
    btn_folder: "Thư mục",
    tip_reveal_explorer: "Mở vị trí file trong Explorer",
    tip_pause: "Tạm dừng",
    tip_play: "Phát",

    tab_presets: "Có sẵn",
    tab_my_voices: "Của tôi",
    loading_presets: "Đang nạp danh sách giọng...",
    hint_search_voice: "Tìm giọng...",
    filter_all: "Tất cả",
    filter_narration: "Thuyết minh",
    filter_story: "Kể chuyện",
    filter_news: "Tin tức",
    filter_natural: "Tự nhiên",
    filter_female: "Nữ",
    filter_male: "Nam",
    empty_filtered_voices: "Không có giọng phù hợp.",
    tip_stop: "Dừng",
    tip_preview: "Nghe thử",
    tip_preview_sample: "Nghe thử mẫu",
    review_samples_header: "Mẫu Review (5)",
    lbl_downloaded: "Đã tải",
    btn_download: "Tải",
    btn_add_file: "+ File",
    tip_add_file: "Chọn video (.mp4, .mov...) hoặc audio (.wav, .mp3, .m4a)",
    btn_record: "Ghi âm",
    btn_batch_folder: "Thư mục",
    tip_batch_folder: "Nhập hàng loạt video/audio từ một thư mục",
    btn_import: "Nhập",
    tip_import_pack: "Nhập gói giọng .json",
    btn_export: "Xuất",
    tip_export_pack: "Xuất thành gói giọng .json",
    lbl_from: "Từ",
    lbl_to: "Đến",
    lbl_name: "Tên",
    hint_voice_name: "Tên giọng...",
    lbl_style: "Loại",
    btn_save_voice: "Lưu giọng",
    empty_cloned_voices: "Chưa có giọng nào. Bấm “+ File” hoặc “Ghi âm” để thêm giọng mẫu.",
    style_review: "Review phim",
    style_dubbing: "Lồng tiếng",
    style_story: "Kể chuyện",
    style_deep_male: "Nam trầm",
    style_fast_female: "Nữ hoạt ngôn",
    style_natural: "Tự nhiên",
    rev_nu_hoat_ngon_name: "Nữ Review Hoạt Ngôn",
    rev_nu_hoat_ngon_desc: "Nhịp nhanh",
    rev_nu_ke_chuyen_name: "Nữ Kể Chuyện Phim",
    rev_nu_ke_chuyen_desc: "Tông ấm",
    rev_nam_tin_tuc_name: "Nam Review Tin Tức",
    rev_nam_tin_tuc_desc: "Rõ ràng",
    rev_nam_tram_name: "Nam Trầm Review Phim",
    rev_nam_tram_desc: "Trầm ấm",
    rev_nam_kich_tinh_name: "Nam Lồng Tiếng Kịch Tính",
    rev_nam_kich_tinh_desc: "Cao trào",

    empty_waveform: "Chưa có âm thanh",
    lbl_volume: "Âm",

    warn_no_ffmpeg: "Thiếu FFmpeg trong PATH — không thể chỉnh tốc độ/cao độ hoặc xuất MP3.",
    err_open_folder_unsupported: "Chỉ hỗ trợ mở Explorer trên Windows.",
    err_no_voice_selected: "Chưa chọn giọng đọc.",
    err_no_clone_selected: "Chưa chọn giọng trong mục Của tôi.",
    err_clone_not_found: "Không tìm thấy giọng đã chọn.",
    err_empty_text: "Vui lòng nhập văn bản.",
    err_no_srt: "Chưa có phụ đề .srt.",
    err_sidecar_not_running: "AI sidecar chưa chạy.",
    msg_processing: "Đang xử lý...",
    msg_processing_srt: "Đang xử lý SRT...",
    msg_recording: "Đang ghi âm...",
    msg_cancelled: "Đã hủy.",
    msg_voice_deleted: "Đã xóa giọng.",
    msg_file_deleted: "Đã xóa file.",
    err_file_missing: "File không còn tồn tại.",
    msg_gpu_installed: "Đã cài hỗ trợ GPU CUDA, đang nạp lại AI...",
    msg_importing_folder: "Đang nhập thư mục...",
    msg_importing_pack: "Đang nhập gói .json...",
    msg_exporting_pack: "Đang xuất gói .json...",
    filter_media_label: "Video & Âm thanh",
    filter_text_label: "Văn bản",
    filter_srt_label: "Phụ đề SRT",
    default_new_voice_name: "Giọng mới",
    default_recording_prefix: "Ghi âm",
};

static EN: Strings = Strings {
    window_title: "SpeakVie — Offline Vietnamese TTS & Voice Cloning",
    nav_settings: "Settings",
    status_loading_ai: "Loading AI...",
    status_loading_gpu: "Loading GPU...",
    status_switching: "Switching...",
    status_installing_gpu: "Installing GPU...",
    status_gpu: "GPU",
    status_cpu: "CPU",
    hw_tip_offline: "Running offline locally",

    settings_title: "Settings",
    sec_appearance: "Appearance",
    lbl_language: "Language",
    lbl_theme: "Theme",
    theme_light: "Light",
    lbl_accent: "Accent",
    accent_mono: "Mono",
    accent_blue: "Blue",
    accent_emerald: "Emerald",
    accent_amber: "Amber",
    accent_rose: "Rose",
    lbl_font_size: "Font size",
    lbl_density: "Density",
    density_compact: "Compact",
    density_standard: "Standard",
    density_comfortable: "Comfortable",
    lbl_corner_radius: "Corner radius",
    lbl_voice_panel: "Voice panel",
    side_right: "Right",
    side_left: "Left",
    lbl_panel_width: "Panel width",
    sec_system: "System",
    lbl_ai_device: "AI Device",
    device_auto: "Auto",
    tip_cuda_missing: "PyTorch CUDA not installed — click Download GPU Support below",
    lbl_gpu_accel: "GPU Acceleration",
    gpu_info_none: "Running lightweight CPU ONNX (no PyTorch)",
    gpu_installing: "Downloading & installing CUDA GPU support (~8.2 GB)...",
    btn_confirm_gpu_dl: "Confirm ~8.2 GB download?",
    btn_cancel: "Cancel",
    btn_download_gpu: "Download GPU Support (~8.2 GB)",
    tip_download_gpu: "Download PyTorch CUDA (~8.2 GB) to accelerate with NVIDIA GPU",
    lbl_max_srt_speed: "Max SRT speed",
    btn_defaults: "Defaults",
    btn_close: "Close",

    tab_text: "Text",
    tab_srt: "SRT",
    tab_outputs: "Generated Files",
    btn_clear: "Clear",
    btn_open_txt: "Open .txt",
    btn_open_srt: "Open .srt",
    btn_confirm_delete_all: "Confirm delete?",
    btn_clear_all: "Clear all",
    btn_refresh: "Refresh",
    btn_open_folder: "Open folder",
    hint_enter_text: "Enter text...",
    lbl_speed: "Speed",
    lbl_pitch: "Pitch",
    btn_reset: "Reset",
    lbl_sentence_pause: "Sentence pause",
    lbl_paragraph_pause: "Paragraph pause",
    btn_generate: "Generate",
    btn_reapply_speed_pitch: "Apply speed/pitch",
    btn_pick_srt: "Open .srt file",
    cue_exact: "Fit",
    cue_overflow: "Overflow",
    btn_generate_srt: "Generate SRT",
    empty_outputs: "No generated files yet.",
    tag_text: "Text",
    btn_delete: "Delete",
    btn_folder: "Folder",
    tip_reveal_explorer: "Show file in Explorer",
    tip_pause: "Pause",
    tip_play: "Play",

    tab_presets: "Presets",
    tab_my_voices: "My Voices",
    loading_presets: "Loading voice list...",
    hint_search_voice: "Search voices...",
    filter_all: "All",
    filter_narration: "Narration",
    filter_story: "Storytelling",
    filter_news: "News",
    filter_natural: "Natural",
    filter_female: "Female",
    filter_male: "Male",
    empty_filtered_voices: "No matching voices.",
    tip_stop: "Stop",
    tip_preview: "Preview",
    tip_preview_sample: "Preview sample",
    review_samples_header: "Review Samples (5)",
    lbl_downloaded: "Saved",
    btn_download: "Download",
    btn_add_file: "+ File",
    tip_add_file: "Select video (.mp4, .mov...) or audio (.wav, .mp3, .m4a)",
    btn_record: "Record",
    btn_batch_folder: "Folder",
    tip_batch_folder: "Batch import video/audio files from a folder",
    btn_import: "Import",
    tip_import_pack: "Import .json voice pack",
    btn_export: "Export",
    tip_export_pack: "Export as .json voice pack",
    lbl_from: "From",
    lbl_to: "To",
    lbl_name: "Name",
    hint_voice_name: "Voice name...",
    lbl_style: "Style",
    btn_save_voice: "Save voice",
    empty_cloned_voices: "No voices yet. Click \"+ File\" or \"Record\" to add a voice sample.",
    style_review: "Movie review",
    style_dubbing: "Dubbing",
    style_story: "Storytelling",
    style_deep_male: "Deep male",
    style_fast_female: "Fast female",
    style_natural: "Natural",
    rev_nu_hoat_ngon_name: "Female Fast-paced Reviewer",
    rev_nu_hoat_ngon_desc: "Fast pace",
    rev_nu_ke_chuyen_name: "Female Movie Storyteller",
    rev_nu_ke_chuyen_desc: "Warm tone",
    rev_nam_tin_tuc_name: "Male News Reviewer",
    rev_nam_tin_tuc_desc: "Clear & crisp",
    rev_nam_tram_name: "Deep Male Reviewer",
    rev_nam_tram_desc: "Deep & warm",
    rev_nam_kich_tinh_name: "Dramatic Male Dubber",
    rev_nam_kich_tinh_desc: "High intensity",

    empty_waveform: "No audio loaded",
    lbl_volume: "Vol",

    warn_no_ffmpeg: "FFmpeg not found in PATH — speed/pitch adjustment and MP3 export are unavailable.",
    err_open_folder_unsupported: "Opening Explorer is only supported on Windows.",
    err_no_voice_selected: "No voice selected.",
    err_no_clone_selected: "No voice selected in My Voices.",
    err_clone_not_found: "Selected voice not found.",
    err_empty_text: "Please enter some text.",
    err_no_srt: "No .srt subtitles loaded.",
    err_sidecar_not_running: "AI sidecar is not running.",
    msg_processing: "Processing...",
    msg_processing_srt: "Processing SRT...",
    msg_recording: "Recording...",
    msg_cancelled: "Cancelled.",
    msg_voice_deleted: "Voice deleted.",
    msg_file_deleted: "File deleted.",
    err_file_missing: "File no longer exists.",
    msg_gpu_installed: "CUDA GPU support installed, reloading AI...",
    msg_importing_folder: "Importing folder...",
    msg_importing_pack: "Importing .json pack...",
    msg_exporting_pack: "Exporting .json pack...",
    filter_media_label: "Video & Audio",
    filter_text_label: "Text files",
    filter_srt_label: "SRT Subtitles",
    default_new_voice_name: "New voice",
    default_recording_prefix: "Recording",
};

pub fn strings(lang: AppLang) -> &'static Strings {
    match lang {
        AppLang::Vi => &VI,
        AppLang::En => &EN,
    }
}

impl Strings {
    fn is_en(&self) -> bool {
        self.btn_close == "Close"
    }

    pub fn hw_tip(&self, gpu_name: Option<&str>, vram_mb: Option<u64>) -> String {
        match (gpu_name, vram_mb) {
            (Some(name), Some(vram)) => {
                if self.is_en() {
                    format!("Offline • {name} ({vram} MB VRAM)")
                } else {
                    format!("Chạy Offline • {name} ({vram} MB VRAM)")
                }
            }
            _ => self.hw_tip_offline.to_string(),
        }
    }

    pub fn gpu_detected_info(&self, gpu_name: Option<&str>) -> String {
        match gpu_name {
            Some(name) => {
                if self.is_en() {
                    format!("Running CPU ONNX • Detected {name}")
                } else {
                    format!("Đang chạy CPU ONNX • Phát hiện {name}")
                }
            }
            None => self.gpu_info_none.to_string(),
        }
    }

    pub fn theme_label(&self, id: &str) -> &'static str {
        match id {
            "graphite" => "Graphite",
            "obsidian" => "Obsidian",
            "warm_dark" => "Warm Dark",
            "light" => self.theme_light,
            _ => "Graphite",
        }
    }

    pub fn accent_label(&self, id: &str) -> &'static str {
        match id {
            "mono" => self.accent_mono,
            "blue" => self.accent_blue,
            "emerald" => self.accent_emerald,
            "amber" => self.accent_amber,
            "rose" => self.accent_rose,
            _ => self.accent_mono,
        }
    }

    pub fn density_label(&self, id: &str) -> &'static str {
        match id {
            "compact" => self.density_compact,
            "standard" => self.density_standard,
            "comfortable" => self.density_comfortable,
            _ => self.density_standard,
        }
    }

    pub fn device_label(&self, id: &str) -> &'static str {
        match id {
            "auto" => self.device_auto,
            "cuda" => "GPU",
            "cpu" => "CPU",
            _ => self.device_auto,
        }
    }

    pub fn preset_filter_label(&self, filter_id: &str) -> &'static str {
        match filter_id {
            "Tất cả" => self.filter_all,
            "Thuyết minh" => self.filter_narration,
            "Kể chuyện" => self.filter_story,
            "Tin tức" => self.filter_news,
            "Tự nhiên" => self.filter_natural,
            "Nữ" => self.filter_female,
            "Nam" => self.filter_male,
            _ => self.filter_all,
        }
    }

    pub fn style_tag_label<'a>(&self, tag: &'a str) -> &'a str {
        match tag {
            "Review phim" => self.style_review,
            "Lồng tiếng" => self.style_dubbing,
            "Kể chuyện" => self.style_story,
            "Nam trầm" => self.style_deep_male,
            "Nữ hoạt ngôn" => self.style_fast_female,
            "Tự nhiên" => self.style_natural,
            other => other,
        }
    }

    pub fn review_template_label(&self, tpl_id: &str) -> (&'static str, &'static str) {
        match tpl_id {
            "review_nu_hoat_ngon" => (self.rev_nu_hoat_ngon_name, self.rev_nu_hoat_ngon_desc),
            "review_nu_ke_chuyen" => (self.rev_nu_ke_chuyen_name, self.rev_nu_ke_chuyen_desc),
            "review_nam_tin_tuc" => (self.rev_nam_tin_tuc_name, self.rev_nam_tin_tuc_desc),
            "review_nam_tram" => (self.rev_nam_tram_name, self.rev_nam_tram_desc),
            "review_nam_kich_tinh" => (self.rev_nam_kich_tinh_name, self.rev_nam_kich_tinh_desc),
            _ => ("", ""),
        }
    }

    pub fn text_stats(&self, words: usize, chars: usize) -> String {
        if self.is_en() {
            format!("{words} words  •  {chars} chars")
        } else {
            format!("{words} từ  •  {chars} ký tự")
        }
    }

    pub fn srt_summary(&self, file_title: &str, total_formatted: &str, overflow_count: usize) -> String {
        if overflow_count > 0 {
            if self.is_en() {
                format!("{file_title}  •  {total_formatted}  •  {overflow_count} overflowed")
            } else {
                format!("{file_title}  •  {total_formatted}  •  {overflow_count} tràn")
            }
        } else {
            format!("{file_title}  •  {total_formatted}")
        }
    }

    pub fn outputs_summary(&self, count: usize, total_size: &str) -> String {
        if self.is_en() {
            format!("{count} files  •  {total_size}")
        } else {
            format!("{count} file  •  {total_size}")
        }
    }

    pub fn stop_recording_label(&self, elapsed_sec: f32) -> String {
        if self.is_en() {
            format!("Stop ({elapsed_sec:.1}s)")
        } else {
            format!("Dừng ({elapsed_sec:.1}s)")
        }
    }

    pub fn sample_duration_label(&self, duration_sec: f32) -> String {
        if self.is_en() {
            format!("Sample ({duration_sec:.1}s)")
        } else {
            format!("Mẫu ({duration_sec:.1}s)")
        }
    }

    pub fn msg_done_chunks(&self, chunks_count: usize) -> String {
        if self.is_en() {
            format!("Done ({chunks_count} chunks).")
        } else {
            format!("Xong ({chunks_count} đoạn).")
        }
    }

    pub fn msg_done_srt(&self, duration_sec: f32, overflowed: usize) -> String {
        if overflowed > 0 {
            if self.is_en() {
                format!("SRT done ({duration_sec:.1}s, {overflowed} overflowed).")
            } else {
                format!("Xong SRT ({duration_sec:.1}s, {overflowed} câu tràn).")
            }
        } else if self.is_en() {
            format!("SRT done ({duration_sec:.1}s).")
        } else {
            format!("Xong SRT ({duration_sec:.1}s).")
        }
    }

    pub fn msg_playing_voice(&self, voice_id: &str) -> String {
        if self.is_en() {
            format!("Playing: {voice_id}")
        } else {
            format!("Đang phát: {voice_id}")
        }
    }

    pub fn msg_added_preset(&self, name: &str) -> String {
        if self.is_en() {
            format!("Added to Presets: {name}")
        } else {
            format!("Đã tải vào Có sẵn: {name}")
        }
    }

    pub fn msg_saved_voice(&self, name: &str) -> String {
        if self.is_en() {
            format!("Saved voice \"{name}\".")
        } else {
            format!("Đã lưu giọng “{name}”.")
        }
    }

    pub fn msg_imported_voices(&self, count: usize) -> String {
        if self.is_en() {
            format!("Imported {count} voices.")
        } else {
            format!("Đã nhập {count} giọng.")
        }
    }

    pub fn msg_exported_pack(&self, count: usize, output_path: &str) -> String {
        if self.is_en() {
            format!("Exported {count} voices: {output_path}")
        } else {
            format!("Đã xuất {count} giọng: {output_path}")
        }
    }

    pub fn msg_loaded_sample(&self, dur: f32) -> String {
        if self.is_en() {
            format!("Loaded sample ({dur:.1}s).")
        } else {
            format!("Đã nạp mẫu ({dur:.1}s).")
        }
    }

    pub fn msg_recorded_sample(&self, dur: f32) -> String {
        if self.is_en() {
            format!("Recorded ({dur:.1}s).")
        } else {
            format!("Đã ghi xong ({dur:.1}s).")
        }
    }

    pub fn msg_saving_voice(&self, name: &str) -> String {
        if self.is_en() {
            format!("Saving: {name}...")
        } else {
            format!("Đang lưu: {name}...")
        }
    }

    pub fn msg_downloading_template(&self, template_id: &str) -> String {
        if self.is_en() {
            format!("Downloading {template_id}...")
        } else {
            format!("Đang tải {template_id}...")
        }
    }

    pub fn msg_exported_audio(&self, path_display: std::path::Display<'_>) -> String {
        if self.is_en() {
            format!("Exported: {path_display}")
        } else {
            format!("Đã xuất: {path_display}")
        }
    }

    pub fn msg_opened_srt(&self, name: &str, count: usize) -> String {
        if self.is_en() {
            format!("Opened {name} ({count} cues).")
        } else {
            format!("Đã mở {name} ({count} câu).")
        }
    }

    pub fn msg_deleted_files(&self, count: usize) -> String {
        if self.is_en() {
            format!("Deleted {count} files.")
        } else {
            format!("Đã xóa {count} file.")
        }
    }

    pub fn err_open_folder(&self, err: &str) -> String {
        if self.is_en() {
            format!("Cannot open folder: {err}")
        } else {
            format!("Không thể mở thư mục: {err}")
        }
    }

    pub fn err_open_explorer(&self, err: &str) -> String {
        if self.is_en() {
            format!("Cannot open Explorer: {err}")
        } else {
            format!("Không thể mở Explorer: {err}")
        }
    }

    pub fn err_read_txt(&self, err: &str) -> String {
        if self.is_en() {
            format!("Failed to read .txt (UTF-8): {err}")
        } else {
            format!("Lỗi đọc .txt (UTF-8): {err}")
        }
    }

    pub fn err_read_srt(&self, err: &str) -> String {
        if self.is_en() {
            format!("Failed to read .srt (UTF-8): {err}")
        } else {
            format!("Lỗi đọc .srt (UTF-8): {err}")
        }
    }

    pub fn err_gpu_install_code(&self, code: Option<i32>) -> String {
        if self.is_en() {
            format!("GPU support installation failed (exit code: {code:?}).")
        } else {
            format!("Cài hỗ trợ GPU thất bại (mã lỗi: {code:?}).")
        }
    }

    pub fn err_gpu_install_spawn(&self, err: &str) -> String {
        if self.is_en() {
            format!("Failed to run GPU install script: {err}")
        } else {
            format!("Không thể chạy script cài GPU: {err}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_lang_roundtrip() {
        assert_eq!(AppLang::from_code("vi"), AppLang::Vi);
        assert_eq!(AppLang::from_code("en"), AppLang::En);
        assert_eq!(AppLang::from_code("EN"), AppLang::En);
        assert_eq!(AppLang::from_code("unknown"), AppLang::Vi);
        assert_eq!(AppLang::Vi.as_code(), "vi");
        assert_eq!(AppLang::En.as_code(), "en");
    }

    #[test]
    fn test_all_strings_non_empty() {
        for s in [strings(AppLang::Vi), strings(AppLang::En)] {
            let fields = [
                s.window_title,
                s.nav_settings,
                s.status_loading_ai,
                s.status_loading_gpu,
                s.status_switching,
                s.status_installing_gpu,
                s.status_gpu,
                s.status_cpu,
                s.hw_tip_offline,
                s.settings_title,
                s.sec_appearance,
                s.lbl_language,
                s.lbl_theme,
                s.theme_light,
                s.lbl_accent,
                s.accent_mono,
                s.accent_blue,
                s.accent_emerald,
                s.accent_amber,
                s.accent_rose,
                s.lbl_font_size,
                s.lbl_density,
                s.density_compact,
                s.density_standard,
                s.density_comfortable,
                s.lbl_corner_radius,
                s.lbl_voice_panel,
                s.side_right,
                s.side_left,
                s.lbl_panel_width,
                s.sec_system,
                s.lbl_ai_device,
                s.device_auto,
                s.tip_cuda_missing,
                s.lbl_gpu_accel,
                s.gpu_info_none,
                s.gpu_installing,
                s.btn_confirm_gpu_dl,
                s.btn_cancel,
                s.btn_download_gpu,
                s.tip_download_gpu,
                s.lbl_max_srt_speed,
                s.btn_defaults,
                s.btn_close,
                s.tab_text,
                s.tab_srt,
                s.tab_outputs,
                s.btn_clear,
                s.btn_open_txt,
                s.btn_open_srt,
                s.btn_confirm_delete_all,
                s.btn_clear_all,
                s.btn_refresh,
                s.btn_open_folder,
                s.hint_enter_text,
                s.lbl_speed,
                s.lbl_pitch,
                s.btn_reset,
                s.lbl_sentence_pause,
                s.lbl_paragraph_pause,
                s.btn_generate,
                s.btn_reapply_speed_pitch,
                s.btn_pick_srt,
                s.cue_exact,
                s.cue_overflow,
                s.btn_generate_srt,
                s.empty_outputs,
                s.tag_text,
                s.btn_delete,
                s.btn_folder,
                s.tip_reveal_explorer,
                s.tip_pause,
                s.tip_play,
                s.tab_presets,
                s.tab_my_voices,
                s.loading_presets,
                s.hint_search_voice,
                s.filter_all,
                s.filter_narration,
                s.filter_story,
                s.filter_news,
                s.filter_natural,
                s.filter_female,
                s.filter_male,
                s.empty_filtered_voices,
                s.tip_stop,
                s.tip_preview,
                s.tip_preview_sample,
                s.review_samples_header,
                s.lbl_downloaded,
                s.btn_download,
                s.btn_add_file,
                s.tip_add_file,
                s.btn_record,
                s.btn_batch_folder,
                s.tip_batch_folder,
                s.btn_import,
                s.tip_import_pack,
                s.btn_export,
                s.tip_export_pack,
                s.lbl_from,
                s.lbl_to,
                s.lbl_name,
                s.hint_voice_name,
                s.lbl_style,
                s.btn_save_voice,
                s.empty_cloned_voices,
                s.style_review,
                s.style_dubbing,
                s.style_story,
                s.style_deep_male,
                s.style_fast_female,
                s.style_natural,
                s.rev_nu_hoat_ngon_name,
                s.rev_nu_hoat_ngon_desc,
                s.rev_nu_ke_chuyen_name,
                s.rev_nu_ke_chuyen_desc,
                s.rev_nam_tin_tuc_name,
                s.rev_nam_tin_tuc_desc,
                s.rev_nam_tram_name,
                s.rev_nam_tram_desc,
                s.rev_nam_kich_tinh_name,
                s.rev_nam_kich_tinh_desc,
                s.empty_waveform,
                s.lbl_volume,
                s.warn_no_ffmpeg,
                s.err_open_folder_unsupported,
                s.err_no_voice_selected,
                s.err_no_clone_selected,
                s.err_clone_not_found,
                s.err_empty_text,
                s.err_no_srt,
                s.err_sidecar_not_running,
                s.msg_processing,
                s.msg_processing_srt,
                s.msg_recording,
                s.msg_cancelled,
                s.msg_voice_deleted,
                s.msg_file_deleted,
                s.err_file_missing,
                s.msg_gpu_installed,
                s.msg_importing_folder,
                s.msg_importing_pack,
                s.msg_exporting_pack,
                s.filter_media_label,
                s.filter_text_label,
                s.filter_srt_label,
                s.default_new_voice_name,
                s.default_recording_prefix,
            ];
            for (idx, field) in fields.iter().enumerate() {
                assert!(
                    !field.trim().is_empty(),
                    "Empty i18n string at index {idx} for lang={}",
                    if s.is_en() { "en" } else { "vi" }
                );
            }
        }
    }
}
