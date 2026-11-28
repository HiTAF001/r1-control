//! Attack Shark R1 2.4 GHz receiver protocol (VID 1D57, PID FA60).
//!
//! Everything here was taken from packets captured from the vendor software (see docs/PROTOKOL.md).
//! Writes are built to match the captured packets byte for byte;
//! the tests at the bottom reproduce those packets exactly.

pub const VID: u16 = 0x1D57;
/// 2.4 GHz receivers
pub const PIDS: [u16; 2] = [0xFA60, 0xFA65];
/// The mouse itself on a USB cable (wired mode). Same report layout as the receiver.
pub const PID_WIRED: u16 = 0xFA61;
/// Config channel: interface 2, usage page 0x000B (Windows: collection 04)
pub const CONFIG_USAGE_PAGE: u16 = 0x000B;
/// Status/ACK channel: interface 2, usage page 0x000A (Windows: collection 03)
pub const STATUS_USAGE_PAGE: u16 = 0x000A;
pub const CONFIG_INTERFACE: i32 = 2;

// ------------------------------------------------------------------ Model family
//
// The vendor's "Attack Shark Software" is one program (byte-identical installer) shipped for
// 18 mice. They all share the FA60 receiver; the model is the second byte of every status
// packet (`03 <model> 40 a b`). On the cable each model has its own PID, over Bluetooth the
// HID-over-GATT device is VID 045E with its own PID. Table taken from the vendor program
// (profiles MS_1..MS_18). Only the R1 (code 0x10) has been verified, so only the R1 is written to.

/// The R1's model code (status byte 1)
pub const MODEL_R1: u8 = 0x10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    /// status packet byte 1
    pub code: u8,
    /// vendor profile number (MS_n)
    pub profile: u8,
    /// USB PID when the mouse is on the cable
    pub wired_pid: u16,
    /// Bluetooth HID PID (VID 045E)
    pub ble_pid: u16,
}

pub const MODELS: [Model; 18] = [
    Model { code: 0x85, profile: 1, wired_pid: 0x2055, ble_pid: 0x0085 },
    Model { code: 0x4D, profile: 2, wired_pid: 0x201B, ble_pid: 0x004D },
    Model { code: MODEL_R1, profile: 3, wired_pid: 0xFA61, ble_pid: 0x0040 },
    Model { code: 0x55, profile: 4, wired_pid: 0xFA55, ble_pid: 0x0055 },
    Model { code: 0x4E, profile: 5, wired_pid: 0x201C, ble_pid: 0x004E },
    Model { code: 0xB1, profile: 6, wired_pid: 0x2111, ble_pid: 0x00B1 },
    Model { code: 0xBE, profile: 7, wired_pid: 0x211D, ble_pid: 0x00BE },
    Model { code: 0x01, profile: 8, wired_pid: 0x211F, ble_pid: 0x0001 },
    Model { code: 0x03, profile: 9, wired_pid: 0x2121, ble_pid: 0x0003 },
    Model { code: 0x07, profile: 10, wired_pid: 0x2125, ble_pid: 0x0007 },
    Model { code: 0x02, profile: 11, wired_pid: 0x2120, ble_pid: 0x0002 },
    Model { code: 0x06, profile: 12, wired_pid: 0x2124, ble_pid: 0x0006 },
    Model { code: 0x08, profile: 13, wired_pid: 0x2126, ble_pid: 0x0008 },
    Model { code: 0x04, profile: 14, wired_pid: 0x2122, ble_pid: 0x0004 },
    Model { code: 0x0E, profile: 15, wired_pid: 0x212C, ble_pid: 0x000E },
    Model { code: 0xE5, profile: 16, wired_pid: 0x2155, ble_pid: 0x00E5 },
    Model { code: 0x24, profile: 17, wired_pid: 0x2224, ble_pid: 0x0224 },
    Model { code: 0xEA, profile: 18, wired_pid: 0x215A, ble_pid: 0x00EA },
];

pub fn model_by_code(code: u8) -> Option<&'static Model> { MODELS.iter().find(|m| m.code == code) }
pub fn model_by_wired_pid(pid: u16) -> Option<&'static Model> { MODELS.iter().find(|m| m.wired_pid == pid) }
/// Is this a cabled Attack Shark mouse of the family?
pub fn is_wired_pid(pid: u16) -> bool { model_by_wired_pid(pid).is_some() }
pub const REPORT_LEN: usize = 64;

