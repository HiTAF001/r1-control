use super::DeviceInfo;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::HumanInterfaceDevice::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::IO::*;
use windows_sys::Win32::System::Threading::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn parse_hex_after(path: &str, key: &str) -> Option<u16> {
    let i = path.find(key)? + key.len();
    u16::from_str_radix(path.get(i..i + 4)?, 16).ok()
}

fn interface_of(path: &str) -> i32 {
    path.find("mi_")
        .and_then(|i| path.get(i + 3..i + 5))
        .and_then(|s| i32::from_str_radix(s, 16).ok())
        .unwrap_or(-1)
}

unsafe fn open_raw(path: &str, access: u32, flags: u32) -> HANDLE {
    let w = wide(path);
    CreateFileW(w.as_ptr(), access, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, flags, null_mut())
}

unsafe fn usage_page_of(path: &str) -> u16 {
    let h = open_raw(path, 0, 0);
    if h == INVALID_HANDLE_VALUE {
        return 0;
    }
    let mut pp: PHIDP_PREPARSED_DATA = zeroed();
    let mut page = 0;
    if HidD_GetPreparsedData(h, &mut pp) != 0 {
        let mut caps: HIDP_CAPS = zeroed();
        if HidP_GetCaps(pp, &mut caps) == HIDP_STATUS_SUCCESS {
            page = caps.UsagePage;
        }
        HidD_FreePreparsedData(pp);
    }
    CloseHandle(h);
    page
}

/// Lists all present HID interfaces with the given VID.
pub fn enumerate(vid: u16) -> Vec<DeviceInfo> {
    let mut out = Vec::new();
    unsafe {
        let mut guid: GUID = zeroed();
        HidD_GetHidGuid(&mut guid);
        let set = SetupDiGetClassDevsW(&guid, null(), null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        if set as isize == -1 {
            return out;
        }
        let mut idx = 0u32;
        loop {
            let mut ifd: SP_DEVICE_INTERFACE_DATA = zeroed();
            ifd.cbSize = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(set, null(), &guid, idx, &mut ifd) == 0 {
                break;
            }
            idx += 1;
            let mut buf = vec![0u64; 512];
            let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            if SetupDiGetDeviceInterfaceDetailW(set, &ifd, detail, (buf.len() * 8) as u32, null_mut(), null_mut()) == 0 {
                continue;
            }
            let p = (detail as *const u8).add(4) as *const u16;
            let mut n = 0;
            while *p.add(n) != 0 && n < 2000 {
                n += 1;
            }
            let path = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            let low = path.to_lowercase();
            let (Some(v), Some(pid)) = (parse_hex_after(&low, "vid_"), parse_hex_after(&low, "pid_")) else { continue };
            if v != vid {
                continue;
            }
            out.push(DeviceInfo {
                vid: v,
                pid,
                interface: interface_of(&low),
                usage_page: usage_page_of(&path),
                path,
            });
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}

pub struct Device {
    h: HANDLE,
    ev: HANDLE,
}

unsafe impl Send for Device {}

impl Device {
    pub fn open(info: &DeviceInfo) -> Result<Self, String> {
        unsafe {
            let h = open_raw(&info.path, GENERIC_READ | GENERIC_WRITE, FILE_FLAG_OVERLAPPED);
            if h == INVALID_HANDLE_VALUE {
                return Err(format!("cihaz açılamadı (hata {})", GetLastError()));
            }
            let ev = CreateEventW(null(), 1, 0, null());
            Ok(Self { h, ev })
        }
    }

    /// `data[0]` = report ID. Sent as 64 bytes.
    pub fn send_feature(&self, data: &[u8]) -> Result<(), String> {
        let mut buf = data.to_vec();
        unsafe {
            if HidD_SetFeature(self.h, buf.as_mut_ptr() as *mut c_void, buf.len() as u32) == 0 {
                return Err(format!("SetFeature {:02x} başarısız (hata {})", data[0], GetLastError()));
            }
        }
        Ok(())
    }

    /// `len` bytes including the report ID.
    pub fn get_feature(&self, rid: u8, len: usize) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; len];
        buf[0] = rid;
        unsafe {
            if HidD_GetFeature(self.h, buf.as_mut_ptr() as *mut c_void, len as u32) == 0 {
                return Err(format!("GetFeature {rid:02x} başarısız (hata {})", GetLastError()));
            }
        }
        Ok(buf)
    }

    /// Reads one input report; returns None on timeout.
    pub fn read_timeout(&self, len: usize, timeout_ms: u32) -> Result<Option<Vec<u8>>, String> {
        let mut buf = vec![0u8; len.max(64)];
        unsafe {
            let mut ov: OVERLAPPED = zeroed();
            ov.hEvent = self.ev;
            ResetEvent(self.ev);
            let mut got = 0u32;
            if ReadFile(self.h, buf.as_mut_ptr(), len as u32, &mut got, &mut ov) == 0 {
                let e = GetLastError();
                if e != ERROR_IO_PENDING {
                    return Err(format!("okuma hatası {e}"));
                }
                if WaitForSingleObject(self.ev, timeout_ms) != WAIT_OBJECT_0 {
                    CancelIo(self.h);
                    GetOverlappedResult(self.h, &ov, &mut got, 1);
                    return Ok(None);
                }
                if GetOverlappedResult(self.h, &ov, &mut got, 0) == 0 {
                    return Err(format!("okuma hatası {}", GetLastError()));
                }
            }
            buf.truncate(got as usize);
            Ok(Some(buf))
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.h);
            CloseHandle(self.ev);
        }
    }
}

/// Is a Bluetooth LE device whose name starts with `prefix` paired *and connected* right now?
/// (The R1 shows up as "R1mouse…" in Bluetooth mode; settings cannot be changed over Bluetooth.)
pub fn ble_connected(prefix: &str) -> bool {
    use windows_sys::Win32::Devices::Properties::{DEVPROPKEY, DEVPROPTYPE};
    // DEVPKEY_Device_FriendlyName and the Bluetooth "is connected" key
    const NAME: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };
    const CONNECTED: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0x83da6326_97a6_4088_9453_a1923f573b29), pid: 15 };
    unsafe {
        let enumerator = wide("BTHLE");
        let set = SetupDiGetClassDevsW(null(), enumerator.as_ptr(), null_mut(), DIGCF_ALLCLASSES | DIGCF_PRESENT);
        if set == INVALID_HANDLE_VALUE as HDEVINFO { return false }
        let mut found = false;
        let mut i = 0;
        loop {
            let mut dev: SP_DEVINFO_DATA = zeroed();
            dev.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, i, &mut dev) == 0 { break }
            i += 1;
            let mut ty: DEVPROPTYPE = 0;
            let mut name = [0u16; 128];
            if SetupDiGetDevicePropertyW(set, &dev, &NAME, &mut ty, name.as_mut_ptr() as *mut u8,
                                         (name.len() * 2) as u32, null_mut(), 0) == 0 { continue }
            let n = name.iter().position(|&c| c == 0).unwrap_or(name.len());
            if !String::from_utf16_lossy(&name[..n]).starts_with(prefix) { continue }
            let mut on = 0u8;
            if SetupDiGetDevicePropertyW(set, &dev, &CONNECTED, &mut ty, &mut on, 1, null_mut(), 0) != 0 && on != 0 {
                found = true;
                break;
            }
        }
        SetupDiDestroyDeviceInfoList(set);
        found
    }
}
