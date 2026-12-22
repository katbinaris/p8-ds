//! Keys down the side, one pattern of notes across, velocities under it.

use crate::tokens::{ROLL_COL_W, ROLL_ROW_H, ROW_NAME_W};
use super::label::{Align, Label, LabelSize};
use super::nudge_mark::NudgeMark;
use super::piano_key::PianoKey;
use super::pitch_cell::PitchCell;
use super::raised_key::RaisedKey;
use super::value_bar::ValueBar;
use crate::draw::{focus_ring, GAP, KEY_LIP};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RollNote {
    /// The sixteenth it starts on.
    pub step: u8,
    /// Sixteenths of a step it starts after that.
    pub tick: u8,
    /// Sixteenths it is held.
    pub length: u8,
    /// Semitones from the track's own pitch.
    pub pitch: i8,
    /// Percent.
    pub velocity: u8,
}

/// The lowest pitch of the notes, and the span to spread them over: an octave at least.
pub(super) fn pitch_range(notes: &[RollNote]) -> (i32, i32) {
    let low = notes.iter().map(|n| i32::from(n.pitch)).min().unwrap_or(0);
    let high = notes.iter().map(|n| i32::from(n.pitch)).max().unwrap_or(0);
    (low, (high - low).max(12))
}

const STEPS: i32 = 16;
const KEYS_W: i32 = ROW_NAME_W;
const ROW_H: i32 = ROLL_ROW_H;
const VEL_H: i32 = 2 * ROW_H;
/// A cell and a note inside their row, spaced like the pattern grid's.
const CELL_H: i32 = ROW_H - 2 - GAP;

/// Width of a step's column: the steps share the body, `ROLL_COL_W` each at the least.
fn col_w(body: Rect) -> i32 {
    ((body.w - KEYS_W + 2) / STEPS).max(ROLL_COL_W)
}

/// Pixels a note sits right of its step: a column holds 16 ticks.
fn tick_x(tick: u8, col: i32) -> i32 {
    i32::from(tick) * col / 16
}

fn ink(i: u8) -> PaletteIndex {
    PaletteIndex::new(i)
}

pub struct PianoRoll<'a> {
    /// Note names of the pitches in view, the highest first: one row each.
    pub names: &'a [&'a str],
    /// The highest pitch in view.
    pub top: i32,
    /// The cursor.
    pub step: usize,
    pub pitch: i32,
    pub notes: &'a [RollNote],
    /// The note under the cursor.
    pub under: Option<RollNote>,
    /// Keys a step is cut into: 1, 2 or 4.
    pub grid: i32,
    pub playhead: Option<usize>,
    /// The word beside the velocity bars.
    pub velocity_label: &'a str,
}

impl PianoRoll<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, body: Rect) {
        // Where step 0 starts, and where the last one ends.
        let x0 = body.x + KEYS_W + 1;
        let end = x0 + STEPS * col_w(body) - 2;
        self.keys(fb, body, x0);
        self.bars(fb, body, x0, end);
        self.cursor(fb, body, x0, end);
        self.velocities(fb, body, x0, end);
    }

    fn row_y(&self, body: Rect, pitch: i32) -> i32 {
        body.y + 1 + (self.top - pitch) * ROW_H
    }

    fn keys(&self, fb: &mut dyn FramebufferTarget, body: Rect, x0: i32) {
        let col = col_w(body);
        for (row, &name) in self.names.iter().enumerate() {
            let pitch = self.top - row as i32;
            let y = self.row_y(body, pitch);
            PianoKey { name, here: pitch == self.pitch }.render(fb, Rect::new(body.x, y, KEYS_W - 2 - GAP, CELL_H));
            for step in 0..STEPS {
                let cell = PitchCell {
                    div: self.grid,
                    playing: self.playhead == Some(step as usize),
                    dark: name.contains('#'),
                    alternate: (step / 4) % 2 != 0,
                };
                cell.render(fb, Rect::new(x0 + step * col, y, col - 1 - GAP, CELL_H));
            }
        }
    }

    fn bars(&self, fb: &mut dyn FramebufferTarget, body: Rect, x0: i32, end: i32) {
        let col = col_w(body);
        for n in self.notes {
            let pitch = i32::from(n.pitch);
            if pitch > self.top || pitch <= self.top - self.names.len() as i32 {
                continue;
            }
            let (face, edge) = if Some(*n) == self.under { (6, 7) } else { (5, 4) };
            // A held note runs over the gaps of the cells it covers.
            let x = x0 + i32::from(n.step) * col + tick_x(n.tick, col);
            let width = (i32::from(n.length) * col - 2 - GAP).min(end - x).max(6);
            RaisedKey { face: ink(face), edge: ink(edge), lip: KEY_LIP }
                .render(fb, Rect::new(x, self.row_y(body, pitch), width, CELL_H));
        }
    }

    fn cursor(&self, fb: &mut dyn FramebufferTarget, body: Rect, x0: i32, end: i32) {
        // On a nudged note the cursor sits where the note does.
        let col = col_w(body);
        let cell_w = col - 2 - GAP;
        let home = x0 + self.step as i32 * col;
        let at = home + tick_x(self.under.map_or(0, |n| n.tick), col);
        let y = self.row_y(body, self.pitch);
        let cursor = Rect::new(at, y, cell_w.min(end - at).max(8), CELL_H);
        // Cream on the note in hand, which is the ring's own brick.
        focus_ring(fb, cursor, ink(if self.under.is_some() { 5 } else { 6 }));
        // Where the note would sit on the step, and how far it has gone.
        if self.under.is_some_and(|n| n.tick > 0 && usize::from(n.step) == self.step) {
            NudgeMark { offset: at - home }.render(fb, Rect::new(home, y, cell_w, CELL_H));
        }
    }

    /// The velocity of every note, side by side where several start together.
    fn velocities(&self, fb: &mut dyn FramebufferTarget, body: Rect, x0: i32, end: i32) {
        let vy = body.y + 1 + self.names.len() as i32 * ROW_H;
        Label { text: self.velocity_label, size: LabelSize::Tall, align: Align::Left, color: ink(5) }
            .render(fb, Rect::new(body.x + 3, vy, KEYS_W, VEL_H));
        let col = col_w(body);
        for (i, n) in self.notes.iter().enumerate() {
            let before = self.notes[..i].iter().filter(|o| o.step == n.step).count().min(3) as i32;
            let x = (x0 + i32::from(n.step) * col + tick_x(n.tick, col) + 2 + before * 7).min(end - 5);
            let color = ink(if Some(*n) == self.under { 6 } else { 11 });
            ValueBar { value: i32::from(n.velocity), color, blocks: None }.render(fb, Rect::new(x, vy + 2, 5, VEL_H - 2));
        }
    }
}
