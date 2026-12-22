//! A titled list of files over a box that says what the buttons do and which folder is open.

use super::label::{Align, Label, LabelSize};
use super::list_row::ListRow;
use super::panel::card;
use crate::draw::tall_width;
use crate::font::text_width;
use crate::layout::Rect;
use crate::tokens::{FILE_ROW_H, GAP, GLYPH_H, TALL_H};
use p8_core::{FramebufferTarget, PaletteIndex};

/// Characters of a file name or message, and of a folder path, that fit.
const CHARS: usize = 44;
const PATH_CHARS: usize = 58;

pub struct FileList<'a> {
    pub title: &'a str,
    pub files: &'a [String],
    pub selected: usize,
    /// Lines shown when there are no files.
    pub empty: &'a [&'a str],
    pub message: &'a str,
    /// The word over the path.
    pub caption: &'a str,
    pub path: &'a str,
}

fn short(name: &str) -> String {
    name.chars().take(CHARS).collect()
}

fn tall(fb: &mut dyn FramebufferTarget, x: i32, y: i32, text: &str, color: u8) {
    Label { text, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(color) }
        .render(fb, Rect::new(x, y, tall_width(text), TALL_H));
}

impl FileList<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let (list, info) = rect.split_bottom(76);
        tall(fb, list.x + 4, list.y + 2, self.title, 11);
        let list = Rect::new(list.x, list.y + 22, list.w, list.h - 22);
        let visible = (list.h / FILE_ROW_H).max(1) as usize;
        let first = self.selected.saturating_sub(visible - 1);
        for (line, (i, file)) in self.files.iter().enumerate().skip(first).take(visible).enumerate() {
            let row = Rect::new(list.x, list.y + line as i32 * FILE_ROW_H, list.w, FILE_ROW_H - 3 - GAP);
            let selected = i == self.selected;
            let face = Some(PaletteIndex::new(if selected { 5 } else { 8 }));
            let ink = PaletteIndex::new(if selected { 0 } else { 5 });
            ListRow { face, text: &short(file), size: LabelSize::Tall, ink, at: (8, 7) }.render(fb, row);
        }
        if self.files.is_empty() {
            for (i, line) in self.empty.iter().enumerate() {
                tall(fb, list.x + 8, list.y + 8 + i as i32 * 20, line, 4);
            }
        }

        let frame = Rect::new(info.x, info.y + 4, info.w, info.h - 4);
        card(fb, frame);
        tall(fb, frame.x + 8, frame.y + 10, &short(self.message), 6);
        tall(fb, frame.x + 8, frame.y + 32, self.caption, 4);
        // Keep the end of a long path, which is the telling part.
        let skip = self.path.chars().count().saturating_sub(PATH_CHARS);
        let path: String = self.path.chars().skip(skip).collect();
        Label { text: &path, size: LabelSize::Small, align: Align::Left, color: PaletteIndex::new(11) }
            .render(fb, Rect::new(frame.x + 8, frame.y + 54, text_width(&path), GLYPH_H));
    }
}
