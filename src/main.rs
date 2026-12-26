#![windows_subsystem = "windows"]
// Desk Widgets: a panel of widgets that opens with Win+W or from the tray. This file is the panel; the widgets are in cards.rs.
mod cards; mod clock; mod dates; mod designs; mod draw; mod gallery; mod gdip; mod kit; mod replace; mod weather; mod win;

use cards::*;
use draw::*;
use std::{fs, path::PathBuf, ptr::{null, null_mut}, sync::{atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed}, Mutex}, time::Duration};
use weather::{Place, Weather};
use win::*;

const CLASS: &str = "DeskWidgets";
const SETTINGS: &str = r"Software\DeskWidgets";
pub const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const GEAR: usize = 10; const PREV: usize = 11; const NEXT: usize = 12; const CITY: usize = 13; const NEW: usize = 14; const TODOS: usize = 15; const TEXT: usize = 16; const DESIGNS: usize = 17; const MORE: usize = 20;
const EXIT: usize = 99; // the uninstaller sends this too
pub const WM_OPEN: u32 = 0x8001; const WM_TOGGLE: u32 = 0x8002; const WM_TRAY: u32 = 0x8003; const WM_NET: u32 = 0x8004;

pub struct App {
    h: H, pub theme: Theme, dpi: i32, pub font: H, pub bold: H, title: H, pub big: H, pub small: H, struck: H, glyph: H, card: H, back: H,
    order: Vec<usize>, places: Vec<(usize, RECT)>, scroll: i32, height: i32, pub shown: bool, keep: bool, winw: bool, hook: H, keys: bool, hot: H, closed: u64, minute: u16,
    gear: H, prev: H, next: H, more: [H; 6], designs: H, pub fonts: kit::Fonts, city: H, new: H, todos: H, notes: H,
    pub month: (i32, u32), pub pc: Pc, pub todo: Vec<(bool, String)>, dirty: bool,
    pub place: Option<Place>, pub weather: Option<Weather>, pub fahrenheit: bool, pub picking: bool, pub note: String, pub updated: SYSTEMTIME, fetched: u64, busy: bool,
}
static APP: AtomicIsize = AtomicIsize::new(0);
/// The one panel's state. Only the panel's own thread calls this.
#[allow(clippy::mut_from_ref)]
pub fn app() -> &'static mut App { unsafe { &mut *(APP.load(Relaxed) as *mut App) } }
pub fn px(v: i32) -> i32 { v * app().dpi / 96 }

enum Net { Places(Result<Vec<Place>, String>), Weather(bool, Result<Weather, String>) }
static ARRIVED: Mutex<Vec<Net>> = Mutex::new(vec![]);
static PANEL: AtomicIsize = AtomicIsize::new(0);
static BACK: AtomicU32 = AtomicU32::new(0); // sent when Explorer restarts and the tray is empty

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    unsafe {
        if let Some(f) = late!("user32.dll", SetProcessDpiAwarenessContext(isize) -> i32) { f(-4); }
        if has("--replace") || has("--restore") {
            if let Some(k) = Key::create(HKCU, SETTINGS) { k.set_number("WinW", has("--replace") as u32); }
            let ok = if has("--replace") { replace::turn_off() } else { replace::give_back() };
            if !ok && !has("--quiet") { say(0, "Windows did not allow the change."); }
            std::process::exit(!ok as i32);
        }
        let there = FindWindowW(wide(CLASS).as_ptr(), null());
        if there != 0 {
            let mut p = 0;
            GetWindowThreadProcessId(there, &mut p);
            AllowSetForegroundWindow(p);
            if !has("--tray") { PostMessageW(there, WM_OPEN, 0, 0); }
            return;
        }
        run(!has("--tray"));
    }
}

pub fn say(h: H, t: &str) { unsafe { MessageBoxW(h, wide(t).as_ptr(), wide("Desk Widgets").as_ptr(), 0x30); } }

