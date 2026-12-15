use sysinfo::System;

pub fn values(system: &System) -> (u64, u64) {
    (system.total_memory(), system.used_memory())
}
