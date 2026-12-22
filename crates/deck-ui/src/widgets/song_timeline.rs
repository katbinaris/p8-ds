//! The bars of a song scrolling past the track names, with the loop's ends and the playhead.

use super::song_bar::{BAR_HEAD_H, BAR_ROW_H};
use super::{Align, Frame, Label, LabelSize, LoopBracket, MarkerLine, SongBar};
use crate::draw::tall_width;
use crate::layout::Rect;
use crate::shift::Shifted;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct TrackName<'a> {
    pub name: &'a str,
    /// Its step is sounding now.
    pub hit: bool,
    pub muted: bool,
}

pub struct SongTimeline<'a> {
    pub bars: &'a [SongBar<'a>],
    pub tracks: &'a [TrackName<'a>],
    /// The word over the track names.
    pub head: &'a str,
    pub cursor_row: usize,
    pub shown: i32,
    pub scroll: f32,
    pub loop_bars: Option<(usize, usize)>,
    pub position: Option<f32>,
    /// Room for the track names.
    pub name_w: i32,
}

impl SongTimeline<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let view = Rect::new(rect.x + self.name_w, rect.y, rect.w - self.name_w, rect.h);
        let width = view.w / self.shown.max(1);
        let offset = (self.scroll * width as f32) as i32;
        let left = |index: f32| view.x + (index * width as f32) as i32 - offset;
        {
            let mut clip = Shifted::new(fb, 0, 0, view);
            for (index, bar) in self.bars.iter().enumerate() {
                let x = left(index as f32);
                if x + width > view.x && x < view.x + view.w {
                    bar.render(&mut clip, Rect::new(x, view.y, width, view.h));
                }
            }
            // The loop's two ends, as brackets over the bars.
            if let Some((first, last)) = self.loop_bars {
                for (x, out) in [(left(first as f32), 0), (left(last as f32 + 1.0) - 3, -9)] {
                    LoopBracket { color: PaletteIndex::new(6), out }.render(&mut clip, Rect::new(x, view.y - 2, 3, view.h));
                }
            }
            if let Some(at) = self.position {
                let x = left(at);
                // Under the bar letters, so they stay readable.
                let top = view.y + BAR_HEAD_H - 4;
                let white = PaletteIndex::new(15);
                MarkerLine { color: white }.render(&mut clip, Rect::new(x, top, 2, view.h - BAR_HEAD_H + 4));
                Frame::soft(Some(white), None).render(&mut clip, Rect::new(x - 4, top, 10, 4));
            }
        }
        let word = |fb: &mut dyn FramebufferTarget, text: &str, y: i32, ink: u8| {
            let label = Label { text, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(ink) };
            label.render(fb, Rect::new(rect.x + 3, y, tall_width(text), TALL_H));
        };
        // Track names, lit as their step sounds.
        for (row, track) in self.tracks.iter().enumerate() {
            let y = rect.y + BAR_HEAD_H + row as i32 * BAR_ROW_H;
            if track.hit {
                Frame::soft(Some(PaletteIndex::new(6)), None).render(fb, Rect::new(rect.x, y + 1, self.name_w - 4, BAR_ROW_H - 4));
            }
            let ink = match (track.hit, track.muted, row == self.cursor_row) {
                (true, ..) => 0,
                (_, true, _) => 3,
                (_, _, true) => 6,
                _ => 5,
            };
            word(fb, track.name, y + 4, ink);
        }
        word(fb, self.head, rect.y + 3, 4);
    }
}
