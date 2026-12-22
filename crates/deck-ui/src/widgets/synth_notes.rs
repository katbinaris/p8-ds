//! A 16-step line of one synth's notes, as raised keys placed by pitch.

use crate::tokens::{LANE_NAME_W, SYNTH_LIP, TALL_H};
use super::label::{Align, Label, LabelSize};
use super::raised_key::RaisedKey;
use super::step_cell::StepCell;
use crate::draw::{focus_ring, GAP};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Width of the names beside the rows, as `ModGrid` has it.
const NAME_W: i32 = LANE_NAME_W;
const KEY_H: i32 = TALL_H + 4;

pub struct SynthStep<'a> {
    pub on: bool,
    /// Semitones from the root.
    pub pitch: i8,
    /// What the key says.
    pub name: &'a str,
}

pub struct SynthNotes<'a> {
    pub steps: &'a [SynthStep<'a>],
    /// The step the cursor is on.
    pub cursor: usize,
    pub playhead: Option<usize>,
}

impl SynthNotes<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let ink = PaletteIndex::new;
        let cw = (rect.w - NAME_W) / self.steps.len() as i32;
        let pitches = || self.steps.iter().filter(|s| s.on).map(|s| i32::from(s.pitch));
        // The octave from the root always shows; notes outside it widen the view.
        let (low, high) = (pitches().min().unwrap_or(0).min(0), pitches().max().unwrap_or(0).max(12));
        Label { text: "NOTE", size: LabelSize::Tall, align: Align::Left, color: ink(5) }
            .render(fb, Rect::new(rect.x, rect.y + rect.h / 2 - TALL_H / 2, NAME_W, TALL_H));
        for (i, step) in self.steps.iter().enumerate() {
            let column = Rect::new(rect.x + NAME_W + i as i32 * cw + 1, rect.y, cw - 2 - GAP, rect.h - 2);
            let playing = self.playhead == Some(i);
            // The column is a step that is off.
            StepCell { on: false, playing, muted: false, alternate: (i / 4) % 2 != 0, pulse: 0.0 }.render(fb, column);
            let mut key = Rect::new(column.x, column.y + column.h - KEY_H, column.w, KEY_H);
            if step.on {
                key.y -= (i32::from(step.pitch) - low) * (column.h - KEY_H) / (high - low);
                RaisedKey { face: ink(if playing { 15 } else { 5 }), edge: ink(4), lip: SYNTH_LIP }.render(fb, key);
                Label { text: step.name, size: LabelSize::Tall, align: Align::Centre, color: ink(0) }
                    .render(fb, Rect::new(key.x, key.y + (KEY_H - SYNTH_LIP - TALL_H) / 2, key.w, TALL_H));
            }
            if i == self.cursor {
                focus_ring(fb, key, ink(6));
            }
        }
    }
}
