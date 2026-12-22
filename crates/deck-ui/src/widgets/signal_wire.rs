//! A dotted wire from one point to another, along which a bright run travels while live.

use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct SignalWire {
    /// The left end.
    pub from: (i32, i32),
    /// The right end; the wire eases between the two heights.
    pub to: (i32, i32),
    /// A signal is on it.
    pub live: bool,
    /// Steps the run along; any steadily rising number.
    pub phase: i32,
}

impl SignalWire {
    pub fn render(&self, fb: &mut dyn FramebufferTarget) {
        let (from, to) = (self.from, self.to);
        let length = (to.0 - from.0).max(1);
        for x in (from.0..to.0).step_by(3) {
            let u = (x - from.0) as f32 / length as f32;
            let y = from.1 as f32 + (to.1 - from.1) as f32 * u * u * (3.0 - 2.0 * u);
            let bright = self.live && (self.phase - (x - from.0) / 6).rem_euclid(5) == 0;
            fill_rect(fb, Rect::new(x, y as i32, 2, 2), PaletteIndex::new(if bright { 6 } else { 3 }));
        }
    }
}
