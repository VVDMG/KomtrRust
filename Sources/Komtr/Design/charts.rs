use eframe::egui::{self, Color32, Pos2, Stroke};

use super::theme;

const MAX_BARS: usize = 48;
const MIN_BARS: usize = 24;

pub fn history(ui: &mut egui::Ui, values: &[f32], height: f32, color: Color32) {
    let width = ui.available_width().max(180.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let chart = rect.shrink2(egui::vec2(2.0, 5.0));
    let painter = ui.painter_at(rect);

    for row in 1..4 {
        let y = egui::lerp(chart.top()..=chart.bottom(), row as f32 / 4.0);
        painter.line_segment(
            [Pos2::new(chart.left(), y), Pos2::new(chart.right(), y)],
            Stroke::new(1.0, theme::line()),
        );
    }

    if values.is_empty() {
        return;
    }

    let count = values.len().clamp(MIN_BARS, MAX_BARS);
    let samples = sample_values(values, count);
    let max_value = samples.iter().copied().fold(0.0_f32, f32::max).max(1.0);
    let baseline = chart.bottom() - 1.0;
    let max_bar_height = chart.height() - 10.0;
    let slot_width = chart.width() / count as f32;
    let gap = (slot_width * 0.22).clamp(1.0, 3.0);
    let bar_width = (slot_width - gap).max(1.0);

    for (index, value) in samples.iter().copied().enumerate() {
        let target = (value / max_value).clamp(0.0, 1.0);
        let normalized = ui
            .ctx()
            .animate_value_with_time(ui.scope_id().with(("history-bar", index)), target, 0.45)
            .clamp(0.0, 1.0);
        let bar_height = if value > 0.0 {
            (normalized * max_bar_height).max(2.0)
        } else {
            1.2
        };
        let x = chart.left() + index as f32 * slot_width + (slot_width - bar_width) * 0.5;
        let bar = egui::Rect::from_min_size(
            Pos2::new(x, baseline - bar_height),
            egui::vec2(bar_width, bar_height),
        );

        let age = index as f32 / (count - 1).max(1) as f32;
        let alpha = (55.0 + age * 165.0) as u8;
        let bar_color = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        painter.rect_filled(bar, egui::CornerRadius::same(3), bar_color);

        if index + 1 == count {
            painter.circle_filled(Pos2::new(bar.center().x, bar.top()), 3.2, Color32::WHITE);
            painter.circle_filled(Pos2::new(bar.center().x, bar.top()), 2.0, color);
        }
    }
}

fn sample_values(values: &[f32], count: usize) -> Vec<f32> {
    if values.len() >= count {
        return (0..count)
            .map(|index| {
                let source_index = index * (values.len() - 1) / (count - 1).max(1);
                values[source_index]
            })
            .collect();
    }

    let padding = count - values.len();
    (0..count)
        .map(|index| {
            if index < padding {
                values[0]
            } else {
                values[index - padding]
            }
        })
        .collect()
}
