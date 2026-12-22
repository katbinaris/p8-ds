//! A waveform or a shaper's curve in a frame.

use crate::layout::Rect;
use crate::widgets::{Frame, PlotLine};
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct SynthScope<'a> {
    /// -1.0..=1.0, spread over the width.
    pub points: &'a [f32],
}

impl SynthScope<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        Frame { radius: 0, ..Frame::soft(None, Some(PaletteIndex::new(3))) }.render(fb, rect);
        let a = rect.inset(4);
        let line: Vec<(i32, i32)> = (0..a.w)
            .map(|i| {
                let y = self.points[i as usize * self.points.len() / a.w.max(1) as usize].clamp(-1.0, 1.0);
                (a.x + i, a.y + a.h / 2 - (y * (a.h / 2 - 1) as f32) as i32)
            })
            .collect();
        PlotLine { points: &line, color: PaletteIndex::new(6), baseline: None }.render(fb);
    }
}
