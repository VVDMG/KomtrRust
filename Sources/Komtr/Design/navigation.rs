use eframe::egui::{self, Color32, Painter, Pos2, Shape, Stroke, StrokeKind};

use crate::model::{monitor::MonitorSnapshot, settings::PageId};

use super::components;

pub fn metric(
    ui: &egui::Ui,
    page: PageId,
    snapshot: &MonitorSnapshot,
    app_count: usize,
) -> Option<String> {
    match page {
        PageId::Cpu => Some(format!(
            "{:.0}%",
            components::animated_value(ui, ("nav-metric", page.title()), snapshot.cpu_percent,)
        )),
        PageId::Memory => Some(format!(
            "{:.0}%",
            components::animated_value(ui, ("nav-metric", page.title()), snapshot.memory_percent(),)
        )),
        PageId::Disk => snapshot.primary_drive().map(|drive| {
            let used = drive.total_bytes.saturating_sub(drive.free_bytes);
            let used =
                components::animated_value(ui, ("nav-metric", page.title()), used as f32) as f64;
            components::format_bytes(used)
        }),
        PageId::Network => Some(format!(
            "{}/s",
            components::format_bytes(components::animated_value(
                ui,
                ("nav-metric", page.title()),
                snapshot.download_rate as f32,
            ) as f64)
        )),
        PageId::Graphics => Some(snapshot.gpu_percent.map_or_else(
            || "N/A".into(),
            |value| {
                format!(
                    "{:.0}%",
                    components::animated_value(ui, ("nav-metric", page.title()), value)
                )
            },
        )),
        PageId::Power if snapshot.battery_percent <= 100 => Some(format!(
            "{:.0}%",
            components::animated_value(
                ui,
                ("nav-metric", page.title()),
                snapshot.battery_percent as f32,
            )
        )),
        PageId::Processes => Some(format!(
            "{:.0}",
            components::animated_value(
                ui,
                ("nav-metric", page.title()),
                snapshot.processes.len() as f32,
            )
        )),
        PageId::Apps => Some(format!(
            "{:.0}",
            components::animated_value(ui, ("nav-metric", page.title()), app_count as f32)
        )),
        _ => None,
    }
}

