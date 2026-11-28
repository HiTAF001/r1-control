//! Modern dark interface (egui). Sidebar + cards, changes are applied to the mouse instantly.

use crate::assets::{self, Badge, MouseColor, Rgba};
use crate::i18n::{self, f};
use crate::lang;
use crate::protocol::*;
use crate::worker::{self, Cmd, Event, Snapshot};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Sense, Stroke, Vec2};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

const BG: Color32 = Color32::from_rgb(0x0d, 0x0f, 0x14);
const SIDEBAR: Color32 = Color32::from_rgb(0x11, 0x14, 0x1b);
const CARD: Color32 = Color32::from_rgb(0x17, 0x1b, 0x24);
const CARD_HI: Color32 = Color32::from_rgb(0x1e, 0x23, 0x2f);
const LINE: Color32 = Color32::from_rgb(0x26, 0x2c, 0x3a);
const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe9, 0xf0);
const MUTED: Color32 = Color32::from_rgb(0x8a, 0x93, 0xa6);
const ACCENT: Color32 = Color32::from_rgb(0x00, 0xd1, 0xc1);
const ACCENT_DIM: Color32 = Color32::from_rgb(0x00, 0x5c, 0x55);
const OK: Color32 = Color32::from_rgb(0x3d, 0xdc, 0x84);
const WARN: Color32 = Color32::from_rgb(0xff, 0xb0, 0x20);
const BAD: Color32 = Color32::from_rgb(0xff, 0x4d, 0x5e);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Performance, Buttons, Power, About }

enum Conn { Searching, Online, Offline(String), Bluetooth, Other(u8) }

struct Toast { text: String, ok: bool, at: Instant }

pub struct App {
    tx: Sender<Cmd>,
    rx: Receiver<Event>,
    conn: Conn,
    page: Page,
    snap: Option<Snapshot>,
    battery: Option<u8>,
    /// heartbeat link flags (bit 1 = charging)
    link: u8,
    /// mouse on the USB cable
    wired: bool,
    dpi_edit: [u32; STAGES],
    /// Text typed into the DPI boxes (applied on Enter / focus loss)
    dpi_text: [String; STAGES],
    logo: Option<egui::TextureHandle>,
    mouse_src: Option<(Rgba, Vec<Badge>)>,
    mouse_tex: Option<(MouseColor, egui::TextureHandle)>,
    mouse_color: MouseColor,
    sleep_edit: f32,
    debounce_edit: u8,
    keep_awake: bool,
    unlock_left: bool,
    toasts: Vec<Toast>,
    /// every CJK font loaded (needed once the language list is shown)
    fonts_all: bool,
    /// language follows the operating system
    lang_auto: bool,
}

