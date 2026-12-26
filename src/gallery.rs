// The window with every clock design, and everything that can be changed about a clock.
use crate::{app, clock::{self, clock}, designs, draw::*, icon_font, kit::{Fonts, Time, Wear, BACK_ALPHA, EFFECTS, FONTS, LOOKS, OWN}, late, new_font, rest, set_hint, typed, win::*};
use std::{ptr::{null, null_mut}, sync::atomic::{AtomicIsize, Ordering::Relaxed}};

const CLASS: &str = "DeskWidgetsClocks";
const PREVIEW: usize = 10; const LIST: usize = 11; const KIND: usize = 12; const FIND: usize = 13; const COMBO: usize = 20; const COLOUR: usize = 30; const TOGGLE: usize = 40; const SURPRISE: usize = 50; const RESET: usize = 51;
const COMBOS: [&str; 6] = ["Size", "Colours", "Background", "Font", "Animation", "Opacity"];
const COLOURS: [&str; 3] = ["Text", "Accent", "Back"];
const TOGGLES: [&str; 7] = ["On the desktop", "Always on top", "Lock in place", "Seconds", "Smooth seconds", "Date", "24-hour"];
const LEFT_PANE: i32 = 320; const CELL: (i32, i32) = (184, 152); const THUMB: (i32, i32) = (168, 112);

struct Gallery {
    h: H, dpi: i32, preview: H, name: H, list: H, kind: H, find: H, count: H, labels: [H; 6], combos: [H; 6], colours: [H; 3], toggles: [H; 7], surprise: H, reset: H,
    font: H, bold: H, small: H, glyph: H, back: H, field: H, images: H, theme: Theme,
    shown: Vec<usize>, fonts: Fonts, thumbs: Fonts, hot: H, over: i32, keys: bool, quiet: bool, drawn: Option<Wear>, // drawn: what the pictures in the list show
}
static GALLERY: AtomicIsize = AtomicIsize::new(0);
#[allow(clippy::mut_from_ref)]
fn me() -> &'static mut Gallery { unsafe { &mut *(GALLERY.load(Relaxed) as *mut Gallery) } }
fn px(v: i32) -> i32 { v * me().dpi / 96 }
fn is_open() -> bool { GALLERY.load(Relaxed) != 0 }

/// Whether a key press was meant for this window and has been dealt with.
pub unsafe fn takes(m: &mut MSG) -> bool {
    if !is_open() || me().h == 0 { return false; }
    let g = me();
    if m.msg == 0x100 && matches!(m.w, 9 | 0x25..=0x28) && !g.keys && (m.hwnd == g.h || IsChild(g.h, m.hwnd) != 0) { g.keys = true; for b in g.toggles.iter().chain(&g.colours).chain([&g.surprise, &g.reset]) { InvalidateRect(*b, null(), 0); } }
    IsDialogMessageW(g.h, m) != 0
}

