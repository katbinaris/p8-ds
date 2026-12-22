//! A whole song in miniature, with the shown stretch framed and the playhead on it.

use super::{Frame, MarkerLine};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BarState {
    Empty,
    Used,
    /// Used, but not in the loop.
    Outside,
}

pub struct SongOverview<'a> {
    pub bars: &'a [BarState],
    /// The first bar shown, as far as the scroll has got.
    pub first: f32,
    pub shown: i32,
    /// Where the song is playing, in bars.
    pub position: Option<f32>,
}

impl SongOverview<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let width = rect.w / self.bars.len().max(1) as i32;
        for (i, bar) in self.bars.iter().enumerate() {
            let color = match bar {
                BarState::Empty => 2,
                BarState::Used => 4,
                BarState::Outside => 10,
            };
            MarkerLine { color: PaletteIndex::new(color) }.render(fb, Rect::new(rect.x + i as i32 * width + 1, rect.y + 3, width - 2, 4));
        }
        let x = rect.x + (self.first * width as f32) as i32;
        Frame::soft(None, Some(PaletteIndex::new(5))).render(fb, Rect::new(x, rect.y, self.shown * width, 10));
        if let Some(at) = self.position {
            MarkerLine { color: PaletteIndex::new(6) }.render(fb, Rect::new(rect.x + (at * width as f32) as i32, rect.y, 2, 10));
        }
    }
}