pub fn run() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("R1 Control")
        .with_inner_size([1080.0, 720.0])
        .with_min_inner_size([860.0, 560.0]);
    if let Some(mut img) = assets::load(assets::LOGO_ICON) {
        assets::to_blue(&mut img);
        // pad to a square so the taskbar icon is not stretched
        let s = img.w.max(img.h);
        let mut rgba = vec![0u8; s * s * 4];
        let (ox, oy) = ((s - img.w) / 2, (s - img.h) / 2);
        for y in 0..img.h {
            let d = ((y + oy) * s + ox) * 4;
            rgba[d..d + img.w * 4].copy_from_slice(&img.px[y * img.w * 4..(y + 1) * img.w * 4]);
        }
        viewport = viewport.with_icon(egui::IconData { rgba, width: s as u32, height: s as u32 });
    }
    // OpenGL (glow): measured ~85 MB here; wgpu (DX12/Vulkan) used ~340 MB for the same UI
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("R1 Control", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        style(&cc.egui_ctx);
        // language: R1CTL_LANG (screenshots) > saved choice > system language; English if no font
        let pref = std::env::var("R1CTL_LANG").ok().or_else(|| assets::load_setting("dil"));
        let chosen = pref.as_deref().and_then(lang::index_of);
        let lang_auto = chosen.is_none();
        let li = usable(chosen.unwrap_or_else(lang::detect));
        lang::set_current(li);
        lang::install_fonts(&cc.egui_ctx, li, false);
        let (ctx_tx, worker_rx) = channel();
        let (worker_tx, ctx_rx) = channel();
        worker::spawn(cc.egui_ctx.clone(), worker_rx, worker_tx);
        let logo = assets::load(assets::LOGO_WIDE).map(|mut i| { assets::to_blue(&mut i); texture(&cc.egui_ctx, "logo", &i) });
        let mouse_src = assets::load(assets::MOUSE).map(|i| { let b = assets::find_badges(&i); (i, b) });
        let mouse_color = assets::load_setting("renk").and_then(|s| MouseColor::from_key(&s)).unwrap_or(MouseColor::Black);
        Self {
            dpi_text: Default::default(),
            logo,
            mouse_src,
            mouse_tex: None,
            mouse_color,
            tx: ctx_tx,
            rx: ctx_rx,
            conn: Conn::Searching,
            // R1CTL_PAGE opens a given page directly (used for screenshots)
            page: match std::env::var("R1CTL_PAGE").as_deref() {
                Ok("tuslar") => Page::Buttons,
                Ok("guc") => Page::Power,
                Ok("hakkinda") => Page::About,
                _ => Page::Performance,
            },
            snap: None,
            battery: None,
            link: 0,
            wired: false,
            dpi_edit: [800; STAGES],
            sleep_edit: 30.0,
            debounce_edit: 4,
            keep_awake: false,
            unlock_left: false,
            toasts: Vec::new(),
            fonts_all: false,
            lang_auto,
        }
    }

    /// Heartbeat bit 1: set while the mouse is on a cable and charging (live-tested 2026-11-28).
    fn charging(&self) -> bool { self.battery.is_some() && self.link & 0x02 != 0 }

    fn toast(&mut self, text: impl Into<String>, ok: bool) {
        self.toasts.push(Toast { text: text.into(), ok, at: Instant::now() });
    }

    fn send(&self, pkt: [u8; REPORT_LEN], label: &str) {
        let _ = self.tx.send(Cmd::Write(pkt, label.to_string()));
    }

    /// Product photo in the chosen colour (re-tinted only when the colour changes).
    fn mouse_texture(&mut self, ctx: &egui::Context) -> Option<(egui::TextureHandle, Vec<Badge>, Vec2)> {
        let (src, badges) = self.mouse_src.as_ref()?;
        if self.mouse_tex.as_ref().map(|t| t.0) != Some(self.mouse_color) {
            let img = assets::tint(src, self.mouse_color, badges);
            self.mouse_tex = Some((self.mouse_color, texture(ctx, "mouse", &img)));
        }
        let tex = self.mouse_tex.as_ref()?.1.clone();
        Some((tex, badges.clone(), Vec2::new(src.w as f32, src.h as f32)))
    }

    /// Draws the photo at `height` px tall; returns false if the artwork is not available.
    fn mouse_photo(&mut self, ui: &mut egui::Ui, height: f32, badges: bool) -> bool {
        let Some((tex, list, size)) = self.mouse_texture(ui.ctx()) else { return false };
        let scale = height / size.y;
        let r = ui.add(egui::Image::new((tex.id(), size * scale))).rect;
        if badges {
            for b in list {
                let c = r.min + Vec2::new(b.x, b.y) * scale;
                ui.painter().circle_stroke(c, b.r * scale + 1.0, Stroke::new(1.5_f32, BG));
            }
        }
        true
    }

    fn color_picker(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for c in MouseColor::ALL {
                let sel = self.mouse_color == c;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                let [r, g, b] = c.swatch();
                let p = ui.painter();
                if sel { p.circle_stroke(rect.center(), 12.5, Stroke::new(2.0_f32, ACCENT)); }
                p.circle_filled(rect.center(), 9.0, Color32::from_rgb(r, g, b));
                p.circle_stroke(rect.center(), 9.0, Stroke::new(1.0_f32, LINE));
                let resp = resp.on_hover_text(d(color_name(c)));
                if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand) }
                if resp.clicked() && !sel {
                    self.mouse_color = c;
                    assets::save_setting("renk", c.key());
                }
            }
            ui.label(RichText::new(d(color_name(self.mouse_color))).size(12.5).color(MUTED));
        });
    }

    fn sync_edits(&mut self) {
        if let Some(s) = &self.snap {
            for i in 0..STAGES {
                self.dpi_edit[i] = s.dpi.dpi(i);
                self.dpi_text[i] = self.dpi_edit[i].to_string();
            }
            self.sleep_edit = s.power.sleep_halfmin() as f32 / 2.0;
            self.debounce_edit = s.power.debounce_ms();
            self.keep_awake = s.power.sleep_halfmin() == SLEEP_HALFMIN_MAX;
            let _ = self.tx.send(Cmd::KeepAwake(self.keep_awake));
        }
    }

    fn pump(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                // a reconnect attempt must not hide "Bluetooth mode" (the worker keeps retrying the receiver)
                Event::Connecting => if self.snap.is_none() && !matches!(self.conn, Conn::Bluetooth | Conn::Other(_)) { self.conn = Conn::Searching },
                Event::Loaded(s) => {
                    self.battery = Some(s.battery_raw);
                    self.link = s.link;
                    self.wired = s.wired;
                    self.snap = Some(s);
                    self.conn = Conn::Online;
                    self.sync_edits();
                }
                Event::Status(a, b) => { self.link = a; self.battery = Some(b) }
                Event::Written(l) => self.toast(f(i18n::t().applied, &[&l]), true),
                Event::Error(e) => self.toast(i18n::err(&e), false),
                Event::OtherModel(code, wired) => {
                    self.snap = None;
                    self.wired = wired;
                    self.conn = Conn::Other(code);
                }
                Event::Bluetooth => {
                    self.snap = None;
                    self.battery = None;
                    self.conn = Conn::Bluetooth;
                }
                Event::Disconnected(e) => {
                    if self.snap.is_some() { self.toast(i18n::t().lost, false) }
                    self.snap = None;
                    self.battery = None;
                    self.conn = Conn::Offline(e);
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.pump();
        ctx.request_repaint_after(Duration::from_millis(500));

        egui::SidePanel::left("nav")
            .exact_width(230.0)
            .resizable(false)
            .frame(egui::Frame::default().fill(SIDEBAR).inner_margin(Margin::symmetric(18, 22)))
            .show(ctx, |ui| self.sidebar(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(BG).inner_margin(Margin::symmetric(30, 24)))
            .show(ctx, |ui| {
                self.header(ui);
                ui.add_space(18.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match (&self.conn, self.snap.is_some()) {
                        (_, true) => match self.page {
                            Page::Performance => self.page_performance(ui),
                            Page::Buttons => self.page_buttons(ui),
                            Page::Power => self.page_power(ui),
                            Page::About => self.page_about(ui),
                        },
                        _ if self.page == Page::About => self.page_about(ui),
                        (Conn::Bluetooth, _) => notice_state(ui, i18n::t().bt_title, i18n::t().bt_hint, true),
                        (Conn::Other(c), _) => notice_state(ui, &f(i18n::t().other_title, &[&format!("{c:02X}")]), i18n::t().other_hint, false),
                        (Conn::Offline(e), _) => empty_state(ui, i18n::t().nf_title, &format!("{}\n{}", i18n::err(e), i18n::t().nf_hint)),
                        _ => empty_state(ui, i18n::t().srch_title, i18n::t().srch_sub),
                    }
                });
            });

        self.draw_toasts(ctx);
    }
}

