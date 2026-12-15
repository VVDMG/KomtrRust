use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
};
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, app: &mut KomtrApp) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.process_filter)
                .desired_width(280.0)
                .hint_text("Filter by name or PID"),
        );
        ui.label(
            RichText::new(format!("{} processes", app.snapshot.processes.len()))
                .color(theme::muted()),
        );
    });
    ui.add_space(10.0);
    components::card(ui, |ui| {
        let query = app.process_filter.to_lowercase();
        let rows: Vec<_> = app
            .snapshot
            .processes
            .iter()
            .filter(|process| {
                query.is_empty()
                    || process.name.to_lowercase().contains(&query)
                    || process.pid.to_string().contains(&query)
            })
            .take(300)
            .cloned()
            .collect();
        let mut requested = None;
        egui::ScrollArea::both().max_height(620.0).show(ui, |ui| {
            egui::Grid::new("processes-table")
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Process");
                    ui.strong("PID");
                    ui.strong("CPU");
                    ui.strong("Memory");
                    ui.strong("Path");
                    ui.strong("");
                    ui.end_row();
                    for process in &rows {
                        ui.horizontal(|ui| {
                            components::process_icon(ui, &process.executable, 17.0);
                            ui.label(&process.name);
                        });
                        ui.label(process.pid.to_string());
                        ui.label(format!("{:.1}%", process.cpu_percent));
                        ui.label(components::format_bytes(process.memory_bytes as f64));
                        ui.label(
                            RichText::new(&process.executable)
                                .size(10.0)
                                .color(theme::muted()),
                        );
                        if ui.button("End").clicked() {
                            requested = Some((process.pid, process.name.clone()));
                        }
                        ui.end_row();
                    }
                });
        });
        if let Some(requested) = requested {
            app.pending_kill = Some(requested);
        }
    });
    ui.add_space(8.0);
    ui.label(RichText::new("Ending a process can discard unsaved work. Windows may protect elevated or system processes.").size(11.0).color(theme::muted()));
}
