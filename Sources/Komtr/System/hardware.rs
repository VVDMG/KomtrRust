use crate::model::monitor::DisplayAdapter;

pub fn machine_model() -> String {
    use sysinfo::Product;

    let manufacturer = Product::vendor_name().unwrap_or_default().trim().to_owned();
    let model = Product::name().unwrap_or_default().trim().to_owned();
    let is_generic = |value: &str| {
        let lower = value.to_ascii_lowercase();
        value.is_empty()
            || lower.contains("to be filled")
            || lower.contains("system product name")
            || lower == "default string"
            || lower == "none"
    };

    match (is_generic(&manufacturer), is_generic(&model)) {
        (false, false) if model.starts_with(&manufacturer) => model,
        (false, false) => format!("{manufacturer} {model}"),
        (true, false) => model,
        (false, true) => manufacturer,
        (true, true) => "Windows PC".into(),
    }
}

#[cfg(windows)]
#[repr(C)]
struct DisplayDeviceW {
    cb: u32,
    device_name: [u16; 32],
    device_string: [u16; 128],
    state_flags: u32,
    device_id: [u16; 128],
    device_key: [u16; 128],
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn EnumDisplayDevicesW(
        device: *const u16,
        index: u32,
        display: *mut DisplayDeviceW,
        flags: u32,
    ) -> i32;
}

#[cfg(windows)]
pub fn display_adapters() -> Vec<DisplayAdapter> {
    let mut adapters = Vec::new();
    for index in 0..64 {
        let mut display = DisplayDeviceW {
            cb: std::mem::size_of::<DisplayDeviceW>() as u32,
            device_name: [0; 32],
            device_string: [0; 128],
            state_flags: 0,
            device_id: [0; 128],
            device_key: [0; 128],
        };
        if unsafe { EnumDisplayDevicesW(std::ptr::null(), index, &mut display, 0) } == 0 {
            break;
        }
        let name = wide_string(&display.device_string);
        if !name.is_empty() {
            adapters.push(DisplayAdapter {
                name,
                connected: display.state_flags & 0x1 != 0,
            });
        }
    }
    adapters
}

#[cfg(windows)]
fn wide_string(value: &[u16]) -> String {
    let end = value.iter().position(|c| *c == 0).unwrap_or(value.len());
    String::from_utf16_lossy(&value[..end])
}

#[cfg(not(windows))]
pub fn display_adapters() -> Vec<DisplayAdapter> {
    Vec::new()
}
