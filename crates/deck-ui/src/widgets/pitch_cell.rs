//! One step at one pitch in a note grid, whole or cut into finer keys.

use crate::draw::{fill_rect, fill_soft_rect, GAP};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct PitchCell {
    /// Keys the step is cut into: 1, 2 or 4.
    pub div: i32,
    /// The playhead is on the step.
    pub playing: bool,
    /// The pitch is a black key.
    pub dark: bool,
    /// Lightens every other group of four steps.
    pub alternate: bool,
}

impl PitchCell {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let shade = if self.playing { 3 } else if self.dark { 1 } else if self.alternate { 8 } else { 2 };
        if self.div == 1 {
            return fill_soft_rect(fb, rect, PaletteIndex::new(shade));
        }
        // Each step is cut into smaller keys; a wider gap still ends the step.
        let end = GAP + 1;
        let w = (rect.w + end) / self.div;
        for i in 0..self.div {
            let gap = if i == self.div - 1 { end } else { 1 };
            let shade = if self.dark && !self.playing { 1 } else { shade.max(2) };
            fill_rect(fb, Rect::new(rect.x + i * w, rect.y, w - gap, rect.h), PaletteIndex::new(shade));
        }
    }
}
