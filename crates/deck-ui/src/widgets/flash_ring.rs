//! A thin ring that flashes round a control and fades as it takes focus.

use crate::draw::fill_annulus;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct FlashRing {
    /// 0.0..=1.0; nothing is drawn at 0.
    pub pulse: f32,
}

impl FlashRing {
    /// Around a circle of `radius` centred on `at`.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, at: (i32, i32), radius: i32) {
        if self.pulse > 0.0 {
            let color = if self.pulse > 0.5 { 6 } else { 7 };
            fill_annulus(fb, at.0, at.1, radius as f32 + 0.5, radius as f32 + 1.5, PaletteIndex::new(color));
        }
    }
}