pub unsafe fn open() {
    if is_open() { let h = me().h; if IsIconic(h) != 0 { ShowWindow(h, 9); } SetForegroundWindow(h); return; }
    InitCommonControlsEx(&[8, 1]);
    let inst = GetModuleHandleW(null());
    static CLASS_ONCE: std::sync::Once = std::sync::Once::new();
    CLASS_ONCE.call_once(|| { RegisterClassW(&WNDCLASS { style: 0, wndproc: proc, cls: 0, wnd: 0, inst, icon: LoadIconW(inst, 1), cursor: LoadCursorW(0, 32512), back: 0, menu: null(), name: wide(CLASS).leak().as_ptr() }); });
    let g = Box::new(Gallery {
        h: 0, dpi: 96, preview: 0, name: 0, list: 0, kind: 0, find: 0, count: 0, labels: [0; 6], combos: [0; 6], colours: [0; 3], toggles: [0; 7], surprise: 0, reset: 0,
        font: 0, bold: 0, small: 0, glyph: 0, back: 0, field: 0, images: 0, theme: Theme::now(), shown: vec![], fonts: Fonts::default(), thumbs: Fonts::default(), hot: 0, over: -1, keys: false, quiet: true, drawn: None,
    });
    GALLERY.store(Box::into_raw(g) as isize, Relaxed);
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    let mut m = MONITORINFO { size: 40, ..Default::default() };
    GetMonitorInfoW(MonitorFromPoint(p, 1), &mut m);
    // Made on the right screen first, so its scale is known before anything is measured.
    let h = CreateWindowExW(0, wide(CLASS).as_ptr(), wide("Clock designs").as_ptr(), 0x02CF_0000, m.work.l, m.work.t, 400, 300, 0, 0, inst, null_mut());
    if h == 0 { drop(Box::from_raw(GALLERY.swap(0, Relaxed) as *mut Gallery)); return; }
    let g = me();
    (g.h, g.dpi) = (h, GetDpiForWindow(h) as i32);
    controls();
    fonts();
    colours();
    let (ww, wh) = (m.work.r - m.work.l, m.work.b - m.work.t);
    let (w, hh) = (px(1284).min(ww - px(24)), px(720).min(wh - px(16)));
    SetWindowPos(h, 0, m.work.l + (ww - w) / 2, m.work.t + (wh - hh) / 2, w, hh, 0x14);
    layout();
    filter();
    g.quiet = false;
    sync();
    ShowWindow(h, 5);
    SetForegroundWindow(h);
    SetFocus(g.list);
}