pub const RID_STATUS: u8 = 0x03;
pub const RID_DPI: u8 = 0x04;
pub const RID_POWER: u8 = 0x05;
pub const RID_POLLING: u8 = 0x06;
pub const RID_KEYS: u8 = 0x08;
pub const RID_CONFIG: u8 = 0x0A;
pub const RID_INFO: u8 = 0x0B;
pub const RID_REQUEST: u8 = 0xA0;

pub const STAGES: usize = 8;
pub const KEY_SLOTS: usize = 18;

fn sum8(b: &[u8]) -> u8 {
    b.iter().fold(0u8, |a, &x| a.wrapping_add(x))
}

pub fn report(bytes: &[u8]) -> [u8; REPORT_LEN] {
    let mut r = [0u8; REPORT_LEN];
    r[..bytes.len()].copy_from_slice(bytes);
    r
}

/// "Prepare block `rid`, `len` bytes" request. Then GET a0 waits for 01, then GET rid is read.
pub fn read_request(rid: u8, len: u8) -> [u8; REPORT_LEN] {
    match rid {
        RID_CONFIG => report(&[RID_REQUEST, RID_CONFIG, len, 0x00, 0x01]),
        _ => report(&[RID_REQUEST, rid, len]),
    }
}

// ------------------------------------------------------------------ DPI

/// DPI value -> (raw byte, high range?). Normal range: floor(dpi*3/128); high range: round(dpi*3/256).
pub fn dpi_encode(dpi: u32) -> (u8, bool) {
    let low = dpi * 3 / 128;
    if low <= 255 {
        (low.max(1) as u8, false)
    } else {
        let high = (dpi * 3 + 128) / 256;
        (high.min(255) as u8, true)
    }
}

/// Raw byte -> DPI. Since several DPI values map to one raw byte,
/// it picks the 50-step value in that range (preferring a multiple of 100).
pub fn dpi_decode(raw: u8, high: bool) -> u32 {
    let raw = raw as u32;
    let candidates: Vec<u32> = (1..=520u32)
        .map(|k| k * 50)
        .filter(|&d| dpi_encode(d) == (raw as u8, high))
        .collect();
    if let Some(&d) = candidates.iter().find(|&&d| d % 100 == 0) {
        return d;
    }
    if let Some(&d) = candidates.first() {
        return d;
    }
    if high { raw * 256 / 3 } else { raw * 128 / 3 }
}

pub const DPI_MIN: u32 = 50;
pub const DPI_MAX: u32 = 18000;
pub const DPI_STEP: u32 = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DpiBlock {
    pub angle_snap: bool,
    pub ripple: bool,
    /// Enabled-stage mask (bit0 = stage 1). The R1 uses 6 stages: 0x3f
    pub enabled_mask: u8,
    /// High-range masks (idx6, idx7). Both were seen with the same value.
    pub high_mask: [u8; 2],
    pub raw: [u8; STAGES],
    /// idx16..23 – always 00 so far, kept as is
    pub extra: [u8; STAGES],
    /// Active stage, 1-based
    pub active: u8,
    pub colors: [[u8; 3]; STAGES],
    /// idx49
    pub tail: u8,
}

impl DpiBlock {
    pub fn stage_count(&self) -> usize {
        (self.enabled_mask.count_ones() as usize).min(STAGES)
    }
    pub fn dpi(&self, i: usize) -> u32 {
        dpi_decode(self.raw[i], self.high_mask[0] & (1 << i) != 0)
    }
    pub fn set_dpi(&mut self, i: usize, dpi: u32) {
        let dpi = dpi.clamp(DPI_MIN, DPI_MAX) / DPI_STEP * DPI_STEP;
        let (raw, high) = dpi_encode(dpi);
        self.raw[i] = raw;
        for m in self.high_mask.iter_mut() {
            if high { *m |= 1 << i } else { *m &= !(1 << i) }
        }
    }
    pub fn set_stage_count(&mut self, n: usize) {
        let n = n.clamp(1, STAGES);
        self.enabled_mask = ((1u16 << n) - 1) as u8;
        for i in n..STAGES {
            self.raw[i] = 0x01;
            for m in self.high_mask.iter_mut() { *m &= !(1 << i) }
        }
        if self.active as usize > n { self.active = n as u8 }
        if self.active == 0 { self.active = 1 }
    }

