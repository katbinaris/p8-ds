use crate::tokens::{ROW_NAME_W};
use super::row_label::RowLabel;
use super::step_cell::StepCell;
use super::tie_bar::TieBar;
use crate::draw::{focus_ring, GAP};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct StepMatrix<'a> {
    /// Names drawn left of the rows; empty for none.
    pub row_labels: &'a [&'a str],
    pub rows: usize,
    pub cols: usize,
    pub active_cells: &'a [bool],
    pub playhead_col: usize,
    pub cursor: (usize, usize),
    /// How many cells each step holds, its own included, in cell order. Empty for none.
    pub lengths: &'a [u8],
    /// One bit per row. Muted rows show their cells dimmed.
    pub muted_rows: u32,
    /// Where to draw the cursor box, `(row, column)` in cells; fractions glide between them.
    /// `None` for a grid that is only shown, not edited.
    pub cursor_at: Option<(f32, f32)>,
    /// 0.0..=1.0: flashes the steps under the playhead the moment they play.
    pub pulse: f32,
}

const LABEL_W: i32 = ROW_NAME_W;

impl<'a> StepMatrix<'a> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if self.rows == 0 || self.cols == 0 {
            return;
        }
        let label_w = if self.row_labels.is_empty() { 0 } else { LABEL_W };
        let cw = ((rect.w - label_w) / self.cols as i32).max(4);
        let ch = (rect.h / self.rows as i32).max(4);
        for r in 0..self.rows {
            let muted = r < 32 && self.muted_rows & (1 << r) != 0;
            let row = Rect::new(rect.x, rect.y + r as i32 * ch, LABEL_W, ch);
            let label = |sounding| {
                self.row_labels.get(r).map(|&text| RowLabel { text, selected: self.cursor.0 == r, muted, sounding })
            };
            if let Some(label) = label(false) {
                label.render(fb, row);
            }
            for c in 0..self.cols {
                let cell = Rect::new(
                    rect.x + label_w + c as i32 * cw + 1,
                    rect.y + r as i32 * ch + 1,
                    (cw - 2 - GAP).max(2),
                    (ch - 2 - GAP).max(2),
                );
                let on = self.active_cells.get(r * self.cols + c).copied().unwrap_or(false);
                let playing = c == self.playhead_col;
                // Every other group of four is a shade lighter, to make counting easy.
                StepCell { on, playing, muted, alternate: (c / 4) % 2 != 0, pulse: self.pulse }.render(fb, cell);
                if on && playing && !muted {
                    if let Some(label) = label(true) {
                        label.render(fb, row);
                    }
                }
            }
        }
        self.tails(fb, rect.x + label_w, rect.y, cw, ch);
        let Some((row, col)) = self.cursor_at else { return };
        let x = rect.x + label_w + (col * cw as f32).round() as i32 + 1;
        let y = rect.y + (row * ch as f32).round() as i32 + 1;
        let cell = Rect::new(x, y, (cw - 2 - GAP).max(2), (ch - 2 - GAP).max(2));
        focus_ring(fb, cell, PaletteIndex::new(6));
    }

    /// A tie bar in each cell a held step still sounds in.
    fn tails(&self, fb: &mut dyn FramebufferTarget, left: i32, top: i32, cw: i32, ch: i32) {
        for r in 0..self.rows {
            let start = r * self.cols;
            let Some(active) = self.active_cells.get(start..start + self.cols) else { return };
            let muted = r < 32 && self.muted_rows & (1 << r) != 0;
            let height = (ch / 3).max(2);
            let y = top + r as i32 * ch + (ch - height) / 2;
            for step in (0..self.cols).filter(|&c| active[c]) {
                let length = self.lengths.get(start + step).copied().unwrap_or(0);
                for (col, last) in tail(active, step, usize::from(length)) {
                    // Cells join up, from the step's own edge; the last one stops short.
                    let from = left + col as i32 * cw - if col == 0 { -1 } else { 1 };
                    let to = left + (col as i32 + 1) * cw - if last { GAP + 1 } else { -1 };
                    let bar = TieBar { muted, playing: col == self.playhead_col };
                    bar.render(fb, Rect::new(from, y, to - from, height));
                }
            }
        }
    }
}

/// The cells after `step` that a step `length` cells long holds, and whether each is the last
/// one. It runs on past the end of the row to its start, and stops at the next step.
fn tail(row: &[bool], step: usize, length: usize) -> impl Iterator<Item = (usize, bool)> + '_ {
    let free = (1..length.min(row.len())).take_while(move |&i| !row[(step + i) % row.len()]).count();
    (1..=free).map(move |i| ((step + i) % row.len(), i == free))
}

#[cfg(test)]
mod tests {
    use super::tail;

    fn cells(on: &[usize], step: usize, length: usize) -> Vec<usize> {
        let mut row = [false; 8];
        on.iter().for_each(|&c| row[c] = true);
        tail(&row, step, length).map(|c| c.0).collect()
    }

    #[test]
    fn a_tail_covers_the_held_cells_wraps_and_stops_at_the_next_step() {
        assert_eq!(cells(&[1], 1, 4), [2, 3, 4]);
        assert_eq!(cells(&[1], 1, 1), [] as [usize; 0]);
        assert_eq!(cells(&[1], 1, 0), [] as [usize; 0]);
        assert_eq!(cells(&[1, 3], 1, 6), [2]);
        assert_eq!(cells(&[6], 6, 4), [7, 0, 1]);
        // Alone in its row, it never runs over itself.
        assert_eq!(cells(&[2], 2, 16), [3, 4, 5, 6, 7, 0, 1]);
    }
}
