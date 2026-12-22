//! One step's signed value in a cell: a bar that rises from the middle or hangs below it.

use crate::draw::{draw_soft_rect, fill_rect, fill_soft_rect};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct ValueCell {
    pub value: i8,
    /// Full scale, above 0.
    pub range: i8,
    pub ground: PaletteIndex,
}

impl ValueCell {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, cell: Rect) {
        fill_soft_rect(fb, cell, self.ground);
        draw_soft_rect(fb, cell, PaletteIndex::new(3));
        let mid = cell.y + cell.h / 2;
        let value = i32::from(self.value.clamp(-self.range, self.range));
        let height = (cell.h / 2 - 1) * value.abs() / i32::from(self.range);
        let top = if value > 0 { mid - height } else { mid };
        let ink = PaletteIndex::new(if value > 0 { 6 } else { 5 });
        fill_rect(fb, Rect::new(cell.x + 2, top, cell.w - 4, height), ink);
        fill_rect(fb, Rect::new(cell.x + 2, mid, cell.w - 4, 1), PaletteIndex::new(4));
    }
}