    /// Write packet in the vendor app's format (byte for byte).
    pub fn encode(&self) -> [u8; REPORT_LEN] {
        let mut r = [0u8; REPORT_LEN];
        r[0] = RID_DPI;
        r[1] = 0x38;
        r[2] = 0x01;
        r[3] = self.angle_snap as u8;
        r[4] = self.ripple as u8;
        r[5] = self.enabled_mask;
        r[6] = self.high_mask[0];
        r[7] = self.high_mask[1];
        r[8..16].copy_from_slice(&self.raw);
        r[16..24].copy_from_slice(&self.extra);
        r[24] = self.active;
        for (i, c) in self.colors.iter().enumerate() {
            r[25 + i * 3..28 + i * 3].copy_from_slice(c);
        }
        r[49] = self.tail;
        r[50] = 0x0f;
        r[51] = sum8(&r[3..50]);
        r
    }

    /// Parse `b[off..]`, laid out like the write packet's idx3..=49 (47 bytes).
    pub fn parse_fields(b: &[u8]) -> Option<Self> {
        if b.len() < 47 { return None }
        let mut raw = [0u8; STAGES];
        raw.copy_from_slice(&b[5..13]);
        let mut extra = [0u8; STAGES];
        extra.copy_from_slice(&b[13..21]);
        let mut colors = [[0u8; 3]; STAGES];
        for (i, c) in colors.iter_mut().enumerate() {
            c.copy_from_slice(&b[22 + i * 3..25 + i * 3]);
        }
        Some(Self {
            angle_snap: b[0] != 0,
            ripple: b[1] != 0,
            enabled_mask: b[2],
            high_mask: [b[3], b[4]],
            raw,
            extra,
            active: b[21],
            colors,
            tail: b[46],
        })
    }

    pub fn decode(r: &[u8]) -> Option<Self> {
        if r.len() < 52 || r[0] != RID_DPI || r[51] != sum8(&r[3..50]) { return None }
        Self::parse_fields(&r[3..50])
    }
}

// ------------------------------------------------------------------ Power / debounce

/// Firmware-validated range (tested 2026-11-28): 3 is rejected, 4 (2 min) .. 255 (127.5 min) accepted
pub const SLEEP_HALFMIN_MIN: u8 = 4;
pub const SLEEP_HALFMIN_MAX: u8 = 255;
pub const DEBOUNCE_MS_MIN: u8 = 2;
pub const DEBOUNCE_MS_MAX: u8 = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerBlock {
    /// idx3..=10 as is; the fields are read and written through the helpers below
    pub bytes: [u8; 8],
    /// idx11 (02)
    pub tail: u8,
}

impl PowerBlock {
    /// Deep sleep (min) – only confirmed for the values the vendor app produced (30/31/58/60).
    /// The firmware rejects some values that fit this formula, so we never write it; it is kept as is.
    pub fn deep_sleep_min(&self) -> u8 { (self.bytes[1] & 0xF0) | (self.bytes[2] >> 4) }
    /// In 0.5-minute units
    pub fn sleep_halfmin(&self) -> u8 { self.bytes[6] }
    pub fn set_sleep_halfmin(&mut self, v: u8) { self.bytes[6] = v.clamp(SLEEP_HALFMIN_MIN, SLEEP_HALFMIN_MAX) }
    /// Key response time (ms) = raw*2
    pub fn debounce_ms(&self) -> u8 { self.bytes[7].saturating_mul(2) }
    pub fn set_debounce_ms(&mut self, ms: u8) {
        self.bytes[7] = (ms.clamp(DEBOUNCE_MS_MIN, DEBOUNCE_MS_MAX) / 2).max(1)
    }

    pub fn encode(&self) -> [u8; REPORT_LEN] {
        let mut r = [0u8; REPORT_LEN];
        r[0] = RID_POWER;
        r[1] = 0x0f;
        r[2] = 0x01;
        r[3..11].copy_from_slice(&self.bytes);
        r[11] = self.tail;
        r[12] = sum8(&r[3..11]);
        r
    }
    pub fn decode(r: &[u8]) -> Option<Self> {
        if r.len() < 13 || r[0] != RID_POWER || r[12] != sum8(&r[3..11]) { return None }
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&r[3..11]);
        Some(Self { bytes, tail: r[11] })
    }
}

