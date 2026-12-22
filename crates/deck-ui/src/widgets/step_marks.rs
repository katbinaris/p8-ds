//! What a step does beyond playing: its note in the cell, a bar for a softer hit and a dot
//! for one that does not always play.

use crate::tokens::{ROW_NAME_W, TALL_H};
use super::label::{Align, Label, LabelSize};
use super::step_dot::StepDot;
use super::value_bar::ValueBar;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Room `StepMatrix` leaves for the row names.
const NAME_W: i32 = ROW_NAME_W;

/// The marks of one lit step.
pub struct StepMark<'a> {
    pub row: usize,
    pub col: usize,
    /// The note, or empty for the track's own pitch.
    pub name: &'a str,
    /// Percent; under 100 shows a bar.
    pub velocity: u8,
    /// Percent; under 100 shows a dot.
    pub chance: u8,
}

pub struct StepMarks<'a> {
    pub marks: &'a [StepMark<'a>],
    /// The rows and columns of the grid under it.
    pub rows: usize,
    pub cols: usize,
}

impl StepMarks<'_> {
    /// `rect` is that of the step grid.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let cw = (rect.w - NAME_W) / self.cols as i32;
        let row_h = rect.h / self.rows as i32;
        for mark in self.marks {
            let x = rect.x + NAME_W + mark.col as i32 * cw + 1;
            let y = rect.y + mark.row as i32 * row_h + 1;
            if !mark.name.is_empty() {
                let color = PaletteIndex::new(0);
                Label { text: mark.name, size: LabelSize::Tall, align: Align::Centre, color }
                    .render(fb, Rect::new(x, y + (row_h - 1) / 2 - TALL_H / 2, cw - 2, TALL_H));
            }
            if mark.velocity < 100 {
                let track = Rect::new(x + 2, y + 3, 2, row_h - 9);
                ValueBar { value: i32::from(mark.velocity), color: PaletteIndex::new(10), blocks: None }.render(fb, track);
            }
            if mark.chance < 100 {
                StepDot { color: PaletteIndex::new(7) }.render(fb, Rect::new(x + cw - 8, y + 2, 4, 4));
            }
        }
    }
}
