//! R1 Control installer for Windows.
//!
//! Per-user install, no admin rights:
//!   %LOCALAPPDATA%\Programs\R1 Control\r1ctl.exe   (the app, embedded in this exe)
//!   %LOCALAPPDATA%\Programs\R1 Control\uninstall.exe (a copy of this installer)
//!   Start menu (+ optional desktop) shortcut, "Apps & features" entry in HKCU.
//! `uninstall.exe --uninstall` removes all of it again.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
#[path = "../../src/lang.rs"]
mod lang;
#[cfg(windows)]
mod tr;

#[cfg(not(windows))]
fn main() {
    eprintln!("The installer is for Windows only.");
}

#[cfg(windows)]
fn main() -> eframe::Result {
    win::run()
}

#[cfg(windows)]
mod win {
    use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Sense, Stroke, Vec2};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::{Arc, Mutex};
    use crate::{lang, tr};

    const PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    const APP: &str = "R1 Control";
    const REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\R1Control";
    const NO_WINDOW: u32 = 0x0800_0000;

    const BG: Color32 = Color32::from_rgb(0x0d, 0x0f, 0x14);
    const CARD: Color32 = Color32::from_rgb(0x17, 0x1b, 0x24);
    const CARD_HI: Color32 = Color32::from_rgb(0x1e, 0x23, 0x2f);
    const LINE: Color32 = Color32::from_rgb(0x26, 0x2c, 0x3a);
    const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe9, 0xf0);
    const MUTED: Color32 = Color32::from_rgb(0x8a, 0x93, 0xa6);
    const ACCENT: Color32 = Color32::from_rgb(0x00, 0xd1, 0xc1);
    const ACCENT_DIM: Color32 = Color32::from_rgb(0x00, 0x5c, 0x55);
    const OK: Color32 = Color32::from_rgb(0x3d, 0xdc, 0x84);
    const BAD: Color32 = Color32::from_rgb(0xff, 0x4d, 0x5e);

    fn install_dir() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        base.join("Programs").join(APP)
    }

    fn hidden(cmd: &str) -> Command {
        let mut c = Command::new(cmd);
        c.creation_flags(NO_WINDOW);
        c
    }

    /// Runs a PowerShell snippet; paths are passed through environment variables, never spliced into code.
    fn powershell(script: &str, env: &[(&str, &Path)]) -> Result<(), String> {
        let mut c = hidden("powershell.exe");
        c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script]);
        for (k, v) in env { c.env(k, v); }
        let o = c.output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
    }

    fn reg(args: &[&str]) -> Result<(), String> {
        let o = hidden("reg.exe").args(args).output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
    }

    fn stop_running_app() {
        let exe = install_dir().join("r1ctl.exe");
        let _ = powershell(
            "Get-Process r1ctl -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $env:R1_EXE } | Stop-Process -Force; Start-Sleep -Milliseconds 400",
            &[("R1_EXE", &exe)],
        );
    }

    const SHORTCUTS: &str = r#"
$ws = New-Object -ComObject WScript.Shell
$targets = @([IO.Path]::Combine([Environment]::GetFolderPath('Programs'), 'R1 Control.lnk'))
if ($env:R1_DESKTOP -eq '1') { $targets += [IO.Path]::Combine([Environment]::GetFolderPath('Desktop'), 'R1 Control.lnk') }
foreach ($t in $targets) {
  $s = $ws.CreateShortcut($t)
  $s.TargetPath = $env:R1_EXE
  $s.WorkingDirectory = $env:R1_DIR
  $s.IconLocation = $env:R1_ICON
  $s.Description = 'Attack Shark R1 settings'
  $s.Save()
}
"#;

    const REMOVE_SHORTCUTS: &str = r#"
