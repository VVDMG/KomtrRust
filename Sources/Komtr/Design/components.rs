use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use super::theme;

pub fn card<R>(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::group(ui.style())
        .fill(theme::surface())
        .stroke(Stroke::new(1.0, theme::line()))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(egui::Margin::same(15))
        .show(ui, contents)
        .inner
}

pub fn animated_value(
    ui: &egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    target: f32,
) -> f32 {
    ui.ctx()
        .animate_value_with_time(ui.scope_id().with(id_salt), target, 0.45)
}

pub fn brand_mark(ui: &mut egui::Ui, texture: &egui::TextureHandle) {
    ui.add(egui::Image::from_texture(texture).fit_to_exact_size(egui::vec2(34.0, 34.0)));
}

pub fn process_icon(ui: &mut egui::Ui, executable: &str, size: f32) {
    let texture = crate::appicon::texture(ui.ctx(), executable);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    if let Some(texture) = texture {
        ui.painter().image(
            texture.id(),
            rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(4), theme::line());
        let name = executable
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or_default()
            .split('.')
            .next()
            .unwrap_or_default();
        let initial = name.chars().next().unwrap_or('•').to_ascii_uppercase();
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            initial.to_string(),
            egui::FontId::proportional(size * 0.6),
            theme::muted(),
        );
    }
}

pub fn section_title(ui: &mut egui::Ui, title: &str, trailing: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title.to_uppercase())
                .size(10.0)
                .strong()
                .color(theme::secondary()),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), trailing);
    });
}

pub fn metric_card(ui: &mut egui::Ui, title: &str, value: &str, detail: &str, color: Color32) {
    card(ui, |ui| {
        ui.label(
            RichText::new(title.to_uppercase())
                .size(10.0)
                .strong()
                .color(theme::secondary()),
        );
        ui.add_space(5.0);
        ui.label(RichText::new(value).size(21.0).color(color));
        if !detail.is_empty() {
            ui.label(RichText::new(detail).size(11.0).color(theme::muted()));
        }
    });
}

pub fn progress_bar(ui: &mut egui::Ui, percent: f32, color: Color32) {
    let percent = animated_value(ui, "progress-bar-value", percent).clamp(0.0, 100.0);
    let width = ui.available_width().max(60.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(4), theme::line());
    let fill = egui::Rect::from_min_size(
        rect.min,
        egui::vec2(
            rect.width() * percent.clamp(0.0, 100.0) / 100.0,
            rect.height(),
        ),
    );
    ui.painter()
        .rect_filled(fill, egui::CornerRadius::same(4), color);
}

pub fn format_bytes(bytes: f64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes.max(0.0);
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{value:.0} {}", units[unit])
    } else {
        format!("{value:.1} {}", units[unit])
    }
}

pub fn empty_state(ui: &mut egui::Ui, message: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(26.0);
        ui.label(RichText::new(message).size(13.0).color(theme::muted()));
        ui.add_space(26.0);
    });
}
