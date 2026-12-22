//! The mixer screen: a strip for each channel across the width.

use super::{ChannelStrip, HeaderContent, HintBar, NAV_H};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::MIXER_FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct ScreenMixer<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    pub strips: &'a [ChannelStrip<'a>],
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenMixer<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let count = self.strips.len().max(1) as i32;
        let width = rect.w / count;
        let left = rect.x + (rect.w - width * count) / 2;
        let height = rect.h - NAV_H - MIXER_FOOTER_H - 2;
        for (i, strip) in self.strips.iter().enumerate() {
            strip.render(fb, Rect::new(left + i as i32 * width, rect.y + NAV_H + 2, width, height));
        }
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - MIXER_FOOTER_H, rect.w, MIXER_FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
