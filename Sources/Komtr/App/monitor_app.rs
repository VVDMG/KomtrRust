use std::{
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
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
    pub network_history: Vec<f32>,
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
    last_updated: Instant,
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
            network_history: Vec::new(),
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
            last_updated: Instant::now(),
        };
        app.start_temp_measure();
        app
    }

    fn poll_workers(&mut self) {
        while let Ok(snapshot) = self.snapshot_rx.try_recv() {
            self.snapshot = snapshot;
            self.last_updated = Instant::now();
            push_history(&mut self.cpu_history, self.snapshot.cpu_percent);
            push_history(&mut self.memory_history, self.snapshot.memory_percent());
            push_history(
                &mut self.network_history,
                (self.snapshot.download_rate + self.snapshot.upload_rate) as f32,
            );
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
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.selected_page.title())
                    .size(27.0)
                    .color(theme::ink()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let pause_label = if self.is_paused { "Resume" } else { "Pause" };
                if ui
                    .add(
                        egui::Button::new(RichText::new(pause_label).size(15.0))
                            .corner_radius(egui::CornerRadius::same(10)),
                    )
                    .clicked()
                {
                    self.is_paused = !self.is_paused;
                    self.paused.store(self.is_paused, Ordering::Relaxed);
                }

                let theme_label = if self.is_dark_mode { "Light" } else { "Dark" };
                if ui.button(theme_label).clicked() {
                    self.is_dark_mode = !self.is_dark_mode;
                    theme::apply(ui.ctx(), self.is_dark_mode);
                }

                egui::ComboBox::from_id_salt("refresh-interval")
                    .width(56.0)
                    .selected_text(format!("{:.1}s", self.refresh_seconds))
                    .show_ui(ui, |ui| {
                        for seconds in [0.5_f32, 1.0, 2.0, 5.0] {
                            if ui
                                .selectable_value(
                                    &mut self.refresh_seconds,
                                    seconds,
                                    format!("{seconds:.1}s"),
                                )
                                .changed()
                            {
                                self.interval_ms
                                    .store((seconds * 1000.0) as u64, Ordering::Relaxed);
                            }
                        }
                    });
                ui.label(RichText::new("Update").size(11.0).color(theme::muted()));

                ui.horizontal(|ui| {
                    let (dot, _) =
                        ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 3.5, theme::green());
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&self.snapshot.machine_name)
                                .size(11.0)
                                .strong(),
                        );
                        let age = self.last_updated.elapsed().as_secs();
                        ui.label(
                            RichText::new(format!("Updated {age}s ago"))
                                .size(10.0)
                                .color(theme::muted()),
                        );
                    });
                });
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
