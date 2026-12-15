use std::{fs, io, path::Path};

#[derive(Clone, Debug)]
pub struct StorageItem {
    pub name: String,
    pub bytes: u64,
    pub path: Option<String>,
    pub is_directory: bool,
}

pub fn measure_child_directories(path: &str) -> io::Result<Vec<StorageItem>> {
    let root = Path::new(path);
    if !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Folder does not exist",
        ));
    }
    let mut items = Vec::new();
    for entry in fs::read_dir(root)? {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            continue;
        }
        let is_directory = metadata.is_dir();
        let bytes = if is_directory {
            measure_directory(&path).unwrap_or_default()
        } else if metadata.is_file() {
            metadata.len()
        } else {
            continue;
        };
        items.push(StorageItem {
            name: entry.file_name().to_string_lossy().into_owned(),
            bytes,
            path: Some(path.to_string_lossy().into_owned()),
            is_directory,
        });
    }
    items.sort_by_key(|item| std::cmp::Reverse(item.bytes));
    if items.len() > 40 {
        let rest = items.split_off(39);
        items.push(StorageItem {
            name: format!("{} more items", rest.len()),
            bytes: rest
                .iter()
                .fold(0_u64, |total, item| total.saturating_add(item.bytes)),
            path: None,
            is_directory: false,
        });
    }
    Ok(items)
}

fn measure_directory(path: &Path) -> io::Result<u64> {
    let mut total = 0_u64;
    for entry in fs::read_dir(path)? {
        let Ok(entry) = entry else { continue };
        let child = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&child) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            total = total.saturating_add(measure_directory(&child).unwrap_or_default());
        } else {
            total = total.saturating_add(metadata.len());
        }
    }
    Ok(total)
}