// ------------------------------------------------------------------ Polling rate

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollingRate { Hz125, Hz250, Hz500, Hz1000 }

impl PollingRate {
    pub const ALL: [PollingRate; 4] = [Self::Hz125, Self::Hz250, Self::Hz500, Self::Hz1000];
    pub fn code(self) -> u8 {
        match self { Self::Hz125 => 0x08, Self::Hz250 => 0x04, Self::Hz500 => 0x02, Self::Hz1000 => 0x01 }
    }
    pub fn from_code(c: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.code() == c)
    }
    pub fn hz(self) -> u32 { 1000 / self.code() as u32 }
    pub fn encode(self) -> [u8; REPORT_LEN] {
        report(&[RID_POLLING, 0x09, 0x01, self.code(), 0xFF - self.code()])
    }
}

// ------------------------------------------------------------------ Buttons

/// Known button action codes. ✅ = confirmed by capture, others follow the HID button order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action { pub code: u8, pub name: &'static str, pub confirmed: bool }

pub const ACTIONS: &[Action] = &[
    Action { code: 0x02, name: "Sol tık", confirmed: false },
    Action { code: 0x03, name: "Sağ tık", confirmed: false },
    Action { code: 0x04, name: "Orta tuş", confirmed: false },
    Action { code: 0x05, name: "Geri", confirmed: false },
    Action { code: 0x06, name: "İleri", confirmed: true },
    Action { code: 0x0d, name: "DPI döngüsü", confirmed: false },
    Action { code: 0x0e, name: "DPI +", confirmed: true },
    Action { code: 0x0f, name: "DPI −", confirmed: false },
    Action { code: 0x1b, name: "Ses +", confirmed: true },
    Action { code: 0x01, name: "Devre dışı", confirmed: false },
];

pub fn action_name(code: u8) -> String {
    ACTIONS.iter().find(|a| a.code == code).map(|a| a.name.to_string())
        .unwrap_or_else(|| format!("Kod 0x{code:02x}"))
}

