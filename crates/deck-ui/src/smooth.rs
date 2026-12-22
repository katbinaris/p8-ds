//! Smooth-edged shapes in the indexed palette. A pixel the edge only partly covers takes the
//! palette colour nearest to the mix of the shape and what is under it, so circles read as
//! round without new colours.

use crate::layout::Rect;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;
use p8_core::{ColorLut, FramebufferTarget, PaletteIndex, PALETTE, PALETTE_RETRO_CREAM};

/// Samples per pixel side on an edge.
const GRID: usize = 4;

/// The palette index nearest to `under` covered by `over` in `covered` of `GRID * GRID`
/// samples, for every case in one palette. Looked up: searching the palette at every edge
/// pixel is slow. Each theme's table is built once, when first drawn with.
fn blend_table(palette: &ColorLut) -> &'static [PaletteIndex] {
    static GREY: OnceLock<Vec<PaletteIndex>> = OnceLock::new();
    static CREAM: OnceLock<Vec<PaletteIndex>> = OnceLock::new();
    let (cache, of) = if *palette == PALETTE_RETRO_CREAM { (&CREAM, &PALETTE_RETRO_CREAM) } else { (&GREY, &PALETTE) };
    cache.get_or_init(|| {
        (0..16 * 16 * STEPS)
            .map(|i| mix(of, PaletteIndex::new((i / STEPS / 16) as u8), (i / STEPS % 16) as u8, (i % STEPS) as f32 / (GRID * GRID) as f32))
            .collect()
    })
}

const STEPS: usize = GRID * GRID + 1;

/// The palette index nearest to `under` covered by `over` to the fraction `cover`.
fn mix(palette: &ColorLut, under: PaletteIndex, over: u8, cover: f32) -> PaletteIndex {
    let (a, b) = (palette[under.index()], palette[usize::from(over & 15)]);
    let want: [f32; 3] = std::array::from_fn(|i| f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * cover);
    let distance = |i: &usize| -> f32 { (0..3).map(|c| (f32::from(palette[*i][c]) - want[c]).powi(2)).sum() };
    // The recording red and the motion amber are never picked as a blend for other colours.
    let own = [PaletteIndex::REC.index(), PaletteIndex::MOTION.index()];
    let usable = |i: &usize| !own.contains(i) || under.index() == *i || usize::from(over & 15) == *i;
    let best = (0..16).filter(usable).min_by(|a, b| distance(a).total_cmp(&distance(b))).unwrap_or(0);
    PaletteIndex::new(best as u8)
}

/// Paints a shape around the pixel `(cx, cy)`. `inside` takes an offset from it, and `color`
/// the screen position. The shape must lie within `reach` and be at least 1.5 px thick.
pub fn paint(
    fb: &mut dyn FramebufferTarget,
    (cx, cy): (i32, i32),
    reach: f32,
    inside: impl Fn(f32, f32) -> bool,
    color: impl Fn(i32, i32) -> u8,
) {
    let n = reach.ceil() as i32 + 1;
    for dy in -n..=n {
        for dx in -n..=n {
            let (x, y) = (dx as f32, dy as f32);
            // Centre and corners agree: the pixel is not on an edge.
            let probes = [(0.0, 0.0), (-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)];
            let hits = probes.iter().filter(|p| inside(x + p.0, y + p.1)).count();
            if hits == 0 {
                continue;
            }
            let (px, py) = (cx + dx, cy + dy);
            let paint = color(px, py);
            if hits == probes.len() {
                fb.set_pixel(px, py, PaletteIndex::new(paint));
                continue;
            }
            let step = |i: usize| (i as f32 + 0.5) / GRID as f32 - 0.5;
            let covered = (0..GRID * GRID).filter(|i| inside(x + step(i % GRID), y + step(i / GRID))).count();
            if covered > 0 {
                let under = fb.get_pixel(px, py);
                let mixed = mix(fb.palette(), under, paint, covered as f32 / (GRID * GRID) as f32);
                fb.set_pixel(px, py, mixed);
            }
        }
    }
}

