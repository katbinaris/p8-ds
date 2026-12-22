//! Small pixel-art pictures of drums that react to their sound's knobs: a large drawing, and a
//! hand-drawn miniature for a row of them.

use super::drum_pen::{oval, Pen, CELL, P};
use super::drum_sprites::sprite;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

#[derive(Copy, Clone, PartialEq)]
pub enum DrumKind { Kick, Snare, Clap, Rim, ClosedHat, OpenHat, Tom, Cowbell }

/// All 0.0..=1.0.
#[derive(Copy, Clone)]
pub struct DrumIcon { pub kind: DrumKind, pub tune: f32, pub decay: f32, pub extra: f32, pub tone: f32, pub warmth: f32, pub hit: f32 }

pub(super) const INK: u8 = 5;
pub(super) const ACCENT: u8 = 6;
pub(super) const SOFT: u8 = 4;
/// The darker line inside a light shape.
pub(super) const INK_EDGE: u8 = 10;

pub(super) fn pick<T: Copy>(v: f32, of: [T; 3]) -> T {
    of[((v * 3.0) as usize).min(2)]
}

impl DrumIcon {
    pub(super) fn shell(&self) -> [u8; 3] {
        pick(self.warmth, [[10, 3, 9], [6, 7, 12], [15, 6, 7]])
    }

    pub(super) fn head(&self) -> [u8; 3] {
        pick(self.tone, [[10, 3, 9], [4, 10, 3], [5, 11, 4]])
    }

    /// Low tunes are big drums.
    pub(super) fn size(&self) -> f32 {
        1.12 - 0.28 * self.tune
    }

    pub(super) fn drop(&self) -> f32 {
        self.hit * 2.5
    }

    /// `amount` of the way a stick or hand is held off, which a hit closes.
    pub(super) fn away(&self, amount: f32) -> f32 {
        amount * (1.0 - self.hit)
    }

    /// The drum itself, without its floor shadow and the strokes of a hit.
    fn body(&self, g: &mut Pen) {
        match self.kind {
            DrumKind::Kick => self.kick(g),
            DrumKind::Snare => self.snare(g),
            DrumKind::Rim => self.rim(g),
            DrumKind::Tom => self.tom(g),
            DrumKind::ClosedHat | DrumKind::OpenHat => self.hats(g),
            DrumKind::Cowbell => self.cowbell(g),
            DrumKind::Clap => self.clap(g),
        }
    }

    /// Only the drum, in the largest square that fits `rect`.
    pub fn render_body(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        self.body(&mut Pen::new(fb, rect));
    }

    /// The large drawing, in the largest square that fits `rect`.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let mut pen = Pen::new(fb, rect);
        let g = &mut pen;
        // A dithered floor shadow.
        g.area(&oval(50.0, 91.0, 34.0 * self.size(), 6.0), |x, y| if (x + y) % 2 == 0 { 9 } else { 0 }, None);
        self.body(g);
        // The hit: three short strokes, longer with more decay.
        let len = 3.0 + 7.0 * self.decay;
        let ink = if self.hit > 0.2 { ACCENT } else { 3 };
        for (a, d) in [((12.0, 18.0), (-0.8, -0.6)), ((88.0, 18.0), (0.8, -0.6)), ((50.0, 9.0), (0.0, -1.0))] {
            let (x, y): P = a;
            let (dx, dy): P = d;
            g.line(&[(x, y), (x + dx * len, y + dy * len)], 1, ink);
        }
    }

    /// The miniature for a row of drums, drawn by hand; it does not move.
    pub fn render_mini(kind: DrumKind, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let art = sprite(kind);
        let wide = art.first().map_or(0, |row| row.len() as i32);
        let (x, y) = (rect.x + (rect.w - wide * CELL) / 2, rect.y + (rect.h - art.len() as i32 * CELL) / 2);
        for (row, line) in art.iter().enumerate() {
            for (col, ch) in line.bytes().enumerate() {
                let c = match ch {
                    b'c' => 5,
                    b'w' => 11,
                    b'k' => 4,
                    b'b' => 6,
                    b'd' => 7,
                    b'm' => 12,
                    b'h' => 15,
                    b'g' => 10,
                    _ => continue,
                };
                fb.fill(x + col as i32 * CELL, y + row as i32 * CELL, CELL, CELL, PaletteIndex::new(c));
            }
        }
    }
}

#[cfg(test)]
#[path = "drum_icon_tests.rs"]
mod tests;
