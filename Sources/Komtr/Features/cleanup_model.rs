use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub fn temp_root() -> PathBuf {
    env::temp_dir()
}

pub fn measure_temp() -> io::Result<u64> {
    measure_directory(&temp_root())
}

fn measure_directory(path: &Path) -> io::Result<u64> {
    let mut total = 0_u64;
    for entry in fs::read_dir(path)? {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            total = total.saturating_add(measure_directory(&path).unwrap_or_default());
        } else {
            total = total.saturating_add(metadata.len());
        }
    }
    Ok(total)
}

pub fn clear_temp() -> io::Result<(usize, u64)> {
    let root = temp_root().canonicalize()?;
    let mut files = 0_usize;
    let mut bytes = 0_u64;
    for entry in fs::read_dir(&root)? {
        let Ok(entry) = entry else { continue };
        remove_entry(&entry.path(), &root, &mut files, &mut bytes);
    }
    Ok((files, bytes))
}

fn remove_entry(path: &Path, root: &Path, files: &mut usize, bytes: &mut u64) {
    if !path.starts_with(root) {
        return;
    }
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return;
    };
    if metadata.file_type().is_symlink() {
        if fs::remove_file(path).is_ok() {
            *files += 1;
        }
    } else if metadata.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                remove_entry(&entry.path(), root, files, bytes);
            }
        }
        let _ = fs::remove_dir(path);
    } else {
        *bytes = bytes.saturating_add(metadata.len());
        if fs::remove_file(path).is_ok() {
            *files += 1;
        }
    }
}