/// A filled circle of radius `r`.
pub fn disc(fb: &mut dyn FramebufferTarget, at: (i32, i32), r: f32, color: impl Fn(i32, i32) -> u8) {
    paint(fb, at, r, |x, y| x * x + y * y <= r * r, color);
}

/// Whether a point, from the top left of a `w` x `h` box with corner radius `r`, is in it.
fn in_box(x: f32, y: f32, w: f32, h: f32, r: f32) -> bool {
    if x < 0.0 || y < 0.0 || x > w || y > h {
        return false;
    }
    let dx = (r - x).max(x - (w - r)).max(0.0);
    let dy = (r - y).max(y - (h - r)).max(0.0);
    dx * dx + dy * dy <= r * r
}

/// A rounded rectangle, filled when `ring` is 0, else an outline `ring` px thick. Only the
/// corner squares are sampled, the rest is plain fills: the device draws slowly.
pub fn rounded(fb: &mut dyn FramebufferTarget, rect: Rect, color: PaletteIndex, radius: i32, ring: i32) {
    if rect.w <= 0 || rect.h <= 0 {
        return;
    }
    let r = radius.min(rect.w / 2).min(rect.h / 2).clamp(0, MAX_RADIUS as i32);
    let Rect { x, y, w, h } = rect;
    if ring == 0 {
        fb.fill(x + r, y, w - 2 * r, h, color);
        fb.fill(x, y + r, r, h - 2 * r, color);
        fb.fill(x + w - r, y + r, r, h - 2 * r, color);
    } else {
        fb.fill(x + r, y, w - 2 * r, ring, color);
        fb.fill(x + r, y + h - ring, w - 2 * r, ring, color);
        fb.fill(x, y + r, ring, h - 2 * r, color);
        fb.fill(x + w - ring, y + r, ring, h - 2 * r, color);
    }
    let mut table = [0u8; MAX_RADIUS * MAX_RADIUS];
    let corner = corner(r, ring, &mut table);
    let blends = blend_table(fb.palette());
    for dy in 0..r {
        for dx in 0..r {
            let covered = usize::from(corner[(dy * r + dx) as usize]);
            if covered == 0 {
                continue;
            }
            for (sx, sy) in [(x + dx, y + dy), (x + w - 1 - dx, y + dy), (x + dx, y + h - 1 - dy), (x + w - 1 - dx, y + h - 1 - dy)] {
                let paint = if covered == GRID * GRID { color } else { blends[(fb.get_pixel(sx, sy).index() * 16 + color.index()) * STEPS + covered] };
                fb.set_pixel(sx, sy, paint);
            }
        }
    }
}

/// The largest corner radius `rounded` draws.
const MAX_RADIUS: usize = 16;

/// Samples covered in each pixel of the top left corner; the other three mirror it. Each
/// shape is worked out once per thread.
fn corner(r: i32, ring: i32, out: &mut [u8; MAX_RADIUS * MAX_RADIUS]) -> &[u8] {
    thread_local! {
        static CACHE: RefCell<HashMap<(i32, i32), [u8; MAX_RADIUS * MAX_RADIUS]>> = RefCell::default();
    }
    *out = CACHE.with(|cache| {
        *cache.borrow_mut().entry((r, ring)).or_insert_with(|| {
            let (size, t) = (r as f32, ring as f32);
            let mut table = [0u8; MAX_RADIUS * MAX_RADIUS];
            for i in 0..(r * r) as usize {
                let (dx, dy) = (i as i32 % r, i as i32 / r);
                table[i] = (0..GRID * GRID)
                    .filter(|s| {
                        let px = dx as f32 + ((s % GRID) as f32 + 0.5) / GRID as f32;
                        let py = dy as f32 + ((s / GRID) as f32 + 0.5) / GRID as f32;
                        let hole = ring > 0 && in_box(px - t, py - t, 2.0 * size, 2.0 * size, (size - t).max(0.0));
                        in_box(px, py, 2.0 * size, 2.0 * size, size) && !hole
                    })
                    .count() as u8;
            }
            table
        })
    });
    &out[..]
}
