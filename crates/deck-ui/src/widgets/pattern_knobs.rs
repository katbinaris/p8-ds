//! A row of large knobs that scrolls to keep the focused one in view.

use crate::layout::Rect;
use crate::shift::Shifted;
use crate::widgets::{RotaryDial, ScrollArrow};
use p8_core::FramebufferTarget;

/// Width of one knob, and of the arrow margins beside the row.
const KNOB_W: i32 = 120;
const ARROW_W: i32 = 12;

pub struct PatternKnobs<'a> {
    pub dials: &'a [RotaryDial<'a>],
    /// The focused knob's place, fractional while the row glides to it.
    pub glided: f32,
}

impl PatternKnobs<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let view = Rect::new(rect.x + ARROW_W, rect.y, rect.w - 2 * ARROW_W, rect.h);
        let longest = (self.dials.len() as i32 * KNOB_W - view.w).max(0);
        let scroll = ((self.glided * KNOB_W as f32) as i32 + KNOB_W / 2 - view.w / 2).clamp(0, longest);
        let mut clipped = Shifted::new(fb, 0, 0, view);
        for (i, dial) in self.dials.iter().enumerate() {
            let x = view.x + i as i32 * KNOB_W - scroll;
            if x + KNOB_W < view.x || x > view.x + view.w {
                continue;
            }
            dial.render(&mut clipped, Rect::new(x, view.y, KNOB_W, view.h));
        }
        let middle = rect.y + rect.h / 2 - 8;
        if scroll > 0 {
            ScrollArrow { left: true, tall: false }.render(fb, rect.x, middle);
        }
        if scroll < longest {
            ScrollArrow { left: false, tall: false }.render(fb, rect.x + rect.w - 6, middle);
        }
    }
}