// ------------------------------------------------------------------ layout pieces

impl App {
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let l = i18n::t();
        if let Some(logo) = &self.logo {
            let s = logo.size_vec2();
            let w = ui.available_width().min(s.x);
            ui.add(egui::Image::new((logo.id(), Vec2::new(w, s.y * w / s.x))));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("R1 Control").size(15.0).strong().color(TEXT));
                ui.label(RichText::new("· R1").size(12.0).color(MUTED));
            });
        } else {
            ui.horizontal(|ui| {
                let (r, p) = ui.allocate_painter(Vec2::splat(30.0), Sense::hover());
                let c = r.rect.center();
                p.circle_filled(c, 14.0, ACCENT_DIM);
                p.circle_stroke(c, 14.0, Stroke::new(2.0_f32, ACCENT));
                p.text(c, egui::Align2::CENTER_CENTER, "R1", FontId::proportional(12.0), TEXT);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("R1 Control").size(17.0).strong().color(TEXT));
                    ui.label(RichText::new("Attack Shark R1").size(11.5).color(MUTED));
                });
            });
        }
        ui.add_space(26.0);
        for (p, icon, name) in [
            (Page::Performance, "◎", l.nav_perf),
            (Page::Buttons, "▣", l.nav_buttons),
            (Page::Power, "⚡", l.nav_power),
            (Page::About, "ℹ", l.nav_about),
        ] {
            if nav_item(ui, icon, name, self.page == p).clicked() { self.page = p }
            ui.add_space(4.0);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            let (dot, txt) = match &self.conn {
                Conn::Online => (OK, if self.wired { l.conn_wired } else { l.conn_online }),
                Conn::Searching => (WARN, l.conn_searching),
                Conn::Offline(_) => (BAD, l.conn_offline),
                Conn::Bluetooth => (ACCENT, l.conn_bt),
                Conn::Other(_) => (WARN, if self.wired { l.conn_wired } else { l.conn_online }),
            };
            ui.horizontal(|ui| {
                let (r, p) = ui.allocate_painter(Vec2::splat(10.0), Sense::hover());
                p.circle_filled(r.rect.center(), 4.0, dot);
                ui.label(RichText::new(d(txt)).size(12.5).color(MUTED));
            });
            ui.add_space(6.0);
            if matches!(self.conn, Conn::Online) && ui.add(ghost_button(&d(l.reload))).clicked() {
                let _ = self.tx.send(Cmd::Reload);
            }
        });
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let l = i18n::t();
            let (title, sub) = match self.page {
                Page::Performance => (l.nav_perf, l.sub_perf),
                Page::Buttons => (l.nav_buttons, l.sub_buttons),
                Page::Power => (l.nav_power, l.sub_power),
                Page::About => (l.nav_about, l.sub_about),
            };
            ui.vertical(|ui| {
                ui.label(RichText::new(d(title)).size(26.0).strong().color(TEXT));
                ui.label(RichText::new(d(sub)).size(13.0).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                battery_widget(ui, self.battery, self.charging());
            });
        });
    }

    fn page_performance(&mut self, ui: &mut egui::Ui) {
        let l = i18n::t();
        let Some(snap) = self.snap.clone() else { return };
        let mut dpi = snap.dpi.clone();
        let n = dpi.stage_count().max(1);

        card(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, l.dpi_title, l.dpi_sub);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut count = n as i32;
                    if ui.add_enabled(count < STAGES as i32, small_button("+")).clicked() { count += 1 }
                    ui.label(RichText::new(d(&f(l.stages_n, &[&count]))).color(TEXT));
                    if ui.add_enabled(count > 1, small_button("−")).clicked() { count -= 1 }
                    if count as usize != n {
                        let mut d = dpi.clone();
                        d.set_stage_count(count as usize);
                        for i in n..count as usize { d.set_dpi(i, self.dpi_edit[i].max(400)) }
                        self.send(d.encode(), l.stage_count);
                        if let Some(s) = &mut self.snap { s.dpi = d.clone() }
                        self.sync_edits();
                    }
                });
            });
            ui.add_space(14.0);
            let w = ui.available_width();
            let cols = if w > 1000.0 { 4usize } else { 3 };
            let gap = 12.0;
            let pad = 14.0;
            let cw = ((w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
            for row in 0..n.div_ceil(cols) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for i in row * cols..((row + 1) * cols).min(n) {
                        let active = dpi.active as usize == i + 1;
                        let [r, g, b] = dpi.colors[i];
                        let col = Color32::from_rgb(r, g, b);
                        let mut step: Option<i32> = None;
                        let mut make_active = false;
                        let txt_id = egui::Id::new(("dpi_txt", i));
                        if !ui.ctx().memory(|m| m.has_focus(txt_id)) {
                            self.dpi_text[i] = self.dpi_edit[i].to_string();
                        }
                        let resp = egui::Frame::default()
                            .fill(if active { CARD_HI } else { BG })
                            .stroke(Stroke::new(if active { 2.0_f32 } else { 1.0 }, if active { ACCENT } else { LINE }))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::same(pad as i8))
                            .show(ui, |ui| {
                                let inner_w = cw - 2.0 * pad - 4.0;
                                ui.set_width(inner_w);
                                ui.vertical(|ui| {
                                    let head = ui.horizontal(|ui| {
                                        let (rr, p) = ui.allocate_painter(Vec2::splat(12.0), Sense::hover());
                                        p.circle_filled(rr.rect.center(), 5.0, col);
                                        ui.label(RichText::new(d(&f(l.stage_n, &[&(i + 1)]))).size(12.0).color(MUTED));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if active {
                                                ui.label(RichText::new(d(l.active_badge)).size(10.5).strong().color(ACCENT));
                                            }
                                        });
                                    }).response.rect;
                                    ui.horizontal(|ui| {
                                        let te = egui::TextEdit::singleline(&mut self.dpi_text[i])
                                            .id(txt_id)
                                            .font(FontId::proportional(28.0))
                                            .text_color(TEXT)
                                            .char_limit(5)
                                            .desired_width(inner_w - 46.0)
                                            .background_color(if active { BG } else { CARD })
                                            .margin(Margin::symmetric(8, 4));
                                        let r = ui.add(te);
                                        self.dpi_text[i].retain(|c| c.is_ascii_digit());
                                        if r.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::Text) }
                                        if r.lost_focus() {
                                            if let Ok(v) = self.dpi_text[i].parse::<u32>() {
                                                let v = ((v + DPI_STEP / 2) / DPI_STEP * DPI_STEP).clamp(DPI_MIN, DPI_MAX);
                                                if v != self.dpi_edit[i] {
                                                    self.dpi_edit[i] = v;
                                                    step = Some(0);
                                                }
                                            }
                                            self.dpi_text[i] = self.dpi_edit[i].to_string();
                                        }
                                        ui.label(RichText::new("DPI").size(11.0).color(MUTED));
                                    });
                                    ui.horizontal(|ui| {
                                        for (lbl, delta) in [("−50", -50i32), ("+50", 50)] {
                                            if ui.add(small_button(lbl)).clicked() { step = Some(delta) }
                                        }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if !active && ui.add(small_button(&d(l.make_active))).clicked() { make_active = true }
                                        });
                                    });
                                    head
                                }).inner
                            });
                        let select_rect = resp.inner;
                        if let Some(delta) = step {
                            self.dpi_edit[i] = (self.dpi_edit[i] as i32 + delta).clamp(DPI_MIN as i32, DPI_MAX as i32) as u32;
                            dpi.set_dpi(i, self.dpi_edit[i]);
                            self.dpi_edit[i] = dpi.dpi(i);
                            self.dpi_text[i] = self.dpi_edit[i].to_string();
                            self.send(dpi.encode(), &f(l.stage_set, &[&(i + 1), &dpi.dpi(i)]));
                        }
                        let click = ui.interact(select_rect, ui.id().with(("stage", i)), Sense::click());
                        if click.hovered() && !active { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand) }
                        if (click.clicked() || make_active) && !active {
                            dpi.active = (i + 1) as u8;
                            self.send(dpi.encode(), &f(l.active_stage, &[&(i + 1)]));
                        }
                    }
                });
                ui.add_space(gap);
            }
        });
        ui.add_space(16.0);

        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section_title(ui, l.polling_title, l.polling_sub);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    for r in PollingRate::ALL {
                        let sel = snap.polling == Some(r);
                        if ui.add(pill(&format!("{} Hz", r.hz()), sel)).clicked() && !sel {
                            self.send(r.encode(), &format!("{} {} Hz", l.polling_title, r.hz()));
                            if let Some(s) = &mut self.snap { s.polling = Some(r) }
                        }
                    }
                });
                if snap.polling.is_none() {
                    ui.label(RichText::new(d(l.polling_unknown)).size(11.5).color(MUTED));
                }
            });
            card(&mut cols[1], |ui| {
                section_title(ui, l.sensor_title, l.sensor_sub);
                ui.add_space(8.0);
                let mut ripple = dpi.ripple;
                if toggle_row(ui, "Ripple control", l.ripple_sub, &mut ripple) {
                    dpi.ripple = ripple;
                    self.send(dpi.encode(), "Ripple control");
                }
                ui.add_space(6.0);
                let mut snapv = dpi.angle_snap;
                if toggle_row(ui, "Angle snap", l.angle_sub, &mut snapv) {
                    dpi.angle_snap = snapv;
                    self.send(dpi.encode(), "Angle snap");
                }
            });
        });

        if let Some(s) = &mut self.snap {
            if s.dpi != dpi { s.dpi = dpi }
        }
    }

    fn page_buttons(&mut self, ui: &mut egui::Ui) {
        let l = i18n::t();
        let Some(snap) = self.snap.clone() else { return };
        let mut keys = snap.keys.clone();
        let has_photo = self.mouse_src.is_some();
        ui.horizontal_top(|ui| {
        if has_photo {
            egui::Frame::default().fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(250.0);
                    ui.vertical_centered(|ui| {
                        self.mouse_photo(ui, 380.0, true);
                        ui.add_space(12.0);
                        ui.label(RichText::new(d(l.mouse_color)).size(12.0).color(MUTED));
                        self.color_picker(ui);
                    });
                });
            ui.add_space(8.0);
        }
        ui.vertical(|ui| {
        card(ui, |ui| {
            section_title(ui, l.keys_title, l.keys_sub);
            ui.add_space(12.0);
            for (n, (slot, _)) in BUTTON_SLOTS.into_iter().enumerate() {
                let cur = keys.slots[slot][0];
                let locked = slot == 0 && !self.unlock_left;
                egui::Frame::default().fill(BG).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(14, 10))
                    .stroke(Stroke::new(1.0_f32, LINE))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(slot_name(n)).size(14.5).color(TEXT));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.add_enabled_ui(!locked, |ui| {
                                    egui::ComboBox::from_id_salt(("key", slot))
                                        .width(200.0)
                                        .selected_text(act_name(cur))
                                        .show_ui(ui, |ui| {
                                            for a in ACTIONS {
                                                if ui.selectable_label(a.code == cur, act_name(a.code)).clicked() && a.code != cur {
                                                    keys.slots[slot][0] = a.code;
                                                }
                                            }
                                        });
                                });
                                if locked {
                                    ui.label(RichText::new("🔒").color(MUTED));
                                }
                            });
                        });
                    });
                ui.add_space(6.0);
            }
            ui.add_space(8.0);
            egui::Frame::default()
                .fill(Color32::from_rgb(0x3a, 0x12, 0x18))
                .stroke(Stroke::new(1.5_f32, BAD))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(d(l.lw_title)).size(14.0).strong().color(BAD));
                    ui.label(RichText::new(d(l.lw_body)).size(12.5).color(Color32::from_rgb(0xff, 0xb3, 0xbb)));
                    ui.add_space(4.0);
                    ui.checkbox(&mut self.unlock_left, RichText::new(d(l.lw_check)).size(12.5).strong().color(BAD));
                });
        });
        });
        });
        if keys != snap.keys {
            self.send(keys.encode(), l.key_assign);
            if let Some(s) = &mut self.snap { s.keys = keys }
        }
    }

    fn page_power(&mut self, ui: &mut egui::Ui) {
        let l = i18n::t();
        let Some(snap) = self.snap.clone() else { return };
        let mut power = snap.power.clone();

        card(ui, |ui| {
            ui.horizontal_top(|ui| {
                if self.mouse_src.is_some() {
                    self.mouse_photo(ui, 150.0, false);
                    ui.add_space(18.0);
                }
                ui.vertical(|ui| {
                    section_title(ui, l.bat_title, l.bat_sub);
                    ui.add_space(10.0);
                    match self.battery {
                        Some(b) => {
                            let pct = battery_percent(b);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(pct_text(pct)).size(40.0).strong().color(battery_color(pct)));
                                if self.charging() {
                                    ui.label(RichText::new(format!("⚡ {}", d(l.charging))).size(16.0).strong().color(OK));
                                }
                            });
                            big_bar(ui, pct as f32 / 100.0, battery_color(pct));
                            ui.add_space(4.0);
                            ui.label(RichText::new(d(&f(l.bat_note, &[&b]))).size(11.5).color(MUTED));
                        }
                        None => { ui.label(RichText::new(d(l.waiting)).color(MUTED)); }
                    }
                });
            });
        });
        ui.add_space(16.0);

        card(ui, |ui| {
            section_title(ui, l.sl_title, l.sl_sub);
            ui.add_space(10.0);
            let mut no_sleep = self.keep_awake;
            if toggle_row(ui, l.sl_off, l.sl_off_sub, &mut no_sleep) {
                self.keep_awake = no_sleep;
                let _ = self.tx.send(Cmd::KeepAwake(no_sleep));
                if no_sleep {
                    power.set_sleep_halfmin(SLEEP_HALFMIN_MAX);
                } else {
                    power.set_sleep_halfmin(60);
                }
                self.sleep_edit = power.sleep_halfmin() as f32 / 2.0;
                self.send(power.encode(), if no_sleep { l.sl_off_toast } else { l.sl_on_toast });
            }
            ui.add_space(12.0);
            ui.add_enabled_ui(!self.keep_awake, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(d(l.sl_time)).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(d(&fmt_min(self.sleep_edit))).strong().color(ACCENT));
                    });
                });
                ui.spacing_mut().slider_width = ui.available_width();
                let s = ui.add(egui::Slider::new(&mut self.sleep_edit, (SLEEP_HALFMIN_MIN as f32 / 2.0)..=(SLEEP_HALFMIN_MAX as f32 / 2.0))
                    .step_by(0.5).show_value(false));
                if s.drag_stopped() || (s.changed() && !s.dragged()) {
                    power.set_sleep_halfmin((self.sleep_edit * 2.0).round() as u8);
                    self.send(power.encode(), &f(l.sl_set, &[&fmt_min(self.sleep_edit)]));
                }
            });
        });
        ui.add_space(16.0);

        card(ui, |ui| {
            section_title(ui, l.db_title, l.db_sub);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(d(l.db_label)).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{} ms", self.debounce_edit)).strong().color(ACCENT));
                });
            });
            ui.spacing_mut().slider_width = ui.available_width();
            let s = ui.add(egui::Slider::new(&mut self.debounce_edit, DEBOUNCE_MS_MIN..=DEBOUNCE_MS_MAX).step_by(2.0).show_value(false));
            if s.drag_stopped() || (s.changed() && !s.dragged()) {
                power.set_debounce_ms(self.debounce_edit);
                self.send(power.encode(), &f(l.db_set, &[&power.debounce_ms()]));
            }
        });

        if let Some(s) = &mut self.snap {
            if s.power != power { s.power = power }
        }
    }

    fn page_about(&mut self, ui: &mut egui::Ui) {
        let l = i18n::t();
        let mut choice: Option<Option<usize>> = None;
        let mut list_open = false;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(d(l.language)).size(16.5).strong().color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let native = |i: usize| lang::d(lang::LANGS[i].1);
                    let shown = if self.lang_auto { format!("{} · {}", d(l.lang_auto), native(lang::current())) } else { native(lang::current()) };
                    list_open = egui::ComboBox::from_id_salt("lang").width(260.0).height(640.0).selected_text(shown).show_ui(ui, |ui| {
                        if ui.selectable_label(self.lang_auto, d(l.lang_auto)).clicked() { choice = Some(None) }
                        ui.separator();
                        for i in 0..lang::LANGS.len() {
                            let ok = lang::font_available(i);
                            let txt = if ok { native(i) } else { format!("{} ({})", native(i), d(l.lang_nofont)) };
                            let sel = !self.lang_auto && i == lang::current();
                            if ui.add_enabled(ok, egui::SelectableLabel::new(sel, txt)).clicked() { choice = Some(Some(i)) }
                        }
                    }).inner.is_some();
                });
            });
        });
        if let Some(c) = choice {
            let i = usable(c.unwrap_or_else(lang::detect));
            assets::save_setting("dil", c.map_or("auto", |i| lang::LANGS[i].0));
            self.lang_auto = c.is_none();
            lang::set_current(i);
            lang::install_fonts(ui.ctx(), i, false);
            self.fonts_all = false;
        } else if list_open != self.fonts_all {
            // The Chinese/Japanese/Korean system fonts (~45 MB) are only needed to draw those names
            // in the language list: load them while the list is open, drop them when it closes.
            lang::install_fonts(ui.ctx(), lang::current(), list_open);
            self.fonts_all = list_open;
            ui.ctx().request_repaint();
        }
        ui.add_space(16.0);
        card(ui, |ui| {
            section_title(ui, "R1 Control", &f(l.version, &[&env!("CARGO_PKG_VERSION")]));
            ui.add_space(10.0);
            ui.label(d(l.ab_desc));
            ui.add_space(6.0);
            ui.label(RichText::new(d(l.ab_proto)).size(12.5).color(MUTED));
            ui.add_space(6.0);
            ui.label(RichText::new(d(l.ab_notes)).size(12.5).color(MUTED));
            ui.add_space(6.0);
            let art = match assets::find(assets::MOUSE) {
                Some(p) => format!("{}\n{}", d(l.ab_art_found), p.parent().and_then(|p| p.parent()).unwrap_or(&p).display()),
                None => d(l.ab_art_missing),
            };
            ui.label(RichText::new(art).size(12.0).color(MUTED));
        });
    }

    fn draw_toasts(&mut self, ctx: &egui::Context) {
        self.toasts.retain(|t| t.at.elapsed() < Duration::from_millis(3200));
        if self.toasts.is_empty() { return }
        egui::Area::new(egui::Id::new("toasts"))
            .anchor(egui::Align2::RIGHT_BOTTOM, [-20.0, -20.0])
            .show(ctx, |ui| {
                for t in self.toasts.iter().rev().take(4) {
                    egui::Frame::default().fill(CARD_HI).corner_radius(CornerRadius::same(10))
                        .stroke(Stroke::new(1.0_f32, if t.ok { ACCENT_DIM } else { BAD }))
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(if t.ok { "✔" } else { "✖" }).color(if t.ok { OK } else { BAD }));
                                ui.label(RichText::new(d(&t.text)).color(TEXT));
                            });
                        });
                    ui.add_space(6.0);
                }
            });
    }
}

