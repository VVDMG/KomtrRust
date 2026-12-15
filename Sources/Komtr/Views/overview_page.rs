use eframe::egui::{self, RichText};

use crate::{
    app::monitor_app::KomtrApp,
    design::{charts, components, theme},
};

pub fn show(ui: &mut egui::Ui, app: &KomtrApp) {
    let snapshot = &app.snapshot;
    components::card(ui, |ui| {
        components::section_title(ui, "Processor load", |ui| {
            ui.label(
                RichText::new(format!("{} processes", snapshot.processes.len()))
                    .size(11.0)
                    .color(theme::secondary()),
            );
        });
        let displayed_cpu = components::animated_value(ui, "overview-cpu", snapshot.cpu_percent);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("{displayed_cpu:.1}%"))
                        .size(52.0)
                        .color(theme::ink()),
                );
                ui.label(
                    RichText::new(&snapshot.cpu_name)
                        .size(12.0)
                        .color(theme::secondary()),
                );
            });
            ui.add_space(20.0);
            charts::history(ui, &app.cpu_history, 142.0, theme::green());
        });
    });

    ui.add_space(12.0);
    ui.columns(4, |columns| {
        let memory_used = components::animated_value(
            &columns[0],
            "overview-memory-used",
            snapshot.memory_used as f32,
        ) as f64;
        let memory_percent = components::animated_value(
            &columns[0],
            "overview-memory-percent",
            snapshot.memory_percent(),
        );
        components::metric_card(
            &mut columns[0],
            "Memory",
            &format!(
                "{} / {}",
                components::format_bytes(memory_used),
                components::format_bytes(snapshot.memory_total as f64)
            ),
            &format!("{memory_percent:.1}% in use"),
            theme::ink(),
        );
        let download_rate = components::animated_value(
            &columns[1],
            "overview-download-rate",
            snapshot.download_rate as f32,
        ) as f64;
        let upload_rate = components::animated_value(
            &columns[1],
            "overview-upload-rate",
            snapshot.upload_rate as f32,
        ) as f64;
        components::metric_card(
            &mut columns[1],
            "Network",
            &format!("IN {}", components::format_bytes(download_rate)),
            &format!("OUT {}/s", components::format_bytes(upload_rate)),
            theme::ink(),
        );
        let drive_free_label = if let Some(drive) = snapshot.primary_drive() {
            let drive_free = components::animated_value(
                &columns[2],
                "overview-drive-free",
                drive.free_bytes as f32,
            ) as f64;
            format!("{} free", components::format_bytes(drive_free))
        } else {
            "No drive data".into()
        };
        components::metric_card(
            &mut columns[2],
            "System drive",
            &drive_free_label,
            snapshot.primary_drive_name(),
            theme::orange(),
        );
        components::metric_card(
            &mut columns[3],
            "Uptime",
            &format_duration(snapshot.uptime_seconds),
            "Windows session",
            theme::ink(),
        );
    });

    ui.add_space(12.0);
    ui.columns(2, |columns| {
        components::card(&mut columns[0], |ui| {
            components::section_title(ui, "Memory history", |ui| {
                let memory_percent = components::animated_value(
                    ui,
                    "memory-history-current",
                    snapshot.memory_percent(),
                );
                ui.label(
                    RichText::new(format!("{memory_percent:.1}%"))
                        .size(11.0)
                        .color(theme::secondary()),
                );
            });
            charts::dot_columns(ui, &app.memory_history, 100.0, theme::blue(), 132.0);
        });
        components::card(&mut columns[1], |ui| {
            components::section_title(ui, "Network activity", |ui| {
                let download_rate = components::animated_value(
                    ui,
                    "network-chart-rate",
                    snapshot.download_rate as f32,
                ) as f64;
                let upload_rate = components::animated_value(
                    ui,
                    "network-chart-upload-rate",
                    snapshot.upload_rate as f32,
                ) as f64;
                ui.label(
                    RichText::new(format!(
                        "IN {}/s   OUT {}/s",
                        components::format_bytes(download_rate),
                        components::format_bytes(upload_rate)
                    ))
                    .size(11.0)
                    .color(theme::secondary()),
                );
            });
            charts::network_area_history(
                ui,
                &app.download_history,
                &app.upload_history,
                charts::NetworkAreaStyle {
                    height: 132.0,
                    interval_seconds: app.refresh_seconds,
                    samples: 60,
                    show_axes: false,
                    download_color: theme::network_download(),
                    upload_color: theme::network_upload(),
                },
            );
        });
    });

    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Top processes", |ui| {
            ui.label(
                RichText::new("CPU · memory")
                    .size(11.0)
                    .color(theme::muted()),
            );
        });
        process_rows(
            ui,
            snapshot.processes.iter().take(8).map(|p| {
                (
                    p.name.as_str(),
                    p.executable.as_str(),
                    p.pid,
                    p.cpu_percent,
                    p.memory_bytes,
                )
            }),
        );
    });
}

fn process_rows<'a>(
    ui: &mut egui::Ui,
    items: impl Iterator<Item = (&'a str, &'a str, u32, f32, u64)>,
) {
    egui::Grid::new("overview-process-list")
        .striped(true)
        .show(ui, |ui| {
            ui.strong("Process");
            ui.strong("PID");
            ui.strong("CPU");
            ui.strong("Memory");
            ui.end_row();
            for (name, executable, pid, cpu, memory) in items {
                let cpu = components::animated_value(ui, ("top-process-cpu", pid), cpu);
                let memory =
                    components::animated_value(ui, ("top-process-memory", pid), memory as f32)
                        as f64;
                ui.horizontal(|ui| {
                    components::process_icon(ui, executable, 17.0);
                    ui.label(name);
                });
                ui.label(pid.to_string());
                ui.label(format!("{cpu:.1}%"));
                ui.label(components::format_bytes(memory));
                ui.end_row();
            }
        });
}

pub fn format_duration(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days} days, {hours} hrs")
    } else if hours > 0 {
        format!("{hours} hrs, {minutes} min")
    } else {
        format!("{minutes} min")
    }
}
