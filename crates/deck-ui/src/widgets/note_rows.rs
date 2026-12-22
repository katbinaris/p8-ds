//! Notes squeezed into a track row of a step grid, in place of its steps.

use crate::tokens::{ROW_NAME_W};
use super::frame::Frame;
use super::note_dash::NoteDash;
use super::piano_roll::{pitch_range, RollNote};
use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Room `StepMatrix` leaves for the row names.
const NAME_W: i32 = ROW_NAME_W;

/// One row of the grid that plays notes.
pub struct NoteStrip<'a> {
    pub row: usize,
    /// The cursor is on it.
    pub focused: bool,
    pub notes: &'a [RollNote],
}

pub struct NoteRows<'a> {
    pub strips: &'a [NoteStrip<'a>],
    /// The rows and columns of the grid under it.
    pub rows: usize,
    pub cols: usize,
    /// The column under the playhead.
    pub playhead: Option<usize>,
}

impl NoteRows<'_> {
    /// `rect` is that of the step grid.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let cw = (rect.w - NAME_W) / self.cols as i32;
        let row_h = rect.h / self.rows as i32;
        for NoteStrip { row, focused, notes } in self.strips {
            let y = rect.y + *row as i32 * row_h + 1;
            let strip = Rect::new(rect.x + NAME_W + 1, y, self.cols as i32 * cw - 2, row_h - 2);
            let ring = PaletteIndex::new(if *focused { 6 } else { 3 });
            Frame::soft(Some(PaletteIndex::new(1)), Some(ring)).render(fb, strip);
            for beat in 1..self.cols as i32 / 4 {
                let at = Rect::new(rect.x + NAME_W + beat * 4 * cw, strip.y + 1, 1, strip.h - 2);
                fill_rect(fb, at, PaletteIndex::new(3)); // layout: beat line
            }
            if let Some(step) = self.playhead {
                let at = Rect::new(rect.x + NAME_W + step as i32 * cw, strip.y + 1, 2, strip.h - 2);
                fill_rect(fb, at, PaletteIndex::new(6)); // layout: playhead line
            }
            let (low, span) = pitch_range(notes);
            for n in *notes {
                let x = strip.x + i32::from(n.step) * cw + 2;
                let y = strip.y + strip.h - 5 - (i32::from(n.pitch) - low) * (strip.h - 8) / span;
                let w = (i32::from(n.length) * cw - 4).min(strip.x + strip.w - x - 1);
                NoteDash { focused: *focused, soft: false }.render(fb, Rect::new(x, y, w, 3));
            }
        }
    }
}