// ------------------------------------------------------------------ widgets

fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = BG;
    v.faint_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;
    v.slider_trailing_fill = true;
    v.widgets.inactive.bg_fill = LINE;
    v.widgets.inactive.weak_bg_fill = CARD_HI;
    v.widgets.inactive.corner_radius = CornerRadius::same(8);
    v.widgets.hovered.bg_fill = ACCENT_DIM;
    v.widgets.hovered.weak_bg_fill = LINE;
    v.widgets.hovered.corner_radius = CornerRadius::same(8);
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.corner_radius = CornerRadius::same(8);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.window_corner_radius = CornerRadius::same(12);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(12.0, 6.0);
        s.spacing.slider_rail_height = 6.0;
        s.spacing.interact_size.y = 26.0;
    });
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn section_title(ui: &mut egui::Ui, title: &str, sub: &str) {
    ui.vertical(|ui| {
        ui.label(RichText::new(d(title)).size(16.5).strong().color(TEXT));
        ui.label(RichText::new(d(sub)).size(12.0).color(MUTED));
    });
}

fn nav_item(ui: &mut egui::Ui, icon: &str, name: &str, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    if selected || hovered {
        p.rect_filled(rect, CornerRadius::same(10), if selected { CARD_HI } else { CARD });
    }
    if selected {
        let bar = egui::Rect::from_min_size(rect.min + Vec2::new(0.0, 9.0), Vec2::new(3.0, 22.0));
        p.rect_filled(bar, CornerRadius::same(2), ACCENT);
    }
    let col = if selected { TEXT } else { MUTED };
    p.text(rect.min + Vec2::new(18.0, 20.0), egui::Align2::LEFT_CENTER, icon, FontId::new(16.0, egui::FontFamily::Name(lang::ICONS.into())), if selected { ACCENT } else { MUTED });
    p.text(rect.min + Vec2::new(46.0, 20.0), egui::Align2::LEFT_CENTER, d(name), FontId::proportional(14.5), col);
    if hovered { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand) }
    resp
}

