#[derive(Clone, Debug)]
pub struct InstalledApp {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub installed: String,
    pub size: String,
}

#[cfg(windows)]
pub fn installed_apps() -> Vec<InstalledApp> {
    use std::collections::BTreeMap;
    use winreg::{
        RegKey,
        enums::{
            HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
        },
    };

    let mut apps = BTreeMap::<String, InstalledApp>::new();
    read_hive(&RegKey::predef(HKEY_CURRENT_USER), KEY_READ, &mut apps);
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    read_hive(&machine, KEY_READ | KEY_WOW64_64KEY, &mut apps);
    read_hive(&machine, KEY_READ | KEY_WOW64_32KEY, &mut apps);
    apps.into_values().collect()
}

#[cfg(windows)]
fn read_hive(
    root: &winreg::RegKey,
    flags: u32,
    apps: &mut std::collections::BTreeMap<String, InstalledApp>,
) {
    use winreg::enums::KEY_READ;

    let Ok(uninstall) = root.open_subkey_with_flags(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        flags | KEY_READ,
    ) else {
        return;
    };
    for subkey_name in uninstall.enum_keys().flatten() {
        let Ok(key) = uninstall.open_subkey_with_flags(subkey_name, KEY_READ) else {
            continue;
        };
        let name: String = key.get_value("DisplayName").unwrap_or_default();
        if name.trim().is_empty()
            || key
                .get_value::<u32, _>("SystemComponent")
                .unwrap_or_default()
                == 1
            || key.get_value::<u32, _>("NoDisplay").unwrap_or_default() == 1
        {
            continue;
        }
        let size_kb = key.get_value::<u32, _>("EstimatedSize").unwrap_or_default();
        let size = if size_kb == 0 {
            "—".into()
        } else {
            crate::design::components::format_bytes(size_kb as f64 * 1024.0)
        };
        let entry = InstalledApp {
            name: name.clone(),
            version: key
                .get_value("DisplayVersion")
                .unwrap_or_else(|_| "—".into()),
            publisher: key.get_value("Publisher").unwrap_or_else(|_| "—".into()),
            installed: key.get_value("InstallDate").unwrap_or_else(|_| "—".into()),
            size,
        };
        apps.entry(name.to_lowercase()).or_insert(entry);
    }
}

#[cfg(not(windows))]
pub fn installed_apps() -> Vec<InstalledApp> {
    Vec::new()
}
