use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &mut KomtrApp) {
    components::card(ui, |ui| {
        components::section_title(ui, "Current user Temp folder", |_| {});
        let size = app
            .temp_size
            .map(|bytes| components::format_bytes(bytes as f64))
            .unwrap_or_else(|| {
                if app.temp_scanning {
                    "Measuring…".into()
                } else {
                    "Not measured".into()
                }
            });
        ui.label(RichText::new(size).size(38.0).color(theme::ink()));
        ui.label(RichText::new(&app.cleanup_message).color(theme::muted()));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Measure again").clicked() {
                app.temp_size = None;
                app.start_temp_measure();
            }
            if ui
                .add_enabled(
                    app.temp_size.unwrap_or_default() > 0 && !app.temp_scanning,
                    egui::Button::new(RichText::new("Clean removable files").color(theme::red())),
                )
                .clicked()
            {
                app.pending_temp_cleanup = true;
            }
        });
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "What cleanup does", |_| {});
        ui.label("Only the current Windows account's Temp folder is inspected. Items locked by running apps are skipped.");
        ui.add_space(6.0);
        ui.label(
            RichText::new("You will be asked before anything is deleted.").color(theme::muted()),
        );
    });
}
