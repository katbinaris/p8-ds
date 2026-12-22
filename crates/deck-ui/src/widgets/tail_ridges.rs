//! A reverb as ridges of grain running into the distance, mirrored about the middle (low in
//! the middle, high at both sides). Each sound enters at the front and rolls back.

use super::pixel_grid::{Grid, Heard};
use crate::layout::Rect;
use p8_core::FramebufferTarget;

const ROWS: i32 = 11;

pub struct TailRidges<'a> {
    pub head: &'a str,
    /// Seconds until the tail has died away.
    pub length: f32,
    /// All 0.0..=1.0.
    pub size: f32,
    pub predelay: f32,
    pub tone: f32,
    pub motion: f32,
    pub shimmer: f32,
    pub level: f32,
    pub clock: f32,
    pub heard: Heard<'a>,
}

fn noise(i: u32) -> f32 {
    let mut x = i.wrapping_add(1).wrapping_mul(0x9E37_79B1);
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65536.0
}

impl TailRidges<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let mut g = Grid::new(fb, rect);
        let (h, mid) = (g.h, g.mid);
        // Pre-delay: the gap between the line the sound arrives on and the first ridge.
        let gap = (self.predelay * 18.0).round() as i32;
        let front = h - 6 - gap;
        // Size: how far back and how wide the room goes.
        let deep = (20.0 + self.size * 30.0) as i32;
        let half_wide = mid as f32 * (0.52 + 0.31 * self.size);
        let step = self.length.min(3.0) / ROWS as f32;
        let tall_all = h as f32 * 0.36 * (0.12 + 0.88 * self.level);
        for row in (0..ROWS).rev() {
            let t = row as f32 / ROWS as f32;
            let age = row as f32 * step;
            let amp = (-4.0 * t * 2.5 / self.length.max(0.1)).exp();
            let live = Heard::at(self.heard.left, age);
            let base = front - (t * deep as f32) as i32;
            let half = (half_wide * (1.0 - 0.28 * t)) as i32;
            let color = match row {
                _ if live > 0.65 => 15,
                r if r < ROWS / 3 => 6,
                r if r < ROWS * 2 / 3 => 7,
                _ => 12,
            };
            for d in 0..=half {
                let u = d as f32 / half as f32;
                let dull = (1.0 - (u - 0.1).max(0.0) * (1.0 - self.tone) * (2.0 + t)).max(0.06);
                let env = (-(u * 1.5).powi(2)).exp().max(0.14) * dull;
                // Motion slides the grain sideways, each ridge at its own pace.
                let slide = self.motion * 7.0 * (self.clock * 1.7 + row as f32 * 0.7).sin();
                let sway = self.motion * 2.5 * (self.clock * 3.0 - u * 9.0 + row as f32).sin();
                let at = (d as f32 + slide + 64.0) / 7.0;
                let seed = (row * 977) as u32 + at as u32;
                let part = at.fract();
                let grain = 0.55 + 0.45 * (noise(seed) * (1.0 - part) + noise(seed + 1) * part);
                // A quiet shape of the tail at rest; the sound raises it.
                let height = tall_all * env * grain * (amp * 0.4 + live * 1.2) * (1.0 - 0.3 * t)
                    + sway * env * amp;
                let top = base - height.max(0.0) as i32;
                for x in [mid - d, mid + d] {
                    g.block(x, top, 1, base - top + 1, 0);
                    g.put(x, top, color);
                    let dim = if row < ROWS / 2 { 12 } else { 2 };
                    for y in top + 1..base.min(top + 9) {
                        // Checker close to the crest, thinning out below it.
                        let k = y - top;
                        let lit = if k < 3 { (d + y) % 2 == 0 } else { (d + 2 * y) % 4 == 0 };
                        if lit {
                            g.put(x, y, if k < 3 { color } else { dim });
                        }
                    }
                    // Loose grain above the crest, stirred by MOTION.
                    let turn = (self.clock * 8.0 * self.motion) as u32;
                    let speck = noise((row * 131 + d) as u32 + turn * 977);
                    if speck < 0.22 && d < half - 2 {
                        g.put(x, top - 1 - (speck * 40.0) as i32 % 3, color);
                    }
                }
            }
        }
        // The dry sound, ahead of the pre-delay.
        let dry = Heard::at(self.heard.sent, 0.0);
        let half = (half_wide * 0.9) as i32;
        for d in 0..=half {
            let spike = if d % 2 == 0 { (dry * 9.0 * (-(d as f32 / 14.0).powi(2)).exp()) as i32 } else { 0 };
            for x in [mid - d, mid + d] {
                g.block(x, h - 3 - spike, 1, spike + 1, if dry > 0.3 { 5 } else { 4 });
            }
        }
        // Shimmer: sparks rising out of the tail, in mirrored pairs.
        let tail = Heard::at(self.heard.left, 0.3).sqrt();
        for i in 0..(self.shimmer * 34.0) as u32 {
            let rise = (self.clock * (0.12 + noise(i * 5 + 1) * 0.2) + noise(i * 5 + 2)).fract();
            let x = mid - 3 - (noise(i * 5) * (half_wide - 6.0)) as i32;
            let y = front - deep + 8 - (rise * (front - deep - 4) as f32) as i32;
            if y > 11 {
                g.pair(x, y, if rise < 0.5 { 5 } else { 4 });
                if i % 3 == 0 && tail > 0.2 {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        g.pair(x + dx, y + dy, 4);
                    }
                }
            }
        }
        g.text(3, 2, self.head, 5);
    }
}
