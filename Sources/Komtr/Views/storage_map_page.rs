use std::path::Path;

use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Stroke};

use crate::{
    app::monitor_app::KomtrApp,
    design::{components, theme},
    features::storage_model::StorageItem,
};

const TILE_COLORS: [Color32; 6] = [
    Color32::from_rgb(49, 87, 145),
    Color32::from_rgb(44, 132, 105),
    Color32::from_rgb(176, 105, 49),
    Color32::from_rgb(104, 83, 151),
    Color32::from_rgb(49, 119, 151),
    Color32::from_rgb(159, 74, 91),
];

pub fn show(ui: &mut egui::Ui, app: &mut KomtrApp) {
    if !app.storage_auto_scan_started {
        app.storage_auto_scan_started = true;
        app.start_storage_scan();
    }

    ui.label(
        RichText::new(
            "See which folders and files use the most space. Folder sizes include nested files.",
        )
        .color(theme::muted()),
    );
    ui.add_space(10.0);

    let current_path = Path::new(app.storage_path.trim());
    let parent_path = current_path
        .parent()
        .filter(|parent| *parent != current_path)
        .map(|parent| parent.to_string_lossy().into_owned());

    let mut go_up = false;
    let mut scan = false;
    ui.horizontal(|ui| {
        let text_width = (ui.available_width() - 176.0).max(180.0);
        ui.add(
            egui::TextEdit::singleline(&mut app.storage_path)
                .desired_width(text_width)
                .hint_text(r"C:\Users\Windows"),
        );
        if let Some(parent) = &parent_path {
            go_up = ui
                .add_enabled(!app.storage_scanning, egui::Button::new("Up"))
                .on_hover_text(format!("Open {parent}"))
                .clicked();
        }
        scan = ui
            .add_enabled(
                !app.storage_scanning,
                egui::Button::new(if app.storage_entries.is_empty() {
                    "Scan folder"
                } else {
                    "Rescan"
                }),
            )
            .clicked();
    });

    if go_up {
        if let Some(parent) = parent_path {
            app.storage_path = parent;
            app.start_storage_scan();
        }
    } else if scan {
        app.start_storage_scan();
    }

    ui.add_space(10.0);
    let drives = app.snapshot.drives.clone();
    let mut selected_drive = None;
    if drives.is_empty() {
        components::card(ui, |ui| {
            components::empty_state(ui, "Windows has not reported any ready drives yet.");
        });
    } else {
        components::section_title(ui, &format!("Available drives · {}", drives.len()), |_| {});
        ui.add_space(6.0);
        ui.columns(2, |columns| {
            for (index, drive) in drives.iter().enumerate() {
                components::card(&mut columns[index % 2], |ui| {
                    components::section_title(ui, &drive.mount_point, |ui| {
                        ui.label(
                            RichText::new(&drive.file_system)
                                .size(10.0)
                                .color(theme::muted()),
                        );
                    });
                    ui.label(
                        RichText::new(format!(
                            "{} free",
                            components::format_bytes(drive.free_bytes as f64)
                        ))
                        .size(21.0)
                        .color(theme::ink()),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} total · {:.1}% used",
                            components::format_bytes(drive.total_bytes as f64),
                            drive.used_percent()
                        ))
                        .size(11.0)
                        .color(theme::muted()),
                    );
                    ui.add_space(3.0);
                    components::progress_bar(ui, drive.used_percent(), theme::orange());
                    if ui
                        .add_enabled(
                            !app.storage_scanning,
                            egui::Button::new(format!("Map {}", drive.mount_point)),
                        )
                        .clicked()
                    {
                        selected_drive = Some(drive.mount_point.clone());
                    }
                });
            }
        });
        ui.label(
            RichText::new(format!("Current folder: {}", app.storage_path))
                .size(10.0)
                .color(theme::muted()),
        );
    }

    if let Some(path) = selected_drive {
        app.storage_path = path;
        app.storage_auto_scan_started = true;
        app.start_storage_scan();
    }

    ui.add_space(10.0);
    let mut drill_path = None;
    components::card(ui, |ui| {
        components::section_title(ui, "Folder treemap", |ui| {
            ui.label(
                RichText::new(&app.storage_message)
                    .size(10.0)
                    .color(theme::muted()),
            );
        });
        ui.add_space(8.0);

        let map_height = ui.available_height().clamp(320.0, 470.0);
        let (canvas, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), map_height), Sense::hover());
        let painter = ui.painter_at(canvas);
        painter.rect_filled(canvas, egui::CornerRadius::same(16), theme::surface());

        if app.storage_scanning {
            painter.text(
                canvas.center() - egui::vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                "Scanning folder…",
                FontId::proportional(17.0),
                theme::secondary(),
            );
            painter.text(
                canvas.center() + egui::vec2(0.0, 14.0),
                Align2::CENTER_CENTER,
                "Large folders may take a little while",
                FontId::proportional(12.0),
                theme::muted(),
            );
        } else if app.storage_entries.is_empty() {
            painter.text(
                canvas.center() - egui::vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                "No folder data yet",
                FontId::proportional(17.0),
                theme::secondary(),
            );
            painter.text(
                canvas.center() + egui::vec2(0.0, 14.0),
                Align2::CENTER_CENTER,
                "Choose a folder above and click Scan folder",
                FontId::proportional(12.0),
                theme::muted(),
            );
        } else {
            let inner = canvas.shrink(6.0);
            let cells = squarified_cells(&app.storage_entries, inner);
            let total = app
                .storage_entries
                .iter()
                .fold(0_u64, |sum, item| sum.saturating_add(item.bytes))
                .max(1);

            for (index, rect) in cells {
                let item = &app.storage_entries[index];
                let tile = rect.shrink(3.0);
                if tile.width() < 8.0 || tile.height() < 8.0 {
                    continue;
                }
                let response = ui.interact(
                    tile,
                    ui.scope_id().with(("storage-map-tile", index)),
                    Sense::click(),
                );
                let color = TILE_COLORS[index % TILE_COLORS.len()];
                painter.rect_filled(tile, egui::CornerRadius::same(10), color);
                if response.hovered() {
                    painter.rect_stroke(
                        tile,
                        egui::CornerRadius::same(10),
                        Stroke::new(2.0, Color32::WHITE),
                        egui::StrokeKind::Inside,
                    );
                }

                if tile.width() >= 88.0 && tile.height() >= 42.0 {
                    let max_chars = ((tile.width() - 20.0) / 7.0).floor().max(8.0) as usize;
                    painter.text(
                        tile.left_top() + egui::vec2(10.0, 9.0),
                        Align2::LEFT_TOP,
                        shorten(&item.name, max_chars),
                        FontId::proportional(13.0),
                        Color32::WHITE,
                    );
                    if tile.height() >= 62.0 {
                        let percent = item.bytes as f64 * 100.0 / total as f64;
                        painter.text(
                            tile.left_top() + egui::vec2(10.0, 29.0),
                            Align2::LEFT_TOP,
                            format!(
                                "{} · {percent:.1}%",
                                components::format_bytes(item.bytes as f64)
                            ),
                            FontId::proportional(11.0),
                            Color32::from_white_alpha(210),
                        );
                    }
                }

                if response.clicked() && item.is_directory {
                    drill_path = item.path.clone();
                }
                let drill_hint = if item.is_directory {
                    "Click to open this folder"
                } else {
                    "File or grouped items"
                };
                response.on_hover_text(format!(
                    "{}\n{} · {:.1}% of this folder\n{}",
                    item.name,
                    components::format_bytes(item.bytes as f64),
                    item.bytes as f64 * 100.0 / total as f64,
                    drill_hint,
                ));
            }
        }
    });

    if let Some(path) = drill_path {
        app.storage_path = path;
        app.start_storage_scan();
    }
}

