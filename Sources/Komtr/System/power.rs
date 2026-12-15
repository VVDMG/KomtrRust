#[repr(C)]
#[derive(Default)]
struct NativePowerStatus {
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
    system_status_flag: u8,
    battery_life_time: u32,
    battery_full_life_time: u32,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemPowerStatus(status: *mut NativePowerStatus) -> i32;
}

pub fn read() -> (u8, u8, u32) {
    #[cfg(windows)]
    {
        let mut status = NativePowerStatus::default();
        if unsafe { GetSystemPowerStatus(&mut status) } != 0 {
            return (
                status.ac_line_status,
                status.battery_life_percent,
                status.battery_life_time,
            );
        }
    }
    (255, 255, u32::MAX)
}
