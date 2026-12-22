//! A note drawn as a dash: sharp inside a track row, round-cornered in a plot.

use crate::draw::{fill_rect, fill_soft_rect};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct NoteDash {
    /// The cursor is on the row.
    pub focused: bool,
    /// Round corners.
    pub soft: bool,
}

impl NoteDash {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let color = PaletteIndex::new(if self.focused { 6 } else { 5 });
        if self.soft {
            fill_soft_rect(fb, rect, color);
        } else {
            fill_rect(fb, rect, color);
        }
    }
}
