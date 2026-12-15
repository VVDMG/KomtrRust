use std::{
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::Duration,
};

use eframe::egui::{self, Align, Layout, RichText, ScrollArea, Stroke};

use crate::{
    design::{components, navigation, theme},
    features::{
        apps_model::{self, InstalledApp},
        cleanup_model,
        storage_model::StorageItem,
    },
    model::{
        monitor::MonitorSnapshot,
        settings::{PageId, PageSection},
    },
    system::monitor::MonitorService,
};

enum BackgroundResult {
    TempMeasured(Result<u64, String>),
    TempCleared(Result<(usize, u64), String>),
    StorageMeasured(Result<Vec<StorageItem>, String>),
}

pub struct KomtrApp {
    pub snapshot: MonitorSnapshot,
    pub selected_page: PageId,
    pub cpu_history: Vec<f32>,
    pub memory_history: Vec<f32>,
    pub download_history: Vec<f32>,
    pub upload_history: Vec<f32>,
    pub process_filter: String,
    pub app_filter: String,
    pub apps: Vec<InstalledApp>,
    pub pending_kill: Option<(u32, String)>,
    pub pending_temp_cleanup: bool,
    pub temp_size: Option<u64>,
    pub temp_scanning: bool,
    pub cleanup_message: String,
    pub storage_path: String,
    pub storage_entries: Vec<StorageItem>,
    pub storage_scanning: bool,
    pub storage_auto_scan_started: bool,
    pub storage_message: String,
    pub is_paused: bool,
    pub refresh_seconds: f32,
    is_dark_mode: bool,
    brand_texture: Option<egui::TextureHandle>,
    snapshot_rx: Receiver<MonitorSnapshot>,
    background_tx: Sender<BackgroundResult>,
    background_rx: Receiver<BackgroundResult>,
    paused: Arc<AtomicBool>,
    interval_ms: Arc<AtomicU64>,
}

impl KomtrApp {
    pub fn new() -> Self {
        let (snapshot_tx, snapshot_rx) = mpsc::channel();
        let (background_tx, background_rx) = mpsc::channel();
        let paused = Arc::new(AtomicBool::new(false));
        let interval_ms = Arc::new(AtomicU64::new(1_000));

        let worker_paused = Arc::clone(&paused);
        let worker_interval = Arc::clone(&interval_ms);
        thread::Builder::new()
            .name("komtr-system-monitor".into())
            .spawn(move || {
                let mut monitor = MonitorService::new();
                loop {
                    if worker_paused.load(Ordering::Relaxed) {
                        thread::sleep(Duration::from_millis(160));
                        continue;
                    }
                    if snapshot_tx.send(monitor.sample()).is_err() {
                        break;
                    }
                    let delay = worker_interval.load(Ordering::Relaxed).max(250);
                    thread::sleep(Duration::from_millis(delay));
                }
            })
            .expect("Could not start the system monitor worker");

        let mut app = Self {
            snapshot: MonitorSnapshot::default(),
            selected_page: PageId::Overview,
            cpu_history: Vec::new(),
            memory_history: Vec::new(),
            download_history: Vec::new(),
            upload_history: Vec::new(),
            process_filter: String::new(),
            app_filter: String::new(),
            apps: apps_model::installed_apps(),
            pending_kill: None,
            pending_temp_cleanup: false,
            temp_size: None,
            temp_scanning: false,
            cleanup_message: "Only this Windows account's Temp folder is scanned.".into(),
            storage_path: std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".into()),
            storage_entries: Vec::new(),
            storage_scanning: false,
            storage_auto_scan_started: false,
            storage_message: "Choose a folder to find its largest subfolders.".into(),
            snapshot_rx,
            background_tx,
            background_rx,
            paused,
            interval_ms,
            is_paused: false,
            refresh_seconds: 1.0,
            is_dark_mode: false,
            brand_texture: None,
        };
        app.start_temp_measure();
        app
    }

