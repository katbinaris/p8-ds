//! The router screen, two pages: where each sound goes, and the compressor.

use super::{CompressorPage, HeaderContent, HintBar, RoutingGrid, TabRow, NAV_H};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// The strip of tabs over the page.
const HEAD_H: i32 = 24;

pub struct ScreenRouter<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    /// The pages, and the one in view.
    pub tabs: &'a [&'a str],
    pub tab: usize,
    /// The routing page; `None` on the compressor's.
    pub routing: Option<RoutingGrid<'a>>,
    /// The compressor page; `None` on the routing one.
    pub compressor: Option<CompressorPage<'a>>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenRouter<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (_, rest) = rect.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        let main = Rect::new(main.x + 8, main.y + 2, main.w - 16, main.h - 4);
        let (head, body) = main.split_top(HEAD_H);
        TabRow { names: self.tabs, active: self.tab }.render(fb, head.x, head.y + 2);
        if let Some(routing) = &self.routing {
            routing.render(fb, body);
        }
        if let Some(compressor) = &self.compressor {
            compressor.render(fb, body);
        }
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
