use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};

enum Slot {
    Pending,
    Missing,
    Ready(TextureHandle),
}

struct Cache {
    slots: HashMap<String, Slot>,
    tx: Sender<String>,
    rx: Receiver<(String, Option<ColorImage>)>,
}

fn cache(ctx: &Context) -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let (tx, jobs) = channel::<String>();
        let (done, rx) = channel::<(String, Option<ColorImage>)>();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("komtr-process-icons".into())
            .spawn(move || {
                while let Ok(path) = jobs.recv() {
                    let image = extract(&path, 64);
                    if done.send((path, image)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
            .expect("Could not start the process icon worker");
        Mutex::new(Cache {
            slots: HashMap::new(),
            tx,
            rx,
        })
    })
}

pub fn texture(ctx: &Context, executable: &str) -> Option<TextureHandle> {
    if executable.trim().is_empty() || !cfg!(windows) {
        return None;
    }

    let mut cache = cache(ctx).lock().ok()?;
    while let Ok((path, image)) = cache.rx.try_recv() {
        let slot = match image {
            Some(image) => Slot::Ready(ctx.load_texture(
                format!("process-icon:{path}"),
                image,
                TextureOptions::LINEAR,
            )),
            None => Slot::Missing,
        };
        cache.slots.insert(path, slot);
    }

    let key = executable.to_ascii_lowercase();
    match cache.slots.get(&key) {
        Some(Slot::Ready(texture)) => Some(texture.clone()),
        Some(Slot::Pending | Slot::Missing) => None,
        None => {
            let _ = cache.tx.send(key.clone());
            cache.slots.insert(key, Slot::Pending);
            None
        }
    }
}

#[cfg(windows)]
fn extract(path: &str, size: u32) -> Option<ColorImage> {
    use eframe::egui::Color32;
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
        DeleteObject, GetDIBits,
    };
    use windows::Win32::UI::Shell::SHDefExtractIconW;
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
    use windows::core::HSTRING;

    unsafe {
        let mut icon = HICON::default();
        let result = SHDefExtractIconW(&HSTRING::from(path), 0, 0, Some(&mut icon), None, size);
        if result.is_err() || icon.is_invalid() {
            return None;
        }

        let mut info = ICONINFO::default();
        let has_info = GetIconInfo(icon, &mut info).is_ok();
        let mut pixels = vec![0u8; (size * size * 4) as usize];
        let mut extracted = false;

        if has_info && !info.hbmColor.is_invalid() {
            let dc = CreateCompatibleDC(None);
            let mut bitmap = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: size as i32,
                    biHeight: -(size as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            extracted = GetDIBits(
                dc,
                info.hbmColor,
                0,
                size,
                Some(pixels.as_mut_ptr().cast()),
                &mut bitmap,
                DIB_RGB_COLORS,
            ) > 0;
            let _ = DeleteDC(dc);
        }

        if !info.hbmColor.is_invalid() {
            let _ = DeleteObject(info.hbmColor.into());
        }
        if !info.hbmMask.is_invalid() {
            let _ = DeleteObject(info.hbmMask.into());
        }
        let _ = DestroyIcon(icon);

        if !extracted {
            return None;
        }

        let pixel_groups = pixels.as_chunks::<4>().0;
        let has_alpha = pixel_groups.iter().any(|pixel| pixel[3] != 0);
        let colors = pixel_groups
            .iter()
            .map(|pixel| {
                let alpha = if has_alpha { pixel[3] } else { 255 };
                Color32::from_rgba_unmultiplied(pixel[2], pixel[1], pixel[0], alpha)
            })
            .collect();
        Some(ColorImage::new([size as usize, size as usize], colors))
    }
}

#[cfg(not(windows))]
fn extract(_path: &str, _size: u32) -> Option<ColorImage> {
    None
}
