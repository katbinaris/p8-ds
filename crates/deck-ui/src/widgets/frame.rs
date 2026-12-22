//! A rounded box: ground, ring and shadow, each optional.

use crate::draw::{draw_rect, fill_rect, RADIUS};
use crate::layout::Rect;
use crate::smooth::rounded;
use crate::tokens::SHADOW_OFFSET;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct Frame {
    pub ground: Option<PaletteIndex>,
    pub ring: Option<PaletteIndex>,
    pub radius: i32,
    pub ring_w: i32,
    /// A solid copy of the box in this colour, down and to the right of it.
    pub shadow: Option<PaletteIndex>,
}

impl Frame {
    /// The usual corners, a 1 px ring and no shadow.
    pub fn soft(ground: Option<PaletteIndex>, ring: Option<PaletteIndex>) -> Self {
        Frame { ground, ring, radius: RADIUS, ring_w: 1, shadow: None }
    }

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        // Too small to have corners.
        let small = rect.w < 3 || rect.h < 3;
        let fill = |fb: &mut dyn FramebufferTarget, at: Rect, color| {
            if small {
                fill_rect(fb, at, color);
            } else {
                rounded(fb, at, color, self.radius, 0);
            }
        };
        if let Some(color) = self.shadow {
            fill(fb, Rect::new(rect.x + SHADOW_OFFSET, rect.y + SHADOW_OFFSET, rect.w, rect.h), color);
        }
        if let Some(color) = self.ground {
            fill(fb, rect, color);
        }
        if let Some(color) = self.ring {
            if small {
                draw_rect(fb, rect, color);
            } else {
                rounded(fb, rect, color, self.radius, self.ring_w);
            }
        }
    }
}
