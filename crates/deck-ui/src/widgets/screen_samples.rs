//! The samples screen: the sounds on the left, each with its file, and the files to pick from.

use super::{FileList, HeaderContent, HintBar, SlotList, NAV_H};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Width of the column of sounds.
const SLOTS_W: i32 = 248;

pub struct ScreenSamples<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    pub slots: SlotList<'a>,
    pub files: FileList<'a>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenSamples<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (_, rest) = rect.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        let main = Rect::new(main.x + 8, main.y + 2, main.w - 16, main.h - 4);
        let (left, right) = main.split_left(SLOTS_W);
        self.slots.render(fb, left);
        self.files.render(fb, Rect::new(right.x + 8, right.y, right.w - 8, right.h));
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
