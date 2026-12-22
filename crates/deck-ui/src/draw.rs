use crate::font::{glyph_bitmap, ADVANCE, GLYPH_W};
use crate::layout::Rect;
use crate::smooth::rounded;
use crate::tokens::{TALL_ADVANCE, TALL_ROW};
use p8_core::{FramebufferTarget, PaletteIndex};

pub(crate) const BAYER_4X4: [[u8; 4]; 4] = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
];

pub fn fill_rect(fb: &mut dyn FramebufferTarget, rect: Rect, color: PaletteIndex) {
    fb.fill(rect.x, rect.y, rect.w, rect.h, color);
}

pub fn fill_rect_dithered(
    fb: &mut dyn FramebufferTarget,
    rect: Rect,
    a: PaletteIndex,
    b: PaletteIndex,
    threshold: u8,
) {
    for y in rect.y..(rect.y + rect.h) {
        for x in rect.x..(rect.x + rect.w) {
            let m = BAYER_4X4[(y.rem_euclid(4)) as usize][(x.rem_euclid(4)) as usize];
            fb.set_pixel(x, y, if m < threshold { a } else { b });
        }
    }
}

pub fn draw_rect(fb: &mut dyn FramebufferTarget, rect: Rect, color: PaletteIndex) {
    if rect.w <= 0 || rect.h <= 0 {
        return;
    }
    let x1 = rect.x + rect.w - 1;
    let y1 = rect.y + rect.h - 1;
    for x in rect.x..=x1 {
        fb.set_pixel(x, rect.y, color);
        fb.set_pixel(x, y1, color);
    }
    for y in rect.y..=y1 {
        fb.set_pixel(rect.x, y, color);
        fb.set_pixel(x1, y, color);
    }
}

pub fn draw_line(fb: &mut dyn FramebufferTarget, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: PaletteIndex) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        fb.set_pixel(x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

pub fn draw_circle(fb: &mut dyn FramebufferTarget, cx: i32, cy: i32, radius: i32, color: PaletteIndex) {
    let mut x = radius;
    let mut y = 0;
    let mut err = 0;
    while x >= y {
        fb.set_pixel(cx + x, cy + y, color);
        fb.set_pixel(cx + y, cy + x, color);
        fb.set_pixel(cx - y, cy + x, color);
        fb.set_pixel(cx - x, cy + y, color);
        fb.set_pixel(cx - x, cy - y, color);
        fb.set_pixel(cx - y, cy - x, color);
        fb.set_pixel(cx + y, cy - x, color);
        fb.set_pixel(cx + x, cy - y, color);
        y += 1;
        err += 1 + 2 * y;
        if 2 * (err - x) + 1 > 0 {
            x -= 1;
            err += 1 - 2 * x;
        }
    }
}

pub fn draw_text(fb: &mut dyn FramebufferTarget, mut x: i32, y: i32, text: &str, color: PaletteIndex) {
    for ch in text.chars() {
        for (ry, row_bits) in glyph_bitmap(ch).iter().enumerate() {
            for rx in 0..GLYPH_W {
                if (row_bits >> (GLYPH_W - 1 - rx)) & 1 == 1 {
                    fb.set_pixel(x + rx, y + ry as i32, color);
                }
            }
        }
        x += ADVANCE;
    }
}

/// A ring of every pixel whose centre lies between `r_in` and `r_out` from `(cx, cy)`.
/// Distance is measured per pixel, so the ring is round and has no gaps at any size.
pub fn fill_annulus(fb: &mut dyn FramebufferTarget, cx: i32, cy: i32, r_in: f32, r_out: f32, color: PaletteIndex) {
    let reach = r_out.ceil() as i32;
    let (in2, out2) = (r_in * r_in, r_out * r_out);
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let d2 = (dx * dx + dy * dy) as f32;
            if d2 >= in2 && d2 < out2 {
                fb.set_pixel(cx + dx, cy + dy, color);
            }
        }
    }
}

