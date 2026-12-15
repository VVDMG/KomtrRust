#[derive(Clone, Debug, Default)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub executable: String,
}

#[derive(Clone, Debug, Default)]
pub struct DriveEntry {
    pub mount_point: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

impl DriveEntry {
    pub fn used_percent(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.total_bytes.saturating_sub(self.free_bytes) as f64 * 100.0
                / self.total_bytes as f64) as f32
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct NetworkEntry {
    pub name: String,
    pub state: String,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
    pub download_rate: f64,
    pub upload_rate: f64,
}

#[derive(Clone, Debug, Default)]
pub struct DisplayAdapter {
    pub name: String,
    pub connected: bool,
}

#[derive(Clone, Debug)]
pub struct MonitorSnapshot {
    pub machine_name: String,
    pub machine_model: String,
    pub cpu_name: String,
    pub os_version: String,
    pub architecture: String,
    pub uptime_seconds: u64,
    pub cpu_percent: f32,
    pub memory_total: u64,
    pub memory_used: u64,
    pub processes: Vec<ProcessEntry>,
    pub drives: Vec<DriveEntry>,
    pub networks: Vec<NetworkEntry>,
    pub adapters: Vec<DisplayAdapter>,
    pub download_rate: f64,
    pub upload_rate: f64,
    pub ac_line_status: u8,
    pub battery_percent: u8,
    pub battery_seconds_remaining: u32,
    pub gpu_percent: Option<f32>,
}

impl Default for MonitorSnapshot {
    fn default() -> Self {
        Self {
            machine_name: "Reading this PC…".into(),
            machine_model: "Reading model…".into(),
            cpu_name: "Reading processor…".into(),
            os_version: "Reading Windows…".into(),
            architecture: std::env::consts::ARCH.into(),
            uptime_seconds: 0,
            cpu_percent: 0.0,
            memory_total: 0,
            memory_used: 0,
            processes: Vec::new(),
            drives: Vec::new(),
            networks: Vec::new(),
            adapters: Vec::new(),
            download_rate: 0.0,
            upload_rate: 0.0,
            ac_line_status: 255,
            battery_percent: 255,
            battery_seconds_remaining: u32::MAX,
            gpu_percent: None,
        }
    }
}

impl MonitorSnapshot {
    pub fn memory_percent(&self) -> f32 {
        if self.memory_total == 0 {
            0.0
        } else {
            (self.memory_used as f64 * 100.0 / self.memory_total as f64) as f32
        }
    }

    pub fn primary_drive(&self) -> Option<&DriveEntry> {
        self.drives.first()
    }

    pub fn primary_drive_name(&self) -> &str {
        self.primary_drive()
            .map(|d| d.mount_point.as_str())
            .unwrap_or("—")
    }

    pub fn primary_drive_total_label(&self) -> String {
        self.primary_drive()
            .map(|d| crate::design::components::format_bytes(d.total_bytes as f64))
            .unwrap_or_else(|| "—".into())
    }

    pub fn primary_drive_used_percent(&self) -> f32 {
        self.primary_drive()
            .map(DriveEntry::used_percent)
            .unwrap_or_default()
    }
}
