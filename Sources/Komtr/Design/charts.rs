use eframe::egui::{self, Color32, Pos2, Stroke};
use egui_plot::{HoverPosition, Legend, Line, LineStyle, Plot, PlotPoints};

use super::theme;

pub fn history(ui: &mut egui::Ui, values: &[f32], height: f32, color: Color32) {
    let width = ui.available_width().max(180.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let chart = rect.shrink2(egui::vec2(2.0, 5.0));
    let painter = ui.painter_at(rect);

    for row in 1..4 {
        let y = egui::lerp(chart.top()..=chart.bottom(), row as f32 / 4.0);
        painter.line_segment(
            [Pos2::new(chart.left(), y), Pos2::new(chart.right(), y)],
            Stroke::new(1.0, theme::line().gamma_multiply(0.65)),
        );
    }

    if values.is_empty() {
        return;
    }

    let max_value = 100.0;
    let points = points_for(values, chart, max_value);
    let line = smooth(&points);
    draw_gradient_area(&painter, &line, chart, color);
    painter.add(egui::Shape::line(line, Stroke::new(1.8, color)));

    if let Some(pointer) = response.hover_pos() {
        let index = nearest_index(pointer.x, chart, points.len());
        let point = points[index];
        draw_cursor(&painter, point, chart);
        painter.circle_filled(point, 4.5, theme::surface());
        painter.circle_stroke(point, 4.5, Stroke::new(2.0, color));
        response.on_hover_text(format!("{:.1}%", values[index]));
    }
}

pub fn dot_columns(ui: &mut egui::Ui, values: &[f32], max: f32, color: Color32, height: f32) {
    let width = ui.available_width().max(180.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let dot = 5.0;
    let gap = 2.0;
    let step = dot + gap;
    let columns = (rect.width() / step).floor().max(1.0) as usize;
    let rows = (rect.height() / step).floor().max(1.0) as usize;
    let data: Vec<f32> = values.iter().rev().take(columns).rev().copied().collect();
    let left_pad = columns.saturating_sub(data.len());
    let painter = ui.painter_at(rect);
    let top = max.max(0.0001);

    for column in 0..columns {
        let value = if column >= left_pad {
            data[column - left_pad]
        } else {
            0.0
        };
        let filled = ((value / top).clamp(0.0, 1.0) * rows as f32).round() as usize;
        for row in 0..rows {
            let center = Pos2::new(
                rect.left() + column as f32 * step + dot / 2.0,
                rect.bottom() - row as f32 * step - dot / 2.0,
            );
            painter.circle_filled(
                center,
                dot / 2.0,
                if row < filled {
                    color
                } else {
                    theme::line().gamma_multiply(0.7)
                },
            );
        }
    }
}

pub struct NetworkAreaStyle {
    pub height: f32,
    pub interval_seconds: f32,
    pub samples: usize,
    pub show_axes: bool,
    pub download_color: Color32,
    pub upload_color: Color32,
}

pub fn network_area_history(
    ui: &mut egui::Ui,
    download: &[f32],
    upload: &[f32],
    style: NetworkAreaStyle,
) {
    let NetworkAreaStyle {
        height,
        interval_seconds,
        samples,
        show_axes,
        download_color,
        upload_color,
    } = style;
    let sample_count = samples.clamp(2, 60);
    let download_values: Vec<f32> = download
        .iter()
        .rev()
        .take(sample_count)
        .rev()
        .copied()
        .collect();
    let upload_values: Vec<f32> = upload
        .iter()
        .rev()
        .take(sample_count)
        .rev()
        .copied()
        .collect();
    let peak = download_values
        .iter()
        .chain(&upload_values)
        .copied()
        .filter(|value| value.is_finite())
        .fold(0.0_f32, f32::max) as f64;
    let unit_index = if peak >= 1024.0_f64.powi(4) {
        4
    } else if peak >= 1024.0_f64.powi(3) {
        3
    } else if peak >= 1024.0_f64.powi(2) {
        2
    } else if peak >= 1024.0 {
        1
    } else {
        0
    };
    let unit_factor = 1024.0_f64.powi(unit_index as i32);
    let unit = ["B/s", "KB/s", "MB/s", "GB/s", "TB/s"][unit_index];
    let requested_top = (peak / unit_factor * 1.12).max(1.0);
    let magnitude = 10.0_f64.powf(requested_top.log10().floor());
    let normalized = requested_top / magnitude;
    let nice_step = [1.0_f64, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0]
        .into_iter()
        .find(|step| *step >= normalized)
        .unwrap_or(10.0);
    let axis_top = nice_step * magnitude;
    let x_bounds = (sample_count - 1) as f64;
    let mut plot = Plot::new("network-area-history")
        .height(height)
        .default_x_bounds(0.0, x_bounds)
        .default_y_bounds(0.0, axis_top)
        .show_axes(show_axes)
        .show_grid(true)
        .show_background(false)
        .allow_scroll(false)
        .allow_zoom(false)
        .allow_drag(false)
        .allow_boxed_zoom(false)
        .grid_color(theme::line().gamma_multiply(0.7))
        .label_formatter(move |hover| match hover {
            HoverPosition::NearDataPoint {
                plot_name,
                position,
                ..
            } => Some(format!(
                "{plot_name}: {}/s",
                super::components::format_bytes(position.y * unit_factor)
            )),
            _ => None,
        });

    if show_axes {
        let interval = f64::from(interval_seconds.max(0.25));
        plot = plot
            .legend(Legend::default())
            .y_axis_label(unit)
            .y_axis_min_width(42.0)
            .x_axis_formatter(move |mark, _range| {
                let samples_ago = (x_bounds - mark.value).max(0.0);
                let elapsed = (samples_ago * interval).round() as u64;
                if samples_ago < 0.5 {
                    "Now".to_string()
                } else {
                    format!("{elapsed}s ago")
                }
            })
            .y_axis_formatter(|mark, _range| {
                if mark.value >= 10.0 || mark.value.fract() == 0.0 {
                    format!("{:.0}", mark.value)
                } else {
                    format!("{:.1}", mark.value)
                }
            });
    }

    let download_points: PlotPoints = download_values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let x = (sample_count - download_values.len() + index) as f64;
            let rate = if value.is_finite() {
                f64::from(*value).max(0.0)
            } else {
                0.0
            };
            [x, rate / unit_factor]
        })
        .collect();
    let upload_points: PlotPoints = upload_values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let x = (sample_count - upload_values.len() + index) as f64;
            let rate = if value.is_finite() {
                f64::from(*value).max(0.0)
            } else {
                0.0
            };
            [x, rate / unit_factor]
        })
        .collect();
    let download_line = Line::new("Download", download_points)
        .color(download_color)
        .width(2.0)
        .style(LineStyle::Solid)
        .fill(0.0)
        .fill_alpha(0.12);
    let upload_line = Line::new("Upload", upload_points)
        .color(upload_color)
        .width(2.0)
        .style(LineStyle::Solid)
        .fill(0.0)
        .fill_alpha(0.12);

    plot.show(ui, |plot_ui| {
        plot_ui.line(download_line);
        plot_ui.line(upload_line);
    });
}
fn points_for(values: &[f32], chart: egui::Rect, max: f32) -> Vec<Pos2> {
    let count = values.len().max(2);
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let x = chart.left() + chart.width() * index as f32 / (count - 1) as f32;
            let fraction = if value.is_finite() {
                (value / max).clamp(0.0, 1.0)
            } else {
                0.0
            };
            Pos2::new(x, chart.bottom() - fraction * (chart.height() - 8.0) - 4.0)
        })
        .collect()
}

