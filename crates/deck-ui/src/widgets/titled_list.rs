//! A list under a heading, such as the themes on a settings page.

use super::label::{Align, Label, LabelSize};
use super::list_picker::ListPicker;
use crate::draw::tall_width;
use crate::layout::Rect;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct TitledList<'a, S: AsRef<str>> {
    pub heading: &'a str,
    pub rows: &'a [S],
    pub selected: usize,
    pub tag: Option<(usize, &'a str)>,
    pub muted: Option<usize>,
}

impl<S: AsRef<str>> TitledList<'_, S> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        Label { text: self.heading, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(4) }
            .render(fb, Rect::new(rect.x + 8, rect.y + 8, tall_width(self.heading), TALL_H));
        let list = ListPicker { rows: self.rows, selected: self.selected, tag: self.tag, muted: self.muted };
        list.render(fb, rect.split_top(30).1);
    }
}