fn squarified_cells(items: &[StorageItem], bounds: egui::Rect) -> Vec<(usize, egui::Rect)> {
    let total = items
        .iter()
        .fold(0.0_f32, |sum, item| sum + item.bytes.max(1) as f32)
        .max(1.0);
    let scale = bounds.width().max(0.0) * bounds.height().max(0.0) / total;
    let mut ordered: Vec<(usize, f32)> = items
        .iter()
        .enumerate()
        .map(|(index, item)| (index, item.bytes.max(1) as f32 * scale))
        .collect();
    ordered.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut remaining = bounds;
    let mut row = Vec::new();
    let mut cells = Vec::with_capacity(items.len());
    let mut cursor = 0;

    while cursor < ordered.len() {
        let short_side = remaining.width().min(remaining.height()).max(1.0);
        let next = ordered[cursor];
        let mut candidate = row.clone();
        candidate.push(next);
        if row.is_empty() || worst_aspect(&candidate, short_side) <= worst_aspect(&row, short_side)
        {
            row.push(next);
            cursor += 1;
        } else {
            remaining = place_row(&row, remaining, &mut cells);
            row.clear();
        }
    }
    if !row.is_empty() {
        place_row(&row, remaining, &mut cells);
    }
    cells
}

fn worst_aspect(row: &[(usize, f32)], short_side: f32) -> f32 {
    if row.is_empty() || short_side <= 0.0 {
        return f32::INFINITY;
    }
    let sum: f32 = row.iter().map(|(_, area)| area).sum();
    let min_area = row
        .iter()
        .map(|(_, area)| *area)
        .fold(f32::INFINITY, f32::min)
        .max(0.001);
    let max_area = row.iter().map(|(_, area)| *area).fold(0.0_f32, f32::max);
    let short_squared = short_side * short_side;
    ((short_squared * max_area) / (sum * sum).max(0.001))
        .max((sum * sum) / (short_squared * min_area).max(0.001))
}

