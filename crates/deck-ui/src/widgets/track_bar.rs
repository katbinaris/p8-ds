//! A flat track filled from the left to a fraction of its width, or, standing up, over a span
//! of its height: a scroll bar.

use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct TrackBar {
    pub track: PaletteIndex,
    pub fill: PaletteIndex,
    /// 0.0..=1.0
    pub fraction: f32,
    /// `(from, length)` in pixels down the track, in place of the fraction.
    pub span: Option<(i32, i32)>,
}

impl TrackBar {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, self.track);
        let filled = match self.span {
            Some((from, length)) => Rect::new(rect.x, rect.y + from, rect.w, length),
            None => Rect::new(rect.x, rect.y, (self.fraction.clamp(0.0, 1.0) * rect.w as f32) as i32, rect.h),
        };
        fill_rect(fb, filled, self.fill);
    }
}
