// The clock on the desktop: a see-through window that can be moved, stretched, locked and kept on top.
// While it is hidden the window does not exist, so it costs nothing.
use crate::{app, dates, designs, draw, gallery, gdip::*, kit::{self, Fonts, Time, Wear}, pick, redraw, rest, win::*};
use std::{ptr::{null, null_mut}, sync::atomic::{AtomicIsize, Ordering::Relaxed}};

pub const SIZES: [(&str, i32); 5] = [("Small", 750), ("Medium", 1000), ("Large", 1400), ("Extra large", 2000), ("Huge", 3000)]; // thousandths; dragging gives any size between
pub const OPACITY: [(&str, u8); 4] = [("100%", 255), ("85%", 217), ("70%", 178), ("50%", 128)];
const LEAST: i32 = 400; const MOST: i32 = 6000;
const CLASS: &str = "DeskWidgetsClock"; const KEY: &str = r"Software\DeskWidgets\Clock"; const OLD: &str = r"Software\DeskClock";
const OLD_APP: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\DeskClock"; const OLD_WINDOW: &str = "DeskClockWindow";

pub struct Clock {
    pub h: H, pub wear: Wear, pub opacity: usize, pub on_top: bool, pub locked: bool, pub visible: bool, waits: bool, at: Option<(i32, i32)>,
    dpi: i32, size: (i32, i32), surface: Option<Surface>, pub fonts: Fonts, hooks: (H, H),
    lit: bool, raised: bool, hot: bool, dragging: bool, before: (i32, i32), desktop: H,
}
struct Surface { canvas: Canvas, _picture: Picture, dib: Dib }
struct Dib(H, H, H);
impl Drop for Dib { fn drop(&mut self) { unsafe { SelectObject(self.0, self.2); DeleteObject(self.1); DeleteDC(self.0); } } }

static CLOCK: AtomicIsize = AtomicIsize::new(0);
/// The one clock. Only the main thread calls this.
#[allow(clippy::mut_from_ref)]
pub fn clock() -> &'static mut Clock { unsafe { &mut *(CLOCK.load(Relaxed) as *mut Clock) } }

// ---------------------------------------------------------------- settings

pub fn system_moves() -> bool { let mut on = 1; unsafe { SystemParametersInfoW(0x1042, 0, &mut on, 0); } on != 0 }

/// Reads what is stored under `path`; anything missing or out of range gets its usual value.
fn load(path: &str) -> Clock {
    let k = Key::open(HKCU, path, false);
    let get = |name: &str, usual: i32, min: i32, max: i32| k.as_ref().and_then(|k| k.number(name)).map(|v| v as i32).filter(|v| (min..=max).contains(v)).unwrap_or(usual);
    let on = |name: &str, usual: bool| get(name, usual as i32, 0, 1) == 1;
    let colour = |name: &str| get(name, -1, 0, 0xFF_FFFF);
    let scale = get("Scale", SIZES[get("Size", 1, 0, 4) as usize].1, LEAST, MOST); // "Size": Desk Clock before 1.5
    let effect = get("Effect", if system_moves() { kit::OWN } else { 1 }, 0, kit::OWN);
    let far = |name: &str| get(name, i32::MIN, -100_000, 100_000);
    Clock {
        wear: Wear {
            style: get("Style", 0, 0, designs::count() as i32 - 1) as usize, scale, scale_y: get("ScaleY", scale, LEAST, MOST), theme: get("Theme", 0, 0, 1), background: get("Background", 0, 0, 5) as usize,
            effect: if effect >= kit::EFFECTS.len() as i32 { kit::OWN } else { effect }, smooth: on("Smooth", false), motion: true, font: get("Font", 0, 0, 8) as usize,
            text: colour("TextColor"), accent: colour("AccentColor"), back: colour("BackColor"), date: on("ShowDate", true), seconds: on("Seconds", true), h24: on("H24", dates::uses_24_hours()),
        },
        opacity: get("Opacity", 0, 0, 3) as usize, on_top: on("OnTop", false), locked: on("Locked", false), visible: on("Visible", true), waits: false,
        at: Some((far("X"), far("Y"))).filter(|p| p.0 != i32::MIN && p.1 != i32::MIN),
        h: 0, dpi: 96, size: (1, 1), surface: None, fonts: Fonts::default(), hooks: (0, 0), lit: true, raised: false, hot: false, dragging: false, before: (0, 0), desktop: 0,
    }
}
fn save_to(c: &Clock, path: &str) {
    let (Some(k), w) = (Key::create(HKCU, path), &c.wear) else { return };
    for (n, v) in [("Style", w.style as i32), ("Scale", w.scale), ("ScaleY", w.scale_y), ("Opacity", c.opacity as i32), ("Theme", w.theme), ("Background", w.background as i32), ("Effect", w.effect), ("Smooth", w.smooth as i32),
        ("Font", w.font as i32), ("TextColor", w.text), ("AccentColor", w.accent), ("BackColor", w.back), ("ShowDate", w.date as i32), ("Seconds", w.seconds as i32), ("H24", w.h24 as i32),
        ("OnTop", c.on_top as i32), ("Locked", c.locked as i32), ("Visible", (c.visible || c.waits) as i32)] { k.set_number(n, v as u32); }
    if let Some((x, y)) = c.at { k.set_number("X", x as u32); k.set_number("Y", y as u32); }
}
fn save() { save_to(clock(), KEY); }

