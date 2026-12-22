//! A coarse pixel-art canvas: 160 x 120 cells, each 4 x 4 screen pixels, drawn with exact
//! geometry and no smoothing, then copied to the screen a row at a time.

use crate::draw::BAYER_4X4;
use crate::font::{glyph_bitmap, ADVANCE, GLYPH_W};
use p8_core::FramebufferTarget;

pub const CELL: i32 = 4;
pub const W: i32 = 160;
pub const H: i32 = 120;
/// A cell that was never drawn, in a layer.
const CLEAR: u8 = 0xFF;

pub type Point = (f32, f32);

pub struct Canvas {
    cells: Vec<u8>,
    /// The box drawn in so far, `(left, top, right, bottom)`, so laying a small layer over
    /// another costs only its own size.
    used: (i32, i32, i32, i32),
}

impl Canvas {
    /// An opaque canvas filled with `color`.
    pub fn new(color: u8) -> Self {
        let used = if color == CLEAR { (W, H, 0, 0) } else { (0, 0, W, H) };
        Self { cells: vec![color; (W * H) as usize], used }
    }

    /// `(left, top, right, bottom)` of what has been drawn.
    pub fn bounds(&self) -> (i32, i32, i32, i32) {
        self.used
    }

    fn mark(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        let u = self.used;
        self.used = (u.0.min(left), u.1.min(top), u.2.max(right), u.3.max(bottom));
    }