unsafe fn control(class: &str, name: &str, style: u32, id: usize) -> H { CreateWindowExW(0, wide(class).as_ptr(), wide(name).as_ptr(), 0x5000_0000 | style, 0, 0, 0, 0, me().h, id as H, GetModuleHandleW(null()), null_mut()) }
unsafe fn combo(id: usize, items: &[&str]) -> H {
    let c = control("COMBOBOX", "", 0x0021_0003, id);
    for i in items { SendMessageW(c, 0x143, 0, wide(i).as_ptr() as isize); }
    SendMessageW(c, 0x1703, 0, wide("Your own").as_ptr() as isize); // shown when nothing in the list matches
    c
}
/// Made in the order Tab goes through them.
unsafe fn controls() {
    let g = me();
    const TAB: u32 = 0x1_0000;
    control("STATIC", "Kind", 0, 0);
    let kinds: Vec<&str> = ["All designs"].into_iter().chain(designs::KINDS).collect();
    g.kind = combo(KIND, &kinds);
    SendMessageW(g.kind, 0x14E, 0, 0);
    g.find = control("EDIT", "", TAB | 0x80, FIND);
    set_hint(g.find, "Find a design", true);
    g.count = control("STATIC", "", 0x202, 0);
    g.list = control("SysListView32", "Designs", TAB | 0x110C, LIST); // icons, one selected, always shown, no strings kept: the list asks for them
    SendMessageW(g.list, 0x1036, 0, 0x1_0000);
    g.preview = control("STATIC", "Preview", 0xD, PREVIEW);
    g.name = control("STATIC", "", 0x4080, 0);
    let looks: Vec<&str> = [LOOKS[0].name, "Original, light"].into_iter().chain(LOOKS[1..].iter().map(|l| l.name)).collect();
    let effects: Vec<&str> = ["Made for the design"].into_iter().chain(EFFECTS).collect();
    let lists: [Vec<&str>; 6] = [clock::SIZES.iter().map(|s| s.0).collect(), looks, vec!["As designed", "Solid", "75%", "50%", "25%", "None"], FONTS.to_vec(), effects, clock::OPACITY.iter().map(|o| o.0).collect()];
    for (i, l) in lists.iter().enumerate() { g.labels[i] = control("STATIC", COMBOS[i], 0x200, 0); g.combos[i] = combo(COMBO + i, l); }
    for i in 0..3 { g.colours[i] = control("BUTTON", COLOURS[i], TAB | 0xB, COLOUR + i); }
    for i in 0..7 { g.toggles[i] = control("BUTTON", TOGGLES[i], TAB | 0xB, TOGGLE + i); }
    g.surprise = control("BUTTON", "Surprise me", TAB | 0xB, SURPRISE);
    g.reset = control("BUTTON", "Original look", TAB | 0xB, RESET);
}
fn drop_fonts() { let g = me(); for f in [&mut g.font, &mut g.bold, &mut g.small, &mut g.glyph, &mut g.back, &mut g.field] { if *f != 0 { unsafe { DeleteObject(*f); } *f = 0; } } }
unsafe fn fonts() {
    let g = me();
    for f in [g.font, g.bold, g.small, g.glyph] { if f != 0 { DeleteObject(f); } }
    (g.font, g.bold, g.small, g.glyph) = (new_font(px(13), 400, "Segoe UI"), new_font(px(14), 600, "Segoe UI"), new_font(px(12), 400, "Segoe UI"), new_font(px(12), 400, icon_font()));
    for c in [g.kind, g.find, g.count, g.list].iter().chain(&g.labels).chain(&g.combos) { SendMessageW(*c, 0x30, g.font as usize, 1); }
    SendMessageW(g.name, 0x30, g.bold as usize, 1);
    // An empty picture list only tells the list how large an icon is.
    if let (Some(new), Some(del)) = (late!("comctl32.dll", ImageList_Create(i32, i32, u32, i32, i32) -> H), late!("comctl32.dll", ImageList_Destroy(H) -> i32)) {
        let old = std::mem::replace(&mut g.images, new(px(THUMB.0), px(THUMB.1), 0, 0, 1));
        SendMessageW(g.list, 0x1003, 0, g.images);
        if old != 0 { del(old); }
    }
    SendMessageW(g.list, 0x1035, 0, (px(CELL.0) | px(CELL.1) << 16) as isize);
    (g.fonts, g.thumbs) = (Fonts::default(), Fonts::default());
}
unsafe fn colours() {
    let g = me();
    g.theme = Theme::now();
    let t = g.theme;
    for b in [g.back, g.field] { if b != 0 { DeleteObject(b); } }
    (g.back, g.field) = (CreateSolidBrush(t.back), CreateSolidBrush(t.card));
    if let Some(f) = late!("dwmapi.dll", DwmSetWindowAttribute(H, u32, *const u32, u32) -> i32) { f(g.h, 20, &(t.dark as u32), 4); f(g.h, 35, &t.back, 4); }
    if let Some(f) = late!("uxtheme.dll", SetWindowTheme(H, *const u16, *const u16) -> i32) {
        let (field, rest) = (wide(if t.dark { "DarkMode_CFD" } else { "CFD" }), wide(if t.dark { "DarkMode_Explorer" } else { "Explorer" }));
        for c in g.combos.iter().chain([&g.kind]) { f(*c, field.as_ptr(), null()); }
        for c in [g.list, g.find] { f(c, rest.as_ptr(), null()); }
    }
    for (m, c) in [(0x1001, t.back), (0x1026, t.back), (0x1024, t.ink)] { SendMessageW(g.list, m, 0, c as isize); }
    g.fonts.clear(); g.thumbs.clear();
    InvalidateRect(g.h, null(), 1);
    for c in [g.list, g.preview].iter().chain(&g.colours).chain(&g.toggles).chain([&g.surprise, &g.reset]) { InvalidateRect(*c, null(), 1); }
}

