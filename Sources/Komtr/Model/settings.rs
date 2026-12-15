#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageSection {
    Monitor,
    Manage,
    System,
}

impl PageSection {
    pub const ALL: [Self; 3] = [Self::Monitor, Self::Manage, Self::System];

    pub fn title(self) -> &'static str {
        match self {
            Self::Monitor => "MONITOR",
            Self::Manage => "MANAGE",
            Self::System => "SYSTEM",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Overview,
    Cpu,
    Memory,
    Disk,
    Network,
    Graphics,
    Power,
    Processes,
    Apps,
    Cleanup,
    Storage,
    ThisPc,
    Settings,
}

impl PageId {
    pub const ALL: [Self; 13] = [
        Self::Overview,
        Self::Cpu,
        Self::Memory,
        Self::Disk,
        Self::Network,
        Self::Graphics,
        Self::Power,
        Self::Processes,
        Self::Apps,
        Self::Cleanup,
        Self::Storage,
        Self::ThisPc,
        Self::Settings,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Disk => "Disk",
            Self::Network => "Network",
            Self::Graphics => "Graphics",
            Self::Power => "Power",
            Self::Processes => "Processes",
            Self::Apps => "Apps",
            Self::Cleanup => "Cleanup",
            Self::Storage => "Storage Map",
            Self::ThisPc => "This PC",
            Self::Settings => "Settings",
        }
    }

    pub fn section(self) -> PageSection {
        match self {
            Self::Overview
            | Self::Cpu
            | Self::Memory
            | Self::Disk
            | Self::Network
            | Self::Graphics
            | Self::Power => PageSection::Monitor,
            Self::Processes | Self::Apps | Self::Cleanup | Self::Storage => PageSection::Manage,
            Self::ThisPc | Self::Settings => PageSection::System,
        }
    }
}