pub fn paint_icon(painter: &Painter, center: Pos2, page: PageId, color: Color32) {
    let stroke = Stroke::new(1.35, color);
    let p = |x: f32, y: f32| center + egui::vec2(x, y);
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([p(a.0, a.1), p(b.0, b.1)], stroke);
    };

    match page {
        PageId::Overview => {
            for (x, y) in [(-5.0, -5.0), (1.0, -5.0), (-5.0, 1.0), (1.0, 1.0)] {
                painter.rect_stroke(
                    egui::Rect::from_min_size(p(x, y), egui::vec2(4.0, 4.0)),
                    egui::CornerRadius::same(1),
                    stroke,
                    StrokeKind::Inside,
                );
            }
        }
        PageId::Cpu => {
            painter.rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(9.0, 9.0)),
                egui::CornerRadius::same(1),
                stroke,
                StrokeKind::Inside,
            );
            for offset in [-3.0, 0.0, 3.0] {
                line((offset, -7.0), (offset, -4.5));
                line((offset, 4.5), (offset, 7.0));
                line((-7.0, offset), (-4.5, offset));
                line((4.5, offset), (7.0, offset));
            }
        }
        PageId::Memory => {
            painter.rect_stroke(
                egui::Rect::from_center_size(p(0.0, -1.0), egui::vec2(13.0, 8.0)),
                egui::CornerRadius::same(1),
                stroke,
                StrokeKind::Inside,
            );
            line((-4.5, -1.0), (4.5, -1.0));
            for x in [-4.0, -1.5, 1.5, 4.0] {
                line((x, 3.0), (x, 6.0));
            }
        }
        PageId::Disk => {
            painter.rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(13.0, 11.0)),
                egui::CornerRadius::same(2),
                stroke,
                StrokeKind::Inside,
            );
            line((-5.0, 1.0), (5.0, 1.0));
            painter.circle_filled(p(4.0, 4.0), 0.8, color);
        }
        PageId::Network => {
            painter.circle_stroke(center, 6.5, stroke);
            line((-6.0, 0.0), (6.0, 0.0));
            let longitude: Vec<Pos2> = (0..=16)
                .map(|index| {
                    let angle = std::f32::consts::PI * index as f32 / 16.0;
                    p(3.2 * angle.sin(), 6.1 * angle.cos())
                })
                .collect();
            painter.add(Shape::line(longitude, stroke));
            let latitude: Vec<Pos2> = (0..=16)
                .map(|index| {
                    let angle = std::f32::consts::PI * index as f32 / 16.0;
                    p(6.1 * angle.cos(), 3.2 * angle.sin())
                })
                .collect();
            painter.add(Shape::line(latitude, stroke));
        }
        PageId::Graphics => {
            let points = [
                p(0.0, -7.0),
                p(6.0, -3.5),
                p(6.0, 3.5),
                p(0.0, 7.0),
                p(-6.0, 3.5),
                p(-6.0, -3.5),
            ];
            closed_lines(painter, &points, stroke);
            line((-6.0, -3.5), (0.0, 0.0));
            line((6.0, -3.5), (0.0, 0.0));
            line((0.0, 0.0), (0.0, 7.0));
        }
        PageId::Power => {
            let points = [
                p(1.5, -7.0),
                p(-4.0, 0.5),
                p(-0.5, 0.5),
                p(-2.0, 7.0),
                p(4.0, -1.0),
                p(0.5, -1.0),
            ];
            closed_lines(painter, &points, stroke);
        }
        PageId::Processes => {
            painter.rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(13.0, 13.0)),
                egui::CornerRadius::same(1),
                stroke,
                StrokeKind::Inside,
            );
            for y in [-3.5, 0.0, 3.5] {
                painter.circle_filled(p(-4.0, y), 0.7, color);
                line((-2.0, y), (4.5, y));
            }
        }
        PageId::Apps => {
            for offset in [-3.0, 0.0, 3.0] {
                let points = [
                    p(-6.0, offset),
                    p(0.0, offset - 3.0),
                    p(6.0, offset),
                    p(0.0, offset + 3.0),
                ];
                closed_lines(painter, &points, stroke);
            }
        }
        PageId::Cleanup => {
            line((0.0, -7.0), (0.0, -1.0));
            line((-3.0, -4.0), (3.0, -4.0));
            line((-6.0, 2.0), (-2.0, 6.0));
            line((-2.0, 2.0), (-6.0, 6.0));
            painter.circle_filled(p(5.0, -2.0), 1.0, color);
            painter.circle_filled(p(5.0, 5.0), 0.8, color);
        }
        PageId::Storage => {
            for (x, y, radius) in [
                (-4.0, -4.0, 1.3),
                (0.0, -5.0, 1.5),
                (4.0, -3.0, 1.2),
                (-5.0, 1.0, 1.5),
                (0.0, 0.0, 1.8),
                (5.0, 1.0, 1.4),
                (-3.5, 5.0, 1.2),
                (2.0, 5.0, 1.5),
            ] {
                painter.circle_stroke(p(x, y), radius, stroke);
            }
        }
        PageId::ThisPc => {
            painter.rect_stroke(
                egui::Rect::from_center_size(p(0.0, -1.5), egui::vec2(14.0, 10.0)),
                egui::CornerRadius::same(1),
                stroke,
                StrokeKind::Inside,
            );
            line((0.0, 3.5), (0.0, 6.0));
            line((-3.0, 6.0), (3.0, 6.0));
        }
        PageId::Settings => {
            painter.circle_stroke(center, 5.0, stroke);
            painter.circle_stroke(center, 1.8, stroke);
            for angle in [0.0_f32, 45.0, 90.0, 135.0] {
                let angle = angle.to_radians();
                let dx = angle.cos();
                let dy = angle.sin();
                line((dx * 5.5, dy * 5.5), (dx * 7.0, dy * 7.0));
                line((-dx * 5.5, -dy * 5.5), (-dx * 7.0, -dy * 7.0));
            }
        }
    }
}

fn closed_lines(painter: &Painter, points: &[Pos2], stroke: Stroke) {
    if points.len() < 2 {
        return;
    }
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
    painter.line_segment([*points.last().unwrap(), points[0]], stroke);
}
