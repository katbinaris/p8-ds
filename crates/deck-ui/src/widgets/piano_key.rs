//! One key of the keyboard down the side of a piano roll.

use super::label::{Align, Label, LabelSize};
use crate::draw::fill_soft_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct PianoKey<'a> {
    /// The note name; a `#` makes it a black key.
    pub name: &'a str,
    /// The cursor is on this pitch.
    pub here: bool,
}

impl PianoKey<'_> {
    /// The name shows on the cursor's key and on every C.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let dark = self.name.contains('#');
        let face = if self.here { 6 } else if dark { 2 } else { 5 };
        fill_soft_rect(fb, rect, PaletteIndex::new(face));
        if self.here || self.name.starts_with('C') && !dark {
            let color = PaletteIndex::new(0);
            Label { text: self.name, size: LabelSize::Tall, align: Align::Left, color }
                .render(fb, Rect::new(rect.x + 4, rect.y, rect.w, rect.h));
        }
    }
}
