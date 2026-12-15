use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
};
use eframe::egui::{self, RichText};

pub fn show_settings(ui: &mut egui::Ui, app: &mut KomtrApp) {
    components::card(ui, |ui| {
        components::section_title(ui, "Monitoring", |_| {});
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Refresh interval").strong());
                ui.label(
                    RichText::new("How often system usage is sampled")
                        .size(11.0)
                        .color(theme::muted()),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("settings-interval")
                    .selected_text(format!("{:.1} seconds", app.refresh_seconds))
                    .show_ui(ui, |ui| {
                        for seconds in [0.5_f32, 1.0, 2.0, 5.0] {
                            if ui
                                .selectable_value(
                                    &mut app.refresh_seconds,
                                    seconds,
                                    format!("{seconds:.1} seconds"),
                                )
                                .changed()
                            {
                                app.interval_ms_store((seconds * 1000.0) as u64);
                            }
                        }
                    });
            });
        });
        ui.add_space(16.0);
        if ui
            .checkbox(&mut app.is_paused, "Pause monitoring")
            .changed()
        {
            app.set_monitor_paused(app.is_paused);
        }
        ui.label(
            RichText::new("When paused, the last displayed values remain on screen.")
                .size(11.0)
                .color(theme::muted()),
        );
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "About Komtr", |_| {});
        ui.label("A calm system monitor for Windows, written in Rust.");
        ui.label(
            RichText::new("Windows title bar · Rust · Build 0.2.0")
                .size(11.0)
                .color(theme::muted()),
        );
    });
}
