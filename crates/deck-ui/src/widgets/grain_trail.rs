//! Recent grains as short strokes: time runs across, the newest at the right, and place in
//! the stereo field runs down.

use crate::draw::{draw_rect, fill_rect};
use crate::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// All 0.0..=1.0.
#[derive(Copy, Clone, Debug)]
pub struct Stroke {
    /// 0.0 is now.
    pub age: f32,
    /// 0.0 is left.
    pub pan: f32,
    /// Share of the width the grain lasted.
    pub length: f32,
}

pub struct GrainTrail<'a> {
    pub strokes: &'a [Stroke],
}

impl GrainTrail<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        draw_rect(fb, rect, PaletteIndex::new(3));
        let a = rect.inset(4);
        for x in (a.x..a.x + a.w).step_by(6) {
            fill_rect(fb, Rect::new(x, a.y + a.h / 2, 2, 1), PaletteIndex::new(3));
        }
        for stroke in self.strokes.iter().filter(|s| s.age < 1.0) {
            let x = a.x + ((1.0 - stroke.age) * (a.w - 2) as f32) as i32;
            let y = a.y + (stroke.pan.clamp(0.0, 1.0) * (a.h - 3) as f32) as i32;
            let w = ((stroke.length * a.w as f32) as i32).max(2).min(a.x + a.w - x);
            let ink = if stroke.age < 0.25 { 6 } else if stroke.age < 0.6 { 7 } else { 10 };
            fill_rect(fb, Rect::new(x, y, w.max(1), 2), PaletteIndex::new(ink));
        }
    }
}
