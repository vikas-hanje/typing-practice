mod app;
mod engine;
mod theme;
mod words;

use app::TypingApp;
use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let app_icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-512.png"))
        .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 720.0])
            .with_min_inner_size([850.0, 580.0])
            .with_title("typing practice")
            .with_icon(app_icon),
        ..Default::default()
    };

    eframe::run_native(
        "typing-practice",
        options,
        Box::new(|cc| Ok(Box::new(TypingApp::new(cc)))),
    )
}