    fn poll_workers(&mut self) {
        while let Ok(snapshot) = self.snapshot_rx.try_recv() {
            self.snapshot = snapshot;
            push_history(&mut self.cpu_history, self.snapshot.cpu_percent);
            push_history(&mut self.memory_history, self.snapshot.memory_percent());
            push_history(
                &mut self.download_history,
                self.snapshot.download_rate as f32,
            );
            push_history(&mut self.upload_history, self.snapshot.upload_rate as f32);
        }

        while let Ok(result) = self.background_rx.try_recv() {
            match result {
                BackgroundResult::TempMeasured(Ok(size)) => {
                    self.temp_size = Some(size);
                    self.temp_scanning = false;
                    self.cleanup_message = "Measurement complete. Locked files are skipped.".into();
                }
                BackgroundResult::TempMeasured(Err(error)) => {
                    self.temp_scanning = false;
                    self.cleanup_message = format!("Could not measure the Temp folder: {error}");
                }
                BackgroundResult::TempCleared(Ok((files, bytes))) => {
                    self.temp_size = Some(0);
                    self.temp_scanning = false;
                    self.cleanup_message = format!(
                        "Removed {files} items and freed {}.",
                        crate::design::components::format_bytes(bytes as f64)
                    );
                    self.start_temp_measure();
                }
                BackgroundResult::TempCleared(Err(error)) => {
                    self.temp_scanning = false;
                    self.cleanup_message = format!("Cleanup could not finish: {error}");
                }
                BackgroundResult::StorageMeasured(Ok(items)) => {
                    self.storage_entries = items;
                    self.storage_scanning = false;
                    self.storage_message = "Scan complete. Reparse points were skipped.".into();
                }
                BackgroundResult::StorageMeasured(Err(error)) => {
                    self.storage_scanning = false;
                    self.storage_message = format!("Could not scan that folder: {error}");
                }
            }
        }
    }

    pub fn start_temp_measure(&mut self) {
        if self.temp_scanning {
            return;
        }
        self.temp_scanning = true;
        self.cleanup_message = "Measuring this account's Temp folder…".into();
        let tx = self.background_tx.clone();
        thread::spawn(move || {
            let result = cleanup_model::measure_temp().map_err(|error| error.to_string());
            let _ = tx.send(BackgroundResult::TempMeasured(result));
        });
    }

    pub fn start_storage_scan(&mut self) {
        if self.storage_scanning {
            return;
        }
        let path = self.storage_path.trim().to_owned();
        if path.is_empty() {
            self.storage_message = "Enter a folder path first.".into();
            return;
        }
        self.storage_scanning = true;
        self.storage_message = "Scanning folders…".into();
        self.storage_entries.clear();
        let tx = self.background_tx.clone();
        thread::spawn(move || {
            let result = crate::features::storage_model::measure_child_directories(&path)
                .map_err(|error| error.to_string());
            let _ = tx.send(BackgroundResult::StorageMeasured(result));
        });
    }

    fn start_temp_cleanup(&mut self) {
        if self.temp_scanning {
            return;
        }
        self.pending_temp_cleanup = false;
        self.temp_scanning = true;
        self.cleanup_message = "Cleaning removable files…".into();
        let tx = self.background_tx.clone();
        thread::spawn(move || {
            let result = cleanup_model::clear_temp().map_err(|error| error.to_string());
            let _ = tx.send(BackgroundResult::TempCleared(result));
        });
    }

    fn end_process(&mut self, pid: u32) {
        self.pending_kill = None;
        if pid <= 4 || pid == std::process::id() {
            return;
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let result = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
            if result.is_err() {
                self.cleanup_message = "Windows could not end that process.".into();
            }
        }
        #[cfg(not(windows))]
        {
            let _ = Command::new("kill").arg(pid.to_string()).status();
        }
    }

    pub fn set_monitor_paused(&self, value: bool) {
        self.paused.store(value, Ordering::Relaxed);
    }

    pub fn interval_ms_store(&self, value: u64) {
        self.interval_ms.store(value.max(250), Ordering::Relaxed);
    }

