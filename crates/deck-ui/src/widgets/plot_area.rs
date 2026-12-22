//! A filled curve: one column a pixel down to a base row, under a 3 px edge.

use crate::draw::{fill_rect, thick_line};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct PlotArea<'a> {
    /// Where the first column stands.
    pub x: i32,
    /// The top row of each column, left to right.
    pub tops: &'a [i32],
    /// The row the columns stop above.
    pub base: i32,
    pub fill: PaletteIndex,
    pub edge: PaletteIndex,
}

impl PlotArea<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget) {
        for (i, &y) in self.tops.iter().enumerate() {
            fill_rect(fb, Rect::new(self.x + i as i32, y, 1, self.base - y), self.fill);
        }
        for (i, pair) in self.tops.windows(2).enumerate() {
            let x = self.x + i as i32;
            thick_line(fb, x as f32, pair[0] as f32, (x + 1) as f32, pair[1] as f32, 3.0, self.edge);
        }
    }
}
