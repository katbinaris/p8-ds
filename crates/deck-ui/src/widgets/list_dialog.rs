//! A dialog for choosing from a list: the names, a line of advice under them and the hints.

use super::label::{Align, Label, LabelSize};
use super::list_picker::ListPicker;
use super::overlay::Modal;
use super::status_bar::HintBar;
use crate::draw::tall_width;
use crate::layout::Rect;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Height of the list in a small box, and the room a larger one keeps for the note and hints.
const LIST_H: i32 = 170;
const UNDER_LIST: i32 = 74;

pub struct ListDialog<'a, S: AsRef<str>> {
    /// Where the box sits once open, and the area dimmed behind it.
    pub rect: Rect,
    pub backdrop: Rect,
    pub title: &'a str,
    /// 0.0..=1.0 as the box opens.
    pub open: f32,
    pub rows: &'a [S],
    pub selected: usize,
    pub tag: Option<(usize, &'a str)>,
    pub muted: Option<usize>,
    pub note: &'a str,
    pub note_ink: PaletteIndex,
    /// `(control, action)` pairs, as `HintBar` takes them.
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl<S: AsRef<str>> ListDialog<'_, S> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget) {
        let Some(body) = Modal { rect: self.rect, backdrop: self.backdrop, title: self.title, open: self.open }.render(fb) else { return };
        // A taller box gives the list what the note and the hints leave.
        let (list, rest) = body.split_top(body.h.min(LIST_H).max(body.h - UNDER_LIST));
        ListPicker { rows: self.rows, selected: self.selected, tag: self.tag, muted: self.muted }.render(fb, list);
        let (note, footer) = rest.split_top(40);
        Label { text: self.note, size: LabelSize::Tall, align: Align::Left, color: self.note_ink }
            .render(fb, Rect::new(note.x + 8, note.y + 10, tall_width(self.note), TALL_H));
        HintBar { hints: self.hints, time: self.time }.render(fb, Rect::new(footer.x - 4, footer.y + 12, footer.w, 24));
    }
}
