mod app;
mod clean;
mod fonts;
mod i18n;
mod scan;
mod settings;
mod size;
mod util;

use app::TargetCleanerApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("Rust Target Cleaner"),
        ..Default::default()
    };

    eframe::run_native(
        "Rust Target Cleaner",
        options,
        Box::new(|cc| {
            fonts::install_cjk_fonts(&cc.egui_ctx);
            Ok(Box::new(TargetCleanerApp::new(cc)))
        }),
    )
}
