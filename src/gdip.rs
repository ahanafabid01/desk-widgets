// GDI+, the drawing engine that is part of Windows. Loaded when the first shape is drawn. Everything here frees itself.
#![allow(unused_must_use)] // a drawing call that fails leaves its shape out, there is nothing to do about it
use crate::{late, win::*};
use std::ptr::null_mut;

macro_rules! gp { ($n:ident $($a:expr => $t:ty),*) => { unsafe { start(); late!("gdiplus.dll", $n($($t),*) -> i32).map_or(1, |f| f($($a),*)) } } }

pub fn start() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| unsafe { if let Some(f) = late!("gdiplus.dll", GdiplusStartup(*mut usize, *const [u64; 3], Ptr) -> i32) { let mut t = 0; f(&mut t, &[1, 0, 0], null_mut()); } });
}

/// Alpha, red, green, blue.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Color(pub u32);
impl Color {
    pub const WHITE: Color = Color(0xFFFF_FFFF); pub const BLACK: Color = Color(0xFF00_0000);
    pub fn new(a: i32, r: i32, g: i32, b: i32) -> Color { let v = |v: i32| v.clamp(0, 255) as u32; Color(v(a) << 24 | v(r) << 16 | v(g) << 8 | v(b)) }
    pub fn a(self) -> i32 { (self.0 >> 24) as i32 }
    pub fn r(self) -> i32 { (self.0 >> 16 & 255) as i32 }
    pub fn g(self) -> i32 { (self.0 >> 8 & 255) as i32 }
    pub fn b(self) -> i32 { (self.0 & 255) as i32 }
    pub fn with(self, a: i32) -> Color { Color::new(a, self.r(), self.g(), self.b()) }
    pub fn brightness(self) -> f32 { (self.r().max(self.g()).max(self.b()) + self.r().min(self.g()).min(self.b())) as f32 / 510.0 }
}

#[repr(C)] #[derive(Clone, Copy, Debug, PartialEq)] pub struct P(pub f32, pub f32);
type F4 = [f32; 4];

macro_rules! owned { ($t:ident, $del:ident) => { pub struct $t(usize); impl Drop for $t { fn drop(&mut self) { gp!($del self.0 => usize); } } } }
owned!(Path, GdipDeletePath); owned!(Brush, GdipDeleteBrush); owned!(Pen, GdipDeletePen); owned!(Matrix, GdipDeleteMatrix); owned!(Picture, GdipDisposeImage);

