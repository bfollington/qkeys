mod app;
mod config;
mod mapping;
mod midi;
mod presets;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([700.0, 400.0])
            .with_min_inner_size([500.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "qkeys",
        options,
        Box::new(|_cc| Ok(Box::new(app::QkeysApp::new()))),
    )
}
