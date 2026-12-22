//! A row of a list: a rounded face, if it has one, with its name placed inside it. Lists differ
//! in height, colours, text size and offset, so all of those are inputs.

use super::frame::Frame;
use super::label::{Align, Label, LabelSize};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct ListRow<'a> {
    pub face: Option<PaletteIndex>,
    pub text: &'a str,
    pub size: LabelSize,
    pub ink: PaletteIndex,
    /// Where the text starts, from the row's top left.
    pub at: (i32, i32),
}

impl ListRow<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if let Some(face) = self.face {
            Frame::soft(Some(face), None).render(fb, rect);
        }
        let label = Label { text: self.text, size: self.size, align: Align::Left, color: self.ink };
        // A box as high as the text places its top; its width does not matter to left text.
        label.render(fb, Rect::new(rect.x + self.at.0, rect.y + self.at.1, 0, self.size.height()));
    }
}