impl Path {
    pub fn new() -> Path { let mut p = 0; gp!(GdipCreatePath 0 => i32, &mut p => *mut usize); Path(p) }
    pub fn arc(&self, x: f32, y: f32, w: f32, h: f32, from: f32, sweep: f32) { gp!(GdipAddPathArc self.0 => usize, x => f32, y => f32, w => f32, h => f32, from => f32, sweep => f32); }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) { gp!(GdipAddPathRectangle self.0 => usize, x => f32, y => f32, w => f32, h => f32); }
    pub fn ellipse(&self, x: f32, y: f32, w: f32, h: f32) { gp!(GdipAddPathEllipse self.0 => usize, x => f32, y => f32, w => f32, h => f32); }
    pub fn line(&self, x: f32, y: f32, x2: f32, y2: f32) { gp!(GdipAddPathLine self.0 => usize, x => f32, y => f32, x2 => f32, y2 => f32); }
    #[allow(clippy::too_many_arguments)]
    pub fn bezier(&self, x: f32, y: f32, a: f32, b: f32, c: f32, d: f32, x2: f32, y2: f32) { gp!(GdipAddPathBezier self.0 => usize, x => f32, y => f32, a => f32, b => f32, c => f32, d => f32, x2 => f32, y2 => f32); }
    pub fn lines(&self, p: &[P]) { gp!(GdipAddPathLine2 self.0 => usize, p.as_ptr() => *const P, p.len() as i32 => i32); }
    pub fn polygon(&self, p: &[P]) { gp!(GdipAddPathPolygon self.0 => usize, p.as_ptr() => *const P, p.len() as i32 => i32); }
    pub fn curve(&self, p: &[P], bend: f32) { gp!(GdipAddPathCurve2 self.0 => usize, p.as_ptr() => *const P, p.len() as i32 => i32, bend => f32); }
    pub fn closed_curve(&self, p: &[P], bend: f32) { gp!(GdipAddPathClosedCurve2 self.0 => usize, p.as_ptr() => *const P, p.len() as i32 => i32, bend => f32); }
    pub fn start(&self) { gp!(GdipStartPathFigure self.0 => usize); }
    pub fn close(&self) { gp!(GdipClosePathFigure self.0 => usize); }
    pub fn text(&self, s: &str, f: &Font, x: f32, y: f32) {
        let w: Vec<u16> = s.encode_utf16().collect();
        gp!(GdipAddPathString self.0 => usize, w.as_ptr() => *const u16, w.len() as i32 => i32, f.family => usize, f.style => i32, f.size => f32, &[x, y, 0.0, 0.0] => *const F4, layout() => usize);
    }
    /// The outline as straight lines: the points, and which of them start a new figure.
    pub fn flat(&self) -> Vec<(P, bool)> {
        let (mut c, mut n) = (0, 0);
        gp!(GdipClonePath self.0 => usize, &mut c => *mut usize);
        let c = Path(c);
        gp!(GdipFlattenPath c.0 => usize, 0 => usize, 0.2 => f32);
        gp!(GdipGetPointCount c.0 => usize, &mut n => *mut i32);
        let (mut p, mut k) = (vec![P(0.0, 0.0); n as usize], vec![0u8; n as usize]);
        gp!(GdipGetPathPoints c.0 => usize, p.as_mut_ptr() => *mut P, n => i32);
        gp!(GdipGetPathTypes c.0 => usize, k.as_mut_ptr() => *mut u8, n => i32);
        p.into_iter().zip(k.into_iter().map(|k| k & 7 == 0)).collect()
    }
}

impl Brush {
    pub fn new(c: Color) -> Brush { let mut b = 0; gp!(GdipCreateSolidFill c.0 => u32, &mut b => *mut usize); Brush(b) }
    pub fn hatch(style: i32, c: Color, back: Color) -> Brush { let mut b = 0; gp!(GdipCreateHatchBrush style => i32, c.0 => u32, back.0 => u32, &mut b => *mut usize); Brush(b) }
    pub fn between(a: P, b: P, c: Color, d: Color) -> Brush { let mut q = 0; gp!(GdipCreateLineBrush &a => *const P, &b => *const P, c.0 => u32, d.0 => u32, 0 => i32, &mut q => *mut usize); Brush(q) }
    pub fn across(r: F4, c: Color, d: Color, angle: f32) -> Brush { let mut q = 0; gp!(GdipCreateLineBrushFromRectWithAngle &r => *const F4, c.0 => u32, d.0 => u32, angle => f32, 0 => i32, 0 => i32, &mut q => *mut usize); Brush(q) }
    /// Colour in the middle of a shape, nothing at its edge.
    pub fn glow(p: &Path, c: Color) -> Brush {
        let (mut q, mut n) = (0, 1);
        gp!(GdipCreatePathGradientFromPath p.0 => usize, &mut q => *mut usize);
        gp!(GdipSetPathGradientCenterColor q => usize, c.0 => u32);
        gp!(GdipSetPathGradientSurroundColorsWithCount q => usize, &c.with(0).0 => *const u32, &mut n => *mut i32);
        Brush(q)
    }
    /// There and back again instead of starting over.
    pub fn mirrored(self) -> Brush { gp!(GdipSetLineWrapMode self.0 => usize, 3 => i32); self }
    pub fn stops(self, c: &[Color], at: &[f32]) -> Brush { let c: Vec<u32> = c.iter().map(|c| c.0).collect(); gp!(GdipSetLinePresetBlend self.0 => usize, c.as_ptr() => *const u32, at.as_ptr() => *const f32, c.len() as i32 => i32); self }
}

