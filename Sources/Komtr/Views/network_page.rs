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
            theme::network_download(),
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
            theme::network_upload(),
        );
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        let samples = chart_range_picker(ui);
        let range_seconds = (samples as f32 * app.refresh_seconds).round() as u64;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Network activity")
                        .size(15.0)
                        .strong()
                        .color(theme::ink()),
                );
                ui.label(
                    RichText::new(format!(
                        "Download and upload over the last {range_seconds} seconds"
                    ))
                    .size(11.0)
                    .color(theme::muted()),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                chart_range_buttons(ui, samples, app.refresh_seconds)
            });
        });
        ui.add_space(8.0);
        charts::network_area_history(
            ui,
            &app.download_history,
            &app.upload_history,
            charts::NetworkAreaStyle {
                height: 250.0,
                interval_seconds: app.refresh_seconds,
                samples,
                show_axes: true,
                download_color: theme::network_download(),
                upload_color: theme::network_upload(),
            },
        );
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

fn chart_range_picker(ui: &mut egui::Ui) -> usize {
    let id = egui::Id::NULL.with("network-area-chart-range");
    ui.ctx()
        .data(|data| data.get_temp::<usize>(id))
        .unwrap_or(60)
}

fn chart_range_buttons(ui: &mut egui::Ui, selected: usize, interval_seconds: f32) {
    let id = egui::Id::NULL.with("network-area-chart-range");
    let ctx = ui.ctx().clone();
    egui::Frame::new()
        .fill(theme::sidebar())
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for samples in [60, 30, 15] {
                    let label = format!("{}s", (samples as f32 * interval_seconds).round() as u64);
                    let button = egui::Button::new(RichText::new(label).size(10.0).color(
                        if selected == samples {
                            theme::ink()
                        } else {
                            theme::secondary()
                        },
                    ))
                    .min_size(egui::vec2(48.0, 26.0))
                    .corner_radius(egui::CornerRadius::same(13))
                    .fill(if selected == samples {
                        theme::surface()
                    } else {
                        egui::Color32::TRANSPARENT
                    });
                    if ui.add(button).clicked() {
                        ctx.data_mut(|data| data.insert_temp(id, samples));
                    }
                }
            });
        });
}