fn place_row(
    row: &[(usize, f32)],
    bounds: egui::Rect,
    cells: &mut Vec<(usize, egui::Rect)>,
) -> egui::Rect {
    let row_area: f32 = row.iter().map(|(_, area)| area).sum();
    if row_area <= 0.0 || bounds.width() <= 0.0 || bounds.height() <= 0.0 {
        return bounds;
    }

    if bounds.width() >= bounds.height() {
        let height = (row_area / bounds.width()).clamp(0.0, bounds.height());
        let mut x = bounds.left();
        for (position, (index, area)) in row.iter().enumerate() {
            let width = if position + 1 == row.len() {
                (bounds.right() - x).max(0.0)
            } else {
                (area / height.max(0.001)).clamp(0.0, (bounds.right() - x).max(0.0))
            };
            let rect =
                egui::Rect::from_min_size(egui::pos2(x, bounds.top()), egui::vec2(width, height));
            cells.push((*index, rect));
            x += width;
        }
        egui::Rect::from_min_max(egui::pos2(bounds.left(), bounds.top() + height), bounds.max)
    } else {
        let width = (row_area / bounds.height()).clamp(0.0, bounds.width());
        let mut y = bounds.top();
        for (position, (index, area)) in row.iter().enumerate() {
            let height = if position + 1 == row.len() {
                (bounds.bottom() - y).max(0.0)
            } else {
                (area / width.max(0.001)).clamp(0.0, (bounds.bottom() - y).max(0.0))
            };
            let rect =
                egui::Rect::from_min_size(egui::pos2(bounds.left(), y), egui::vec2(width, height));
            cells.push((*index, rect));
            y += height;
        }
        egui::Rect::from_min_max(egui::pos2(bounds.left() + width, bounds.top()), bounds.max)
    }
}

fn shorten(value: &str, max_chars: usize) -> String {
    let count = value.chars().count();
    if count <= max_chars {
        return value.to_owned();
    }
    let keep = max_chars.saturating_sub(1).max(1);
    format!("{}…", value.chars().take(keep).collect::<String>())
}
