// What each widget looks like, and where it goes.
use crate::{app, clock, dates, draw::*, kit::{Time, Wear}, px, weather, win::*};

/// Name and height of every widget. The numbers are kept in the settings, so only ever add at the end.
pub const CARDS: [(&str, i32); 6] = [("Calendar", 320), ("Weather", 320), ("This PC", 176), ("To do", 364), ("Notes", 176), ("Clock", 176)];
pub const CALENDAR: usize = 0; pub const WEATHER: usize = 1; pub const PC: usize = 2; pub const TODO: usize = 3; pub const NOTES: usize = 4; pub const CLOCK: usize = 5;
pub const WIDTH: i32 = 336; pub const GAP: i32 = 12; pub const EDGE: i32 = 16; pub const HEAD: i32 = 60;

/// Puts each widget in the shorter column. Returns places at 100% scale and the total height.
pub fn flow(order: &[usize], columns: usize) -> (Vec<(usize, RECT)>, i32) {
    let mut ends = vec![HEAD; columns.max(1)];
    let at = order.iter().map(|&i| {
        let c = (0..ends.len()).min_by_key(|&c| ends[c]).unwrap();
        let (l, t) = (EDGE + c as i32 * (WIDTH + GAP), ends[c]);
        ends[c] += CARDS[i].1 + GAP;
        (i, RECT { l, t, r: l + WIDTH, b: t + CARDS[i].1 })
    }).collect();
    (at, ends.into_iter().max().unwrap() - GAP + EDGE)
}

fn sub(r: RECT, l: i32, t: i32, w: i32, h: i32) -> RECT { RECT { l: r.l + px(l), t: r.t + px(t), r: r.l + px(l + w), b: r.t + px(t + h) } }

pub fn draw(dc: H, i: usize, r: RECT) {
    let a = app();
    let t = a.theme;
    { let g = Gfx::on(dc); g.round(r, px(8) as f32, t.line, 255); g.round(RECT { l: r.l + 1, t: r.t + 1, r: r.r - 1, b: r.b - 1 }, px(7) as f32, t.card, 255); }
    let title = match i {
        CALENDAR => dates::text(dates::number(a.month.0, a.month.1, 1), 8, ""),
        WEATHER => a.place.as_ref().map_or("Weather".into(), |p| p.name.clone()),
        _ => CARDS[i].0.into(),
    };
    text(dc, &title, sub(r, 16, 8, match i { CALENDAR => 190, CLOCK => 160, _ => 230 }, 32), a.bold, t.ink, LEFT);
    match i { CALENDAR => calendar(dc, r), WEATHER => sky_card(dc, r), PC => pc(dc, r), CLOCK => { clock::picture(dc, sub(r, 16, 44, 304, 116), &Wear { motion: false, ..clock::clock().wear.clone() }, &a.fonts, px(96), Time::now()); } TODO => {
        let left = a.todo.iter().filter(|t| !t.0).count();
        if !a.todo.is_empty() { text(dc, &if left == 0 { "All done".into() } else { format!("{left} left") }, sub(r, 180, 8, 108, 32), a.small, t.dim, RIGHT); }
        field(dc, sub(r, 12, 44, 312, 34));
        if a.todo.is_empty() { text(dc, "Nothing to do yet. Type above and press Enter", sub(r, 16, 180, 304, 30), a.small, t.dim, CENTER); }
    } _ => {} }
}
fn field(dc: H, r: RECT) {
    let t = app().theme;
    let g = Gfx::on(dc);
    g.round(r, px(6) as f32, t.line, 255);
    g.round(RECT { l: r.l + 1, t: r.t + 1, r: r.r - 1, b: r.b - 1 }, px(5) as f32, t.back, 255);
}

