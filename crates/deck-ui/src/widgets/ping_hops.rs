//! Ping-pong, option B: the Dual picture's columns, but the sound hops from side to side.
//! Distance from the middle is time, so every hop is wider than the last.

use super::pixel_grid::{Grid, Heard};
use crate::layout::Rect;
use p8_core::FramebufferTarget;

const CY: i32 = 56;
const SOURCE: i32 = 6;

pub struct PingHops<'a> {
    pub time: &'a str,
    /// Seconds and strength of each repeat in order: left, right, left...
    pub echoes: &'a [(f32, f32)],
    pub heard: Heard<'a>,
}

impl PingHops<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let mut g = Grid::new(fb, rect);
        let mid = g.mid;
        let shown = &self.echoes[..self.echoes.len().min(6)];
        let span = shown.last().map_or(1.0, |e| e.0).max(1.0);
        let reach = (mid - SOURCE - 10) as f32;
        let at = |i: i32| -> (f32, f32) {
            if i < 0 {
                return (mid as f32, 0.0);
            }
            let d = SOURCE as f32 + 4.0 + shown[i as usize].0 / span * reach;
            (mid as f32 + if i % 2 == 0 { -d } else { d }, shown[i as usize].1)
        };
        // Hop `i` lands on echo `i`; u runs 0..1 along it.
        let hop = |i: i32, u: f32| -> (i32, i32) {
            let (from, to) = (at(i - 1).0, at(i).0);
            let half = (to - from).abs() / 2.0;
            let high = (half * 0.55).min(38.0);
            let turn = u * std::f32::consts::PI;
            let x = (from + to) / 2.0 - (to - from) / 2.0 * turn.cos();
            ((x).round() as i32, CY - (high * turn.sin()).round() as i32)
        };
        g.block(8, CY + 1, g.w - 16, 1, 3);
        for i in 0..shown.len() as i32 {
            for k in 0..=48 {
                let (x, y) = hop(i, k as f32 / 48.0);
                if k % 2 == 0 {
                    g.put(x, y, 3);
                }
            }
        }
        let hits: Vec<(f32, f32)> = Heard::hits(self.heard.sent).filter(|h| h.1 > 0.3).take(5).collect();
        for (i, &(secs, strength)) in shown.iter().enumerate() {
            let since = hits.iter().map(|h| h.0 - secs).find(|&s| s >= 0.0).unwrap_or(f32::MAX);
            let color = match since {
                s if s < 0.09 => 5,
                s if s < 0.2 => 15,
                s if s < 0.3 => 6,
                _ => 7,
            };
            let x = at(i as i32).0.round() as i32;
            let tall = 3 + (strength * 16.0).round() as i32;
            g.block(x - 1, CY + 1, 3, tall, color);
            for y in 0..tall {
                if y % 2 == 0 {
                    g.put(x - 2, CY + 1 + y, 12);
                    g.put(x + 2, CY + 1 + y, 12);
                }
            }
            if since < 0.2 {
                let r = 3 + (since * 30.0) as i32;
                for dx in -r..=r {
                    let y = ((r * r - dx * dx) as f32).sqrt().round() as i32;
                    g.put(x + dx, CY - y, if since < 0.09 { 5 } else { 6 });
                }
            }
        }
        // The balls, each with a tail along its hop.
        for &(age, level) in &hits {
            let Some(n) = shown.iter().position(|e| age < e.0) else { continue };
            let start = if n == 0 { 0.0 } else { shown[n - 1].0 };
            let u = (age - start) / (shown[n].0 - start).max(0.01);
            for k in (1..10).rev() {
                let back = u - k as f32 * 0.03;
                if back > 0.0 {
                    let (x, y) = hop(n as i32, back);
                    g.block(x, y, if k < 5 { 2 } else { 1 }, if k < 5 { 2 } else { 1 }, if k < 5 { 6 } else { 7 });
                }
            }
            let (x, y) = hop(n as i32, u);
            g.disc(x, y, if at(n as i32).1 * level > 0.25 { 3 } else { 2 }, 5);
        }
        let dry = Heard::at(self.heard.sent, 0.0);
        g.disc(mid, CY, SOURCE, 0);
        g.ring(mid, CY, SOURCE, 4, false);
        g.disc(mid, CY, 2 + (dry * 2.0).round() as i32, if dry > 0.1 { 15 } else { 5 });
        g.text(3, g.h - 8, "L", 6);
        g.text(g.w - 3 - crate::font::text_width("R"), g.h - 8, "R", 6);
        g.head("PING-PONG", self.time);
    }
}
