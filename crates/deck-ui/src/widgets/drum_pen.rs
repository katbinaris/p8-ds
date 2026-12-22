//! The drawing surface of the drum pictures: polygons and pixel lines on a 3 px grid, in a
//! 100 x 100 box. Shapes are filled by spans and kept in bit masks, as the handheld draws
//! slowly.

use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub(super) const CELL: i32 = 3;
/// The most cells across.
const MOST: usize = 96;
/// The most corners a polygon has.
const CORNERS: usize = 128;
pub type P = (f32, f32);

pub fn arc(cx: f32, cy: f32, rx: f32, ry: f32, shear: f32, from: f32, to: f32) -> Vec<P> {
    (0..=48).map(|i| {
        let a = (from + (to - from) * i as f32 / 48.0) * std::f32::consts::TAU;
        (cx + rx * a.cos(), cy + ry * a.sin() + shear * a.cos())
    }).collect()
}
pub fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<P> { arc(cx, cy, rx, ry, 0.0, 0.0, 1.0) }


/// Drawing in a 100 x 100 box onto a grid of `n` x `n` cells.
pub struct Pen<'a> {
    fb: &'a mut dyn FramebufferTarget,
    x: i32,
    y: i32,
    n: i32,
}

impl<'a> Pen<'a> {
    /// The largest grid that fits `rect`, centred in it.
    pub fn new(fb: &'a mut dyn FramebufferTarget, rect: Rect) -> Self {
        let n = (rect.w.min(rect.h) / CELL).min(MOST as i32);
        Self { fb, x: rect.x + (rect.w - n * CELL) / 2, y: rect.y + (rect.h - n * CELL) / 2, n }
    }

    /// `wide` cells of one row, from `(x, y)`.
    fn run(&mut self, x: i32, y: i32, wide: i32, c: u8) {
        let (from, to) = (x.max(0), (x + wide).min(self.n));
        if y >= 0 && y < self.n && to > from {
            self.fb.fill(self.x + from * CELL, self.y + y * CELL, (to - from) * CELL, CELL, PaletteIndex::new(c));
        }
    }

    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        self.run(x, y, 1, c);
    }

    pub fn cell(&self, p: P) -> (i32, i32) {
        let k = self.n as f32 / 100.0;
        ((p.0 * k).floor() as i32, (p.1 * k).floor() as i32)
    }

    /// Which cells' centres lie in the polygon, a row of bits each.
    fn mask(&self, pts: &[P]) -> [u128; MOST] {
        let k = self.n as f32 / 100.0;
        let mut mask = [0u128; MOST];
        for (y, row) in mask.iter_mut().enumerate().take(self.n as usize) {
            let at = (y as f32 + 0.5) / k;
            let mut cuts = [0.0f32; CORNERS];
            let mut count = 0;
            let mut before = pts.len() - 1;
            for (i, &(ax, ay)) in pts.iter().enumerate() {
                let (bx, by) = pts[before];
                before = i;
                if (ay > at) != (by > at) && count < CORNERS {
                    cuts[count] = (bx - ax) * (at - ay) / (by - ay) + ax;
                    count += 1;
                }
            }
            cuts[..count].sort_unstable_by(f32::total_cmp);
            for pair in cuts[..count].chunks_exact(2) {
                let from = (pair[0] * k - 0.5).ceil().clamp(0.0, self.n as f32) as u32;
                let to = (pair[1] * k - 0.5).ceil().clamp(0.0, self.n as f32) as u32;
                if to > from {
                    *row |= ((1u128 << (to - from)) - 1) << from;
                }
            }
        }
        mask
    }

    /// Colours the polygon; `shade` gets the cell. `ink` rings it with a clean one-cell line.
    pub fn area(&mut self, pts: &[P], shade: impl Fn(i32, i32) -> u8, ink: Option<u8>) {
        let m = self.mask(pts);
        for y in 0..self.n as usize {
            let row = m[y];
            if row == 0 {
                continue;
            }
            let above = if y > 0 { m[y - 1] } else { 0 };
            let below = if y + 1 < MOST { m[y + 1] } else { 0 };
            let inside = row & (row << 1) & (row >> 1) & above & below;
            // Neighbouring cells of one colour are filled together.
            let (mut start, mut color) = (0i32, None);
            for x in row.trailing_zeros()..=128 - row.leading_zeros() {
                let next = (x < 128 && row >> x & 1 == 1).then(|| match ink {
                    Some(c) if inside >> x & 1 == 0 => c,
                    _ => shade(x as i32, y as i32),
                });
                if next != color {
                    if let Some(c) = color {
                        self.run(start, y as i32, x as i32 - start, c);
                    }
                    (start, color) = (x as i32, next);
                }
            }
        }
    }

    pub fn solid(&mut self, pts: &[P], fill: u8, ink: u8) { self.area(pts, |_, _| fill, Some(ink)); }
    /// Light, middle and dark from left to right across `from..to`, dithered where they meet.
    pub fn lit(&mut self, pts: &[P], from: f32, to: f32, ramp: [u8; 3], ink: Option<u8>) {
        let k = self.n as f32 / 100.0;
        let (a, w) = (from * k, ((to - from) * k).max(1.0));
        self.area(pts, |x, y| {
            let u = (x as f32 - a) / w;
            let even = (x + y) % 2 == 0;
            match u {
                u if u < 0.22 => ramp[0],
                u if u < 0.30 => if even { ramp[0] } else { ramp[1] },
                u if u < 0.66 => ramp[1],
                u if u < 0.76 => if even { ramp[1] } else { ramp[2] },
                _ => ramp[2],
            }
        }, ink);
    }
    /// A pixel line `w` cells thick, without doubled corners.
    pub fn line(&mut self, pts: &[P], w: i32, c: u8) {
        let mut cells: Vec<(i32, i32)> = Vec::new();
        for pair in pts.windows(2) {
            let ((mut x, mut y), (x1, y1)) = (self.cell(pair[0]), self.cell(pair[1]));
            let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
            let (sx, sy) = (if x < x1 { 1 } else { -1 }, if y < y1 { 1 } else { -1 });
            let mut e = dx + dy;
            loop {
                if cells.last() != Some(&(x, y)) { cells.push((x, y)); }
                if x == x1 && y == y1 { break; }
                let e2 = 2 * e;
                if e2 >= dy { e += dy; x += sx; }
                if e2 <= dx { e += dx; y += sy; }
            }
        }
        let mut i = 1;
        while i + 1 < cells.len() {
            let (a, b) = (cells[i - 1], cells[i + 1]);
            if (a.0 - b.0).abs() == 1 && (a.1 - b.1).abs() == 1 { cells.remove(i); }
            i += 1;
        }
        for (x, y) in cells { for dx in 0..w { for dy in 0..w { self.put(x + dx, y + dy, c); } } }
    }
    /// A round blob, `r` cells.
    pub fn blob(&mut self, at: P, r: i32, c: u8, shine: u8) {
        let (cx, cy) = self.cell(at);
        for y in -r..=r { for x in -r..=r { if x * x + y * y <= r * r + r - 1 { self.put(cx + x, cy + y, c); } } }
        self.put(cx - r / 2, cy - r / 2, shine);
    }
}