fn calendar(dc: H, r: RECT) {
    let a = app();
    let t = a.theme;
    let n = dates::now();
    let today = dates::number(n.y as i32, n.m as u32, n.d as u32);
    let first = dates::page(a.month.0, a.month.1, dates::first_day());
    let cell = |c: i32, y: i32, h: i32| sub(r, 14 + c * 44, y, 44, h);
    for c in 0..7 { text(dc, &dates::text(first + c as i64, 0, "ddd"), cell(c, 44, 28), a.small, t.dim, CENTER); }
    for i in 0..42 {
        let (day, b) = (first + i as i64, cell(i % 7, 74 + i / 7 * 39, 38));
        let (_, m, d) = dates::date(day);
        if day == today {
            let (x, y, k) = ((b.l + b.r) / 2, (b.t + b.b) / 2, px(17));
            Gfx::on(dc).round(RECT { l: x - k, t: y - k, r: x + k, b: y + k }, k as f32, t.accent, 255);
        }
        let on = if contrast(t.accent, 0xFFFFFF) > contrast(t.accent, 0x1B1B1B) { 0xFFFFFF } else { 0x1B1B1B };
        text(dc, &d.to_string(), b, if day == today { a.bold } else { a.font }, if day == today { on } else if m == a.month.1 { t.ink } else { mix(t.card, t.dim, 0.55) }, CENTER);
    }
}

const SUN: u32 = 0x3DB0F0; const RAIN: u32 = 0xF0A64C; const SNOW: u32 = 0xF0DCC8;
/// A small picture of the weather, `s` pixels wide.
fn sky(g: &Gfx, x: i32, y: i32, s: i32, code: u32, day: bool) {
    let t = app().theme;
    let k = |v: f32| v * s as f32 / 32.0;
    let (x, y) = (x as f32, y as f32);
    let dot = |cx: f32, cy: f32, r: f32, c: u32| g.dot(x + k(cx), y + k(cy), k(r), c);
    let line = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32, c: u32| g.lines(&[P(x + k(x0), y + k(y0)), P(x + k(x1), y + k(y1))], c, 255, k(w));
    let light = |cx: f32, cy: f32, r: f32| {
        if day {
            dot(cx, cy, r, SUN);
            for i in 0..8 { let (sn, cs) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos(); line(cx + cs * r * 1.4, cy + sn * r * 1.4, cx + cs * r * 1.85, cy + sn * r * 1.85, 2.0, SUN); }
        } else { dot(cx, cy, r * 1.35, if t.dark { 0xE8D8C8 } else { 0xB89878 }); dot(cx + r * 0.65, cy - r * 0.45, r * 1.15, t.card); }
    };
    let cloud = |dy: f32| {
        let c = if t.dark { 0xC8BEB4 } else { 0xB4A89C };
        dot(11.0, 17.0 + dy, 5.5, c); dot(18.0, 13.5 + dy, 7.0, c); dot(24.0, 18.0 + dy, 4.8, c);
        g.area(&[P(x + k(11.0), y + k(15.0 + dy)), P(x + k(24.0), y + k(15.0 + dy)), P(x + k(24.0), y + k(22.7 + dy)), P(x + k(11.0), y + k(22.5 + dy))], c, 255);
    };
    match code {
        0 => light(16.0, 16.0, 7.0),
        1 | 2 => { light(21.0, 10.0, 5.0); cloud(4.0); }
        3 => cloud(1.5),
        45 | 48 => { cloud(-3.0); for i in 0..2 { line(7.0, 23.0 + i as f32 * 4.0, 25.0, 23.0 + i as f32 * 4.0, 2.0, t.dim); } }
        71..=77 | 85 | 86 => { cloud(-4.0); for (a, b) in [(10.0, 24.0), (17.0, 25.0), (24.0, 24.0), (13.5, 29.0), (20.5, 29.0)] { dot(a, b, 1.5, if t.dark { SNOW } else { RAIN }); } }
        95..=99 => { cloud(-4.0); g.area(&[P(x + k(17.0), y + k(18.0)), P(x + k(11.5), y + k(25.5)), P(x + k(15.5), y + k(25.5)), P(x + k(13.5), y + k(31.0)), P(x + k(20.5), y + k(23.0)), P(x + k(16.5), y + k(23.0))], SUN, 255); }
        51..=67 | 80..=82 => { cloud(-4.0); for a in [11.0, 17.0, 23.0] { line(a, 22.0, a - 2.5, 28.0, 2.0, RAIN); } }
        _ => cloud(1.5),
    }
}

