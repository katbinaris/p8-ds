//! An envelope's four knobs and, beside them, its shape as stacks of small blocks.

use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::widgets::{RotaryDial, ValueBar};
use p8_core::{FramebufferTarget, PaletteIndex};

const KNOB_W: i32 = 102;

pub struct EnvelopeBlocks<'a> {
    pub dials: &'a [RotaryDial<'a>],
    /// 0.0..=1.0, one a column; `columns` says how many are shown.
    pub levels: &'a [f32],
}

impl EnvelopeBlocks<'_> {
    fn picture(&self, rect: Rect) -> Rect {
        rect.split_left(self.dials.len() as i32 * KNOB_W).1.inset(6)
    }

    /// How many columns the picture has when `knobs` knobs stand beside it.
    pub fn columns(rect: Rect, knobs: usize) -> usize {
        (rect.split_left(knobs as i32 * KNOB_W).1.inset(6).w / 4).max(0) as usize
    }

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        for (i, dial) in self.dials.iter().enumerate() {
            dial.render(fb, Rect::new(rect.x + i as i32 * KNOB_W, rect.y, KNOB_W, rect.h));
        }
        let area = self.picture(rect);
        fill_rect(fb, area, PaletteIndex::new(8)); // layout: ground of the picture
        for (column, level) in self.levels.iter().take((area.w / 4).max(0) as usize).enumerate() {
            let value = (level * (area.h - 8) as f32) as i32 / 4;
            let blocks = Some((PaletteIndex::new(11), PaletteIndex::new(10)));
            let at = Rect::new(area.x + column as i32 * 4, area.y, 3, area.h - 4);
            ValueBar { value, color: PaletteIndex::new(6), blocks }.render(fb, at);
        }
    }
}
