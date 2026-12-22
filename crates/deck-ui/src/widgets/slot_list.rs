//! Named slots, each with what fills it, one chosen.

use super::label::{Align, Label, LabelSize};
use super::list_row::ListRow;
use crate::draw::tall_width;
use crate::layout::Rect;
use crate::tokens::{GAP, SLOT_ROW_H, TALL_H};
use p8_core::{FramebufferTarget, PaletteIndex};

/// Characters of a slot's content that fit beside its name.
const CHARS: usize = 16;

pub struct SlotList<'a> {
    /// `(name, content)`; `None` shows `empty`.
    pub slots: &'a [(&'a str, Option<&'a str>)],
    pub selected: usize,
    pub empty: &'a str,
}

impl SlotList<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        for (i, &(name, content)) in self.slots.iter().enumerate() {
            let row = Rect::new(rect.x, rect.y + i as i32 * SLOT_ROW_H + 1, rect.w, SLOT_ROW_H - 3 - GAP);
            let selected = i == self.selected;
            let face = Some(PaletteIndex::new(if selected { 6 } else { 8 }));
            let ink = PaletteIndex::new(if selected { 0 } else { 5 });
            ListRow { face, text: name, size: LabelSize::Scaled(2), ink, at: (8, 11) }.render(fb, row);
            let (text, color): (String, u8) = match content {
                Some(content) => (content.chars().take(CHARS).collect(), 6),
                None => (self.empty.to_string(), 4),
            };
            let color = PaletteIndex::new(if selected { 0 } else { color });
            Label { text: &text, size: LabelSize::Tall, align: Align::Left, color }
                .render(fb, Rect::new(row.x + 74, row.y + 11, tall_width(&text), TALL_H));
        }
    }
}
