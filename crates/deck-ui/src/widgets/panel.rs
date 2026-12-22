//! Panels in the Quadra style: black ground, a 2 px grey frame with round corners,
//! the title in small type over a thin rule.

use crate::draw::{fill_rect, tall_width, RADIUS};
use crate::font::text_width;
use crate::tokens::{RING_W, TALL_H};
use crate::widgets::{Align, Frame, Label, LabelSize};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct Panel<'a> {
    pub rect: Rect,
    pub title: &'a str,
    /// The panel the D-pad works in: its title is light rather than grey.
    pub active: bool,
}

impl Panel<'_> {
    /// Draws the panel and returns the body to draw into.
    pub fn render(&self, fb: &mut dyn FramebufferTarget) -> Rect {
        let r = self.rect;
        fill_rect(fb, r, PaletteIndex::new(0)); // layout: black ground under the panel
        let edge = PaletteIndex::new(if self.active { 4 } else { 3 });
        Frame { radius: RADIUS + 2, ring_w: RING_W, ..Frame::soft(None, Some(edge)) }.render(fb, r);
        // The title is drawn large where the panel is wide enough for it.
        let large = tall_width(self.title) + 16 <= r.w;
        let (size, width) = if large {
            (LabelSize::Tall, tall_width(self.title))
        } else {
            (LabelSize::Small, text_width(self.title))
        };
        let (face, ink) = if self.active { (5, 0) } else { (2, 11) };
        let tab = Rect::new(r.x, r.y, (width + 16).min(r.w), TALL_H + 4);
        Frame::soft(Some(PaletteIndex::new(face)), None).render(fb, tab);
        Label { text: self.title, size, align: Align::Left, color: PaletteIndex::new(ink) }
            .render(fb, Rect::new(r.x + 8, r.y, width, TALL_H + 4));
        r.inset(1).split_top(TALL_H + 1).1.inset(4)
    }
}

/// A plain framed box with no title, for knob rows and notes.
pub fn card(fb: &mut dyn FramebufferTarget, rect: Rect) {
    fill_rect(fb, rect, PaletteIndex::new(0)); // layout: black ground under the card
    Frame::soft(None, Some(PaletteIndex::new(3))).render(fb, rect);
}
