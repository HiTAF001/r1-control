use super::DeviceInfo;
use std::fs::{self, File, OpenOptions};
use std::os::unix::io::AsRawFd;

const fn ioc(dir: u64, ty: u8, nr: u8, size: usize) -> u64 {
    (dir << 30) | ((size as u64) << 16) | ((ty as u64) << 8) | nr as u64
}
const IOC_RW: u64 = 3;
fn hidiocsfeature(len: usize) -> u64 { ioc(IOC_RW, b'H', 0x06, len) }
fn hidiocgfeature(len: usize) -> u64 { ioc(IOC_RW, b'H', 0x07, len) }

/// Lists /dev/hidraw* nodes. On Linux there is one node per USB interface.
pub fn enumerate(vid: u16) -> Vec<DeviceInfo> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir("/sys/class/hidraw") else { return out };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let dev = e.path().join("device");
        let Ok(uevent) = fs::read_to_string(dev.join("uevent")) else { continue };
        let Some(id) = uevent.lines().find_map(|l| l.strip_prefix("HID_ID=")) else { continue };
        // HID_ID=0003:00001D57:0000FA60
        let parts: Vec<&str> = id.split(':').collect();
        if parts.len() != 3 { continue }
        let (Ok(v), Ok(p)) = (u32::from_str_radix(parts[1], 16), u32::from_str_radix(parts[2], 16)) else { continue };
        if v as u16 != vid { continue }
        // .../1-2:1.2/0003:1D57:FA60.0007 -> interface 2
        let interface = fs::canonicalize(&dev).ok()
            .and_then(|real| real.parent().map(|x| x.to_string_lossy().to_string()))
            .and_then(|s| s.rsplit('.').next().and_then(|n| n.parse::<i32>().ok()))
            .unwrap_or(-1);
        out.push(DeviceInfo { path: format!("/dev/{name}"), vid: v as u16, pid: p as u16, interface, usage_page: 0 });
    }
    out
}

pub struct Device {
    f: File,
}

impl Device {
    pub fn open(info: &DeviceInfo) -> Result<Self, String> {
        OpenOptions::new().read(true).write(true).open(&info.path)
            .map(|f| Self { f })
            .map_err(|e| format!("{} açılamadı: {e} (udev kuralını kurdunuz mu?)", info.path))
    }

    pub fn send_feature(&self, data: &[u8]) -> Result<(), String> {
        let mut buf = data.to_vec();
        let r = unsafe { libc::ioctl(self.f.as_raw_fd(), hidiocsfeature(buf.len()) as _, buf.as_mut_ptr()) };
        if r < 0 { return Err(format!("SetFeature {:02x}: {}", data[0], std::io::Error::last_os_error())) }
        Ok(())
    }

    pub fn get_feature(&self, rid: u8, len: usize) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; len];
        buf[0] = rid;
        let r = unsafe { libc::ioctl(self.f.as_raw_fd(), hidiocgfeature(len) as _, buf.as_mut_ptr()) };
        if r < 0 { return Err(format!("GetFeature {rid:02x}: {}", std::io::Error::last_os_error())) }
        Ok(buf)
    }

    pub fn read_timeout(&self, len: usize, timeout_ms: u32) -> Result<Option<Vec<u8>>, String> {
        let mut pfd = libc::pollfd { fd: self.f.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        let r = unsafe { libc::poll(&mut pfd, 1, timeout_ms as i32) };
        if r < 0 { return Err(std::io::Error::last_os_error().to_string()) }
        if r == 0 { return Ok(None) }
        let mut buf = vec![0u8; len.max(64)];
        let n = unsafe { libc::read(self.f.as_raw_fd(), buf.as_mut_ptr() as *mut _, buf.len()) };
        if n < 0 { return Err(std::io::Error::last_os_error().to_string()) }
        buf.truncate(n as usize);
        Ok(Some(buf))
    }
}

/// Bluetooth connection state is not checked on Linux yet.
pub fn ble_connected(_prefix: &str) -> bool { false }