    fn show_sidebar(&mut self, ui: &mut egui::Ui) {
        let brand_texture = self
            .brand_texture
            .as_ref()
            .expect("Komtr brand icon should be loaded before drawing the sidebar")
            .clone();
        egui::Panel::left("komtr-navigation")
            .exact_size(230.0)
            .resizable(false)
            .frame(
                egui::Frame::default()
                    .fill(theme::sidebar())
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    components::brand_mark(ui, &brand_texture);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Komtr")
                                .size(16.0)
                                .strong()
                                .color(theme::ink()),
                        );
                        ui.label(
                            RichText::new(&self.snapshot.machine_name)
                                .size(11.0)
                                .color(theme::muted()),
                        );
                    });
                });
                ui.add_space(18.0);

                let nav_height = (ui.available_height() - 174.0).max(0.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), nav_height),
                    Layout::top_down(Align::Min),
                    |nav_ui| {
                        ScrollArea::vertical().show(nav_ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            for section in PageSection::ALL {
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(section.title())
                                        .size(10.0)
                                        .strong()
                                        .color(theme::muted()),
                                );
                                ui.add_space(5.0);
                                for page in PageId::ALL
                                    .iter()
                                    .copied()
                                    .filter(|p| p.section() == section)
                                {
                                    let selected = self.selected_page == page;
                                    let row_size = egui::vec2(ui.available_width(), 36.0);
                                    let (rect, response) =
                                        ui.allocate_exact_size(row_size, egui::Sense::click());
                                    if selected {
                                        ui.painter().rect_filled(
                                            rect,
                                            egui::CornerRadius::same(9),
                                            theme::surface(),
                                        );
                                        ui.painter().rect_stroke(
                                            rect,
                                            egui::CornerRadius::same(9),
                                            Stroke::new(1.0, theme::line()),
                                            egui::StrokeKind::Inside,
                                        );
                                    } else if response.hovered() {
                                        ui.painter().rect_filled(
                                            rect,
                                            egui::CornerRadius::same(9),
                                            egui::Color32::from_rgba_unmultiplied(
                                                255, 255, 255, 90,
                                            ),
                                        );
                                    }
                                    let color = if selected {
                                        theme::ink()
                                    } else {
                                        theme::secondary()
                                    };
                                    navigation::paint_icon(
                                        ui.painter(),
                                        rect.left_center() + egui::vec2(20.0, 0.0),
                                        page,
                                        color,
                                    );
                                    ui.painter().text(
                                        rect.left_center() + egui::vec2(40.0, 0.0),
                                        egui::Align2::LEFT_CENTER,
                                        page.title(),
                                        egui::FontId::proportional(13.0),
                                        color,
                                    );
                                    if let Some(value) = navigation::metric(
                                        ui,
                                        page,
                                        &self.snapshot,
                                        self.apps.len(),
                                    ) {
                                        ui.painter().text(
                                            rect.right_center() - egui::vec2(12.0, 0.0),
                                            egui::Align2::RIGHT_CENTER,
                                            value,
                                            egui::FontId::proportional(11.0),
                                            theme::muted(),
                                        );
                                    }
                                    if response.clicked() {
                                        self.selected_page = page;
                                    }
                                }
                            }
                        });
                    },
                );

                ui.add_space(8.0);
                components::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("LOCAL STORAGE")
                                .size(10.0)
                                .strong()
                                .color(theme::secondary()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(self.snapshot.primary_drive_name())
                                    .size(10.0)
                                    .color(theme::muted()),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    let free_label = if let Some(drive) = self.snapshot.primary_drive() {
                        let displayed_free_bytes = components::animated_value(
                            ui,
                            "sidebar-drive-free",
                            drive.free_bytes as f32,
                        ) as f64;
                        format!("{} free", components::format_bytes(displayed_free_bytes))
                    } else {
                        "No drive data".into()
                    };
                    ui.label(RichText::new(free_label).size(19.0).color(theme::ink()));
                    components::progress_bar(
                        ui,
                        self.snapshot.primary_drive_used_percent(),
                        theme::orange(),
                    );
                    ui.label(
                        RichText::new(self.snapshot.primary_drive_total_label())
                            .size(10.0)
                            .color(theme::muted()),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Monitoring this PC")
                            .size(11.0)
                            .color(theme::muted()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("KOMTR  |  RUST")
                                .size(9.0)
                                .color(theme::muted()),
                        );
                    });
                });
            });
    }

    fn show_header(&mut self, ui: &mut egui::Ui) {
        let page = self.selected_page;
        let machine_name = self.snapshot.machine_name.clone();
        let machine_model = self.snapshot.machine_model.clone();
        let cpu_name = self.snapshot.cpu_name.clone();
        let uptime = self.snapshot.uptime_seconds;
        let brand_texture = self.brand_texture.clone();

        ui.horizontal(|ui| {
            let show_machine_badge = page == PageId::Overview && ui.available_width() > 980.0;
            if show_machine_badge {
                ui.allocate_ui_with_layout(
                    egui::vec2(148.0, 48.0),
                    Layout::top_down(Align::Min),
                    |title_ui| {
                        title_ui.add_space(16.0);
                        title_ui.label(RichText::new(page.title()).size(27.0).color(theme::ink()));
                    },
                );
            } else {
                ui.label(RichText::new(page.title()).size(27.0).color(theme::ink()));
            }

            if show_machine_badge {
                ui.add_space(8.0);
                let (divider, _) =
                    ui.allocate_exact_size(egui::vec2(1.0, 38.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    divider.translate(egui::vec2(0.0, 8.0)),
                    0.0,
                    theme::line(),
                );
                ui.add_space(8.0);
                machine_badge(
                    ui,
                    brand_texture.as_ref(),
                    &machine_name,
                    &machine_model,
                    &cpu_name,
                    uptime,
                );
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let pause_response = ui
                    .add(
                        egui::Button::new("")
                            .min_size(egui::vec2(36.0, 36.0))
                            .corner_radius(egui::CornerRadius::same(18)),
                    )
                    .on_hover_text(if self.is_paused {
                        "Resume updates"
                    } else {
                        "Pause updates"
                    });
                paint_pause_icon(ui.painter(), pause_response.rect.center(), self.is_paused);
                if pause_response.clicked() {
                    self.is_paused = !self.is_paused;
                    self.paused.store(self.is_paused, Ordering::Relaxed);
                }

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    egui::Frame::new()
                        .fill(theme::sidebar())
                        .corner_radius(egui::CornerRadius::same(18))
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 1.0;
                                for seconds in [0.5_f32, 1.0, 2.0, 5.0] {
                                    let label = if seconds == 0.5 {
                                        "0.5s".to_string()
                                    } else {
                                        format!("{seconds:.0}s")
                                    };
                                    let selected = (self.refresh_seconds - seconds).abs() < 0.01;
                                    let button = egui::Button::new(
                                        RichText::new(label).size(12.0).color(if selected {
                                            theme::ink()
                                        } else {
                                            theme::secondary()
                                        }),
                                    )
                                    .min_size(egui::vec2(42.0, 28.0))
                                    .corner_radius(egui::CornerRadius::same(15))
                                    .fill(if selected {
                                        theme::surface()
                                    } else {
                                        egui::Color32::TRANSPARENT
                                    });
                                    if ui.add(button).clicked() {
                                        self.refresh_seconds = seconds;
                                        self.interval_ms
                                            .store((seconds * 1000.0) as u64, Ordering::Relaxed);
                                    }
                                }
                            });
                        });
                });

                let theme_response = ui
                    .add(
                        egui::Button::new("")
                            .min_size(egui::vec2(36.0, 36.0))
                            .corner_radius(egui::CornerRadius::same(18)),
                    )
                    .on_hover_text(if self.is_dark_mode {
                        "Switch to light"
                    } else {
                        "Switch to dark"
                    });
                paint_theme_icon(
                    ui.painter(),
                    theme_response.rect.center(),
                    self.is_dark_mode,
                );
                if theme_response.clicked() {
                    self.is_dark_mode = !self.is_dark_mode;
                    theme::apply(ui.ctx(), self.is_dark_mode);
                }
            });
        });
    }
    fn show_confirmations(&mut self, ctx: &egui::Context) {
        if let Some((pid, name)) = self.pending_kill.clone() {
            egui::Window::new("End process?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("End {name} (PID {pid})? Unsaved work may be lost."));
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.pending_kill = None;
                        }
                        if ui.button("End process").clicked() {
                            self.end_process(pid);
                        }
                    });
                });
        }
        if self.pending_temp_cleanup {
            egui::Window::new("Clean temporary files?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Only the current account's Temp folder will be cleaned. Locked items are skipped.");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.pending_temp_cleanup = false;
                        }
                        if ui.button("Clean files").clicked() {
                            self.start_temp_cleanup();
                        }
                    });
                });
        }
    }
}

