//! Recorded motion: a small curve under a knob, the same curve large over a row of step
//! columns, and the marks beside a knob's name. All in the motion colour; red only where
//! something is being recorded.

use crate::tokens::{TALL_H};
use crate::draw::GAP;
use crate::layout::Rect;
use crate::widgets::{Align, Label, LabelSize, MarkerLine, PitchCell, PlotLine};
use crate::smooth::disc;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Height `KnobTrace` wants under a knob.
pub const TRACE_H: i32 = 22;
/// The widest a knob's trace gets: a pixel a point for 64 points.
const TRACE_W: i32 = 64;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TraceMark {
    /// The knob has motion.
    Motion,
    Rec,
    Erase,
}

fn ink(i: u8) -> PaletteIndex {
    PaletteIndex::new(i)
}

impl TraceMark {
    pub fn render(self, fb: &mut dyn FramebufferTarget, at: (i32, i32)) {
        match self {
            TraceMark::Motion => disc(fb, at, 3.0, |_, _| PaletteIndex::MOTION.0),
            TraceMark::Rec => disc(fb, at, 4.5, |_, _| PaletteIndex::REC.0),
            TraceMark::Erase => {
                for d in -3..=3 {
                    fb.fill(at.0 + d, at.1 + d, 2, 1, PaletteIndex::MOTION);
                    fb.fill(at.0 + d, at.1 - d, 2, 1, PaletteIndex::MOTION);
                }
            }
        }
    }
}

/// A knob's values over a whole pattern, under the knob.
pub struct KnobTrace<'a> {
    /// 0.0..=1.0, one a point.
    pub values: &'a [f32],
    /// The point playing.
    pub head: Option<usize>,
    pub recording: bool,
    /// Points being erased, one bit each: drawn broken.
    pub erased: u64,
}

impl KnobTrace<'_> {
    /// Fills the width of `rect` as far as 64 pixels, and `TRACE_H` of its height.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let count = self.values.len() as i32;
        let w = TRACE_W.min(rect.w - 8);
        if count == 0 || w <= 0 {
            return;
        }
        let x0 = rect.x + (rect.w - w) / 2;
        fb.fill(x0 - 2, rect.y, w + 4, TRACE_H - 2, ink(8));
        let height = |i: usize| {
            let v = self.values[i.min(self.values.len() - 1)].clamp(0.0, 1.0);
            rect.y + 2 + ((1.0 - v) * (TRACE_H - 7) as f32).round() as i32
        };
        for dx in 0..w {
            let i = (dx * count / w) as usize;
            let (y, next) = (height(i), height(i + 1));
            let erased = i < 64 && self.erased & (1 << i) != 0;
            if !erased || dx % 4 < 2 {
                fb.fill(x0 + dx, y.min(next), 1, (y - next).abs() + 2, PaletteIndex::MOTION);
            }
        }
        if let Some(head) = self.head {
            let x = x0 + head as i32 * w / count;
            fb.fill(x, rect.y, 1, TRACE_H - 2, if self.recording { PaletteIndex::REC } else { ink(5) });
        }
    }
}

/// One knob's offsets from its set value, large, over a column for each step.
pub struct CurveLane<'a> {
    pub name: &'a str,
    /// Greys the name, for a knob that takes no motion.
    pub dimmed: bool,
    /// Width of the name beside the columns.
    pub name_w: i32,
    pub columns: usize,
    /// One a point, a whole number of points to a column; 0 is the set value.
    pub values: &'a [i8],
    /// The point playing.
    pub head: Option<usize>,
    /// Points written or erased now, one bit each, underlined.
    pub marked: u64,
    pub recording: bool,
}

/// The least offset that fills the lane from the middle.
const FULL_SCALE: i32 = 48;

impl CurveLane<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let points = self.values.len();
        if self.columns == 0 || points < self.columns {
            return;
        }
        let cw = (rect.w - self.name_w) / self.columns as i32;
        let per = (points / self.columns) as i32;
        let x0 = rect.x + self.name_w;
        let color = if self.dimmed { ink(10) } else { PaletteIndex::MOTION };
        // A box as high as the text places its top.
        let name = Rect::new(rect.x, rect.y + rect.h / 2 - TALL_H / 2, self.name_w, TALL_H);
        Label { text: self.name, size: LabelSize::Tall, align: Align::Left, color }.render(fb, name);
        for c in 0..self.columns as i32 {
            let playing = self.head.is_some_and(|h| h as i32 / per == c);
            let cell = PitchCell { div: 1, playing, dark: false, alternate: (c / 4) % 2 == 1 };
            cell.render(fb, Rect::new(x0 + c * cw + 1, rect.y, cw - 2 - GAP, rect.h - 2));
        }
        let mid = rect.y + rect.h / 2 - 1;
        fb.fill(x0, mid, cw * self.columns as i32 - 2, 1, ink(4)); // layout: zero line
        if self.values.iter().all(|&v| v == 0) && self.marked == 0 {
            return self.playhead(fb, rect, x0, cw, per);
        }
        let scale = self.values.iter().map(|&v| i32::from(v).abs()).max().unwrap_or(0).max(FULL_SCALE);
        let y = |i: usize| mid - i32::from(self.values[i % points]) * (rect.h / 2 - 3) / scale;
        let px = |i: i32| x0 + i * cw / per + 1;
        // Each point, joined to the next as the audio thread joins them: a place a column.
        let mut curve = Vec::new();
        for i in 0..points {
            let w = px(i as i32 + 1) - px(i as i32);
            let (a, b) = (y(i), y(i + 1));
            curve.extend((0..w).map(|dx| (px(i as i32) + dx, a + (b - a) * dx / w.max(1))));
        }
        PlotLine { points: &curve, color: PaletteIndex::MOTION, baseline: Some(mid) }.render(fb);
        for i in 0..points.min(64) {
            if self.marked & (1 << i) != 0 {
                let color = if self.recording { PaletteIndex::REC } else { ink(5) };
                let w = px(i as i32 + 1) - px(i as i32);
                MarkerLine { color }.render(fb, Rect::new(px(i as i32), rect.y + rect.h - 4, w, 2));
            }
        }
        self.playhead(fb, rect, x0, cw, per);
    }

    fn playhead(&self, fb: &mut dyn FramebufferTarget, rect: Rect, x0: i32, cw: i32, per: i32) {
        if let Some(head) = self.head {
            let at = Rect::new(x0 + head as i32 * cw / per + 1, rect.y, 2, rect.h - 2);
            MarkerLine { color: ink(15) }.render(fb, at);
        }
    }
}

#[cfg(test)]
#[path = "motion_trace_tests.rs"]
mod tests;
