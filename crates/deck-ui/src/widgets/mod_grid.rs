use crate::tokens::LANE_NAME_W;
use crate::draw::{focus_ring, GAP};
use crate::layout::Rect;
use crate::widgets::{Align, Label, LabelSize, ValueCell};
use p8_core::{FramebufferTarget, PaletteIndex};

pub const NAME_W: i32 = LANE_NAME_W;

/// Rows of signed step values. Positive values rise from the middle of a cell in amber,
/// negative ones hang below it in cream.
pub struct ModGrid<'a> {
    pub names: &'a [&'a str],
    /// One slice per name.
    pub values: &'a [&'a [i8]],
    pub range: i8,
    /// `(row, step)`.
    pub cursor: (usize, usize),
    pub playhead: Option<usize>,
}

impl ModGrid<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let rows = self.names.len().min(self.values.len()) as i32;
        let columns = self.values.first().map_or(0, |v| v.len()) as i32;
        if rows == 0 || columns == 0 || self.range <= 0 {
            return;
        }
        let (cw, ch) = ((rect.w - NAME_W) / columns, rect.h / rows);
        for (r, (name, values)) in self.names.iter().zip(self.values).enumerate() {
            let y = rect.y + r as i32 * ch;
            let color = PaletteIndex::new(if r == self.cursor.0 { 6 } else { 5 });
            Label { text: name, size: LabelSize::Tall, align: Align::Left, color }.render(fb, Rect::new(rect.x, y, NAME_W, ch));
            for (c, &value) in values.iter().enumerate() {
                let cell = Rect::new(rect.x + NAME_W + c as i32 * cw + 1, y + 2, cw - 2 - GAP, ch - 4 - GAP);
                let back = if self.playhead == Some(c) { 3 } else if (c / 4) % 2 == 0 { 2 } else { 8 };
                ValueCell { value, range: self.range, ground: PaletteIndex::new(back) }.render(fb, cell);
                if (r, c) == self.cursor {
                    focus_ring(fb, cell, PaletteIndex::new(6));
                }
            }
        }
    }
}
