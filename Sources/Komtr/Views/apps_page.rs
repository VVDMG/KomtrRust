use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &mut KomtrApp) {
    ui.add(
        egui::TextEdit::singleline(&mut app.app_filter)
            .desired_width(300.0)
            .hint_text("Search installed apps"),
    );
    ui.add_space(10.0);
    components::card(ui, |ui| {
        let query = app.app_filter.to_lowercase();
        let apps: Vec<_> = app
            .apps
            .iter()
            .filter(|item| {
                query.is_empty()
                    || item.name.to_lowercase().contains(&query)
                    || item.publisher.to_lowercase().contains(&query)
            })
            .take(500)
            .cloned()
            .collect();
        if apps.is_empty() {
            components::empty_state(ui, "No installed apps match this search.");
        } else {
            egui::ScrollArea::both().max_height(640.0).show(ui, |ui| {
                egui::Grid::new("installed-apps-table")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong("Application");
                        ui.strong("Publisher");
                        ui.strong("Version");
                        ui.strong("Installed");
                        ui.strong("Size");
                        ui.end_row();
                        for item in &apps {
                            ui.label(&item.name);
                            ui.label(RichText::new(&item.publisher).color(theme::secondary()));
                            ui.label(&item.version);
                            ui.label(&item.installed);
                            ui.label(&item.size);
                            ui.end_row();
                        }
                    });
            });
        }
    });
    ui.add_space(8.0);
    ui.label(
        RichText::new("Uninstall actions are handled by Windows Settings.")
            .size(11.0)
            .color(theme::muted()),
    );
}
