mod ai;
mod app;
mod project;
mod tools;
mod workspace;

use std::sync::Arc;

use app::{services::AppServices, ZenithIdeApp};
use eframe::egui;
use tools::runtime::AppRuntime;

fn main() -> eframe::Result<()> {
    tools::logging::init();

    let runtime = AppRuntime::new().expect("failed to initialize async runtime");
    let services = Arc::new(AppServices::bootstrap(runtime));

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Zenith IDE",
        native_options,
        Box::new(move |cc| Box::new(ZenithIdeApp::new(cc, Arc::clone(&services)))),
    )
}
