#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "App/mod.rs"]
mod app;
mod appicon;
#[path = "Design/mod.rs"]
mod design;
#[path = "Features/mod.rs"]
mod features;
#[path = "Model/mod.rs"]
mod model;
#[path = "System/mod.rs"]
mod system;
#[path = "Views/mod.rs"]
mod views;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Komtr")
            .with_icon(eframe::egui::IconData {
                rgba: include_bytes!("../../Resources/KomtrIcon.rgba").to_vec(),
                width: 256,
                height: 256,
            })
            .with_inner_size([1360.0, 900.0])
            .with_min_inner_size([1024.0, 680.0]),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Komtr",
        options,
        Box::new(|creation| {
            design::theme::apply(&creation.egui_ctx, false);
            Ok(Box::new(app::monitor_app::KomtrApp::new()))
        }),
    )
}
