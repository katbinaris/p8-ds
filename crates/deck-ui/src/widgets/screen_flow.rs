//! The flow screen: tracks into their filter groups, the groups into the output, and the returns.

use super::{FlowMap, HeaderContent, HintBar, NAV_H};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct ScreenFlow<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    pub map: FlowMap<'a>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenFlow<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (_, rest) = rect.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        self.map.render(fb, Rect::new(main.x + 8, main.y + 2, main.w - 16, main.h - 4));
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
