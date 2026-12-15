use sysinfo::System;

use crate::model::monitor::ProcessEntry;

pub fn list(system: &System) -> Vec<ProcessEntry> {
    let cpu_count = system.cpus().len().max(1) as f32;
    let mut processes: Vec<_> = system
        .processes()
        .values()
        .map(|process| ProcessEntry {
            pid: process.pid().as_u32(),
            name: process.name().to_string_lossy().into_owned(),
            cpu_percent: (process.cpu_usage() / cpu_count).clamp(0.0, 100.0),
            memory_bytes: process.memory(),
            executable: process
                .exe()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
        })
        .collect();
    processes.sort_by(|a, b| {
        b.cpu_percent
            .total_cmp(&a.cpu_percent)
            .then(b.memory_bytes.cmp(&a.memory_bytes))
    });
    processes
}
