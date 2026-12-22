//! A knob's motion lane, with a tip over it on how to erase.

use crate::draw::tall_width;
use crate::layout::Rect;
use crate::widgets::{Chip, CurveLane};
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct MotionLane<'a> {
    pub lane: CurveLane<'a>,
    pub tip: Option<&'a str>,
}

impl MotionLane<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        self.lane.render(fb, rect);
        if let Some(text) = self.tip {
            let box_w = tall_width(text) + 12;
            let name_w = self.lane.name_w;
            let at = Rect::new(rect.x + name_w + (rect.w - name_w - box_w) / 2, rect.y + rect.h / 2 - 11, box_w, 20);
            Chip { name: text, face: PaletteIndex::new(5), ink: PaletteIndex::new(0) }.render(fb, at);
        }
    }
}
