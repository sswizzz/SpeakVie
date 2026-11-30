use std::fs;
use std::path::Path;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};

use crate::storage::voices::UiSettings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaIcon {
    Play,
    Pause,
    Stop,
}

#[derive(Debug, Clone)]
pub struct ThemePalette {
    pub bg_card: Color32,
    pub bg_input: Color32,
    pub bg_selected: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent_fg: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub status_ok: Color32,
    pub status_warn: Color32,
    pub status_err: Color32,
    pub wave_played: Color32,
    pub wave_unplayed: Color32,
    pub wave_head: Color32,
    pub radius: u8,
    pub card_margin: i8,
}

impl ThemePalette {
    pub fn card_frame(&self) -> egui::Frame {
        egui::Frame::new()
            .fill(self.bg_card)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(CornerRadius::same(self.radius))
            .inner_margin(egui::Margin::same(self.card_margin))
    }

    pub fn input_frame(&self) -> egui::Frame {
        egui::Frame::new()
            .fill(self.bg_input)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(CornerRadius::same(self.radius))
            .inner_margin(egui::Margin::same(self.card_margin.saturating_sub(2).max(6)))
    }

    pub fn tab_label(
        &self,
        ui: &mut egui::Ui,
        selected: bool,
        text: impl Into<String>,
        size: f32,
    ) -> egui::Response {
        let color = if selected {
            self.accent_fg
        } else {
            self.text_primary
        };
        ui.selectable_label(
            selected,
            egui::RichText::new(text).size(size).strong().color(color),
        )
    }

    pub fn pill_label(
        &self,
        ui: &mut egui::Ui,
        selected: bool,
        text: impl Into<String>,
    ) -> egui::Response {
        let color = if selected {
            self.accent_fg
        } else {
            self.text_muted
        };
        ui.selectable_label(selected, egui::RichText::new(text).size(11.5).color(color))
    }