pub const FLAT: i32 = 0; pub const ROUND: i32 = 2; pub const TRIANGLE: i32 = 3;
impl Pen {
    pub fn new(c: Color, w: f32) -> Pen { let mut p = 0; gp!(GdipCreatePen1 c.0 => u32, w => f32, 0 => i32, &mut p => *mut usize); Pen(p) }
    pub fn cap(self, cap: i32) -> Pen { gp!(GdipSetPenStartCap self.0 => usize, cap => i32); gp!(GdipSetPenEndCap self.0 => usize, cap => i32); self }
    pub fn join(self) -> Pen { gp!(GdipSetPenLineJoin self.0 => usize, 2 => i32); self }
    pub fn soft(c: Color, w: f32) -> Pen { Pen::new(c, w).cap(ROUND).join() }
    pub fn dash(self, d: &[f32]) -> Pen { gp!(GdipSetPenDashArray self.0 => usize, d.as_ptr() => *const f32, d.len() as i32 => i32); self }
    pub fn dash_round(self) -> Pen { gp!(GdipSetPenDashCap197819 self.0 => usize, 2 => i32); self }
}

impl Matrix { pub fn new(a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) -> Matrix { let mut m = 0; gp!(GdipCreateMatrix2 a => f32, b => f32, c => f32, d => f32, x => f32, y => f32, &mut m => *mut usize); Matrix(m) } }

pub struct Font { font: usize, family: usize, pub size: f32, style: i32, pub ascent: f32 }
impl Font {
    /// `style`: 0 plain, 1 bold, 2 italic. A font this PC does not have becomes Segoe UI.
    pub fn new(face: &str, size: f32, style: i32) -> Font {
        for (face, style) in [(face, style), (face, style ^ 1), (face, style ^ 2), ("Segoe UI", style), ("Arial", style)] {
            let (mut family, mut font, mut up, mut em) = (0, 0, 0u16, 0u16);
            if gp!(GdipCreateFontFamilyFromName wide(face).as_ptr() => *const u16, 0 => usize, &mut family => *mut usize) != 0 { continue; }
            if gp!(GdipCreateFont family => usize, size => f32, style => i32, 2 => i32, &mut font => *mut usize) != 0 { gp!(GdipDeleteFontFamily family => usize); continue; }
            gp!(GdipGetCellAscent family => usize, style => i32, &mut up => *mut u16);
            gp!(GdipGetEmHeight family => usize, style => i32, &mut em => *mut u16);
            return Font { font, family, size, style, ascent: size * up as f32 / em.max(1) as f32 };
        }
        Font { font: 0, family: 0, size, style, ascent: size }
    }
}
impl Drop for Font { fn drop(&mut self) { if self.font != 0 { gp!(GdipDeleteFont self.font => usize); gp!(GdipDeleteFontFamily self.family => usize); } } }

/// Exact letter widths, no wrapping.
fn layout() -> usize {
    static L: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *L.get_or_init(|| {
        let (mut all, mut l, mut f) = (0, 0, 0);
        gp!(GdipStringFormatGetGenericTypographic &mut all => *mut usize);
        gp!(GdipCloneStringFormat all => usize, &mut l => *mut usize);
        gp!(GdipGetStringFormatFlags l => usize, &mut f => *mut i32);
        gp!(GdipSetStringFormatFlags l => usize, f | 0x1000 => i32);
        l
    })
}

