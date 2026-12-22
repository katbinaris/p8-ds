//! Dual delay: the sound goes out from the middle both ways; the left side and the right
//! side each have their own spacing. Distance from the middle is time.

use super::pixel_grid::{Grid, Heard};
use crate::layout::Rect;
use p8_core::FramebufferTarget;

const CY: i32 = 42;
const SOURCE: i32 = 10;
const SPAN: f32 = 1.6;
const TALLEST: f32 = 27.0;

pub struct DualStream<'a> {
    pub time: &'a str,
    pub echoes: [&'a [(f32, f32)]; 2],
    pub ms: [f32; 2],
    pub wow: f32,
    pub drive: f32,
    pub tone: f32,
    pub clock: f32,
    pub heard: Heard<'a>,
}

impl DualStream<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let mut g = Grid::new(fb, rect);
        let mid = g.mid;
        let reach = (mid - SOURCE - 10) as f32;
        // Long echo times still show two echoes.
        let longest = self.echoes.iter().filter_map(|e| e.first()).fold(0.0f32, |m, e| m.max(e.0));
        let span = SPAN.max(longest * 2.2);
        let away = |secs: f32| SOURCE + 4 + (secs / span * reach).round() as i32;
        let hits: Vec<(f32, f32)> = Heard::hits(self.heard.sent).collect();
        for side in 0..2 {
            let sign = if side == 0 { -1 } else { 1 };
            for d in (SOURCE + 3..mid - 4).step_by(3) {
                g.put(mid + sign * d, CY, 3);
            }
            // What is on its way out: a front with a dithered wake behind it.
            for &(age, level) in hits.iter().filter(|h| h.0 < span).take(3) {
                let front = away(age);
                let half = 3.0 + level * 9.0;
                for back in 0..16 {
                    let d = front - back;
                    if d <= SOURCE + 1 {
                        break;
                    }
                    let tall = (half * (1.0 - back as f32 / 20.0)) as i32;
                    for y in -tall..=tall {
                        // The front is an arrow: its tips trail its point.
                        let x = mid + sign * (d - y.abs() / 3);
                        if back == 0 {
                            g.put(x, CY + y, 5);
                        } else if (d + y).rem_euclid(2) == 0 && back < 4 + (y & 1) * 2 {
                            g.put(x, CY + y, 6);
                        } else if (d * 3 + y * 5).rem_euclid(7) == 0 {
                            g.put(x, CY + y, 7);
                        }
                    }
                }
            }
            for (n, &(secs, strength)) in self.echoes[side].iter().filter(|e| e.0 < span).enumerate() {
                let since = hits.iter().map(|h| h.0 - secs).find(|&s| s >= 0.0).unwrap_or(f32::MAX);
                let flash = (1.0 - since / 0.3).max(0.0);
                let color = match since {
                    s if s < 0.09 => 5,
                    s if s < 0.2 => 15,
                    s if s < 0.3 => 6,
                    _ => 7,
                };
                let half = 3 + (strength * TALLEST + flash * 4.0).round() as i32;
                let at = away(secs);
                // WOW: the column shivers, more towards its ends.
                for y in -half..=half {
                    let end = y.abs() as f32 / half as f32;
                    let shiver = (self.wow * 2.2 * end * (self.clock * 9.0 + y as f32 * 0.35 + n as f32).sin()).round() as i32;
                    for dx in -2..=2i32 {
                        let core = dx.abs() <= 1;
                        // Darker tones and the far ends are dithered.
                        let soft = end > 0.35 + self.tone * 0.65 || !core;
                        if soft && (at + dx + y).rem_euclid(2) != 0 {
                            continue;
                        }
                        let c = if core { color } else if flash > 0.0 { 6 } else { 12 };
                        g.put(mid + sign * (at + dx + shiver), CY + y, c);
                    }
                }
                // DRIVE: hot caps.
                if self.drive > 0.15 {
                    let cap = 1 + (self.drive * 2.0) as i32;
                    for y in [CY - half - 2 - cap, CY + half + 3] {
                        for dy in 0..cap {
                            g.block(mid + sign * at - 1, y + dy, 3, 1, if flash > 0.0 { 5 } else { 6 });
                        }
                    }
                }
            }
        }
        // The source: rings that breathe with what goes in.
        let dry = Heard::at(self.heard.sent, 0.0);
        g.disc(mid, CY, SOURCE, 0);
        g.ring(mid, CY, SOURCE, 4, false);
        g.ring(mid, CY, SOURCE - 3, if dry > 0.1 { 6 } else { 3 }, false);
        g.disc(mid, CY, 3 + (dry * 3.0).round() as i32, if dry > 0.1 { 15 } else { 5 });
        for (side, name) in ["L", "R"].iter().enumerate() {
            let text = format!("{name} {:.0}MS", self.ms[side]);
            let x = if side == 0 { 3 } else { g.w - 3 - crate::font::text_width(&text) };
            let hot = Heard::at([self.heard.left, self.heard.right][side], 0.0);
            g.text(x, g.h - 8, &text, if hot > 0.1 { 6 } else { 5 });
        }
        g.head("DUAL", self.time);
    }
}
