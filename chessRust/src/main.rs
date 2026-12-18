mod board;
mod eval;
mod generator;
mod gui;
mod moves;
mod types;

use eframe::NativeOptions;
use gui::ChessApp;

fn main() -> eframe::Result<()> {
    let options = NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([500.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Chess Rust Engine",
        options,
        Box::new(|_cc| Ok(Box::new(ChessApp::new()))),
    )
}
