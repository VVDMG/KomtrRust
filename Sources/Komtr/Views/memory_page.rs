use crate::{
    app::monitor_app::KomtrApp,
    design::{charts, components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &KomtrApp) {
    let snapshot = &app.snapshot;
    ui.columns(2, |columns| {
        components::card(&mut columns[0], |ui| {
            components::section_title(ui, "Physical memory", |_| {});
            let memory_percent =
                components::animated_value(ui, "memory-page-percent", snapshot.memory_percent());
            let memory_used =
                components::animated_value(ui, "memory-page-used", snapshot.memory_used as f32)
                    as f64;
            ui.label(
                RichText::new(format!("{memory_percent:.1}%"))
                    .size(44.0)
                    .color(theme::blue()),
            );
            ui.label(format!(
                "{} used of {}",
                components::format_bytes(memory_used),
                components::format_bytes(snapshot.memory_total as f64)
            ));
            components::progress_bar(ui, snapshot.memory_percent(), theme::blue());
        });
        components::card(&mut columns[1], |ui| {
            components::section_title(ui, "Memory history", |_| {});
            charts::dot_columns(ui, &app.memory_history, 100.0, theme::blue(), 138.0);
        });
    });
    ui.add_space(12.0);
    components::card(ui, |ui| {
        components::section_title(ui, "Largest processes by memory", |_| {});
        let mut processes = app.snapshot.processes.clone();
        processes.sort_by_key(|process| std::cmp::Reverse(process.memory_bytes));
        egui::Grid::new("memory-process-grid")
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Process");
                ui.strong("PID");
                ui.strong("Memory");
                ui.strong("CPU");
                ui.end_row();
                for process in processes.iter().take(20) {
                    let memory = components::animated_value(
                        ui,
                        ("memory-page-process", process.pid),
                        process.memory_bytes as f32,
                    ) as f64;
                    let cpu = components::animated_value(
                        ui,
                        ("memory-page-process-cpu", process.pid),
                        process.cpu_percent,
                    );
                    ui.horizontal(|ui| {
                        components::process_icon(ui, &process.executable, 17.0);
                        ui.label(&process.name);
                    });
                    ui.label(process.pid.to_string());
                    ui.label(components::format_bytes(memory));
                    ui.label(format!("{cpu:.1}%"));
                    ui.end_row();
                }
            });
    });
}
