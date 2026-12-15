use std::collections::HashMap;

#[cfg(windows)]
use std::{ffi::c_void, mem::size_of, slice};

#[cfg(windows)]
const PDH_MORE_DATA: u32 = 0x8000_07D2;
#[cfg(windows)]
const PDH_FMT_DOUBLE: u32 = 0x0000_0200;

#[cfg(windows)]
#[repr(C)]
union PdhFormattedValue {
    long_value: i32,
    double_value: f64,
    large_value: i64,
    ansi_string_value: *const i8,
    wide_string_value: *const u16,
}

#[cfg(windows)]
#[repr(C)]
struct PdhCounterValue {
    status: u32,
    value: PdhFormattedValue,
}

#[cfg(windows)]
#[repr(C)]
struct PdhCounterValueItemW {
    name: *mut u16,
    value: PdhCounterValue,
}

#[cfg(windows)]
#[link(name = "pdh")]
unsafe extern "system" {
    fn PdhOpenQueryW(data_source: *const u16, user_data: usize, query: *mut *mut c_void) -> u32;
    fn PdhAddEnglishCounterW(
        query: *mut c_void,
        counter_path: *const u16,
        user_data: usize,
        counter: *mut *mut c_void,
    ) -> u32;
    fn PdhCollectQueryData(query: *mut c_void) -> u32;
    fn PdhGetFormattedCounterArrayW(
        counter: *mut c_void,
        format: u32,
        buffer_size: *mut u32,
        item_count: *mut u32,
        items: *mut PdhCounterValueItemW,
    ) -> u32;
    fn PdhCloseQuery(query: *mut c_void) -> u32;
}

/// Samples the Windows GPU Engine performance counter. PDH is part of Windows,
/// so this does not require a vendor-specific GPU SDK or a background process.
pub struct GpuReader {
    #[cfg(windows)]
    query: *mut c_void,
    #[cfg(windows)]
    counter: *mut c_void,
}

impl GpuReader {
    pub fn new() -> Self {
        #[cfg(windows)]
        {
            let mut query = std::ptr::null_mut();
            let open_status = unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) };
            if open_status != 0 || query.is_null() {
                return Self {
                    query: std::ptr::null_mut(),
                    counter: std::ptr::null_mut(),
                };
            }

            let path: Vec<u16> = r"\GPU Engine(*)\Utilization Percentage"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let mut counter = std::ptr::null_mut();
            let add_status =
                unsafe { PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) };
            if add_status != 0 || counter.is_null() {
                unsafe { PdhCloseQuery(query) };
                return Self {
                    query: std::ptr::null_mut(),
                    counter: std::ptr::null_mut(),
                };
            }

            // Prime the counter so the first UI sample has a previous data point.
            unsafe { PdhCollectQueryData(query) };
            Self { query, counter }
        }

        #[cfg(not(windows))]
        Self {}
    }

    pub fn sample(&mut self) -> Option<f32> {
        #[cfg(windows)]
        {
            if self.query.is_null() || self.counter.is_null() {
                return None;
            }

            if unsafe { PdhCollectQueryData(self.query) } != 0 {
                return None;
            }

            let mut buffer_size = 0u32;
            let mut item_count = 0u32;
            let first_status = unsafe {
                PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut buffer_size,
                    &mut item_count,
                    std::ptr::null_mut(),
                )
            };
            if first_status != PDH_MORE_DATA || buffer_size == 0 || item_count == 0 {
                return None;
            }

            let word_count = (buffer_size as usize).div_ceil(size_of::<usize>());
            let mut storage = vec![0usize; word_count];
            let status = unsafe {
                PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut buffer_size,
                    &mut item_count,
                    storage.as_mut_ptr().cast(),
                )
            };
            if status != 0
                || item_count == 0
                || item_count as usize > buffer_size as usize / size_of::<PdhCounterValueItemW>()
            {
                return None;
            }

            let items = unsafe {
                slice::from_raw_parts(
                    storage.as_ptr().cast::<PdhCounterValueItemW>(),
                    item_count as usize,
                )
            };
            let mut engine_usage: HashMap<String, f64> = HashMap::new();

            for item in items {
                // PDH status 0 and 1 both mean valid data (VALID_DATA / NEW_DATA).
                if item.value.status > 1 || item.name.is_null() {
                    continue;
                }
                let value = unsafe { item.value.value.double_value };
                if !value.is_finite() || value < 0.0 {
                    continue;
                }

                let name = unsafe { wide_ptr_to_string(item.name) };
                if name.is_empty() {
                    continue;
                }
                let engine_key = match name.split_once("_luid_") {
                    Some((_, suffix)) => {
                        let engine = suffix
                            .split_once("_engtype_")
                            .map_or(suffix, |(engine, _)| engine);
                        format!("luid_{engine}")
                    }
                    None => name,
                };
                *engine_usage.entry(engine_key).or_default() += value;
            }

            // The busiest engine is the most useful single percentage for a
            // sidebar summary, and remains bounded when multiple processes share it.
            engine_usage
                .values()
                .copied()
                .max_by(f64::total_cmp)
                .map(|usage| usage.clamp(0.0, 100.0) as f32)
        }

        #[cfg(not(windows))]
        None
    }
}

#[cfg(windows)]
impl Drop for GpuReader {
    fn drop(&mut self) {
        if !self.query.is_null() {
            unsafe { PdhCloseQuery(self.query) };
            self.query = std::ptr::null_mut();
            self.counter = std::ptr::null_mut();
        }
    }
}

#[cfg(windows)]
unsafe fn wide_ptr_to_string(value: *const u16) -> String {
    let mut length = 0usize;
    while unsafe { *value.add(length) } != 0 {
        length += 1;
    }
    String::from_utf16_lossy(unsafe { slice::from_raw_parts(value, length) })
}
