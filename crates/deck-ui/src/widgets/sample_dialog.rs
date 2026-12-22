//! A dialog for giving a sound a file: the sounds as chips in two rows, the files under them.

use super::chip::Chip;
use super::list_picker::ListPicker;
use super::overlay::Modal;
use super::status_bar::HintBar;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

const PER_ROW: usize = 5;

pub struct SampleDialog<'a, S: AsRef<str>> {
    /// Where the box sits once open, and the area dimmed behind it.
    pub rect: Rect,
    pub backdrop: Rect,
    pub title: &'a str,
    /// 0.0..=1.0 as the box opens.
    pub open: f32,
    /// The sounds, up to two rows of five.
    pub sounds: &'a [&'a str],
    pub sound: usize,
    pub rows: &'a [S],
    pub selected: usize,
    pub tag: Option<(usize, &'a str)>,
    pub muted: Option<usize>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl<S: AsRef<str>> SampleDialog<'_, S> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget) {
        let Some(body) = Modal { rect: self.rect, backdrop: self.backdrop, title: self.title, open: self.open }.render(fb) else { return };
        let (chips, rest) = body.split_top(48);
        let width = chips.w / PER_ROW as i32;
        for (i, name) in self.sounds.iter().enumerate() {
            let (column, row) = ((i % PER_ROW) as i32, (i / PER_ROW) as i32);
            let chip = Rect::new(chips.x + column * width, chips.y + row * 22, width - 4, 20);
            let (face, ink) = if i == self.sound { (6, 0) } else { (2, 5) };
            Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(ink) }.render(fb, chip);
        }
        let (list, footer) = rest.split_bottom(30);
        ListPicker { rows: self.rows, selected: self.selected, tag: self.tag, muted: self.muted }.render(fb, Rect::new(list.x, list.y + 6, list.w, list.h - 8));
        HintBar { hints: self.hints, time: self.time }.render(fb, Rect::new(footer.x - 8, footer.y + 6, footer.w + 8, 24));
    }
}
