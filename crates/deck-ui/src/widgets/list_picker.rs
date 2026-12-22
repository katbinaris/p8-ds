//! A scrolling list with one highlighted row, an optional tag on one row (such as
//! "LOADED") and a scroll bar. Rows are text; the caller owns the selection.

use super::label::{Align, Label, LabelSize};
use super::list_row::ListRow;
use super::track_bar::TrackBar;
use crate::tokens::{GAP, LIST_ROW_H, TALL_ADVANCE, TALL_H};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub const ROW_H: i32 = LIST_ROW_H;

pub struct ListPicker<'a, S: AsRef<str>> {
    pub rows: &'a [S],
    pub selected: usize,
    /// A short note drawn at the right of one row.
    pub tag: Option<(usize, &'a str)>,
    /// Rows drawn in grey, such as a "none" entry.
    pub muted: Option<usize>,
}

impl<S: AsRef<str>> ListPicker<'_, S> {
    /// First row shown, keeping the selection in view.
    pub fn first_visible(&self, visible: usize) -> usize {
        let last_start = self.rows.len().saturating_sub(visible);
        self.selected.saturating_sub(visible / 2).min(last_start)
    }

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let visible = (rect.h / ROW_H).max(1) as usize;
        let first = self.first_visible(visible);
        let list_w = rect.w - 8;
        let chars = ((list_w - 16) / TALL_ADVANCE).max(1) as usize;
        for (line, i) in (first..self.rows.len()).take(visible).enumerate() {
            let y = rect.y + line as i32 * ROW_H;
            let selected = i == self.selected;
            let ink = match (selected, self.muted == Some(i)) {
                (true, _) => 0,
                (false, true) => 4,
                (false, false) => 5,
            };
            let top = (ROW_H - GAP - TALL_H) / 2;
            let text: String = self.rows[i].as_ref().chars().take(chars).collect();
            let face = selected.then(|| PaletteIndex::new(6));
            ListRow { face, text: &text, size: LabelSize::Tall, ink: PaletteIndex::new(ink), at: (8, top) }
                .render(fb, Rect::new(rect.x, y, list_w, ROW_H - GAP));
            if let Some((_, tag)) = self.tag.filter(|t| t.0 == i) {
                let color = PaletteIndex::new(if selected { 0 } else { 6 });
                Label { text: tag, size: LabelSize::Tall, align: Align::Right, color }
                    .render(fb, Rect::new(rect.x, y + top, list_w - 8, TALL_H));
            }
        }
        if self.rows.len() > visible {
            let track = Rect::new(rect.x + rect.w - 3, rect.y, 3, visible as i32 * ROW_H);
            let n = self.rows.len() as i32;
            let thumb_h = (track.h * visible as i32 / n).max(6);
            let thumb_y = (track.h - thumb_h) * first as i32 / (n - visible as i32);
            let span = Some((thumb_y, thumb_h));
            TrackBar { track: PaletteIndex::new(2), fill: PaletteIndex::new(4), fraction: 0.0, span }.render(fb, track);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_stays_in_view() {
        let rows: Vec<String> = (0..40).map(|i| i.to_string()).collect();
        let mut list = ListPicker { rows: &rows, selected: 0, tag: None, muted: None };
        assert_eq!(list.first_visible(10), 0);
        list.selected = 20;
        let first = list.first_visible(10);
        assert!((first..first + 10).contains(&20));
        list.selected = 39;
        assert_eq!(list.first_visible(10), 30);
    }
}
