//! The line under a note that sits past its step, back to where the step starts.

use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct NudgeMark {
    /// Pixels the note has moved right of its step.
    pub offset: i32,
}

impl NudgeMark {
    /// `rect` is the cell the note would fill on the step.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let foot = rect.y + rect.h;
        fill_rect(fb, Rect::new(rect.x, foot, self.offset, 3), PaletteIndex::new(6));
        fill_rect(fb, Rect::new(rect.x, foot - 4, 2, 7), PaletteIndex::new(6));
    }
}
