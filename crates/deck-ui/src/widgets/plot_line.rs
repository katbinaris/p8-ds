//! A line through points: joined 1 px, or, over a baseline, one thick dab a point with dotted
//! stems down or up to it (a curve sampled at every column).

use crate::draw::draw_line;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct PlotLine<'a> {
    pub points: &'a [(i32, i32)],
    pub color: PaletteIndex,
    /// The row the stems reach; points are then not joined.
    pub baseline: Option<i32>,
}

impl PlotLine<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget) {
        match self.baseline {
            None => {
                for pair in self.points.windows(2) {
                    draw_line(fb, pair[0].0, pair[0].1, pair[1].0, pair[1].1, self.color);
                }
            }
            Some(mid) => {
                for &(x, y) in self.points {
                    fb.fill(x, y - 1, 1, 3, self.color);
                    let (top, len) = if y < mid { (y + 2, mid - y - 2) } else { (mid + 1, y - mid - 2) };
                    if len > 0 && x % 3 == 0 {
                        fb.fill(x, top, 1, len, self.color);
                    }
                }
            }
        }
    }
}
