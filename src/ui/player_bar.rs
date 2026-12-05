use egui::{Pos2, Rect, RichText, Sense, Slider, Stroke, Ui};

use crate::audio::ffmpeg::ExportFormat;
use crate::audio::player::AudioPlayer;
use crate::ui::i18n::Strings;
use crate::ui::theme::{MediaIcon, ThemePalette};

pub enum PlayerAction {
    None,
    Export(ExportFormat),
}

fn format_mm_ss(sec: f32) -> String {
    let total = sec.max(0.0).round() as u32;
    let m = total / 60;
    let s = total % 60;
    format!("{m:02}:{s:02}")
}

pub fn render_player_bar(
    ui: &mut Ui,
    player: &mut AudioPlayer,
    palette: &ThemePalette,
    t: &Strings,
) -> PlayerAction {
    let mut action = PlayerAction::None;
    let has_audio = player.current_path.is_some();

    palette.card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            let is_playing = player.is_playing();
            let play_icon = if is_playing {
                MediaIcon::Pause
            } else {
                MediaIcon::Play
            };
            let play_tip = if is_playing { t.tip_pause } else { t.tip_play };
            if palette
                .icon_button(
                    ui,
                    play_icon,
                    egui::vec2(36.0, 32.0),
                    has_audio,
                    has_audio,
                    play_tip,
                )
                .clicked()
            {
                player.toggle();
            }

            if palette
                .icon_button(
                    ui,
                    MediaIcon::Stop,
                    egui::vec2(34.0, 32.0),
                    false,
                    has_audio,
                    t.tip_stop,
                )
                .clicked()
            {
                player.stop();
            }

            let cur_pos = player.position_sec();
            let total_dur = player.duration_sec;
            ui.label(
                RichText::new(format!("{} / {}", format_mm_ss(cur_pos), format_mm_ss(total_dur)))
                    .monospace()
                    .size(12.0)
                    .color(palette.text_primary),
            );

            // Interactive Waveform
            let export_reserve = 275.0;
            let wave_width = (ui.available_width() - export_reserve).max(140.0);
            let wave_size = egui::vec2(wave_width, 34.0);
            let (rect, response) = ui.allocate_exact_size(wave_size, Sense::click_and_drag());

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, palette.radius as f32, palette.bg_input);
            painter.rect_stroke(
                rect,
                palette.radius as f32,
                Stroke::new(1.0_f32, palette.border),
                egui::StrokeKind::Inside,
            );

            let progress = if total_dur > 0.0 {
                (cur_pos / total_dur).clamp(0.0, 1.0)
            } else {
                0.0
            };

            if player.waveform_peaks.is_empty() {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    t.empty_waveform,
                    egui::FontId::proportional(11.5),
                    palette.text_muted,
                );
            } else {
                let inner = rect.shrink2(egui::vec2(6.0, 5.0));
                let bars = player.waveform_peaks.len();
                let bar_step = inner.width() / bars as f32;
                let bar_w = (bar_step * 0.62).max(1.5);
                let mid_y = inner.center().y;

                for (i, &peak) in player.waveform_peaks.iter().enumerate() {
                    let frac = i as f32 / bars as f32;
                    let x = inner.left() + i as f32 * bar_step + bar_step * 0.5;
                    let half_h = (peak * inner.height() * 0.48).max(2.0);
                    let bar_rect = Rect::from_center_size(
                        Pos2::new(x, mid_y),
                        egui::vec2(bar_w, half_h * 2.0),
                    );
                    let color = if frac <= progress {
                        palette.wave_played
                    } else {
                        palette.wave_unplayed
                    };
                    painter.rect_filled(bar_rect, 1.5, color);
                }

                if has_audio {
                    let head_x = inner.left() + inner.width() * progress;
                    painter.line_segment(
                        [
                            Pos2::new(head_x, rect.top() + 2.0),
                            Pos2::new(head_x, rect.bottom() - 2.0),
                        ],
                        Stroke::new(1.5_f32, palette.wave_head),
                    );
                }

                if (response.clicked() || response.dragged()) && total_dur > 0.0 {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let inner_w = inner.width().max(1.0);
                        let ratio = ((pos.x - inner.left()) / inner_w).clamp(0.0, 1.0);
                        player.seek(ratio * total_dur);
                    }
                }
            }

            // Volume
            ui.label(RichText::new(t.lbl_volume).size(12.0).color(palette.text_muted));
            let mut vol = player.volume;
            if ui
                .add(
                    Slider::new(&mut vol, 0.0..=1.0)
                        .show_value(false)
                        .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                )
                .changed()
            {
                player.set_volume(vol);
            }

            // Export WAV & MP3
            if ui
                .add_enabled(has_audio, egui::Button::new("WAV").min_size(egui::vec2(56.0, 32.0)))
                .clicked()
            {
                action = PlayerAction::Export(ExportFormat::Wav);
            }
            if ui
                .add_enabled(
                    has_audio,
                    egui::Button::new(
                        RichText::new("MP3")
                            .color(if has_audio { palette.accent_fg } else { palette.text_muted })
                            .strong(),
                    )
                    .fill(if has_audio { palette.accent } else { palette.bg_input })
                    .min_size(egui::vec2(58.0, 32.0)),
                )
                .clicked()
            {
                action = PlayerAction::Export(ExportFormat::Mp3);
            }
        });
    });

    action
}
