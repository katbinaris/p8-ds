//! The help dialog: tabs, then either lines of "button, key, what it does" or a slot the
//! caller fills (a settings page), and the hints.

use super::help_tabs::HelpTabs;
use super::label::{Align, Label, LabelSize};
use super::overlay::Modal;
use super::status_bar::{tall_key_cap, HintBar};
use crate::draw::tall_width;
use crate::layout::Rect;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct HelpPopup<'a> {
    /// Where the box sits once open, and the area dimmed behind it.
    pub rect: Rect,
    pub backdrop: Rect,
    pub title: &'a str,
    /// 0.0..=1.0 as the box opens.
    pub open: f32,
    pub tabs: &'a [&'a str],
    pub active: usize,
    /// `(button, key, meaning)`; empty when the caller fills the slot.
    pub lines: &'a [(&'a str, &'a str, &'a str)],
    /// Show the key column: only where there is a keyboard.
    pub keys: bool,
    pub hints: &'a [(&'a str, &'a str)],
}

impl HelpPopup<'_> {
    /// Where the content starts under the tabs, and the height of one line.
    pub const ROWS_AT: i32 = 32;
    pub const ROW_H: i32 = 23;
    /// The keyboard column, and where the meaning starts with it.
    pub const KEY_AT: i32 = 112;
    pub const MEANING_AT: i32 = 188;

    /// Returns the room between the tabs and the hints, or `None` while the box is opening.
    pub fn render(&self, fb: &mut dyn FramebufferTarget) -> Option<Rect> {
        let body = Modal { rect: self.rect, backdrop: self.backdrop, title: self.title, open: self.open }.render(fb)?;
        HelpTabs { names: self.tabs, active: self.active }.render(fb, body);
        let footer = Rect::new(body.x, body.y + body.h - 20, body.w, 22);
        let meaning_at = if self.keys { Self::MEANING_AT } else { Self::KEY_AT };
        let mut y = body.y + Self::ROWS_AT;
        for &(button, key, meaning) in self.lines {
            tall_key_cap(fb, body.x, y, button);
            let mut text = |text: &str, x: i32, color: u8| {
                Label { text, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(color) }
                    .render(fb, Rect::new(x, y + 3, tall_width(text), TALL_H));
            };
            if self.keys {
                text(key, body.x + Self::KEY_AT, 4);
            }
            text(meaning, body.x + meaning_at, 11);
            y += Self::ROW_H;
        }
        HintBar { hints: self.hints, time: 0.0 }.render(fb, footer);
        Some(Rect::new(body.x, body.y + Self::ROWS_AT, body.w, footer.y - body.y - Self::ROWS_AT))
    }
}
