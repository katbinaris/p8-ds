//! One end of a loop: an upright over the bars with a foot at its head.

use super::MarkerLine;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct LoopBracket {
    pub color: PaletteIndex,
    /// Where the foot starts, from the upright: 0 opens to the right, -9 to the left.
    pub out: i32,
}

impl LoopBracket {
    /// The upright is 3 px wide at the left of `rect`.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let line = MarkerLine { color: self.color };
        line.render(fb, Rect::new(rect.x, rect.y, 3, rect.h));
        line.render(fb, Rect::new(rect.x + self.out, rect.y, 12, 3));
    }
}
