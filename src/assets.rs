//! Vendor artwork (Attack Shark logo + R1 product photo).
//!
//! These images belong to Attack Shark and are **not** shipped in this repository.
//! At runtime they are looked up, in order, in:
//!   1. `$R1CTL_ASSETS`
//!   2. `assets/` next to the executable
//!   3. the per-user data dir (`%APPDATA%\r1ctl\assets`, `~/.local/share/r1ctl/assets`),
//!      filled by `r1ctl import-assets <dir>`
//!   4. the official Attack Shark Software install folder (Windows)
//! If nothing is found the UI falls back to drawn shapes.

use std::path::{Path, PathBuf};

pub const LOGO_ICON: &str = "logo_1.png";
pub const LOGO_WIDE: &str = "logo_2.png";
pub const MOUSE: &str = "ms_3/mouse.png";
const ALL: [&str; 3] = [LOGO_ICON, LOGO_WIDE, MOUSE];

#[derive(Clone)]
pub struct Rgba {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

/// Numbered button badge found in the product photo (pixel coords).
#[derive(Clone, Copy, Debug)]
pub struct Badge {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MouseColor {
    Black,
    Red,
    White,
}

impl MouseColor {
    pub const ALL: [MouseColor; 3] = [MouseColor::Black, MouseColor::Red, MouseColor::White];
    pub fn name(self) -> &'static str {
        match self { Self::Black => "Siyah", Self::Red => "Kırmızı", Self::White => "Beyaz" }
    }
    pub fn key(self) -> &'static str {
        match self { Self::Black => "siyah", Self::Red => "kirmizi", Self::White => "beyaz" }
    }
    pub fn from_key(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == s.trim())
    }
    pub fn swatch(self) -> [u8; 3] {
        match self { Self::Black => [0x1c, 0x1d, 0x21], Self::Red => [0xe3, 0x2b, 0x3b], Self::White => [0xf2, 0xf2, 0xf2] }
    }
}

fn user_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    { std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("r1ctl")) }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|d| d.join("r1ctl"))
    }
}

fn vendor_dirs() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut v = Vec::new();
    #[cfg(windows)]
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(p) = std::env::var_os(var) {
            v.push(PathBuf::from(p).join("Attack Shark Software").join("res").join("skins"));
        }
    }
    v
}

pub fn search_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(p) = std::env::var_os("R1CTL_ASSETS") { v.push(PathBuf::from(p)) }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        v.push(d.join("assets"))
    }
    if let Some(d) = user_dir() { v.push(d.join("assets")) }
    v.extend(vendor_dirs());
    v
}

/// Folder that holds the first available copy of `rel`.
pub fn find(rel: &str) -> Option<PathBuf> {
    search_dirs().into_iter().map(|d| d.join(rel)).find(|p| p.is_file())
}

pub fn load(rel: &str) -> Option<Rgba> {
    decode_png(&find(rel)?).ok()
}

pub fn decode_png(path: &Path) -> Result<Rgba, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(f));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut rd = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; rd.output_buffer_size()];
    let info = rd.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (w, h) = (info.width as usize, info.height as usize);
    let src = &buf[..info.buffer_size()];
    let px: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => src.to_vec(),
        png::ColorType::Rgb => src.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => src.chunks_exact(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        png::ColorType::Grayscale => src.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("çözülemeyen PNG".into()),
    };
    Ok(Rgba { w, h, px })
}

/// Copy the artwork from a vendor install / skins folder into the user data dir.
pub fn import(from: &Path) -> Result<PathBuf, String> {
    let candidates = [from.to_path_buf(), from.join("skins"), from.join("res").join("skins")];
    let src = candidates.iter().find(|d| d.join(MOUSE).is_file())
        .ok_or_else(|| format!("{} içinde {MOUSE} bulunamadı", from.display()))?;
    let dst = user_dir().ok_or("kullanıcı klasörü bulunamadı")?.join("assets");
    for rel in ALL {
        let to = dst.join(rel);
        std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::copy(src.join(rel), &to).map_err(|e| format!("{rel}: {e}"))?;
    }
    Ok(dst)
}