fn find_box(r: &RECT) -> RECT { RECT { l: px(LEFT_PANE + 196), t: px(16), r: px(LEFT_PANE + 196 + 220).min(r.r - px(100)), b: px(16 + 30) } }
unsafe fn layout() {
    let g = me();
    let mut r = RECT::default();
    GetClientRect(g.h, &mut r);
    let mv = |h: H, x: i32, y: i32, w: i32, hh: i32| { SetWindowPos(h, 0, x, y, w, hh, 0x14); };
    // In a low window the preview gives up some of its height, so that everything below it stays visible.
    let less = (px(640) - r.b).clamp(0, px(84));
    let l = |h: H, x: i32, y: i32, w: i32, hh: i32| mv(h, px(x), px(y) - less, px(w), px(hh));
    mv(g.preview, px(20), px(16), px(280), px(164) - less);
    l(g.name, 20, 188, 280, 22);
    for i in 0..6 { let y = 218 + i as i32 * 33; l(g.labels[i], 20, y, 88, 27); l(g.combos[i], 112, y, 188, 300); }
    for i in 0..3 { l(g.colours[i], 20 + i as i32 * 95, 420, 90, 30); }
    for i in 0..7 { let i_ = i as i32; l(g.toggles[i], 20 + i_ % 2 * 144, 460 + i_ / 2 * 31, 136, 28); }
    l(g.surprise, 20, 592, 136, 32); l(g.reset, 164, 592, 136, 32);
    mv(g.kind, px(LEFT_PANE), px(18), px(184), px(400));
    let f = find_box(&r);
    mv(g.find, f.l + px(10), f.t + (px(30) - px(18)) / 2, f.r - f.l - px(20), px(18));
    mv(g.count, r.r - px(96), px(16), px(80), px(30));
    mv(g.list, px(LEFT_PANE), px(58), r.r - px(LEFT_PANE), r.b - px(58));
    InvalidateRect(g.h, null(), 1);
    SendMessageW(g.list, 0x1016, 1, 0); // lines the icons up again for the new width
}

/// Shows the designs of the chosen kind whose name has the typed letters in it.
unsafe fn filter() {
    let g = me();
    let (kind, find) = (SendMessageW(g.kind, 0x147, 0, 0).max(0) as usize, typed(g.find).trim().to_lowercase());
    g.shown = (0..designs::count()).filter(|&i| (kind == 0 || designs::kind(i) == kind - 1) && designs::face(i).name.to_lowercase().contains(&find)).collect();
    SetWindowTextW(g.count, wide(&match g.shown.len() { 1 => "1 design".into(), n => format!("{n} designs") }).as_ptr());
    let old = std::mem::replace(&mut g.quiet, true);
    SendMessageW(g.list, 0x102F, g.shown.len(), 0);
    choose();
    g.quiet = old;
    InvalidateRect(g.list, null(), 1);
}
/// Marks the design that is worn, if it is in the list.
unsafe fn choose() {
    let g = me();
    let old = std::mem::replace(&mut g.quiet, true);
    let mut v: LVITEM = std::mem::zeroed();
    v.state_mask = 3;
    SendMessageW(g.list, 0x102B, usize::MAX, &v as *const LVITEM as isize);
    if let Some(i) = g.shown.iter().position(|&s| s == clock().wear.style) {
        v.state = 3;
        SendMessageW(g.list, 0x102B, i, &v as *const LVITEM as isize);
        // The row below first, so that the design itself does not end up cut off at the edge.
        let mut r = RECT::default();
        GetClientRect(g.list, &mut r);
        for i in [(i + (r.r / px(CELL.0)).max(1) as usize).min(g.shown.len() - 1), i] { SendMessageW(g.list, 0x1013, i, 0); }
    }
    g.quiet = old;
}

