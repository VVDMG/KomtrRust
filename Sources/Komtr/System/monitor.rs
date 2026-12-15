use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

use crate::{
    model::monitor::MonitorSnapshot,
    system::{cpu, disk, gpu, hardware, memory, network, power, processes},
};

pub struct MonitorService {
    system: System,
    disks: Disks,
    networks: Networks,
    gpu: gpu::GpuReader,
    machine_name: String,
    machine_model: String,
    previous_sample: Instant,
}

impl MonitorService {
    pub fn new() -> Self {
        let mut system =
            System::new_all().expect("Could not initialize Windows system information");
        system.refresh_processes(ProcessesToUpdate::All, true);
        let disks = Disks::new_with_refreshed_list()
            .unwrap_or_else(|_| Disks::new().expect("Could not initialize disk information"));
        let networks = Networks::new_with_refreshed_list()
            .unwrap_or_else(|_| Networks::new().expect("Could not initialize network information"));
        let gpu = gpu::GpuReader::new();
        let machine_name = System::host_name().unwrap_or_else(|_| "This PC".into());
        let machine_model = hardware::machine_model();
        Self {
            system,
            disks,
            networks,
            gpu,
            machine_name,
            machine_model,
            previous_sample: Instant::now(),
        }
    }

    pub fn sample(&mut self) -> MonitorSnapshot {
        let now = Instant::now();
        let elapsed = now
            .duration_since(self.previous_sample)
            .max(Duration::from_millis(1));
        self.previous_sample = now;

        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.system.refresh_processes(ProcessesToUpdate::All, true);
        self.disks.refresh(true);
        self.networks.refresh(true);

        let (download_rate, upload_rate, network_entries) = {
            let (entries, down, up) = network::list(&self.networks, elapsed);
            (down, up, entries)
        };
        let (memory_total, memory_used) = memory::values(&self.system);
        let (ac_line_status, battery_percent, battery_seconds_remaining) = power::read();
        let gpu_percent = self.gpu.sample();

        MonitorSnapshot {
            machine_name: self.machine_name.clone(),
            machine_model: self.machine_model.clone(),
            cpu_name: cpu::name(&self.system),
            os_version: System::long_os_version().unwrap_or_else(|_| "Windows".into()),
            architecture: System::cpu_arch(),
            uptime_seconds: System::uptime().unwrap_or_default(),
            cpu_percent: cpu::usage(&self.system),
            memory_total,
            memory_used,
            processes: processes::list(&self.system),
            drives: disk::list(&self.disks),
            networks: network_entries,
            adapters: hardware::display_adapters(),
            download_rate,
            upload_rate,
            ac_line_status,
            battery_percent,
            battery_seconds_remaining,
            gpu_percent,
        }
    }
}
