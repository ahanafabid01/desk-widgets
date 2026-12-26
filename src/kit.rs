// The toolbox the clock designs in src/designs are drawn with: colours, text, animation, shapes, lettering and dials.
// Coordinates are in the design's own units. Names are short because a design is mostly calls to these.
#![allow(non_snake_case, non_upper_case_globals, clippy::too_many_arguments)]
use crate::{dates, designs, gdip::*, win::*};
use std::{cell::{Cell, RefCell}, collections::HashMap, ops::Add, rc::Rc};

pub const EFFECTS: [&str; 14] = ["None", "Fade", "Slide", "Drop", "Zoom", "Flip", "Roll", "Spin", "Swing", "Bounce", "Wipe", "Ghost", "Glitch", "Type"];
pub const OWN: i32 = 99; // the effect the design was made with
pub const SPAN: i64 = 350; // ms an effect lasts after each change
pub const FONTS: [&str; 9] = ["Original", "Bahnschrift", "Consolas", "Georgia", "Impact", "Trebuchet MS", "Comic Sans MS", "Segoe Print", "Ink Free"];
const FONT_SCALE: [f32; 9] = [1.0, 0.95, 0.85, 0.88, 0.95, 0.95, 0.85, 0.75, 0.8]; // keeps each inside the layout
pub const BACK_ALPHA: [i32; 6] = [-1, 255, 191, 128, 64, 0];