fn machine_badge(
    ui: &mut egui::Ui,
    brand_texture: Option<&egui::TextureHandle>,
    machine_name: &str,
    machine_model: &str,
    cpu_name: &str,
    uptime_seconds: u64,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(58.0, 48.0), egui::Sense::hover());
        let screen = egui::Rect::from_min_size(
            egui::pos2(icon_rect.left() + 8.0, icon_rect.top() + 2.0),
            egui::vec2(42.0, 31.0),
        );
        let painter = ui.painter();
        painter.rect_filled(
            screen,
            egui::CornerRadius::same(5),
            egui::Color32::from_rgb(29, 32, 38),
        );
        painter.rect_stroke(
            screen,
            egui::CornerRadius::same(5),
            Stroke::new(1.5, theme::secondary()),
            egui::StrokeKind::Inside,
        );
        if let Some(texture) = brand_texture {
            painter.image(
                texture.id(),
                screen.shrink2(egui::vec2(11.0, 7.0)),
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        painter.line_segment(
            [
                egui::pos2(screen.left() - 4.0, screen.bottom() + 3.0),
                egui::pos2(screen.right() + 4.0, screen.bottom() + 3.0),
            ],
            Stroke::new(2.0, theme::secondary()),
        );
        painter.line_segment(
            [
                egui::pos2(screen.left() + 10.0, screen.bottom() + 5.0),
                egui::pos2(screen.right() - 10.0, screen.bottom() + 5.0),
            ],
            Stroke::new(1.5, theme::secondary()),
        );

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add_space(4.0);
            ui.label(
                RichText::new(machine_name)
                    .size(14.0)
                    .strong()
                    .color(theme::ink()),
            );
            ui.label(
                RichText::new(format!(
                    "Uptime: {}",
                    crate::views::overview_page::format_duration(uptime_seconds)
                ))
                .size(11.0)
                .color(theme::muted()),
            );
        });
        ui.add_space(9.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add_space(4.0);
            ui.label(
                RichText::new(machine_model)
                    .size(14.0)
                    .strong()
                    .color(theme::ink()),
            );
            ui.label(RichText::new(cpu_name).size(11.0).color(theme::muted()));
        });
    });
}

