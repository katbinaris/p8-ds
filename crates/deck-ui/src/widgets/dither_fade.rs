//! Cells of one colour in a 2 x 2 ordered dither, dense at one side and thinning to nothing
//! across the box: what fades a strip into the ground.

use crate::draw::{fill_rect, BAYER_4X4};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct DitherFade {
    pub color: PaletteIndex,
    /// The dense side is the right one.
    pub from_right: bool,
}

impl DitherFade {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        for dx in (0..rect.w).step_by(2) {
            let keep = dx as f32 / rect.w as f32;
            let keep = keep * keep * (3.0 - 2.0 * keep);
            for dy in (0..rect.h).step_by(2) {
                let cell = BAYER_4X4[(dy / 2 % 4) as usize][(dx / 2 % 4) as usize];
                if (f32::from(cell) + 0.5) / 16.0 > keep {
                    let x = if self.from_right { rect.x + rect.w - 2 - dx } else { rect.x + dx };
                    fill_rect(fb, Rect::new(x, rect.y + dy, 2, 2), self.color);
                }
            }
        }
    }
}
