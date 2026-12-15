use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &KomtrApp) {
    if app.snapshot.drives.is_empty() {
        components::empty_state(ui, "Windows has not reported any ready drives.");
        return;
    }
    ui.columns(2, |columns| {
        for (index, drive) in app.snapshot.drives.iter().enumerate() {
            components::card(&mut columns[index % 2], |ui| {
                let free_bytes = components::animated_value(
                    ui,
                    ("disk-free", drive.mount_point.as_str()),
                    drive.free_bytes as f32,
                ) as f64;
                let used_percent = components::animated_value(
                    ui,
                    ("disk-used", drive.mount_point.as_str()),
                    drive.used_percent(),
                );
                components::section_title(ui, &drive.mount_point, |ui| {
                    ui.label(
                        RichText::new(&drive.file_system)
                            .size(10.0)
                            .color(theme::muted()),
                    );
                });
                ui.label(
                    RichText::new(format!("{} free", components::format_bytes(free_bytes)))
                        .size(26.0),
                );
                ui.label(format!(
                    "{} total · {} used",
                    components::format_bytes(drive.total_bytes as f64),
                    components::format_bytes((drive.total_bytes as f64 - free_bytes).max(0.0))
                ));
                components::progress_bar(ui, used_percent, theme::orange());
                ui.label(
                    RichText::new(format!("{used_percent:.1}% used"))
                        .size(11.0)
                        .color(theme::muted()),
                );
            });
        }
    });
    ui.add_space(10.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Disk throughput", |_| {});
        components::empty_state(
            ui,
            "Windows disk throughput is not included in this Rust port yet.",
        );
    });
}
