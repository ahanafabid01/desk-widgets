// The 360 clock designs, by kind. Each is a name, a natural size, its colours and what it draws.
#![allow(non_snake_case, non_upper_case_globals, clippy::all)]
use crate::kit::{Face, Wear};
use std::sync::LazyLock;

pub mod classics; mod digital; mod analogs; mod lettering; mod retro; mod neons; mod nature; mod space; mod geometric; mod objects; mod gauges; mod pixels; mod clever; mod craft;

/// What the gallery can show on its own.
pub const KINDS: [&str; 13] = ["Digital", "Analog", "Lettering", "Retro", "Neon", "Nature", "Space", "Geometric", "Objects", "Gauges", "Pixels", "Clever", "Craft"];
static SETS: [&[Face]; 14] = [&classics::FACES, &digital::FACES, &analogs::FACES, &lettering::FACES, &retro::FACES, &neons::FACES, &nature::FACES, &space::FACES, &geometric::FACES, &objects::FACES, &gauges::FACES, &pixels::FACES, &clever::FACES, &craft::FACES];
/// Every design in one line. Settings store a design by its place here, so only ever add at the end.
static ALL: LazyLock<Vec<&Face>> = LazyLock::new(|| SETS.iter().flat_map(|s| s.iter()).collect());

pub fn count() -> usize { ALL.len() }
pub fn face(i: usize) -> &'static Face { ALL[i] }
/// The animation a design was made with. Where none was chosen, each gets another one.
pub fn effect(i: usize) -> i32 { if i < 15 || ALL[i].effect >= 0 { ALL[i].effect } else { 1 + (i as i32 * 5) % 13 } }
pub fn kind(i: usize) -> usize {
    if i < 15 { return [0, 0, 1, 9, 3, 2, 6, 9, 11, 3, 3, 2, 5, 0, 5][i]; }
    let mut left = i;
    for (k, s) in SETS.iter().enumerate() { if left < s.len() { return k - 1; } left -= s.len(); }
    0
}
pub fn size(i: usize, w: &Wear) -> (i32, i32) { if i < 15 { classics::size(i, w) } else { (ALL[i].w, ALL[i].h) } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{gdip::*, kit::*};
    use std::io::Write;

    /// Writes every design as raw pixels, to compare two versions: DUMP="cases file|line|output" cargo test dump -- --ignored
    #[test] #[ignore]
    fn dump() {
        let args = std::env::var("DUMP").unwrap();
        let a: Vec<&str> = args.split('|').collect();
        let v: Vec<i32> = std::fs::read_to_string(a[0]).unwrap().lines().nth(a[1].parse().unwrap()).unwrap().split(' ').map(|n| n.parse().unwrap()).collect();
        let mut out = std::io::BufWriter::new(std::fs::File::create(a[2]).unwrap());
        start();
        let (fonts, t) = (Fonts::default(), Time::of(v[13], v[14], v[15], v[16], v[17], v[18], v[19]));
        for style in 0..count() {
            let w = Wear { style, date: v[0] == 1, seconds: v[1] == 1, h24: v[2] == 1, smooth: v[3] == 1, motion: true, theme: v[4], background: v[5] as usize, font: v[6] as usize, scale: v[7], scale_y: v[8], text: v[9], accent: v[10], back: v[11], effect: v[12] };
            let (x, y) = pixels(&w, 96.0);
            let mut bits = vec![0u32; (x * y) as usize];
            let picture = Picture::new(x, y, bits.as_mut_ptr());
            let g = Canvas::over(&picture);
            let did = paint(&g, &fonts, &w, 96.0, t);
            g.flush();
            for n in [x, y, did.0 as i32 | (did.1 as i32) << 1] { out.write_all(&n.to_le_bytes()).unwrap(); }
            out.write_all(unsafe { std::slice::from_raw_parts(bits.as_ptr() as *const u8, bits.len() * 4) }).unwrap();
        }
    }

    /// How long each design takes to draw. Run with --release.
    #[test] #[ignore]
    fn speed() {
        start();
        let fonts = Fonts::default();
        let mut all: Vec<(u128, &str)> = (0..count()).map(|style| {
            let w = Wear { style, date: true, seconds: true, h24: false, smooth: false, motion: true, theme: 0, background: 0, font: 0, scale: 1000, scale_y: 1000, text: -1, accent: -1, back: -1, effect: 1 };
            let (x, y) = pixels(&w, 96.0);
            let p = Picture::new(x, y, std::ptr::null_mut());
            let g = Canvas::over(&p);
            let go = |ms| { let t = std::time::Instant::now(); for i in 0..10 { paint(&g, &fonts, &w, 96.0, Time::of(2026, 10, 10, 10, 10, i, ms)); } g.flush(); t.elapsed().as_micros() / 10 };
            go(900);
            (go(900), face(style).name)
        }).collect();
        all.sort();
        println!("one frame in millionths of a second: middle {}, total {}, slowest {:?}", all[180].0, all.iter().map(|a| a.0).sum::<u128>(), &all[350..]);
    }
}
