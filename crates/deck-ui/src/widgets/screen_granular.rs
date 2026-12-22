//! The grain screen: the source cloud with the voice's figures and grains above, a page of grain
//! knobs with the voices and pages below.

use super::{CloudReadout, GrainDeck, HeaderContent, HintBar, NAV_H};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Least height of the cloud panel.
const CLOUD_H: i32 = 222;
/// Most the knobs' part takes, its gap included; past that the cloud grows.
const DECK_H: i32 = 216;
/// Space between the cloud panel and the knobs.
const GAP: i32 = 6;

pub struct ScreenGranular<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    /// The upper half: the cloud, the voice's figures and its grains.
    pub cloud: CloudReadout<'a>,
    /// The lower half: a page of knobs, the voices and the pages.
    pub deck: GrainDeck<'a>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenGranular<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (_, rest) = rect.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        let main = Rect::new(main.x + 8, main.y + 4, main.w - 16, main.h - 8);
        let (upper, lower) = main.split_top(CLOUD_H.max(main.h - DECK_H));
        self.cloud.render(fb, upper);
        self.deck.render(fb, Rect::new(lower.x, lower.y + GAP, lower.w, lower.h - GAP));
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
