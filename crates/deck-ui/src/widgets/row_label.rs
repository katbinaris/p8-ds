//! The name at the left of a row of steps.

use crate::tokens::{GLYPH_H, TALL_H};
use crate::draw::{draw_text, draw_text_tall};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct RowLabel<'a> {
    pub text: &'a str,
    /// The cursor is on the row.
    pub selected: bool,
    pub muted: bool,
    /// The row is making sound now; it wins over the other two.
    pub sounding: bool,
}

impl RowLabel<'_> {
    /// Draws at the left of `row`, centred on its height; tall where the row has room.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, row: Rect) {
        let color = if self.sounding {
            15
        } else if self.selected {
            6
        } else if self.muted {
            3
        } else {
            5
        };
        let (height, draw): (i32, fn(&mut dyn FramebufferTarget, i32, i32, &str, PaletteIndex)) =
            if row.h >= TALL_H + 4 { (TALL_H, draw_text_tall) } else { (GLYPH_H, draw_text) };
        draw(fb, row.x, row.y + (row.h - height) / 2, self.text, PaletteIndex::new(color));
    }
}
