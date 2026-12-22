//! One line of a readout: its name on the left, its value on the right.

use crate::layout::Rect;
use crate::widgets::{Align, Label, LabelSize};
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct Figure<'a> {
    pub label: &'a str,
    pub value: &'a str,
}

impl Figure<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let inner = Rect::new(rect.x + 4, rect.y, rect.w - 8, rect.h);
        let size = LabelSize::Tall;
        Label { text: self.label, size, align: Align::Left, color: PaletteIndex::new(11) }.render(fb, inner);
        Label { text: self.value, size, align: Align::Right, color: PaletteIndex::new(6) }.render(fb, inner);
    }
}