/// Physical button -> slot in the table. ✅ Button 4 = slot 7 (index 6).
/// The others follow the order of the current codes (02-06 = HID buttons 1-5).
pub const BUTTON_SLOTS: [(usize, &str); 6] = [
    (0, "1 · Sol"),
    (1, "2 · Sağ"),
    (2, "3 · Orta"),
    (6, "4 · Yan ön"),
    (7, "5 · Yan arka"),
    (3, "6 · DPI tuşu"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBlock {
    pub slots: [[u8; 3]; KEY_SLOTS],
    /// idx57
    pub tail: u8,
}

impl KeyBlock {
    pub fn encode(&self) -> [u8; REPORT_LEN] {
        let mut r = [0u8; REPORT_LEN];
        r[0] = RID_KEYS;
        r[1] = 0x3b;
        r[2] = 0x01;
        for (i, s) in self.slots.iter().enumerate() {
            r[3 + i * 3..6 + i * 3].copy_from_slice(s);
        }
        r[57] = self.tail;
        r[58] = sum8(&r[3..58]);
        r
    }
    pub fn decode(r: &[u8]) -> Option<Self> {
        if r.len() < 59 || r[0] != RID_KEYS || r[58] != sum8(&r[3..58]) { return None }
        Self::parse_fields(&r[3..58])
    }
    /// 18*3 slots + tail (55 bytes)
    pub fn parse_fields(b: &[u8]) -> Option<Self> {
        if b.len() < 55 { return None }
        let mut slots = [[0u8; 3]; KEY_SLOTS];
        for (i, s) in slots.iter_mut().enumerate() { s.copy_from_slice(&b[i * 3..i * 3 + 3]) }
        Some(Self { slots, tail: b[54] })
    }
}

// ------------------------------------------------------------------ Status (input 03)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// 03 <model> 40 a b – heartbeat sent every 2 s (same format on every model of the family)
    Heartbeat(u8, u8),
    /// 03 10 50 code rid – write acknowledgement (code 00 = ok); R1 only
    Ack { code: u8, rid: u8 },
    Other([u8; 5]),
}

/// Model code carried by a status packet (heartbeat or ACK)
pub fn status_model(b: &[u8]) -> Option<u8> {
    (b.len() >= 5 && b[0] == RID_STATUS && matches!(b[2], 0x40 | 0x50)).then(|| b[1])
}

pub fn parse_status(b: &[u8]) -> Option<Status> {
    if b.len() < 5 || b[0] != RID_STATUS { return None }
    Some(match (b[1], b[2]) {
        (_, 0x40) => Status::Heartbeat(b[3], b[4]),
        (MODEL_R1, 0x50) => Status::Ack { code: b[3], rid: b[4] },
        _ => Status::Other([b[0], b[1], b[2], b[3], b[4]]),
    })
}

/// Battery: the second byte of heartbeat `03 10 40 xx LL` and of the `0b` block.
/// At the time of capture LL=9 and the vendor app showed it nearly full -> 10% steps (assumption, see PROTOCOL.md).
pub fn battery_percent(level: u8) -> u8 {
    level.min(10) * 10
}

// ------------------------------------------------------------------ 128-byte config block (0A)

/// Layout of the `0a` block read at startup:
/// `0a 80 01 01 fe | DPI idx3..49 (47) | 00 | chk | 0f | power idx3..10 (8) | chk | 02 | keys (54) | 00? | chk`
#[derive(Clone, Debug)]
pub struct ConfigBlock {
    pub raw: Vec<u8>,
    pub dpi: Option<DpiBlock>,
    pub power: Option<PowerBlock>,
    pub keys: Option<KeyBlock>,
}

pub const CFG_DPI: usize = 5;
pub const CFG_DPI_CHK: usize = CFG_DPI + 48;
pub const CFG_POWER: usize = CFG_DPI_CHK + 2;
pub const CFG_POWER_CHK: usize = CFG_POWER + 8;
pub const CFG_KEYS: usize = CFG_POWER_CHK + 2;
pub const CFG_KEYS_CHK: usize = CFG_KEYS + 54;

pub fn parse_config(b: &[u8]) -> ConfigBlock {
    let dpi = (b.len() > CFG_DPI_CHK && b[0] == RID_CONFIG
        && sum8(&b[CFG_DPI..CFG_DPI + 47]) == b[CFG_DPI_CHK])
        .then(|| DpiBlock::parse_fields(&b[CFG_DPI..CFG_DPI + 47])).flatten();
    let power = (b.len() > CFG_POWER_CHK && sum8(&b[CFG_POWER..CFG_POWER + 8]) == b[CFG_POWER_CHK])
        .then(|| {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&b[CFG_POWER..CFG_POWER + 8]);
            PowerBlock { bytes, tail: b[CFG_POWER_CHK + 1] }
        });
    let keys = (b.len() > CFG_KEYS_CHK && sum8(&b[CFG_KEYS..CFG_KEYS + 54]) == b[CFG_KEYS_CHK])
        .then(|| {
            let mut f = b[CFG_KEYS..CFG_KEYS + 54].to_vec();
            f.push(0);
            KeyBlock::parse_fields(&f)
        }).flatten();
    ConfigBlock { raw: b.to_vec(), dpi, power, keys }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
}

