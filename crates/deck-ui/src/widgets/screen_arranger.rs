//! The arranger screen: the whole song in a strip, its bars across, the knobs under them.

use super::{
    Align, BarState, HeaderContent, HintBar, Label, LabelSize, RotaryDial, SongKnobs, SongOverview,
    SongTimeline, TabRow, BAR_HEAD_H, BAR_ROW_H, NAV_H,
};
use crate::draw::{fill_rect, tall_width};
use crate::layout::Rect;
use crate::tokens::{FOOTER_H, TALL_H};
use p8_core::{FramebufferTarget, PaletteIndex};

/// The strip showing the whole song.
const OVERVIEW_H: i32 = 12;
/// The divider, tabs and knobs, at the bottom of the screen.
const BOTTOM_H: i32 = 144;

pub struct ScreenArranger<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    /// One a bar of the song; the strip also follows the timeline's scroll and playhead.
    pub overview: &'a [BarState],
    pub timeline: SongTimeline<'a>,
    /// The groups of knobs, and the one that has the focus.
    pub tabs: &'a [&'a str],
    pub tab: usize,
    /// What the loop is, told beside the tabs.
    pub loop_text: &'a str,
    pub knobs: &'a [RotaryDial<'a>],
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenArranger<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (_, rest) = rect.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        let main = Rect::new(main.x + 8, main.y + 2, main.w - 16, main.h - 2);
        let (top, body) = main.split_top(OVERVIEW_H);
        let timeline = &self.timeline;
        // The knobs stay at the bottom; the track rows have the height over them.
        let (upper, bottom) = body.split_bottom(BOTTOM_H);
        let (grid, _) = upper.split_top(BAR_HEAD_H + timeline.tracks.len() as i32 * BAR_ROW_H);
        SongOverview { bars: self.overview, first: timeline.scroll, shown: timeline.shown, position: timeline.position }
            .render(fb, Rect::new(top.x + timeline.name_w, top.y, top.w - timeline.name_w, top.h));
        timeline.render(fb, grid);
        fill_rect(fb, Rect::new(bottom.x, bottom.y + 1, bottom.w, 1), PaletteIndex::new(3)); // layout: divider over the knobs

        TabRow { names: self.tabs, active: self.tab }.render(fb, bottom.x, bottom.y + 4);
        let color = if timeline.loop_bars.is_some() { 6 } else { 10 };
        let width = tall_width(self.loop_text);
        let label = Label { text: self.loop_text, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(color) };
        label.render(fb, Rect::new(bottom.x + bottom.w - width, bottom.y + 6, width, TALL_H));
        SongKnobs { knobs: self.knobs }.render(fb, Rect::new(bottom.x, bottom.y + 23, bottom.w, bottom.h - 23));

        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
