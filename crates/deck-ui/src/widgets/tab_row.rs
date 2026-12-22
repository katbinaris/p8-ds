//! The row of tabs over a screen's knobs, naming what each group of them edits.

use super::chip::Chip;
use crate::draw::tall_width;
use crate::layout::Rect;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct TabRow<'a, S> {
    pub names: &'a [S],
    pub active: usize,
}

impl<S: AsRef<str>> TabRow<'_, S> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, x: i32, y: i32) {
        let mut x = x;
        for (i, name) in self.names.iter().enumerate() {
            let name = name.as_ref();
            let width = tall_width(name) + 16;
            let (face, ink) = if i == self.active { (5, 0) } else { (2, 4) };
            let chip = Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(ink) };
            chip.render(fb, Rect::new(x, y, width, TALL_H + 4));
            x += width + 6;
        }
    }
}