fn pill(text: &str, selected: bool) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).size(13.5).color(if selected { BG } else { TEXT }).strong())
        .fill(if selected { ACCENT } else { CARD_HI })
        .stroke(Stroke::new(1.0_f32, if selected { ACCENT } else { LINE }))
        .corner_radius(CornerRadius::same(16))
        .min_size(Vec2::new(78.0, 34.0))
}

fn small_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).size(12.0).color(TEXT))
        .fill(CARD_HI).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(6))
}

fn ghost_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).size(12.5).color(MUTED))
        .fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(8))
}

/// Label + description + toggle switch on the right. Returns true if it changed.
fn toggle_row(ui: &mut egui::Ui, title: &str, sub: &str, on: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(d(title)).size(14.0).color(TEXT));
            ui.label(RichText::new(d(sub)).size(11.5).color(MUTED));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(44.0, 24.0), Sense::click());
            if resp.clicked() {
                *on = !*on;
                changed = true;
            }
            let t = ui.ctx().animate_bool(resp.id, *on);
            let p = ui.painter();
            let bg = Color32::from_rgb(
                lerp(LINE.r(), ACCENT.r(), t), lerp(LINE.g(), ACCENT.g(), t), lerp(LINE.b(), ACCENT.b(), t));
            p.rect_filled(rect, CornerRadius::same(12), bg);
            let x = egui::lerp(rect.left() + 12.0..=rect.right() - 12.0, t);
            p.circle_filled(egui::pos2(x, rect.center().y), 9.0, Color32::WHITE);
            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand) }
        });
    });
    changed
}

