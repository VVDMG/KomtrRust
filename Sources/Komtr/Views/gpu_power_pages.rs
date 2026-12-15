use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
};
use eframe::egui::{self, RichText};

pub fn show_graphics(ui: &mut egui::Ui, app: &KomtrApp) {
    components::card(ui, |ui| {
        components::section_title(ui, "Graphics utilization", |_| {});
        if let Some(usage) = app.snapshot.gpu_percent {
            let usage = components::animated_value(ui, "graphics-utilization", usage);
            ui.label(
                RichText::new(format!("{usage:.1}%"))
                    .size(46.0)
                    .color(theme::ink()),
            );
            ui.label(
                RichText::new("Busiest GPU engine")
                    .size(12.0)
                    .color(theme::muted()),
            );
        } else {
            ui.label(RichText::new("N/A").size(46.0).color(theme::ink()));
            components::empty_state(
                ui,
                "Windows GPU Engine utilization counters are unavailable on this PC.",
            );
        }
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Display adapters", |_| {});
        if app.snapshot.adapters.is_empty() {
            components::empty_state(ui, "No display adapter information was reported.");
        } else {
            for adapter in &app.snapshot.adapters {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("GPU")
                            .color(theme::blue())
                            .size(10.0)
                            .strong(),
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
        }
    });
}

pub fn show_power(ui: &mut egui::Ui, app: &KomtrApp) {
    let power_source = match app.snapshot.ac_line_status {
        1 => "Connected to AC power",
        0 => "Running on battery",
        _ => "Power source unavailable",
    };
    let battery_percent = if app.snapshot.battery_percent == 255 {
        None
    } else {
        Some(components::animated_value(
            ui,
            "power-battery-percent",
            app.snapshot.battery_percent as f32,
        ))
    };
    let battery = if let Some(percent) = battery_percent {
        format!("{percent:.0}%")
    } else {
        "Unavailable".into()
    };
    ui.columns(2, |columns| {
        components::metric_card(
            &mut columns[0],
            "Power source",
            power_source,
            "Windows power status",
            theme::ink(),
        );
        components::metric_card(
            &mut columns[1],
            "Battery",
            &battery,
            "Desktop PCs may not have a battery",
            theme::ink(),
        );
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Power status", |_| {});
        ui.label(format!("Battery level: {battery}"));
        let remaining = app.snapshot.battery_seconds_remaining;
        let time = if remaining == u32::MAX {
            "Unavailable".into()
        } else {
            super::overview_page::format_duration(remaining as u64)
        };
        ui.label(format!("Estimated battery time: {time}"));
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "System uptime: {}",
                super::overview_page::format_duration(app.snapshot.uptime_seconds)
            ))
            .color(theme::muted()),
        );
    });
}
