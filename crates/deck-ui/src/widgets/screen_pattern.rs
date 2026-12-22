//! The pattern screen: the step grid across the full width, the knobs under it.

use super::{
    EnvelopeBlocks, HeaderContent, HintBar, NoteRows, NoteStrip, PatternKnobs, RotaryDial, StepMark,
    StepMarks, StepMatrix, TabRow, NAV_H,
};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Most one row of the grid grows to.
const ROW_H: i32 = 48;
/// Room for the divider and the tabs over the knobs.
const TABS_H: i32 = 28;
/// Height of the knob row, at the bottom of the screen.
const KNOBS_H: i32 = 130;

pub struct ScreenPattern<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    pub grid: StepMatrix<'a>,
    /// The marks on the lit steps.
    pub marks: &'a [StepMark<'a>],
    /// The rows that show notes in place of their steps.
    pub strips: &'a [NoteStrip<'a>],
    /// The column under the playhead on the note rows.
    pub note_playhead: Option<usize>,
    /// The groups of knobs, and the one that has the focus.
    pub tabs: &'a [&'a str],
    pub tab: usize,
    pub dials: &'a [RotaryDial<'a>],
    /// The focused knob's place, fractional while the row glides to it.
    pub glided: f32,
    /// An envelope's shape; with it the knobs are the envelope's and stand beside it.
    pub envelope: Option<&'a [f32]>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenPattern<'_> {
    /// The grid's part and the knobs' part, between the header and the footer.
    fn split(screen: Rect, rows: usize) -> (Rect, Rect) {
        let (_, rest) = screen.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        let main = Rect::new(main.x + 8, main.y + 2, main.w - 16, main.h - 4);
        // The knobs keep their height at the bottom; the rows take the rest, up to `ROW_H` each.
        let grid_h = (rows as i32 * ROW_H).min(main.h - TABS_H - KNOBS_H).max(0);
        let (top, _) = main.split_top(grid_h);
        let (_, bottom) = main.split_bottom(main.h - grid_h);
        (top, bottom)
    }

    /// Where the knobs go on a screen whose grid has `rows` rows: an envelope's columns are
    /// worked out from it (`EnvelopeBlocks::columns`).
    pub fn knobs_rect(screen: Rect, rows: usize) -> Rect {
        let (_, bottom) = Self::split(screen, rows);
        Rect::new(bottom.x, bottom.y + TABS_H, bottom.w, bottom.h - TABS_H)
    }

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (rows, cols) = (self.grid.rows, self.grid.cols);
        let (top, bottom) = Self::split(rect, rows);
        self.grid.render(fb, top);
        StepMarks { marks: self.marks, rows, cols }.render(fb, top);
        NoteRows { strips: self.strips, rows, cols, playhead: self.note_playhead }.render(fb, top);
        fill_rect(fb, Rect::new(bottom.x, bottom.y + 2, bottom.w, 1), PaletteIndex::new(3)); // layout: divider
        TabRow { names: self.tabs, active: self.tab }.render(fb, bottom.x, bottom.y + 6);
        let knobs = Self::knobs_rect(rect, rows);
        match self.envelope {
            Some(levels) => EnvelopeBlocks { dials: self.dials, levels }.render(fb, knobs),
            None => PatternKnobs { dials: self.dials, glided: self.glided }.render(fb, knobs),
        }
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
