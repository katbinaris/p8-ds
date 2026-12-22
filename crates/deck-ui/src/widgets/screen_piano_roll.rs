//! The piano roll screen: the roll in a panel, the cursor's figures under it.

use super::{Align, HeaderContent, HintBar, Label, LabelSize, Panel, PianoRoll, NAV_H};
use crate::draw::{fill_rect, tall_width};
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Room under the panel for the figures and the hint bar; the panel takes the rest.
const BELOW_H: i32 = 44;

pub struct ScreenPianoRoll<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    /// The panel's label.
    pub title: &'a str,
    pub roll: PianoRoll<'a>,
    /// `(name, value)` of what is under the cursor, left to right.
    pub figures: &'a [(&'a str, &'a str)],
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenPianoRoll<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let panel = Rect::new(rect.x + 8, rect.y + NAV_H + 4, rect.w - 16, rect.h - NAV_H - 4 - BELOW_H);
        let body = Panel { rect: panel, title: self.title, active: true }.render(fb);
        self.roll.render(fb, body);

        let y = rect.y + rect.h - 40;
        let mut x = rect.x + 16;
        for &(name, value) in self.figures {
            let mut figure = |text: &str, x: i32, color: u8| {
                let text_box = Rect::new(x, y, tall_width(text), 14);
                Label { text, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(color) }.render(fb, text_box);
            };
            figure(name, x, 11);
            figure(value, x + tall_width(name) + 8, 6);
            x += tall_width(name) + 8 + tall_width(value) + 28;
        }
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
