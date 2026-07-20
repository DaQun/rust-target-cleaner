mod app;
mod clean;
mod fonts;
mod i18n;
mod scan;
mod settings;
mod size;
mod util;

use app::TargetCleanerApp;

fn load_app_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("bundled assets/icon.png must be a valid PNG")
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("Rust Target Cleaner")
            .with_icon(load_app_icon()),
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
