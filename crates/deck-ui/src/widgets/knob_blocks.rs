//! Knobs laid out as a block: two rows of three for a drum, a single row for the song.

use crate::layout::Rect;
use crate::widgets::RotaryDial;
use p8_core::FramebufferTarget;

pub struct DrumKnobs<'a> {
    pub knobs: &'a [RotaryDial<'a>],
}

impl DrumKnobs<'_> {
    /// Height of a row of knobs: a rect under two of these holds one row.
    const ROW_H: i32 = 130;

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let rows = (rect.h / Self::ROW_H).clamp(1, 2) as usize;
        let columns = self.knobs.len().div_ceil(rows).max(1);
        let (width, height) = (rect.w / columns as i32, rect.h / rows as i32);
        for (i, knob) in self.knobs.iter().enumerate() {
            let (x, y) = (rect.x + (i % columns) as i32 * width, rect.y + (i / columns) as i32 * height);
            knob.render(fb, Rect::new(x, y, width - 1, height - 10));
        }
    }
}

pub struct SongKnobs<'a> {
    pub knobs: &'a [RotaryDial<'a>],
}

impl SongKnobs<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let width = rect.w / self.knobs.len().max(1) as i32;
        for (i, knob) in self.knobs.iter().enumerate() {
            knob.render(fb, Rect::new(rect.x + width * i as i32, rect.y, width, rect.h));
        }
    }
}