fn sky_card(dc: H, r: RECT) {
    let a = app();
    let t = a.theme;
    if a.place.is_none() || a.picking {
        text(dc, "Which city?", sub(r, 16, 92, 304, 26), a.bold, t.ink, CENTER);
        field(dc, sub(r, 40, 124, 256, 34));
        text(dc, if a.note.is_empty() { "Type it and press Enter" } else { &a.note }, sub(r, 16, 164, 304, 24), a.small, t.dim, CENTER);
        text(dc, "Only the city is sent, to open-meteo.com", sub(r, 16, 290, 304, 20), a.small, t.dim, CENTER);
        return;
    }
    let Some(w) = &a.weather else { text(dc, if a.note.is_empty() { "Getting the weather" } else { &a.note }, sub(r, 16, 130, 304, 30), a.font, t.dim, CENTER); return };
    let deg = |v: f64| format!("{:.0}°", if v.round() == 0.0 { 0.0 } else { v });
    { let g = Gfx::on(dc); let b = sub(r, 14, 42, 60, 60); sky(&g, b.l, b.t, px(60), w.code, w.day); }
    text(dc, &deg(w.temp), sub(r, 84, 42, 90, 40), a.big, t.ink, LEFT);
    text(dc, weather::words(w.code), sub(r, 85, 80, 120, 22), a.font, t.dim, LEFT);
    for (i, (k, v)) in [("Feels like", deg(w.feels)), ("Humidity", format!("{:.0}%", w.humidity)), ("Wind", format!("{:.0} {}", w.wind, if a.fahrenheit { "mph" } else { "km/h" }))].iter().enumerate() {
        let y = 42 + i as i32 * 20;
        text(dc, k, sub(r, 196, y, 70, 20), a.small, t.dim, LEFT);
        text(dc, v, sub(r, 250, y, 70, 20), a.small, t.ink, RIGHT);
    }
    // The next 24 hours as one line.
    if w.hours.len() > 2 {
        let b = sub(r, 16, 132, 304, 34);
        let (lo, hi) = w.hours.iter().fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
        let (span, step) = ((hi - lo).max(4.0), (b.r - b.l) as f32 / (w.hours.len() - 1) as f32);
        let mut p: Vec<P> = w.hours.iter().enumerate().map(|(i, v)| P(b.l as f32 + i as f32 * step, b.b as f32 - (v - lo) / span * (b.b - b.t) as f32)).collect();
        let marks: Vec<(i32, i32, String, String)> = (0..w.hours.len()).step_by(6).filter(|i| i + 2 < w.hours.len()).map(|i| (p[i].0 as i32, p[i].1 as i32, deg(w.hours[i] as f64),
            if i == 0 { "Now".into() } else { dates::clock(&SYSTEMTIME { y: 2026, m: 1, d: 1, h: ((w.from + i) % 24) as u16, ..Default::default() }).replace(":00", "") })).collect();
        {
            let g = Gfx::on(dc);
            g.lines(&p, t.accent, 255, px(2) as f32);
            let floor = (b.b + px(8)) as f32;
            p.extend([P(b.r as f32, floor), P(b.l as f32, floor)]);
            g.area(&p, t.accent, 36);
        }
        for (x, y, v, h) in marks {
            let l = |t: i32, h: i32| RECT { l: x, t, r: x + px(60), b: t + px(h) };
            text(dc, &v, l(y - px(21), 18), a.small, t.ink, LEFT);
            text(dc, &h, l(b.b + px(10), 18), a.small, t.dim, LEFT);
        }
    }
    let wide = 304 / w.days.len().max(1) as i32;
    for (i, d) in w.days.iter().enumerate() {
        let x = 16 + i as i32 * wide;
        text(dc, &dates::text(dates::number(d.y, d.m, d.d), 0, "ddd"), sub(r, x, 202, wide, 20), a.small, t.dim, CENTER);
        { let g = Gfx::on(dc); let b = sub(r, x + wide / 2 - 15, 222, 30, 30); sky(&g, b.l, b.t, px(30), d.code, true); }
        text(dc, &deg(d.hi), sub(r, x, 254, wide / 2 - 1, 20), a.small, t.ink, RIGHT);
        text(dc, &deg(d.lo), sub(r, x + wide / 2 + 3, 254, wide / 2, 20), a.small, t.dim, LEFT);
    }
    let from = if a.note.is_empty() { format!("Open-Meteo.com, {}", dates::clock(&a.updated)) } else { format!("{} Showing {}", a.note, dates::clock(&a.updated)) };
    text(dc, &from, sub(r, 16, 288, 304, 22), a.small, t.dim, LEFT);
}

