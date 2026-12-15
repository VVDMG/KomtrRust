use crate::{
    app::monitor_app::KomtrApp,
    design::{charts, components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &KomtrApp) {
    let snapshot = &app.snapshot;
    ui.columns(2, |columns| {
        components::card(&mut columns[0], |ui| {
            components::section_title(ui, "Total processor load", |_| {});
            let displayed_cpu =
                components::animated_value(ui, "cpu-page-total", snapshot.cpu_percent);
            ui.label(
                RichText::new(format!("{displayed_cpu:.1}%"))
                    .size(44.0)
                    .color(theme::ink()),
            );
            ui.label(RichText::new(&snapshot.cpu_name).color(theme::secondary()));
            charts::history(ui, &app.cpu_history, 170.0, theme::green());
        });
        components::card(&mut columns[1], |ui| {
            components::section_title(ui, "Processor", |_| {});
            ui.label(RichText::new(&snapshot.cpu_name).size(20.0));
            ui.add_space(8.0);
            ui.label(format!(
                "Logical processors: {}",
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1)
            ));
            ui.label(format!("Running processes: {}", snapshot.processes.len()));
            ui.label(format!(
                "System uptime: {}",
                super::overview_page::format_duration(snapshot.uptime_seconds)
            ));
        });
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Processes using the processor", |_| {});
        egui::Grid::new("cpu-process-grid")
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Process");
                ui.strong("PID");
                ui.strong("CPU");
                ui.strong("Memory");
                ui.end_row();
                for process in app.snapshot.processes.iter().take(18) {
                    let cpu = components::animated_value(
                        ui,
                        ("cpu-page-process", process.pid),
                        process.cpu_percent,
                    );
                    let memory = components::animated_value(
                        ui,
                        ("cpu-page-process-memory", process.pid),
                        process.memory_bytes as f32,
                    ) as f64;
                    ui.horizontal(|ui| {
                        components::process_icon(ui, &process.executable, 17.0);
                        ui.label(&process.name);
                    });
                    ui.label(process.pid.to_string());
                    ui.label(format!("{cpu:.1}%"));
                    ui.label(components::format_bytes(memory));
                    ui.end_row();
                }
            });
    });
}