/// Whether this is the first start of a version that has the clock.
pub fn is_new() -> bool { Key::open(HKCU, KEY, false).is_none() }

/// The stored clock. The first time, what Desk Clock had stored is taken over.
fn first_or_own(old: &str, own: &str) -> Clock {
    if Key::open(HKCU, own, false).is_some() { return load(own); }
    let mut c = load(old);
    // Without Desk Clock there was no clock to carry on with, so it waits in the panel until someone wants it on the desktop.
    c.visible &= Key::open(HKCU, old, false).is_some();
    save_to(&c, own);
    c
}
/// Loads the clock and shows it if it was shown.
pub unsafe fn start() {
    CLOCK.store(Box::into_raw(Box::new(first_or_own(OLD, KEY))) as isize, Relaxed);
    let class = WNDCLASS { style: 0, wndproc: proc, cls: 0, wnd: 0, inst: GetModuleHandleW(null()), icon: 0, cursor: LoadCursorW(0, 32512), back: 0, menu: null(), name: wide(CLASS).leak().as_ptr() };
    RegisterClassW(&class);
    // Two clocks on top of each other help nobody: while the old app runs, this one waits.
    let c = clock();
    c.waits = c.visible && FindWindowW(wide(OLD_WINDOW).as_ptr(), null()) != 0;
    c.visible &= !c.waits;
    if c.visible { show(); }
}

/// Desk Clock became part of this app. Offers once to remove the old one.
pub unsafe fn retire_old_app() {
    let Some(old) = Key::open(HKCU, OLD_APP, false).and_then(|k| k.text("QuietUninstallString")) else { return };
    if Key::open(HKCU, KEY, false).and_then(|k| k.number("KeepOldApp")).is_some() { return; }
    let yes = MessageBoxW(app().h, wide("Desk Clock is now part of Desk Widgets, with all 360 designs. Your clock's design, colours, size and place have been taken over.\n\nRemove the old Desk Clock app?").as_ptr(), wide("Desk Widgets").as_ptr(), 0x1_0024) == 6;
    if !yes { if let Some(k) = Key::create(HKCU, KEY) { k.set_number("KeepOldApp", 1); } return; }
    if Key::open(HKCU, crate::RUN, false).is_some_and(|k| k.text("DeskClock").is_some()) && !crate::starts() { crate::start_with_windows(true); }
    let there = FindWindowW(wide(OLD_WINDOW).as_ptr(), null());
    if there != 0 { PostMessageW(there, 0x10, 0, 0); }
    // The command is a program in quotes followed by what to tell it.
    let mut parts = old.trim_start().trim_start_matches('"').splitn(2, '"');
    let (file, rest) = (parts.next().unwrap_or(""), parts.next().unwrap_or("").trim());
    if !file.is_empty() && !crate::shell("open", file, rest) { crate::say(app().h, "Desk Clock could not be removed. You can remove it in Settings > Apps > Installed apps."); }
    if std::mem::take(&mut clock().waits) { clock().visible = true; changed(); }
}

