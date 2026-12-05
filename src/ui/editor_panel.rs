use std::path::{Path, PathBuf};

use egui::{Color32, FontId, ProgressBar, RichText, ScrollArea, Slider, TextEdit, Ui};

use crate::srt::{format_ms, CueFitStatus, SrtCue};
use crate::storage::voices::{format_duration_short, format_file_size, OutputFileEntry};
use crate::ui::i18n::Strings;
use crate::ui::theme::{MediaIcon, ThemePalette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorMode {
    PlainText,
    Srt,
    Outputs,
}

pub enum EditorAction {
    None,
    ImportTxt,
    ClearText,
    Generate,
    ImportSrt,
    ClearSrt,
    GenerateSrt,
    SeekToMs(u64),
    Cancel,
    ReapplySpeedPitch,
    RefreshOutputs,
    OpenOutputsFolder,
    RevealOutputFile(PathBuf),
    PlayOutputFile(PathBuf),
    DeleteOutputFile(PathBuf),
    ClearAllOutputs,
}

#[allow(clippy::too_many_arguments)]
pub fn render_editor_panel(
    ui: &mut Ui,
    palette: &ThemePalette,
    editor_font_size: f32,
    mode: &mut EditorMode,
    text: &mut String,
    srt_cues: &mut [SrtCue],
    srt_file_name: Option<&str>,
    output_files: &[OutputFileEntry],
    confirm_clear_outputs: &mut bool,
    speed: &mut f32,
    pitch_semitones: &mut f32,
    sentence_pause_ms: &mut u32,
    paragraph_pause_ms: &mut u32,
    max_auto_speed: &mut f32,
    is_ready: bool,
    is_synthesizing: bool,
    progress: Option<(usize, usize, &str)>,
    has_raw_wav: bool,
    current_playing_path: Option<&Path>,
    player_pos_ms: u64,
    is_playing: bool,
    t: &Strings,
) -> EditorAction {
    let mut action = EditorAction::None;

    palette.card_frame().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());

            // Top Mode Tabs + Minimal Toolbar
            ui.horizontal(|ui| {
                if palette
                    .tab_label(ui, *mode == EditorMode::PlainText, t.tab_text, 13.5)
                    .clicked()
                    && !is_synthesizing
                {
                    *mode = EditorMode::PlainText;
                }

                let srt_label = if srt_cues.is_empty() {
                    t.tab_srt.to_string()
                } else {
                    format!("{} ({})", t.tab_srt, srt_cues.len())
                };
                if palette
                    .tab_label(ui, *mode == EditorMode::Srt, srt_label, 13.5)
                    .clicked()
                    && !is_synthesizing
                {
                    *mode = EditorMode::Srt;
                }

                let outputs_label = if output_files.is_empty() {
                    t.tab_outputs.to_string()
                } else {
                    format!("{} ({})", t.tab_outputs, output_files.len())
                };
                if palette
                    .tab_label(ui, *mode == EditorMode::Outputs, outputs_label, 13.5)
                    .clicked()
                {
                    *mode = EditorMode::Outputs;
                    *confirm_clear_outputs = false;
                    action = EditorAction::RefreshOutputs;
                }

                ui.add_space(8.0);

                match *mode {
                    EditorMode::PlainText => {
                        let char_count = text.chars().count();
                        let word_count = text.split_whitespace().count();
                        ui.label(
                            RichText::new(t.text_stats(word_count, char_count))
                                .size(12.0)
                                .color(palette.text_muted),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !is_synthesizing && !text.is_empty(),
                                    egui::Button::new(t.btn_clear).small(),
                                )
                                .clicked()
                            {
                                action = EditorAction::ClearText;
                            }
                            if ui
                                .add_enabled(!is_synthesizing, egui::Button::new(t.btn_open_txt).small())
                                .clicked()
                            {
                                action = EditorAction::ImportTxt;
                            }
                        });
                    }
                    EditorMode::Srt => {
                        if !srt_cues.is_empty() {
                            let total_ms = srt_cues.last().map(|c| c.end_ms).unwrap_or(0);
                            let overflow_count = srt_cues
                                .iter()
                                .filter(|c| c.status == CueFitStatus::Overflowed)
                                .count();
                            let file_title = srt_file_name.unwrap_or("subtitles.srt");
                            let info = t.srt_summary(file_title, &format_ms(total_ms), overflow_count);
                            ui.label(RichText::new(info).size(12.0).color(if overflow_count > 0 {
                                palette.status_warn
                            } else {
                                palette.text_muted
                            }));
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !is_synthesizing && !srt_cues.is_empty(),
                                    egui::Button::new(t.btn_clear).small(),
                                )
                                .clicked()
                            {
                                action = EditorAction::ClearSrt;
                            }
                            if ui
                                .add_enabled(!is_synthesizing, egui::Button::new(t.btn_open_srt).small())
                                .clicked()
                            {
                                action = EditorAction::ImportSrt;
                            }
                        });
                    }
                    EditorMode::Outputs => {
                        let total_bytes: u64 = output_files.iter().map(|f| f.size_bytes).sum();
                        ui.label(
                            RichText::new(
                                t.outputs_summary(output_files.len(), &format_file_size(total_bytes)),
                            )
                            .size(12.0)
                            .color(palette.text_muted),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !output_files.is_empty() {
                                if *confirm_clear_outputs {
                                    if ui
                                        .add_enabled(
                                            !is_synthesizing,
                                            egui::Button::new(
                                                RichText::new(t.btn_confirm_delete_all)
                                                    .color(palette.status_err)
                                                    .strong(),
                                            )
                                            .small(),
                                        )
                                        .clicked()
                                    {
                                        *confirm_clear_outputs = false;
                                        action = EditorAction::ClearAllOutputs;
                                    }
                                    if ui.small_button(t.btn_cancel).clicked() {
                                        *confirm_clear_outputs = false;
                                    }
                                } else if ui
                                    .add_enabled(
                                        !is_synthesizing,
                                        egui::Button::new(t.btn_clear_all).small(),
                                    )
                                    .clicked()
                                {
                                    *confirm_clear_outputs = true;
                                }
                            }
                            if ui.small_button(t.btn_refresh).clicked() {
                                action = EditorAction::RefreshOutputs;
                            }
                            if ui.small_button(t.btn_open_folder).clicked() {
                                action = EditorAction::OpenOutputsFolder;
                            }
                        });
                    }
                }
            });

            ui.separator();
            ui.add_space(4.0);

            match *mode {
                EditorMode::PlainText => {
                    let reserve_bottom = if progress.is_some() { 180.0 } else { 132.0 };
                    let editor_height = (ui.available_height() - reserve_bottom).max(200.0);

                    palette.input_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ScrollArea::vertical()
                            .id_salt("editor_text_scroll")
                            .max_height(editor_height)
                            .min_scrolled_height(editor_height)
                            .show(ui, |ui| {
                                ui.add_enabled(
                                    !is_synthesizing,
                                    TextEdit::multiline(text)
                                        .font(FontId::proportional(editor_font_size))
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(14)
                                        .frame(false)
                                        .hint_text(t.hint_enter_text),
                                );
                            });
                    });

                    ui.add_space(8.0);

                    // Compact 2x2 controls without extra section heading
                    egui::Grid::new("prosody_grid_2x2")
                        .num_columns(7)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new(t.lbl_speed).size(12.5).color(palette.text_muted));
                            ui.add(Slider::new(speed, 0.5..=2.0).step_by(0.05).show_value(false));
                            ui.label(
                                RichText::new(format!("{:.2}x", *speed))
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_primary),
                            );

                            ui.label(RichText::new(t.lbl_pitch).size(12.5).color(palette.text_muted));
                            ui.add(
                                Slider::new(pitch_semitones, -6.0..=6.0)
                                    .step_by(0.5)
                                    .show_value(false),
                            );
                            ui.label(
                                RichText::new(format!("{:+.1}", *pitch_semitones))
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_primary),
                            );

                            if ui.small_button(t.btn_reset).clicked() {
                                *speed = 1.0;
                                *pitch_semitones = 0.0;
                                *sentence_pause_ms = 250;
                                *paragraph_pause_ms = 550;
                            }
                            ui.end_row();

                            ui.label(
                                RichText::new(t.lbl_sentence_pause)
                                    .size(12.5)
                                    .color(palette.text_muted),
                            );
                            ui.add(
                                Slider::new(sentence_pause_ms, 100..=800)
                                    .step_by(50.0)
                                    .show_value(false),
                            );
                            ui.label(
                                RichText::new(format!("{}ms", *sentence_pause_ms))
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_muted),
                            );

                            ui.label(
                                RichText::new(t.lbl_paragraph_pause)
                                    .size(12.5)
                                    .color(palette.text_muted),
                            );
                            ui.add(
                                Slider::new(paragraph_pause_ms, 200..=1200)
                                    .step_by(50.0)
                                    .show_value(false),
                            );
                            ui.label(
                                RichText::new(format!("{}ms", *paragraph_pause_ms))
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_muted),
                            );
                            ui.label("");
                            ui.end_row();
                        });

                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if is_synthesizing {
                            let cancel_btn = egui::Button::new(
                                RichText::new(t.btn_cancel).strong().color(Color32::WHITE),
                            )
                            .fill(palette.status_err)
                            .min_size(egui::vec2(100.0, 34.0));
                            if ui.add(cancel_btn).clicked() {
                                action = EditorAction::Cancel;
                            }
                        } else {
                            let can_gen = is_ready && !text.trim().is_empty();
                            let gen_btn = egui::Button::new(
                                RichText::new(t.btn_generate)
                                    .size(14.0)
                                    .strong()
                                    .color(if can_gen { palette.accent_fg } else { palette.text_muted }),
                            )
                            .fill(if can_gen { palette.accent } else { palette.bg_input })
                            .min_size(egui::vec2(130.0, 34.0));
                            if ui.add_enabled(can_gen, gen_btn).clicked() {
                                action = EditorAction::Generate;
                            }

                            if has_raw_wav {
                                let apply_btn =
                                    egui::Button::new(t.btn_reapply_speed_pitch)
                                        .min_size(egui::vec2(160.0, 34.0));
                                if ui.add(apply_btn).clicked() {
                                    action = EditorAction::ReapplySpeedPitch;
                                }
                            }
                        }
                    });
                }
                EditorMode::Srt => {
                    let reserve_bottom = if progress.is_some() { 155.0 } else { 108.0 };
                    let table_height = (ui.available_height() - reserve_bottom).max(200.0);

                    palette.input_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(table_height);

                        if srt_cues.is_empty() {
                            ui.allocate_ui(egui::vec2(ui.available_width(), table_height), |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space((table_height * 0.36).max(20.0));
                                    if ui
                                        .add_enabled(
                                            !is_synthesizing,
                                            egui::Button::new(
                                                RichText::new(t.btn_pick_srt)
                                                    .size(14.0)
                                                    .strong()
                                                    .color(palette.accent_fg),
                                            )
                                            .fill(palette.accent)
                                            .min_size(egui::vec2(160.0, 36.0)),
                                        )
                                        .clicked()
                                    {
                                        action = EditorAction::ImportSrt;
                                    }
                                });
                            });
                        } else {
                            ScrollArea::vertical()
                                .id_salt("srt_cues_scroll")
                                .max_height(table_height)
                                .min_scrolled_height(table_height)
                                .show(ui, |ui| {
                                    for cue in srt_cues.iter_mut() {
                                        let is_current = is_playing
                                            && player_pos_ms >= cue.start_ms
                                            && player_pos_ms <= cue.end_ms;
                                        let row_bg = if is_current {
                                            palette.bg_selected
                                        } else {
                                            palette.bg_card
                                        };
                                        let row_border = if is_current {
                                            palette.accent
                                        } else {
                                            palette.border
                                        };

                                        egui::Frame::new()
                                            .fill(row_bg)
                                            .stroke(egui::Stroke::new(1.0_f32, row_border))
                                            .corner_radius(egui::CornerRadius::same(palette.radius))
                                            .inner_margin(egui::Margin::symmetric(8, 5))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(format!("{}", cue.index))
                                                            .monospace()
                                                            .size(11.5)
                                                            .color(palette.text_muted),
                                                    );

                                                    let ts_label = format!(
                                                        "{} - {}",
                                                        format_ms(cue.start_ms),
                                                        format_ms(cue.end_ms)
                                                    );
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new(ts_label)
                                                                    .monospace()
                                                                    .size(11.5)
                                                                    .color(palette.text_primary),
                                                            )
                                                            .small(),
                                                        )
                                                        .clicked()
                                                    {
                                                        action = EditorAction::SeekToMs(cue.start_ms);
                                                    }

                                                    let text_w = (ui.available_width() - 72.0).max(150.0);
                                                    let edit_resp = ui.add_enabled(
                                                        !is_synthesizing,
                                                        TextEdit::singleline(&mut cue.text)
                                                            .font(FontId::proportional(
                                                                (editor_font_size - 1.0).max(12.5),
                                                            ))
                                                            .desired_width(text_w),
                                                    );
                                                    if edit_resp.changed() {
                                                        cue.status = CueFitStatus::Pending;
                                                        cue.actual_duration_ms = None;
                                                        cue.applied_speed = None;
                                                    }

                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                        |ui| {
                                                            let (badge_txt, badge_col) = match cue.status {
                                                                CueFitStatus::Pending => (
                                                                    format!("{:.1}s", cue.slot_duration_sec()),
                                                                    palette.text_muted,
                                                                ),
                                                                CueFitStatus::Exact => {
                                                                    (t.cue_exact.to_string(), palette.status_ok)
                                                                }
                                                                CueFitStatus::Compressed => (
                                                                    format!(
                                                                        "{:.2}x",
                                                                        cue.applied_speed.unwrap_or(1.0)
                                                                    ),
                                                                    palette.accent,
                                                                ),
                                                                CueFitStatus::Overflowed => {
                                                                    (t.cue_overflow.to_string(), palette.status_err)
                                                                }
                                                            };
                                                            ui.label(
                                                                RichText::new(badge_txt)
                                                                    .size(11.5)
                                                                    .strong()
                                                                    .color(badge_col),
                                                            );
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(3.0);
                                    }
                                });
                        }
                    });

                    ui.add_space(8.0);

                    egui::Grid::new("srt_prosody_grid")
                        .num_columns(10)
                        .spacing([8.0, 5.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new(t.lbl_speed).size(12.5).color(palette.text_muted));
                            ui.add(Slider::new(speed, 0.8..=1.4).step_by(0.05).show_value(false));
                            ui.label(
                                RichText::new(format!("{:.2}x", *speed))
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_primary),
                            );

                            ui.label(RichText::new(t.lbl_pitch).size(12.5).color(palette.text_muted));
                            ui.add(
                                Slider::new(pitch_semitones, -6.0..=6.0)
                                    .step_by(0.5)
                                    .show_value(false),
                            );
                            ui.label(
                                RichText::new(format!("{:+.1}", *pitch_semitones))
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_primary),
                            );

                            ui.label(
                                RichText::new(t.lbl_max_srt_speed)
                                    .size(12.5)
                                    .color(palette.text_muted),
                            );
                            ui.add(
                                Slider::new(max_auto_speed, 1.2..=1.8)
                                    .step_by(0.05)
                                    .show_value(false),
                            );
                            ui.label(
                                RichText::new(format!("{:.2}x", *max_auto_speed))
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_primary),
                            );

                            if ui.small_button(t.btn_reset).clicked() {
                                *speed = 1.0;
                                *pitch_semitones = 0.0;
                                *max_auto_speed = 1.5;
                            }
                            ui.end_row();
                        });

                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if is_synthesizing {
                            let cancel_btn = egui::Button::new(
                                RichText::new(t.btn_cancel).strong().color(Color32::WHITE),
                            )
                            .fill(palette.status_err)
                            .min_size(egui::vec2(100.0, 34.0));
                            if ui.add(cancel_btn).clicked() {
                                action = EditorAction::Cancel;
                            }
                        } else {
                            let can_gen = is_ready && !srt_cues.is_empty();
                            let gen_btn = egui::Button::new(
                                RichText::new(t.btn_generate_srt)
                                    .size(14.0)
                                    .strong()
                                    .color(if can_gen { palette.accent_fg } else { palette.text_muted }),
                            )
                            .fill(if can_gen { palette.accent } else { palette.bg_input })
                            .min_size(egui::vec2(140.0, 34.0));
                            if ui.add_enabled(can_gen, gen_btn).clicked() {
                                action = EditorAction::GenerateSrt;
                            }
                        }
                    });
                }
                EditorMode::Outputs => {
                    let reserve_bottom = if progress.is_some() { 84.0 } else { 20.0 };
                    let list_height = (ui.available_height() - reserve_bottom).max(200.0);

                    palette.input_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(list_height);

                        if output_files.is_empty() {
                            ui.allocate_ui(egui::vec2(ui.available_width(), list_height), |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space((list_height * 0.36).max(20.0));
                                    ui.label(
                                        RichText::new(t.empty_outputs)
                                            .size(13.5)
                                            .color(palette.text_muted),
                                    );
                                    ui.add_space(10.0);
                                    if ui
                                        .add(
                                            egui::Button::new(t.btn_open_folder)
                                                .min_size(egui::vec2(130.0, 32.0)),
                                        )
                                        .clicked()
                                    {
                                        action = EditorAction::OpenOutputsFolder;
                                    }
                                });
                            });
                        } else {
                            ScrollArea::vertical()
                                .id_salt("outputs_list_scroll")
                                .max_height(list_height)
                                .min_scrolled_height(list_height)
                                .show(ui, |ui| {
                                    for entry in output_files {
                                        let is_loaded = current_playing_path
                                            == Some(entry.path.as_path());
                                        let row_bg = if is_loaded {
                                            palette.bg_selected
                                        } else {
                                            palette.bg_card
                                        };
                                        let row_border = if is_loaded {
                                            palette.accent
                                        } else {
                                            palette.border
                                        };

                                        egui::Frame::new()
                                            .fill(row_bg)
                                            .stroke(egui::Stroke::new(1.0_f32, row_border))
                                            .corner_radius(egui::CornerRadius::same(palette.radius))
                                            .inner_margin(egui::Margin::symmetric(10, 7))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.vertical(|ui| {
                                                        ui.horizontal(|ui| {
                                                            let (tag_txt, tag_col) = if entry.is_srt {
                                                                (t.tab_srt, palette.accent)
                                                            } else {
                                                                (t.tag_text, palette.text_muted)
                                                            };
                                                            ui.label(
                                                                RichText::new(tag_txt)
                                                                    .size(11.5)
                                                                    .strong()
                                                                    .color(tag_col),
                                                            );
                                                            ui.label(
                                                                RichText::new(&entry.file_name)
                                                                    .size(13.0)
                                                                    .strong()
                                                                    .color(palette.text_primary),
                                                            );
                                                        });

                                                        let dur_txt = entry
                                                            .duration_sec
                                                            .map(format_duration_short)
                                                            .unwrap_or_else(|| "--:--".into());
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{dur_txt}  •  {}  •  {}",
                                                                format_file_size(entry.size_bytes),
                                                                entry.modified_at
                                                            ))
                                                            .size(11.5)
                                                            .color(palette.text_muted),
                                                        );
                                                    });

                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if ui
                                                                .add(
                                                                    egui::Button::new(
                                                                        RichText::new(t.btn_delete)
                                                                            .color(palette.status_err),
                                                                    )
                                                                    .small(),
                                                                )
                                                                .clicked()
                                                            {
                                                                action =
                                                                    EditorAction::DeleteOutputFile(
                                                                        entry.path.clone(),
                                                                    );
                                                            }

                                                            if ui
                                                                .small_button(t.btn_folder)
                                                                .on_hover_text(t.tip_reveal_explorer)
                                                                .clicked()
                                                            {
                                                                action =
                                                                    EditorAction::RevealOutputFile(
                                                                        entry.path.clone(),
                                                                    );
                                                            }

                                                            let is_playing_this =
                                                                is_loaded && is_playing;
                                                            let play_icon = if is_playing_this {
                                                                MediaIcon::Pause
                                                            } else {
                                                                MediaIcon::Play
                                                            };
                                                            let play_tip = if is_playing_this {
                                                                t.tip_pause
                                                            } else {
                                                                t.tip_play
                                                            };
                                                            if palette
                                                                .icon_button(
                                                                    ui,
                                                                    play_icon,
                                                                    egui::vec2(28.0, 24.0),
                                                                    is_playing_this,
                                                                    true,
                                                                    play_tip,
                                                                )
                                                                .clicked()
                                                            {
                                                                action =
                                                                    EditorAction::PlayOutputFile(
                                                                        entry.path.clone(),
                                                                    );
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                });
                        }
                    });
                }
            }

            if let Some((cur, total, preview)) = progress {
                ui.add_space(6.0);
                let frac = if total > 0 {
                    (cur as f32 / total as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                ui.add(
                    ProgressBar::new(frac)
                        .text(format!("{cur}/{total}"))
                        .animate(true),
                );
                ui.label(
                    RichText::new(preview)
                        .size(11.5)
                        .color(palette.text_muted),
                );
            }
        });
    });

    action
}