/// Find the red numbered badges baked into the product photo.
pub fn find_badges(img: &Rgba) -> Vec<Badge> {
    let (w, h) = (img.w, img.h);
    let red = |i: usize| {
        let p = &img.px[i * 4..i * 4 + 4];
        p[3] > 128 && p[0] > 150 && p[1] < 90 && p[2] < 90
    };
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for start in 0..w * h {
        if seen[start] || !red(start) { continue }
        let (mut n, mut x0, mut x1, mut y0, mut y1) = (0usize, w, 0usize, h, 0usize);
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(i) = stack.pop() {
            n += 1;
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y);
            let mut push = |j: usize| if !seen[j] && red(j) { seen[j] = true; stack.push(j) };
            if x > 0 { push(i - 1) }
            if x + 1 < w { push(i + 1) }
            if y > 0 { push(i - w) }
            if y + 1 < h { push(i + w) }
        }
        // the white digit is a hole in the blob, so use the bounding box
        let (bw, bh) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
        if n >= 25 && (bw / bh - 1.0).abs() < 0.35 {
            out.push(Badge { x: (x0 + x1) as f32 / 2.0, y: (y0 + y1) as f32 / 2.0, r: bw.max(bh) / 2.0 });
        }
    }
    out
}

/// Repaint the white shell of the photo in another colour, keeping shading,
/// the scroll wheel, the LED and the numbered badges.
pub fn tint(img: &Rgba, color: MouseColor, badges: &[Badge]) -> Rgba {
    let mut out = img.clone();
    if color == MouseColor::White { return out }
    for y in 0..img.h {
        for x in 0..img.w {
            if badges.iter().any(|b| {
                let (dx, dy) = (x as f32 - b.x, y as f32 - b.y);
                dx * dx + dy * dy <= (b.r + 1.5) * (b.r + 1.5)
            }) { continue }
            let i = (y * img.w + x) * 4;
            let [r, g, b, a] = [img.px[i], img.px[i + 1], img.px[i + 2], img.px[i + 3]];
            if a == 0 { continue }
            let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
            if mx - mn > 40 { continue } // coloured detail (LED)
            let l = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
            if color == MouseColor::Red && l < 0.45 { continue } // scroll wheel, seams

            let rgb = match color {
                // the real black R1 has a silver scroll wheel and DPI button
                MouseColor::Black if l < 0.28 => {
                    let v = 70.0 + (0.28 - l) * 400.0;
                    [v, v, v + 4.0]
                }
                MouseColor::Black => {
                    let v = 14.0 + l.powf(2.2) * 62.0;
                    [v, v, v + 3.0]
                }
                MouseColor::Red => {
                    let [br, bg, bb] = color.swatch();
                    let f = 0.50 + 0.50 * l.powf(2.0);
                    let spec = ((l - 0.95).max(0.0) * 2.0).min(0.10) * 255.0;
                    [br as f32 * f + spec, bg as f32 * f + spec, bb as f32 * f + spec]
                }
                MouseColor::White => unreachable!(),
            };
            for k in 0..3 { out.px[i + k] = rgb[k].clamp(0.0, 255.0) as u8 }
        }
    }
    out
}

/// Small key=value settings file next to the imported assets.
pub fn settings_path() -> Option<PathBuf> {
    user_dir().map(|d| d.join("ayarlar.txt"))
}

pub fn load_setting(key: &str) -> Option<String> {
    let s = std::fs::read_to_string(settings_path()?).ok()?;
    s.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=').map(str::to_string))
}

pub fn save_setting(key: &str, val: &str) {
    let Some(p) = settings_path() else { return };
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let mut lines: Vec<String> = old.lines().filter(|l| !l.starts_with(&format!("{key}="))).map(String::from).collect();
    lines.push(format!("{key}={val}"));
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    let _ = std::fs::write(p, lines.join("\n") + "\n");
}

/// Turn the orange/yellow Attack Shark logo blue, keeping its gradient:
/// red/orange → deep blue, yellow → light blue. Grey/white pixels are untouched.
pub fn to_blue(img: &mut Rgba) {
    for p in img.px.chunks_exact_mut(4) {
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