// ---------------------------------------------------------------- the window

/// Which part of the clock is under the mouse: one of Windows' codes for the edges and corners, or 2 to move it.
fn handle(x: i32, y: i32, w: i32, h: i32, dpi: i32) -> isize {
    let edge = (8 * dpi / 96).min(w.min(h) / 5);
    let corner = 2 * edge;
    if (x < corner || x >= w - corner) && (y < corner || y >= h - corner) { return if y < corner { 13 } else { 16 } + (x >= corner) as isize; }
    if x < edge { 10 } else if x >= w - edge { 11 } else if y < edge { 12 } else if y >= h - edge { 15 } else { 2 }
}

/// The scales for the rectangle being dragged. A side changes only the width or only the height; a corner scales the whole clock in the shape it had.
/// `side` is Windows' code: 1 left, 2 right, 3 top, 6 bottom, corners are the sums.
fn fit(size: (i32, i32), side: usize, now: (i32, i32), from: (i32, i32), room: (i32, i32), natural: (i32, i32), dpi: i32) -> (i32, i32) {
    let unit = dpi as f64 / 96_000.0;
    let of = |px: i32, n: i32| px as f64 / (n as f64 * unit);
    let (x, y) = (of(size.0, natural.0), of(size.1, natural.1));
    let (most_x, most_y) = (of(room.0, natural.0).min(MOST as f64), of(room.1, natural.1).min(MOST as f64));
    if side <= 2 { return (x.min(most_x).max(LEAST as f64) as i32, now.1); }
    if side == 3 || side == 6 { return (now.0, y.min(most_y).max(LEAST as f64) as i32); }
    let (fx, fy) = (from.0 as f64, from.1 as f64);
    let by = (x / fx).max(y / fy).min((most_x / fx).min(most_y / fy)).max(LEAST as f64 / fx.min(fy));
    ((fx * by).round() as i32, (fy * by).round() as i32)
}

unsafe fn show() {
    let c = clock();
    if c.h == 0 {
        let (x, y) = c.at.unwrap_or((0, 0));
        // Layered, no taskbar button, never takes the focus; locked also lets clicks through.
        c.h = CreateWindowExW(0x808_0080 | if c.locked { 0x20 } else { 0 }, wide(CLASS).as_ptr(), wide("Clock").as_ptr(), 0x8000_0000, x, y, 1, 1, 0, 0, GetModuleHandleW(null()), null_mut());
        if c.h == 0 { return; }
        c.dpi = GetDpiForWindow(c.h) as i32;
        (c.lit, c.raised, c.hot, c.dragging) = (true, false, false, false);
        c.hooks = (RegisterPowerSettingNotification(c.h, &[0x56, 0x95, 0xE6, 0x6F, 0x4A, 0x70, 0xA0, 0x47, 0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47], 0), SetWinEventHook(3, 3, 0, on_front, 0, 0, 0));
    }
    rebuild();
    place();
    tick();
    ShowWindow(c.h, 4);
    level(c.raised);
}
unsafe fn hide() {
    let c = clock();
    if c.h == 0 { return; }
    let h = std::mem::take(&mut c.h);
    UnregisterPowerSettingNotification(c.hooks.0);
    UnhookWinEvent(c.hooks.1);
    DestroyWindow(h);
    c.surface = None;
    c.fonts.clear();
}
/// Leaves the desktop without forgetting that the clock belongs there.
pub fn quit() { unsafe { hide(); } }

/// The drawing surface, made again only when the design, the size or the screen changes.
unsafe fn rebuild() {
    let c = clock();
    c.surface = None;
    c.fonts.clear();
    c.size = kit::pixels(&c.wear, c.dpi as f64);
    let (w, h) = c.size;
    let mut bits = null_mut();
    let dc = CreateCompatibleDC(0);
    let dib = CreateDIBSection(dc, &[40, w, -h, 0x20_0001, 0, 0, 0, 0, 0, 0, 0], 0, &mut bits, 0, 0);
    if dib == 0 { DeleteDC(dc); return; }
    let dib = Dib(dc, dib, SelectObject(dc, dib));
    let picture = Picture::new(w, h, bits as *mut u32);
    c.surface = Some(Surface { canvas: Canvas::over(&picture), _picture: picture, dib });
}