/// Shows what the clock is like now, whoever changed it.
pub fn sync() {
    if !is_open() || me().quiet { return; }
    unsafe {
        let (g, c) = (me(), clock());
        let w = &c.wear;
        let look = LOOKS.iter().position(|l| (l.text, l.accent, l.back, l.strength) == (w.text, w.accent, w.back, w.background)).or((w.text < 0 && w.accent < 0 && w.back < 0).then_some(0));
        let at = [
            clock::SIZES.iter().position(|s| w.scale == w.scale_y && s.1 == w.scale).map_or(-1, |i| i as isize),
            look.map_or(-1, |i| if i == 0 { w.theme as isize } else { i as isize + 1 }),
            w.background as isize, w.font as isize, if w.effect == OWN { 0 } else { w.effect as isize + 1 }, c.opacity as isize,
        ];
        for (h, at) in g.combos.iter().zip(at) { SendMessageW(*h, 0x14E, at as usize, 0); }
        for (i, on) in switches().into_iter().enumerate() { SetWindowTextW(g.toggles[i], wide(&format!("{}, {}", TOGGLES[i], if on { "on" } else { "off" })).as_ptr()); InvalidateRect(g.toggles[i], null(), 0); }
        for b in g.colours { InvalidateRect(b, null(), 0); }
        SetWindowTextW(g.name, wide(designs::face(w.style).name).as_ptr());
        InvalidateRect(g.preview, null(), 0);
        let on = SendMessageW(g.list, 0x100C, usize::MAX, 2);
        if on < 0 || g.shown.get(on as usize) != Some(&w.style) { choose(); }
        // Another design changes two pictures, anything else changes them all. How large and how smooth the clock is does not show in them.
        let look = |w: &Wear| Wear { style: 0, scale: 0, scale_y: 0, smooth: false, motion: false, effect: 0, ..w.clone() };
        let was = g.drawn.replace(w.clone());
        match was { Some(o) if look(&o) == look(w) => for s in [o.style, w.style] { if let Some(i) = g.shown.iter().position(|&n| n == s) { SendMessageW(g.list, 0x1015, i, i as isize); } }, _ => { InvalidateRect(g.list, null(), 0); } }
    }
}
fn switches() -> [bool; 7] { let c = clock(); let w = &c.wear; [c.visible, c.on_top, c.locked, w.seconds, w.smooth, w.date, w.h24] }

