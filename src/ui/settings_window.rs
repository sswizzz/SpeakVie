use egui::{Color32, RichText, Slider};

use crate::storage::voices::UiSettings;
use crate::ui::theme::ThemePalette;

pub struct SettingsAction {
    pub ui_changed: bool,
    pub device_changed: Option<String>,
    pub reset_ui: bool,
}

const THEMES: &[(&str, &str)] = &[
    ("graphite", "Graphite"),
    ("obsidian", "Obsidian"),
    ("warm_dark", "Warm Dark"),
    ("light", "Sáng"),
];

const ACCENTS: &[(&str, &str, Color32)] = &[
    ("mono", "Đơn sắc", Color32::from_rgb(160, 165, 178)),
    ("blue", "Xanh dương", Color32::from_rgb(59, 130, 246)),
    ("emerald", "Xanh lá", Color32::from_rgb(16, 163, 117)),
    ("amber", "Vàng", Color32::from_rgb(217, 139, 30)),
    ("rose", "Đỏ", Color32::from_rgb(215, 76, 98)),
];

const DENSITIES: &[(&str, &str)] = &[
    ("compact", "Gọn"),
    ("standard", "Vừa"),
    ("comfortable", "Thoáng"),
];

pub fn render_settings_window(
    ctx: &egui::Context,
    open: &mut bool,
    ui_cfg: &mut UiSettings,
    device_mode: &str,
    is_busy: bool,
    palette: &ThemePalette,
) -> SettingsAction {
    let mut result = SettingsAction {
        ui_changed: false,
        device_changed: None,
        reset_ui: false,
    };

    if !*open {
        return result;
    }

    let mut close_clicked = false;

    egui::Window::new("Cài đặt")
        .open(open)
        .collapsible(false)
        .resizable(false)
        .default_width(390.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 9.0);

            ui.label(
                RichText::new("Giao diện")
                    .size(13.5)
                    .strong()
                    .color(palette.text_primary),
            );

            egui::Grid::new("settings_ui_grid")
                .num_columns(2)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    // Theme
                    ui.label(RichText::new("Chủ đề").color(palette.text_muted));
                    ui.horizontal_wrapped(|ui| {
                        for &(id, label) in THEMES {
                            if palette.pill_label(ui, ui_cfg.theme == id, label).clicked() {
                                ui_cfg.theme = id.to_string();
                                result.ui_changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    // Accent
                    ui.label(RichText::new("Màu nhấn").color(palette.text_muted));
                    ui.horizontal_wrapped(|ui| {
                        for &(id, label, swatch) in ACCENTS {
                            let is_sel = ui_cfg.accent == id;
                            let btn = egui::Button::new(
                                RichText::new("  ").background_color(swatch),
                            )
                            .fill(swatch)
                            .stroke(egui::Stroke::new(
                                if is_sel { 2.0_f32 } else { 1.0_f32 },
                                if is_sel {
                                    palette.text_primary
                                } else {
                                    palette.border
                                },
                            ))
                            .min_size(egui::vec2(26.0, 22.0));
                            if ui.add(btn).on_hover_text(label).clicked() {
                                ui_cfg.accent = id.to_string();
                                result.ui_changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    // Editor font size
                    ui.label(RichText::new("Cỡ chữ").color(palette.text_muted));
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                Slider::new(&mut ui_cfg.editor_font_size, 13.0..=22.0)
                                    .step_by(1.0)
                                    .show_value(false),
                            )
                            .changed()
                        {
                            result.ui_changed = true;
                        }
                        ui.label(
                            RichText::new(format!("{:.0} pt", ui_cfg.editor_font_size))
                                .monospace()
                                .color(palette.text_primary),
                        );
                    });
                    ui.end_row();

                    // Density
                    ui.label(RichText::new("Mật độ").color(palette.text_muted));
                    ui.horizontal(|ui| {
                        for &(id, label) in DENSITIES {
                            if palette.pill_label(ui, ui_cfg.density == id, label).clicked() {
                                ui_cfg.density = id.to_string();
                                result.ui_changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    // Corner radius
                    ui.label(RichText::new("Bo góc").color(palette.text_muted));
                    ui.horizontal(|ui| {
                        let mut r = ui_cfg.corner_radius as f32;
                        if ui
                            .add(Slider::new(&mut r, 0.0..=12.0).step_by(1.0).show_value(false))
                            .changed()
                        {
                            ui_cfg.corner_radius = r.round() as u8;
                            result.ui_changed = true;
                        }
                        ui.label(
                            RichText::new(format!("{} px", ui_cfg.corner_radius))
                                .monospace()
                                .color(palette.text_primary),
                        );
                    });
                    ui.end_row();

                    // Sidebar side
                    ui.label(RichText::new("Cột giọng").color(palette.text_muted));
                    ui.horizontal(|ui| {
                        if palette
                            .pill_label(ui, !ui_cfg.sidebar_left, "Bên phải")
                            .clicked()
                        {
                            ui_cfg.sidebar_left = false;
                            result.ui_changed = true;
                        }
                        if palette
                            .pill_label(ui, ui_cfg.sidebar_left, "Bên trái")
                            .clicked()
                        {
                            ui_cfg.sidebar_left = true;
                            result.ui_changed = true;
                        }
                    });
                    ui.end_row();

                    // Sidebar width
                    ui.label(RichText::new("Độ rộng cột").color(palette.text_muted));
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                Slider::new(&mut ui_cfg.sidebar_width, 300.0..=480.0)
                                    .step_by(10.0)
                                    .show_value(false),
                            )
                            .changed()
                        {
                            result.ui_changed = true;
                        }
                        ui.label(
                            RichText::new(format!("{:.0} px", ui_cfg.sidebar_width))
                                .monospace()
                                .color(palette.text_primary),
                        );
                    });
                    ui.end_row();
                });

            ui.separator();

            ui.label(
                RichText::new("Hệ thống")
                    .size(13.5)
                    .strong()
                    .color(palette.text_primary),
            );

            egui::Grid::new("settings_sys_grid")
                .num_columns(2)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Thiết bị AI").color(palette.text_muted));
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(!is_busy, |ui| {
                            for &(id, label) in &[("auto", "Tự động"), ("cuda", "GPU"), ("cpu", "CPU")] {
                                if palette
                                    .pill_label(ui, device_mode == id, label)
                                    .clicked()
                                    && device_mode != id
                                {
                                    result.device_changed = Some(id.to_string());
                                }
                            }
                        });
                    });
                    ui.end_row();

                    ui.label(RichText::new("Nén SRT tối đa").color(palette.text_muted));
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                Slider::new(&mut ui_cfg.max_auto_speed, 1.2..=1.8)
                                    .step_by(0.05)
                                    .show_value(false),
                            )
                            .changed()
                        {
                            result.ui_changed = true;
                        }
                        ui.label(
                            RichText::new(format!("{:.2}x", ui_cfg.max_auto_speed))
                                .monospace()
                                .color(palette.text_primary),
                        );
                    });
                    ui.end_row();
                });

            ui.add_space(6.0);
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("Mặc định").clicked() {
                    result.reset_ui = true;
                    result.ui_changed = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Đóng").color(palette.accent_fg).strong())
                                .fill(palette.accent),
                        )
                        .clicked()
                    {
                        close_clicked = true;
                    }
                });
            });
        });

    if close_clicked {
        *open = false;
    }

    result
}
