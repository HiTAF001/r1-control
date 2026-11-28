//! Minimal HID access: feature report send/receive and input report reads.
//! Windows: SetupAPI + hid.dll. Linux: /dev/hidraw* + HIDIOC*FEATURE ioctl. No C dependencies.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use self::linux::*;

#[derive(Clone, Debug)]
pub struct DeviceInfo {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    /// USB interface number (-1 if unknown)
    pub interface: i32,
    /// Top-level usage page (0 if unknown, e.g. on Linux)
    pub usage_page: u16,
}