// ---------------------------------------------------------------- what is kept
fn folder() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Desk Widgets") }
/// Writes beside the file and then swaps, so a power cut never leaves half a file.
fn keep(name: &str, text: &str) -> bool {
    let (dir, new) = (folder(), folder().join(format!("{name}.new")));
    fs::create_dir_all(&dir).is_ok() && fs::write(&new, text).is_ok() && fs::rename(&new, dir.join(name)).is_ok()
}
/// Another program may hold the file for a moment. Stops rather than show an empty list that would replace the real one.
fn read(name: &str) -> String {
    for _ in 0..10 {
        match fs::read(folder().join(name)) {
            Ok(b) => return String::from_utf8_lossy(&b).trim_start_matches('\u{FEFF}').into(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return String::new(),
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
    say(0, &format!("{} cannot be read, so Desk Widgets stops here to keep it safe. Try again later.", folder().join(name).display()));
    std::process::exit(1)
}
fn todo_text(t: &[(bool, String)]) -> String { t.iter().map(|(done, s)| format!("[{}] {s}\n", if *done { 'x' } else { ' ' })).collect() }
fn todo_from(s: &str) -> Vec<(bool, String)> {
    s.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).map(|l| match l.strip_prefix("[x] ") { Some(t) => (true, t.into()), None => (false, l.strip_prefix("[ ] ").unwrap_or(l).into()) }).collect()
}

fn save_settings() {
    let a = app();
    let Some(k) = Key::create(HKCU, SETTINGS) else { return };
    k.set_text("Widgets", &a.order.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","));
    for (n, v) in [("KeepOpen", a.keep), ("WinW", a.winw), ("Fahrenheit", a.fahrenheit)] { k.set_number(n, v as u32); }
    if let Some(p) = &a.place { for (n, v) in [("City", p.name.clone()), ("CityDetail", p.detail.clone()), ("Latitude", p.lat.to_string()), ("Longitude", p.lon.to_string())] { k.set_text(n, &v); } }
}
/// `new`: the order is from before there was a clock, which then goes first.
fn order_from(s: &str, new: bool) -> Vec<usize> { let mut o = if new { vec![CLOCK] } else { vec![] }; for i in s.split(',').filter_map(|n| n.trim().parse().ok()).filter(|i| *i < CARDS.len()) { if !o.contains(&i) { o.push(i); } } o }

/// Countries that use Fahrenheit; everyone can change it.
fn fahrenheit_here() -> bool {
    let mut b = [0u16; 16];
    unsafe { if let Some(f) = late!("kernel32.dll", GetUserDefaultGeoName(*mut u16, i32) -> i32) { f(b.as_mut_ptr(), 16); } }
    ["US", "BS", "BZ", "KY", "PW", "LR", "FM", "MH"].contains(&narrow(&b).as_str())
}

// ---------------------------------------------------------------- start
unsafe fn run(open_now: bool) {
    CoInitializeEx(null_mut(), 2);
    if let Some(f) = late_ordinal("uxtheme.dll", 135) { std::mem::transmute::<Ptr, unsafe extern "system" fn(i32) -> i32>(f)(1); }
    let inst = GetModuleHandleW(null());
    let c = WNDCLASS { style: 0, wndproc: proc, cls: 0, wnd: 0, inst, icon: LoadIconW(inst, 1), cursor: LoadCursorW(0, 32512), back: 0, menu: null(), name: wide(CLASS).leak().as_ptr() };
    RegisterClassW(&c);
    let set = Key::open(HKCU, SETTINGS, false);
    let (num, txt) = (|n: &str| set.as_ref().and_then(|k| k.number(n)), |n: &str| set.as_ref().and_then(|k| k.text(n)));
    let place = txt("City").and_then(|name| Some(Place { name, detail: txt("CityDetail")?, lat: txt("Latitude")?.parse().ok()?, lon: txt("Longitude")?.parse().ok()? }));
    let a = Box::leak(Box::new(App {
        h: 0, theme: Theme::now(), dpi: 96, font: 0, bold: 0, title: 0, big: 0, small: 0, struck: 0, glyph: 0, card: 0, back: 0,
        order: txt("Widgets").map_or(vec![CLOCK, CALENDAR, WEATHER, PC, TODO, NOTES], |s| order_from(&s, clock::is_new())), places: vec![], scroll: 0, height: 0, shown: false, keep: num("KeepOpen") == Some(1), winw: num("WinW") == Some(1), hook: 0, keys: false, hot: 0, closed: 0, minute: 99,
        gear: 0, prev: 0, next: 0, more: [0; 6], designs: 0, fonts: kit::Fonts::default(), city: 0, new: 0, todos: 0, notes: 0,
        month: (2000, 1), pc: Pc::default(), todo: todo_from(&read("todo.txt")), dirty: false,
        place, weather: None, fahrenheit: num("Fahrenheit").map_or_else(fahrenheit_here, |v| v == 1), picking: false, note: String::new(), updated: SYSTEMTIME::default(), fetched: 0, busy: false,
    }));
    drop(set);
    APP.store(a as *mut App as isize, Relaxed);
    BACK.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()), Relaxed);
    let h = CreateWindowExW(0x8_0080, wide(CLASS).as_ptr(), wide("Desk Widgets").as_ptr(), 0x8200_0000, 0, 0, 10, 10, 0, 0, inst, null_mut());
    if h == 0 { say(0, "The panel could not be opened."); return; }
    PANEL.store(h, Relaxed);
    tray(0);
    hook();
    let new = clock::is_new();
    clock::start();
    if new { save_settings(); } // the clock now has its place in the order
    if open_now { open(); clock::retire_old_app(); } else { rest(); }

    let mut m = MSG::default();
    while GetMessageW(&mut m, 0, 0, 0) > 0 {
        if gallery::takes(&mut m) { continue; }
        if m.msg == 0x100 && key(m.hwnd, m.w as i32) { continue; }
        if m.msg == 0x202 && m.hwnd == a.todos && click_todo(m.l) { continue; }
        if IsDialogMessageW(h, &mut m) != 0 { continue; }
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
}

unsafe fn control(class: &str, name: &str, style: u32, id: usize) -> H { CreateWindowExW(0, wide(class).as_ptr(), wide(name).as_ptr(), 0x4001_0000 | style, 0, 0, 0, 0, app().h, id as H, GetModuleHandleW(null()), null_mut()) }

