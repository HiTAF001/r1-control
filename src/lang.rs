//! Language detection, system fonts for non-Latin scripts and Arabic display shaping.
//! Shared with the installer (`installer/src/main.rs` includes this file via #[path]).
#![allow(dead_code)]

use eframe::egui;
use std::sync::atomic::{AtomicUsize, Ordering};

/// (code, native name). Index order is used by the translation tables.
pub const LANGS: [(&str, &str); 17] = [
    ("en", "English"),
    ("tr", "Türkçe"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("es", "Español"),
    ("pt", "Português"),
    ("it", "Italiano"),
    ("pl", "Polski"),
    ("fi", "Suomi"),
    ("ru", "Русский"),
    ("uk", "Українська"),
    ("vi", "Tiếng Việt"),
    ("id", "Bahasa Indonesia"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh", "简体中文"),
    ("ar", "العربية"),
];
pub const EN: usize = 0;
const JA: usize = 13;
const KO: usize = 14;
const ZH: usize = 15;
pub const AR: usize = 16;

static CURRENT: AtomicUsize = AtomicUsize::new(EN);

pub fn current() -> usize { CURRENT.load(Ordering::Relaxed) }
pub fn set_current(i: usize) { CURRENT.store(i.min(LANGS.len() - 1), Ordering::Relaxed) }
pub fn index_of(code: &str) -> Option<usize> {
    let c = code.trim().to_ascii_lowercase();
    LANGS.iter().position(|(k, _)| c == *k || c.starts_with(&format!("{k}-")) || c.starts_with(&format!("{k}_")))
}

/// Operating-system UI language, English when unknown.
pub fn detect() -> usize {
    #[cfg(windows)]
    {
        // GetUserDefaultUILanguage → LANGID; low 10 bits = primary language
        #[link(name = "kernel32")]
        extern "system" { fn GetUserDefaultUILanguage() -> u16; }
        let primary = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
        let code = match primary {
            0x09 => "en", 0x1f => "tr", 0x07 => "de", 0x0c => "fr", 0x0a => "es", 0x16 => "pt",
            0x10 => "it", 0x15 => "pl", 0x0b => "fi", 0x19 => "ru", 0x22 => "uk", 0x2a => "vi",
            0x21 => "id", 0x11 => "ja", 0x12 => "ko", 0x04 => "zh", 0x01 => "ar", _ => "en",
        };
        index_of(code).unwrap_or(EN)
    }
    #[cfg(not(windows))]
    {
        for var in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(v) = std::env::var(var) {
                let first = v.split(':').next().unwrap_or("");
                if first.is_empty() || first == "C" || first == "POSIX" { continue }
                return index_of(&first[..first.len().min(2)]).unwrap_or(EN);
            }
        }
        EN
    }
}

// ------------------------------------------------------------------ fonts

fn font_candidates(lang: usize) -> &'static [(&'static str, u32)] {
    #[cfg(windows)]
    {
        match lang {
            JA => &[(r"C:\Windows\Fonts\YuGothM.ttc", 0), (r"C:\Windows\Fonts\meiryo.ttc", 0), (r"C:\Windows\Fonts\msgothic.ttc", 0)],
            KO => &[(r"C:\Windows\Fonts\malgun.ttf", 0), (r"C:\Windows\Fonts\gulim.ttc", 0)],
            ZH => &[(r"C:\Windows\Fonts\msyh.ttc", 0), (r"C:\Windows\Fonts\simsun.ttc", 0)],
            // general fallback: Vietnamese, Arabic presentation forms, misc symbols
            _ => &[(r"C:\Windows\Fonts\segoeui.ttf", 0), (r"C:\Windows\Fonts\tahoma.ttf", 0)],
        }
    }
    #[cfg(not(windows))]
    {
        match lang {
            JA => &[("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0), ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 0),
                    ("/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc", 0), ("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf", 0)],
            KO => &[("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 1), ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 1),
                    ("/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc", 1), ("/usr/share/fonts/truetype/nanum/NanumGothic.ttf", 0)],
            ZH => &[("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2), ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 2),
                    ("/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc", 2), ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
                    ("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf", 0)],
            _ => &[("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 0), ("/usr/share/fonts/TTF/DejaVuSans.ttf", 0),
                   ("/usr/share/fonts/dejavu/DejaVuSans.ttf", 0), ("/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf", 0)],
        }
    }
}

fn load_font(lang: usize) -> Option<egui::FontData> {
    font_candidates(lang).iter().find_map(|(p, idx)| {
        let bytes = std::fs::read(p).ok()?;
        let mut fd = egui::FontData::from_owned(bytes);
        fd.index = *idx;
        Some(fd)
    })
}

/// Can text in `lang` be drawn on this machine?
pub fn font_available(lang: usize) -> bool {
    !matches!(lang, JA | KO | ZH) || font_candidates(lang).iter().any(|(p, _)| std::path::Path::new(p).is_file())
}

/// Font family for UI symbols (egui's bundled fonts only).
pub const ICONS: &str = "icons";

/// Default egui fonts + system fallbacks. `all` also adds every CJK font (for the language list).
pub fn install_fonts(ctx: &egui::Context, lang: usize, all: bool) {
    let mut fonts = egui::FontDefinitions::default();
    // symbols (◎ ⚡ …) always come from egui's own fonts, whatever the UI script
    let icons = fonts.families[&egui::FontFamily::Proportional].clone();
    fonts.families.insert(egui::FontFamily::Name(ICONS.into()), icons);
    let mut order: Vec<usize> = vec![lang];
    if all { order.extend([ZH, JA, KO]) }
    order.push(EN); // general fallback (Latin ext., Vietnamese, Arabic)
    let mut seen = Vec::new();
    for l in order {
        let key = match l { JA | KO | ZH => l, _ => EN };
        if seen.contains(&key) { continue }
        seen.push(key);
        if let Some(fd) = load_font(key) {
            let name = format!("sys-{key}");
            fonts.font_data.insert(name.clone(), std::sync::Arc::new(fd));
            for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                let list = fonts.families.entry(fam.clone()).or_default();
                // a CJK UI is drawn entirely in its own font, so Latin and CJK share one baseline
                if key == lang && matches!(lang, JA | KO | ZH) && fam == egui::FontFamily::Proportional {
                    list.insert(0, name.clone());
                } else {
                    list.push(name.clone());
                }
            }
        }
    }
    ctx.set_fonts(fonts);
}

// ------------------------------------------------------------------ Arabic

/// Text as it must be drawn: identity for text without Arabic; Arabic letters are
/// joined into presentation forms and runs are put into visual (right-to-left) order,
/// since egui has no complex-script shaping.
pub fn d(s: &str) -> String {
    if !s.chars().any(is_arabic) { return s.to_string() }
    s.split('\n').map(|line| visual_rtl(&shape(line))).collect::<Vec<_>>().join("\n")
}

fn is_arabic(c: char) -> bool { matches!(c as u32, 0x0600..=0x06FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF) }

/// (isolated, final, initial, medial); 0 = form does not exist (letter does not join to the next one)
fn forms(c: char) -> Option<[u32; 4]> {
    let f = |iso: u32, dual: bool| if dual { [iso, iso + 1, iso + 2, iso + 3] } else { [iso, iso + 1, 0, 0] };
    Some(match c as u32 {
        0x0621 => [0xFE80, 0, 0, 0],
        0x0622 => f(0xFE81, false), 0x0623 => f(0xFE83, false), 0x0624 => f(0xFE85, false),
        0x0625 => f(0xFE87, false), 0x0626 => f(0xFE89, true), 0x0627 => f(0xFE8D, false),
        0x0628 => f(0xFE8F, true), 0x0629 => f(0xFE93, false), 0x062A => f(0xFE95, true),
        0x062B => f(0xFE99, true), 0x062C => f(0xFE9D, true), 0x062D => f(0xFEA1, true),
        0x062E => f(0xFEA5, true), 0x062F => f(0xFEA9, false), 0x0630 => f(0xFEAB, false),
        0x0631 => f(0xFEAD, false), 0x0632 => f(0xFEAF, false), 0x0633 => f(0xFEB1, true),
        0x0634 => f(0xFEB5, true), 0x0635 => f(0xFEB9, true), 0x0636 => f(0xFEBD, true),
        0x0637 => f(0xFEC1, true), 0x0638 => f(0xFEC5, true), 0x0639 => f(0xFEC9, true),
        0x063A => f(0xFECD, true), 0x0641 => f(0xFED1, true), 0x0642 => f(0xFED5, true),
        0x0643 => f(0xFED9, true), 0x0644 => f(0xFEDD, true), 0x0645 => f(0xFEE1, true),
        0x0646 => f(0xFEE5, true), 0x0647 => f(0xFEE9, true), 0x0648 => f(0xFEED, false),
        0x0649 => f(0xFEEF, false), 0x064A => f(0xFEF1, true),
        _ => return None,
    })
}

fn is_transparent(c: char) -> bool { matches!(c as u32, 0x064B..=0x065F | 0x0670) }
fn joins_next(c: char) -> bool { c == '\u{0640}' || forms(c).is_some_and(|f| f[2] != 0) }
fn joins_prev(c: char) -> bool { c == '\u{0640}' || forms(c).is_some_and(|f| f[1] != 0) }

fn shape(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let Some(f) = forms(c) else { out.push(c); i += 1; continue };
        let prev = cs[..i].iter().rev().find(|c| !is_transparent(**c)).copied();
        let next_idx = (i + 1..cs.len()).find(|&j| !is_transparent(cs[j]));
        let next = next_idx.map(|j| cs[j]);
        let jp = prev.is_some_and(joins_next) && joins_prev(c);
        // lam + alef ligature
        if c == '\u{0644}' {
            if let Some(n) = next {
                let lig = match n { '\u{0622}' => Some(0xFEF5), '\u{0623}' => Some(0xFEF7), '\u{0625}' => Some(0xFEF9), '\u{0627}' => Some(0xFEFB), _ => None };
                if let Some(l) = lig {
                    out.push(char::from_u32(l + jp as u32).unwrap());
                    i = next_idx.unwrap() + 1;
                    continue;
                }
            }
        }
        let jn = joins_next(c) && next.is_some_and(joins_prev);
        let cp = match (jp, jn) { (true, true) => f[3], (true, false) => f[1], (false, true) => f[2], _ => f[0] };
        out.push(char::from_u32(if cp == 0 { f[0] } else { cp }).unwrap());
        i += 1;
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Dir { L, R, N }

/// Minimal bidi for a right-to-left paragraph: Latin/digit runs keep their order, everything is
/// laid out right to left.
fn visual_rtl(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let cls: Vec<Dir> = cs.iter().map(|&c| {
        if is_arabic(c) { Dir::R } else if c.is_alphanumeric() { Dir::L } else { Dir::N }
    }).collect();
    // neutrals between two L characters (spaces in "2.4 GHz", "1000 Hz") stay L, others become R
    let mut res = cls.clone();
    for i in 0..cs.len() {
        if cls[i] != Dir::N { continue }
        let p = cls[..i].iter().rev().find(|d| **d != Dir::N);
        let n = cls[i + 1..].iter().find(|d| **d != Dir::N);
        res[i] = if p == Some(&Dir::L) && n == Some(&Dir::L) { Dir::L } else { Dir::R };
    }
    let mut runs: Vec<(Dir, Vec<char>)> = Vec::new();
    for (c, d) in cs.into_iter().zip(res) {
        match runs.last_mut() {
            Some((rd, v)) if *rd == d => v.push(c),
            _ => runs.push((d, vec![c])),
        }
    }
    let mirror = |c: char| match c { '(' => ')', ')' => '(', '[' => ']', ']' => '[', '<' => '>', '>' => '<', '«' => '»', '»' => '«', _ => c };
    let mut out = String::new();
    for (d, v) in runs.into_iter().rev() {
        if d == Dir::R { out.extend(v.into_iter().rev().map(mirror)) } else { out.extend(v) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arabic_shaping() {
        // "سلام" → seen initial, lam medial, alef final (lam-alef ligature), meem isolated; reversed
        set_current(AR);
        let v = d("سلام");
        let cps: Vec<u32> = v.chars().map(|c| c as u32).collect();
        assert_eq!(cps, vec![0xFEE1, 0xFEFC, 0xFEB3]);
        assert_eq!(d("1000 Hz"), "1000 Hz");
        set_current(EN);
    }
    #[test]
    fn lookup() {
        assert_eq!(index_of("tr_TR.UTF-8"), Some(1));
        assert_eq!(index_of("zh-CN"), Some(ZH));
        assert_eq!(index_of("xx"), None);
    }
}