    pub fn icon_button(
        &self,
        ui: &mut egui::Ui,
        icon: MediaIcon,
        size: egui::Vec2,
        active: bool,
        enabled: bool,
        tooltip: &str,
    ) -> egui::Response {
        let sense = if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(size, sense);
        if ui.is_rect_visible(rect) {
            let hovered = enabled && resp.hovered();
            let (fill, stroke_col, fg) = if !enabled {
                (self.bg_input, self.border, self.text_muted)
            } else if active {
                (self.accent, self.accent, self.accent_fg)
            } else if hovered {
                (self.bg_selected, self.accent, self.text_primary)
            } else {
                (self.bg_input, self.border, self.text_primary)
            };

            let painter = ui.painter();
            painter.rect_filled(rect, self.radius as f32, fill);
            painter.rect_stroke(
                rect,
                self.radius as f32,
                Stroke::new(1.0_f32, stroke_col),
                egui::StrokeKind::Inside,
            );

            let c = rect.center();
            let r = (size.x.min(size.y) * 0.23).clamp(4.0, 6.5);
            match icon {
                MediaIcon::Play => {
                    let cx = c.x + 0.9;
                    let pts = vec![
                        egui::Pos2::new(cx - r * 0.72, c.y - r),
                        egui::Pos2::new(cx - r * 0.72, c.y + r),
                        egui::Pos2::new(cx + r * 1.0, c.y),
                    ];
                    painter.add(egui::Shape::convex_polygon(pts, fg, Stroke::NONE));
                }
                MediaIcon::Pause => {
                    let bar_w = (r * 0.50).max(2.0);
                    let gap = (r * 0.45).max(2.0);
                    let half_h = r;
                    let left_rect = egui::Rect::from_center_size(
                        egui::Pos2::new(c.x - (bar_w + gap) * 0.5, c.y),
                        egui::vec2(bar_w, half_h * 2.0),
                    );
                    let right_rect = egui::Rect::from_center_size(
                        egui::Pos2::new(c.x + (bar_w + gap) * 0.5, c.y),
                        egui::vec2(bar_w, half_h * 2.0),
                    );
                    painter.rect_filled(left_rect, 1.0, fg);
                    painter.rect_filled(right_rect, 1.0, fg);
                }
                MediaIcon::Stop => {
                    let half = r * 0.82;
                    let stop_rect = egui::Rect::from_center_size(c, egui::vec2(half * 2.0, half * 2.0));
                    painter.rect_filled(stop_rect, 1.5, fg);
                }
            }
        }
        resp.on_hover_text(tooltip)
    }
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let proportional_candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ];
    for candidate in proportional_candidates {
        if Path::new(candidate).is_file() {
            if let Ok(bytes) = fs::read(candidate) {
                fonts
                    .font_data
                    .insert("vi_sans".to_owned(), FontData::from_owned(bytes).into());
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "vi_sans".to_owned());
                break;
            }
        }
    }

    // Fallback symbol font for crisp glyphs (×, •, arrows)
    let sym_path = r"C:\Windows\Fonts\seguisym.ttf";
    if Path::new(sym_path).is_file() {
        if let Ok(bytes) = fs::read(sym_path) {
            fonts
                .font_data
                .insert("vi_sym".to_owned(), FontData::from_owned(bytes).into());
            let fam = fonts.families.entry(FontFamily::Proportional).or_default();
            let pos = fam.len().min(1);
            fam.insert(pos, "vi_sym".to_owned());
        }
    }

    let mono_candidates = [
        r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\lucon.ttf",
    ];
    for candidate in mono_candidates {
        if Path::new(candidate).is_file() {
            if let Ok(bytes) = fs::read(candidate) {
                fonts
                    .font_data
                    .insert("vi_mono".to_owned(), FontData::from_owned(bytes).into());
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, "vi_mono".to_owned());
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, cfg: &UiSettings) -> ThemePalette {
    let radius = cfg.corner_radius.min(12);
    let (is_light, bg_primary, bg_card, bg_input, bg_hover, border, text_primary, text_muted) =
        match cfg.theme.as_str() {
            "obsidian" => (
                false,
                Color32::from_rgb(10, 10, 12),
                Color32::from_rgb(17, 18, 21),
                Color32::from_rgb(25, 27, 32),
                Color32::from_rgb(34, 37, 44),
                Color32::from_rgb(40, 43, 50),
                Color32::from_rgb(240, 241, 244),
                Color32::from_rgb(142, 147, 158),
            ),
            "warm_dark" => (
                false,
                Color32::from_rgb(24, 22, 21),
                Color32::from_rgb(33, 30, 28),
                Color32::from_rgb(44, 40, 37),
                Color32::from_rgb(56, 51, 47),
                Color32::from_rgb(66, 60, 56),
                Color32::from_rgb(244, 240, 234),
                Color32::from_rgb(168, 158, 148),
            ),
            "light" => (
                true,
                Color32::from_rgb(244, 245, 247),
                Color32::from_rgb(255, 255, 255),
                Color32::from_rgb(237, 239, 243),
                Color32::from_rgb(228, 231, 237),
                Color32::from_rgb(214, 218, 226),
                Color32::from_rgb(24, 27, 34),
                Color32::from_rgb(104, 112, 128),
            ),
            _ => (
                // "graphite" (default)
                false,
                Color32::from_rgb(20, 21, 24),
                Color32::from_rgb(27, 29, 33),
                Color32::from_rgb(35, 38, 44),
                Color32::from_rgb(45, 49, 57),
                Color32::from_rgb(50, 54, 63),
                Color32::from_rgb(236, 238, 242),
                Color32::from_rgb(144, 150, 162),
            ),
        };

    let (accent, accent_fg) = match cfg.accent.as_str() {
        "blue" => (Color32::from_rgb(59, 130, 246), Color32::WHITE),
        "emerald" => (Color32::from_rgb(16, 163, 117), Color32::WHITE),
        "amber" => (
            Color32::from_rgb(217, 139, 30),
            if is_light {
                Color32::WHITE
            } else {
                Color32::from_rgb(20, 18, 15)
            },
        ),
        "rose" => (Color32::from_rgb(215, 76, 98), Color32::WHITE),
        _ => {
            // "mono" (default clean neutral accent)
            if is_light {
                (Color32::from_rgb(36, 39, 46), Color32::WHITE)
            } else {
                (Color32::from_rgb(228, 231, 238), Color32::from_rgb(20, 21, 24))
            }
        }
    };

    let bg_selected = if is_light {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 26)
    } else {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 34)
    };

    let (status_ok, status_warn, status_err) = if is_light {
        (
            Color32::from_rgb(15, 138, 95),
            Color32::from_rgb(186, 108, 12),
            Color32::from_rgb(200, 52, 68),
        )
    } else {
        (
            Color32::from_rgb(52, 199, 146),
            Color32::from_rgb(235, 165, 62),
            Color32::from_rgb(235, 92, 104),
        )
    };

    let wave_played = accent;
    let wave_unplayed = if is_light {
        Color32::from_rgb(196, 202, 214)
    } else {
        Color32::from_rgb(70, 75, 86)
    };
    let wave_head = if is_light {
        Color32::from_rgb(24, 27, 34)
    } else {
        Color32::WHITE
    };

    let (item_gap, btn_pad, card_margin) = match cfg.density.as_str() {
        "compact" => (egui::vec2(6.0, 5.0), egui::vec2(10.0, 5.0), 10_i8),
        "comfortable" => (egui::vec2(10.0, 10.0), egui::vec2(14.0, 8.0), 16_i8),
        _ => (egui::vec2(8.0, 7.0), egui::vec2(12.0, 6.0), 12_i8),
    };

    let mut visuals = if is_light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    visuals.window_fill = bg_card;
    visuals.window_stroke = Stroke::new(1.0_f32, border);
    visuals.window_corner_radius = CornerRadius::same(radius.saturating_add(2));
    visuals.panel_fill = bg_primary;
    visuals.faint_bg_color = bg_card;
    visuals.extreme_bg_color = bg_input;
    visuals.selection.bg_fill = accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, accent_fg);

    visuals.widgets.noninteractive.bg_fill = bg_card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(radius);

    visuals.widgets.inactive.bg_fill = bg_input;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(radius);

    visuals.widgets.hovered.bg_fill = bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(radius);

    visuals.widgets.active.bg_fill = bg_hover;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(radius);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = item_gap;
    style.spacing.button_padding = btn_pad;
    ctx.set_style(style);

    ThemePalette {
        bg_card,
        bg_input,
        bg_selected,
        border,
        accent,
        accent_fg,
        text_primary,
        text_muted,
        status_ok,
        status_warn,
        status_err,
        wave_played,
        wave_unplayed,
        wave_head,
        radius,
        card_margin,
    }
}
