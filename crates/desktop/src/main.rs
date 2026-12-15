//! Zweck: Start der Desktopoberfläche. Hardware: Windows-PC. Autor: Codex für Johann Gerner.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod update;
mod version;
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size(app::WINDOW_SIZE)
            .with_min_inner_size(app::MIN_WINDOW_SIZE),
        ..Default::default()
    };
    eframe::run_native(
        concat!(
            "RTC360 → E57 ",
            env!("CARGO_PKG_VERSION"),
            " (Build ",
            env!("APP_BUILD_NUMMER"),
            ")"
        ),
        options,
        Box::new(|cc| Ok(Box::new(app::ConverterApp::new(cc)))),
    )
}
