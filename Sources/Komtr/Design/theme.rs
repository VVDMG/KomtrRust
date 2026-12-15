use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, Color32, Stroke, Visuals};

static DARK_MODE: AtomicBool = AtomicBool::new(false);

fn is_dark() -> bool {
    DARK_MODE.load(Ordering::Relaxed)
}

pub fn background() -> Color32 {
    if is_dark() {
        Color32::from_rgb(13, 17, 23)
    } else {
        Color32::from_rgb(239, 239, 242)
    }
}

pub fn sidebar() -> Color32 {
    if is_dark() {
        Color32::from_rgb(20, 26, 34)
    } else {
        Color32::from_rgb(232, 232, 236)
    }
}

pub fn surface() -> Color32 {
    if is_dark() {
        Color32::from_rgb(27, 35, 45)
    } else {
        Color32::from_rgb(250, 250, 252)
    }
}

pub fn ink() -> Color32 {
    if is_dark() {
        Color32::from_rgb(235, 240, 247)
    } else {
        Color32::from_rgb(22, 24, 29)
    }
}

pub fn secondary() -> Color32 {
    if is_dark() {
        Color32::from_rgb(172, 185, 201)
    } else {
        Color32::from_rgb(78, 88, 105)
    }
}

pub fn muted() -> Color32 {
    if is_dark() {
        Color32::from_rgb(132, 146, 164)
    } else {
        Color32::from_rgb(126, 134, 148)
    }
}

pub fn line() -> Color32 {
    if is_dark() {
        Color32::from_rgb(51, 62, 76)
    } else {
        Color32::from_rgb(222, 225, 231)
    }
}

pub fn green() -> Color32 {
    if is_dark() {
        Color32::from_rgb(66, 210, 133)
    } else {
        Color32::from_rgb(55, 198, 105)
    }
}

pub fn blue() -> Color32 {
    if is_dark() {
        Color32::from_rgb(103, 184, 255)
    } else {
        Color32::from_rgb(59, 139, 245)
    }
}

pub fn network_download() -> Color32 {
    if is_dark() {
        Color32::from_rgb(26, 211, 222)
    } else {
        Color32::from_rgb(0, 153, 166)
    }
}

pub fn network_upload() -> Color32 {
    if is_dark() {
        Color32::from_rgb(184, 101, 247)
    } else {
        Color32::from_rgb(137, 67, 204)
    }
}

pub fn orange() -> Color32 {
    if is_dark() {
        Color32::from_rgb(255, 171, 104)
    } else {
        Color32::from_rgb(242, 137, 58)
    }
}

pub fn red() -> Color32 {
    if is_dark() {
        Color32::from_rgb(255, 116, 116)
    } else {
        Color32::from_rgb(217, 83, 79)
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    DARK_MODE.store(dark, Ordering::Relaxed);

    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.panel_fill = background();
    visuals.window_fill = surface();
    visuals.widgets.noninteractive.bg_fill = surface();
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, ink());
    visuals.widgets.inactive.bg_fill = surface();
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, secondary());
    visuals.widgets.hovered.bg_fill = if dark {
        Color32::from_rgb(41, 52, 66)
    } else {
        Color32::from_rgb(244, 246, 249)
    };
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, ink());
    visuals.widgets.active.bg_fill = if dark {
        Color32::from_rgb(49, 63, 79)
    } else {
        Color32::from_rgb(230, 234, 240)
    };
    visuals.selection.bg_fill = if dark {
        Color32::from_rgb(38, 91, 75)
    } else {
        ink()
    };
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    ctx.set_visuals(visuals);

    let active_theme = if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    let mut style = (*ctx.style_of(active_theme)).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    ctx.set_style_of(active_theme, style);
}
