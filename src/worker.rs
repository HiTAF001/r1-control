//! Background thread that owns the device: connect, read, write, status/battery tracking.
//! The UI talks to it through `Cmd`/`Event` only, so it never freezes.

use crate::device::R1;
use crate::protocol::*;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

pub enum Cmd {
    /// Packet to write + a short description for the message
    Write([u8; REPORT_LEN], String),
    Reload,
    /// While on, the mouse is pinged periodically (to keep it out of sleep)
    KeepAwake(bool),
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub dpi: DpiBlock,
    pub power: PowerBlock,
    pub keys: KeyBlock,
    pub polling: Option<PollingRate>,
    pub battery_raw: u8,
    /// first heartbeat byte from the 0b block (bit 1 = charging)
    pub link: u8,
    /// mouse is on the USB cable (wired mode)
    pub wired: bool,
}

pub enum Event {
    Connecting,
    Loaded(Snapshot),
    /// heartbeat: (link flags, battery level)
    Status(u8, u8),
    Written(String),
    Error(String),
    Disconnected(String),
    /// mouse switched to Bluetooth: no settings channel
    Bluetooth,
}

pub fn spawn(ctx: eframe::egui::Context, rx: Receiver<Cmd>, tx: Sender<Event>) {
    std::thread::spawn(move || {
        let send = |e: Event| {
            let _ = tx.send(e);
            ctx.request_repaint();
        };
        let mut keep_awake = false;
        loop {
            send(Event::Connecting);
            let dev = match R1::open() {
                Ok(d) => d,
                Err(e) => {
                    send(if R1::bluetooth_active() { Event::Bluetooth } else { Event::Disconnected(e) });
                    // Wait while still processing commands
                    let t = Instant::now();
                    while t.elapsed() < Duration::from_secs(2) {
                        match rx.recv_timeout(Duration::from_millis(200)) {
                            Ok(Cmd::KeepAwake(k)) => keep_awake = k,
                            Ok(_) => {}
                            Err(RecvTimeoutError::Disconnected) => return,
                            Err(_) => {}
                        }
                    }
                    continue;
                }
            };
            match load(&dev) {
                Ok(s) => send(Event::Loaded(s)),
                Err(e) => {
                    send(if R1::bluetooth_active() { Event::Bluetooth } else { Event::Disconnected(e) });
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
            }
            let mut last_ping = Instant::now();
            let mut last_status = Instant::now();
            let mut last_cable_check = Instant::now();
            loop {
                // cable plugged in or pulled out: reconnect to the other path (receiver <-> mouse)
                if last_cable_check.elapsed() > Duration::from_secs(2) {
                    last_cable_check = Instant::now();
                    if R1::cable_present() != dev.wired() { break }
                }
                match rx.recv_timeout(Duration::from_millis(50)) {
                    Ok(Cmd::Write(pkt, label)) => match dev.write(&pkt) {
                        Ok(()) => send(Event::Written(label)),
                        Err(e) => send(Event::Error(format!("{label}: {e}"))),
                    },
                    Ok(Cmd::Reload) => match load(&dev) {
                        Ok(s) => send(Event::Loaded(s)),
                        Err(e) => send(Event::Error(e)),
                    },
                    Ok(Cmd::KeepAwake(k)) => keep_awake = k,
                    Err(RecvTimeoutError::Disconnected) => return,
                    Err(RecvTimeoutError::Timeout) => {}
                }
                match dev.poll_status(150) {
                    Ok(Some(Status::Heartbeat(a, b))) => {
                        last_status = Instant::now();
                        send(Event::Status(a, b));
                    }
                    Ok(Some(_)) => last_status = Instant::now(),
                    Ok(None) => {}
                    Err(e) => {
                        send(Event::Disconnected(e));
                        break;
                    }
                }
                if keep_awake && last_ping.elapsed() > Duration::from_secs(20) {
                    let _ = dev.read_info();
                    last_ping = Instant::now();
                }
                // If the receiver is unplugged, reads fail; if no status arrives for 10 s, re-enumerate
                if last_status.elapsed() > Duration::from_secs(10) {
                    if R1::bluetooth_active() {
                        send(Event::Bluetooth);
                        break;
                    }
                    if R1::open().is_err() {
                        send(Event::Disconnected("alıcı çıkarıldı".into()));
                        break;
                    }
                    last_status = Instant::now();
                }
            }
        }
    });
}

fn load(dev: &R1) -> Result<Snapshot, String> {
    let info = dev.read_info()?;
    let cfg = dev.read_config()?;
    let polling = dev.read_block(RID_POLLING, 16).ok()
        .and_then(|b| (b.get(3) == Some(&(0xFF - b[2]))).then(|| PollingRate::from_code(b[2])).flatten());
    Ok(Snapshot {
        dpi: cfg.dpi.ok_or("DPI ayarları okunamadı")?,
        power: cfg.power.ok_or("güç ayarları okunamadı")?,
        keys: cfg.keys.ok_or("tuş ayarları okunamadı")?,
        polling,
        battery_raw: info.b,
        link: info.a,
        wired: dev.wired(),
    })
}
