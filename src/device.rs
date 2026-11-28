//! High-level R1 access: find the device, read settings, write with ACK confirmation.

use crate::hid::{self, Device};
use crate::protocol::*;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub struct R1 {
    cfg: Device,
    /// Separate status collection on Windows; None on Linux (shares the same node)
    status: Option<Device>,
    pub pid: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub a: u8,
    pub b: u8,
}

impl R1 {
    pub fn open() -> Result<Self, String> {
        let list = hid::enumerate(VID);
        // R1_PID=fa61 forces one product id (debugging: talk to the cabled mouse directly)
        let forced = std::env::var("R1_PID").ok().and_then(|s| u16::from_str_radix(s.trim(), 16).ok());
        let all: Vec<_> = list.into_iter()
            .filter(|d| match forced { Some(p) => d.pid == p, None => d.pid == PID_WIRED || PIDS.contains(&d.pid) })
            .collect();
        // a cabled mouse wins: while it is on the cable the receiver has no radio link
        let wired = all.iter().any(|d| d.pid == PID_WIRED);
        let list: Vec<_> = all.into_iter().filter(|d| (d.pid == PID_WIRED) == wired).collect();
        if list.is_empty() {
            return Err("Attack Shark R1 alıcısı bulunamadı".into());
        }
        let pick = |page: u16| list.iter().find(|d| d.usage_page == page);
        let (cfg_info, status_info) = match (pick(CONFIG_USAGE_PAGE), pick(STATUS_USAGE_PAGE)) {
            (Some(c), s) => (c.clone(), s.cloned()),
            _ => {
                // Linux: no usage page; pick interface 2
                let c = list.iter().find(|d| d.interface == CONFIG_INTERFACE)
                    .ok_or("yapılandırma arayüzü (MI_02) bulunamadı")?;
                (c.clone(), None)
            }
        };
        let cfg = Device::open(&cfg_info)?;
        let status = match status_info { Some(s) => Some(Device::open(&s)?), None => None };
        Ok(Self { cfg, status, pid: cfg_info.pid })
    }

    pub fn wired(&self) -> bool { self.pid == PID_WIRED }

    /// The mouse is in Bluetooth mode (paired as "R1mouse…" and connected). No settings over Bluetooth.
    pub fn bluetooth_active() -> bool { hid::ble_connected("R1mouse") }

    /// Is the mouse on a USB cable right now? (cheap enumeration, no I/O)
    pub fn cable_present() -> bool { hid::enumerate(VID).iter().any(|d| d.pid == PID_WIRED) }

    fn status_dev(&self) -> &Device { self.status.as_ref().unwrap_or(&self.cfg) }

    /// Next status packet (03 ...); None on timeout.
    pub fn poll_status(&self, timeout_ms: u32) -> Result<Option<Status>, String> {
        let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
        loop {
            let left = deadline.saturating_duration_since(Instant::now()).as_millis() as u32;
            match self.status_dev().read_timeout(5, left.max(1))? {
                None => return Ok(None),
                Some(b) => {
                    if let Some(s) = parse_status(&b) { return Ok(Some(s)) }
                }
            }
            if Instant::now() >= deadline { return Ok(None) }
        }
    }

    fn drain_status(&self) {
        while let Ok(Some(_)) = self.status_dev().read_timeout(5, 1) {}
    }

    /// Waits for a0 to show 01 (block ready). Returns false on timeout.
    fn wait_ready(&self, timeout_ms: u64) -> Result<bool, String> {
        let t0 = Instant::now();
        loop {
            let r = self.cfg.get_feature(RID_REQUEST, 8)?;
            if std::env::var_os("R1_DEBUG").is_some() { eprintln!("  a0 -> {}", hex(&r)) }
            if r.get(1) == Some(&0x01) { return Ok(true) }
            if t0.elapsed() >= Duration::from_millis(timeout_ms) { return Ok(false) }
            sleep(Duration::from_millis(100));
        }
    }

    /// For debugging: raw feature report read
    pub fn debug_get(&self, rid: u8, len: usize) -> Result<Vec<u8>, String> { self.cfg.get_feature(rid, len) }
    pub fn debug_send(&self, data: &[u8]) -> Result<(), String> { self.cfg.send_feature(data) }

    /// Block read: a0 request -> wait for ready -> GET. The dongle sometimes drops the request
    /// over the air (a0 never becomes 01); in that case it is resent.
    pub fn read_block(&self, rid: u8, len: usize) -> Result<Vec<u8>, String> {
        let mut last_err = None;
        for _ in 0..5 {
            // on the cable the mouse refuses the request right after a long read once (error 31): retry
            if let Err(e) = self.cfg.send_feature(&read_request(rid, len as u8)) {
                last_err = Some(e);
                sleep(Duration::from_millis(100));
                continue;
            }
            sleep(Duration::from_millis(150));
            if self.wait_ready(500)? {
                let b = self.cfg.get_feature(rid, len)?;
                if b.first() == Some(&rid) { return Ok(b) }
            }
        }
        Err(last_err.unwrap_or_else(|| "fare yanıt vermedi (uykuda, kapalı veya menzil dışında olabilir)".into()))
    }

    pub fn read_info(&self) -> Result<Info, String> {
        let b = self.read_block(RID_INFO, 8)?;
        Ok(Info { a: b[2], b: b[3] })
    }

    pub fn read_config(&self) -> Result<ConfigBlock, String> {
        Ok(parse_config(&self.read_block(RID_CONFIG, 128)?))
    }

    /// Writes the packet and waits for the mouse to ACK (03 10 50 00 rid).
    /// Retries up to 3 times if no ACK arrives (the packet is a full block, so resending it is idempotent).
    pub fn write(&self, pkt: &[u8; REPORT_LEN]) -> Result<(), String> {
        for attempt in 0..3 {
            self.drain_status();
            if let Err(e) = self.cfg.send_feature(pkt) {
                // cable: one refused request after a long read; retry
                if attempt == 2 { return Err(e) }
                sleep(Duration::from_millis(100));
                continue;
            }
            let t0 = Instant::now();
            while t0.elapsed() < Duration::from_millis(800) {
                if let Some(Status::Ack { code, rid }) = self.poll_status(200)? {
                    if rid == pkt[0] {
                        return if code == 0 { Ok(()) } else { Err(format!("fare yazmayı reddetti (kod {code:02x})")) };
                    }
                }
            }
        }
        Err(format!("rapor {:02x} için onay gelmedi", pkt[0]))
    }
}
