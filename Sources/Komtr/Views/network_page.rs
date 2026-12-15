use crate::{
    app::monitor_app::KomtrApp,
    design::{charts, components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &KomtrApp) {
    ui.columns(2, |columns| {
        let download_rate = components::animated_value(
            &columns[0],
            "network-page-download",
            app.snapshot.download_rate as f32,
        ) as f64;
        components::metric_card(
            &mut columns[0],
            "Download",
            &format!("{}/s", components::format_bytes(download_rate)),
            "All network adapters",
            theme::green(),
        );
        let upload_rate = components::animated_value(
            &columns[1],
            "network-page-upload",
            app.snapshot.upload_rate as f32,
        ) as f64;
        components::metric_card(
            &mut columns[1],
            "Upload",
            &format!("{}/s", components::format_bytes(upload_rate)),
            "All network adapters",
            theme::blue(),
        );
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Recent network activity", |_| {});
        charts::history(ui, &app.network_history, 150.0, theme::green());
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Network interfaces", |_| {});
        if app.snapshot.networks.is_empty() {
            components::empty_state(ui, "No network interfaces were reported.");
        } else {
            egui::Grid::new("network-interfaces-grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Interface");
                    ui.strong("State");
                    ui.strong("Download");
                    ui.strong("Upload");
                    ui.strong("Received");
                    ui.strong("Sent");
                    ui.end_row();
                    for network in &app.snapshot.networks {
                        let download = components::animated_value(
                            ui,
                            ("network-download", network.name.as_str()),
                            network.download_rate as f32,
                        ) as f64;
                        let upload = components::animated_value(
                            ui,
                            ("network-upload", network.name.as_str()),
                            network.upload_rate as f32,
                        ) as f64;
                        let received = components::animated_value(
                            ui,
                            ("network-received", network.name.as_str()),
                            network.received_bytes as f32,
                        ) as f64;
                        let sent = components::animated_value(
                            ui,
                            ("network-sent", network.name.as_str()),
                            network.transmitted_bytes as f32,
                        ) as f64;
                        ui.label(&network.name);
                        ui.label(RichText::new(&network.state).color(theme::secondary()));
                        ui.label(format!("{}/s", components::format_bytes(download)));
                        ui.label(format!("{}/s", components::format_bytes(upload)));
                        ui.label(components::format_bytes(received));
                        ui.label(components::format_bytes(sent));
                        ui.end_row();
                    }
                });
        }
    });
}
