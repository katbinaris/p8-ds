//! A filter's response: a filled curve over a log frequency axis, the line where the sound
//! is unchanged, and a marker at the cutoff.

use crate::tokens::{GLYPH_H};
use super::{Align, Label, LabelSize, MarkerLine, PlotArea};
use crate::draw::fill_rect;
use crate::font::text_width;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct ResponsePlot<'a> {
    /// Heights left to right, 0.0..=1.0.
    pub curve: &'a [f32],
    /// The height at which nothing is changed.
    pub unity: f32,
    /// Where the cutoff is across the plot, or none while the filter is off.
    pub marker: Option<f32>,
    /// Where a point to come back to is across the plot, marked at the bottom.
    pub home: Option<f32>,
    /// `(position across, name)`.
    pub ticks: &'a [(f32, &'a str)],
}

/// Room for the tick names along the bottom.
const SCALE_H: i32 = GLYPH_H + 5;

impl ResponsePlot<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(1)); // layout: the plot's ground
        let base = rect.y + rect.h - SCALE_H;
        let high = (base - rect.y - 2) as f32;
        let column = |at: f32| rect.x + (at.clamp(0.0, 1.0) * (rect.w - 1) as f32) as i32;
        let row = |height: f32| base - (height.clamp(0.0, 1.0) * high) as i32;
        for &(at, name) in self.ticks {
            fill_rect(fb, Rect::new(column(at), rect.y, 1, base - rect.y), PaletteIndex::new(2)); // layout: a grid divider
            let label = Label { text: name, size: LabelSize::Small, align: Align::Left, color: PaletteIndex::new(4) };
            label.render(fb, Rect::new(column(at) - text_width(name) / 2, base + 3, text_width(name), GLYPH_H));
        }
        for x in (rect.x..rect.x + rect.w).step_by(4) {
            fb.fill(x, row(self.unity), 1, 1, PaletteIndex::new(10)); // layout: the dotted guide where nothing changes
        }
        let last = self.curve.len().saturating_sub(1);
        if last == 0 {
            return;
        }
        let tops: Vec<i32> = (rect.x..rect.x + rect.w)
            .map(|x| {
                let t = (x - rect.x) as f32 / (rect.w - 1).max(1) as f32 * last as f32;
                let i = (t as usize).min(last - 1);
                row(self.curve[i] + (self.curve[i + 1] - self.curve[i]) * (t - i as f32))
            })
            .collect();
        PlotArea { x: rect.x, tops: &tops, base, fill: PaletteIndex::new(12), edge: PaletteIndex::new(6) }.render(fb);
        if let Some(home) = self.home {
            for up in 0..6 {
                MarkerLine { color: PaletteIndex::new(5) }.render(fb, Rect::new(column(home) - (5 - up), base - 1 - up, 11 - 2 * up, 1));
            }
        }
        if let Some(marker) = self.marker {
            for y in (rect.y..base).step_by(5) {
                MarkerLine { color: PaletteIndex::new(15) }.render(fb, Rect::new(column(marker), y, 1, 2));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    #[test]
    fn the_curve_stays_inside_its_rect() {
        let mut fb = IndexedFramebuffer::default();
        let rect = Rect::new(10, 10, 100, 60);
        ResponsePlot { curve: &[0.0, 1.0, 2.0, -1.0], unity: 0.75, marker: Some(0.5), home: Some(0.2), ticks: &[] }.render(&mut fb, rect);
        let inside = |x: i32, y: i32| (9..112).contains(&x) && (8..72).contains(&y);
        for y in 0..480 {
            for x in 0..640 {
                assert!(fb.get_pixel(x, y).0 == 0 || inside(x, y), "{x} {y}");
            }
        }
    }
}
