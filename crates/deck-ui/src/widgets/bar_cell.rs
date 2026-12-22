//! One track's cell in a song bar: a mark for each step its pattern plays, a dot on the beats.

use super::{Frame, StepDot};
use crate::layout::Rect;
use crate::smooth::rounded;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct BarCell {
    pub face: PaletteIndex,
    /// Bit per step, the first lowest; none leaves the face bare.
    pub marks: Option<u32>,
    pub steps: i32,
    pub step_w: i32,
    /// How many steps from the left are lit as played.
    pub done: i32,
}

impl BarCell {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        Frame::soft(Some(self.face), None).render(fb, rect);
        let Some(marks) = self.marks else { return };
        for step in 0..self.steps {
            let left = rect.x + 3 + step * self.step_w;
            if marks & (1 << step) != 0 {
                let color = PaletteIndex::new(if step < self.done { 7 } else { 0 });
                rounded(fb, Rect::new(left, rect.y + 4, (self.step_w - 2).max(2), rect.h - 8), color, 2, 0);
            } else if step % 4 == 0 {
                StepDot { color: PaletteIndex::new(10) }.render(fb, Rect::new(left, rect.y + rect.h / 2 - 1, 2, 2));
            }
        }
    }
}