/// Something to draw on.
pub struct Canvas(usize);
impl Drop for Canvas { fn drop(&mut self) { gp!(GdipDeleteGraphics self.0 => usize); } }
impl Canvas {
    pub fn on(dc: H) -> Canvas { let mut g = 0; gp!(GdipCreateFromHDC dc => H, &mut g => *mut usize); let c = Canvas(g); c.smooth(); c }
    pub fn over(p: &Picture) -> Canvas { let mut g = 0; gp!(GdipGetImageGraphicsContext p.0 => usize, &mut g => *mut usize); Canvas(g) }
    pub fn smooth(&self) { gp!(GdipSetSmoothingMode self.0 => usize, 4 => i32); }
    pub fn best(&self) { self.smooth(); self.offset(2); gp!(GdipSetTextRenderingHint self.0 => usize, 4 => i32); }
    pub fn offset(&self, m: i32) { gp!(GdipSetPixelOffsetMode self.0 => usize, m => i32); }
    pub fn clear(&self, c: Color) { gp!(GdipGraphicsClear self.0 => usize, c.0 => u32); }
    pub fn replacing(&self, on: bool) { gp!(GdipSetCompositingMode self.0 => usize, on as i32 => i32); }
    pub fn flush(&self) { gp!(GdipFlush self.0 => usize, 1 => i32); }

