//! Command-line tools: info, backup/restore, live tests.

use crate::device::R1;
use crate::protocol::*;
use std::time::Instant;

fn open() -> R1 {
    match R1::open() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("HATA: {e}");
            std::process::exit(1)
        }
    }
}

fn die<T>(r: Result<T, String>) -> T {
    r.unwrap_or_else(|e| {
        eprintln!("HATA: {e}");
        std::process::exit(1)
    })
}

pub fn info() {
    let d = open();
    println!("PID {:04x}", d.pid);
    let i = die(d.read_info());
    println!("0b bilgi: {:02x} {:02x}", i.a, i.b);
    let c = die(d.read_config());
    println!("0a ham: {}", hex(&c.raw));
    if let Some(p) = &c.dpi {
        let v: Vec<u32> = (0..p.stage_count()).map(|i| p.dpi(i)).collect();
        println!("DPI: {v:?}  aktif={}  ripple={} angle_snap={}  maske={:02x} yüksek={:02x?}",
            p.active, p.ripple, p.angle_snap, p.enabled_mask, p.high_mask);
    } else {
        println!("DPI bloğu çözülemedi");
    }
    if let Some(p) = &c.power {
        println!("Uyku: {:.1} dk  Derin uyku: {} dk  Tepki: {} ms  ham={}", p.sleep_halfmin() as f32 / 2.0,
            p.deep_sleep_min(), p.debounce_ms(), hex(&p.bytes));
    } else {
        println!("Güç bloğu çözülemedi");
    }
    if let Some(k) = &c.keys {
        for (slot, name) in BUTTON_SLOTS {
            println!("  {name:<14} -> {}", action_name(k.slots[slot][0]));
        }
    } else {
        println!("Tuş bloğu çözülemedi");
    }
    for _ in 0..3 {
        if let Ok(Some(s)) = d.poll_status(2500) { println!("durum: {s:?}") }
    }
}

/// Read handshake debugging: send a0 0b, then read a0 with different lengths.
pub fn debug_read() {
    let d = open();
    for len in [8usize, 64, 65] {
        println!("GET a0 len={len}: {:?}", d.debug_get(RID_REQUEST, len).map(|b| hex(&b)));
    }
    println!("SET a0 0b 08: {:?}", d.debug_send(&read_request(RID_INFO, 8)));
    for i in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        for len in [8usize, 64] {
            println!("t={}ms GET a0 len={len}: {:?}", (i + 1) * 100, d.debug_get(RID_REQUEST, len).map(|b| hex(&b[..8.min(b.len())])));
        }
    }
    for len in [8usize, 64] {
        println!("GET 0b len={len}: {:?}", d.debug_get(RID_INFO, len).map(|b| hex(&b[..16.min(b.len())])));
    }
}

/// Plain GetFeature of the given report IDs, without the a0 request (read only).
pub fn raw_get(ids: &[u8]) {
    let d = open();
    for &rid in ids {
        for len in [8usize, 16, 64, 65] {
            println!("GET {rid:02x} len {len}: {:?}", d.debug_get(rid, len).map(|b| hex(&b[..b.len().min(24)])));
        }
    }
}