unsafe fn command(id: usize, code: usize) {
    let g = me();
    if g.quiet { return; }
    let c = clock();
    let chosen = |h: H| SendMessageW(h, 0x147, 0, 0);
    match id {
        2 => { SendMessageW(g.h, 0x10, 0, 0); } // Esc, the same way as the X: destroying it from here takes twenty times as long
        KIND if code == 1 => filter(),
        FIND if code == 0x300 => filter(),
        i if (COMBO..COMBO + 6).contains(&i) && code == 1 => {
            let at = chosen(g.combos[i - COMBO]);
            if at < 0 { return; }
            let (at, w) = (at as usize, &mut c.wear);
            match i - COMBO {
                0 => (w.scale, w.scale_y) = (clock::SIZES[at].1, clock::SIZES[at].1),
                1 => { let l = &LOOKS[at.saturating_sub(1)]; (w.text, w.accent, w.back, w.background, w.theme) = (l.text, l.accent, l.back, l.strength, (at == 1) as i32); }
                2 => w.background = at.min(BACK_ALPHA.len() - 1),
                3 => w.font = at,
                4 => w.effect = if at == 0 { OWN } else { at as i32 - 1 },
                _ => c.opacity = at,
            }
            clock::changed();
        }
        i if (COLOUR..COLOUR + 3).contains(&i) => {
            let w = &c.wear;
            let old = [w.text, w.accent, w.back][i - COLOUR];
            if let Some(n) = ask_colour(g.h, if old >= 0 { old } else { made(i - COLOUR) }) {
                let w = &mut clock().wear;
                match i - COLOUR { 0 => w.text = n, 1 => w.accent = n, _ => { w.back = n; if w.background == 5 { w.background = 1; } } }
                clock::changed();
            }
        }
        i if (TOGGLE..TOGGLE + 7).contains(&i) => {
            let w = &mut c.wear;
            match i - TOGGLE { 0 => c.visible = !c.visible, 1 => c.on_top = !c.on_top, 2 => c.locked = !c.locked, 3 => w.seconds = !w.seconds, 4 => w.smooth = !w.smooth, 5 => w.date = !w.date, _ => w.h24 = !w.h24 }
            clock::changed();
        }
        SURPRISE => clock::surprise(),
        RESET => {
            let (w, l) = (&mut c.wear, &LOOKS[0]);
            (w.text, w.accent, w.back, w.background, w.theme, w.font, w.effect) = (l.text, l.accent, l.back, l.strength, 0, 0, OWN);
            clock::changed();
        }
        _ => {}
    }
}
/// The colour a design has when nobody chose another: 0 text, 1 accent, 2 background.
fn made(which: usize) -> i32 {
    let (f, light) = (designs::face(clock().wear.style), clock().wear.theme == 1);
    let made = [f.ink, f.accent, f.back][which];
    if made >= 0 { made } else { [if light { 0x181A1E } else { 0xFFFFFF }, swap(me().theme.accent) as i32, if light { 0xF8F8F6 } else { 0x121418 }][which] }
}
/// Between 0xRRGGBB and Windows' 0xBBGGRR.
fn swap(c: u32) -> u32 { (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF }
unsafe fn ask_colour(h: H, now: i32) -> Option<i32> {
    static OWN_COLOURS: std::sync::Mutex<[u32; 16]> = std::sync::Mutex::new([0xFFFFFF; 16]);
    let mut own = *OWN_COLOURS.lock().unwrap();
    let mut c = CHOOSECOLOR { size: size_of::<CHOOSECOLOR>() as u32, h, inst: 0, colour: swap(now as u32), own: own.as_mut_ptr(), flags: 0x103, data: 0, hook: null_mut(), name: null() };
    let ok = late!("comdlg32.dll", ChooseColorW(*mut CHOOSECOLOR) -> i32).is_some_and(|f| f(&mut c) != 0);
    *OWN_COLOURS.lock().unwrap() = own;
    ok.then(|| swap(c.colour) as i32)
}

// ---------------------------------------------------------------- drawing
unsafe fn thumb(d: &NMCUSTOMDRAW) {
    let g = me();
    let (t, Some(&style)) = (g.theme, g.shown.get(d.item)) else { return };
    let mut r = RECT { l: 1, ..Default::default() }; // the icon part
    SendMessageW(g.list, 0x100E, d.item, &mut r as *mut RECT as isize);
    let mid = (r.l + r.r) / 2;
    let r = RECT { l: mid - px(CELL.0 / 2), t: r.t - px(2), r: mid + px(CELL.0 / 2), b: r.t + px(CELL.1 - 2) };
    if d.rc.r <= d.rc.l && r.b < 0 { return; }
    let on = style == clock().wear.style;
    buffered(d.dc, r, |dc| {
        let all = RECT { l: 0, t: 0, r: r.r - r.l, b: r.b - r.t };
        fill(dc, &all, t.back);
        let card = RECT { l: px(2), t: 0, r: all.r - px(2), b: all.b - px(2) };
        if on || g.over == d.item as i32 { Gfx::on(dc).round(card, px(8) as f32, if on { t.accent } else { t.hover }, 255); }
        if on { let i = px(2); Gfx::on(dc).round(RECT { l: card.l + i, t: i, r: card.r - i, b: card.b - i }, px(6) as f32, t.card, 255); }
        let x = (all.r - px(THUMB.0)) / 2;
        let n = Time::now();
        let mut w = clock().wear.clone();
        (w.style, w.motion, w.scale, w.scale_y) = (style, false, 1000, 1000);
        clock::picture(dc, RECT { l: x, t: px(6), r: x + px(THUMB.0), b: px(6 + THUMB.1) }, &w, &g.thumbs, g.dpi, Time(n.0.div_euclid(86_400_000) * 86_400_000 + 36_517_000)); // 10:08:37, when hands look their best
        text(dc, designs::face(style).name, RECT { l: px(10), t: px(6 + THUMB.1), r: all.r - px(10), b: all.b - px(4) }, g.small, t.ink, CENTER);
    });
}
unsafe fn button(d: &DRAWITEMSTRUCT) {
    let g = me();
    let (t, id) = (g.theme, d.id as usize);
    let (down, focus, hot) = (d.state & 1 != 0, d.state & 0x10 != 0 && g.keys, g.hot == d.hwnd);
    buffered(d.dc, d.rc, |dc| {
        let all = d.rc;
        fill(dc, &all, t.back);
        let (w, h) = (all.r, all.b);
        let round = |r: RECT, k: i32, c: u32| Gfx::on(dc).round(r, px(k) as f32, c, 255);
        let inside = |i: i32| RECT { l: i, t: i, r: w - i, b: h - i };
        if id >= TOGGLE && id < TOGGLE + 7 {
            if focus { round(all, 5, t.accent); round(inside(px(1).max(1)), 5, t.back); }
            let (on, x, y, tw, th) = (switches()[id - TOGGLE], px(4), (h - px(18)) / 2, px(34), px(18));
            let track = RECT { l: x, t: y, r: x + tw, b: y + th };
            round(track, 9, if on { t.accent } else { t.dim });
            if !on { round(RECT { l: x + 1, t: y + 1, r: x + tw - 1, b: y + th - 1 }, 9, if hot { t.hover } else { t.back }); }
            Gfx::on(dc).dot((if on { x + tw - th / 2 } else { x + th / 2 }) as f32 - 0.5, y as f32 + th as f32 / 2.0 - 0.5, px(if hot { 6 } else { 5 }) as f32, if on { t.back } else { t.dim });
            text(dc, TOGGLES[id - TOGGLE], RECT { l: x + tw + px(7), t: 0, r: w, b: h }, g.small, t.ink, LEFT);
            return;
        }
        round(all, 6, if focus { t.accent } else { t.line });
        round(inside(if focus { px(2) } else { 1 }), 5, if down { t.line } else if hot { t.hover } else { t.card });
        if id >= COLOUR && id < COLOUR + 3 {
            let i = id - COLOUR;
            let w_ = &clock().wear;
            let own = [w_.text, w_.accent, w_.back][i];
            let (x, y, k) = (px(15) as f32, h as f32 / 2.0, px(7) as f32);
            Gfx::on(dc).dot(x, y, k + 1.0, t.dim);
            Gfx::on(dc).dot(x, y, k, swap(if own >= 0 { own } else { made(i) } as u32));
            text(dc, COLOURS[i], RECT { l: px(28), t: 0, r: w - px(4), b: h }, g.small, t.ink, LEFT);
        } else { text(dc, if id == SURPRISE { "Surprise me" } else { "Original look" }, all, g.font, t.ink, CENTER); }
    });
}
/// The clock as it will be, moving like the real one.
unsafe fn preview(d: &DRAWITEMSTRUCT) {
    let g = me();
    let (t, mut w) = (Time::now(), clock().wear.clone());
    w.motion = clock::may_move();
    let mut did = (false, false);
    buffered(d.dc, d.rc, |dc| { fill(dc, &d.rc, g.theme.back); did = clock::picture(dc, d.rc, &w, &g.fonts, g.dpi, t); });
    SetTimer(g.h, 1, clock::wait(&w, did, t), null_mut());
}

unsafe extern "system" fn proc(h: H, m: u32, w: usize, l: isize) -> isize {
    if !is_open() || me().h != h { return DefWindowProcW(h, m, w, l); }
    let g = me();
    match m {
        0x14 => 1,
        0xF => {
            let mut p: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(h, &mut p);
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            fill(dc, &r, g.theme.back);
            let f = find_box(&r);
            Gfx::on(dc).round(f, px(6) as f32, g.theme.line, 255);
            Gfx::on(dc).round(RECT { l: f.l + 1, t: f.t + 1, r: f.r - 1, b: f.b - 1 }, px(5) as f32, g.theme.card, 255);
            EndPaint(h, &p);
            0
        }
        0x133 | 0x134 | 0x138 => {
            let field = l == g.find || m == 0x134;
            SetTextColor(w as H, if l == g.count || g.labels.contains(&l) { g.theme.dim } else { g.theme.ink });
            SetBkColor(w as H, if field { g.theme.card } else { g.theme.back });
            if field { g.field } else { g.back }
        }
        0x2B => { let d = &*(l as *const DRAWITEMSTRUCT); if d.id as usize == PREVIEW { preview(d); } else { button(d); } 1 }
        0x113 if w == 1 => { KillTimer(h, 1); InvalidateRect(g.preview, null(), 0); 0 }
        0x113 => {
            let (mut p, mut r) = (POINT::default(), RECT::default());
            GetCursorPos(&mut p); GetWindowRect(g.hot, &mut r);
            if g.hot == 0 || WindowFromPoint(p) != g.hot { let old = std::mem::take(&mut g.hot); if old == g.list { hover(-1); } else if old != 0 { InvalidateRect(old, null(), 0); } KillTimer(h, 2); }
            0
        }
        0x20 => {
            let over = w as H;
            let hot = if over == g.list || over == g.surprise || over == g.reset || g.colours.contains(&over) || g.toggles.contains(&over) { over } else { 0 };
            if hot != g.hot {
                if g.hot == g.list { hover(-1); }
                for b in [g.hot, hot] { if b != 0 && b != g.list { InvalidateRect(b, null(), 0); } }
                g.hot = hot;
                if hot != 0 { SetTimer(h, 2, 100, null_mut()); }
            }
            if over == g.list { let mut p = POINT::default(); GetCursorPos(&mut p); ScreenToClient(over, &mut p); let mut hit = [p.x, p.y, 0, 0, 0, 0]; hover(SendMessageW(over, 0x1012, usize::MAX, hit.as_mut_ptr() as isize) as i32); }
            DefWindowProcW(h, m, w, l)
        }
        0x4E if (*(l as *const NMHDR)).id == LIST => match (*(l as *const NMHDR)).code {
            -12 => { let d = &*(l as *const NMCUSTOMDRAW); match d.stage { 1 => 0x20, 0x1_0001 => { thumb(d); 4 } _ => 0 } }
            -177 => {
                let i = &mut (*(l as *mut NMLVDISPINFO)).item;
                if i.mask & 1 != 0 && i.text_max > 0 { if let Some(&s) = g.shown.get(i.item as usize) { let n = wide(designs::face(s).name); let k = n.len().min(i.text_max as usize); std::ptr::copy_nonoverlapping(n.as_ptr(), i.text, k); *i.text.add(k - 1) = 0; } }
                0
            }
            -101 => {
                let n = &*(l as *const NMLISTVIEW);
                if !g.quiet && n.new & 2 != 0 && n.old & 2 == 0 { if let Some(&s) = g.shown.get(n.item as usize) { if s != clock().wear.style { clock::wear(s); } } }
                0
            }
            _ => 0,
        },
        0x111 => { command(w & 0xFFFF, w >> 16); 0 }
        5 => { if w != 1 { layout(); } 0 }
        0x24 => { DefWindowProcW(h, m, w, l); (*(l as *mut POINT).add(3)) = POINT { x: px(760), y: px(600) }; 0 }
        0x1A | 0x31A => { colours(); 0 }
        0x2E0 => { g.dpi = (w & 0xFFFF) as i32; let r = &*(l as *const RECT); fonts(); SetWindowPos(h, 0, r.l, r.t, r.r - r.l, r.b - r.t, 0x14); layout(); sync(); 0 }
        2 => {
            for t in 1..=2 { KillTimer(h, t); }
            drop_fonts();
            SendMessageW(g.list, 0x1003, 0, 0);
            if let Some(f) = late!("comctl32.dll", ImageList_Destroy(H) -> i32) { f(g.images); }
            drop(Box::from_raw(GALLERY.swap(0, Relaxed) as *mut Gallery));
            if !app().shown { rest(); }
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
unsafe fn hover(i: i32) {
    let g = me();
    if i == g.over { return; }
    for n in [std::mem::replace(&mut g.over, i), i] { if n >= 0 { SendMessageW(g.list, 0x1015, n as usize, n as isize); } }
}
