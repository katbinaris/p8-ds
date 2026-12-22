//! A round dot, such as the record lamp in a badge.

use crate::smooth::disc;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct Dot {
    pub radius: f32,
    pub color: PaletteIndex,
}

impl Dot {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, centre: (i32, i32)) {
        disc(fb, centre, self.radius, |_, _| self.color.0);
    }
}
