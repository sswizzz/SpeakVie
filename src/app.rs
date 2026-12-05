use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use chrono::Local;
use egui::RichText;

use crate::audio::ffmpeg::{
    apply_speed_pitch, check_ffmpeg_capabilities, export_audio, prepare_reference_audio,
    prepare_reference_audio_trimmed, ExportFormat,
};
use crate::audio::player::AudioPlayer;
use crate::audio::recorder::MicRecorder;
use crate::sidecar::client::{find_project_root, SidecarClient};
use crate::sidecar::protocol::{PresetVoiceInfo, SidecarCommand, SidecarEvent, SrtCueInput};
use crate::srt::{parse_srt, CueFitStatus, SrtCue};
use crate::storage::voices::{AppSettings, AppStorage, OutputFileEntry, UiSettings, VoiceProfile};
use crate::ui::editor_panel::{render_editor_panel, EditorAction, EditorMode};
use crate::ui::i18n::{self, AppLang, Strings};
use crate::ui::player_bar::{render_player_bar, PlayerAction};
use crate::ui::settings_window::render_settings_window;
use crate::ui::theme::{apply_theme, setup_fonts, ThemePalette};
use crate::ui::voice_panel::{render_voice_panel, CloneDraftState, VoicePanelAction, VoiceTab};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EngineStatus {
    LoadingAi,
    LoadingGpu,
    Switching,
    InstallingGpu,
    ReadyGpu,
    ReadyCpu,
}

impl EngineStatus {
    fn label(self, t: &Strings) -> &'static str {
        match self {
            Self::LoadingAi => t.status_loading_ai,
            Self::LoadingGpu => t.status_loading_gpu,
            Self::Switching => t.status_switching,
            Self::InstallingGpu => t.status_installing_gpu,
            Self::ReadyGpu => t.status_gpu,
            Self::ReadyCpu => t.status_cpu,
        }
    }
}

pub struct SpeakVieApp {
    storage: AppStorage,
    settings: AppSettings,
    palette: ThemePalette,
    last_window_lang: AppLang,
    settings_open: bool,

    sidecar: Option<SidecarClient>,
    player: AudioPlayer,
    recorder: MicRecorder,

    has_ffmpeg: bool,
    has_rubberband: bool,

    // AI Engine state
    is_ready: bool,
    has_torch_cuda: bool,
    confirm_install_gpu: bool,
    gpu_install_rx: Option<Receiver<Result<(), String>>>,
    engine_status: EngineStatus,
    active_device: String,
    gpu_name: Option<String>,
    vram_mb: Option<u64>,
    preset_voices: Vec<PresetVoiceInfo>,

    // Editor & Synthesis state
    editor_mode: EditorMode,
    input_text: String,
    srt_cues: Vec<SrtCue>,
    srt_file_name: Option<String>,
    output_files: Vec<OutputFileEntry>,
    confirm_clear_outputs: bool,
    is_synthesizing: bool,
    active_job_id: Option<String>,
    synth_progress: Option<(usize, usize, String)>,
    raw_wav_path: Option<PathBuf>,
    processed_wav_path: Option<PathBuf>,

    // Voices state
    voice_tab: VoiceTab,
    voice_search: String,
    preset_filter: String,
    previewing_voice_id: Option<String>,
    busy_voice_op: Option<String>,
    cloned_profiles: Vec<VoiceProfile>,
    clone_draft: CloneDraftState,
    recording_temp_wav: Option<PathBuf>,

    // Auto-dismissing toast banner: (text, is_error, created_at)
    banner_message: Option<(String, bool, Instant)>,
}