fn smooth(points: &[Pos2]) -> Vec<Pos2> {
    if points.len() < 3 {
        return points.to_vec();
    }

    let mut output = Vec::with_capacity(points.len() * 6);
    output.push(points[0]);
    for index in 1..points.len() {
        let p0 = points[index.saturating_sub(2)];
        let p1 = points[index - 1];
        let p2 = points[index];
        let p3 = points[(index + 1).min(points.len() - 1)];
        let c1 = p1 + (p2 - p0) / 6.0;
        let c2 = p2 - (p3 - p1) / 6.0;
        for sample in 1..=6 {
            let t = sample as f32 / 6.0;
            let inverse = 1.0 - t;
            let point = p1.to_vec2() * inverse.powi(3)
                + c1.to_vec2() * (3.0 * inverse.powi(2) * t)
                + c2.to_vec2() * (3.0 * inverse * t.powi(2))
                + p2.to_vec2() * t.powi(3);
            output.push(point.to_pos2());
        }
    }
    output
}

fn draw_gradient_area(painter: &egui::Painter, line: &[Pos2], rect: egui::Rect, color: Color32) {
    let mut mesh = egui::Mesh::default();
    let top_alpha = 48;
    for (index, point) in line.iter().enumerate() {
        let level = (1.0 - (point.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        let alpha = (top_alpha as f32 * (0.4 + 0.6 * level)) as u8;
        mesh.colored_vertex(
            *point,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
        );
        mesh.colored_vertex(Pos2::new(point.x, rect.bottom()), Color32::TRANSPARENT);
        if index > 0 {
            let base = (index as u32) * 2;
            mesh.add_triangle(base - 2, base - 1, base);
            mesh.add_triangle(base - 1, base, base + 1);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn draw_cursor(painter: &egui::Painter, point: Pos2, rect: egui::Rect) {
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [
                Pos2::new(point.x, y),
                Pos2::new(point.x, (y + 3.0).min(rect.bottom())),
            ],
            Stroke::new(1.0, theme::muted()),
        );
        y += 6.0;
    }
}

fn nearest_index(x: f32, rect: egui::Rect, count: usize) -> usize {
    if count <= 1 {
        return 0;
    }
    (((x - rect.left()) / rect.width() * (count - 1) as f32).round() as usize).min(count - 1)
}
