use std::path::Path;

use egui::{Color32, RichText, ScrollArea, Sense, Slider, TextEdit, Ui};

use crate::sidecar::protocol::PresetVoiceInfo;
use crate::storage::voices::{AppStorage, VoiceProfile};
use crate::ui::i18n::Strings;
use crate::ui::theme::{MediaIcon, ThemePalette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceTab {
    Preset,
    Clone,
}

pub enum VoicePanelAction {
    None,
    PickReferenceMedia,
    StartRecording,
    StopRecording,
    PreviewTrimmedDraft,
    SaveClonedVoice {
        name: String,
        style_tag: String,
    },
    PullEdgeVoice(String),
    BatchImportFolder,
    ImportVoicePack,
    ExportVoicePack,
    PreviewPresetVoice(String),
    PreviewFile(String),
    StopPreview,
    DeleteProfile(String),
}

pub struct CloneDraftState {
    pub pending_wav_path: Option<String>,
    pub pending_duration_sec: f32,
    pub trim_start: f32,
    pub trim_end: f32,
    pub voice_name: String,
    pub style_tag: String,
    pub source_label: String,
}

impl Default for CloneDraftState {
    fn default() -> Self {
        Self {
            pending_wav_path: None,
            pending_duration_sec: 0.0,
            trim_start: 0.0,
            trim_end: 0.0,
            voice_name: String::new(),
            style_tag: "Review phim".into(),
            source_label: "audio".into(),
        }
    }
}

pub const EDGE_REVIEW_TEMPLATES: &[(&str, &str, &str)] = &[
    ("review_nu_hoat_ngon", "Nữ Review Hoạt Ngôn", "Nhịp nhanh"),
    ("review_nu_ke_chuyen", "Nữ Kể Chuyện Phim", "Tông ấm"),
    ("review_nam_tin_tuc", "Nam Review Tin Tức", "Rõ ràng"),
    ("review_nam_tram", "Nam Trầm Review Phim", "Trầm ấm"),
    ("review_nam_kich_tinh", "Nam Lồng Tiếng Kịch Tính", "Cao trào"),
];

pub const STYLE_TAGS: &[&str] = &[
    "Review phim",
    "Lồng tiếng",
    "Kể chuyện",
    "Nam trầm",
    "Nữ hoạt ngôn",
    "Tự nhiên",
];

const PRESET_FILTERS: &[&str] = &[
    "Tất cả",
    "Thuyết minh",
    "Kể chuyện",
    "Tin tức",
    "Tự nhiên",
    "Nữ",
    "Nam",
];

fn split_preset_label(raw: &str) -> (&str, Option<&str>) {
    let clean = raw.trim().trim_start_matches('⭐').trim();
    if let Some((title, meta)) = clean.split_once(" — ") {
        (title.trim(), Some(meta.trim()))
    } else {
        (clean, None)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_voice_panel(
    ui: &mut Ui,
    palette: &ThemePalette,
    storage: &AppStorage,
    active_tab: &mut VoiceTab,
    voice_search: &mut String,
    preset_filter: &mut String,
    preset_voices: &[PresetVoiceInfo],
    selected_preset_id: &mut Option<String>,
    cloned_profiles: &[VoiceProfile],
    selected_clone_id: &mut Option<String>,
    draft: &mut CloneDraftState,
    is_recording: bool,
    recording_elapsed: f32,
    recording_level: f32,
    is_busy: bool,
    busy_voice_op: Option<&str>,
    is_engine_ready: bool,
    previewing_voice_id: Option<&str>,
    playing_path: Option<&Path>,
    is_playing: bool,
    t: &Strings,
) -> VoicePanelAction {
    let mut action = VoicePanelAction::None;
    let op_locked = is_busy || busy_voice_op.is_some();

    palette.card_frame().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(ui.available_height());

            // Tabs right at the top (no redundant header)
            ui.horizontal_wrapped(|ui| {
                let preset_selected = *active_tab == VoiceTab::Preset;
                let clone_selected = *active_tab == VoiceTab::Clone;

                if palette
                    .tab_label(
                        ui,
                        preset_selected,
                        format!("{} ({})", t.tab_presets, preset_voices.len()),
                        13.5,
                    )
                    .clicked()
                {
                    *active_tab = VoiceTab::Preset;
                }
                if palette
                    .tab_label(
                        ui,
                        clone_selected,
                        format!("{} ({})", t.tab_my_voices, cloned_profiles.len()),
                        13.5,
                    )
                    .clicked()
                {
                    *active_tab = VoiceTab::Clone;
                }
            });

            ui.separator();
            ui.add_space(4.0);

            if let Some(op_msg) = busy_voice_op {
                palette.input_frame().show(ui, |ui| {
                    ui.label(RichText::new(op_msg).size(12.0).color(palette.status_warn));
                });
                ui.add_space(6.0);
            }

            match *active_tab {
                VoiceTab::Preset => {
                    if preset_voices.is_empty() {
                        ui.label(RichText::new(t.loading_presets).color(palette.text_muted));
                    } else {
                        let has_search = !voice_search.is_empty();
                        ui.horizontal(|ui| {
                            ui.add(
                                TextEdit::singleline(voice_search)
                                    .hint_text(t.hint_search_voice)
                                    .desired_width(
                                        ui.available_width() - if has_search { 28.0 } else { 0.0 },
                                    ),
                            );
                            if has_search && ui.small_button("×").clicked() {
                                voice_search.clear();
                            }
                        });
                        ui.add_space(4.0);

                        ui.horizontal_wrapped(|ui| {
                            for &flt in PRESET_FILTERS {
                                let active = preset_filter.as_str() == flt;
                                if palette
                                    .pill_label(ui, active, t.preset_filter_label(flt))
                                    .clicked()
                                {
                                    *preset_filter = flt.to_string();
                                }
                            }
                        });
                        ui.add_space(6.0);

                        let query = voice_search.trim().to_lowercase();
                        let flt_low = preset_filter.to_lowercase();
                        let filtered: Vec<&PresetVoiceInfo> = preset_voices
                            .iter()
                            .filter(|v| {
                                let name_low = v.name.to_lowercase();
                                let id_low = v.id.to_lowercase();
                                let matches_query = query.is_empty()
                                    || name_low.contains(&query)
                                    || id_low.contains(&query);
                                let matches_filter = preset_filter == "Tất cả"
                                    || name_low.contains(&flt_low)
                                    || id_low.contains(&flt_low);
                                matches_query && matches_filter
                            })
                            .collect();

                        ScrollArea::vertical()
                            .id_salt("preset_voices_scroll")
                            .show(ui, |ui| {
                                if filtered.is_empty() {
                                    ui.label(
                                        RichText::new(t.empty_filtered_voices)
                                            .color(palette.text_muted),
                                    );
                                } else {
                                    for voice in filtered {
                                        let is_sel = selected_preset_id.as_deref() == Some(&voice.id);
                                        let row_bg = if is_sel {
                                            palette.bg_selected
                                        } else {
                                            palette.bg_input
                                        };
                                        let border = if is_sel { palette.accent } else { palette.border };

                                        let cache_wav = storage.preview_wav_path(&voice.id);
                                        let is_this_generating =
                                            previewing_voice_id == Some(voice.id.as_str());
                                        let is_this_playing = is_playing
                                            && playing_path == Some(cache_wav.as_path());

                                        let (title, meta) = split_preset_label(&voice.name);

                                        egui::Frame::new()
                                            .fill(row_bg)
                                            .stroke(egui::Stroke::new(1.0_f32, border))
                                            .corner_radius(egui::CornerRadius::same(palette.radius))
                                            .inner_margin(egui::Margin::symmetric(10, 7))
                                            .show(ui, |ui| {
                                                let row_w = ui.available_width();
                                                let btn_reserve = 42.0;
                                                let left_w = (row_w - btn_reserve).max(120.0);

                                                ui.horizontal(|ui| {
                                                    ui.allocate_ui(
                                                        egui::vec2(left_w, 0.0),
                                                        |ui| {
                                                            ui.horizontal(|ui| {
                                                                if ui.radio(is_sel, "").clicked() {
                                                                    *selected_preset_id =
                                                                        Some(voice.id.clone());
                                                                }
                                                                ui.vertical(|ui| {
                                                                    if ui
                                                                        .add(
                                                                            egui::Label::new(
                                                                                RichText::new(title)
                                                                                    .strong()
                                                                                    .color(palette.text_primary),
                                                                            )
                                                                            .wrap()
                                                                            .sense(Sense::click()),
                                                                        )
                                                                        .clicked()
                                                                    {
                                                                        *selected_preset_id =
                                                                            Some(voice.id.clone());
                                                                    }
                                                                    if let Some(m) = meta {
                                                                        if ui
                                                                            .add(
                                                                                egui::Label::new(
                                                                                    RichText::new(m)
                                                                                        .size(11.5)
                                                                                        .color(palette.text_muted),
                                                                                )
                                                                                .wrap()
                                                                                .sense(Sense::click()),
                                                                            )
                                                                            .clicked()
                                                                        {
                                                                            *selected_preset_id =
                                                                                Some(voice.id.clone());
                                                                        }
                                                                    }
                                                                });
                                                            });
                                                        },
                                                    );

                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if is_this_generating {
                                                                ui.add_enabled(
                                                                    false,
                                                                    egui::Button::new("...").small(),
                                                                );
                                                            } else if is_this_playing {
                                                                if palette
                                                                    .icon_button(
                                                                        ui,
                                                                        MediaIcon::Pause,
                                                                        egui::vec2(28.0, 24.0),
                                                                        true,
                                                                        true,
                                                                        t.tip_stop,
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    action =
                                                                        VoicePanelAction::StopPreview;
                                                                }
                                                            } else {
                                                                let has_cached = cache_wav.is_file();
                                                                let can_preview = (has_cached || is_engine_ready)
                                                                    && !op_locked
                                                                    && previewing_voice_id
                                                                        .is_none();
                                                                if palette
                                                                    .icon_button(
                                                                        ui,
                                                                        MediaIcon::Play,
                                                                        egui::vec2(28.0, 24.0),
                                                                        false,
                                                                        can_preview,
                                                                        t.tip_preview,
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    *selected_preset_id =
                                                                        Some(voice.id.clone());
                                                                    action = VoicePanelAction::PreviewPresetVoice(
                                                                        voice.id.clone(),
                                                                    );
                                                                }
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                }

                                ui.add_space(8.0);

                                // Collapsible optional review voice downloads (collapsed by default)
                                egui::CollapsingHeader::new(
                                    RichText::new(t.review_samples_header)
                                        .size(12.5)
                                        .color(palette.text_muted),
                                )
                                .id_salt("review_samples_header")
                                .default_open(false)
                                .show(ui, |ui| {
                                    for &(tpl_id, fallback_name, fallback_desc) in EDGE_REVIEW_TEMPLATES {
                                        let (loc_name, loc_desc) = t.review_template_label(tpl_id);
                                        let tpl_name = if loc_name.is_empty() { fallback_name } else { loc_name };
                                        let tpl_desc = if loc_desc.is_empty() { fallback_desc } else { loc_desc };
                                        let already_saved =
                                            preset_voices.iter().any(|v| v.id == tpl_id);
                                        egui::Frame::new()
                                            .fill(palette.bg_card)
                                            .stroke(egui::Stroke::new(1.0_f32, palette.border))
                                            .corner_radius(egui::CornerRadius::same(palette.radius))
                                            .inner_margin(egui::Margin::symmetric(8, 5))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            RichText::new(tpl_name)
                                                                .size(12.5)
                                                                .strong()
                                                                .color(palette.text_primary),
                                                        );
                                                        ui.label(
                                                            RichText::new(tpl_desc)
                                                                .size(11.0)
                                                                .color(palette.text_muted),
                                                        );
                                                    });
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if already_saved {
                                                                ui.label(
                                                                    RichText::new(t.lbl_downloaded)
                                                                        .size(11.5)
                                                                        .color(palette.status_ok),
                                                                );
                                                            } else if ui
                                                                .add_enabled(
                                                                    is_engine_ready && !op_locked,
                                                                    egui::Button::new(t.btn_download).small(),
                                                                )
                                                                .clicked()
                                                            {
                                                                action =
                                                                    VoicePanelAction::PullEdgeVoice(
                                                                        tpl_id.to_string(),
                                                                    );
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(3.0);
                                    }
                                });
                            });
                    }
                }
                VoiceTab::Clone => {
                    ScrollArea::vertical()
                        .id_salt("clone_hub_outer_scroll")
                        .show(ui, |ui| {

                            // Compact 1-row action bar
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .add_enabled(
                                        !is_recording && !op_locked,
                                        egui::Button::new(t.btn_add_file).small(),
                                    )
                                    .on_hover_text(t.tip_add_file)
                                    .clicked()
                                {
                                    action = VoicePanelAction::PickReferenceMedia;
                                }

                                if is_recording {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(t.stop_recording_label(recording_elapsed))
                                                    .color(Color32::WHITE)
                                                    .strong(),
                                            )
                                            .fill(palette.status_err)
                                            .small(),
                                        )
                                        .clicked()
                                    {
                                        action = VoicePanelAction::StopRecording;
                                    }
                                } else if ui
                                    .add_enabled(!op_locked, egui::Button::new(t.btn_record).small())
                                    .clicked()
                                {
                                    action = VoicePanelAction::StartRecording;
                                }

                                if ui
                                    .add_enabled(
                                        is_engine_ready && !op_locked,
                                        egui::Button::new(t.btn_batch_folder).small(),
                                    )
                                    .on_hover_text(t.tip_batch_folder)
                                    .clicked()
                                {
                                    action = VoicePanelAction::BatchImportFolder;
                                }

                                if ui
                                    .add_enabled(
                                        is_engine_ready && !op_locked,
                                        egui::Button::new(t.btn_import).small(),
                                    )
                                    .on_hover_text(t.tip_import_pack)
                                    .clicked()
                                {
                                    action = VoicePanelAction::ImportVoicePack;
                                }

                                if ui
                                    .add_enabled(
                                        !cloned_profiles.is_empty() && !op_locked,
                                        egui::Button::new(t.btn_export).small(),
                                    )
                                    .on_hover_text(t.tip_export_pack)
                                    .clicked()
                                {
                                    action = VoicePanelAction::ExportVoicePack;
                                }
                            });

                            if is_recording {
                                ui.add_space(6.0);
                                let vu = (recording_level * 4.0).clamp(0.0, 1.0);
                                ui.add(
                                    egui::ProgressBar::new(vu)
                                        .desired_width(ui.available_width())
                                        .fill(palette.status_ok),
                                );
                            }

                            // Pending trim/save card
                            if let Some(ref wav) = draft.pending_wav_path {
                                ui.add_space(6.0);
                                egui::Frame::new()
                                    .fill(palette.bg_input)
                                    .stroke(egui::Stroke::new(1.0_f32, palette.accent))
                                    .corner_radius(egui::CornerRadius::same(palette.radius))
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(t.sample_duration_label(draft.pending_duration_sec))
                                                    .color(palette.status_ok)
                                                    .strong(),
                                            );
                                            let is_pending_playing = is_playing
                                                && playing_path == Some(Path::new(wav.as_str()));
                                            if is_pending_playing {
                                                if palette
                                                    .icon_button(
                                                        ui,
                                                        MediaIcon::Pause,
                                                        egui::vec2(28.0, 24.0),
                                                        true,
                                                        true,
                                                        t.tip_stop,
                                                    )
                                                    .clicked()
                                                {
                                                    action = VoicePanelAction::StopPreview;
                                                }
                                            } else if palette
                                                .icon_button(
                                                    ui,
                                                    MediaIcon::Play,
                                                    egui::vec2(28.0, 24.0),
                                                    false,
                                                    true,
                                                    t.tip_preview,
                                                )
                                                .clicked()
                                            {
                                                action = VoicePanelAction::PreviewTrimmedDraft;
                                            }
                                        });

                                        if draft.pending_duration_sec > 1.5 {
                                            let max_dur = draft.pending_duration_sec;
                                            ui.add_space(4.0);
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(t.lbl_from).size(12.0).color(palette.text_muted));
                                                ui.add(
                                                    Slider::new(&mut draft.trim_start, 0.0..=(max_dur - 0.5).max(0.1))
                                                        .step_by(0.1)
                                                        .suffix("s"),
                                                );
                                                if draft.trim_end <= draft.trim_start + 0.5 {
                                                    draft.trim_end = (draft.trim_start + 5.0).min(max_dur);
                                                }
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(t.lbl_to).size(12.0).color(palette.text_muted));
                                                ui.add(
                                                    Slider::new(&mut draft.trim_end, (draft.trim_start + 0.5).min(max_dur)..=max_dur)
                                                        .step_by(0.1)
                                                        .suffix("s"),
                                                );
                                            });
                                        }

                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(t.lbl_name).size(12.0).color(palette.text_muted));
                                            ui.add(
                                                TextEdit::singleline(&mut draft.voice_name)
                                                    .hint_text(t.hint_voice_name)
                                                    .desired_width(f32::INFINITY),
                                            );
                                        });
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(t.lbl_style).size(12.0).color(palette.text_muted));
                                            egui::ComboBox::from_id_salt("draft_style_combo")
                                                .selected_text(t.style_tag_label(&draft.style_tag))
                                                .show_ui(ui, |ui| {
                                                    for &tag in STYLE_TAGS {
                                                        ui.selectable_value(
                                                            &mut draft.style_tag,
                                                            tag.to_string(),
                                                            t.style_tag_label(tag),
                                                        );
                                                    }
                                                });
                                        });
                                        ui.add_space(6.0);
                                        let can_save = !draft.voice_name.trim().is_empty()
                                            && is_engine_ready
                                            && !op_locked;
                                        if ui
                                            .add_enabled(
                                                can_save,
                                                egui::Button::new(
                                                    RichText::new(t.btn_save_voice)
                                                        .color(if can_save { palette.accent_fg } else { palette.text_muted })
                                                        .strong(),
                                                )
                                                .fill(if can_save { palette.accent } else { palette.bg_card }),
                                            )
                                            .clicked()
                                        {
                                            action = VoicePanelAction::SaveClonedVoice {
                                                name: draft.voice_name.trim().to_string(),
                                                style_tag: draft.style_tag.clone(),
                                            };
                                        }
                                    });
                            }

                            ui.add_space(8.0);

                            // User's saved voices right on top
                            if cloned_profiles.is_empty() {
                                ui.label(
                                    RichText::new(t.empty_cloned_voices)
                                        .size(12.0)
                                        .color(palette.text_muted),
                                );
                            } else {
                                for profile in cloned_profiles {
                                    let is_sel = selected_clone_id.as_deref() == Some(&profile.id);
                                    let row_bg = if is_sel {
                                        palette.bg_selected
                                    } else {
                                        palette.bg_input
                                    };
                                    let border = if is_sel { palette.accent } else { palette.border };

                                    let has_wav = !profile.wav_path.is_empty()
                                        && Path::new(&profile.wav_path).is_file();
                                    let is_this_playing = has_wav
                                        && is_playing
                                        && playing_path == Some(Path::new(&profile.wav_path));

                                    egui::Frame::new()
                                        .fill(row_bg)
                                        .stroke(egui::Stroke::new(1.0_f32, border))
                                        .corner_radius(egui::CornerRadius::same(palette.radius))
                                        .inner_margin(egui::Margin::symmetric(10, 7))
                                        .show(ui, |ui| {
                                            let row_w = ui.available_width();
                                            let btn_reserve = if has_wav { 86.0 } else { 52.0 };
                                            let left_w = (row_w - btn_reserve).max(110.0);

                                            ui.horizontal(|ui| {
                                                ui.allocate_ui(egui::vec2(left_w, 0.0), |ui| {
                                                    ui.horizontal(|ui| {
                                                        if ui.radio(is_sel, "").clicked() {
                                                            *selected_clone_id =
                                                                Some(profile.id.clone());
                                                        }
                                                        ui.vertical(|ui| {
                                                            if ui
                                                                .add(
                                                                    egui::Label::new(
                                                                        RichText::new(&profile.name)
                                                                            .strong()
                                                                            .color(palette.text_primary),
                                                                    )
                                                                    .wrap()
                                                                    .sense(Sense::click()),
                                                                )
                                                                .clicked()
                                                            {
                                                                *selected_clone_id =
                                                                    Some(profile.id.clone());
                                                            }
                                                            if ui
                                                                .add(
                                                                    egui::Label::new(
                                                                        RichText::new(format!(
                                                                            "{} • {:.1}s",
                                                                            t.style_tag_label(&profile.style_tag),
                                                                            profile.duration_sec,
                                                                        ))
                                                                        .size(11.5)
                                                                        .color(palette.text_muted),
                                                                    )
                                                                    .sense(Sense::click()),
                                                                )
                                                                .clicked()
                                                            {
                                                                *selected_clone_id =
                                                                    Some(profile.id.clone());
                                                            }
                                                        });
                                                    });
                                                });

                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Center),
                                                    |ui| {
                                                        if ui
                                                            .add_enabled(
                                                                !op_locked,
                                                                egui::Button::new(t.btn_delete).small(),
                                                            )
                                                            .clicked()
                                                        {
                                                            action = VoicePanelAction::DeleteProfile(
                                                                profile.id.clone(),
                                                            );
                                                        }
                                                        if has_wav {
                                                            if is_this_playing {
                                                                if palette
                                                                    .icon_button(
                                                                        ui,
                                                                        MediaIcon::Pause,
                                                                        egui::vec2(28.0, 24.0),
                                                                        true,
                                                                        true,
                                                                        t.tip_stop,
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    action = VoicePanelAction::StopPreview;
                                                                }
                                                            } else if palette
                                                                .icon_button(
                                                                    ui,
                                                                    MediaIcon::Play,
                                                                    egui::vec2(28.0, 24.0),
                                                                    false,
                                                                    true,
                                                                    t.tip_preview_sample,
                                                                )
                                                                .clicked()
                                                            {
                                                                action = VoicePanelAction::PreviewFile(
                                                                    profile.wav_path.clone(),
                                                                );
                                                            }
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                    ui.add_space(4.0);
                                }
                            }
                        });
                }
            }
        });
    });

    action
}