impl SpeakVieApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);

        let base_dir = find_project_root();
        let storage = AppStorage::new(&base_dir);
        let mut settings = storage.load_settings();
        let palette = apply_theme(&cc.egui_ctx, &settings.ui);

        let preset_voices = storage.load_preset_voices_cache();
        if settings.last_preset_voice.is_none() {
            settings.last_preset_voice = preset_voices.first().map(|v| v.id.clone());
        }
        let cloned_profiles = storage.load_profiles();
        let output_files = storage.list_output_files();
        let (has_ffmpeg, has_rubberband) = check_ffmpeg_capabilities();

        let voice_tab = if settings.last_voice_mode == "clone" {
            VoiceTab::Clone
        } else {
            VoiceTab::Preset
        };

        let mut banner_message = None;
        let sidecar = match SidecarClient::spawn(Some(cc.egui_ctx.clone()), &storage.data_dir) {
            Ok(client) => {
                let _ = client.send(&SidecarCommand::Init {
                    device: settings.device_mode.clone(),
                });
                Some(client)
            }
            Err(err) => {
                banner_message = Some((err, true, Instant::now()));
                None
            }
        };

        let initial_lang = AppLang::from_code(&settings.ui.language);
        if initial_lang != AppLang::Vi {
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Title(
                i18n::strings(initial_lang).window_title.to_string(),
            ));
        }

        Self {
            storage,
            settings,
            palette,
            last_window_lang: initial_lang,
            settings_open: false,
            sidecar,
            player: AudioPlayer::new(),
            recorder: MicRecorder::new(),
            has_ffmpeg,
            has_rubberband,
            is_ready: false,
            has_torch_cuda: false,
            confirm_install_gpu: false,
            gpu_install_rx: None,
            engine_status: EngineStatus::LoadingAi,
            active_device: "auto".into(),
            gpu_name: None,
            vram_mb: None,
            preset_voices,
            editor_mode: EditorMode::PlainText,
            input_text: String::new(),
            srt_cues: Vec::new(),
            srt_file_name: None,
            output_files,
            confirm_clear_outputs: false,
            is_synthesizing: false,
            active_job_id: None,
            synth_progress: None,
            raw_wav_path: None,
            processed_wav_path: None,
            voice_tab,
            voice_search: String::new(),
            preset_filter: "Tất cả".into(),
            previewing_voice_id: None,
            busy_voice_op: None,
            cloned_profiles,
            clone_draft: CloneDraftState::default(),
            recording_temp_wav: None,
            banner_message,
        }
    }

    fn t(&self) -> &'static Strings {
        i18n::strings(AppLang::from_code(&self.settings.ui.language))
    }

    fn notify(&mut self, message: impl Into<String>, is_error: bool) {
        self.banner_message = Some((message.into(), is_error, Instant::now()));
    }

    fn refresh_output_files(&mut self) {
        self.output_files = self.storage.list_output_files();
    }

    fn open_outputs_folder(&mut self) {
        let t = self.t();
        let _ = fs::create_dir_all(&self.storage.outputs_dir);
        #[cfg(target_os = "windows")]
        {
            if let Err(err) = Command::new("explorer.exe")
                .arg(&self.storage.outputs_dir)
                .spawn()
            {
                self.notify(t.err_open_folder(&err.to_string()), true);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = &self.storage.outputs_dir;
            self.notify(t.err_open_folder_unsupported, true);
        }
    }

    fn reveal_output_file(&mut self, path: &Path) {
        let t = self.t();
        if !path.is_file() {
            self.refresh_output_files();
            self.open_outputs_folder();
            return;
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            let raw = format!("/select,\"{}\"", path.display());
            if let Err(err) = Command::new("explorer.exe").raw_arg(&raw).spawn() {
                self.notify(t.err_open_explorer(&err.to_string()), true);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = path;
            self.open_outputs_folder();
        }
    }

    fn poll_sidecar_events(&mut self) {
        let t = self.t();
        let mut events = Vec::new();
        if let Some(ref client) = self.sidecar {
            while let Ok(ev) = client.events_rx.try_recv() {
                events.push(ev);
            }
        }

        for ev in events {
            match ev {
                SidecarEvent::Status { .. } => {
                    self.engine_status = EngineStatus::LoadingAi;
                }
                SidecarEvent::Ready {
                    device,
                    backend: _,
                    torch_cuda,
                    gpu_name,
                    vram_mb,
                    preset_voices,
                    ..
                } => {
                    self.is_ready = true;
                    self.has_torch_cuda = torch_cuda;
                    self.active_device = device.clone();
                    self.gpu_name = gpu_name;
                    self.vram_mb = vram_mb;
                    self.storage.save_preset_voices_cache(&preset_voices);
                    self.preset_voices = preset_voices;
                    let valid_last = self
                        .settings
                        .last_preset_voice
                        .as_deref()
                        .is_some_and(|id| self.preset_voices.iter().any(|v| v.id == id));
                    if !valid_last {
                        self.settings.last_preset_voice =
                            self.preset_voices.first().map(|v| v.id.clone());
                        self.storage.save_settings(&self.settings);
                    }
                    self.engine_status = if device == "cuda" {
                        EngineStatus::ReadyGpu
                    } else {
                        EngineStatus::ReadyCpu
                    };
                }
                SidecarEvent::Progress {
                    job_id,
                    current,
                    total,
                    preview,
                } => {
                    if job_id == "batch_import" {
                        self.busy_voice_op = Some(format!("{current}/{total}: {preview}"));
                    } else if self.active_job_id.as_deref() == Some(&job_id) {
                        self.synth_progress = Some((current, total, preview));
                    }
                }
                SidecarEvent::Done {
                    job_id,
                    wav_path,
                    chunks_count,
                    ..
                } => {
                    if self.active_job_id.as_deref() == Some(&job_id) {
                        self.is_synthesizing = false;
                        self.synth_progress = None;
                        let raw = PathBuf::from(&wav_path);
                        self.raw_wav_path = Some(raw);
                        self.process_and_load_audio(true);
                        self.refresh_output_files();
                        self.notify(t.msg_done_chunks(chunks_count), false);
                    }
                }
                SidecarEvent::SrtDone {
                    job_id,
                    wav_path,
                    duration_sec,
                    cue_reports,
                    ..
                } => {
                    if self.active_job_id.as_deref() == Some(&job_id) {
                        self.is_synthesizing = false;
                        self.synth_progress = None;
                        self.raw_wav_path = None;
                        for rep in &cue_reports {
                            if let Some(cue) = self.srt_cues.iter_mut().find(|c| c.index == rep.index) {
                                cue.actual_duration_ms = Some(rep.actual_duration_ms);
                                cue.applied_speed = Some(rep.applied_speed);
                                cue.status = match rep.status.as_str() {
                                    "exact" => CueFitStatus::Exact,
                                    "compressed" => CueFitStatus::Compressed,
                                    "overflowed" => CueFitStatus::Overflowed,
                                    _ => CueFitStatus::Pending,
                                };
                            }
                        }
                        let p = PathBuf::from(&wav_path);
                        match self.player.load(&p, true) {
                            Ok(()) => {
                                self.processed_wav_path = Some(p);
                                self.refresh_output_files();
                                let overflowed = cue_reports
                                    .iter()
                                    .filter(|r| r.status == "overflowed")
                                    .count();
                                self.notify(t.msg_done_srt(duration_sec, overflowed), false);
                            }
                            Err(err) => self.notify(err, true),
                        }
                    }
                }
                SidecarEvent::PreviewReady { voice_id, wav_path } => {
                    self.previewing_voice_id = None;
                    let p = PathBuf::from(&wav_path);
                    match self.player.load(&p, true) {
                        Ok(()) => self.notify(t.msg_playing_voice(&voice_id), false),
                        Err(err) => self.notify(err, true),
                    }
                }
                SidecarEvent::VoiceEnrolled { voice } => {
                    self.busy_voice_op = None;
                    if voice.is_preset {
                        let label = voice
                            .description
                            .clone()
                            .unwrap_or_else(|| format!("{} — {}", voice.name, voice.style_tag));
                        let info = PresetVoiceInfo {
                            id: voice.id.clone(),
                            name: label.clone(),
                            description: label,
                        };
                        if let Some(existing) =
                            self.preset_voices.iter_mut().find(|v| v.id == info.id)
                        {
                            *existing = info;
                        } else {
                            self.preset_voices.push(info);
                        }
                        self.storage.save_preset_voices_cache(&self.preset_voices);
                        self.settings.last_preset_voice = Some(voice.id);
                        self.settings.last_voice_mode = "preset".into();
                        self.voice_tab = VoiceTab::Preset;
                        self.storage.save_settings(&self.settings);
                        self.notify(t.msg_added_preset(&voice.name), false);
                    } else {
                        let profile = VoiceProfile {
                            id: voice.id.clone(),
                            name: voice.name.clone(),
                            wav_path: voice.wav_path,
                            duration_sec: voice.duration_sec,
                            created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
                            ref_text: None,
                            style_tag: voice.style_tag,
                            source: voice.source,
                            enrolled: true,
                        };
                        if let Err(err) =
                            self.storage.upsert_profile(&mut self.cloned_profiles, profile)
                        {
                            self.notify(err, true);
                        } else {
                            self.settings.last_cloned_voice_id = Some(voice.id);
                            self.storage.save_settings(&self.settings);
                            self.notify(t.msg_saved_voice(&voice.name), false);
                        }
                    }
                }
                SidecarEvent::BatchVoicesImported { voices } => {
                    self.busy_voice_op = None;
                    let count = voices.len();
                    for v in voices {
                        let profile = VoiceProfile {
                            id: v.id.clone(),
                            name: v.name,
                            wav_path: v.wav_path,
                            duration_sec: v.duration_sec,
                            created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
                            ref_text: None,
                            style_tag: v.style_tag,
                            source: v.source,
                            enrolled: true,
                        };
                        let _ = self.storage.upsert_profile(&mut self.cloned_profiles, profile);
                        self.settings.last_cloned_voice_id = Some(v.id);
                    }
                    self.storage.save_settings(&self.settings);
                    self.notify(t.msg_imported_voices(count), false);
                }
                SidecarEvent::PackExported { output_path, count } => {
                    self.busy_voice_op = None;
                    self.notify(t.msg_exported_pack(count, &output_path), false);
                }
                SidecarEvent::Cancelled { job_id } => {
                    if self.active_job_id.as_deref() == Some(&job_id) {
                        self.is_synthesizing = false;
                        self.synth_progress = None;
                        self.notify(t.msg_cancelled, false);
                    }
                }
                SidecarEvent::Error { job_id, message } => {
                    if job_id.is_none() || self.active_job_id.as_deref() == job_id.as_deref() {
                        self.is_synthesizing = false;
                        self.synth_progress = None;
                    }
                    self.previewing_voice_id = None;
                    self.busy_voice_op = None;
                    self.notify(message, true);
                }
            }
        }
    }

    fn process_and_load_audio(&mut self, auto_play: bool) {
        let Some(ref raw_path) = self.raw_wav_path else {
            return;
        };
        let processed = self.storage.outputs_dir.join("current_playback.wav");

        if let Err(err) = apply_speed_pitch(
            raw_path,
            &processed,
            self.settings.speed,
            self.settings.pitch_semitones,
            self.has_rubberband,
        ) {
            self.notify(err, true);
            return;
        }

        if let Err(err) = self.player.load(&processed, auto_play) {
            self.notify(err, true);
            return;
        }
        self.processed_wav_path = Some(processed);
    }

    fn resolve_selected_voice(&mut self) -> Option<(String, Option<String>, Option<String>, Option<String>)> {
        let t = self.t();
        match self.voice_tab {
            VoiceTab::Preset => {
                let vid = self
                    .settings
                    .last_preset_voice
                    .clone()
                    .or_else(|| self.preset_voices.first().map(|v| v.id.clone()));
                if vid.is_none() {
                    self.notify(t.err_no_voice_selected, true);
                    return None;
                }
                Some(("preset".to_string(), vid, None, None))
            }
            VoiceTab::Clone => {
                let Some(ref cid) = self.settings.last_cloned_voice_id else {
                    self.notify(t.err_no_clone_selected, true);
                    return None;
                };
                let Some(profile) = self.cloned_profiles.iter().find(|p| &p.id == cid) else {
                    self.notify(t.err_clone_not_found, true);
                    return None;
                };
                let voice_id = if profile.enrolled {
                    Some(profile.id.clone())
                } else {
                    None
                };
                let ref_audio = if profile.wav_path.is_empty() {
                    None
                } else {
                    Some(profile.wav_path.clone())
                };
                Some(("clone".to_string(), voice_id, ref_audio, profile.ref_text.clone()))
            }
        }
    }

    fn start_synthesis(&mut self) {
        let t = self.t();
        let text = self.input_text.trim().to_string();
        if text.is_empty() {
            self.notify(t.err_empty_text, true);
            return;
        }

        let Some((voice_mode, voice_id, ref_audio, ref_text)) = self.resolve_selected_voice() else {
            return;
        };

        let Some(ref sidecar) = self.sidecar else {
            self.notify(t.err_sidecar_not_running, true);
            return;
        };

        let job_id = format!("job_{}", Local::now().format("%Y%m%d_%H%M%S_%3f"));
        let raw_out = self.storage.outputs_dir.join(format!("{job_id}_raw.wav"));

        self.settings.last_voice_mode = voice_mode.clone();
        self.storage.save_settings(&self.settings);

        let cmd = SidecarCommand::Synthesize {
            job_id: job_id.clone(),
            text,
            voice_mode,
            voice_id,
            ref_audio,
            ref_text,
            sentence_pause_ms: self.settings.sentence_pause_ms,
            paragraph_pause_ms: self.settings.paragraph_pause_ms,
            output_wav: raw_out.to_string_lossy().to_string(),
        };

        if let Err(err) = sidecar.send(&cmd) {
            self.notify(err, true);
            return;
        }

        self.player.stop();
        self.active_job_id = Some(job_id);
        self.is_synthesizing = true;
        self.synth_progress = Some((0, 1, t.msg_processing.into()));
        self.banner_message = None;
    }

    fn start_srt_synthesis(&mut self) {
        let t = self.t();
        if self.srt_cues.is_empty() {
            self.notify(t.err_no_srt, true);
            return;
        }

        let Some((voice_mode, voice_id, ref_audio, ref_text)) = self.resolve_selected_voice() else {
            return;
        };

        let Some(ref sidecar) = self.sidecar else {
            self.notify(t.err_sidecar_not_running, true);
            return;
        };

        let job_id = format!("srt_{}", Local::now().format("%Y%m%d_%H%M%S_%3f"));
        let out_wav = self.storage.outputs_dir.join(format!("{job_id}_timeline.wav"));

        self.settings.last_voice_mode = voice_mode.clone();
        self.storage.save_settings(&self.settings);

        let cues_payload: Vec<SrtCueInput> = self
            .srt_cues
            .iter()
            .map(|c| SrtCueInput {
                index: c.index,
                start_ms: c.start_ms,
                end_ms: c.end_ms,
                text: c.text.trim().to_string(),
            })
            .collect();

        let cmd = SidecarCommand::SynthesizeSrt {
            job_id: job_id.clone(),
            cues: cues_payload,
            voice_mode,
            voice_id,
            ref_audio,
            ref_text,
            base_speed: self.settings.speed.clamp(0.8, 1.4),
            pitch_semitones: self.settings.pitch_semitones,
            max_auto_speed: self.settings.ui.max_auto_speed,
            output_wav: out_wav.to_string_lossy().to_string(),
        };

        if let Err(err) = sidecar.send(&cmd) {
            self.notify(err, true);
            return;
        }

        self.player.stop();
        self.active_job_id = Some(job_id);
        self.is_synthesizing = true;
        self.synth_progress = Some((0, self.srt_cues.len(), t.msg_processing_srt.into()));
        self.banner_message = None;
    }

    fn handle_voice_action(&mut self, action: VoicePanelAction) {
        let t = self.t();
        match action {
            VoicePanelAction::None => {}
            VoicePanelAction::PickReferenceMedia => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        t.filter_media_label,
                        &["mp4", "mov", "mkv", "webm", "avi", "wav", "mp3", "m4a", "ogg", "flac"],
                    )
                    .pick_file()
                {
                    let temp_dst = self.storage.voices_dir.join("_pending_ref.wav");
                    match prepare_reference_audio(&path, &temp_dst) {
                        Ok(dur) => {
                            let default_name = path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or(t.default_new_voice_name)
                                .to_string();
                            let ext = path
                                .extension()
                                .and_then(|s| s.to_str())
                                .unwrap_or("")
                                .to_lowercase();
                            let is_video = matches!(ext.as_str(), "mp4" | "mov" | "mkv" | "webm" | "avi");
                            self.clone_draft.pending_wav_path =
                                Some(temp_dst.to_string_lossy().to_string());
                            self.clone_draft.pending_duration_sec = dur;
                            self.clone_draft.trim_start = 0.0;
                            self.clone_draft.trim_end = dur.min(7.0);
                            self.clone_draft.source_label =
                                if is_video { "video".into() } else { "audio".into() };
                            if self.clone_draft.voice_name.trim().is_empty() {
                                self.clone_draft.voice_name = default_name;
                            }
                            self.notify(t.msg_loaded_sample(dur), false);
                        }
                        Err(err) => self.notify(err, true),
                    }
                }
            }
            VoicePanelAction::StartRecording => {
                let rec_path = self.storage.voices_dir.join("_mic_raw.wav");
                match self.recorder.start(&rec_path) {
                    Ok(()) => {
                        self.recording_temp_wav = Some(rec_path);
                        self.notify(t.msg_recording, false);
                    }
                    Err(err) => self.notify(err, true),
                }
            }
            VoicePanelAction::StopRecording => {
                let _ = self.recorder.stop();
                if let Some(raw_mic) = self.recording_temp_wav.take() {
                    let temp_dst = self.storage.voices_dir.join("_pending_ref.wav");
                    match prepare_reference_audio(&raw_mic, &temp_dst) {
                        Ok(dur) => {
                            let _ = fs::remove_file(&raw_mic);
                            self.clone_draft.pending_wav_path =
                                Some(temp_dst.to_string_lossy().to_string());
                            self.clone_draft.pending_duration_sec = dur;
                            self.clone_draft.trim_start = 0.0;
                            self.clone_draft.trim_end = dur.min(8.0);
                            self.clone_draft.source_label = "mic".into();
                            if self.clone_draft.voice_name.trim().is_empty() {
                                self.clone_draft.voice_name = format!(
                                    "{} {}",
                                    t.default_recording_prefix,
                                    Local::now().format("%H:%M")
                                );
                            }
                            self.notify(t.msg_recorded_sample(dur), false);
                        }
                        Err(err) => self.notify(err, true),
                    }
                }
            }
            VoicePanelAction::PreviewTrimmedDraft => {
                if let Some(ref pending) = self.clone_draft.pending_wav_path {
                    let src = PathBuf::from(pending);
                    let trimmed_preview = self.storage.voices_dir.join("_pending_trim_preview.wav");
                    self.player.stop_and_unload();
                    let s = if self.clone_draft.pending_duration_sec > 1.5 {
                        Some(self.clone_draft.trim_start)
                    } else {
                        None
                    };
                    let e = if self.clone_draft.pending_duration_sec > 1.5 {
                        Some(self.clone_draft.trim_end)
                    } else {
                        None
                    };
                    match prepare_reference_audio_trimmed(&src, &trimmed_preview, s, e) {
                        Ok(_) => {
                            if let Err(err) = self.player.load(&trimmed_preview, true) {
                                self.notify(err, true);
                            }
                        }
                        Err(err) => self.notify(err, true),
                    }
                }
            }
            VoicePanelAction::SaveClonedVoice { name, style_tag } => {
                if let Some(pending) = self.clone_draft.pending_wav_path.take() {
                    let src = PathBuf::from(&pending);
                    let voice_id = format!("custom_{}", Local::now().format("%Y%m%d_%H%M%S_%3f"));
                    let final_wav = self.storage.voices_dir.join(format!("{voice_id}.wav"));
                    let s = if self.clone_draft.pending_duration_sec > 1.5 {
                        Some(self.clone_draft.trim_start)
                    } else {
                        None
                    };
                    let e = if self.clone_draft.pending_duration_sec > 1.5 {
                        Some(self.clone_draft.trim_end)
                    } else {
                        None
                    };
                    self.player.stop_and_unload();
                    match prepare_reference_audio_trimmed(&src, &final_wav, s, e) {
                        Ok(final_dur) => {
                            let _ = fs::remove_file(&src);
                            let source_label = self.clone_draft.source_label.clone();
                            self.clone_draft = CloneDraftState::default();
                            if let Some(ref client) = self.sidecar {
                                self.busy_voice_op = Some(t.msg_saving_voice(&name));
                                let _ = client.send(&SidecarCommand::EnrollVoice {
                                    voice_id,
                                    name,
                                    wav_path: final_wav.to_string_lossy().to_string(),
                                    style_tag,
                                    source: source_label,
                                    duration_sec: final_dur,
                                });
                            }
                        }
                        Err(err) => self.notify(err, true),
                    }
                }
            }
            VoicePanelAction::PullEdgeVoice(template_id) => {
                if let Some(ref client) = self.sidecar {
                    let out_wav = self.storage.voices_dir.join(format!("{template_id}.wav"));
                    self.busy_voice_op = Some(t.msg_downloading_template(&template_id));
                    if let Err(err) = client.send(&SidecarCommand::PullEdgeVoice {
                        template_id,
                        output_wav: out_wav.to_string_lossy().to_string(),
                    }) {
                        self.busy_voice_op = None;
                        self.notify(err, true);
                    }
                }
            }
            VoicePanelAction::BatchImportFolder => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    if let Some(ref client) = self.sidecar {
                        self.busy_voice_op = Some(t.msg_importing_folder.into());
                        if let Err(err) = client.send(&SidecarCommand::BatchImportFolder {
                            folder_path: folder.to_string_lossy().to_string(),
                            voices_dir: self.storage.voices_dir.to_string_lossy().to_string(),
                            style_tag: self.clone_draft.style_tag.clone(),
                        }) {
                            self.busy_voice_op = None;
                            self.notify(err, true);
                        }
                    }
                }
            }
            VoicePanelAction::ImportVoicePack => {
                if let Some(pack) = rfd::FileDialog::new()
                    .add_filter("Voice Pack JSON", &["json"])
                    .pick_file()
                {
                    if let Some(ref client) = self.sidecar {
                        self.busy_voice_op = Some(t.msg_importing_pack.into());
                        if let Err(err) = client.send(&SidecarCommand::ImportVoicePack {
                            pack_path: pack.to_string_lossy().to_string(),
                        }) {
                            self.busy_voice_op = None;
                            self.notify(err, true);
                        }
                    }
                }
            }
            VoicePanelAction::ExportVoicePack => {
                let default_name = format!("speakvie_pack_{}.json", Local::now().format("%Y%m%d"));
                if let Some(dst) = rfd::FileDialog::new()
                    .set_file_name(&default_name)
                    .add_filter("Voice Pack JSON", &["json"])
                    .save_file()
                {
                    if let Some(ref client) = self.sidecar {
                        self.busy_voice_op = Some(t.msg_exporting_pack.into());
                        if let Err(err) = client.send(&SidecarCommand::ExportVoicePack {
                            output_path: dst.to_string_lossy().to_string(),
                        }) {
                            self.busy_voice_op = None;
                            self.notify(err, true);
                        }
                    }
                }
            }
            VoicePanelAction::PreviewPresetVoice(voice_id) => {
                let cache_wav = self.storage.preview_wav_path(&voice_id);
                if cache_wav.is_file() {
                    match self.player.load(&cache_wav, true) {
                        Ok(()) => self.notify(t.msg_playing_voice(&voice_id), false),
                        Err(err) => self.notify(err, true),
                    }
                } else if self.is_ready && !self.is_synthesizing && self.previewing_voice_id.is_none() {
                    if let Some(ref client) = self.sidecar {
                        let cmd = SidecarCommand::PreviewVoice {
                            voice_id: voice_id.clone(),
                            text: "Xin chào! Đây là giọng đọc tiếng Việt chạy trên SpeakVie.".into(),
                            output_wav: cache_wav.to_string_lossy().to_string(),
                        };
                        match client.send(&cmd) {
                            Ok(()) => self.previewing_voice_id = Some(voice_id),
                            Err(err) => self.notify(err, true),
                        }
                    }
                }
            }
            VoicePanelAction::PreviewFile(path) => {
                let p = PathBuf::from(path);
                if let Err(err) = self.player.load(&p, true) {
                    self.notify(err, true);
                }
            }
            VoicePanelAction::StopPreview => {
                self.player.stop();
            }
            VoicePanelAction::DeleteProfile(id) => {
                if let Some(target) = self.cloned_profiles.iter().find(|p| p.id == id) {
                    if self.player.current_path.as_deref() == Some(std::path::Path::new(&target.wav_path)) {
                        self.player.stop_and_unload();
                    }
                }
                if let Some(ref client) = self.sidecar {
                    let _ = client.send(&SidecarCommand::DeleteCustomVoice {
                        voice_id: id.clone(),
                    });
                }
                if let Err(err) = self.storage.remove_profile(&mut self.cloned_profiles, &id) {
                    self.notify(err, true);
                } else {
                    if self.settings.last_cloned_voice_id.as_deref() == Some(&id) {
                        self.settings.last_cloned_voice_id =
                            self.cloned_profiles.first().map(|p| p.id.clone());
                        self.storage.save_settings(&self.settings);
                    }
                    self.notify(t.msg_voice_deleted, false);
                }
            }
        }
    }
}