fn lerp(a: u8, b: u8, t: f32) -> u8 { (a as f32 + (b as f32 - a as f32) * t) as u8 }

fn battery_color(pct: u8) -> Color32 {
    if pct <= 20 { BAD } else if pct <= 40 { WARN } else { OK }
}

fn battery_widget(ui: &mut egui::Ui, level: Option<u8>, charging: bool) {
    egui::Frame::default().fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 16.0), Sense::hover());
                let p = ui.painter();
                let body = egui::Rect::from_min_max(rect.min, rect.max - Vec2::new(4.0, 0.0));
                p.rect_stroke(body, CornerRadius::same(4), Stroke::new(1.5_f32, MUTED), egui::StrokeKind::Inside);
                let tip = egui::Rect::from_min_max(egui::pos2(body.right() + 1.0, rect.center().y - 3.5), egui::pos2(rect.right(), rect.center().y + 3.5));
                p.rect_filled(tip, CornerRadius::same(1), MUTED);
                match level {
                    Some(b) => {
                        let pct = battery_percent(b);
                        let fill_w = (body.width() - 5.0) * pct as f32 / 100.0;
                        let fill = egui::Rect::from_min_size(body.min + Vec2::new(2.5, 2.5), Vec2::new(fill_w, body.height() - 5.0));
                        p.rect_filled(fill, CornerRadius::same(2), battery_color(pct));
                        ui.label(RichText::new(pct_text(pct)).size(15.0).strong().color(TEXT));
                        if charging {
                            ui.label(RichText::new("⚡").size(15.0).color(OK)).on_hover_text(d(i18n::t().charging));
                        }
                    }
                    None => { ui.label(RichText::new("—").size(15.0).color(MUTED)); }
                }
            });
        });
}