    pub fn save(&self) -> u32 { let mut s = 0; gp!(GdipSaveGraphics self.0 => usize, &mut s => *mut u32); s }
    pub fn restore(&self, s: u32) { gp!(GdipRestoreGraphics self.0 => usize, s => u32); }
    pub fn shift(&self, x: f32, y: f32) { gp!(GdipTranslateWorldTransform self.0 => usize, x => f32, y => f32, 0 => i32); }
    pub fn rotate(&self, by: f32) { gp!(GdipRotateWorldTransform self.0 => usize, by => f32, 0 => i32); }
    pub fn scale(&self, x: f32, y: f32) { gp!(GdipScaleWorldTransform self.0 => usize, x => f32, y => f32, 0 => i32); }
    pub fn multiply(&self, m: &Matrix) { gp!(GdipMultiplyWorldTransform self.0 => usize, m.0 => usize, 0 => i32); }
    pub fn plain(&self) { gp!(GdipResetWorldTransform self.0 => usize); }
    pub fn transform(&self) -> Matrix { let m = Matrix::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0); gp!(GdipGetWorldTransform self.0 => usize, m.0 => usize); m }
    pub fn set_transform(&self, m: &Matrix) { gp!(GdipSetWorldTransform self.0 => usize, m.0 => usize); }
    pub fn clip(&self, p: &Path) { gp!(GdipSetClipPath self.0 => usize, p.0 => usize, 1 => i32); }
    pub fn clip_rect(&self, x: f32, y: f32, w: f32, h: f32) { gp!(GdipSetClipRect self.0 => usize, x => f32, y => f32, w => f32, h => f32, 1 => i32); }

    pub fn fill(&self, b: &Brush, p: &Path) { gp!(GdipFillPath self.0 => usize, b.0 => usize, p.0 => usize); }
    pub fn fill_rect(&self, b: &Brush, x: f32, y: f32, w: f32, h: f32) { gp!(GdipFillRectangle self.0 => usize, b.0 => usize, x => f32, y => f32, w => f32, h => f32); }
    pub fn fill_ellipse(&self, b: &Brush, x: f32, y: f32, w: f32, h: f32) { gp!(GdipFillEllipse self.0 => usize, b.0 => usize, x => f32, y => f32, w => f32, h => f32); }
    pub fn fill_polygon(&self, b: &Brush, p: &[P]) { gp!(GdipFillPolygon self.0 => usize, b.0 => usize, p.as_ptr() => *const P, p.len() as i32 => i32, 0 => i32); }
    pub fn fill_blob(&self, b: &Brush, p: &[P]) { gp!(GdipFillClosedCurve2 self.0 => usize, b.0 => usize, p.as_ptr() => *const P, p.len() as i32 => i32, 0.5 => f32, 1 => i32); }
    #[allow(clippy::too_many_arguments)]
    pub fn fill_pie(&self, b: &Brush, x: f32, y: f32, w: f32, h: f32, from: f32, sweep: f32) { gp!(GdipFillPie self.0 => usize, b.0 => usize, x => f32, y => f32, w => f32, h => f32, from => f32, sweep => f32); }
    pub fn draw(&self, p: &Pen, path: &Path) { gp!(GdipDrawPath self.0 => usize, p.0 => usize, path.0 => usize); }
    pub fn draw_line(&self, p: &Pen, x: f32, y: f32, x2: f32, y2: f32) { gp!(GdipDrawLine self.0 => usize, p.0 => usize, x => f32, y => f32, x2 => f32, y2 => f32); }
    pub fn draw_lines(&self, p: &Pen, l: &[P]) { gp!(GdipDrawLines self.0 => usize, p.0 => usize, l.as_ptr() => *const P, l.len() as i32 => i32); }
    pub fn draw_curve(&self, p: &Pen, l: &[P]) { gp!(GdipDrawCurve self.0 => usize, p.0 => usize, l.as_ptr() => *const P, l.len() as i32 => i32); }
    pub fn draw_closed_curve(&self, p: &Pen, l: &[P]) { gp!(GdipDrawClosedCurve self.0 => usize, p.0 => usize, l.as_ptr() => *const P, l.len() as i32 => i32); }
    pub fn draw_polygon(&self, p: &Pen, l: &[P]) { gp!(GdipDrawPolygon self.0 => usize, p.0 => usize, l.as_ptr() => *const P, l.len() as i32 => i32); }
    pub fn draw_rect(&self, p: &Pen, x: f32, y: f32, w: f32, h: f32) { gp!(GdipDrawRectangle self.0 => usize, p.0 => usize, x => f32, y => f32, w => f32, h => f32); }
    pub fn draw_ellipse(&self, p: &Pen, x: f32, y: f32, w: f32, h: f32) { gp!(GdipDrawEllipse self.0 => usize, p.0 => usize, x => f32, y => f32, w => f32, h => f32); }
    #[allow(clippy::too_many_arguments)]
    pub fn draw_arc(&self, p: &Pen, x: f32, y: f32, w: f32, h: f32, from: f32, sweep: f32) { gp!(GdipDrawArc self.0 => usize, p.0 => usize, x => f32, y => f32, w => f32, h => f32, from => f32, sweep => f32); }

    pub fn width(&self, s: &str, f: &Font) -> f32 {
        let (w, mut r): (Vec<u16>, F4) = (s.encode_utf16().collect(), [0.0; 4]);
        gp!(GdipMeasureString self.0 => usize, w.as_ptr() => *const u16, w.len() as i32 => i32, f.font => usize, &[0.0; 4] => *const F4, layout() => usize, &mut r => *mut F4, null_mut() => *mut i32, null_mut() => *mut i32);
        r[2]
    }
    pub fn text(&self, s: &str, f: &Font, b: &Brush, x: f32, y: f32) {
        let w: Vec<u16> = s.encode_utf16().collect();
        gp!(GdipDrawString self.0 => usize, w.as_ptr() => *const u16, w.len() as i32 => i32, f.font => usize, &[x, y, 0.0, 0.0] => *const F4, layout() => usize, b.0 => usize);
    }
    pub fn picture(&self, p: &Picture, x: i32, y: i32, w: i32, h: i32) { gp!(GdipDrawImageRectI self.0 => usize, p.0 => usize, x => i32, y => i32, w => i32, h => i32); }
}

impl Picture {
    /// Pixels in memory with transparency, colours already multiplied by it. `bits` has to outlive the picture; null lets GDI+ keep them.
    pub fn new(w: i32, h: i32, bits: *mut u32) -> Picture { let mut p = 0; gp!(GdipCreateBitmapFromScan0 w => i32, h => i32, if bits.is_null() { 0 } else { w * 4 } => i32, 0xE200B => i32, bits => *mut u32, &mut p => *mut usize); Picture(p) }
}
