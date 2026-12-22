//! A rounded face with its name centred: a tab, a voice, a page, a held button.

use crate::draw::{draw_text_tall, fill_soft_rect, tall_width};
use crate::layout::Rect;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct Chip<'a> {
    pub name: &'a str,
    pub face: PaletteIndex,
    pub ink: PaletteIndex,
}

impl Chip<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_soft_rect(fb, rect, self.face);
        let x = rect.x + (rect.w - tall_width(self.name)) / 2;
        draw_text_tall(fb, x, rect.y + (rect.h - TALL_H) / 2, self.name, self.ink);
    }
}
