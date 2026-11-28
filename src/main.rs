#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assets;
mod cli;
mod device;
mod gui;
mod i18n;
mod lang;
#[allow(dead_code)]
mod hid;
#[allow(dead_code)]
mod protocol;
mod worker;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("info") => cli::info(),
        Some("backup") => cli::backup(args.get(1).map(String::as_str).unwrap_or("r1_yedek.txt")),
        Some("restore") => cli::restore(args.get(1).map(String::as_str).unwrap_or("r1_yedek.txt")),
        Some("selftest") => cli::selftest(),
        Some("debug-read") => cli::debug_read(),
        Some("probe") => cli::probe(&args[1..].iter().filter_map(|s| u8::from_str_radix(s, 16).ok()).collect::<Vec<_>>()),
        Some("req") => cli::req(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(64), &args[2..].iter().filter_map(|s| u8::from_str_radix(s, 16).ok()).collect::<Vec<_>>()),
        Some("raw-get") => cli::raw_get(&args[1..].iter().filter_map(|s| u8::from_str_radix(s, 16).ok()).collect::<Vec<_>>()),
        Some("sleep-off-test") => cli::sleep_off_test(),
        Some("keepalive-test") => cli::keepalive_test(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2)),
        Some("limits-test") => cli::limits_test(),
        Some("ping-test") => cli::ping_test(),
        Some("stress") => cli::stress(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10)),
        Some("monitor") => cli::monitor(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(60)),
        Some("import-assets") => match args.get(1) {
            Some(d) => match assets::import(std::path::Path::new(d)) {
                Ok(p) => println!("görseller kopyalandı → {}", p.display()),
                Err(e) => { eprintln!("hata: {e}"); std::process::exit(1) }
            },
            None => { eprintln!("kullanım: r1ctl import-assets <Attack Shark Software klasörü>"); std::process::exit(2) }
        },
        Some("-h" | "--help" | "help") => println!(
            "r1ctl {}\n  (argümansız)            arayüzü açar\n  info                    ayarları yazdırır\n  backup [dosya]          ayarları yedekler\n  restore [dosya]         yedeği fareye yazar\n  monitor [sn]            durum paketlerini izler\n  selftest                geri alınabilir yazma testleri\n  import-assets <klasör>  logo ve fare görselini resmi uygulamadan alır",
            env!("CARGO_PKG_VERSION")),
        _ => {
            if let Err(e) = gui::run() {
                eprintln!("arayüz açılamadı: {e}");
            }
        }
    }
}
