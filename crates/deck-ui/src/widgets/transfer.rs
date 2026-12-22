use super::frame::Frame;
use super::marker_line::MarkerLine;
use super::plot_line::PlotLine;
use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// A level transfer curve with a gain reduction meter beside it.
pub struct TransferPlot<'a> {
    /// Output level for evenly spaced input levels, both 0.0..=1.0.
    pub curve: &'a [f32],
    /// Input level where compression starts, 0.0..=1.0.
    pub threshold: f32,
    /// How far the meter hangs from the top, 0.0..=1.0.
    pub reduction: f32,
}

impl TransferPlot<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        const METER_W: i32 = 14;
        if rect.w < METER_W + 20 || rect.h < 20 || self.curve.len() < 2 {
            return;
        }
        let plot = Rect::new(rect.x, rect.y, rect.w - METER_W - 6, rect.h);
        let (right, bottom) = (plot.x + plot.w - 1, plot.y + plot.h - 1);
        outline(PaletteIndex::new(3)).render(fb, plot);
        for i in 1..4 {
            let (x, y) = (plot.x + plot.w * i / 4, plot.y + plot.h * i / 4);
            fill_rect(fb, Rect::new(x, plot.y, 1, plot.h), PaletteIndex::new(8)); // layout: a grid divider
            fill_rect(fb, Rect::new(plot.x, y, plot.w, 1), PaletteIndex::new(8)); // layout: a grid divider
        }
        line(fb, &[(plot.x, bottom), (right, plot.y)], PaletteIndex::new(3));
        let x = plot.x + (self.threshold.clamp(0.0, 1.0) * (plot.w - 1) as f32) as i32;
        for y in (plot.y..bottom).step_by(4) {
            MarkerLine { color: PaletteIndex::new(15) }.render(fb, Rect::new(x, y, 1, 2));
        }
        let point = |i: usize| {
            let x = plot.x + (i as i32 * (plot.w - 1)) / (self.curve.len() as i32 - 1);
            let y = bottom - (self.curve[i].clamp(0.0, 1.0) * (plot.h - 1) as f32) as i32;
            (x, y)
        };
        for i in 1..self.curve.len() {
            line(fb, &[point(i - 1), point(i)], PaletteIndex::new(6));
        }
        let meter = Rect::new(rect.x + rect.w - METER_W, rect.y, METER_W, rect.h);
        outline(PaletteIndex::new(3)).render(fb, meter);
        let height = (self.reduction.clamp(0.0, 1.0) * (rect.h - 4) as f32) as i32;
        MarkerLine { color: PaletteIndex::new(6) }.render(fb, Rect::new(meter.x + 2, meter.y + 2, METER_W - 4, height));
    }
}

/// A square 1 px box.
fn outline(color: PaletteIndex) -> Frame {
    Frame { radius: 0, ..Frame::soft(None, Some(color)) }
}

fn line(fb: &mut dyn FramebufferTarget, points: &[(i32, i32)], color: PaletteIndex) {
    PlotLine { points, color, baseline: None }.render(fb);
}
