use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &KomtrApp) {
    components::card(ui, |ui| {
        components::section_title(ui, "This PC", |_| {});
        row(ui, "Computer name", &app.snapshot.machine_name);
        row(ui, "Processor", &app.snapshot.cpu_name);
        row(ui, "Operating system", &app.snapshot.os_version);
        row(ui, "Architecture", &app.snapshot.architecture);
        row(
            ui,
            "Memory",
            &format!(
                "{} total",
                components::format_bytes(app.snapshot.memory_total as f64)
            ),
        );
        row(
            ui,
            "Uptime",
            &super::overview_page::format_duration(app.snapshot.uptime_seconds),
        );
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Display adapters", |_| {});
        for adapter in &app.snapshot.adapters {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("GPU")
                        .color(theme::blue())
                        .strong()
                        .size(10.0),
                );
                ui.label(&adapter.name);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(if adapter.connected {
                        "Connected"
                    } else {
                        "Available"
                    });
                });
            });
        }
    });
}

fn row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.set_min_height(34.0);
        ui.label(RichText::new(label).color(theme::muted()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(value);
        });
    });
}
