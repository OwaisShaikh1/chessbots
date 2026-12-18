mod board;
mod eval;
mod generator;
mod gui;
mod moves;
mod types;

use eframe::NativeOptions;
use gui::ChessApp;

fn run(options: NativeOptions) -> eframe::Result<()> {
    eframe::run_native(
        "Chess Rust Engine",
        options,
        Box::new(|_cc| Ok(Box::new(ChessApp::new()))),
    )
}

pub fn run_desktop() -> eframe::Result<()> {
    let options = NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([500.0, 600.0]),
        ..Default::default()
    };
    run(options)
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let options = NativeOptions {
        event_loop_builder: Some(Box::new(move |event_loop_builder| {
            event_loop_builder.with_android_app(app);
        })),
        ..Default::default()
    };

    run(options).expect("failed to start Chess Rust on Android");
}
