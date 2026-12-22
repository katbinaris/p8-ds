//! Two columns of lamps filling from the bottom. Unlit lamps stay visible, so the scale reads
//! when nothing sounds.

use crate::tokens::{LAMP_RADIUS};
use crate::layout::Rect;
use crate::smooth::rounded;
use p8_core::{FramebufferTarget, PaletteIndex};

const LAMP_W: i32 = 40;
const LAMP_PITCH: i32 = 11;

pub struct LevelMeter {
    /// Loudness, 0.0..=1.0.
    pub level: f32,
}

impl LevelMeter {
    /// One column at each side of `rect`: cream, then brick, the top two brighter.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let bottom = rect.y + rect.h;
        let steps = rect.h / LAMP_PITCH;
        let lit = (self.level.clamp(0.0, 1.0) * steps as f32).round() as i32;
        for side in [rect.x, rect.x + rect.w - LAMP_W] {
            for step in 0..steps {
                let color = match step {
                    s if s >= lit => 2,
                    s if s >= steps - 2 => 15,
                    s if s >= steps * 2 / 3 => 6,
                    _ => 5,
                };
                let lamp = Rect::new(side, bottom - (step + 1) * LAMP_PITCH + 3, LAMP_W, LAMP_PITCH - 3);
                rounded(fb, lamp, PaletteIndex::new(color), LAMP_RADIUS, 0);
            }
        }
    }
}
