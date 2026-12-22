//! Sources drawn as clouds of small square pixels, one lane each along a shared position
//! axis, seen from a turnable viewpoint. Greys carry density; amber marks the window of the
//! active lane.

use super::cloud_hits::Hits;
use super::cloud_view::Projection;
use crate::draw::{draw_line, draw_text, fill_rect};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// One pixel of the cloud, including its 1 px gap.
const PIXEL: i32 = 4;
/// Palette greys, dim to white.
const GREYS: [u8; 9] = [8, 2, 9, 3, 10, 4, 11, 5, 15];
/// The same climb in amber.
const AMBERS: [u8; 7] = [12, 12, 7, 7, 6, 6, 15];
/// Points scattered per lane in the cloud shape.
const POINTS: u32 = 4500;
/// Bands a lane is split into in the harmonics shape.
const BANDS: usize = 6;

pub struct CloudLane<'a> {
    /// `rows * cols` heights, 0.0..=1.0, highest harmonic first.
    pub heights: &'a [f32],
    pub cols: usize,
    pub rows: usize,
    /// Scrub head position along the lane, 0.0..=1.0.
    pub head: f32,
    /// Full width of the window around the head, as a fraction. Wraps at the ends.
    pub window: f32,
    /// `(position, brightness)` of recent triggers, both 0.0..=1.0.
    pub marks: &'a [(f32, f32)],
    /// How far along the lane one trigger reads, and how long that takes in seconds.
    pub travel: f32,
    pub travel_secs: f32,
    pub label: &'a str,
    pub active: bool,
}

impl CloudLane<'_> {
    fn height(&self, row: usize, u: f32) -> f32 {
        let col = ((u * self.cols as f32) as usize).min(self.cols.saturating_sub(1));
        self.heights.get(row * self.cols + col).copied().unwrap_or(0.0)
    }

    /// Overall level at `u`, for the thickness of the cloud.
    fn level(&self, u: f32) -> f32 {
        let sum: f32 = (0..self.rows).map(|row| self.height(row, u)).sum();
        sum / self.rows.max(1) as f32
    }

    fn inside(&self, u: f32) -> bool {
        let gap = (u - self.head).abs();
        gap.min(1.0 - gap) <= self.window.clamp(0.0, 1.0) / 2.0
    }

    /// The palette index for a shade at `u`: amber in the active window, dimmer elsewhere.
    /// `light` from a trigger lifts it, up to white.
    fn ink(&self, u: f32, shade: f32, light: f32) -> u8 {
        if light > 0.75 {
            return 15;
        } else if light > 0.4 && self.active {
            return 15;
        }
        let inside = self.inside(u);
        let ramp: &[u8] = if inside && self.active { &AMBERS } else { &GREYS };
        let dim = if self.active { 1.0 } else if inside { 0.8 } else { 0.55 };
        let shade = (shade.clamp(0.0, 1.0) * dim + light * 0.8).min(1.0);
        ramp[(shade * (ramp.len() - 1) as f32).round() as usize]
    }
}

pub struct PixelCloud<'a> {
    pub lanes: &'a [CloudLane<'a>],
    /// Turn about the vertical axis and elevation of the viewpoint, in degrees.
    pub yaw: f32,
    pub tilt: f32,
    /// Stacked bands per harmonic instead of one cloud per lane.
    pub harmonics: bool,
    /// Loudness now, 0.0..=1.0. The clouds swell with it.
    pub energy: f32,
    /// Seconds, always advancing.
    pub time: f32,
}

