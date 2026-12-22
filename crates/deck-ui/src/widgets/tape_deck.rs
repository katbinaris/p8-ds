//! A tape delay as a pixel-art deck: two turning reels, and on the tape run between them the
//! sound itself, travelling out from the middle. Distance from the middle is time.

use super::pixel_grid::{Grid, Heard};
use crate::layout::Rect;
use p8_core::FramebufferTarget;

const REEL_X: i32 = 36;
const REEL_Y: i32 = 34;
const REEL_R: i32 = 21;
const PACK_R: i32 = 16;
const ROLLER_R: i32 = 4;
const FLOOR: i32 = 68;
/// Seconds from the middle of the tape to a roller, more for long echo times.
const SPAN: f32 = 1.5;

pub struct TapeDeck<'a> {
    pub time: &'a str,
    /// Seconds and strength of each repeat.
    pub echoes: &'a [(f32, f32)],
    pub feedback: f32,
    pub wow: f32,
    pub drive: f32,
    pub tone: f32,
    pub level: f32,
    /// Seconds between repeats; the reels turn faster when it is short.
    pub every: f32,
    pub clock: f32,
    pub heard: Heard<'a>,
}

fn reel(dx: i32, dy: i32, turn: f32) -> Option<u8> {
    let (fx, fy) = (dx as f32, dy as f32);
    let dist = (fx * fx + fy * fy).sqrt();
    if dist > REEL_R as f32 + 0.35 {
        return None;
    }
    let spoke = (0..3).any(|k| {
        let (uy, ux) = (turn + k as f32 * 2.0944 - 1.5708).sin_cos();
        fx * ux + fy * uy > 0.0 && (fx * uy - fy * ux).abs() <= 1.6
    });
    Some(match dist {
        d if d > REEL_R as f32 - 1.4 => 4,
        d if d <= 2.3 => 0,
        d if d <= 6.3 || spoke => 4,
        d if d <= PACK_R as f32 + 0.35 && (d as i32) % 3 == 0 => 7,
        d if d <= PACK_R as f32 + 0.35 => 12,
        _ => 2,
    })
}

impl TapeDeck<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let mut g = Grid::new(fb, rect);
        let (w, mid) = (g.w, g.mid);
        let turn = self.clock * 0.9 / self.every.max(0.1);
        let edge = REEL_X - PACK_R;
        let (ox, oy) = (edge + ROLLER_R, FLOOR - ROLLER_R);
        // The wow bend: nothing at the rollers, most in the middle, mirrored.
        let bend = |x: i32| {
            let from_mid = (mid - x).abs() as f32;
            let room = (1.0 - from_mid / (mid - ox) as f32).clamp(0.0, 1.0);
            let wave = (from_mid * 0.16 - self.clock * 7.0).sin();
            (self.wow * 4.5 * wave * (room * 3.0).min(1.0)).round() as i32
        };
        for y in REEL_Y..=oy {
            g.pair(edge, y, 5);
        }
        for dy in -REEL_R - 1..=REEL_R + 1 {
            for dx in -REEL_R - 1..=REEL_R + 1 {
                if let Some(c) = reel(dx, dy, turn) {
                    g.put(REEL_X + dx, REEL_Y + dy, c);
                }
                // The right reel turns the same way, as on a real deck.
                if let Some(c) = reel(dx, dy, turn) {
                    g.put(w - 1 - REEL_X + dx, REEL_Y + dy, c);
                }
            }
        }
        for dy in -ROLLER_R..=ROLLER_R {
            for dx in -ROLLER_R..=ROLLER_R {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if dx <= 0 && dy >= 0 && (d - ROLLER_R as f32).abs() <= 0.5 {
                    g.pair(ox + dx, oy + dy, 5);
                }
                if d <= ROLLER_R as f32 - 1.4 {
                    g.pair(ox + dx, oy + dy, if d <= 1.0 { 0 } else { 4 });
                }
            }
        }
        // Echo times as marks under the tape, taller when stronger.
        let reach = (mid - ox - 2) as f32;
        let span = SPAN.max(self.every * 2.2);
        for &(secs, strength) in self.echoes.iter().filter(|e| e.0 < span) {
            let x = mid - (secs / span * reach).round() as i32;
            let tall = 2 + (strength * 5.0).round() as i32;
            for y in 0..tall {
                g.pair(x, FLOOR + 8 + y, 6);
                if self.tone > 0.5 {
                    g.pair(x - 1, FLOOR + 8 + y, 12);
                }
            }
        }
        // The sound on the tape.
        for x in ox..=mid {
            let age = (mid - x) as f32 / reach * span;
            // Squared, so the echoes stand out from what lies between them.
            let level = Heard::at(self.heard.left, age).powi(2) * 1.4;
            let y = FLOOR + bend(x);
            // The reels hang low at the sides, so the wave has less room under them.
            let room = if (mid - x) as f32 > (mid - REEL_X - REEL_R) as f32 - 2.0 { 9.0 } else { 22.0 };
            let tall = (level.min(1.0) * room * (0.4 + 0.6 * self.level)).round() as i32;
            let color = if level > 0.5 { 15 } else if age < 0.2 || level > 0.2 { 6 } else { 7 };
            if tall > 0 && (mid - x) % 2 == 0 && x > ox + ROLLER_R {
                for dy in 1..=tall {
                    g.pair(x, y - dy, color);
                    if dy <= tall / 2 {
                        g.pair(x, y + dy, 12);
                    }
                }
            }
            g.pair(x, y, 5);
        }
        // Record head in the middle, glowing with drive.
        let now = Heard::at(self.heard.sent, 0.0);
        g.block(mid - 3, FLOOR + 2, 7, 6, if now > 0.1 { 15 } else { 4 });
        g.block(mid - 1, FLOOR + 4, 3, 2, 0);
        for k in 1..=(self.drive * 4.0).round() as i32 {
            for x in [mid - 4 - k * 2, mid + 4 + k * 2] {
                g.block(x, FLOOR + 3, 1, 3, 6);
            }
        }
        let count = format!("X{}", self.echoes.len());
        for x in mid - 14..=mid {
            g.pair(x, 14, 3);
            g.pair(x, 30, 3);
        }
        for y in 14..=30 {
            g.pair(mid - 14, y, 3);
        }
        g.centred(mid + 1, 16, &count, 5);
        for k in 0..9 {
            let lit = (k as f32) < self.feedback * 9.0;
            g.block(mid - 12 + k * 3, 25, 1, 3, if lit { 6 } else { 3 });
        }
        g.head("TAPE", self.time);
    }
}
