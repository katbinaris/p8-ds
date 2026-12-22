//! A solid mark across a plot: the playhead, or an underline on the points in hand.

use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct MarkerLine {
    pub color: PaletteIndex,
}

impl MarkerLine {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, self.color);
    }
}
