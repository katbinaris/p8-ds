//! An upright bar by value, standing on the foot of its track: solid, or a stack of blocks.

use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct ValueBar {
    /// Percent of the track's height, or the number of blocks.
    pub value: i32,
    /// Of the bar, or of the top block.
    pub color: PaletteIndex,
    /// Small square blocks, in these colours below the top one: upper half, lower half.
    pub blocks: Option<(PaletteIndex, PaletteIndex)>,
}

impl ValueBar {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        match self.blocks {
            None => {
                let height = self.value * rect.h / 100;
                fill_rect(fb, Rect::new(rect.x, rect.y + rect.h - height, rect.w, height), self.color);
            }
            Some((upper, lower)) => {
                for step in 0..self.value {
                    let ink = if step + 1 == self.value { self.color } else if step * 2 > self.value { upper } else { lower };
                    fill_rect(fb, Rect::new(rect.x, rect.y + rect.h - (step + 1) * 4, 3, 3), ink);
                }
            }
        }
    }
}