/// The words in an empty field. Windows draws them too dim to read in dark mode, so they are drawn again on top.
pub unsafe fn set_hint(edit: H, words: &str, on_card: bool) {
    SendMessageW(edit, 0x1501, 1, wide(words).as_ptr() as isize);
    if let Some(f) = late!("comctl32.dll", SetWindowSubclass(H, unsafe extern "system" fn(H, u32, usize, isize, usize, usize) -> isize, usize, usize) -> i32) { f(edit, hint, 1, on_card as usize); }
}
unsafe extern "system" fn hint(h: H, m: u32, w: usize, l: isize, _: usize, on_card: usize) -> isize {
    let Some(usual) = late!("comctl32.dll", DefSubclassProc(H, u32, usize, isize) -> isize) else { return DefWindowProcW(h, m, w, l) };
    let r = usual(h, m, w, l);
    if m == 0xF && GetWindowTextLengthW(h) == 0 {
        let (t, mut words, mut at) = (app().theme, [0u16; 64], RECT::default());
        SendMessageW(h, 0x1502, words.as_mut_ptr() as usize, 64);
        SendMessageW(h, 0xB2, 0, &mut at as *mut RECT as isize);
        HideCaret(h);
        let dc = GetDC(h);
        fill(dc, &at, if on_card == 1 { t.card } else { t.back });
        text(dc, &narrow(&words), at, SendMessageW(h, 0x31, 0, 0), t.dim, LEFT);
        ReleaseDC(h, dc);
        ShowCaret(h);
    }
    r
}

unsafe fn create(h: H) {
    let a = app();
    a.h = h;
    a.gear = control("BUTTON", "Settings", 0xB, GEAR);
    // Made in the order Tab goes through them.
    a.designs = control("BUTTON", "Clock designs", 0xB, DESIGNS); a.more[CLOCK] = control("BUTTON", "Clock options", 0xB, MORE + CLOCK);
    a.prev = control("BUTTON", "Previous month", 0xB, PREV); a.next = control("BUTTON", "Next month", 0xB, NEXT); a.more[CALENDAR] = control("BUTTON", "Calendar options", 0xB, MORE);
    a.city = control("EDIT", "", 0x80, CITY); a.more[WEATHER] = control("BUTTON", "Weather options", 0xB, MORE + 1);
    a.more[PC] = control("BUTTON", "This PC options", 0xB, MORE + 2);
    a.new = control("EDIT", "", 0x80, NEW); a.todos = control("LISTBOX", "To do", 0x0020_0151, TODOS); a.more[TODO] = control("BUTTON", "To do options", 0xB, MORE + 3);
    a.notes = control("EDIT", "", 0x1044, TEXT); a.more[NOTES] = control("BUTTON", "Notes options", 0xB, MORE + 4);
    set_hint(a.city, "City", false);
    set_hint(a.new, "Add something to do", false);
    SendMessageW(a.new, 0xC5, 300, 0);
    SendMessageW(a.notes, 0xC5, 1 << 20, 0);
    SetWindowTextW(a.notes, wide(&read("notes.txt").replace("\r\n", "\n").replace('\n', "\r\n")).as_ptr());
    a.dirty = false;
    fonts();
    colours();
    fill_todos();
}

pub fn new_font(size: i32, weight: i32, face: &str) -> H { unsafe { CreateFontW(-size, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr()) } }
/// Windows 11 has the first, Windows 10 the second.
pub fn icon_font() -> &'static str { if std::path::Path::new(r"C:\Windows\Fonts\SegoeIcons.ttf").exists() { "Segoe Fluent Icons" } else { "Segoe MDL2 Assets" } }
unsafe fn fonts() {
    let a = app();
    for f in [a.font, a.bold, a.title, a.big, a.small, a.struck, a.glyph] { if f != 0 { DeleteObject(f); } }
    let new = |size: i32, weight: i32| new_font(px(size), weight, "Segoe UI");
    a.font = new(13, 400); a.bold = new(13, 600); a.title = new(24, 600); a.big = new(32, 400); a.small = new(12, 400);
    a.struck = CreateFontW(-px(13), 0, 0, 0, 400, 0, 0, 1, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());
    a.glyph = new_font(px(14), 400, icon_font());
    for c in [a.city, a.new, a.todos, a.notes] { SendMessageW(c, 0x30, a.font as usize, 1); }
    SendMessageW(a.todos, 0x1A0, 0, px(34) as isize);
    SendMessageW(a.notes, 0xD3, 3, 0);
}

unsafe fn colours() {
    let a = app();
    a.theme = Theme::now();
    a.fonts.clear();
    let t = a.theme;
    for b in [a.card, a.back] { if b != 0 { DeleteObject(b); } }
    (a.card, a.back) = (CreateSolidBrush(t.card), CreateSolidBrush(t.back));
    if let Some(f) = late!("dwmapi.dll", DwmSetWindowAttribute(H, u32, *const u32, u32) -> i32) { f(a.h, 20, &(t.dark as u32), 4); f(a.h, 33, &2, 4); f(a.h, 34, &t.line, 4); }
    if let Some(f) = late!("uxtheme.dll", SetWindowTheme(H, *const u16, *const u16) -> i32) {
        for c in [a.city, a.new, a.todos, a.notes] { f(c, wide(if t.dark { "DarkMode_Explorer" } else { "Explorer" }).as_ptr(), null()); }
    }
    InvalidateRect(a.h, null(), 1);
}