/// Animations pause in battery saver.
pub fn may_move() -> bool { let mut p = POWER::default(); unsafe { GetSystemPowerStatus(&mut p); } p.saver != 1 }

/// How long until a clock has to be drawn again. Frames are drawn only while something moves.
pub fn wait(w: &Wear, did: (bool, bool), t: Time) -> u32 {
    let (every_second, ms) = (w.seconds && did.0, t.Millisecond());
    if w.smooth && w.motion && w.seconds && did.1 { return 45; }
    if kit::effect_of(w) > 0 && w.motion && (every_second || t.Second() == 0) && (ms as i64) < kit::SPAN { return 25; }
    (if every_second { 1000 } else { (60 - t.Second()) * 1000 } - ms + 15) as u32 // lands just after the change, not just before it
}

unsafe fn tick() {
    let c = clock();
    KillTimer(c.h, 1);
    let (true, Some(s)) = (c.lit, &c.surface) else { return };
    let t = Time::now();
    c.wear.motion = may_move();
    let did = kit::paint(&s.canvas, &c.fonts, &c.wear, c.dpi as f32, t);
    if c.hot { frame(&s.canvas, c.dpi as f32 / 96.0, c.size); }
    s.canvas.flush();
    UpdateLayeredWindow(c.h, 0, null(), &POINT { x: c.size.0, y: c.size.1 }, s.dib.0, &POINT::default(), 0, &[0, 0, OPACITY[c.opacity].1, 1], 2);
    SetTimer(c.h, 1, wait(&c.wear, did, t), null_mut());
}
/// Shows that the clock can be dragged by its edges and corners.
fn frame(g: &Canvas, unit: f32, size: (i32, i32)) {
    let keep = g.save();
    g.plain();
    g.offset(4);
    let knob = 8.0 * unit;
    let half = knob / 2.0 + unit;
    let (w, h) = (size.0 as f32 - 2.0 * half, size.1 as f32 - 2.0 * half);
    let (dark, white) = (Pen::new(Color(0x7800_0000), 3.0 * unit), Brush::new(Color::WHITE));
    g.draw_rect(&dark, half, half, w, h);
    g.draw_rect(&Pen::new(Color(0xE6FF_FFFF), unit), half, half, w, h);
    for i in 0..4 {
        let (x, y) = (half + (i & 1) as f32 * w - knob / 2.0, half + (i >> 1) as f32 * h - knob / 2.0);
        g.draw_ellipse(&dark, x, y, knob, knob);
        g.fill_ellipse(&white, x, y, knob, knob);
    }
    g.restore(keep);
}

/// To its own spot, or the top right corner, always fully inside a screen.
unsafe fn place() {
    let c = clock();
    let p = c.at.map_or(POINT::default(), |p| POINT { x: p.0, y: p.1 });
    let mut m = MONITORINFO { size: 40, ..Default::default() };
    GetMonitorInfoW(MonitorFromPoint(p, if c.at.is_some() { 2 } else { 1 }), &mut m);
    let (a, gap) = (m.work, 24 * c.dpi / 96);
    let (x, y) = c.at.unwrap_or((a.r - c.size.0 - gap, a.t + gap));
    SetWindowPos(c.h, 0, x.min(a.r - c.size.0).max(a.l), y.min(a.b - c.size.1).max(a.t), 0, 0, 0x15);
}
unsafe fn level(over_desktop: bool) {
    let c = clock();
    c.raised = over_desktop;
    if c.on_top || over_desktop { SetWindowPos(c.h, -1, 0, 0, 0, 0, 0x13); return; }
    SetWindowPos(c.h, -2, 0, 0, 0, 0, 0x13);
    SetWindowPos(c.h, 1, 0, 0, 0, 0, 0x13);
}

