#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! Filament Labels — générateur d'étiquettes de bobines de filament.

mod actions;
mod app;
mod paths;
mod ui;
mod update;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Filament Labels")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1000.0, 640.0]),
        persist_window: true,
        ..Default::default()
    };
    eframe::run_native(
        "Filament Labels",
        options,
        Box::new(|cc| Ok(Box::new(app::FilamentLabelsApp::new(cc)))),
    )
}