impl eframe::App for KomtrApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_workers();
        if self.brand_texture.is_none() {
            let icon = egui::ColorImage::from_rgba_unmultiplied(
                [256, 256],
                include_bytes!("../../../Resources/KomtrIcon.rgba"),
            );
            self.brand_texture = Some(ui.ctx().load_texture(
                "komtr-brand-icon",
                icon,
                egui::TextureOptions::LINEAR,
            ));
        }
        self.show_sidebar(ui);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(theme::background())
                    .inner_margin(egui::Margin {
                        left: 26,
                        right: 24,
                        top: 14,
                        bottom: 20,
                    }),
            )
            .show(ui, |ui| {
                self.show_header(ui);
                ui.add_space(14.0);
                egui::Frame::default()
                    .fill(theme::background())
                    .show(ui, |ui| crate::views::show_page(ui, self));
            });

        let ctx = ui.ctx();
        self.show_confirmations(ctx);
        ctx.request_repaint_after(Duration::from_millis(180));
    }
}

fn push_history(history: &mut Vec<f32>, value: f32) {
    history.push(value.max(0.0));
    if history.len() > 60 {
        history.remove(0);
    }
}

fn paint_pause_icon(painter: &egui::Painter, center: egui::Pos2, is_paused: bool) {
    let color = theme::ink();
    if is_paused {
        let points = vec![
            egui::pos2(center.x - 4.0, center.y - 6.0),
            egui::pos2(center.x + 6.0, center.y),
            egui::pos2(center.x - 4.0, center.y + 6.0),
        ];
        painter.add(egui::Shape::convex_polygon(
            points,
            color,
            Stroke::new(0.0, color),
        ));
    } else {
        painter.rect_filled(
            egui::Rect::from_center_size(
                egui::pos2(center.x - 3.0, center.y),
                egui::vec2(3.0, 12.0),
            ),
            egui::CornerRadius::same(1),
            color,
        );
        painter.rect_filled(
            egui::Rect::from_center_size(
                egui::pos2(center.x + 3.0, center.y),
                egui::vec2(3.0, 12.0),
            ),
            egui::CornerRadius::same(1),
            color,
        );
    }
}

fn paint_theme_icon(painter: &egui::Painter, center: egui::Pos2, show_sun: bool) {
    let color = theme::ink();
    if show_sun {
        painter.circle_filled(center, 4.0, color);
        for index in 0..8 {
            let angle = std::f32::consts::TAU * index as f32 / 8.0;
            let direction = egui::vec2(angle.cos(), angle.sin());
            painter.line_segment(
                [center + direction * 7.0, center + direction * 10.0],
                Stroke::new(1.6, color),
            );
        }
    } else {
        let surface = theme::surface();
        painter.circle_filled(center + egui::vec2(-1.0, 1.0), 8.0, color);
        painter.circle_filled(center + egui::vec2(3.0, -3.0), 8.0, surface);
    }
}
