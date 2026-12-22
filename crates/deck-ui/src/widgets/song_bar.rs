//! One bar of a song: its letter over a cell for each track.

use super::{Align, BarCell, Frame, Label, LabelSize};
use crate::draw::{focus_ring, GAP};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub const BAR_HEAD_H: i32 = 24;
pub const BAR_ROW_H: i32 = 23;

pub struct SongBar<'a> {
    pub name: &'a str,
    /// A pattern plays here.
    pub used: bool,
    pub playing: bool,
    pub inside_loop: bool,
    /// How far the playhead is through this bar, 0.0..1.0.
    pub progress: f32,
    pub steps: i32,
    /// For each track the steps that sound, a bit each.
    pub cells: &'a [u32],
    /// The row in hand, when the cursor is on this bar.
    pub cursor_row: Option<usize>,
}

impl SongBar<'_> {
    /// Draws from `(rect.x, rect.y)`, one column `rect.w` wide.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let (x, y, width) = (rect.x, rect.y, rect.w);
        let face = match (self.cursor_row.is_some(), self.playing, self.used) {
            (true, ..) => 6,
            (_, true, _) => 5,
            (_, _, true) => 2,
            _ => 8,
        };
        Frame::soft(Some(PaletteIndex::new(face)), None).render(fb, Rect::new(x + 1, y, width - 3 - GAP, 20));
        let ink = if face == 5 || face == 6 { 0 } else if self.used { 5 } else { 10 };
        let name = Label { text: self.name, size: LabelSize::Tall, align: Align::Centre, color: PaletteIndex::new(ink) };
        name.render(fb, Rect::new(x, y, width, 20));

        let step_w = (width - 8) / self.steps.max(1);
        let done = (0..self.steps).take_while(|&s| self.playing && s as f32 <= self.progress * self.steps as f32).count() as i32;
        for (row, &mask) in self.cells.iter().enumerate() {
            let cell = Rect::new(x + 1, y + BAR_HEAD_H + row as i32 * BAR_ROW_H, width - 3 - GAP, BAR_ROW_H - 2 - GAP);
            let face = match (self.used, mask != 0) {
                (false, _) => 8,
                (_, true) if self.inside_loop => 5,
                (_, true) => 10,
                _ => 2,
            };
            let marks = (mask != 0).then_some(mask);
            BarCell { face: PaletteIndex::new(face), marks, steps: self.steps, step_w, done }.render(fb, cell);
            if self.cursor_row == Some(row) {
                focus_ring(fb, cell, PaletteIndex::new(6));
            }
        }
    }
}