pub fn unhex(s: &str) -> Vec<u8> {
    s.split_whitespace().filter_map(|t| u8::from_str_radix(t, 16).ok()).collect()
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_model_byte() {
        // R1 heartbeat and ACK
        assert_eq!(status_model(&[3, 0x10, 0x40, 1, 9]), Some(MODEL_R1));
        assert_eq!(parse_status(&[3, 0x10, 0x50, 0, 4]), Some(Status::Ack { code: 0, rid: 4 }));
        // another model's heartbeat: battery is readable, but it can never count as a write ACK
        assert_eq!(status_model(&[3, 0x4D, 0x40, 1, 7]), Some(0x4D));
        assert_eq!(parse_status(&[3, 0x4D, 0x40, 1, 7]), Some(Status::Heartbeat(1, 7)));
        assert!(!matches!(parse_status(&[3, 0x4D, 0x50, 0, 4]), Some(Status::Ack { .. })));
        assert_eq!(status_model(&[3, 0x10, 0x20, 0, 0]), None);
    }

    #[test]
    fn model_table() {
        assert_eq!(MODELS.len(), 18);
        let r1 = model_by_code(MODEL_R1).unwrap();
        assert_eq!((r1.profile, r1.wired_pid, r1.ble_pid), (3, PID_WIRED, 0x0040));
        assert_eq!(model_by_wired_pid(0x2120).map(|m| m.code), Some(0x02));
        // codes and cable PIDs are unique
        for (i, a) in MODELS.iter().enumerate() {
            for b in &MODELS[i + 1..] { assert!(a.code != b.code && a.wired_pid != b.wired_pid) }
        }
        assert!(!is_wired_pid(0xFA60));
    }

    const FIXTURE: &str = include_str!("../tests/fixtures/capture_2026-11-28.txt");

    fn sets() -> Vec<Vec<u8>> {
        FIXTURE.lines().filter(|l| l.contains("SET_FEATURE ["))
            .map(|l| unhex(l.split(" : ").nth(1).unwrap())).collect()
    }
    fn startup_read() -> Vec<u8> {
        let l = FIXTURE.lines().find(|l| l.contains("OUT len=128")).unwrap();
        unhex(l.split(" : ").nth(1).unwrap())
    }

    #[test]
    fn every_captured_write_reencodes_byte_for_byte() {
        let mut n = 0;
        for p in sets() {
            let re: Option<[u8; 64]> = match p[0] {
                RID_DPI => DpiBlock::decode(&p).map(|d| d.encode()),
                RID_POWER => PowerBlock::decode(&p).map(|d| d.encode()),
                RID_POLLING => PollingRate::from_code(p[3]).map(|r| r.encode()),
                RID_KEYS => KeyBlock::decode(&p).map(|d| d.encode()),
                RID_REQUEST => Some(read_request(p[1], p[2])),
                _ => None,
            };
            let re = re.unwrap_or_else(|| panic!("could not decode: {}", hex(&p)));
            assert_eq!(&re[..], &p[..], "\nexpected {}\nbuilt    {}", hex(&p), hex(&re));
            n += 1;
        }
        assert_eq!(n, 33);
    }

    #[test]
    fn dpi_values() {
        for (dpi, raw, high) in [(400, 0x09, false), (800, 0x12, false), (1200, 0x1c, false), (2400, 0x38, false),
                                 (3200, 0x4b, false), (5000, 0x75, false), (16000, 0xbc, true), (18000, 0xd3, true)] {
            assert_eq!(dpi_encode(dpi), (raw, high), "{dpi}");
            assert_eq!(dpi_decode(raw, high), dpi, "{raw:#x}");
        }
    }

    #[test]
    fn startup_config_matches_screenshot() {
        let c = parse_config(&startup_read());
        let d = c.dpi.expect("dpi");
        let dpis: Vec<u32> = (0..6).map(|i| d.dpi(i)).collect();
        assert_eq!(dpis, vec![800, 1200, 2400, 3200, 5000, 18000]);
        assert_eq!(d.active, 2);
        assert_eq!(d.stage_count(), 6);
        assert!(!d.ripple && !d.angle_snap);
        let p = c.power.expect("power");
        assert_eq!(p.deep_sleep_min(), 60);
        assert_eq!(p.sleep_halfmin(), 60);
        assert_eq!(p.debounce_ms(), 4);
        let k = c.keys.expect("keys");
        assert_eq!(k.slots[6][0], 0x06); // button 4 = forward
    }

    #[test]
    fn field_edits() {
        let mut p = PowerBlock::decode(&unhex("05 0f 01 00 33 c8 00 ff 00 3c 02 02 38")).unwrap();
        assert_eq!(p.deep_sleep_min(), 60);
        p.set_sleep_halfmin(20);
        assert_eq!(&p.encode()[..13], &unhex("05 0f 01 00 33 c8 00 ff 00 14 02 02 10")[..]);
        p.set_sleep_halfmin(60);
        p.set_debounce_ms(8);
        assert_eq!(&p.encode()[..13], &unhex("05 0f 01 00 33 c8 00 ff 00 3c 04 02 3a")[..]);
    }

    #[test]
    fn status_packets() {
        assert_eq!(parse_status(&[3, 0x10, 0x40, 1, 9]), Some(Status::Heartbeat(1, 9)));
        assert_eq!(parse_status(&[3, 0x10, 0x50, 0, 5]), Some(Status::Ack { code: 0, rid: 5 }));
    }
}
