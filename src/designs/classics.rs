use crate::{gdip::*, kit::*};
use std::f64::consts::PI;

const LIGHT: &str = "Segoe UI Light"; const SEMI: &str = "Segoe UI Semibold"; const NORMAL: &str = "Segoe UI";

/// The natural size of the first fifteen depends on what they show.
pub fn size(design: usize, w: &Wear) -> (i32, i32) {
    let (s, date) = (w.seconds, w.date);
    match design {
        0 => (250, if date { 124 } else { 96 }), 1 => (260, if date { 116 } else { 90 }), 4 => (if s { 304 } else { 200 }, 110), 5 => (250, 150), 7 => (250, if s { 124 } else { 92 }),
        8 => (if s { 220 } else { 152 }, 138), 9 => (262, if s { 117 } else { 99 }), 10 => (if s || !w.h24 { 284 } else { 236 }, 112), 11 => (196, 196),
        13 => (if date { 280 } else if !w.h24 { 172 } else if s { 148 } else { 120 }, 56), 14 => (240, 136), _ => (200, 200),
    }
}

fn on_dial(degrees: f64, r: f32) -> P { let a = degrees * PI / 180.0; P(100.0 + r * a.sin() as f32, 100.0 - r * a.cos() as f32) }
fn radial(d: &D, c: Color, w: f32, degrees: f64, from: f32, to: f32) { let (a, b) = (on_dial(degrees, from), on_dial(degrees, to)); d.Line(c, w, ROUND, a.0, a.1, b.0, b.1); }
fn ring(d: &D, c: Color, r: f32, part: f64) { d.OL(d.ink.with(36), 7.0, 100.0, 100.0, r); d.Arc(c, 7.0, 100.0, 100.0, r, -90.0, (360.0 * part) as f32); }
fn planet(d: &D, c: Color, orbit: f32, size: f32, turn: f64) { d.OL(d.ink.with(50), 1.2, 100.0, 100.0, orbit); let at = on_dial(turn * 360.0, orbit); d.Disc(c, at.0, at.1, size); }
fn bar(d: &D, s: V, c: Color, y: f32, part: f64) {
    d.Live(s, SEMI, 22.0, d.ink, 20.0, y + 8.0, 0.0, false);
    d.RoundRect(d.ink.with(40), 62.0, y - 4.0, 168.0 + d.ex, 8.0, 4.0);
    let w = ((168.0 + d.ex) as f64 * part) as f32;
    if w >= 8.0 { d.RoundRect(c, 62.0, y - 4.0, w, 8.0, 4.0); } else if w > 0.0 { d.Disc(c, 66.0, y, 4.0); }
}
/// Liquid inside the face. `turns` is a whole number per minute so the wave has no seam.
fn liquid(d: &D, c: Color, level: f64, turns: f64, shift: f64) {
    let (r, half, tall) = (d.W.min(d.H) / 2.0 - 1.0, d.W / 2.0 - 1.0, d.H / 2.0 - 1.0);
    let (mut top, mut bottom, mut x) = (vec![], vec![], -half);
    loop {
        let over = (x.abs() - (half - r)).max(0.0) as f64; // how far into the round end
        let edge = (tall - r) as f64 + ((r * r) as f64 - over * over).max(0.0).sqrt();
        let y = tall as f64 - (2.0 * tall) as f64 * level + 5.0 * (x as f64 * 0.045 + shift + d.sec() * turns * PI / 30.0).sin();
        top.push(P(100.0 + x, 100.0 + (-edge).max(edge.min(y)) as f32));
        bottom.push(P(100.0 + x, 100.0 + edge as f32));
        if x >= half { break; }
        x = half.min(x + 3.0);
    }
    top.extend(bottom.into_iter().rev());
    d.g.fill_polygon(&Brush::new(c), &top);
}
/// The sun's path: an arch from left to right, up to the given part of the day.
fn on_arch(d: &D, part: f64) -> P { let a = PI * (1.0 + part); P(d.W / 2.0 + (82.0 + d.ex / 2.0) * a.cos() as f32, 104.0 + d.ey + (82.0 + d.ey) * a.sin() as f32) }
fn arch(d: &D, c: Color, part: f64) {
    let n = (part * 60.0) as i32 + 2;
    d.g.draw_lines(&Pen::soft(c, 6.0), &(0..n).map(|i| on_arch(d, part * i as f64 / (n - 1) as f64)).collect::<Vec<_>>());
}
fn sub_line(d: &D) -> String { format!("{}  {}", d.sdate, d.half).trim().to_string() }