fn big_bar(ui: &mut egui::Ui, frac: f32, col: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 10.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(5), LINE);
    let mut f = rect;
    f.set_width(rect.width() * frac.clamp(0.0, 1.0));
    p.rect_filled(f, CornerRadius::same(5), col);
}

fn fmt_min(m: f32) -> String {
    let l = i18n::t();
    if m >= 60.0 { format!("{} {} {} {}", (m / 60.0) as u32, l.u_h, ((m % 60.0) * 10.0).round() / 10.0, l.u_min) }
    else if m.fract() == 0.0 { format!("{} {}", m as u32, l.u_min) } else { format!("{m:.1} {}", l.u_min) }
}

/// Display form of a translated string (Arabic shaping; identity otherwise).
fn d(s: &str) -> String { lang::d(s) }

/// Languages whose script has no font on this machine fall back to English.
fn usable(i: usize) -> usize { if lang::font_available(i) { i } else { lang::EN } }

fn pct_text(pct: u8) -> String {
    if lang::LANGS[lang::current()].0 == "tr" { format!("%{pct}") } else { format!("{pct}%") }
}

fn color_name(c: MouseColor) -> &'static str {
    let l = i18n::t();
    match c { MouseColor::Black => l.c_black, MouseColor::Red => l.c_red, MouseColor::White => l.c_white }
}