/// Show Desktop lifts the desktop above every normal window. The clock follows it up, and drops back afterwards.
unsafe extern "system" fn on_front(_: H, _: u32, h: H, _: i32, _: i32, _: u32, _: u32) {
    let c = clock();
    if c.on_top || c.h == 0 || h == c.h { return; }
    let mut b = [0u16; 64];
    GetClassNameW(h, b.as_mut_ptr(), 64);
    match narrow(&b).as_str() {
        "Shell_TrayWnd" => {}
        // Windows announces the desktop before it changes the order of the windows, so look again shortly after.
        "Progman" | "WorkerW" => { c.desktop = h; SetTimer(c.h, 2, 150, null_mut()); }
        _ => if c.raised { level(false); },
    }
}
unsafe fn follow_desktop() {
    let c = clock();
    KillTimer(c.h, 2);
    if c.on_top || GetForegroundWindow() != c.desktop { return; }
    let mut above = c.h;
    while !c.raised && above != 0 { if above == c.desktop { level(true); } above = GetWindow(above, 3); }
}

/// After any setting was changed: stores it and shows it everywhere.
pub fn changed() {
    let c = clock();
    c.waits &= !c.visible; // switched on by hand
    save();
    unsafe {
        if !c.visible { hide(); } else if c.h == 0 { show(); } else {
            let ex = GetWindowLongW(c.h, -20);
            let to = if c.locked { ex | 0x20 } else { ex & !0x20 };
            if to != ex { SetWindowLongW(c.h, -20, to); }
            if c.locked { c.hot = false; }
            rebuild(); place(); tick(); level(c.raised);
        }
        if c.h == 0 && !app().shown { rest(); }
    }
    redraw(crate::cards::CLOCK);
    gallery::sync();
}

pub fn wear(style: usize) { clock().wear.style = style; changed(); }
pub fn surprise() { let n = designs::count(); wear((clock().wear.style + 1 + (unsafe { GetTickCount64() } as usize).wrapping_mul(7919) % (n - 1)) % n); }

/// The clock's part of a menu. The numbers go to `run`.
pub fn lines() -> Vec<(usize, String, bool)> {
    let c = clock();
    vec![(30, "Designs and colours".into(), false), (31, "Next design".into(), false), (32, "Surprise me".into(), false), (0, String::new(), false),
        (33, "Show on the desktop".into(), c.visible), (34, "Always on top".into(), c.on_top), (35, "Lock in place".into(), c.locked)]
}
pub fn run(id: usize) {
    let c = clock();
    match id {
        30 => { unsafe { gallery::open(); } return; }
        31 => c.wear.style = (c.wear.style + 1) % designs::count(),
        32 => return surprise(),
        33 => c.visible = !c.visible,
        34 => c.on_top = !c.on_top,
        35 => c.locked = !c.locked,
        _ => return,
    }
    changed();
}

/// Draws a clock as large as fits into a part of a window, on a backdrop on which light and dark clocks can both be read.
pub fn picture(dc: H, r: RECT, wear: &Wear, fonts: &Fonts, dpi: i32, t: Time) -> (bool, bool) {
    draw::Gfx::on(dc).round(r, (6 * dpi / 96) as f32, 0x6B5A4B, 255);
    let (w, h, gap) = (r.r - r.l, r.b - r.t, 10 * dpi / 96);
    let mut wear = wear.clone();
    let (x, y) = kit::pixels(&wear, 96.0);
    let by = ((w - 2 * gap) as f64 / x as f64).min((h - 2 * gap) as f64 / y as f64);
    (wear.scale, wear.scale_y) = (((wear.scale as f64 * by) as i32).max(1), ((wear.scale_y as f64 * by) as i32).max(1));
    let (x, y) = kit::pixels(&wear, 96.0);
    let p = Picture::new(x, y, null_mut());
    let g = Canvas::over(&p);
    let did = kit::paint(&g, fonts, &wear, 96.0, t);
    drop(g);
    Canvas::on(dc).picture(&p, r.l + (w - x) / 2, r.t + (h - y) / 2, x, y);
    did
}