pub static FACES: [Face; 15] = [
    F("Glass", 0, 0, -1, -1, -1, |d| {
        let mid = d.ey / 2.0; // moves one line of content to the middle of a taller clock
        d.Card(18.0);
        d.Live(&d.time, LIGHT, 66.0, d.ink, 20.0, 72.0 + mid, 0.0, false);
        d.Text(&d.half, SEMI, 15.0, d.dim, d.W - 20.0, 42.0 + mid, 1.0);
        d.Live(d.ss(), NORMAL, 24.0, d.accent, d.W - 20.0, 72.0 + mid, 1.0, false);
        d.Text(&d.date, NORMAL, 15.0, d.dim, 22.0, 103.0 + mid, 0.0);
    }, -1, 2),
    F("Minimal", 0, 0, -1, -1, -1, |d| {
        let (mid, gaps) = (d.ey / 2.0, (len(&d.time.n) - 1) as f32);
        let spread = d.ex.min(24.0 * gaps); // wider than that falls apart
        let end = 224.0 + (d.ex + spread) / 2.0;
        d.track.set(spread / gaps);
        d.Live(&d.time, SEMI, 76.0, d.ink, d.W / 2.0, 72.0 + mid, 0.5, true);
        d.track.set(0.0);
        d.ShadowText(&d.half, SEMI, 15.0, d.ink, end, 40.0 + mid, 0.0);
        d.Live(d.ss(), NORMAL, 24.0, d.ink, end, 72.0 + mid, 0.0, true);
        d.ShadowText(&d.date, NORMAL, 16.0, d.ink, d.W / 2.0, 100.0 + mid, 0.5);
    }, -1, 2),
    F("Analog", 0, 0, -1, -1, -1, |d| {
        d.RoundPanel();
        for i in 0..12 { let big = i % 3 == 0; radial(d, if big { d.ink } else { d.dim }, if big { 3.0 } else { 1.5 }, i as f64 * 30.0, if big { 80.0 } else { 85.0 }, 90.0); }
        d.Text(&d.dd, SEMI, 15.0, d.dim, 100.0, 152.0, 0.5);
        radial(d, d.ink, 6.0, d.hour * 30.0, 0.0, 48.0);
        radial(d, d.ink, 4.0, d.min * 6.0, 0.0, 74.0);
        if d.seconds { radial(d, d.accent, 1.8, d.sec() * 6.0, -16.0, 82.0); }
        d.Disc(if d.seconds { d.accent } else { d.ink }, 100.0, 100.0, 5.0);
    }, -1, 0),
    F("Rings", 0, 0, -1, -1, -1, |d| {
        d.RoundPanel();
        if d.seconds { ring(d, d.accent, 91.0, d.sec() / 60.0); }
        ring(d, d.ink, 80.0, d.min / 60.0);
        ring(d, d.dim, 69.0, d.hour % 12.0 / 12.0);
        d.Live(&d.time, SEMI, 34.0, d.ink, 100.0, 108.0, 0.5, false);
        d.Text(&sub_line(d), NORMAL, 13.0, d.dim, 100.0, 129.0, 0.5);
    }, -1, 1),
    F("Flip", 0, 0, -1, -1, -1, |d| {
        let (mid, n) = (d.ey / 2.0, if d.seconds { 3 } else { 2 });
        let wide = 96.0 + d.ex / n as f32;
        for i in 0..n {
            let x = i as f32 * (wide + 8.0);
            d.RoundRect(d.tile, x, 0.0, wide, d.H, 12.0);
            d.Live(match i { 0 => d.hh.clone(), 1 => d.mm.clone(), _ => d.ss() }, SEMI, 72.0, if i == 2 { d.accent } else { d.ink }, x + wide / 2.0, 81.0 + mid, 0.5, false);
            if i == 0 { d.Text(&d.half, SEMI, 11.0, d.dim, x + 9.0, d.H - 8.0, 0.0); }
        }
        d.g.replacing(true);
        d.g.fill_rect(&Brush::new(Color(0x0200_0000)), 0.0, d.H / 2.0 - 1.0, d.W, 2.0);
        d.g.replacing(false);
    }, -1, 5),
    F("Words", 0, 0, -1, -1, -1, |d| {
        let was = d.now.AddSeconds(-1);
        let before = InWords(was.Hour(), was.Minute());
        d.track.set(24f32.min(d.ex / 10.0)); // the longest word, twenty-five, has ten gaps
        for (i, line) in InWords(d.now.Hour(), d.now.Minute()).into_iter().enumerate() {
            d.Live(V::new(line, before.get(i).copied().unwrap_or("")), if i == 1 { LIGHT } else { SEMI }, 44.0, d.ink, 4.0, 42.0 + d.ey / 6.0 + i as f32 * (46.0 + d.ey / 3.0), 0.0, true);
        }
    }, -1, 11),
    F("Orbit", 0, 0, -1, -1, -1, |d| {
        d.RoundPanel();
        if d.seconds { planet(d, d.accent, 88.0, 5.0, d.sec() / 60.0); }
        planet(d, d.ink, 71.0, 7.0, d.min / 60.0);
        planet(d, d.dim, 53.0, 9.0, d.hour / 12.0);
        d.Live(&d.time, SEMI, 27.0, d.ink, 100.0, 106.0, 0.5, false);
        d.Text(if d.half.is_empty() { &d.sdate } else { &d.half }, NORMAL, 11.5, d.dim, 100.0, 123.0, 0.5);
    }, -1, 1),
    F("Bars", 0, 0, -1, -1, -1, |d| {
        d.Card(18.0);
        let apart = d.ey / if d.seconds { 3.0 } else { 2.0 };
        bar(d, d.hh.clone(), d.ink, 30.0 + apart / 2.0, if d.h24 { d.hour / 24.0 } else { d.hour % 12.0 / 12.0 });
        d.Text(&d.half, SEMI, 11.0, d.dim, d.W - 20.0, 21.0 + apart / 2.0, 1.0);
        bar(d, d.mm.clone(), d.dim, 62.0 + apart * 1.5, d.min / 60.0);
        if d.seconds { bar(d, d.ss(), d.accent, 94.0 + apart * 2.5, d.sec() / 60.0); }
    }, -1, 2),
    F("Binary", 0, 0, -1, -1, -1, |d| {
        d.Card(18.0);
        let figures = d.digits.clone() + d.ss();
        let n = len(&figures.n);
        for i in 0..n {
            let x = (28 + i * 28 + i / 2 * 12) as f32 + d.ex * (i as f32 + 0.5) / n as f32;
            let bit = |s: &str, row: i32| digit(char_at(s, i)) >> (3 - row) & 1 == 1;
            for row in 0..4 { d.Disc(d.Lamp(if i > 3 { d.accent } else { d.ink }, 34, bit(&figures.n, row), bit(&figures.o, row)), x, 24.0 + d.ey / 10.0 + row as f32 * (25.0 + d.ey / 5.0), 9.0); }
            d.Text(sub(&figures.n, i, 1), NORMAL, 13.0, d.dim, x, d.H - 12.0, 0.5);
        }
    }, -1, 0),
    F("Dot matrix", 0, 0, -1, -1, -1, |d| {
        d.Card(12.0);
        let (dx, dy) = (13f32.min(9.0 + d.ex / 24.0), 13f32.min(9.0 + d.ey / 8.0)); // dots move apart, but not so far that digits fall apart
        d.g.shift((d.ex - (dx - 9.0) * 24.0) / 2.0, (d.ey - (dy - 9.0) * 8.0) / 2.0);
        let shown = V::new(format!("{:>2}", d.hh.n), format!("{:>2}", d.hh.o)) + &d.mm;
        for i in 0..4 { for row in 0..7 { for col in 0..5 {
            d.Disc(d.Lamp(d.ink, 26, dot(char_at(&shown.n, i), row, col), dot(char_at(&shown.o, i), row, col)), 22.5 + (i * 6 + i / 2 * 2 + col as i32) as f32 * dx, 22.5 + row as f32 * dy, 3.7);
        } } }
        for row in [2.0, 4.0] { d.Disc(d.ink, 22.5 + 12.0 * dx, 22.5 + row * dy, 3.7); }
        if d.seconds { let (now, was) = (d.sn(), d.now.AddSeconds(-1).Second()); for i in 0..25 { d.Disc(d.Lamp(d.accent, 26, i < now * 25 / 59, i < was * 25 / 59), 22.5 + i as f32 * dx, 26.0 + 8.0 * dy, 2.6); } }
    }, -1, 0),
    F("Segment", 0, 0, -1, -1, -1, |d| {
        d.Card(12.0);
        let led = V::new(format!("{:>2}", d.hh.n), format!("{:>2}", d.hh.o)) + &d.mm + d.ss();
        let (at, wider) = ([22.0, 70.0, 132.0, 180.0], d.ex / 4.0);
        for i in 0..len(&led.n) {
            let (now, old) = (char_at(&led.n, i), char_at(&led.o, i));
            if i < 4 { d.SevenSegment(now, old, at[i as usize] + i as f32 * wider, 24.0, 1.0, d.ink, wider, d.ey / 2.0, 20, TRIANGLE, 7.0); }
            else { d.SevenSegment(now, old, 230.0 + d.ex + (i - 4) as f32 * 21.0, 60.0 + d.ey, 0.42, d.accent, 0.0, 0.0, 20, TRIANGLE, 7.0); }
        }
        d.Disc(d.ink, 118.0 + 2.0 * wider, 42.0 + d.ey / 4.0, 3.6);
        d.Disc(d.ink, 118.0 + 2.0 * wider, 70.0 + d.ey * 3.0 / 4.0, 3.6);
        d.Text(&d.half, SEMI, 13.0, d.dim, 230.0 + d.ex, 34.0, 0.0);
    }, -1, 0),
    F("Stack", 0, 0, -1, -1, -1, |d| {
        d.Card(20.0);
        d.g.shift(d.ex / 2.0, d.ey / 2.0);
        d.Live(&d.hh, SEMI, 98.0, d.ink, 130.0, 90.0, 1.0, false);
        d.Live(&d.mm, SEMI, 98.0, d.accent, 130.0, 174.0, 1.0, false);
        d.Text(&d.half, SEMI, 14.0, d.dim, 144.0, 33.0, 0.0);
        d.Live(d.ss(), NORMAL, 22.0, d.ink, 144.0, 90.0, 0.0, false);
        d.Text(&d.ddd, NORMAL, 14.0, d.dim, 144.0, 154.0, 0.0);
        d.Text(&d.dd, SEMI, 18.0, d.ink, 144.0, 174.0, 0.0);
    }, -1, 6),
    F("Wave", 0, 0, -1, -1, -1, |d| {
        d.RoundPanel();
        liquid(d, d.accent.with(45), d.min / 60.0, 12.0, 2.0);
        liquid(d, d.accent.with(70), d.min / 60.0, -9.0, 0.0);
        d.Live(&d.time, SEMI, 48.0, d.ink, 100.0, 112.0, 0.5, true);
        d.ShadowText(&sub_line(d), NORMAL, 14.0, d.ink, 100.0, 138.0, 0.5);
    }, -1, 9),
    F("Pill", 0, 0, -1, -1, -1, |d| {
        d.Card(d.W.min(d.H) / 2.0);
        d.g.shift(0.0, d.ey / 2.0);
        d.Live(&d.time, SEMI, 28.0, d.ink, 24.0, 38.0, 0.0, false);
        d.Live(d.ss(), NORMAL, 17.0, d.accent, 104.0, 38.0, 0.0, false);
        d.Text(&d.half, SEMI, 11.0, d.dim, 130.0, 38.0, 0.0);
        if d.showDate { d.Text(&format!("{}, {}", d.ddd, d.mdate), NORMAL, 14.0, d.dim, d.W - 22.0, 37.0, 1.0); }
    }, -1, 2),
    F("Sun arc", 0, 0, -1, -1, -1, |d| {
        d.Card(18.0);
        arch(d, d.ink.with(44), 1.0);
        arch(d, d.accent, d.hour / 24.0);
        let (sun, low) = (on_arch(d, d.hour / 24.0), d.ey * 0.8);
        d.Disc(d.accent, sun.0, sun.1, 9.0);
        d.Live(&d.time, SEMI, 40.0, d.ink, d.W / 2.0, 98.0 + low, 0.5, false);
        d.Live(d.ss(), NORMAL, 15.0, d.accent, d.W / 2.0, 58.0 + low, 0.5, false);
        d.Text(&sub_line(d), NORMAL, 13.0, d.dim, d.W / 2.0, d.H - 15.0, 0.5);
    }, -1, 1),
];
