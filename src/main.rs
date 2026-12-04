#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod sidecar;
mod srt;
mod storage;
mod ui;

use app::SpeakVieApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SpeakVie — TTS Tiếng Việt & Voice Cloning Offline")
            .with_inner_size([1160.0, 760.0])
            .with_min_inner_size([920.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "SpeakVie",
        options,
        Box::new(|cc| Ok(Box::new(SpeakVieApp::new(cc)))),
    )
}