/// A set of colours that can be put on any design: text, accent, background, and how solid the background is.
pub struct Look { pub name: &'static str, pub text: i32, pub accent: i32, pub back: i32, pub strength: usize }
const fn look(name: &'static str, text: i32, accent: i32, back: i32, strength: usize) -> Look { Look { name, text, accent, back, strength } }
pub static LOOKS: [Look; 27] = [
    look("Original", -1, -1, -1, 0), // the colours a design was made with
    look("Dark", 0xFFFFFF, 0x7AB8FF, 0x121418, 1), look("Light", 0x181A1E, 0x1668B8, 0xF8F8F6, 1), look("Midnight", 0xFFFFFF, 0x5AA9FF, 0x0F1B2D, 2),
    look("Paper", 0x2B2622, 0xB5432A, 0xF4EFE4, 1), look("Ember", 0xFFE3C2, 0xFF6B35, 0x2A1712, 1), look("Forest", 0xE6F0DC, 0x8BC34A, 0x17291C, 2),
    look("Terminal", 0x7CFF8A, 0xC8FFCE, 0x07120A, 1), look("Amber", 0xFFB52E, 0xFFE0A3, 0x1A1003, 1), look("Slate", 0xE8EDF2, 0x9FB4C7, 0x2C3640, 2),
    look("Rose", 0xFFF0F3, 0xFF7A9C, 0x4A1D2C, 2), look("Linen", 0x3A3A38, 0x5F7340, 0xEDE8DD, 1), look("Arctic", 0x123047, 0x1777B5, 0xE6F3FA, 2),
    look("Blueprint", 0xDCEBFF, 0xFFD54A, 0x163E73, 1), look("Newsprint", 0x111111, 0xC62828, 0xF2F0EA, 1), look("Carbon", 0xF2F2F2, 0xFF4B4B, 0x141414, 1),
    look("Mint", 0x0F3D33, 0x0C7F61, 0xDDF5EC, 1), look("Desert", 0x4A2C17, 0x94480A, 0xF0D9B5, 1), look("Ocean", 0xDFF9FF, 0x29C7D6, 0x08313F, 2),
    look("Plum", 0xF7E9FF, 0xE0A1FF, 0x34183F, 1), look("Gold", 0xF3D27A, 0xFFF1C4, 0x1C1810, 1), look("Chalk", 0xF5F5F0, 0xFFD180, 0x2F4A3E, 1),
    look("Sketch", 0x2E2E2E, 0x3366CC, 0xFFFFFF, 1), look("Notebook", 0x1D2B53, 0xD7263D, 0xFFFBEA, 1), look("Ghost", 0xFFFFFF, 0xFFFFFF, 0x000000, 5),
    look("Ink", 0x101010, 0x101010, 0xFFFFFF, 5), look("Frost", 0xFFFFFF, 0xBFE3FF, 0xFFFFFF, 4),
];

/// One design. Colours of -1 follow the theme and Windows.
pub struct Face { pub name: &'static str, pub w: i32, pub h: i32, pub ink: i32, pub accent: i32, pub back: i32, pub alpha: i32, pub effect: i32, pub draw: fn(&D) }
pub const fn F(name: &'static str, w: i32, h: i32, ink: i32, accent: i32, back: i32, draw: fn(&D), alpha: i32, effect: i32) -> Face { Face { name, w, h, ink, accent, back, alpha, effect, draw } }

/// How a clock looks. Scales are thousandths, colours -1 for the design's own.
#[derive(Clone, PartialEq, Debug)]
pub struct Wear {
    pub style: usize, pub scale: i32, pub scale_y: i32, pub theme: i32, pub background: usize, pub effect: i32, pub smooth: bool, pub motion: bool, pub font: usize,
    pub text: i32, pub accent: i32, pub back: i32, pub date: bool, pub seconds: bool, pub h24: bool,
}

// ---- the time, as designs see it

/// Milliseconds of local time since 1970.
#[derive(Clone, Copy, PartialEq)] pub struct Time(pub i64);
impl Time {
    pub fn now() -> Time { let t = dates::now(); Time::of(t.y as i32, t.m as i32, t.d as i32, t.h as i32, t.min as i32, t.s as i32, t.ms as i32) }
    pub fn of(y: i32, m: i32, d: i32, h: i32, min: i32, s: i32, ms: i32) -> Time { Time(((dates::number(y, m as u32, d as u32) * 24 + h as i64) * 60 + min as i64) * 60_000 + s as i64 * 1000 + ms as i64) }
    fn date(self) -> (i32, u32, u32) { dates::date(self.0.div_euclid(86_400_000)) }
    pub fn Year(self) -> i32 { self.date().0 }
    pub fn Day(self) -> i32 { self.date().2 as i32 }
    pub fn DayOfYear(self) -> i32 { (self.0.div_euclid(86_400_000) - dates::number(self.Year(), 1, 1)) as i32 + 1 }
    /// 0 is Sunday.
    pub fn DayOfWeek(self) -> i32 { (self.0.div_euclid(86_400_000) + 4).rem_euclid(7) as i32 }
    pub fn Hour(self) -> i32 { (self.0.div_euclid(3_600_000)).rem_euclid(24) as i32 }
    pub fn Minute(self) -> i32 { (self.0.div_euclid(60_000)).rem_euclid(60) as i32 }
    pub fn Second(self) -> i32 { (self.0.div_euclid(1000)).rem_euclid(60) as i32 }
    pub fn Millisecond(self) -> i32 { self.0.rem_euclid(1000) as i32 }
    pub fn AddSeconds(self, s: i32) -> Time { Time(self.0 + s as i64 * 1000) }
    pub fn hours_since(self, t: Time) -> f64 { (self.0 - t.0) as f64 / 3_600_000.0 }
    pub fn ToUniversalTime(self) -> Time {
        let (y, m, d) = self.date();
        let l = SYSTEMTIME { y: y as u16, m: m as u16, dow: 0, d: d as u16, h: self.Hour() as u16, min: self.Minute() as u16, s: self.Second() as u16, ms: self.Millisecond() as u16 };
        let mut u = l;
        unsafe { TzSpecificLocalTimeToSystemTime(std::ptr::null_mut(), &l, &mut u); }
        Time::of(u.y as i32, u.m as i32, u.d as i32, u.h as i32, u.min as i32, u.s as i32, u.ms as i32)
    }
    pub fn text(self, picture: &str) -> String { dates::text(self.0.div_euclid(86_400_000), 0, picture) }
}
pub fn two(n: i32) -> String { format!("{n:02}") }
pub fn leap(y: i32) -> bool { dates::number(y, 3, 1) - dates::number(y, 2, 1) == 29 }

/// A value and what it was one second ago, so text can animate between the two.
#[derive(Clone, Default)] pub struct V { pub n: String, pub o: String }
impl V {
    pub fn new(now: impl Into<String>, old: impl Into<String>) -> V { V { n: now.into(), o: old.into() } }
    /// One letter.
    pub fn at(&self, i: i32) -> V { if i < len(&self.n) { V::new(sub(&self.n, i, 1), if i < len(&self.o) { sub(&self.o, i, 1) } else { "" }) } else { V::default() } }
}
impl From<&str> for V { fn from(s: &str) -> V { V::new(s, s) } }
impl From<String> for V { fn from(s: String) -> V { V { o: s.clone(), n: s } } }
impl From<&String> for V { fn from(s: &String) -> V { V::new(s.as_str(), s.as_str()) } }
impl From<&V> for V { fn from(v: &V) -> V { v.clone() } }
impl<T: Into<V>> Add<T> for V { type Output = V; fn add(mut self, b: T) -> V { let b = b.into(); self.n += &b.n; self.o += &b.o; self } }

pub fn len(s: &str) -> i32 { if s.is_ascii() { s.len() as i32 } else { s.chars().count() as i32 } }
pub fn sub(s: &str, i: i32, n: i32) -> &str {
    if s.is_ascii() { return &s[i as usize..(i + n) as usize]; }
    let at = |k: i32| s.char_indices().nth(k as usize).map_or(s.len(), |c| c.0);
    &s[at(i)..at(i + n)]
}
pub fn char_at(s: &str, i: i32) -> char { s.chars().nth(i as usize).unwrap_or(' ') }
pub fn index_of(s: &str, c: char) -> i32 { s.chars().position(|k| k == c).map_or(-1, |i| i as i32) }
/// What a character of a string is worth as a digit.
pub fn digit(c: char) -> i32 { c as i32 - '0' as i32 }

const HOURS: [&str; 12] = ["twelve", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven"];
const MINUTES: [&str; 7] = ["", "five", "ten", "quarter", "twenty", "twenty-five", "half"];
pub fn InWords(hour: i32, minute: i32) -> Vec<&'static str> {
    let step = (minute + 2) / 5; // 0 to 12, the nearest five minutes
    let h = HOURS[((hour + (step > 6) as i32) % 12) as usize];
    if step % 12 == 0 { vec![h, "o'clock"] } else if step <= 6 { vec![MINUTES[step as usize], "past", h] } else { vec![MINUTES[12 - step as usize], "to", h] }
}

// ---- colour

pub const White: Color = Color::WHITE;
pub const fn C(rgb: i32, a: i32) -> Color { Color((a as u32) << 24 | rgb as u32 & 0xFF_FFFF) }
pub fn A(c: Color, a: i32) -> Color { c.with(a * c.a() / 255) }
pub fn Faded(c: Color, by: f32) -> Color { c.with((c.a() as f32 * by) as i32) }
pub fn Mix(a: Color, b: Color, t: f64) -> Color { let m = |x: i32, y: i32| (x as f64 + (y - x) as f64 * t) as i32; Color::new(m(a.a(), b.a()), m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b())) }
pub fn Hue(degrees: f64, s: f64, v: f64) -> Color {
    let f = |n: f64| { let k = (n + degrees / 60.0 + 600.0) % 6.0; (255.0 * (v - v * s * k.min(4.0 - k).min(1.0).max(0.0))) as i32 };
    Color::new(255, f(5.0), f(3.0), f(1.0))
}
pub fn Same(c: Color, like: Color) -> Color { Faded(c, like.a() as f32 / 255.0) }
/// The accent colour of Windows, mixed towards the text colour so it stays readable.
fn windows_accent(towards: Color, kept: &Cell<Option<u32>>) -> Color {
    let abgr = kept.get().unwrap_or_else(|| Key::open(HKCU, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent", false).and_then(|k| k.number("AccentColorMenu")).unwrap_or(0xD47800));
    kept.set(Some(abgr));
    let mix = |s: u32, b: i32| ((abgr >> s & 255) as i32 * 65 + b * 35) / 100;
    Color::new(255, mix(0, towards.r()), mix(8, towards.g()), mix(16, towards.b()))
}

// ---- numbers

/// Always the same "random" number.
pub fn Rnd(i: i32) -> f32 { let v = (i as f64 * 127.1 + 11.7).sin() * 43758.5453; (v - v.floor()) as f32 }
fn six(v: f64) -> f32 { ((v * 1e6).round_ties_even() / 1e6) as f32 } // rounded: GDI+ refuses a gradient a hair off vertical
pub fn Sin(degrees: f64) -> f32 { six((degrees * std::f64::consts::PI / 180.0).sin()) }
pub fn Cos(degrees: f64) -> f32 { six((degrees * std::f64::consts::PI / 180.0).cos()) }
pub fn Points(xy: &[f32]) -> Vec<P> { xy.chunks_exact(2).map(|p| P(p[0], p[1])).collect() }
pub fn Ngon(x: f32, y: f32, r: f32, n: i32, turn: f64) -> Vec<f32> { (0..n).flat_map(|i| { let a = turn + i as f64 * 360.0 / n as f64; [x + r * Sin(a), y - r * Cos(a)] }).collect() }
pub fn PxW(chars: i32, cell: f32, big: bool) -> f32 { (chars * if big { 6 } else { 4 }) as f32 * cell - cell }

/// How lettering is painted: gets the outline of the letters and their colour.
pub type How<'a> = Rc<dyn Fn(&D, &Path, Color) + 'a>;
pub fn how<'a>(f: impl Fn(&D, &Path, Color) + 'a) -> How<'a> { Rc::new(f) }

/// Fonts that have been used and Windows' accent colour, so a design does not look them up for every frame.
#[derive(Default)] pub struct Fonts(RefCell<HashMap<(String, u32, usize), Rc<Font>>>, Cell<Option<u32>>);
impl Fonts { pub fn clear(&self) { self.0.borrow_mut().clear(); self.1.set(None); } }

const DOTS5X7: [[u8; 7]; 10] = [[14, 17, 19, 21, 25, 17, 14], [4, 12, 4, 4, 4, 4, 14], [14, 17, 1, 2, 4, 8, 31], [31, 2, 4, 2, 1, 17, 14], [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14], [6, 8, 16, 30, 17, 17, 14], [31, 1, 2, 4, 8, 8, 8], [14, 17, 17, 14, 17, 17, 14], [14, 17, 17, 15, 1, 2, 12]];
const DOTS3X5: [i32; 10] = [0x7B6F, 0x2C97, 0x73E7, 0x73CF, 0x5BC9, 0x79CF, 0x79EF, 0x7249, 0x7BEF, 0x7BCF];
pub fn dot(c: char, row: usize, col: usize) -> bool { c != ' ' && DOTS5X7[digit(c) as usize][row] >> (4 - col) & 1 == 1 }
const SEGMENTS: [i32; 10] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F]; // bits: top, then clockwise, then middle
/// Digits made of single lines, for tubes, chalk, rope and the like. Box 1 wide, 2 high; o closed curve, ~ curve, - straight.
const STROKES: [&[(char, &[f32])]; 10] = [&[('o', &[0.5, 0.0, 0.95, 0.45, 1.0, 1.0, 0.95, 1.55, 0.5, 2.0, 0.05, 1.55, 0.0, 1.0, 0.05, 0.45])], &[('-', &[0.15, 0.4, 0.6, 0.0, 0.6, 2.0])],
    &[('~', &[0.0, 0.55, 0.5, 0.0, 1.0, 0.55, 0.7, 1.15, 0.0, 2.0]), ('-', &[0.0, 2.0, 1.0, 2.0])], &[('~', &[0.05, 0.3, 0.5, 0.0, 0.92, 0.45, 0.4, 0.92]), ('~', &[0.4, 0.92, 1.0, 1.45, 0.5, 2.0, 0.0, 1.7])],
    &[('-', &[0.75, 2.0, 0.75, 0.0, 0.0, 1.4, 1.0, 1.4])], &[('-', &[0.92, 0.0, 0.15, 0.0, 0.08, 0.9]), ('~', &[0.08, 0.9, 0.55, 0.72, 1.0, 1.35, 0.5, 2.0, 0.0, 1.72])],
    &[('~', &[0.85, 0.02, 0.25, 0.6, 0.0, 1.4, 0.5, 2.0, 1.0, 1.4, 0.5, 0.9, 0.04, 1.25])], &[('-', &[0.0, 0.0, 1.0, 0.0, 0.35, 2.0])],
    &[('o', &[0.5, 0.0, 0.9, 0.47, 0.5, 0.94, 0.1, 0.47]), ('o', &[0.5, 0.94, 1.0, 1.47, 0.5, 2.0, 0.0, 1.47])], &[('~', &[0.96, 0.75, 0.5, 1.1, 0.0, 0.6, 0.5, 0.0, 1.0, 0.6, 0.75, 1.4, 0.15, 1.98])]];

pub const Arabic: &str = "12 1 2 3 4 5 6 7 8 9 10 11"; pub const Roman: &str = "XII I II III IIII V VI VII VIII IX X XI";

/// One drawing of one design: the canvas, the colours and the time.
pub struct D<'c> {
    pub g: &'c Canvas, fonts: &'c Fonts, origin: Matrix, font: usize,
    pub ink: Color, pub dim: Color, pub card: Color, pub tile: Color, pub accent: Color,
    effect: i32, pub phase: f32, pub ease: f32,
    /// A clock dragged wider or taller than its natural shape keeps its contents in proportion and spreads them over the extra room:
    /// ex wide, ey high. W and H are the whole canvas.
    pub ex: f32, pub ey: f32, pub W: f32, pub H: f32,
    pub track: Cell<f32>, pub ox: Cell<f32>, pub oy: Cell<f32>, textTop: Cell<f32>, textSize: Cell<f32>, ticks: Cell<bool>, flows: Cell<bool>,
    pub now: Time, pub seconds: bool, pub h24: bool, pub showDate: bool,
    pub hh: V, pub mm: V, pub time: V, pub digits: V, pub secondsText: V,
    pub half: String, pub day: String, pub ddd: String, pub dd: String, pub mmm: String, pub date: String, pub sdate: String, pub mdate: String, pub info: String,
    secondsNow: f64, pub min: f64, pub hour: f64,
}

pub fn effect_of(w: &Wear) -> i32 { if w.effect == OWN { designs::effect(w.style) } else { w.effect } }

/// The size of a clock on a screen of this many dots per inch.
pub fn pixels(w: &Wear, dpi: f64) -> (i32, i32) {
    let (x, y) = designs::size(w.style, w);
    let of = |n: i32, scale: i32| ((n * scale) as f64 * (dpi / 96_000.0)).ceil() as i32;
    (of(x, w.scale), of(y, w.scale_y))
}

/// Draws a clock on a canvas that starts at 0, 0. Tells whether the design showed seconds, and whether they glided.
pub fn paint(g: &Canvas, fonts: &Fonts, w: &Wear, dpi: f32, t: Time) -> (bool, bool) {
    let (face, size) = (designs::face(w.style), designs::size(w.style, w));
    let whole = g.save();
    g.best();
    let unit = w.scale.min(w.scale_y) as f32;
    let scale = unit * dpi / 96_000.0;
    g.scale(scale, scale);
    // Alpha 2 is invisible, but lets the mouse grab the gaps between the letters.
    g.clear(Color(0x0200_0000));
    let d = D::new(g, fonts, face, size, w, t);
    (face.draw)(&d);
    g.restore(whole);
    (d.ticks.get(), d.flows.get())
}

impl<'c> D<'c> {
    fn new(g: &'c Canvas, fonts: &'c Fonts, f: &Face, size: (i32, i32), w: &Wear, t: Time) -> D<'c> {
        let dark = w.theme == 0;
        let pick = |own: i32, made: i32, dark_: i32, light: i32| if own >= 0 { own } else if made >= 0 { made } else if dark { dark_ } else { light };
        let ink = C(pick(w.text, f.ink, 0xFFFFFF, 0x181A1E), 255);
        let strength = if BACK_ALPHA[w.background] >= 0 { BACK_ALPHA[w.background] } else { f.alpha };
        let solid = |dark_: i32, light: i32| if strength >= 0 { strength } else if dark { dark_ } else { light };
        let effect = effect_of(w);
        let phase = if effect > 0 && w.motion { (t.Millisecond() as f32 / SPAN as f32).min(1.0) } else { 1.0 };
        let ease = 1.0 - (1.0 - phase) * (1.0 - phase) * (1.0 - phase);
        let unit = w.scale.min(w.scale_y) as f32;
        let (W, H) = (size.0 as f32 * (w.scale as f32 / unit), size.1 as f32 * (w.scale_y as f32 / unit));
        let was = t.AddSeconds(-1);
        let hours = |t: Time| if w.h24 { two(t.Hour()) } else { ((t.Hour() + 11) % 12 + 1).to_string() };
        let (hh, mm) = (V::new(hours(t), hours(was)), V::new(two(t.Minute()), two(was.Minute())));
        let half = if w.h24 { "" } else if t.Hour() < 12 { "AM" } else { "PM" }.to_string();
        let day = |f: &str| if w.date { t.text(f) } else { String::new() };
        let sdate = day("ddd d");
        D {
            g, fonts, origin: g.transform(), font: w.font, ink, dim: ink.with(178),
            card: C(pick(w.back, f.back, 0x121418, 0xF8F8F6), solid(166, 191)), tile: C(pick(w.back, f.back, 0x1C1E22, 0xF6F6F3), solid(255, 255)),
            accent: if w.accent >= 0 { C(w.accent, 255) } else if f.accent >= 0 { C(f.accent, 255) } else { windows_accent(ink, &fonts.1) },
            effect, phase, ease, W, H, ex: W - size.0 as f32, ey: H - size.1 as f32,
            track: Cell::new(0.0), ox: Cell::new(0.0), oy: Cell::new(0.0), textTop: Cell::new(0.0), textSize: Cell::new(0.0), ticks: Cell::new(false), flows: Cell::new(false),
            now: t, seconds: w.seconds, h24: w.h24, showDate: w.date,
            time: hh.clone() + ":" + &mm, digits: V::new(format!("{:0>2}", hh.n), format!("{:0>2}", hh.o)) + &mm, secondsText: V::new(two(t.Second()), two(was.Second())), hh, mm,
            day: day("dddd"), ddd: day("ddd"), dd: if w.date { t.Day().to_string() } else { String::new() }, mmm: day("MMM"), mdate: day("MMM d"),
            date: if w.date { t.text("dddd, ") + &t.text(&dates::month_day()) } else { String::new() }, info: format!("{sdate}  {half}").trim().to_string(), sdate, half,
            secondsNow: if w.smooth && w.motion { t.Second() as f64 + t.Millisecond() as f64 / 1000.0 } else if phase < 1.0 { (((t.Second() + 59) % 60) as f32 + ease) as f64 } else { t.Second() as f64 },
            min: t.Minute() as f64 + if w.seconds { t.Second() as f64 / 60.0 } else { 0.0 }, hour: t.Hour() as f64 + t.Minute() as f64 / 60.0,
        }
    }

    // Asking for the seconds is what makes a design redraw every second.
    pub fn ss(&self) -> V { if !self.seconds { return V::default(); } self.ticks.set(true); self.secondsText.clone() }
    /// Seconds, or AM and PM when they are off.
    pub fn small(&self) -> V { if self.seconds { self.ss() } else { (&self.half).into() } }
    pub fn sec(&self) -> f64 { if !self.seconds { return 0.0; } self.ticks.set(true); self.flows.set(true); self.secondsNow }
    pub fn sn(&self) -> i32 { if !self.seconds { return 0; } self.ticks.set(true); self.now.Second() }
    pub fn clock(&self) -> V { if self.seconds { self.time.clone() + ":" + self.ss() } else { self.time.clone() } }
    pub fn aH(&self) -> f64 { self.hour * 30.0 }
    pub fn aM(&self) -> f64 { self.min * 6.0 }
    pub fn aS(&self) -> f64 { self.sec() * 6.0 }

    // ---- text

    fn GetFont(&self, face: &str, px: f32) -> Rc<Font> {
        self.fonts.0.borrow_mut().entry((face.into(), px.to_bits(), self.font)).or_insert_with(|| {
            let style = if face.ends_with('*') { 1 } else if face.ends_with('/') { 2 } else { 0 };
            Rc::new(if self.font > 0 { Font::new(FONTS[self.font], px * FONT_SCALE[self.font], style) } else { Font::new(face.trim_end_matches(['*', '/']), px, style) })
        }).clone()
    }
    pub fn Width(&self, s: &str, face: &str, px: f32) -> f32 { self.g.width(s, &self.GetFont(face, px)) }
    /// One line of text on a baseline. `align`: 0 left, 0.5 centre, 1 right.
    pub fn Text(&self, s: &str, face: &str, px: f32, c: Color, mut x: f32, baseline: f32, align: f32) {
        if s.is_empty() { return; }
        let f = self.GetFont(face, px);
        if align > 0.0 { x -= self.g.width(s, &f) * align; }
        self.g.text(s, &f, &Brush::new(c), x, baseline - f.ascent);
    }
    pub fn ShadowText(&self, s: &str, face: &str, px: f32, c: Color, x: f32, baseline: f32, align: f32) {
        let shadow = Faded(if self.ink.brightness() > 0.5 { Color::BLACK } else { Color::WHITE }, c.a() as f32 / 255.0);
        self.Text(s, face, px, Faded(shadow, 0.16), x, baseline + 3.0, align);
        self.Text(s, face, px, Faded(shadow, 0.43), x, baseline + 1.2, align);
        self.Text(s, face, px, c, x, baseline, align);
    }
    pub fn Live(&self, s: impl Into<V>, face: &str, px: f32, c: Color, x: f32, baseline: f32, align: f32, shadow: bool) {
        let s = s.into();
        self.Run(&s.n, &s.o, &|t| self.Width(t, face, px), px, c, x, baseline, align, &|part, col, at| if shadow { self.ShadowText(part, face, px, col, at, baseline, 0.0) } else { self.Text(part, face, px, col, at, baseline, 0.0) });
    }
    /// Text that animates from its old value: only the characters that changed move. `one` draws a piece of it at an x.
    fn Run(&self, s: &str, old: &str, width: &dyn Fn(&str) -> f32, px: f32, c: Color, mut x: f32, baseline: f32, align: f32, one: &dyn Fn(&str, Color, f32)) {
        let space = self.track.get();
        let spaced = |part: &str, col: Color, at: f32| for i in 0..len(part) { one(sub(part, i, 1), col, at + i as f32 * space + if i == 0 { 0.0 } else { width(sub(part, 0, i)) }); };
        let draw: &dyn Fn(&str, Color, f32) = if space == 0.0 { one } else { &spaced };
        let n = len(s);
        if align > 0.0 { x -= (width(s) + space * (n - 1) as f32) * align; }
        if self.phase >= 1.0 || s == old { return draw(s, c, x); }
        if n != len(old) { return self.Swap(s, old, width(s), px, c, x, baseline, draw); }
        for i in 0..n {
            let at = if i == 0 { x } else { x + i as f32 * space + width(sub(s, 0, i)) };
            let (a, b) = (sub(s, i, 1), sub(old, i, 1));
            if a == b { draw(a, c, at); } else { self.Swap(a, b, width(a), px, c, at, baseline, draw); }
        }
    }
    fn Swap(&self, now: &str, old: &str, wide: f32, px: f32, c: Color, x: f32, baseline: f32, draw: &dyn Fn(&str, Color, f32)) {
        let (g, phase, ease) = (self.g, self.phase, self.ease);
        let (cx, cy) = (x + wide / 2.0, baseline - px * 0.36);
        let turned = |s: &str, alpha: f32, dx: f32, dy: f32, sx: f32, sy: f32, turn: f32| {
            if alpha <= 0.0 || sy.abs() <= 0.01 || sx.abs() <= 0.01 || s.is_empty() { return; }
            let keep = g.save();
            g.shift(cx + dx, cy + dy);
            if turn != 0.0 { g.rotate(turn); }
            g.scale(sx, sy);
            g.shift(-cx, -cy);
            draw(s, Faded(c, alpha.min(1.0)), x);
            g.restore(keep);
        };
        let put = |s: &str, alpha: f32, dy: f32, sx: f32, sy: f32| turned(s, alpha, 0.0, dy, sx, sy, 0.0);
        let gone = 1.0 - ease;
        match EFFECTS[self.effect.clamp(0, 13) as usize] {
            "Slide" => { put(old, gone, -0.45 * px * ease, 1.0, 1.0); put(now, ease, 0.45 * px * gone, 1.0, 1.0); }
            "Drop" => { // arrives with a small overshoot
                let u = phase - 1.0;
                let bounce = 1.0 + 2.7 * u * u * u + 1.7 * u * u;
                put(old, gone, 0.3 * px * ease, 1.0, 1.0); put(now, phase * 2.0, -0.5 * px * (1.0 - bounce), 1.0, 1.0);
            }
            "Zoom" => { put(old, gone, 0.0, 1.0 + 0.5 * ease, 1.0 + 0.5 * ease); put(now, ease, 0.0, 0.5 + 0.5 * ease, 0.5 + 0.5 * ease); }
            "Flip" => if phase < 0.5 { put(old, 1.0, 0.0, 1.0, 1.0 - 2.0 * phase); } else { put(now, 1.0, 0.0, 1.0, 2.0 * phase - 1.0); },
            "Roll" => { put(old, 1.0, -0.4 * px * ease, 1.0, gone); put(now, 1.0, 0.4 * px * gone, 1.0, ease); }
            "Spin" => { turned(old, gone, 0.0, 0.0, gone, gone, 200.0 * ease); turned(now, ease, 0.0, 0.0, ease, ease, -200.0 * gone); }
            "Swing" => { put(old, 1.0 - phase * 3.0, 0.0, 1.0, 1.0); turned(now, phase * 3.0, 0.0, 0.0, 1.0, 1.0, 38.0 * (1.0 - phase) * ((phase * 9.0) as f64).cos() as f32); }
            "Bounce" => { put(old, 1.0 - phase * 4.0, 0.0, 1.0, 1.0); let jelly = 0.45 * (1.0 - phase) * ((phase * 11.0) as f64).cos() as f32; put(now, phase * 4.0, 0.0, 1.0 + jelly, 1.0 - jelly); }
            "Ghost" => { put(old, gone * 0.7, 0.0, 1.0, 1.0); for i in -1..2 { turned(now, (if i == 0 { 1.0 } else { 0.45 }) * ease, i as f32 * 0.5 * px * gone, 0.0, 1.0, 1.0, 0.0); } }
            "Type" => if phase < 0.45 { g.fill_rect(&Brush::new(c), x, baseline - px * 0.72, wide * 0.85, px * 0.74); } else { put(now, 1.0, 0.0, 1.0, 1.0); },
            "Glitch" => {
                let jump = ((phase * 47.0) as f64).sin() as f32 * px * 0.22 * (1.0 - phase);
                turned(if phase < 0.3 { old } else { now }, 0.5, -jump, 0.0, 1.15, 1.0, 0.0); turned(now, 0.5, jump, 0.0, 1.0, 0.8, 0.0); put(now, phase * 2.0, 0.0, 1.0, 1.0);
            }
            "Wipe" => for top in [true, false] {
                let keep = g.save();
                let edge = baseline - px * 0.85 + px * 1.1 * ease;
                g.clip_rect(x - px, if top { baseline - 2.0 * px } else { edge }, wide + 2.0 * px, if top { edge - baseline + 2.0 * px } else { 2.0 * px });
                put(if top { now } else { old }, 1.0, 0.0, 1.0, 1.0);
                g.restore(keep);
            },
            _ => { put(old, gone, 0.0, 1.0, 1.0); put(now, ease, 0.0, 1.0, 1.0); }
        }
    }

    // ---- placing

    /// From here on, draw in the middle of a stretched clock.
    pub fn Mid(&self) { self.ox.set(self.ex / 2.0); self.oy.set(self.ey / 2.0); self.At(0.0, 0.0, 0.0, 1.0, 1.0); }
    pub fn At(&self, x: f32, y: f32, turn: f64, sx: f32, sy: f32) {
        self.g.set_transform(&self.origin);
        self.g.shift(self.ox.get() + x, self.oy.get() + y);
        if turn != 0.0 { self.g.rotate(turn as f32); }
        if sx != 1.0 || sy != 1.0 { self.g.scale(sx, sy); }
    }
    pub fn Slant(&self, by: f32) { self.g.multiply(&Matrix::new(1.0, 0.0, by, 1.0, 0.0, 0.0)); }

    // ---- shapes

    pub fn RoundRect(&self, c: Color, x: f32, y: f32, w: f32, h: f32, r: f32) { let p = Path::new(); corners(&p, x, y, w, h, r); self.g.fill(&Brush::new(c), &p); }
    pub fn Card(&self, r: f32) { self.RoundRect(self.card, 0.0, 0.0, self.W, self.H, r); }
    /// A disc, or a rounded panel when stretched. Then moves the 200 x 200 dial to its middle.
    pub fn RoundPanel(&self) { self.RoundRect(self.card, 1.0, 1.0, self.W - 2.0, self.H - 2.0, self.W.min(self.H) / 2.0 - 1.0); self.g.shift(self.ex / 2.0, self.ey / 2.0); }
    pub fn Disc(&self, c: Color, x: f32, y: f32, r: f32) { self.g.fill_ellipse(&Brush::new(c), x - r, y - r, 2.0 * r, 2.0 * r); }
    pub fn Line(&self, c: Color, w: f32, cap: i32, x1: f32, y1: f32, x2: f32, y2: f32) { self.g.draw_line(&Pen::new(c, w).cap(cap), x1, y1, x2, y2); }
    pub fn Arc(&self, c: Color, w: f32, x: f32, y: f32, r: f32, start: f32, sweep: f32) { if sweep > 0.0 { self.g.draw_arc(&Pen::new(c, w).cap(ROUND), x - r, y - r, 2.0 * r, 2.0 * r, start, sweep); } }
    /// A lamp that is on, off, or fading between the two.
    pub fn Lamp(&self, c: Color, off: i32, on: bool, was: bool) -> Color { c.with((off as f32 + (255 - off) as f32 * if on == was { on as i32 as f32 } else if on { self.ease } else { 1.0 - self.ease }) as i32) }

    pub fn R(&self, c: Color, x: f32, y: f32, w: f32, h: f32, r: f32) {
        if w <= 0.0 || h <= 0.0 { return; }
        let b = Brush::new(c);
        if r <= 0.0 { self.g.fill_rect(&b, x, y, w, h); } else { self.g.fill(&b, &Box(x, y, w, h, r)); }
    }
    pub fn RL(&self, c: Color, line: f32, x: f32, y: f32, w: f32, h: f32, r: f32) { self.g.draw(&Pen::new(c, line), &Box(x, y, w, h, r)); }
    pub fn RG(&self, a: Color, b: Color, angle: f32, x: f32, y: f32, w: f32, h: f32, r: f32) { if w > 0.0 && h > 0.0 { self.g.fill(&Brush::across([x - 1.0, y - 1.0, w + 2.0, h + 2.0], a, b, angle), &Box(x, y, w, h, r)); } }
    pub fn O(&self, c: Color, x: f32, y: f32, r: f32) { if r > 0.0 { self.Disc(c, x, y, r); } }
    pub fn OE(&self, c: Color, x: f32, y: f32, rx: f32, ry: f32) { self.g.fill_ellipse(&Brush::new(c), x - rx, y - ry, 2.0 * rx, 2.0 * ry); }
    pub fn OL(&self, c: Color, line: f32, x: f32, y: f32, r: f32) { self.OEL(c, line, x, y, r, r); }
    pub fn OEL(&self, c: Color, line: f32, x: f32, y: f32, rx: f32, ry: f32) { self.g.draw_ellipse(&Pen::new(c, line), x - rx, y - ry, 2.0 * rx, 2.0 * ry); }
    pub fn OG(&self, a: Color, b: Color, angle: f32, x: f32, y: f32, r: f32) { self.RG(a, b, angle, x - r, y - r, 2.0 * r, 2.0 * r, r); }
    /// Fades to nothing at the edge.
    pub fn Glow(&self, c: Color, x: f32, y: f32, r: f32) { let p = Path::new(); p.ellipse(x - r, y - r, 2.0 * r, 2.0 * r); self.g.fill(&Brush::glow(&p, c), &p); }
    pub fn Ln(&self, c: Color, w: f32, x1: f32, y1: f32, x2: f32, y2: f32) { self.Line(c, w, ROUND, x1, y1, x2, y2); }
    pub fn Lf(&self, c: Color, w: f32, x1: f32, y1: f32, x2: f32, y2: f32) { self.Line(c, w, FLAT, x1, y1, x2, y2); }
    pub fn Poly(&self, c: Color, xy: &[f32]) { self.g.fill_polygon(&Brush::new(c), &Points(xy)); }
    pub fn PolyL(&self, c: Color, w: f32, xy: &[f32]) { self.g.draw_lines(&Pen::soft(c, w), &Points(xy)); }
    pub fn Curve(&self, c: Color, w: f32, xy: &[f32]) { self.g.draw_curve(&Pen::soft(c, w), &Points(xy)); }
    pub fn Blob(&self, c: Color, xy: &[f32]) { self.g.fill_blob(&Brush::new(c), &Points(xy)); }
    pub fn Pie(&self, c: Color, x: f32, y: f32, r: f32, from: f64, sweep: f64) { if sweep > 0.0 { self.g.fill_pie(&Brush::new(c), x - r, y - r, 2.0 * r, 2.0 * r, from as f32 - 90.0, sweep as f32); } }
    pub fn ArcF(&self, c: Color, w: f32, x: f32, y: f32, r: f32, from: f64, sweep: f64) { if sweep > 0.0 { self.g.draw_arc(&Pen::new(c, w), x - r, y - r, 2.0 * r, 2.0 * r, from as f32 - 90.0, sweep as f32); } }
    pub fn Star(&self, c: Color, x: f32, y: f32, r: f32, n: i32, inner: f32, turn: f64) {
        let p: Vec<f32> = (0..2 * n).flat_map(|i| { let (a, t) = (if i % 2 == 0 { r } else { r * inner }, turn + i as f64 * 180.0 / n as f64); [x + a * Sin(t), y - a * Cos(t)] }).collect();
        self.Poly(c, &p);
    }
    pub fn NgonL(&self, c: Color, w: f32, x: f32, y: f32, r: f32, n: i32, turn: f64) { self.g.draw_polygon(&Pen::new(c, w).join(), &Points(&Ngon(x, y, r, n, turn))); }

    // ---- backgrounds

    pub fn Pn(&self, r: f32) { self.R(self.card, 0.0, 0.0, self.W, self.H, r); }
    pub fn PnG(&self, r: f32, a: Color, b: Color, angle: f32) { self.RG(a, b, angle, 0.0, 0.0, self.W, self.H, r); }
    pub fn Rim(&self, c: Color, w: f32, r: f32) { self.RL(c, w, w / 2.0, w / 2.0, self.W - w, self.H - w, (r - w / 2.0).max(0.0)); }
    /// A picture inside a rounded panel. Clipping leaves rough edges, so the rim drawn on top is what makes it smooth.
    pub fn Scene(&self, r: f32, rim: Color, w: f32, art: impl FnOnce()) {
        let keep = self.g.save();
        self.g.clip(&Box(0.8, 0.8, self.W - 1.6, self.H - 1.6, r - 0.8));
        art();
        self.ox.set(0.0); self.oy.set(0.0);
        self.g.restore(keep);
        self.Rim(rim, w, r);
    }
    /// The corner radius that makes a disc, or a capsule when stretched.
    pub fn Rnd2(&self) -> f32 { self.W.min(self.H) / 2.0 }
    pub fn Grid(&self, c: Color, step: f32, w: f32) { let mut x = step; while x < self.W { self.R(c, x, 0.0, w, self.H, 0.0); x += step; } let mut y = step; while y < self.H { self.R(c, 0.0, y, self.W, w, 0.0); y += step; } }
    pub fn Dots(&self, c: Color, step: f32, r: f32) { let (mut row, mut y) = (0, step / 2.0); while y < self.H + r { let mut x = (row % 2) as f32 * step / 2.0; while x < self.W + r { self.O(c, x, y, r); x += step; } y += step; row += 1; } }
    pub fn Checks(&self, c: Color, size: f32) { let mut j = 0; while (j as f32) * size < self.H { let mut i = j % 2; while (i as f32) * size < self.W { self.R(c, i as f32 * size, j as f32 * size, size, size, 0.0); i += 2; } j += 1; } }
    pub fn Rays(&self, c: Color, n: i32, x: f32, y: f32, turn: f64) { for i in 0..n { self.Pie(c, x, y, self.W + self.H, turn + i as f64 * 360.0 / n as f64, 180.0 / n as f64); } }
    pub fn Specks(&self, c: Color, n: i32, r: f32, seed: i32) { for i in 0..n { self.O(c, Rnd(seed + 3 * i) * self.W, Rnd(seed + 3 * i + 1) * self.H, r * (0.4 + 0.6 * Rnd(seed + 3 * i + 2))); } }
    pub fn Hills(&self, c: Color, base: f32, height: f32, length: f32, shift: f64) {
        let (mut p, mut x) = (vec![P(-5.0, self.H + 5.0)], -5f32);
        while x <= self.W + 9.0 { p.push(P(x, base - height * (Sin((x * 360.0 / length) as f64 + shift) + 0.5 * Sin((x * 780.0 / length) as f64 + shift * 1.7)))); x += 4.0; }
        p.push(P(self.W + 9.0, self.H + 5.0));
        self.g.fill_polygon(&Brush::new(c), &p);
    }
    pub fn Peaks(&self, c: Color, base: f32, height: f32, step: f32, seed: i32) {
        let (mut p, mut i) = (vec![P(-5.0, self.H + 5.0)], 0);
        while (i as f32) * step - 5.0 < self.W + step { p.push(P(i as f32 * step - 5.0, base - (if i % 2 == 0 { 0.15 } else { 0.6 + 0.4 * Rnd(seed + i) }) * height)); i += 1; }
        p.push(P(p[p.len() - 1].0, self.H + 5.0));
        self.g.fill_polygon(&Brush::new(c), &p);
    }

    // ---- lettering

    /// Text with a treatment. Fonts: "Georgia", "Georgia*" bold, "Georgia/" italic. `y` is the baseline; `align` 0 left, 0.5 centre, 1 right.
    pub fn T(&self, s: impl Into<V>, face: &str, px: f32, c: Color, x: f32, y: f32, align: f32, how: Option<How>, gap: f32) {
        let s = s.into();
        if s.n.is_empty() { return; }
        self.textTop.set(y - px * 0.74); self.textSize.set(px * 0.76);
        self.track.set(gap);
        match how {
            None => self.Live(s, face, px, c, x, y, align, false),
            Some(how) => self.Run(&s.n, &s.o, &|p| self.Width(p, face, px), px, c, x, y, align, &|part, col, at| {
                let (p, f) = (Path::new(), self.GetFont(face, px));
                p.text(part, &f, at, y - f.ascent);
                how(self, &p, col);
            }),
        }
        self.track.set(0.0);
    }
    pub fn Turned(&self, s: impl Into<V>, face: &str, px: f32, c: Color, x: f32, y: f32, turn: f64, align: f32, how: Option<How>) {
        let keep = self.g.save();
        self.g.shift(x, y); self.g.rotate(turn as f32);
        self.T(s, face, px, c, 0.0, 0.0, align, how, 0.0);
        self.g.restore(keep);
    }
    /// Letters along a circle around (x, y); `from` is where the middle of the text sits, 0 is the top.
    pub fn Around(&self, s: &str, face: &str, px: f32, c: Color, x: f32, y: f32, r: f32, from: f64, spread: f64, inside: bool) {
        let mut sum = 0.0;
        let at: Vec<f64> = (0..len(s)).map(|i| { let w = if spread > 0.0 { spread } else { ((px * 0.28).max(self.Width(sub(s, i, 1), face, px)) * 60.0 / r) as f64 }; sum += w; sum - w + w / 2.0 }).collect();
        for (i, at) in at.into_iter().enumerate() {
            let a = if inside { from + sum / 2.0 - at } else { from - sum / 2.0 + at };
            self.Turned(sub(s, i as i32, 1), face, px, c, x + r * Sin(a), y - r * Cos(a), if inside { a + 180.0 } else { a }, 0.5, None);
        }
    }
    pub fn Fill(&self, b: Brush, p: &Path) { self.g.fill(&b, p); }
    pub fn Stroke(&self, p: &Path, c: Color, w: f32) { self.g.draw(&Pen::soft(c, w), p); }
    fn Moved(&self, p: &Path, dx: f32, dy: f32, c: Color) { self.g.shift(dx, dy); self.g.fill(&Brush::new(c), p); self.g.shift(-dx, -dy); }
    fn Bands(&self, a: Color, b: Color, step: f32, angle: f32, part: f64) -> Brush {
        let (top, k) = (self.textTop.get(), part as f32);
        Brush::between(P(0.0, top), P(step * Cos(angle as f64), top + step * Sin(angle as f64)), a, b).stops(&[a, a, b, b], &[0.0, k, k + 0.001, 1.0])
    }
    /// A brush from the top to the bottom of the line being written, so a fill looks the same on every letter.
    fn downward(&self, a: Color, b: Color) -> Brush { let (top, size) = (self.textTop.get(), self.textSize.get()); Brush::between(P(0.0, top - 1.0), P(0.0, top + size + 1.0), a, b).mirrored() }

    /// Digits drawn as lines, each `w` wide and `h` high, top left at (x, y).
    pub fn St(&self, s: impl Into<V>, x: f32, y: f32, w: f32, h: f32, gap: f32, c: Color, how: How, bend: f32) {
        let s = s.into();
        if s.n.is_empty() { return; }
        self.textTop.set(y); self.textSize.set(h);
        let one = |k: char| (if k == ':' { w * 0.3 } else { w }) + gap;
        self.Run(&s.n, &s.o, &|t| t.chars().map(one).sum(), h * 1.35, c, x, y + h, 0.0, &|part, col, mut at| for k in part.chars() {
            let p = Path::new();
            if k == ':' { for i in 0..2 { p.ellipse(at + w * 0.1, y + h * (0.28 + 0.4 * i as f32), w * 0.1, w * 0.1); } }
            else if k.is_ascii_digit() { for (kind, q) in STROKES[digit(k) as usize] {
                let q: Vec<P> = q.chunks_exact(2).map(|q| P(at + q[0] * w, y + q[1] * h / 2.0)).collect();
                p.start();
                match kind { 'o' => p.closed_curve(&q, bend), '~' => p.curve(&q, bend), _ => p.lines(&q) }
            } }
            how(self, &p, col);
            at += one(k);
        });
    }
    /// Digits built from cells, 3 x 5 or 5 x 7. `dot` gets the middle of a cell and how lit it is, 0 to 1.
    pub fn Px(&self, s: impl Into<V>, x: f32, y: f32, cell: f32, dot: &dyn Fn(f32, f32, f32), big: bool) {
        let s = s.into();
        let (cols, rows) = if big { (5, 7) } else { (3, 5) };
        let (now, old): (Vec<char>, Vec<char>) = (s.n.chars().collect(), s.o.chars().collect());
        let on = |t: &[char], i: usize, r: usize, k: usize| match t.get(i) {
            None | Some(' ') => false,
            Some(':') => k == cols / 2 && (r == if big { 2 } else { 1 } || r == if big { 4 } else { 3 }),
            Some(c) => { let n = digit(*c).clamp(0, 9) as usize; if big { DOTS5X7[n][r] >> (4 - k) & 1 == 1 } else { DOTS3X5[n] >> (14 - r * 3 - k) & 1 == 1 } }
        };
        for i in 0..now.len() { for r in 0..rows { for k in 0..cols {
            let (a, b) = (on(&now, i, r, k), on(&old, i, r, k));
            dot(x + ((i * (cols + 1) + k) as f32 + 0.5) * cell, y + (r as f32 + 0.5) * cell, if a == b { a as i32 as f32 } else if a { self.ease } else { 1.0 - self.ease });
        } } }
    }
    pub fn SevenSegment(&self, now: char, old: char, x: f32, y: f32, k: f32, c: Color, wider: f32, taller: f32, off: i32, cap: i32, thick: f32) {
        let bits = |c: char| if c.is_ascii_digit() { SEGMENTS[digit(c) as usize] } else { 0 };
        let (on, was) = (bits(now), bits(old));
        let (w, h, gap) = (34.0 * k + wider, 32.0 * k + taller, 4.5 * k);
        for (i, s) in [[0.0, 0.0, w, 0.0], [w, 0.0, w, h], [w, h, w, 2.0 * h], [0.0, 2.0 * h, w, 2.0 * h], [0.0, h, 0.0, 2.0 * h], [0.0, 0.0, 0.0, h], [0.0, h, w, h]].iter().enumerate() {
            let gx = if s[0] == s[2] { 0.0 } else { gap };
            let gy = if gx == 0.0 { gap } else { 0.0 };
            self.Line(self.Lamp(c, off, on >> i & 1 == 1, was >> i & 1 == 1), thick * k, cap, x + s[0] + gx, y + s[1] + gy, x + s[2] - gx, y + s[3] - gy);
        }
    }
    pub fn Sg(&self, s: impl Into<V>, mut x: f32, y: f32, k: f32, c: Color, off: i32, cap: i32, thick: f32) {
        let s = s.into();
        for (i, n) in s.n.chars().enumerate() {
            if n == ':' { self.O(c, x + 2.0 * k, y + 20.0 * k, 3.6 * k); self.O(c, x + 2.0 * k, y + 46.0 * k, 3.6 * k); x += 16.0 * k; }
            else { self.SevenSegment(n, if (i as i32) < len(&s.o) { char_at(&s.o, i as i32) } else { ' ' }, x, y, k, c, 0.0, 0.0, off, cap, thick); x += 47.0 * k; }
        }
    }

    // ---- dials, around (0, 0)

    /// A round panel, then the middle of a 200 x 200 dial.
    pub fn Dl(&self) { self.Pn(self.Rnd2()); self.Mid(); self.At(100.0, 100.0, 0.0, 1.0, 1.0); }
    pub fn Tk(&self, n: i32, r1: f32, r2: f32, w: f32, c: Color, skip: i32, cap: i32) { for i in (0..n).filter(|i| skip == 0 || i % skip != 0) { let a = i as f64 * 360.0 / n as f64; self.Line(c, w, cap, r1 * Sin(a), -r1 * Cos(a), r2 * Sin(a), -r2 * Cos(a)); } }
    pub fn Nums(&self, list: &str, r: f32, face: &str, px: f32, c: Color, turn: bool, skip: i32) {
        let n = list.split(' ').count();
        for (i, s) in list.split(' ').enumerate().filter(|(i, _)| skip <= 0 || *i as i32 % skip == 0) {
            let a = i as f64 * 360.0 / n as f64;
            if turn { self.Turned(s, face, px, c, (r - px * 0.36) * Sin(a), -(r - px * 0.36) * Cos(a), a, 0.5, None); } else { self.T(s, face, px, c, r * Sin(a), -r * Cos(a) + px * 0.36, 0.5, None, 0.0); }
        }
    }
    /// Hands: 0 rounded, 1 diamond, 2 taper, 3 sword, 4 with a ring, 5 outlined, 6 flat, 7 arrow, 8 leaf, 9 lollipop.
    pub fn Hd(&self, turn: f64, tail: f32, r: f32, w: f32, c: Color, shape: i32) {
        let keep = self.g.save();
        self.g.rotate(turn as f32);
        let h = w / 2.0;
        match shape {
            0 => self.Ln(c, w, 0.0, tail, 0.0, -r),
            1 => self.Poly(c, &[0.0, tail, -h, 0.0, 0.0, -r, h, 0.0]),
            2 => self.Poly(c, &[-h, tail, -h * 0.3, -r, h * 0.3, -r, h, tail]),
            3 => self.Poly(c, &[-h * 0.5, tail, -h, -r * 0.78, 0.0, -r, h, -r * 0.78, h * 0.5, tail]),
            4 => { self.Ln(c, w * 0.45, 0.0, tail, 0.0, -r * 0.62); self.OL(c, w * 0.4, 0.0, -r * 0.72, w * 1.15); self.Poly(c, &[-w * 0.45, -r * 0.72 - w * 1.2, 0.0, -r, w * 0.45, -r * 0.72 - w * 1.2]); }
            5 => { self.RL(c, 1.6, -h, -r, w, r - 8.0, h); self.Ln(c, 2.0, 0.0, tail, 0.0, -8.0); }
            6 => self.R(c, -h, -r, w, r + tail, 0.0),
            7 => { self.Ln(c, w * 0.4, 0.0, tail, 0.0, -r + w * 2.0); self.Poly(c, &[-w, -r + w * 2.2, 0.0, -r, w, -r + w * 2.2]); }
            8 => self.Blob(c, &[0.0, tail, -h, -r * 0.45, 0.0, -r, h, -r * 0.45]),
            _ => { self.Ln(c, w, 0.0, tail, 0.0, -r); self.O(c, 0.0, -r * 0.7, w * 2.2); }
        }
        self.g.restore(keep);
    }
    pub fn Hands(&self, shape: i32, hour: f32, minute: f32, w: f32, c: Color) { self.Hd(self.aH(), 8.0, hour, w * 1.35, c, shape); self.Hd(self.aM(), 8.0, minute, w, c, shape); }
    pub fn Sweep(&self, tail: f32, r: f32, w: f32, c: Color, shape: i32) { if self.seconds { self.Hd(self.aS(), tail, r, w, c, shape); } }
}

fn corners(p: &Path, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let d = 2.0 * r;
    p.arc(x, y, d, d, 180.0, 90.0); p.arc(x + w - d, y, d, d, 270.0, 90.0); p.arc(x + w - d, y + h - d, d, d, 0.0, 90.0); p.arc(x, y + h - d, d, d, 90.0, 90.0);
    p.close();
}
pub fn Box(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path { let (p, r) = (Path::new(), r.min(w.min(h) / 2.0)); if r <= 0.0 { p.rect(x, y, w, h); } else { corners(&p, x, y, w, h, r); } p }

// ---- treatments for lettering

pub fn Outline<'a>(w: f32) -> How<'a> { how(move |d, p, c| d.Stroke(p, c, w)) }
pub fn Neon<'a>(w: f32) -> How<'a> { how(move |d, p, c| { d.Stroke(p, A(c, 16), w * 7.0); d.Stroke(p, A(c, 30), w * 4.2); d.Stroke(p, A(c, 70), w * 2.2); d.Stroke(p, c, w); d.Stroke(p, A(Mix(c, White, 0.75), c.a()), w * 0.4); }) }
pub fn Lit<'a>(w: f32) -> How<'a> { how(move |d, p, c| { d.Stroke(p, A(c, 22), w * 3.0); d.Stroke(p, A(c, 45), w * 1.5); d.Fill(Brush::new(c), p); }) }
pub fn Deep<'a>(dx: f32, dy: f32, side: Color, n: i32) -> How<'a> { how(move |d, p, c| { for i in (1..=n).rev() { d.Moved(p, dx * i as f32 / n as f32, dy * i as f32 / n as f32, Same(side, c)); } d.Fill(Brush::new(c), p); }) }
pub fn Shade<'a>(dx: f32, dy: f32, s: Color) -> How<'a> { Deep(dx, dy, s, 1) }
pub fn Down<'a>(to: Color) -> How<'a> { how(move |d, p, c| d.Fill(d.downward(c, Same(to, c)), p)) }
pub fn Split<'a>(low: Color, at: f64) -> How<'a> { how(move |d, p, c| d.Fill(d.Bands(c, Same(low, c), d.textSize.get() * 1.5, 90.0, at / 1.5), p)) }
pub fn Striped<'a>(other: Color, step: f32, angle: f32, part: f64) -> How<'a> { how(move |d, p, c| d.Fill(d.Bands(c, Same(other, c), step, angle, part), p)) }
pub fn Hatched<'a>(style: i32, back: Color) -> How<'a> { how(move |d, p, c| d.Fill(Brush::hatch(style, c, Same(back, c)), p)) }
pub fn Sticker<'a>(w: f32, edge: Color) -> How<'a> { how(move |d, p, c| { d.Stroke(p, Same(edge, c), w); d.Fill(Brush::new(c), p); }) }
pub fn Carved<'a>(light: Color, dark: Color, by: f32) -> How<'a> { how(move |d, p, c| { d.Moved(p, by, by, Same(light, c)); d.Moved(p, -by, -by, Same(dark, c)); d.Fill(Brush::new(c), p); }) }
pub fn Ghosts<'a>(a: Color, b: Color, by: f32) -> How<'a> { how(move |d, p, c| { d.Moved(p, -by, 0.0, Same(a, c)); d.Moved(p, by, 0.0, Same(b, c)); d.Fill(Brush::new(c), p); }) }
pub fn Metal<'a>(stops: &[Color]) -> How<'a> {
    let stops = stops.to_vec();
    how(move |d, p, c| {
        let (colours, at): (Vec<Color>, Vec<f32>) = stops.iter().enumerate().map(|(i, s)| (Same(*s, c), i as f32 / (stops.len() as f32 - 1.0))).unzip();
        d.Fill(d.downward(c, c).stops(&colours, &at), p);
    })
}
/// The lower part slides sideways.
pub fn Cut<'a>(dx: f32, at: f64) -> How<'a> {
    how(move |d, p, c| {
        let y = d.textTop.get() + d.textSize.get() * at as f32;
        for low in [false, true] {
            let keep = d.g.save();
            d.g.clip_rect(-999.0, if low { y + 0.8 } else { -999.0 }, 2999.0, if low { 2999.0 } else { 999.0 + y - 0.8 });
            d.Moved(p, if low { dx } else { -dx }, 0.0, c);
            d.g.restore(keep);
        }
    })
}
pub fn Dashes<'a>(w: f32, pattern: &[f32]) -> How<'a> { let pattern = pattern.to_vec(); how(move |d, p, c| d.g.draw(&Pen::new(c, w).dash(&pattern).dash_round(), p)) }
pub fn Both<'a>(under: How<'a>, c1: Color, over: How<'a>) -> How<'a> { how(move |d, p, c| { under(d, p, Same(c1, c)); over(d, p, c); }) }
pub fn Beads<'a>(step: f32, bead: impl Fn(f32, f32, Color) + 'a) -> How<'a> {
    how(move |_, p, c| {
        let (mut left, mut was) = (0.0, P(0.0, 0.0));
        for (q, first) in p.flat() {
            if first { bead(q.0, q.1, c); left = step; } else {
                let (dx, dy) = (q.0 - was.0, q.1 - was.1);
                let (len, mut at) = (((dx * dx + dy * dy) as f64).sqrt() as f32, left);
                while at <= len { bead(was.0 + dx * at / len, was.1 + dy * at / len, c); at += step; }
                left = at - len;
            }
            was = q;
        }
    })
}