unsafe extern "system" fn proc(h: H, m: u32, w: usize, l: isize) -> isize {
    let c = clock();
    if c.h != h { return DefWindowProcW(h, m, w, l); }
    let mut r = RECT::default();
    match m {
        0x113 => { if w == 2 { follow_desktop(); } else { tick(); } 0 }
        // Windows does the moving and resizing, cursors included.
        0x84 => { GetWindowRect(h, &mut r); handle(l as i16 as i32 - r.l, (l >> 16) as i16 as i32 - r.t, r.r - r.l, r.b - r.t, c.dpi) }
        0xA0 => {
            if !c.hot { c.hot = TrackMouseEvent(&mut TRACKMOUSEEVENT { size: size_of::<TRACKMOUSEEVENT>() as u32, flags: 0x12, h, time: 0 }) != 0; tick(); }
            DefWindowProcW(h, m, w, l)
        }
        0x2A2 => { if !c.dragging { c.hot = false; tick(); } 0 }
        // Lifts Windows' own limits, `fit` has ours.
        0x24 => { DefWindowProcW(h, m, w, l); let p = l as *mut POINT; *p.add(3) = POINT { x: 1, y: 1 }; *p.add(4) = POINT { x: 32000, y: 32000 }; 0 }
        0x231 => { c.dragging = true; c.before = (c.wear.scale, c.wear.scale_y); 0 }
        0x214 => {
            let to = &mut *(l as *mut RECT);
            let mut on = MONITORINFO { size: 40, ..Default::default() };
            GetMonitorInfoW(MonitorFromWindow(h, 2), &mut on);
            (c.wear.scale, c.wear.scale_y) = fit((to.r - to.l, to.b - to.t), w, (c.wear.scale, c.wear.scale_y), c.before, (on.work.r - on.work.l, on.work.b - on.work.t), designs::size(c.wear.style, &c.wear), c.dpi);
            let (x, y) = kit::pixels(&c.wear, c.dpi as f64);
            if matches!(w, 1 | 4 | 7) { to.l = to.r - x; } else { to.r = to.l + x; }
            if matches!(w, 3..=5) { to.t = to.b - y; } else { to.b = to.t + y; }
            1
        }
        5 => {
            let now = ((l & 0xFFFF) as i32, (l >> 16 & 0xFFFF) as i32);
            if c.dragging && now != c.size {
                if now != kit::pixels(&c.wear, c.dpi as f64) { (c.wear.scale, c.wear.scale_y) = c.before; } // Esc: Windows put the old size back
                rebuild();
                tick();
            }
            0
        }
        0xA3 => 0,
        0xA5 | 0x205 => {
            let mut v = lines();
            v.extend([(0, String::new(), false), (1, "Open widgets".into(), false)]);
            let mut p = POINT::default();
            GetCursorPos(&mut p);
            SetForegroundWindow(app().h); // so a click elsewhere closes the menu
            match pick(&v, p.x, p.y, false) { 1 => { PostMessageW(app().h, crate::WM_OPEN, 0, 0); } i => run(i) }
            0
        }
        0x232 => {
            (c.dragging, c.hot) = (false, false); // the next move of the mouse shows the frame again
            tick();
            GetWindowRect(h, &mut r);
            c.at = Some((r.l, r.t));
            save();
            level(c.raised);
            redraw(crate::cards::CLOCK);
            gallery::sync();
            0
        }
        0x1E => { tick(); 0 }
        0x7E => { place(); 0 }
        0x1A => { c.fonts.clear(); if !c.dragging { place(); } tick(); 0 }
        0x2E0 => { c.dpi = (w & 0xFFFF) as i32; rebuild(); tick(); 0 }
        0x218 => { if w == 0x8013 { c.lit = *(l as *const u8).add(20) != 0; } tick(); 1 }
        0x10 => 0,
        _ => DefWindowProcW(h, m, w, l),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn edges_and_corners() {
        let at = |x, y| handle(x, y, 250, 124, 96);
        assert_eq!([at(0, 60), at(249, 60), at(120, 0), at(120, 123), at(120, 60)], [10, 11, 12, 15, 2]);
        assert_eq!([at(3, 3), at(245, 3), at(3, 120), at(245, 120)], [13, 14, 16, 17]);
    }
    #[test] fn stretching() {
        let go = |size, side, now| fit(size, side, now, (1000, 1000), (1920, 1040), (250, 124), 96);
        assert_eq!(go((500, 124), 2, (1000, 1000)), (2000, 1000)); // a side changes one way only
        assert_eq!(go((250, 62), 6, (1000, 1000)), (1000, 500));
        assert_eq!(go((500, 124), 8, (1000, 1000)), (2000, 2000)); // a corner keeps the shape
        assert_eq!(go((9000, 124), 2, (1000, 1000)).0, 6000);
        assert_eq!(go((1, 1), 4, (1000, 1000)), (400, 400));
        assert_eq!(go((250, 9000), 3, (1000, 1000)), (1000, 6000));
    }
    #[test] fn sleeps_until_something_changes() {
        let (mut w, at) = (Wear { motion: true, ..load("Software\\DeskWidgetsNothing").wear }, |s, ms| Time::of(2026, 10, 10, 10, 10, s, ms));
        w.effect = 0;
        assert_eq!(wait(&w, (true, true), at(5, 200)), 815);
        assert_eq!(wait(&w, (false, false), at(5, 200)), 54_815); // a design without seconds sleeps to the next minute
        w.effect = 1;
        assert_eq!((wait(&w, (true, false), at(5, 200)), wait(&w, (true, false), at(5, 400))), (25, 615));
        w.smooth = true;
        assert_eq!((wait(&w, (true, true), at(5, 400)), wait(&w, (true, false), at(5, 400))), (45, 615));
        w.motion = false;
        assert_eq!(wait(&w, (true, true), at(5, 200)), 815); // battery saver
    }
    #[test] fn settings_survive_and_nonsense_does_not() {
        const T: &str = r"Software\DeskWidgetsTestClock";
        let mut c = load(T);
        (c.wear.style, c.wear.text, c.wear.scale, c.wear.scale_y, c.at, c.opacity, c.locked) = (359, 0x123456, 1234, 5678, Some((-1900, 12)), 2, true);
        save_to(&c, T);
        let d = load(T);
        assert!(d.wear == c.wear && d.at == c.at && d.opacity == 2 && d.locked);
        let k = Key::create(HKCU, T).unwrap();
        for n in ["Style", "Scale", "Font", "Background", "Opacity", "Effect", "X"] { k.set_number(n, 999_999_999); }
        let d = load(T);
        assert!(d.wear.style == 0 && d.wear.scale == 1000 && d.wear.font == 0 && d.wear.background == 0 && d.opacity == 0 && d.at.is_none());
        drop(k);
        unsafe { RegDeleteKeyExW(HKCU, wide(T).as_ptr(), VIEW64, 0); }
    }
    #[test] fn takes_over_what_desk_clock_had() {
        let (old, own) = (r"Software\DeskWidgetsTestOld", r"Software\DeskWidgetsTestOwn");
        let clear = || for k in [old, own] { unsafe { RegDeleteKeyExW(HKCU, wide(k).as_ptr(), VIEW64, 0); } };
        clear();
        assert!(!first_or_own(old, own).visible); // there never was a clock
        clear();
        let k = Key::create(HKCU, old).unwrap();
        for (n, v) in [("Style", 77), ("Scale", 1400), ("ScaleY", 1100), ("Font", 2), ("TextColor", 0x112233), ("H24", 1), ("Seconds", 0), ("X", 300), ("Y", 200)] { k.set_number(n, v); }
        for _ in 0..2 { // the second time from its own settings
            let c = first_or_own(old, own);
            assert_eq!((c.wear.style, c.wear.scale, c.wear.scale_y, c.wear.font, c.wear.text, c.wear.h24, c.wear.seconds, c.at, c.visible), (77, 1400, 1100, 2, 0x112233, true, false, Some((300, 200)), true));
            k.set_number("Style", 5); // no longer matters
        }
        drop(k);
        clear();
    }
}