// ---------------------------------------------------------------- open and close
unsafe fn place_panel() -> RECT {
    let a = app();
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    let mut m = MONITORINFO { size: 40, ..Default::default() };
    let on = MonitorFromPoint(p, 1);
    GetMonitorInfoW(on, &mut m);
    // Moving there first makes Windows report that screen's scale.
    if !a.shown || MonitorFromWindow(a.h, 2) != on { SetWindowPos(a.h, 0, m.work.l + 1, m.work.t + 1, 10, 10, 0x14); }
    let dpi = GetDpiForWindow(a.h) as i32;
    if dpi != a.dpi || a.font == 0 { a.dpi = dpi; fonts(); }
    let (w, h, gap) = (m.work.r - m.work.l, m.work.b - m.work.t, px(12));
    let columns = if a.order.len() < 2 || w < px(2 * WIDTH + GAP + 2 * EDGE) + 2 * gap { 1 } else { 2 };
    let (places, high) = flow(&a.order, columns);
    (a.places, a.height) = (places, px(high.max(HEAD + 60)));
    let (w, h) = (px(columns as i32 * (WIDTH + GAP) - GAP + 2 * EDGE), a.height.min(h - 2 * gap));
    RECT { l: m.work.l + gap, t: m.work.b - gap - h, r: m.work.l + gap + w, b: m.work.b - gap }
}

unsafe fn open() {
    let a = app();
    if !a.shown {
        let n = dates::now();
        (a.month, a.scroll, a.keys) = ((n.y as i32, n.m as u32), 0, false);
        a.pc.measure();
        let r = place_panel();
        SetLayeredWindowAttributes(a.h, 0, 0, 2);
        SetWindowPos(a.h, 0, r.l, r.t, r.r - r.l, r.b - r.t, 0x14);
        layout();
        a.shown = true;
        ShowWindow(a.h, 5);
        UpdateWindow(a.h);
        SetForegroundWindow(a.h);
        SetTimer(a.h, 1, 1000, null_mut());
        let mut moves = 1;
        SystemParametersInfoW(0x1042, 0, &mut moves, 0);
        for i in 1..=8 {
            if moves == 0 { break; }
            let k = 1.0 - (1.0 - i as f32 / 8.0).powi(3);
            SetLayeredWindowAttributes(a.h, 0, (k * 255.0) as u8, 2);
            SetWindowPos(a.h, 0, r.l - ((1.0 - k) * px(28) as f32) as i32, r.t, 0, 0, 0x15);
            UpdateWindow(a.h);
            std::thread::sleep(Duration::from_millis(12));
        }
        SetLayeredWindowAttributes(a.h, 0, 255, 2);
        refresh_weather(false);
    }
    SetForegroundWindow(a.h);
    SetFocus(a.h);
}
unsafe fn close() {
    let a = app();
    if !a.shown { return; }
    a.shown = false;
    a.closed = GetTickCount64();
    KillTimer(a.h, 1);
    save_notes();
    a.fonts.clear();
    if a.place.is_some() && a.picking { a.picking = false; a.note.clear(); }
    ShowWindow(a.h, 0);
    rest();
}
/// While hidden nothing runs, so the memory can go back to Windows.
pub unsafe fn rest() { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); }

unsafe fn layout() {
    let a = app();
    let mut r = RECT::default();
    GetClientRect(a.h, &mut r);
    a.scroll = a.scroll.clamp(0, (a.height - r.b).max(0));
    let s = a.scroll;
    let mv = |h: H, x: i32, y: i32, w: i32, hh: i32, on: bool| { SetWindowPos(h, 0, x, y - s, w, hh, 0x14 | if on { 0x40 } else { 0x80 }); };
    mv(a.gear, r.r - px(EDGE + 34), px(14), px(34), px(34), true);
    for i in 0..CARDS.len() {
        let at = a.places.iter().find(|p| p.0 == i).map(|p| p.1);
        let (on, c) = (at.is_some(), at.unwrap_or_default());
        let (x, y) = (|v: i32| px(c.l + v), |v: i32| px(c.t + v));
        mv(a.more[i], x(WIDTH - 40), y(8), px(32), px(32), on);
        match i {
            CALENDAR => { mv(a.prev, x(WIDTH - 108), y(8), px(32), px(32), on); mv(a.next, x(WIDTH - 74), y(8), px(32), px(32), on); }
            CLOCK => mv(a.designs, x(WIDTH - 74), y(8), px(32), px(32), on),
            WEATHER => mv(a.city, x(50), y(132), px(236), px(19), on && (a.place.is_none() || a.picking)),
            TODO => { mv(a.new, x(22), y(52), px(292), px(19), on); mv(a.todos, x(8), y(86), px(WIDTH - 16), px(364 - 96), on && !a.todo.is_empty()); }
            NOTES => mv(a.notes, x(16), y(42), px(WIDTH - 28), px(176 - 54), on),
            _ => {}
        }
    }
    InvalidateRect(a.h, null(), 0);
}
/// After widgets were added, removed or moved.
unsafe fn rearrange() {
    let a = app();
    save_settings();
    if !a.shown { return; }
    let r = place_panel();
    SetWindowPos(a.h, 0, r.l, r.t, r.r - r.l, r.b - r.t, 0x14);
    layout();
    refresh_weather(false);
}
pub fn redraw(i: usize) { let a = app(); if let Some(p) = a.places.iter().find(|p| p.0 == i) { let r = p.1; let r = RECT { l: px(r.l), t: px(r.t) - a.scroll, r: px(r.r), b: px(r.b) - a.scroll }; unsafe { InvalidateRect(a.h, &r, 0); } } }

