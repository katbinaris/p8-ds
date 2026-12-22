//! A small square mark on a step.

use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct StepDot {
    pub color: PaletteIndex,
}

impl StepDot {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, self.color);
    }
}
