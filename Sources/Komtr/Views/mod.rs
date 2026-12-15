pub mod about_settings_pages;
pub mod apps_page;
pub mod cleanup_page;
pub mod cpu_page;
pub mod disk_page;
pub mod gpu_power_pages;
pub mod machine_badge;
pub mod memory_page;
pub mod network_page;
pub mod overview_page;
pub mod processes_page;
pub mod storage_map_page;

use crate::{app::monitor_app::KomtrApp, model::settings::PageId};
use eframe::egui;

pub fn show_page(ui: &mut egui::Ui, app: &mut KomtrApp) {
    egui::ScrollArea::vertical().show(ui, |ui| match app.selected_page {
        PageId::Overview => overview_page::show(ui, app),
        PageId::Cpu => cpu_page::show(ui, app),
        PageId::Memory => memory_page::show(ui, app),
        PageId::Disk => disk_page::show(ui, app),
        PageId::Network => network_page::show(ui, app),
        PageId::Graphics => gpu_power_pages::show_graphics(ui, app),
        PageId::Power => gpu_power_pages::show_power(ui, app),
        PageId::Processes => processes_page::show(ui, app),
        PageId::Apps => apps_page::show(ui, app),
        PageId::Cleanup => cleanup_page::show(ui, app),
        PageId::Storage => storage_map_page::show(ui, app),
        PageId::ThisPc => machine_badge::show(ui, app),
        PageId::Settings => about_settings_pages::show_settings(ui, app),
    });
}
