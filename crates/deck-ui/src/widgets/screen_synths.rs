//! The synths screen: the shown synth's line over its knobs a page at a time, or its arpeggiator.

use super::{
    ArpPage, HeaderContent, HintBar, ModGrid, MotionLane, Panel, SynthDeck, SynthNotes, SynthReadout, SynthRollLine, NAV_H,
};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Least height of the panel over the knobs.
const LINE_H: i32 = 222;
/// Most the knobs' part takes, its gap included; past that the panel grows.
const DECK_H: i32 = 216;
/// Width of the readout at the right of the line.
const READOUT_W: i32 = 172;
/// Height of the slide row and the motion lane under the steps.
const LANES_H: i32 = 64;

/// The panel over the knobs when it shows the synth's own line.
pub struct SynthLine<'a> {
    pub title: &'a str,
    /// The steps as keys placed by pitch; `None` when the line is rolled.
    pub notes: Option<SynthNotes<'a>>,
    /// The steps as the bars of a roll; `None` when they are keys.
    pub roll: Option<SynthRollLine<'a>>,
    pub slides: ModGrid<'a>,
    pub lane: MotionLane<'a>,
    pub readout: SynthReadout<'a>,
}

pub struct ScreenSynths<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    /// The line panel; `None` on the arpeggiator's page, which takes its place.
    pub line: Option<SynthLine<'a>>,
    pub arp: Option<ArpPage<'a>>,
    pub deck: SynthDeck<'a>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl SynthLine<'_> {
    fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let body = Panel { rect, title: self.title, active: true }.render(fb);
        let (steps, readout) = body.split_left(body.w - READOUT_W);
        let steps = Rect::new(steps.x, steps.y, steps.w - 4, steps.h);
        let (upper, lanes) = steps.split_top(steps.h - LANES_H);
        if let Some(notes) = &self.notes {
            notes.render(fb, upper);
        }
        if let Some(roll) = &self.roll {
            roll.render(fb, upper);
        }
        let row = (lanes.h - 4) / 3;
        self.slides.render(fb, Rect::new(lanes.x, lanes.y + 4, lanes.w, row));
        self.lane.render(fb, Rect::new(lanes.x, lanes.y + 6 + row, lanes.w, lanes.h - 6 - row));
        self.readout.render(fb, readout);
    }
}

impl ScreenSynths<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (_, rest) = rect.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        let main = Rect::new(main.x + 8, main.y + 4, main.w - 16, main.h - 8);
        let (upper, lower) = main.split_top(LINE_H.max(main.h - DECK_H));
        if let Some(line) = &self.line {
            line.render(fb, upper);
        }
        if let Some(arp) = &self.arp {
            arp.render(fb, upper);
        }
        self.deck.render(fb, Rect::new(lower.x, lower.y + 6, lower.w, lower.h - 6));
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