fn act_name(code: u8) -> String {
    let l = i18n::t();
    let s = match code {
        0x02 => l.a_left, 0x03 => l.a_right, 0x04 => l.a_middle, 0x05 => l.a_back, 0x06 => l.a_forward,
        0x0d => l.a_dpi_cycle, 0x0e => l.a_dpi_up, 0x0f => l.a_dpi_down, 0x1b => l.a_vol_up, 0x01 => l.a_off,
        _ => return format!("0x{code:02x}"),
    };
    d(s)
}

/// Name of the n-th entry of BUTTON_SLOTS ("1 · Left" ...), numbered like the photo badges.
fn slot_name(n: usize) -> String {
    let l = i18n::t();
    let name = [l.b_left, l.b_right, l.b_middle, l.b_fwd, l.b_back, l.b_dpi][n];
    format!("{} · {}", n + 1, d(name))
}

/// Static message (no spinner) under a drawn symbol: Bluetooth rune, or an "i" in a circle.
fn notice_state(ui: &mut egui::Ui, title: &str, sub: &str, bluetooth: bool) {
    ui.add_space(80.0);
    ui.vertical_centered(|ui| {
        let (r, p) = ui.allocate_painter(Vec2::new(40.0, 48.0), Sense::hover());
        let c = r.rect.center();
        if bluetooth {
            let pts: Vec<egui::Pos2> = [(-10.0, -10.0), (10.0, 10.0), (0.0, 20.0), (0.0, -20.0), (10.0, -10.0), (-10.0, 10.0)]
                .iter().map(|&(x, y)| c + Vec2::new(x, y)).collect();
            p.add(egui::Shape::line(pts, Stroke::new(3.0_f32, ACCENT)));
        } else {
            p.circle_stroke(c, 20.0, Stroke::new(3.0_f32, WARN));
            p.circle_filled(c + Vec2::new(0.0, -9.0), 2.5, WARN);
            p.line_segment([c + Vec2::new(0.0, -2.0), c + Vec2::new(0.0, 11.0)], Stroke::new(3.0_f32, WARN));
        }
        ui.add_space(10.0);
        ui.label(RichText::new(d(title)).size(20.0).strong().color(TEXT));
        ui.add_space(4.0);
        ui.label(RichText::new(d(sub)).size(13.0).color(MUTED));
    });
}

fn empty_state(ui: &mut egui::Ui, title: &str, sub: &str) {
    ui.add_space(80.0);
    ui.vertical_centered(|ui| {
        ui.add(egui::Spinner::new().size(28.0).color(ACCENT));
        ui.add_space(14.0);
        ui.label(RichText::new(d(title)).size(20.0).strong().color(TEXT));
        ui.label(RichText::new(d(sub)).size(13.0).color(MUTED));
    });
}

fn texture(ctx: &egui::Context, name: &str, img: &Rgba) -> egui::TextureHandle {
    let ci = egui::ColorImage::from_rgba_unmultiplied([img.w, img.h], &img.px);
    ctx.load_texture(name, ci, egui::TextureOptions::LINEAR)
}
