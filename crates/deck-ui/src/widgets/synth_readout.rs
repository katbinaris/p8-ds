//! The figures beside a synth's line, over its scope.

use crate::layout::Rect;
use crate::tokens::TALL_H;
use crate::widgets::{Figure, Panel, SynthScope};
use p8_core::FramebufferTarget;

pub struct SynthReadout<'a> {
    /// Name and value, one line each.
    pub figures: &'a [(&'a str, &'a str)],
    /// The title of the scope's panel.
    pub title: &'a str,
    pub points: &'a [f32],
}

impl SynthReadout<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        for (i, (label, value)) in self.figures.iter().enumerate() {
            let row = Rect::new(rect.x, rect.y + i as i32 * 16, rect.w, TALL_H);
            Figure { label, value }.render(fb, row);
        }
        let (_, low) = rect.split_bottom(108);
        let inner = Panel { rect: low, title: self.title, active: false }.render(fb);
        SynthScope { points: self.points }.render(fb, inner);
    }
}
