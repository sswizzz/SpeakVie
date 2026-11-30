#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod sidecar;
mod srt;
mod storage;
mod ui;

use app::VieVoiceApp;

fn main() -> eframe::Result<()> {
    let root = sidecar::client::find_project_root();
    sidecar::client::ensure_portable_runtime_ready(&root);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VieVoice Studio — TTS Tiếng Việt & Voice Cloning Offline")
            .with_inner_size([1160.0, 760.0])
            .with_min_inner_size([920.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "VieVoice Studio",
        options,
        Box::new(|cc| Ok(Box::new(VieVoiceApp::new(cc)))),
    )
}