/// A straight stroke `width` pixels wide with flat ends, from `(x0, y0)` to `(x1, y1)`.
pub fn thick_line(fb: &mut dyn FramebufferTarget, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: PaletteIndex) {
    let half = width / 2.0;
    let (vx, vy) = (x1 - x0, y1 - y0);
    let len2 = (vx * vx + vy * vy).max(1e-6);
    let (lo_x, hi_x) = ((x0.min(x1) - half).floor() as i32, (x0.max(x1) + half).ceil() as i32);
    let (lo_y, hi_y) = ((y0.min(y1) - half).floor() as i32, (y0.max(y1) + half).ceil() as i32);
    for y in lo_y..=hi_y {
        for x in lo_x..=hi_x {
            let (px, py) = (x as f32 - x0, y as f32 - y0);
            let t = (px * vx + py * vy) / len2;
            if !(0.0..=1.0).contains(&t) {
                continue;
            }
            let (ex, ey) = (px - t * vx, py - t * vy);
            if ex * ex + ey * ey <= half * half {
                fb.set_pixel(x, y, color);
            }
        }
    }
}

/// Text with every font pixel drawn as a `scale` x `scale` block, so large text stays a
/// crisp pixel font rather than a smoothed outline.
pub fn draw_text_scaled(fb: &mut dyn FramebufferTarget, x: i32, y: i32, text: &str, color: PaletteIndex, scale: i32) {
    for (n, ch) in text.chars().enumerate() {
        let left = x + n as i32 * ADVANCE * scale;
        for (ry, row_bits) in glyph_bitmap(ch).iter().enumerate() {
            for rx in 0..GLYPH_W {
                if (row_bits >> (GLYPH_W - 1 - rx)) & 1 == 1 {
                    fill_rect(fb, Rect::new(left + rx * scale, y + ry as i32 * scale, scale, scale), color);
                }
            }
        }
    }
}

/// Width of `text` as drawn by `draw_text_tall`.
pub fn tall_width(text: &str) -> i32 {
    (text.chars().count() as i32 * TALL_ADVANCE - (TALL_ADVANCE - GLYPH_W - 1)).max(0)
}

/// The small screen's readable size, 6 x 14 by default: each font pixel is `TALL_ROW` tall
/// and, where it does not close a gap, 2 px wide. Twice the height and bold, but little wider than `draw_text`.
pub fn draw_text_tall(fb: &mut dyn FramebufferTarget, x: i32, y: i32, text: &str, color: PaletteIndex) {
    for (n, ch) in text.chars().enumerate() {
        let left = x + n as i32 * TALL_ADVANCE;
        for (ry, row_bits) in glyph_bitmap(ch).iter().enumerate() {
            let lit = |rx: i32| rx < GLYPH_W && (row_bits >> (GLYPH_W - 1 - rx)) & 1 == 1;
            for rx in (0..GLYPH_W).filter(|&rx| lit(rx)) {
                // Bold, unless that would close the one-pixel gap inside an M or a W.
                let width = if !lit(rx + 1) && lit(rx + 2) { 1 } else { 2 };
                fill_rect(fb, Rect::new(left + rx, y + TALL_ROW * ry as i32, width, TALL_ROW), color);
            }
        }
    }
}

/// Corner radius of keys, cells, chips and outlines; the usual gap between neighbouring
/// cells; and the depth of the darker lip under a raised step.
pub use crate::tokens::{GAP, KEY_LIP, RADIUS};

/// A filled rectangle with rounded corners.
pub fn fill_soft_rect(fb: &mut dyn FramebufferTarget, rect: Rect, color: PaletteIndex) {
    if rect.w < 3 || rect.h < 3 {
        return fill_rect(fb, rect, color);
    }
    rounded(fb, rect, color, RADIUS, 0);
}

/// A 1 px outline with rounded corners.
pub fn draw_soft_rect(fb: &mut dyn FramebufferTarget, rect: Rect, color: PaletteIndex) {
    if rect.w < 3 || rect.h < 3 {
        return draw_rect(fb, rect, color);
    }
    rounded(fb, rect, color, RADIUS, 1);
}

/// The 2 px ring round a focused cell. One ring, so no holes open between two outlines.
pub fn focus_ring(fb: &mut dyn FramebufferTarget, cell: Rect, color: PaletteIndex) {
    rounded(fb, cell.inset(-1), color, RADIUS + 1, crate::tokens::RING_W);
}