/// Read request with custom a0 bytes: `req <getlen> a0 <rid> <len> [..]` (only a0 requests, never a settings write).
pub fn req(getlen: usize, bytes: &[u8]) {
    if bytes.first() != Some(&RID_REQUEST) { println!("yalnızca a0 istekleri"); return }
    let d = open();
    let r = d.debug_send(&report(bytes));
    std::thread::sleep(std::time::Duration::from_millis(150));
    let mut ready = None;
    for _ in 0..8 {
        if let Ok(a) = d.debug_get(RID_REQUEST, 8) { if a[1] == 1 { ready = Some(a); break } }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let g = d.debug_get(bytes[1], getlen).map(|b| hex(&b));
    println!("{} -> set {:?} ready {:?} get {:?}", hex(bytes), r, ready.map(|a| hex(&a)), g);
}

/// Tries to read the given block IDs (read requests only, no writes)
pub fn probe(ids: &[u8]) {
    let d = open();
    for &rid in ids {
        for len in [16usize, 64] {
            println!("blok {rid:02x} len {len}: {:?}", d.read_block(rid, len).map(|b| hex(&b)));
        }
    }
}

/// Test: writes the sleep raw value (0 = off?), reads it back, then restores the original.
pub fn sleep_off_test() {
    let d = open();
    let p0 = die(d.read_config()).power.expect("güç bloğu");
    for raw in [0u8, 0xff] {
        let mut p = p0.clone();
        p.bytes[6] = raw;
        let r = d.write(&p.encode());
        let back = die(d.read_config()).power.map(|x| x.bytes[6]);
        println!("uyku ham={raw:02x}: yazma {:?}, geri okuma {:?}", r, back.map(|b| format!("{b:02x}")));
    }
    die(d.write(&p0.encode()));
    let fin = die(d.read_config()).power;
    println!("geri yüklendi: {}", if fin.as_ref() == Some(&p0) { "AYNI ✓" } else { "FARKLI ✗" });
}

/// Finds which sleep / deep-sleep values the firmware accepts (restores after each try).
pub fn limits_test() {
    let d = open();
    let p0 = die(d.read_config()).power.expect("güç bloğu");
    let mut acc = Vec::new();
    for raw in [3u8, 4, 0xff] {
        let mut p = p0.clone();
        p.bytes[6] = raw;
        acc.push(format!("uyku ham {raw}: {:?}", d.write(&p.encode())));
    }
    for m in [29u8, 31, 64, 80, 96, 100, 100, 112, 120] {
        let mut p = p0.clone();
        p.bytes[1] = (m & 0xF0) | (p.bytes[1] & 0x0F);
        p.bytes[2] = ((m & 0x0F) << 4) | (p.bytes[2] & 0x0F);
        acc.push(format!("derin {m} dk: {:?}", d.write(&p.encode())));
    }
    let r = d.write(&p0.encode());
    for a in acc { println!("{a}") }
    println!("geri yükleme: {r:?}, aynı mı: {:?}", d.read_config().map(|c| c.power == Some(p0.clone())));
}

/// Test: whether pinging (read_info) keeps the mouse awake. Sleep is shortened during the test; it is ALWAYS restored.
pub fn keepalive_test(sleep_raw: u8) {
    let d = open();
    let p0 = die(d.read_config()).power.expect("güç bloğu");
    let mut p = p0.clone();
    p.bytes[6] = sleep_raw;
    if let Err(e) = d.write(&p.encode()) {
        println!("kısa uyku yazılamadı: {e}");
        return;
    }
    run_keepalive(&d, sleep_raw);
    for _ in 0..5 {
        let r = d.write(&p0.encode());
        println!("geri yükleme: {r:?}");
        if r.is_ok() { break }
        println!("  (fare uykuda olabilir; tekrar denenecek)");
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    println!("son durum aynı mı: {:?}", d.read_config().map(|c| c.power == Some(p0.clone())));
}

fn run_keepalive(d: &R1, sleep_raw: u8) {
    let secs = sleep_raw as u64 * 30 + 45;
    println!("uyku {} s yapıldı. A) {secs} s hiç sinyal yok", sleep_raw as u64 * 30);
    let watch = |label: &str, secs: u64, ping: bool| {
        let t = Instant::now();
        let mut last_hb = Instant::now();
        let mut last_ping = Instant::now();
        let mut prev: Option<Status> = None;
        while t.elapsed().as_secs() < secs {
            if ping && last_ping.elapsed().as_secs() >= 10 {
                println!("  {label} {:>5.1}s ping -> {:?}", t.elapsed().as_secs_f32(), d.read_info().map(|i| (i.a, i.b)));
                last_ping = Instant::now();
            }
            match d.poll_status(1000) {
                Ok(Some(s)) => {
                    if prev != Some(s) { println!("  {label} {:>5.1}s {s:?}", t.elapsed().as_secs_f32()) }
                    prev = Some(s);
                    last_hb = Instant::now();
                }
                _ => {
                    if last_hb.elapsed().as_secs() == 5 {
                        println!("  {label} {:>5.1}s 5 s'dir durum paketi yok", t.elapsed().as_secs_f32());
                    }
                }
            }
        }
    };
    watch("A", secs, false);
    println!("  A sonu okuma: {:?}", d.read_info().map(|i| (i.a, i.b)));
    println!("B) {secs} s boyunca her 10 s'de okuma isteği");
    watch("B", secs, true);
}

/// How many seconds the user has been idle (no mouse/keyboard input) — Windows only.
#[cfg(windows)]
fn idle_secs() -> f32 {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    unsafe {
        let mut li = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        GetLastInputInfo(&mut li);
        GetTickCount().wrapping_sub(li.dwTime) as f32 / 1000.0
    }
}
#[cfg(not(windows))]
fn idle_secs() -> f32 { -1.0 }

/// Clean keep-alive test: sleep 2 min, ping every 10 s for 210 s, track user input.
pub fn ping_test() {
    let d = open();
    let p0 = die(d.read_config()).power.expect("güç bloğu");
    let mut p = p0.clone();
    p.set_sleep_halfmin(4);
    die(d.write(&p.encode()));
    let t = Instant::now();
    let mut clean = true;
    let mut fails = 0;
    println!("uyku 2 dk yazıldı; 210 s boyunca 10 s'de bir ping");
    while t.elapsed().as_secs() < 210 {
        let r = d.read_info().is_ok();
        let idle = idle_secs();
        let el = t.elapsed().as_secs_f32();
        if idle >= 0.0 && idle < el - 1.0 { clean = false }
        if !r { fails += 1 }
        println!("  {el:>5.1}s ping {}  kullanıcı boşta {idle:.0}s", if r { "OK" } else { "YANIT YOK" });
        std::thread::sleep(std::time::Duration::from_secs(10));
    }
    println!("SONUÇ: {} ping başarısız, ölçüm {}", fails, if clean { "TEMİZ (kullanıcı fareye dokunmadı)" } else { "KİRLİ (kullanıcı girdisi oldu)" });
    for i in 0..120 {
        match d.write(&p0.encode()) {
            Ok(()) => { println!("geri yüklendi ✓ ({:?})", d.read_config().map(|c| c.power == Some(p0.clone()))); return }
            Err(_) => { if i % 6 == 0 { println!("fare uykuda, geri yükleme için hareket bekleniyor…") } std::thread::sleep(std::time::Duration::from_secs(5)) }
        }
    }
    println!("UYARI: geri yüklenemedi — 'r1ctl restore yedek/r1_yedek_2026-11-28.txt' çalıştırın");
}

/// Read reliability test: n info + n config reads in a row
pub fn stress(n: usize) {
    let d = open();
    let mut ok = 0;
    for i in 0..n {
        let t = Instant::now();
        let r = if i % 2 == 0 { d.read_info().map(|x| format!("info {:02x} {:02x}", x.a, x.b)) }
                else { d.read_config().map(|c| format!("config dpi={} power={} keys={}", c.dpi.is_some(), c.power.is_some(), c.keys.is_some())) };
        if r.is_ok() { ok += 1 }
        println!("{i:2} {:>5} ms {:?}", t.elapsed().as_millis(), r);
    }
    println!("{ok}/{n} başarılı");
}

pub fn backup(path: &str) {
    let d = open();
    let i = die(d.read_info());
    let c = die(d.read_config());
    let poll = die(d.read_block(RID_POLLING, 16));
    let text = format!("# r1ctl yedek\ninfo {:02x} {:02x}\npolling {}\nconfig {}\n", i.a, i.b, hex(&poll), hex(&c.raw));
    die(std::fs::write(path, text).map_err(|e| e.to_string()));
    println!("yedek yazıldı: {path}");
}

/// Writes the DPI/power/keys blocks from the backup back to the mouse (polling comes from the info byte).
pub fn restore(path: &str) {
    let d = open();
    let text = die(std::fs::read_to_string(path).map_err(|e| e.to_string()));
    let cfg = text.lines().find_map(|l| l.strip_prefix("config ")).map(unhex).expect("config satırı yok");
    let c = parse_config(&cfg);
    if let Some(p) = &c.dpi { die(d.write(&p.encode())); println!("DPI geri yüklendi") }
    if let Some(p) = &c.power { die(d.write(&p.encode())); println!("güç geri yüklendi") }
    if let Some(k) = &c.keys { die(d.write(&k.encode())); println!("tuşlar geri yüklendi") }
    if let Some(b) = text.lines().find_map(|l| l.strip_prefix("polling ")).map(unhex) {
        if let Some(r) = b.get(2).and_then(|&c| PollingRate::from_code(c)) {
            die(d.write(&r.encode()));
            println!("polling {} Hz", r.hz());
        }
    }
    let fin = die(d.read_config());
    let same = fin.dpi == c.dpi && fin.power == c.power && fin.keys == c.keys;
    println!("doğrulama: {}", if same { "yedekle AYNI ✓" } else { "FARKLI ✗" });
}

/// Reversible write tests. Each test restores the original value afterwards.
pub fn selftest() {
    let d = open();
    let t0 = Instant::now();
    let info0 = die(d.read_info());
    let c0 = die(d.read_config());
    let dpi0 = c0.dpi.clone().expect("DPI bloğu okunamadı");
    let pow0 = c0.power.clone().expect("güç bloğu okunamadı");
    println!("[0] başlangıç: info={:02x} {:02x}", info0.a, info0.b);

    // 1) Write the same DPI block back -> ACK + identical readback
    die(d.write(&dpi0.encode()));
    let c1 = die(d.read_config());
    println!("[1] aynı DPI bloğu: ACK ok, geri okuma {}", if c1.dpi.as_ref() == Some(&dpi0) { "AYNI ✓" } else { "FARKLI ✗" });

    // 2) Polling 500 -> read info -> back
    let orig_rate = PollingRate::from_code(info0.a);
    die(d.write(&PollingRate::Hz500.encode()));
    let i2 = die(d.read_info());
    println!("[2] polling 500 yazıldı -> info={:02x} {:02x} ({})", i2.a, i2.b, if i2.a == 0x02 { "info.a = polling ✓" } else { "info.a polling değil" });
    die(d.write(&orig_rate.unwrap_or(PollingRate::Hz1000).encode()));
    let i2b = die(d.read_info());
    println!("    geri: info={:02x} {:02x}", i2b.a, i2b.b);

    // 3) Ripple on -> readback -> off
    let mut x = dpi0.clone();
    x.ripple = !dpi0.ripple;
    die(d.write(&x.encode()));
    let r3 = die(d.read_config()).dpi.map(|p| p.ripple);
    println!("[3] ripple {} yazıldı -> geri okuma {:?}", x.ripple, r3);
    die(d.write(&dpi0.encode()));

    // 4) Debounce 6 ms -> readback -> original
    let mut p = pow0.clone();
    p.set_debounce_ms(6);
    die(d.write(&p.encode()));
    let r4 = die(d.read_config()).power.map(|p| p.debounce_ms());
    println!("[4] tepki 6 ms yazıldı -> geri okuma {:?}", r4);
    die(d.write(&pow0.encode()));

    // 5) Key table: write the current table back as is (button 4 = forward stays)
    if let Some(k) = &c0.keys {
        die(d.write(&k.encode()));
        let r5 = die(d.read_config()).keys;
        println!("[5] tuş tablosu aynen yazıldı -> geri okuma {}", if r5.as_ref() == Some(k) { "AYNI ✓" } else { "FARKLI" });
        if let Some(r5) = r5 { println!("    okunan: {}", hex(&r5.encode()[..59])) }
    }

    let fin = die(d.read_config());
    let ok = fin.dpi.as_ref() == Some(&dpi0) && fin.power.as_ref() == Some(&pow0);
    println!("[son] ayarlar başlangıçla {} ({:.1} s)", if ok { "AYNI ✓" } else { "FARKLI ✗ – yedekten geri yükleyin" }, t0.elapsed().as_secs_f32());
}

/// Logs status packets (heartbeat/ACK) with timestamps for `secs` seconds.
pub fn monitor(secs: u64) {
    let d = open();
    let t0 = Instant::now();
    let mut last: Option<Status> = None;
    while t0.elapsed().as_secs() < secs {
        match d.poll_status(3000) {
            Ok(Some(s)) => {
                if last != Some(s) { println!("{:>7.1}s {s:?}", t0.elapsed().as_secs_f32()) }
                last = Some(s);
            }
            Ok(None) => println!("{:>7.1}s (3 s boyunca paket yok)", t0.elapsed().as_secs_f32()),
            Err(e) => { println!("hata: {e}"); break }
        }
    }
}
