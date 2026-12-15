use sysinfo::Disks;

use crate::model::monitor::DriveEntry;

pub fn list(disks: &Disks) -> Vec<DriveEntry> {
    let mut result: Vec<_> = disks
        .iter()
        .filter(|disk| disk.total_space() > 0)
        .map(|disk| {
            let mount_point = disk.mount_point().to_string_lossy().into_owned();
            DriveEntry {
                mount_point,
                file_system: disk.file_system().to_string_lossy().into_owned(),
                total_bytes: disk.total_space(),
                free_bytes: disk.available_space(),
            }
        })
        .collect();
    result.sort_by(|a, b| {
        a.mount_point
            .to_lowercase()
            .cmp(&b.mount_point.to_lowercase())
    });
    result
}