    /// A see-through canvas, to be laid over another.
    pub fn layer() -> Self {
        Self::new(CLEAR)
    }

    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < W && y < H {
            self.cells[(y * W + x) as usize] = c;
            self.mark(x, y, x + 1, y + 1);
        }
    }

    /// Makes everything from row `y` down see-through again.
    pub fn clear_below(&mut self, y: i32) {
        let from = (y.clamp(0, H) * W) as usize;
        self.cells[from..].fill(CLEAR);
        self.used.3 = self.used.3.min(y);
    }

    pub fn get(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || y < 0 || x >= W || y >= H {
            return None;
        }
        Some(self.cells[(y * W + x) as usize]).filter(|&c| c != CLEAR)
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        let (from, to) = (x.max(0), (x + w).min(W));
        let (top, bottom) = (y.max(0), (y + h).min(H));
        if from >= to || top >= bottom {
            return;
        }
        self.mark(from, top, to, bottom);
        for row in top..bottom {
            self.cells[(row * W + from) as usize..(row * W + to) as usize].fill(c);
        }
    }

    /// `c` on `level` of every 16 cells of the rectangle, in an ordered pattern.
    pub fn dither(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8, level: u8) {
        for row in y.max(0)..(y + h).min(H) {
            for col in x.max(0)..(x + w).min(W) {
                if BAYER_4X4[(row % 4) as usize][(col % 4) as usize] < level {
                    self.put(col, row, c);
                }
            }
        }
    }

    /// Cells whose centres lie inside the contours; an inner contour makes a hole.
    pub fn poly(&mut self, contours: &[&[Point]], c: u8) {
        let ys = contours.iter().flat_map(|s| s.iter().map(|p| p.1));
        let top = ys.clone().fold(f32::MAX, f32::min).floor().max(0.0) as i32;
        let bottom = ys.fold(f32::MIN, f32::max).ceil().min(H as f32) as i32;
        let mut cuts = [0.0f32; 64];
        for y in top..bottom {
            let at = y as f32 + 0.5;
            let mut n = 0;
            for points in contours {
                let mut b = points[points.len() - 1];
                for &a in points.iter() {
                    if (a.1 > at) != (b.1 > at) && n < cuts.len() {
                        cuts[n] = (b.0 - a.0) * (at - a.1) / (b.1 - a.1) + a.0;
                        n += 1;
                    }
                    b = a;
                }
            }
            cuts[..n].sort_unstable_by(f32::total_cmp);
            for pair in cuts[..n].chunks_exact(2) {
                let from = (pair[0] - 0.5).ceil() as i32;
                let to = (pair[1] - 0.5).ceil() as i32;
                self.rect(from, y, to - from, 1, c);
            }
        }
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u8) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            let dy = (y as f32 + 0.5 - cy) / ry;
            if dy.abs() < 1.0 {
                let half = rx * (1.0 - dy * dy).sqrt();
                let from = (cx - half - 0.5).ceil() as i32;
                let to = (cx + half - 0.5).floor() as i32;
                self.rect(from, y, to - from + 1, 1, c);
            }
        }
    }

    /// A stroke `wide` cells thick.
    pub fn line(&mut self, a: Point, b: Point, wide: f32, c: u8) {
        let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i32;
        let half = wide / 2.0;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            if wide <= 1.0 {
                self.put(x.floor() as i32, y.floor() as i32, c);
            } else {
                self.ellipse(x, y, half, half, c);
            }
        }
    }

    /// Text in the app's 5 x 7 font, `scale` cells to a font pixel.
    pub fn text(&mut self, x: i32, y: i32, text: &str, c: u8, scale: i32) {
        for (n, ch) in text.chars().enumerate() {
            let left = x + n as i32 * ADVANCE * scale;
            for (ry, bits) in glyph_bitmap(ch).iter().enumerate() {
                for rx in 0..GLYPH_W {
                    if (bits >> (GLYPH_W - 1 - rx)) & 1 == 1 {
                        self.rect(left + rx * scale, y + ry as i32 * scale, scale, scale, c);
                    }
                }
            }
        }
    }

    /// Lays `layer` over this canvas, moved by `(dx, dy)`; `tint` paints it one colour.
    pub fn over(&mut self, layer: &Canvas, dx: i32, dy: i32, tint: Option<u8>) {
        self.lay(layer, dx, dy, tint, 16);
    }

    /// `color` on `level` of every 16 cells of the layer's shape, moved by `(dx, dy)`.
    pub fn stipple(&mut self, layer: &Canvas, dx: i32, dy: i32, color: u8, level: u8) {
        self.lay(layer, dx, dy, Some(color), level);
    }

    fn lay(&mut self, layer: &Canvas, dx: i32, dy: i32, tint: Option<u8>, level: u8) {
        let (left, top, right, bottom) = layer.used;
        for y in top..bottom {
            for x in left..right {
                let c = layer.cells[(y * W + x) as usize];
                let (tx, ty) = (x + dx, y + dy);
                if c != CLEAR && BAYER_4X4[ty.rem_euclid(4) as usize][tx.rem_euclid(4) as usize] < level {
                    self.put(tx, ty, tint.unwrap_or(c));
                }
            }
        }
    }

    /// A dithered oval, for light that fades into what is under it.
    pub fn glow(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u8, level: u8) {
        let mut layer = Canvas::layer();
        layer.ellipse(cx, cy, rx, ry, c);
        self.stipple(&layer, 0, 0, c, level);
    }

    /// Lays `layer` over this canvas with a one-cell rim of `rim` round it.
    pub fn over_rimmed(&mut self, layer: &Canvas, dx: i32, dy: i32, rim: u8) {
        for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            self.over(layer, dx + ox, dy + oy, Some(rim));
        }
        self.over(layer, dx, dy, None);
    }

    /// Copies the canvas to the screen, shifted by `shake` cells for impacts.
    pub fn present(&self, fb: &mut dyn FramebufferTarget, shake: (i32, i32)) {
        let mut line = [0u8; (W * CELL) as usize];
        for y in 0..H {
            let source = ((y - shake.1).clamp(0, H - 1) * W) as usize;
            for x in 0..W {
                let c = self.cells[source + (x - shake.0).clamp(0, W - 1) as usize];
                let at = (x * CELL) as usize;
                line[at..at + CELL as usize].fill(if c == CLEAR { 0 } else { c });
            }
            for sub in 0..CELL {
                fb.blit(0, y * CELL + sub, &line);
            }
        }
    }
}

/// A repeatable pseudo-random number in 0.0..1.0, so every run draws the same sparks.
pub fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 13;
    (x % 10_000) as f32 / 10_000.0
}
