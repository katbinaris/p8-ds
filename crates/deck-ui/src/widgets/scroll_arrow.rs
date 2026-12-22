//! The chevron beside a row that scrolls, pointing at what is off the screen.

use crate::draw::{draw_text, draw_text_tall};
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct ScrollArrow {
    pub left: bool,
    /// The readable size rather than the small one.
    pub tall: bool,
}

impl ScrollArrow {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, x: i32, y: i32) {
        let mark = if self.left { "<" } else { ">" };
        let color = PaletteIndex::new(6);
        if self.tall {
            draw_text_tall(fb, x, y, mark, color);
        } else {
            draw_text(fb, x, y, mark, color);
        }
    }
}
