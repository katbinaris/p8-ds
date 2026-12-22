//! The note line of a synth whose track has piano roll notes: bars over the step columns.

use crate::tokens::{LANE_NAME_W, SYNTH_LIP, TALL_H};
use super::label::{Align, Label, LabelSize};
use super::raised_key::RaisedKey;
use super::piano_roll::{pitch_range, RollNote};
use super::step_cell::StepCell;
use crate::draw::GAP;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Width of the names beside the rows, as `ModGrid` has it.
const NAME_W: i32 = LANE_NAME_W;
const STEPS: i32 = 16;

pub struct SynthRollLine<'a> {
    pub notes: &'a [RollNote],
    pub playhead: Option<usize>,
}

impl SynthRollLine<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let cw = (rect.w - NAME_W) / STEPS;
        let (low, span) = pitch_range(self.notes);
        Label { text: "NOTE", size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(5) }
            .render(fb, Rect::new(rect.x, rect.y + rect.h / 2 - TALL_H / 2, NAME_W, TALL_H));
        for step in 0..STEPS {
            let playing = self.playhead == Some(step as usize);
            let column = Rect::new(rect.x + NAME_W + step * cw + 1, rect.y, cw - 2 - GAP, rect.h - 2);
            StepCell { on: false, playing, muted: false, alternate: (step / 4) % 2 != 0, pulse: 0.0 }.render(fb, column);
        }
        for n in self.notes {
            let y = rect.y + rect.h - 12 - (i32::from(n.pitch) - low) * (rect.h - 16) / span;
            let w = i32::from(n.length).min(STEPS - i32::from(n.step)) * cw - 2;
            let bar = Rect::new(rect.x + NAME_W + i32::from(n.step) * cw + 1, y, w, 9);
            RaisedKey { face: PaletteIndex::new(5), edge: PaletteIndex::new(4), lip: SYNTH_LIP }.render(fb, bar);
        }
    }
}