// ---------------------------------------------------------------- Win+W and the tray
static HELD: AtomicBool = AtomicBool::new(false);
/// Sees key presses only to notice Win+W, which Windows does not give up otherwise. Nothing else is looked at or kept.
unsafe extern "system" fn on_key(code: i32, w: usize, l: isize) -> isize {
    if code == 0 && *(l as *const u32) == 0x57 {
        let down = |k| GetAsyncKeyState(k) < 0;
        if w == 0x101 || w == 0x105 { HELD.store(false, Relaxed); }
        else if (down(0x5B) || down(0x5C)) && !down(0x10) && !down(0x11) && !down(0x12) {
            if !HELD.swap(true, Relaxed) {
                // Passed on as Win and an unused key, which is registered below. Windows lets only the owner of a
                // registered shortcut take the focus, and it keeps Start from opening when Win is released.
                keybd_event(0xE8, 0, 0, 0); keybd_event(0xE8, 0, 2, 0);
            }
            return 1;
        }
    }
    CallNextHookEx(0, code, w, l)
}
unsafe fn hook() {
    let a = app();
    if a.winw && a.hook == 0 { a.hook = SetWindowsHookExW(13, on_key, GetModuleHandleW(null()), 0); RegisterHotKey(a.h, 1, 0x4008, 0xE8); }
    if !a.winw && a.hook != 0 { UnhookWindowsHookEx(a.hook); UnregisterHotKey(a.h, 1); a.hook = 0; }
}

unsafe fn tray(what: u32) {
    let mut d: NOTIFYICONDATA = std::mem::zeroed();
    (d.size, d.hwnd, d.id, d.flags, d.msg, d.icon) = (size_of::<NOTIFYICONDATA>() as u32, app().h, 1, 7, WM_TRAY, LoadIconW(GetModuleHandleW(null()), 1));
    for (i, c) in "Desk Widgets".encode_utf16().enumerate() { d.tip[i] = c; }
    Shell_NotifyIconW(what, &d);
}

pub fn starts() -> bool { Key::open(HKCU, RUN, false).is_some_and(|k| k.text(CLASS).is_some()) }
pub fn start_with_windows(on: bool) { if let Some(k) = Key::create(HKCU, RUN) { if on { k.set_text(CLASS, &format!("\"{}\" --tray", me())); } else { k.delete(CLASS); } } }
fn me() -> String { std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default() }
pub unsafe fn shell(verb: &str, file: &str, params: &str) -> bool {
    let (v, f, p) = (wide(verb), wide(file), wide(params));
    let mut i: SHELLEXECUTEINFO = std::mem::zeroed();
    (i.size, i.hwnd, i.verb, i.file, i.params, i.show) = (size_of::<SHELLEXECUTEINFO>() as u32, app().h, v.as_ptr(), f.as_ptr(), p.as_ptr(), 1);
    ShellExecuteExW(&mut i) != 0
}

pub unsafe fn pick(items: &[(usize, String, bool)], x: i32, y: i32, right: bool) -> usize {
    let m = CreatePopupMenu();
    for (id, t, tick) in items { if *id == 0 { AppendMenuW(m, 0x800, 0, null()); } else { AppendMenuW(m, if *tick { 8 } else { 0 }, *id, wide(&t.replace('&', "&&")).as_ptr()); } }
    let r = TrackPopupMenu(m, 0x182 | if right { 8 } else { 0 }, x, y, 0, app().h, null());
    DestroyMenu(m);
    r as usize
}
unsafe fn under(h: H) -> (i32, i32) { let mut r = RECT::default(); GetWindowRect(h, &mut r); (r.r, r.b + px(4)) }

unsafe fn settings_menu(x: i32, y: i32, from_tray: bool) {
    let a = app();
    let mut v: Vec<(usize, String, bool)> = vec![];
    if from_tray { v.push((1, "Open".into(), false)); v.extend(clock::lines()); v.push((0, String::new(), false)); }
    v.extend(CARDS.iter().enumerate().map(|(i, c)| (100 + i, c.0.to_string(), a.order.contains(&i))));
    v.extend([(0, String::new(), false), (2, "Keep open when I click elsewhere".into(), a.keep), (3, "Start with Windows".into(), starts()), (4, "Open with Win+W instead of Windows Widgets".into(), a.winw), (0, String::new(), false), (EXIT, "Exit".into(), false)]);
    SetForegroundWindow(a.h); // otherwise a menu from the tray stays open
    match pick(&v, x, y, !from_tray) {
        1 => open(),
        2 => { a.keep = !a.keep; save_settings(); }
        3 => {
            let on = !starts();
            start_with_windows(on);
        }
        4 => {
            a.winw = !a.winw;
            save_settings();
            hook();
            // Win+W itself works at once. Switching Windows Widgets off, or back on, needs an administrator.
            if a.winw && !replace::is_off() { shell("runas", &me(), "--replace"); }
            if !a.winw && replace::ours() { shell("runas", &me(), "--restore"); }
        }
        EXIT => { DestroyWindow(a.h); }
        n @ 30..=39 => clock::run(n),
        n if n >= 100 => { let i = n - 100; if let Some(p) = a.order.iter().position(|c| *c == i) { a.order.remove(p); } else { a.order.push(i); } rearrange(); }
        _ => {}
    }
}