/// A fixed pseudo-random value in 0.0..1.0 for three integers.
fn noise(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

/// Slices a lane is cut into for the shapes that change slowly along it.
const SLICES: usize = 128;

/// Where one point of a lane's scatter sits; these never change.
#[derive(Copy, Clone)]
struct Point {
    u: f32,
    cos: f32,
    sin: f32,
    core: f32,
}

thread_local! {
    static SCATTER: std::cell::RefCell<Vec<std::rc::Rc<Vec<Point>>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The fixed scatter of lane `seed`, worked out the first time it is wanted.
fn scatter(seed: u32) -> std::rc::Rc<Vec<Point>> {
    SCATTER.with(|all| {
        let mut all = all.borrow_mut();
        while all.len() <= seed as usize {
            let lane = all.len() as u32;
            let points = (0..POINTS)
                .map(|i| {
                    let (sin, cos) = (noise(i, 2, lane) * std::f32::consts::TAU).sin_cos();
                    let far = if noise(i, 4, lane) > 0.94 { 1.5 } else { 1.0 };
                    Point { u: noise(i, 1, lane), cos, sin, core: noise(i, 3, lane).powf(0.85) * far }
                })
                .collect();
            all.push(std::rc::Rc::new(points));
        }
        all[seed as usize].clone()
    })
}

/// Fades the ends of a lane.
fn ends(u: f32) -> f32 {
    (0.25 + u * 6.0).min(0.25 + (1.0 - u) * 6.0).min(1.0)
}

fn dot(fb: &mut dyn FramebufferTarget, clip: Rect, (x, y): (f32, f32), color: u8) {
    let x = (x as i32).div_euclid(PIXEL) * PIXEL;
    let y = (y as i32).div_euclid(PIXEL) * PIXEL;
    if x >= clip.x && y >= clip.y && x + PIXEL <= clip.x + clip.w && y + PIXEL <= clip.y + clip.h {
        fill_rect(fb, Rect::new(x, y, PIXEL - 1, PIXEL - 1), PaletteIndex::new(color));
    }
}

impl PixelCloud<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if self.lanes.is_empty() || rect.w < 80 || rect.h < 60 {
            return;
        }
        let view = Projection::fit(self.yaw, self.tilt, rect);
        let count = self.lanes.len() as f32;
        let width = 1.0 / count;
        let mut line = |a: (f32, f32), b: (f32, f32), color: u8| {
            let (a, b) = (view.point(a.0, a.1, 0.0), view.point(b.0, b.1, 0.0));
            draw_line(fb, a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, PaletteIndex::new(color));
        };
        for i in 0..=10 {
            line((i as f32 / 10.0, 0.0), (i as f32 / 10.0, 1.0), 8);
        }
        for i in 0..=self.lanes.len() {
            line((0.0, i as f32 * width), (1.0, i as f32 * width), 9);
        }

        // Far lanes first, so near ones cover them.
        let mid = |i: usize| (i as f32 + 0.5) * width;
        let mut order: Vec<usize> = (0..self.lanes.len()).collect();
        order.sort_by(|&a, &b| view.depth(0.5, mid(b)).total_cmp(&view.depth(0.5, mid(a))));
        for &i in &order {
            let lane = &self.lanes[i];
            let hits = Hits::new(lane.marks, lane.travel, lane.travel_secs);
            if self.harmonics {
                self.bands(fb, rect, &view, lane, &hits, mid(i), width);
            } else {
                self.cloud(fb, rect, &view, lane, &hits, i as u32, mid(i), width);
            }
        }
        for i in order {
            frame(fb, &view, &self.lanes[i], mid(i), width);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn cloud(&self, fb: &mut dyn FramebufferTarget, rect: Rect, view: &Projection, lane: &CloudLane, hits: &Hits, seed: u32, mid: f32, width: f32) {
        let (cols, rows) = ((rect.w / PIXEL + 2) as usize, (rect.h / PIXEL + 2) as usize);
        // Per screen cell: summed density, the position of its last point and its light.
        let mut cells = vec![(0.0f32, 0.0f32, 0.0f32); cols * rows];
        let swell = 0.9 + 0.3 * self.energy.clamp(0.0, 1.0);
        // The slow shapes along the lane are worked out per slice, not per point.
        let slices: [(f32, (f32, f32)); SLICES] = std::array::from_fn(|i| {
            let u = (i as f32 + 0.5) / SLICES as f32;
            // Lumps that drift slowly, so a steady source still has some shape.
            let wobble = 1.0 + 0.22 * (u * 9.0 + 1.0).sin() * (u * 3.3).sin()
                + 0.14 * (u * 23.0 + self.time * 0.7).sin();
            let size = (lane.level(u).powf(1.4) * 1.6 * wobble * swell).clamp(0.08, 1.0) * ends(u);
            (size, ((self.time * 0.5 + u * 5.0).sin() * 0.6).sin_cos())
        });
        for point in scatter(seed).iter() {
            let Point { u, cos, sin, core } = *point;
            let (size, (turn_sin, turn_cos)) = slices[((u * SLICES as f32) as usize).min(SLICES - 1)];
            let (push, light) = hits.at(u);
            let radius = core * (1.0 + push);
            // The point's own angle, turned by the slice's drift.
            let across = (cos * turn_cos - sin * turn_sin) * radius * size;
            let up = (sin * turn_cos + cos * turn_sin) * radius * size;
            let w = mid + across * 0.68 * width;
            let (x, y) = view.point(u, w, 34.0 + up * 48.0);
            let (cx, cy) = ((x as i32 - rect.x) / PIXEL, (y as i32 - rect.y) / PIXEL);
            if cx >= 0 && cy >= 0 && (cx as usize) < cols && (cy as usize) < rows {
                let cell = &mut cells[cy as usize * cols + cx as usize];
                // Density goes by the unpushed radius, so a swell does not dim the cloud.
                cell.0 += (1.1 - core * 0.7).max(0.12) * 0.13;
                cell.1 = u;
                cell.2 = cell.2.max(light);
            }
        }
        for (n, &(density, u, light)) in cells.iter().enumerate() {
            if density <= 0.0 {
                continue;
            }
            let (cx, cy) = (n % cols, n / cols);
            let grain = (noise(cx as u32, cy as u32, 7) - 0.5) * 0.18;
            let at = (rect.x + cx as i32 * PIXEL + 1, rect.y + cy as i32 * PIXEL + 1);
            dot(fb, rect, (at.0 as f32, at.1 as f32), lane.ink(u, density.powf(0.8) * 0.7 + grain, light));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn bands(&self, fb: &mut dyn FramebufferTarget, rect: Rect, view: &Projection, lane: &CloudLane, hits: &Hits, mid: f32, width: f32) {
        let steps = 126;
        let per_band = (lane.rows / BANDS).max(1);
        let mut points = Vec::with_capacity(steps * BANDS * 8);
        for band in 0..BANDS {
            // Band 0 is the front one and holds the lowest harmonics.
            let last = lane.rows.saturating_sub(band * per_band);
            let w = mid + ((band as f32 + 0.5) / BANDS as f32 - 0.5) * width * 0.8;
            for c in 0..steps {
                let u = c as f32 / (steps - 1) as f32;
                let rows = last.saturating_sub(per_band)..last;
                let level = rows.map(|row| lane.height(row, u)).sum::<f32>() / per_band as f32;
                let wave = 1.0 + 0.12 * (u * 17.0 - self.time * 4.0 + band as f32).sin();
                let (push, light) = hits.at(u);
                let top = level * wave * (1.0 + push * 0.5) * (38.0 + 14.0 * self.energy.clamp(0.0, 1.0)) * ends(u);
                let mut h = 0.0;
                while h <= top {
                    let part = h / top.max(1.0);
                    let cap = h + PIXEL as f32 > top;
                    if cap || noise(c as u32, band as u32, h as u32) <= 0.25 + part * 0.7 {
                        let shade = if cap { 0.5 + top / 110.0 } else { part * part * 0.5 };
                        let (x, y) = view.point(u, w, h);
                        points.push((view.depth(u, w), (x, y), lane.ink(u, shade, light)));
                    }
                    h += PIXEL as f32;
                }
            }
        }
        points.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, at, color) in points {
            dot(fb, rect, at, color);
        }
    }
}

/// The scrub head, a dotted frame across the lane, and the lane's name at its left end.
fn frame(fb: &mut dyn FramebufferTarget, view: &Projection, lane: &CloudLane, mid: f32, width: f32) {
    let color = if lane.active { 6 } else { 10 };
    let (a, b) = (mid - width / 2.0, mid + width / 2.0);
    let head = lane.head.clamp(0.0, 1.0);
    let corners = [(a, 0.0), (a, 58.0), (b, 58.0), (b, 0.0), (a, 0.0)].map(|(w, h)| view.point(head, w, h));
    for pair in corners.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let steps = ((to.0 - from.0).hypot(to.1 - from.1) / 3.0).ceil().max(1.0) as i32;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            fb.set_pixel(x.round() as i32, y.round() as i32, PaletteIndex::new(color));
        }
    }
    let (left, right) = (view.point(0.0, mid, 0.0), view.point(1.0, mid, 0.0));
    let end = if left.0 < right.0 { left } else { right };
    let ink = if lane.active { 6 } else { 4 };
    draw_text(fb, end.0 as i32 - 30, end.1 as i32 - 3, lane.label, PaletteIndex::new(ink));
}

#[cfg(test)]
#[path = "pixel_cloud_tests.rs"]
mod tests;
