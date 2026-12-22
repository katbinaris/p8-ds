//! Equal tabs across a box: the pages of a dialog.

use super::chip::Chip;
use crate::layout::Rect;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct HelpTabs<'a> {
    pub names: &'a [&'a str],
    pub active: usize,
}

impl HelpTabs<'_> {
    /// Along the top of `rect`, sharing its width.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let share = rect.w / self.names.len().max(1) as i32;
        for (i, name) in self.names.iter().enumerate() {
            let chip = Rect::new(rect.x + i as i32 * share, rect.y, share - 4, TALL_H + 8);
            let (face, ink) = if i == self.active { (6, 0) } else { (2, 5) };
            Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(ink) }.render(fb, chip);
        }
    }
}