unsafe fn card_menu(i: usize) {
    let a = app();
    let Some(at) = a.order.iter().position(|c| *c == i) else { return };
    let mut v: Vec<(usize, String, bool)> = match i {
        CLOCK => clock::lines(),
        CALENDAR => vec![(10, "Go to today".into(), false)],
        WEATHER if a.place.is_some() => vec![(11, "Change city".into(), false), (12, "Refresh".into(), false), (13, "Use Fahrenheit".into(), a.fahrenheit)],
        PC => vec![(14, "Open Task Manager".into(), false)],
        TODO if a.todo.iter().any(|t| t.0) => vec![(15, "Remove finished".into(), false)],
        _ => vec![],
    };
    if !v.is_empty() { v.push((0, String::new(), false)); }
    if at > 0 { v.push((1, "Move earlier".into(), false)); }
    if at + 1 < a.order.len() { v.push((2, "Move later".into(), false)); }
    v.push((3, "Remove from the panel".into(), false));
    let (x, y) = under(a.more[i]);
    match pick(&v, x, y, true) {
        1 => { a.order.swap(at, at - 1); rearrange(); }
        2 => { a.order.swap(at, at + 1); rearrange(); }
        3 => { a.order.remove(at); rearrange(); }
        10 => { let n = dates::now(); a.month = (n.y as i32, n.m as u32); redraw(CALENDAR); }
        11 => { a.picking = true; a.note.clear(); SetWindowTextW(a.city, wide("").as_ptr()); layout(); SetFocus(a.city); }
        12 => refresh_weather(true),
        13 => { a.fahrenheit = !a.fahrenheit; a.weather = None; save_settings(); refresh_weather(true); }
        14 => { let dir = Key::open(HKLM, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", false).and_then(|k| k.text("SystemRoot")).unwrap_or("C:\\Windows".into()); shell("open", &format!("{dir}\\System32\\taskmgr.exe"), ""); }
        n @ 30..=39 => clock::run(n),
        15 => { a.todo.retain(|t| !t.0); fill_todos(); save_todos(); }
        _ => {}
    }
}

// ---------------------------------------------------------------- weather
fn net(f: impl FnOnce() -> Net + Send + 'static) {
    std::thread::spawn(move || { let r = f(); ARRIVED.lock().unwrap().push(r); unsafe { PostMessageW(PANEL.load(Relaxed), WM_NET, 0, 0); } });
}
fn refresh_weather(now: bool) {
    let a = app();
    let old = unsafe { GetTickCount64() }.saturating_sub(a.fetched) > 30 * 60 * 1000;
    if let (Some(p), true, false) = (a.place.clone(), a.order.contains(&WEATHER) && (now || a.weather.is_none() || old), a.busy) {
        a.busy = true;
        a.note.clear();
        let f = a.fahrenheit;
        net(move || Net::Weather(f, weather::load(&p, f)));
    }
    redraw(WEATHER);
}
unsafe fn arrived() {
    let a = app();
    let all = std::mem::take(&mut *ARRIVED.lock().unwrap());
    for n in all {
        a.busy = false;
        match n {
            Net::Weather(f, _) if f != a.fahrenheit => refresh_weather(true), // the unit was changed meanwhile
            Net::Weather(_, Ok(w)) => (a.weather, a.updated, a.fetched) = (Some(w), dates::now(), GetTickCount64()),
            Net::Weather(_, Err(e)) | Net::Places(Err(e)) => a.note = e,
            Net::Places(Ok(p)) if p.is_empty() => a.note = "No city with that name was found".into(),
            Net::Places(Ok(p)) => {
                a.note.clear();
                let mut r = RECT::default();
                GetWindowRect(a.city, &mut r);
                let items: Vec<_> = p.iter().enumerate().map(|(i, p)| (i + 1, if p.detail.is_empty() { p.name.clone() } else { format!("{}, {}", p.name, p.detail) }, false)).collect();
                let n = if a.shown { pick(&items, r.l - px(10), r.b + px(10), false) } else { 0 };
                if n > 0 { (a.place, a.picking, a.weather) = (Some(p[n - 1].clone()), false, None); save_settings(); layout(); refresh_weather(true); }
            }
        }
    }
    redraw(WEATHER);
}

// ---------------------------------------------------------------- to do and notes
unsafe fn fill_todos() {
    let a = app();
    let (at, top) = (SendMessageW(a.todos, 0x188, 0, 0), SendMessageW(a.todos, 0x18E, 0, 0));
    SendMessageW(a.todos, 0xB, 0, 0);
    SendMessageW(a.todos, 0x184, 0, 0);
    for (done, s) in &a.todo { SendMessageW(a.todos, 0x180, 0, wide(&format!("{s}{}", if *done { ", done" } else { "" })).as_ptr() as isize); }
    SendMessageW(a.todos, 0x186, at.min(a.todo.len() as isize - 1) as usize, 0);
    SendMessageW(a.todos, 0x197, top.max(0) as usize, 0);
    SendMessageW(a.todos, 0xB, 1, 0);
    layout();
}
fn save_todos() { if !keep("todo.txt", &todo_text(&app().todo)) { say(app().h, "The to-do list could not be saved."); } }
unsafe fn change_todo(i: usize, remove: bool) {
    let a = app();
    if i >= a.todo.len() { return; }
    if remove { a.todo.remove(i); } else { a.todo[i].0 = !a.todo[i].0; }
    fill_todos();
    save_todos();
}
unsafe fn click_todo(l: isize) -> bool {
    let a = app();
    let hit = SendMessageW(a.todos, 0x1A9, 0, l);
    if hit >> 16 != 0 || a.todo.is_empty() { return false; }
    let mut r = RECT::default();
    GetClientRect(a.todos, &mut r);
    DispatchMessageW(&MSG { hwnd: a.todos, msg: 0x202, l, ..Default::default() }); // lets the list finish its own click first
    change_todo((hit & 0xFFFF) as usize, (l as i16 as i32) > r.r - px(32));
    true
}
pub fn typed(h: H) -> String {
    unsafe { let n = GetWindowTextLengthW(h) as usize + 1; let mut b = vec![0u16; n]; GetWindowTextW(h, b.as_mut_ptr(), n as i32); narrow(&b) }
}
fn save_notes() {
    let a = app();
    if !a.dirty { return; }
    static TOLD: AtomicBool = AtomicBool::new(false);
    a.dirty = !keep("notes.txt", &typed(a.notes).replace("\r\n", "\n"));
    // Tried again every minute and when the panel closes, but said only once.
    if TOLD.swap(a.dirty, Relaxed) < a.dirty { say(a.h, "The notes could not be saved. Desk Widgets keeps trying."); }
}

unsafe fn key(f: H, k: i32) -> bool {
    let a = app();
    if !a.keys && matches!(k, 9 | 0x25..=0x28) { a.keys = true; InvalidateRect(a.h, null(), 0); }
    match k {
        0x1B => { if a.picking && a.place.is_some() { a.picking = false; a.note.clear(); layout(); } else { close(); } }
        0x0D if f == a.new => {
            let t = typed(a.new).trim().to_string();
            if !t.is_empty() { a.todo.push((false, t)); SetWindowTextW(a.new, wide("").as_ptr()); fill_todos(); SendMessageW(a.todos, 0x197, a.todo.len() - 1, 0); save_todos(); }
        }
        0x0D if f == a.city => {
            let t = typed(a.city).trim().to_string();
            if t.chars().count() > 1 && !a.busy { a.busy = true; a.note = "Looking for it".into(); redraw(WEATHER); net(move || Net::Places(weather::find(&t))); }
        }
        0x20 | 0x2E if f == a.todos => { let i = SendMessageW(a.todos, 0x188, 0, 0); if i >= 0 { change_todo(i as usize, k == 0x2E); } }
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- drawing
unsafe fn button(d: &DRAWITEMSTRUCT) {
    let a = app();
    let (t, id) = (a.theme, d.id as usize);
    let (down, focus) = (d.state & 1 != 0, d.state & 0x10 != 0 && a.keys);
    let under = if id == GEAR { t.back } else { t.card };
    buffered(d.dc, d.rc, |dc| {
        fill(dc, &d.rc, under);
        if a.hot == d.hwnd || down || focus {
            let g = Gfx::on(dc);
            let i = if focus { px(2) } else { 0 };
            if focus { g.round(d.rc, px(6) as f32, t.accent, 255); }
            g.round(RECT { l: i, t: i, r: d.rc.r - i, b: d.rc.b - i }, px(5) as f32, if down { t.line } else { t.hover }, 255);
        }
        let c = match id { GEAR => 0xE713, PREV => 0xE76B, NEXT => 0xE76C, DESIGNS => 0xE790, _ => 0xE712 };
        text(dc, &String::from_utf16_lossy(&[c]), d.rc, a.glyph, t.dim, CENTER);
    });
}
unsafe fn todo_row(d: &DRAWITEMSTRUCT) {
    let a = app();
    let t = a.theme;
    let Some((done, s)) = a.todo.get(d.item as usize) else { return };
    let (w, h) = (d.rc.r - d.rc.l, d.rc.b - d.rc.t);
    buffered(d.dc, d.rc, |dc| {
        let all = RECT { l: 0, t: 0, r: w, b: h };
        fill(dc, &all, t.card);
        {
            let g = Gfx::on(dc);
            if d.state & 0x10 != 0 && a.keys { g.round(RECT { l: 0, t: px(1), r: w, b: h - px(1) }, px(5) as f32, t.hover, 255); }
            let (x, y) = (px(18) as f32, h as f32 / 2.0);
            g.dot(x, y, px(9) as f32, if *done { t.accent } else { t.dim });
            if *done { let k = px(1) as f32; g.lines(&[P(x - 4.0 * k, y), P(x - k, y + 3.0 * k), P(x + 4.0 * k, y - 3.0 * k)], t.card, 255, 1.6 * k); }
            else { g.dot(x, y, px(9) as f32 - 1.5, t.card); }
        }
        text(dc, s, RECT { l: px(36), t: 0, r: w - px(34), b: h }, if *done { a.struck } else { a.font }, if *done { t.dim } else { t.ink }, LEFT);
        text(dc, "\u{E711}", RECT { l: w - px(32), t: 0, r: w, b: h }, a.glyph, mix(t.card, t.dim, 0.6), CENTER);
    });
}

unsafe fn paint(h: H) {
    let a = app();
    let mut p: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(h, &mut p);
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    buffered(dc, r, |dc| {
        fill(dc, &r, a.theme.back);
        let n = dates::now();
        let s = a.scroll;
        let wide = a.places.iter().any(|p| p.1.l > EDGE);
        text(dc, &dates::clock(&n), RECT { l: px(EDGE + 4), t: px(10) - s, r: px(200), b: px(52) - s }, a.title, a.theme.ink, LEFT);
        text(dc, &dates::text(dates::number(n.y as i32, n.m as u32, n.d as u32), 2, ""), RECT { l: if wide { px(EDGE + WIDTH + GAP + 4) } else { px(140) }, t: px(12) - s, r: r.r - px(EDGE + 42), b: px(52) - s }, a.font, a.theme.dim, LEFT);
        for (i, c) in &a.places { draw(dc, *i, RECT { l: px(c.l), t: px(c.t) - s, r: px(c.r), b: px(c.b) - s }); }
        if a.places.is_empty() { text(dc, "Choose widgets with the button above", RECT { l: 0, t: px(HEAD), ..r }, a.font, a.theme.dim, CENTER); }
    });
    EndPaint(h, &p);
}

unsafe extern "system" fn proc(h: H, m: u32, w: usize, l: isize) -> isize {
    if m == 1 { create(h); return 0; }
    if app().h != h { return DefWindowProcW(h, m, w, l); }
    let a = app();
    if m != 0 && m == BACK.load(Relaxed) { tray(0); return 0; }
    match m {
        WM_OPEN => { open(); 0 }
        WM_TOGGLE | 0x312 => { if a.shown { close(); } else { open(); } 0 }
        WM_NET => { arrived(); 0 }
        // A click on the tray icon has already closed an open panel, because the panel lost the focus.
        WM_TRAY => { let mut p = POINT::default(); GetCursorPos(&mut p); match l as u32 { 0x202 => if a.shown { close(); } else if GetTickCount64() - a.closed > 300 { open(); }, 0x205 => settings_menu(p.x, p.y, true), _ => {} } 0 }
        6 => { if w & 0xFFFF == 0 && a.shown && !a.keep && (l == 0 || GetWindow(l, 4) != h) { close(); } 0 } // stays behind its own messages
        0x14 => 1,
        0xF => { paint(h); 0 }
        0x133 | 0x134 | 0x138 => {
            let field = l == a.new || l == a.city;
            SetTextColor(w as H, a.theme.ink);
            SetBkColor(w as H, if field { a.theme.back } else { a.theme.card });
            if field { a.back } else { a.card }
        }
        0x2B => { let d = &*(l as *const DRAWITEMSTRUCT); if d.kind == 4 { button(d); } else { todo_row(d); } 1 }
        0x20A => { let old = a.scroll; a.scroll -= (w >> 16) as i16 as i32 * px(60) / 120; layout(); if old != a.scroll { UpdateWindow(h); } 0 }
        0x111 => {
            match w & 0xFFFF {
                EXIT => { DestroyWindow(h); }
                GEAR => { let (x, y) = under(a.gear); settings_menu(x, y, false); }
                DESIGNS => gallery::open(),
                PREV => { a.month = dates::add_months(a.month.0, a.month.1, -1); redraw(CALENDAR); }
                NEXT => { a.month = dates::add_months(a.month.0, a.month.1, 1); redraw(CALENDAR); }
                TEXT if w >> 16 == 0x300 => a.dirty = true,
                TEXT if w >> 16 == 0x200 => save_notes(),
                i if (MORE..MORE + CARDS.len()).contains(&i) => card_menu(i - MORE),
                _ => {}
            }
            0
        }
        0x20 => {
            let over = w as H;
            let hot = if over == a.gear || over == a.prev || over == a.next || over == a.designs || a.more.contains(&over) { over } else { 0 };
            if hot != a.hot { for b in [a.hot, hot] { if b != 0 { InvalidateRect(b, null(), 0); } } a.hot = hot; if hot != 0 { SetTimer(h, 2, 100, null_mut()); } }
            DefWindowProcW(h, m, w, l)
        }
        0x113 if w == 2 => {
            let (mut p, mut r) = (POINT::default(), RECT::default());
            GetCursorPos(&mut p); GetWindowRect(a.hot, &mut r);
            if a.hot == 0 || !a.shown || p.x < r.l || p.x >= r.r || p.y < r.t || p.y >= r.b { let old = a.hot; a.hot = 0; if old != 0 { InvalidateRect(old, null(), 0); } KillTimer(h, 2); }
            0
        }
        0x113 => {
            a.pc.measure();
            redraw(PC);
            redraw(CLOCK);
            let n = dates::now();
            if n.min != a.minute { a.minute = n.min; InvalidateRect(h, null(), 0); save_notes(); refresh_weather(false); }
            0
        }
        0x1A => { colours(); if a.shown && w == 0x2F { rearrange(); } 0 } // 0x2F: the taskbar was moved or resized
        // Another screen setup while open: work out the place again.
        0x7E | 0x2E0 => { if a.shown && m == 0x7E { rearrange(); } 0 }
        0x10 => { close(); 0 }
        0x11 => { save_notes(); 1 }
        0x16 => { if w != 0 { DestroyWindow(h); } 0 }
        2 => { save_notes(); clock::quit(); tray(2); PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, w, l),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists_survive_saving() {
        let t = vec![(true, "Buy [x] milk".to_string()), (false, "Çay, 茶".into())];
        assert_eq!(todo_from(&todo_text(&t)), t);
        assert_eq!(todo_from("plain\r\n\r\n[ ] a\n"), [(false, "plain".into()), (false, "a".into())]);
        assert_eq!(order_from("3,1,9,1,x, 0", false), [3, 1, 0]);
        assert_eq!(order_from("1,0,3", true), [CLOCK, 1, 0, 3]);
        assert!(order_from("", false).is_empty());
    }
}
