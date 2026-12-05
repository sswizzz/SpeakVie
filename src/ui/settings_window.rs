use egui::{Color32, RichText, Slider};

use crate::storage::voices::UiSettings;
use crate::ui::i18n::{AppLang, Strings};
use crate::ui::theme::ThemePalette;

pub struct SettingsAction {
    pub ui_changed: bool,
    pub device_changed: Option<String>,
    pub reset_ui: bool,
    pub install_gpu_requested: bool,
}

const LANGUAGES: &[(&str, &str)] = &[("vi", "Tiếng Việt"), ("en", "English")];

const THEME_IDS: &[&str] = &["graphite", "obsidian", "warm_dark", "light"];

const ACCENTS: &[(&str, Color32)] = &[
    ("mono", Color32::from_rgb(160, 165, 178)),
    ("blue", Color32::from_rgb(59, 130, 246)),
    ("emerald", Color32::from_rgb(16, 163, 117)),
    ("amber", Color32::from_rgb(217, 139, 30)),
    ("rose", Color32::from_rgb(215, 76, 98)),
];

const DENSITY_IDS: &[&str] = &["compact", "standard", "comfortable"];

#[allow(clippy::too_many_arguments)]
pub fn render_settings_window(
    ctx: &egui::Context,
    open: &mut bool,
    ui_cfg: &mut UiSettings,
    device_mode: &str,
    is_busy: bool,
    has_torch_cuda: bool,
    can_install_gpu: bool,
    gpu_installing: bool,
    confirm_install_gpu: &mut bool,
    gpu_name: Option<&str>,
    palette: &ThemePalette,
    t: &Strings,
) -> SettingsAction {
    let mut result = SettingsAction {
        ui_changed: false,
        device_changed: None,
        reset_ui: false,
        install_gpu_requested: false,
    };

    if !*open {
        return result;
    }

    let mut close_clicked = false;

    egui::Window::new(t.settings_title)
        .id(egui::Id::new("settings_window"))
        .open(open)
        .collapsible(false)
        .resizable(false)
        .default_width(390.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 9.0);

            ui.label(
                RichText::new(t.sec_appearance)
                    .size(13.5)
                    .strong()
                    .color(palette.text_primary),
            );

            egui::Grid::new("settings_ui_grid")
                .num_columns(2)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    // Language
                    ui.label(RichText::new(t.lbl_language).color(palette.text_muted));
                    let active_lang = AppLang::from_code(&ui_cfg.language).as_code();
                    ui.horizontal(|ui| {
                        for &(code, label) in LANGUAGES {
                            if palette.pill_label(ui, active_lang == code, label).clicked()
                                && active_lang != code
                            {
                                ui_cfg.language = code.to_string();
                                result.ui_changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    // Theme
                    ui.label(RichText::new(t.lbl_theme).color(palette.text_muted));
                    ui.horizontal_wrapped(|ui| {
                        for &id in THEME_IDS {
                            if palette
                                .pill_label(ui, ui_cfg.theme == id, t.theme_label(id))
                                .clicked()
                            {
                                ui_cfg.theme = id.to_string();
                                result.ui_changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    // Accent
                    ui.label(RichText::new(t.lbl_accent).color(palette.text_muted));
                    ui.horizontal_wrapped(|ui| {
                        for &(id, swatch) in ACCENTS {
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
                            if ui.add(btn).on_hover_text(t.accent_label(id)).clicked() {
                                ui_cfg.accent = id.to_string();
                                result.ui_changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    // Editor font size
                    ui.label(RichText::new(t.lbl_font_size).color(palette.text_muted));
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
                    ui.label(RichText::new(t.lbl_density).color(palette.text_muted));
                    ui.horizontal(|ui| {
                        for &id in DENSITY_IDS {
                            if palette
                                .pill_label(ui, ui_cfg.density == id, t.density_label(id))
                                .clicked()
                            {
                                ui_cfg.density = id.to_string();
                                result.ui_changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    // Corner radius
                    ui.label(RichText::new(t.lbl_corner_radius).color(palette.text_muted));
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
                    ui.label(RichText::new(t.lbl_voice_panel).color(palette.text_muted));
                    ui.horizontal(|ui| {
                        if palette
                            .pill_label(ui, !ui_cfg.sidebar_left, t.side_right)
                            .clicked()
                        {
                            ui_cfg.sidebar_left = false;
                            result.ui_changed = true;
                        }
                        if palette
                            .pill_label(ui, ui_cfg.sidebar_left, t.side_left)
                            .clicked()
                        {
                            ui_cfg.sidebar_left = true;
                            result.ui_changed = true;
                        }
                    });
                    ui.end_row();

                    // Sidebar width
                    ui.label(RichText::new(t.lbl_panel_width).color(palette.text_muted));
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
                RichText::new(t.sec_system)
                    .size(13.5)
                    .strong()
                    .color(palette.text_primary),
            );

            egui::Grid::new("settings_sys_grid")
                .num_columns(2)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    ui.label(RichText::new(t.lbl_ai_device).color(palette.text_muted));
                    ui.horizontal(|ui| {
                        for &id in &["auto", "cuda", "cpu"] {
                            let pill_enabled =
                                !is_busy && !gpu_installing && (id != "cuda" || has_torch_cuda);
                            ui.add_enabled_ui(pill_enabled, |ui| {
                                let resp =
                                    palette.pill_label(ui, device_mode == id, t.device_label(id));
                                let resp = if id == "cuda" && !has_torch_cuda {
                                    resp.on_disabled_hover_text(t.tip_cuda_missing)
                                } else {
                                    resp
                                };
                                if resp.clicked() && device_mode != id {
                                    result.device_changed = Some(id.to_string());
                                }
                            });
                        }
                    });
                    ui.end_row();

                    if !has_torch_cuda {
                        ui.label(RichText::new(t.lbl_gpu_accel).color(palette.text_muted));
                        ui.vertical(|ui| {
                            let info_txt = t.gpu_detected_info(gpu_name);
                            ui.label(RichText::new(info_txt).size(11.5).color(palette.text_muted));
                            if can_install_gpu {
                                ui.add_space(4.0);
                                if gpu_installing {
                                    ui.label(
                                        RichText::new(t.gpu_installing)
                                            .size(12.0)
                                            .color(palette.status_warn),
                                    );
                                } else if *confirm_install_gpu {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add_enabled(
                                                !is_busy,
                                                egui::Button::new(
                                                    RichText::new(t.btn_confirm_gpu_dl)
                                                        .color(palette.accent_fg)
                                                        .strong(),
                                                )
                                                .fill(palette.accent)
                                                .small(),
                                            )
                                            .clicked()
                                        {
                                            *confirm_install_gpu = false;
                                            result.install_gpu_requested = true;
                                        }
                                        if ui.small_button(t.btn_cancel).clicked() {
                                            *confirm_install_gpu = false;
                                        }
                                    });
                                } else if ui
                                    .add_enabled(
                                        !is_busy,
                                        egui::Button::new(t.btn_download_gpu).small(),
                                    )
                                    .on_hover_text(t.tip_download_gpu)
                                    .clicked()
                                {
                                    *confirm_install_gpu = true;
                                }
                            }
                        });
                        ui.end_row();
                    }

                    ui.label(RichText::new(t.lbl_max_srt_speed).color(palette.text_muted));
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
                if ui.button(t.btn_defaults).clicked() {
                    result.reset_ui = true;
                    result.ui_changed = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(t.btn_close).color(palette.accent_fg).strong(),
                            )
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
