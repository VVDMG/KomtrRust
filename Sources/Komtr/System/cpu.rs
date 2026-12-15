use sysinfo::System;

pub fn usage(system: &System) -> f32 {
    let cpus = system.cpus();
    if cpus.is_empty() {
        0.0
    } else {
        (cpus.iter().map(|cpu| cpu.usage()).sum::<f32>() / cpus.len() as f32).clamp(0.0, 100.0)
    }
}

pub fn name(system: &System) -> String {
    system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Processor name unavailable".into())
}
