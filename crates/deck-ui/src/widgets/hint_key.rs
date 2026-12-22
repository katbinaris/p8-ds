//! The hint bar's key cap: a face over its lip. A single character makes a round face button.

use crate::draw::{draw_text_tall, tall_width, RADIUS};
use crate::layout::Rect;
use crate::smooth::rounded;
use crate::tokens::{HINT_LIP, TALL_H};
use p8_core::{FramebufferTarget, PaletteIndex};

/// Height of the face, the same as the tall key cap's.
pub(super) const HINT_KEY_H: i32 = TALL_H + 4;

pub struct HintKey<'a> {
    /// The legend as it should read on this machine.
    pub legend: &'a str,
}

impl HintKey<'_> {
    fn single(&self) -> bool {
        self.legend.chars().count() == 1
    }

    pub fn width(&self) -> i32 {
        if self.single() { HINT_KEY_H } else { tall_width(self.legend) + 10 }
    }

    /// `x`, `y`: the top left of the face.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, x: i32, y: i32) {
        let w = self.width();
        let r = if self.single() { HINT_KEY_H / 2 } else { RADIUS };
        rounded(fb, Rect::new(x, y + HINT_LIP, w, HINT_KEY_H), PaletteIndex::new(4), r, 0);
        rounded(fb, Rect::new(x, y, w, HINT_KEY_H), PaletteIndex::new(5), r, 0);
        let left = x + (w - tall_width(self.legend)) / 2;
        draw_text_tall(fb, left, y + (HINT_KEY_H - TALL_H) / 2, self.legend, PaletteIndex::new(0));
    }
}