fn pc(dc: H, r: RECT) {
    let a = app();
    let t = a.theme;
    for (i, (name, value, part)) in a.pc.rows.iter().enumerate() {
        let y = 44 + i as i32 * 31;
        text(dc, name, sub(r, 16, y, 200, 20), a.small, t.dim, LEFT);
        text(dc, value, sub(r, 120, y, 200, 20), a.small, t.ink, RIGHT);
        let b = sub(r, 16, y + 22, 304, 4);
        let g = Gfx::on(dc);
        g.round(b, px(2) as f32, t.line, 255);
        let w = ((b.r - b.l) as f32 * part.clamp(0.0, 1.0)) as i32;
        if w >= px(3) { g.round(RECT { r: b.l + w, ..b }, px(2) as f32, t.accent, 255); }
    }
}

/// CPU, memory, the Windows drive and the battery.
#[derive(Default)] pub struct Pc { pub rows: Vec<(String, String, f32)>, last: (i64, i64) }
impl Pc {
    pub fn measure(&mut self) {
        unsafe {
            let (mut idle, mut kernel, mut user) = (0, 0, 0);
            GetSystemTimes(&mut idle, &mut kernel, &mut user);
            let all = kernel + user; // kernel time includes idle time
            let (di, da) = (idle - self.last.0, all - self.last.1);
            let cpu = if self.last.1 == 0 || da <= 0 { 0.0 } else { (1.0 - di as f32 / da as f32).clamp(0.0, 1.0) };
            self.last = (idle, all);
            let mut m = MEMORYSTATUSEX { len: 64, ..Default::default() };
            GlobalMemoryStatusEx(&mut m);
            let (mut free, mut total) = (0, 0);
            GetDiskFreeSpaceExW(std::ptr::null(), &mut free, &mut total, std::ptr::null_mut());
            let drive = std::env::var("SystemDrive").unwrap_or("C:".into());
            GetDiskFreeSpaceExW(wide(&format!("{drive}\\")).as_ptr(), &mut free, &mut total, std::ptr::null_mut());
            let mut b = POWER::default();
            GetSystemPowerStatus(&mut b);
            self.rows = vec![
                ("CPU".into(), format!("{:.0}%", cpu * 100.0), cpu),
                ("Memory".into(), format!("{} of {}", size((m.total - m.avail) as f64), size(m.total as f64)), (m.total - m.avail) as f32 / m.total.max(1) as f32),
                (format!("Drive {drive}"), format!("{} free", size(free as f64)), 1.0 - free as f32 / total.max(1) as f32),
            ];
            if b.flag & 128 == 0 && b.percent <= 100 { self.rows.push(("Battery".into(), format!("{}%{}", b.percent, if b.plugged == 1 { ", plugged in" } else { "" }), b.percent as f32 / 100.0)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn widgets_never_overlap() {
        assert_eq!(flow(&[0, 1, 2, 3, 4], 2).1, 60 + 320 + 12 + 364 + 16);
        for order in [vec![], vec![4], vec![5, 0, 1, 2, 3, 4], vec![0, 1, 2, 3, 4], vec![4, 3, 2, 1, 0], vec![3, 0, 4]] { for columns in 1..4 {
            let (at, h) = flow(&order, columns);
            assert_eq!(at.len(), order.len());
            for (i, a) in at.iter().enumerate() { assert!(a.1.b + EDGE <= h); for b in &at[..i] { assert!(a.1.l >= b.1.r || b.1.l >= a.1.r || a.1.t >= b.1.b || b.1.t >= a.1.b); } }
        } }
    }
}