impl eframe::App for SpeakVieApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_sidecar_events();

        if let Some(rx) = &self.gpu_install_rx {
            if let Ok(res) = rx.try_recv() {
                self.gpu_install_rx = None;
                let t = self.t();
                match res {
                    Ok(()) => {
                        self.settings.device_mode = "cuda".into();
                        self.storage.save_settings(&self.settings);
                        self.engine_status = EngineStatus::LoadingGpu;
                        match SidecarClient::spawn(Some(ctx.clone()), &self.storage.data_dir) {
                            Ok(client) => {
                                let _ = client.send(&SidecarCommand::Init {
                                    device: "cuda".into(),
                                });
                                self.sidecar = Some(client);
                                self.notify(t.msg_gpu_installed, false);
                            }
                            Err(err) => self.notify(err, true),
                        }
                    }
                    Err(err) => {
                        self.engine_status = EngineStatus::LoadingAi;
                        if let Ok(client) =
                            SidecarClient::spawn(Some(ctx.clone()), &self.storage.data_dir)
                        {
                            let _ = client.send(&SidecarCommand::Init {
                                device: "cpu".into(),
                            });
                            self.sidecar = Some(client);
                        }
                        self.notify(err, true);
                    }
                }
            }
        }

        // Auto-dismiss non-error toast after 4 seconds
        if let Some((_, is_err, created)) = &self.banner_message {
            if !is_err && created.elapsed() >= Duration::from_secs(4) {
                self.banner_message = None;
            }
        }

        // Auto-stop recording at 15s cap
        if self.recorder.is_recording && self.recorder.elapsed_sec() >= 15.0 {
            self.handle_voice_action(VoicePanelAction::StopRecording);
        }

        if self.player.is_playing()
            || self.recorder.is_recording
            || self.is_synthesizing
            || self.previewing_voice_id.is_some()
            || self.busy_voice_op.is_some()
            || self.gpu_install_rx.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        let can_install_gpu = find_project_root()
            .join("runtime")
            .join("install_gpu.bat")
            .is_file();

        let t_settings = self.t();
        // Render Settings modal when open
        let settings_act = render_settings_window(
            ctx,
            &mut self.settings_open,
            &mut self.settings.ui,
            &self.settings.device_mode,
            self.is_synthesizing || self.busy_voice_op.is_some(),
            self.has_torch_cuda,
            can_install_gpu,
            self.gpu_install_rx.is_some(),
            &mut self.confirm_install_gpu,
            self.gpu_name.as_deref(),
            &self.palette,
            t_settings,
        );
        if settings_act.reset_ui {
            self.settings.ui = UiSettings::default();
        }
        if settings_act.ui_changed {
            self.palette = apply_theme(ctx, &self.settings.ui);
            self.storage.save_settings(&self.settings);
        }

        let lang = AppLang::from_code(&self.settings.ui.language);
        let t = i18n::strings(lang);
        if lang != self.last_window_lang {
            self.last_window_lang = lang;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.window_title.to_string()));
        }

        if let Some(new_dev) = settings_act.device_changed {
            self.settings.device_mode = new_dev.clone();
            self.storage.save_settings(&self.settings);
            if let Some(ref client) = self.sidecar {
                self.is_ready = false;
                self.engine_status = EngineStatus::Switching;
                let _ = client.send(&SidecarCommand::SwitchDevice { device: new_dev });
            }
        }
        if settings_act.install_gpu_requested && self.gpu_install_rx.is_none() {
            if let Some(client) = self.sidecar.take() {
                client.shutdown();
            }
            self.is_ready = false;
            self.engine_status = EngineStatus::InstallingGpu;
            let (tx, rx) = mpsc::channel();
            self.gpu_install_rx = Some(rx);
            let root = find_project_root();
            let ctx_clone = ctx.clone();
            std::thread::spawn(move || {
                let outcome = match Command::new("cmd.exe")
                    .args(["/C", "runtime\\install_gpu.bat"])
                    .current_dir(&root)
                    .status()
                {
                    Ok(st) if st.success() => Ok(()),
                    Ok(st) => Err(t.err_gpu_install_code(st.code())),
                    Err(err) => Err(t.err_gpu_install_spawn(&err.to_string())),
                };
                let _ = tx.send(outcome);
                ctx_clone.request_repaint();
            });
        }

        // Minimal Header Bar
        egui::TopBottomPanel::top("header_bar")
            .frame(
                egui::Frame::new()
                    .fill(self.palette.bg_card)
                    .stroke(egui::Stroke::new(1.0_f32, self.palette.border))
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("SpeakVie")
                            .size(16.0)
                            .strong()
                            .color(self.palette.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self
                            .palette
                            .tab_label(ui, self.settings_open, t.nav_settings, 12.5)
                            .clicked()
                        {
                            self.settings_open = !self.settings_open;
                        }

                        ui.add_space(6.0);

                        let status_color = if self.is_ready {
                            self.palette.status_ok
                        } else {
                            self.palette.status_warn
                        };
                        let hw_tip = t.hw_tip(self.gpu_name.as_deref(), self.vram_mb);
                        ui.label(
                            RichText::new(format!("• {}", self.engine_status.label(t)))
                                .size(12.0)
                                .color(status_color),
                        )
                        .on_hover_text(hw_tip);
                    });
                });
            });

        // Bottom Player Bar
        egui::TopBottomPanel::bottom("player_bar_panel")
            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)))
            .show(ctx, |ui| {
                let player_action = render_player_bar(ui, &mut self.player, &self.palette, t);
                if let PlayerAction::Export(fmt) = player_action {
                    if let Some(ref src) = self.processed_wav_path {
                        let (ext, label) = match fmt {
                            ExportFormat::Wav => ("wav", "WAV Audio"),
                            ExportFormat::Mp3 => ("mp3", "MP3 Audio"),
                        };
                        let default_name =
                            format!("speakvie_{}.{}", Local::now().format("%Y%m%d_%H%M%S"), ext);
                        if let Some(dst) = rfd::FileDialog::new()
                            .set_file_name(&default_name)
                            .add_filter(label, &[ext])
                            .save_file()
                        {
                            match export_audio(src, &dst, fmt) {
                                Ok(()) => {
                                    self.notify(t.msg_exported_audio(dst.display()), false)
                                }
                                Err(err) => self.notify(err, true),
                            }
                        }
                    }
                }
            });

        // Configurable Voice Side Panel (Left or Right)
        let side_panel = if self.settings.ui.sidebar_left {
            egui::SidePanel::left("voice_side_panel")
        } else {
            egui::SidePanel::right("voice_side_panel")
        };
        let side_margin = if self.settings.ui.sidebar_left {
            egui::Margin {
                left: 12,
                right: 6,
                top: 8,
                bottom: 6,
            }
        } else {
            egui::Margin {
                left: 6,
                right: 12,
                top: 8,
                bottom: 6,
            }
        };

        side_panel
            .resizable(true)
            .default_width(self.settings.ui.sidebar_width)
            .width_range(300.0..=520.0)
            .frame(egui::Frame::new().inner_margin(side_margin))
            .show(ctx, |ui| {
                let voice_action = render_voice_panel(
                    ui,
                    &self.palette,
                    &self.storage,
                    &mut self.voice_tab,
                    &mut self.voice_search,
                    &mut self.preset_filter,
                    &self.preset_voices,
                    &mut self.settings.last_preset_voice,
                    &self.cloned_profiles,
                    &mut self.settings.last_cloned_voice_id,
                    &mut self.clone_draft,
                    self.recorder.is_recording,
                    self.recorder.elapsed_sec(),
                    self.recorder.current_level(),
                    self.is_synthesizing,
                    self.busy_voice_op.as_deref(),
                    self.is_ready,
                    self.previewing_voice_id.as_deref(),
                    self.player.current_path.as_deref(),
                    self.player.is_playing(),
                    t,
                );
                self.handle_voice_action(voice_action);
            });

        // Main Central Panel
        let center_margin = if self.settings.ui.sidebar_left {
            egui::Margin {
                left: 6,
                right: 12,
                top: 8,
                bottom: 6,
            }
        } else {
            egui::Margin {
                left: 12,
                right: 6,
                top: 8,
                bottom: 6,
            }
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(center_margin))
            .show(ctx, |ui| {
                if let Some((msg, is_err, _)) = self.banner_message.clone() {
                    let banner_fg = if is_err {
                        self.palette.status_err
                    } else {
                        self.palette.text_primary
                    };
                    let banner_border = if is_err {
                        self.palette.status_err
                    } else {
                        self.palette.border
                    };
                    egui::Frame::new()
                        .fill(self.palette.bg_card)
                        .stroke(egui::Stroke::new(1.0_f32, banner_border))
                        .corner_radius(egui::CornerRadius::same(self.palette.radius))
                        .inner_margin(egui::Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&msg).size(12.5).color(banner_fg));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("×").clicked() {
                                            self.banner_message = None;
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(6.0);
                }

                if !self.has_ffmpeg {
                    ui.label(
                        RichText::new(t.warn_no_ffmpeg)
                            .size(12.0)
                            .color(self.palette.status_warn),
                    );
                    ui.add_space(4.0);
                }

                let progress_ref = self
                    .synth_progress
                    .as_ref()
                    .map(|(c, t, p)| (*c, *t, p.as_str()));
                let player_pos_ms = (self.player.position_sec() * 1000.0).round() as u64;
                let action = render_editor_panel(
                    ui,
                    &self.palette,
                    self.settings.ui.editor_font_size,
                    &mut self.editor_mode,
                    &mut self.input_text,
                    &mut self.srt_cues,
                    self.srt_file_name.as_deref(),
                    &self.output_files,
                    &mut self.confirm_clear_outputs,
                    &mut self.settings.speed,
                    &mut self.settings.pitch_semitones,
                    &mut self.settings.sentence_pause_ms,
                    &mut self.settings.paragraph_pause_ms,
                    &mut self.settings.ui.max_auto_speed,
                    self.is_ready,
                    self.is_synthesizing,
                    progress_ref,
                    self.raw_wav_path.is_some(),
                    self.player.current_path.as_deref(),
                    player_pos_ms,
                    self.player.is_playing(),
                    t,
                );

                match action {
                    EditorAction::None => {}
                    EditorAction::ClearText => self.input_text.clear(),
                    EditorAction::ImportTxt => {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(t.filter_text_label, &["txt"])
                            .pick_file()
                        {
                            match fs::read_to_string(&path) {
                                Ok(content) => self.input_text = content,
                                Err(err) => {
                                    self.notify(t.err_read_txt(&err.to_string()), true);
                                }
                            }
                        }
                    }
                    EditorAction::Generate => self.start_synthesis(),
                    EditorAction::ImportSrt => {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(t.filter_srt_label, &["srt"])
                            .pick_file()
                        {
                            match fs::read_to_string(&path) {
                                Ok(content) => match parse_srt(&content) {
                                    Ok(cues) => {
                                        let count = cues.len();
                                        let name = path
                                            .file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("subtitles.srt")
                                            .to_string();
                                        self.srt_cues = cues;
                                        self.srt_file_name = Some(name.clone());
                                        self.editor_mode = EditorMode::Srt;
                                        self.notify(t.msg_opened_srt(&name, count), false);
                                    }
                                    Err(err) => self.notify(err, true),
                                },
                                Err(err) => {
                                    self.notify(t.err_read_srt(&err.to_string()), true);
                                }
                            }
                        }
                    }
                    EditorAction::ClearSrt => {
                        self.srt_cues.clear();
                        self.srt_file_name = None;
                    }
                    EditorAction::GenerateSrt => self.start_srt_synthesis(),
                    EditorAction::SeekToMs(ms) => {
                        if self.player.current_path.is_some() {
                            self.player.seek(ms as f32 / 1000.0);
                            if !self.player.is_playing() {
                                self.player.play();
                            }
                        }
                    }
                    EditorAction::Cancel => {
                        if let Some(ref client) = self.sidecar {
                            let _ = client.send(&SidecarCommand::Cancel {
                                job_id: self.active_job_id.clone(),
                            });
                        }
                    }
                    EditorAction::ReapplySpeedPitch => {
                        self.storage.save_settings(&self.settings);
                        self.process_and_load_audio(true);
                    }
                    EditorAction::RefreshOutputs => {
                        self.refresh_output_files();
                    }
                    EditorAction::OpenOutputsFolder => {
                        self.open_outputs_folder();
                    }
                    EditorAction::RevealOutputFile(path) => {
                        self.reveal_output_file(&path);
                    }
                    EditorAction::PlayOutputFile(path) => {
                        if !path.is_file() {
                            self.refresh_output_files();
                            self.notify(t.err_file_missing, true);
                        } else if self.player.current_path.as_deref() == Some(path.as_path()) {
                            self.player.toggle();
                        } else {
                            match self.player.load(&path, true) {
                                Ok(()) => {
                                    self.processed_wav_path = Some(path.clone());
                                    let is_raw = path
                                        .file_name()
                                        .and_then(|s| s.to_str())
                                        .is_some_and(|n| n.ends_with("_raw.wav"));
                                    self.raw_wav_path = if is_raw { Some(path) } else { None };
                                }
                                Err(err) => self.notify(err, true),
                            }
                        }
                    }
                    EditorAction::DeleteOutputFile(path) => {
                        if self.player.current_path.as_deref() == Some(path.as_path()) {
                            self.player.stop_and_unload();
                        }
                        if self.raw_wav_path.as_deref() == Some(path.as_path()) {
                            self.raw_wav_path = None;
                        }
                        if self.processed_wav_path.as_deref() == Some(path.as_path()) {
                            self.processed_wav_path = None;
                        }
                        match self.storage.delete_output_file(&path) {
                            Ok(()) => {
                                self.refresh_output_files();
                                self.notify(t.msg_file_deleted, false);
                            }
                            Err(err) => {
                                self.refresh_output_files();
                                self.notify(err, true);
                            }
                        }
                    }
                    EditorAction::ClearAllOutputs => {
                        if self
                            .player
                            .current_path
                            .as_ref()
                            .is_some_and(|p| p.starts_with(&self.storage.outputs_dir))
                        {
                            self.player.stop_and_unload();
                        }
                        if self
                            .raw_wav_path
                            .as_ref()
                            .is_some_and(|p| p.starts_with(&self.storage.outputs_dir))
                        {
                            self.raw_wav_path = None;
                        }
                        if self
                            .processed_wav_path
                            .as_ref()
                            .is_some_and(|p| p.starts_with(&self.storage.outputs_dir))
                        {
                            self.processed_wav_path = None;
                        }
                        match self.storage.clear_output_files() {
                            Ok(count) => {
                                self.refresh_output_files();
                                self.notify(t.msg_deleted_files(count), false);
                            }
                            Err(err) => {
                                self.refresh_output_files();
                                self.notify(err, true);
                            }
                        }
                    }
                }
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.storage.save_settings(&self.settings);
        self.player.stop();
        if let Some(ref client) = self.sidecar {
            client.shutdown();
        }
    }
}
