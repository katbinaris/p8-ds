//! A small square dot in the corner of a chip that holds something.

use crate::draw::fill_soft_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct PageDot {
    pub color: PaletteIndex,
}

impl PageDot {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_soft_rect(fb, rect, self.color);
    }
}