foreach ($f in @('Programs','Desktop')) {
  $p = [IO.Path]::Combine([Environment]::GetFolderPath($f), 'R1 Control.lnk')
  if (Test-Path -LiteralPath $p) { Remove-Item -LiteralPath $p -Force }
}
"#;

    fn install(desktop: bool) -> Result<PathBuf, String> {
        if PAYLOAD.is_empty() { return Err("this setup file does not contain the app".into()) }
        let dir = install_dir();
        stop_running_app();
        std::fs::create_dir_all(&dir).map_err(|e| format!("could not create the folder: {e}"))?;
        let exe = dir.join("r1ctl.exe");
        std::fs::write(&exe, PAYLOAD).map_err(|e| format!("could not write r1ctl.exe (is the app open?): {e}"))?;
        let me = std::env::current_exe().map_err(|e| e.to_string())?;
        let un = dir.join("uninstall.exe");
        if me != un {
            std::fs::copy(&me, &un).map_err(|e| format!("could not write uninstall.exe: {e}"))?;
        }
        let icon = dir.join("r1ctl.ico");
        std::fs::write(&icon, make_ico()).map_err(|e| format!("could not write the icon: {e}"))?;

        powershell(SHORTCUTS, &[
            ("R1_EXE", &exe), ("R1_DIR", &dir), ("R1_ICON", &icon),
            ("R1_DESKTOP", Path::new(if desktop { "1" } else { "0" })),
        ]).map_err(|e| format!("could not create the shortcut: {e}"))?;

        let un_cmd = format!("\"{}\" --uninstall", un.display());
        let size_kb = ((PAYLOAD.len() as u64 + std::fs::metadata(&un).map(|m| m.len()).unwrap_or(0)) / 1024).to_string();
        let icon_s = icon.display().to_string();
        let dir_s = dir.display().to_string();
        for (name, kind, val) in [
            ("DisplayName", "REG_SZ", APP),
            ("DisplayVersion", "REG_SZ", VERSION),
            ("Publisher", "REG_SZ", "R1 Control contributors"),
            ("DisplayIcon", "REG_SZ", icon_s.as_str()),
            ("InstallLocation", "REG_SZ", dir_s.as_str()),
            ("UninstallString", "REG_SZ", un_cmd.as_str()),
            ("EstimatedSize", "REG_DWORD", size_kb.as_str()),
            ("NoModify", "REG_DWORD", "1"),
            ("NoRepair", "REG_DWORD", "1"),
        ] {
            reg(&["add", REG_KEY, "/v", name, "/t", kind, "/d", val, "/f"]).map_err(|e| format!("registry: {e}"))?;
        }
        Ok(exe)
    }

    fn uninstall() -> Result<(), String> {
        let dir = install_dir();
        stop_running_app();
        powershell(REMOVE_SHORTCUTS, &[]).map_err(|e| format!("could not remove the shortcuts: {e}"))?;
        let _ = reg(&["delete", REG_KEY, "/f"]);
        for f in ["r1ctl.exe", "r1ctl.ico"] {
            let p = dir.join(f);
            if p.exists() { std::fs::remove_file(&p).map_err(|e| format!("could not delete {f}: {e}"))? }
        }
        Ok(())
    }

    /// uninstall.exe cannot delete itself while running: a hidden cmd removes the folder after we exit.
    fn schedule_self_delete() {
        let dir = install_dir();
        let me = std::env::current_exe().ok();
        if me.as_deref().map(|m| m.starts_with(&dir)) != Some(true) { return }
        // raw_arg: Rust's normal quoting (\") is not understood by cmd.exe
        let _ = hidden("cmd.exe")
            .env("R1_DIR", &dir)
            .raw_arg("/D /C \"ping 127.0.0.1 -n 3 >nul & rmdir /s /q \"%R1_DIR%\"\"")
            .current_dir(std::env::temp_dir())
            .spawn();
    }

    // ---------------------------------------------------------------- icon

    /// Original app icon (teal ring), or the Attack Shark logo when the official software is installed.
    fn icon_rgba() -> (Vec<u8>, usize) {
        // the app's own imported copy first (survives removing the official software), then the vendor install
        let user = std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join(r"r1ctl\assets\logo_1.png"));
        let vendor = user.into_iter()
            .chain(["ProgramFiles(x86)", "ProgramFiles"].iter()
                .filter_map(|v| std::env::var_os(v))
                .map(|p| PathBuf::from(p).join(r"Attack Shark Software\res\skins\logo_1.png")))
            .find(|p| p.is_file())
            .and_then(|p| decode_png(&p));
        if let Some((mut px, w, h)) = vendor {
            to_blue(&mut px);
            let s = 128usize;
            let mut out = vec![0u8; s * s * 4];
            let scale = (s as f32 - 8.0) / w.max(h) as f32;
            let (dw, dh) = ((w as f32 * scale) as usize, (h as f32 * scale) as usize);
            let (ox, oy) = ((s - dw) / 2, (s - dh) / 2);
            for y in 0..dh {
                for x in 0..dw {
                    let (sx, sy) = (((x as f32 / scale) as usize).min(w - 1), ((y as f32 / scale) as usize).min(h - 1));
                    let si = (sy * w + sx) * 4;
                    let di = ((y + oy) * s + x + ox) * 4;
                    out[di..di + 4].copy_from_slice(&px[si..si + 4]);
                }
            }
            return (out, s);
        }
        let s = 256usize;
        let mut out = vec![0u8; s * s * 4];
        let c = s as f32 / 2.0;
        for y in 0..s {
            for x in 0..s {
                let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
                let d = (dx * dx + dy * dy).sqrt();
                let i = (y * s + x) * 4;
                let cov = |r: f32| (r - d + 0.5).clamp(0.0, 1.0);
                let disc = cov(120.0);
                if disc == 0.0 { continue }
                let ring = cov(104.0) - cov(84.0);
                let dot = cov(34.0);
                let a = (ring + dot).clamp(0.0, 1.0);
                let col = [
                    (0x11 as f32 * (1.0 - a) + 0x00 as f32 * a) as u8,
                    (0x14 as f32 * (1.0 - a) + 0xd1 as f32 * a) as u8,
                    (0x1b as f32 * (1.0 - a) + 0xc1 as f32 * a) as u8,
                ];
                out[i..i + 3].copy_from_slice(&col);
                out[i + 3] = (disc * 255.0) as u8;
            }
        }
        (out, s)
    }

    fn to_blue(px: &mut [u8]) {
        for p in px.chunks_exact_mut(4) {
            let [r, g, b] = [p[0], p[1], p[2]].map(|v| v as f32 / 255.0);
            let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
            let d = mx - mn;
            if d < 0.08 { continue }
            let h = if mx == r { 60.0 * (((g - b) / d).rem_euclid(6.0)) }
                    else if mx == g { 60.0 * ((b - r) / d + 2.0) }
                    else { 60.0 * ((r - g) / d + 4.0) };
            let s = d / mx;
            // warm hues (330°..90°) → 225°..190°
            let w = if h >= 300.0 { 0.0 } else { (h / 70.0).clamp(0.0, 1.0) };
            let nh = 225.0 - 35.0 * w;
            let v = mx.max(0.55 + 0.45 * mx * w);
            let c = v * s;
            let x = c * (1.0 - ((nh / 60.0) % 2.0 - 1.0).abs());
            let m = v - c;
            let (r1, g1, b1) = match (nh / 60.0) as u32 { 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (0.0, c, x) };
            p[0] = ((r1 + m) * 255.0) as u8;
            p[1] = ((g1 + m) * 255.0) as u8;
            p[2] = ((b1 + m) * 255.0) as u8;
        }
    }

    fn decode_png(p: &Path) -> Option<(Vec<u8>, usize, usize)> {
        let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).ok()?));
        d.set_transformations(png::Transformations::normalize_to_color8());
        let mut r = d.read_info().ok()?;
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).ok()?;
        let src = &buf[..info.buffer_size()];
        let px = match info.color_type {
            png::ColorType::Rgba => src.to_vec(),
            png::ColorType::Rgb => src.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
            _ => return None,
        };
        Some((px, info.width as usize, info.height as usize))
    }

    /// ICO file holding one PNG-compressed image (supported since Windows Vista).
    fn make_ico() -> Vec<u8> {
        let (rgba, s) = icon_rgba();
        let mut png_bytes = Vec::new();
        {
            let mut e = png::Encoder::new(&mut png_bytes, s as u32, s as u32);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            let mut w = e.write_header().expect("png");
            w.write_image_data(&rgba).expect("png");
        }
        let mut ico = vec![0, 0, 1, 0, 1, 0];
        let dim = if s >= 256 { 0 } else { s as u8 };
        ico.extend_from_slice(&[dim, dim, 0, 0, 1, 0, 32, 0]);
        ico.extend_from_slice(&(png_bytes.len() as u32).to_le_bytes());
        ico.extend_from_slice(&22u32.to_le_bytes());
        ico.extend_from_slice(&png_bytes);
        ico
    }

    // ---------------------------------------------------------------- UI

    #[derive(Clone)]
    enum Stage { Ready, Working, Done(Result<String, String>) }

    struct Setup {
        uninstall_mode: bool,
        installed: bool,
        desktop: bool,
        launch: bool,
        stage: Stage,
        result: Arc<Mutex<Option<Result<String, String>>>>,
        exe: Option<PathBuf>,
    }

    pub fn run() -> eframe::Result {
        let args: Vec<String> = std::env::args().collect();
        // headless modes for scripting / tests
        if args.iter().any(|a| a == "--silent") {
            let r = if args.iter().any(|a| a == "--uninstall") { uninstall().map(|_| String::new()) }
                    else { install(args.iter().any(|a| a == "--desktop")).map(|p| p.display().to_string()) };
            if args.iter().any(|a| a == "--uninstall") && r.is_ok() { schedule_self_delete() }
            std::process::exit(if r.is_ok() { 0 } else { 1 });
        }
        // same language as the app: R1CTL_LANG > app setting "dil" > system language
        let pref = std::env::var("R1CTL_LANG").ok().or_else(saved_lang);
        let li = pref.as_deref().and_then(lang::index_of).unwrap_or_else(lang::detect);
        lang::set_current(if lang::font_available(li) { li } else { lang::EN });
        let (rgba, s) = icon_rgba();
        let opts = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title(tr::t().title)
                .with_inner_size([520.0, 430.0])
                .with_resizable(false)
                .with_maximize_button(false)
                .with_icon(egui::IconData { rgba, width: s as u32, height: s as u32 }),
            ..Default::default()
        };
        let setup = Setup {
            uninstall_mode: args.iter().any(|a| a == "--uninstall"),
            installed: install_dir().join("r1ctl.exe").is_file(),
            desktop: true,
            launch: true,
            stage: Stage::Ready,
            result: Arc::new(Mutex::new(None)),
            exe: None,
        };
        eframe::run_native("R1 Control Setup", opts, Box::new(|cc| {
            style(&cc.egui_ctx);
            lang::install_fonts(&cc.egui_ctx, lang::current(), false);
            Ok(Box::new(setup))
        }))
    }

    impl Setup {
        fn start(&mut self, ctx: &egui::Context) {
            self.stage = Stage::Working;
            let slot = self.result.clone();
            let (un, desktop) = (self.uninstall_mode, self.desktop);
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let r = if un { uninstall().map(|_| String::new()) } else { install(desktop).map(|p| p.display().to_string()) };
                *slot.lock().unwrap() = Some(r);
                ctx.request_repaint();
            });
        }
    }

    impl eframe::App for Setup {
        fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
            if let Some(r) = self.result.lock().unwrap().take() {
                if let Ok(p) = &r { if !p.is_empty() { self.exe = Some(PathBuf::from(p)) } }
                self.stage = Stage::Done(r);
            }
            let t = tr::t();
            egui::CentralPanel::default()
                .frame(egui::Frame::default().fill(BG).inner_margin(Margin::same(28)))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (r, p) = ui.allocate_painter(Vec2::splat(46.0), Sense::hover());
                        let c = r.rect.center();
                        p.circle_filled(c, 22.0, ACCENT_DIM);
                        p.circle_stroke(c, 22.0, Stroke::new(2.5_f32, ACCENT));
                        p.text(c, egui::Align2::CENTER_CENTER, "R1", FontId::proportional(17.0), TEXT);
                        ui.add_space(8.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(APP).size(24.0).strong().color(TEXT));
                            ui.label(RichText::new(d(&t.tagline.replace("{}", VERSION))).size(12.5).color(MUTED));
                        });
                    });
                    ui.add_space(22.0);
                    egui::Frame::default().fill(CARD).stroke(Stroke::new(1.0_f32, LINE))
                        .corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(18))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            match (&self.stage, self.uninstall_mode) {
                                (Stage::Ready, false) => {
                                    ui.label(RichText::new(d(if self.installed { t.h_update } else { t.h_install })).size(16.0).strong().color(TEXT));
                                    ui.label(RichText::new(d(t.no_admin)).size(12.5).color(MUTED));
                                    ui.label(RichText::new(install_dir().display().to_string()).size(12.0).monospace().color(ACCENT));
                                    ui.add_space(10.0);
                                    ui.checkbox(&mut self.desktop, RichText::new(d(t.desktop)).color(TEXT));
                                    ui.checkbox(&mut self.launch, RichText::new(d(t.launch)).color(TEXT));
                                    ui.label(RichText::new(d(t.start_note)).size(11.5).color(MUTED));
                                }
                                (Stage::Ready, true) => {
                                    ui.label(RichText::new(d(t.h_remove)).size(16.0).strong().color(TEXT));
                                    ui.label(RichText::new(d(t.remove_note)).size(12.5).color(MUTED));
                                    ui.label(RichText::new(install_dir().display().to_string()).size(12.0).monospace().color(MUTED));
                                }
                                (Stage::Working, un) => {
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Spinner::new().size(20.0).color(ACCENT));
                                        ui.label(RichText::new(d(if un { t.removing } else { t.installing })).size(15.0).color(TEXT));
                                    });
                                }
                                (Stage::Done(Ok(_)), un) => {
                                    ui.label(RichText::new(d(if un { t.ok_remove } else { t.ok_install })).size(17.0).strong().color(OK));
                                    ui.label(RichText::new(d(if un { t.sub_remove } else { t.sub_install })).size(12.5).color(MUTED));
                                }
                                (Stage::Done(Err(e)), _) => {
                                    ui.label(RichText::new(d(t.failed)).size(17.0).strong().color(BAD));
                                    ui.label(RichText::new(e).size(12.5).color(TEXT));
                                }
                            }
                        });
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                match (&self.stage, self.uninstall_mode) {
                                    (Stage::Ready, un) => {
                                        let label = d(if un { t.b_remove } else if self.installed { t.b_update } else { t.b_install });
                                        if ui.add(primary(&label, un)).clicked() { self.start(ctx) }
                                        if ui.add(secondary(&d(t.b_cancel))).clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close) }
                                    }
                                    (Stage::Working, _) => {}
                                    (Stage::Done(r), un) => {
                                        let ok = r.is_ok();
                                        if ui.add(primary(&d(if ok && !un && self.launch { t.b_open } else { t.b_close }), false)).clicked() {
                                            if ok && !un && self.launch {
                                                if let Some(exe) = &self.exe {
                                                    let _ = Command::new(exe).current_dir(exe.parent().unwrap()).spawn();
                                                }
                                            }
                                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                        }
                                        if !ok && ui.add(secondary(&d(t.b_retry))).clicked() { self.stage = Stage::Ready }
                                    }
                                }
                            });
                        });
                    });
                });
        }

        fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
            if self.uninstall_mode && matches!(self.stage, Stage::Done(Ok(_))) { schedule_self_delete() }
        }
    }

    fn d(s: &str) -> String { lang::d(s) }

    /// Language chosen in the app (%APPDATA%\r1ctl\ayarlar.txt, key "dil").
    fn saved_lang() -> Option<String> {
        let p = PathBuf::from(std::env::var_os("APPDATA")?).join("r1ctl").join("ayarlar.txt");
        std::fs::read_to_string(p).ok()?.lines().find_map(|l| l.strip_prefix("dil=").map(|v| v.trim().to_string()))
    }

    fn primary(text: &str, danger: bool) -> egui::Button<'static> {
        let fill = if danger { BAD } else { ACCENT };
        egui::Button::new(RichText::new(text.to_string()).size(14.0).strong().color(BG))
            .fill(fill).stroke(Stroke::new(1.0_f32, fill)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(110.0, 36.0))
    }

    fn secondary(text: &str) -> egui::Button<'static> {
        egui::Button::new(RichText::new(text.to_string()).size(14.0).color(TEXT))
            .fill(CARD_HI).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(100.0, 36.0))
    }

    fn style(ctx: &egui::Context) {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT_DIM;
        v.widgets.inactive.bg_fill = LINE;
        v.widgets.hovered.bg_fill = ACCENT_DIM;
        v.widgets.active.bg_fill = ACCENT;
        ctx.set_visuals(v);
        ctx.style_mut(|s| s.spacing.item_spacing = Vec2::new(8.0, 8.0));
    }
}
