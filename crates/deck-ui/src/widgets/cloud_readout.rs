//! The upper half of the grain screen: the source cloud in a panel, the voice's figures beside
//! it, and under them the plot of its recent grains.

use crate::layout::Rect;
use crate::tokens::TALL_H;
use crate::widgets::grain_trail::{GrainTrail, Stroke};
use crate::widgets::{CloudLane, Figure, Panel, PixelCloud};
use p8_core::FramebufferTarget;

/// Width of the column beside the cloud.
const SIDE_W: i32 = 172;
/// Height of the panel with the grains.
const TRAIL_H: i32 = 108;
/// Height of one figure.
const FIGURE_H: i32 = 16;

pub struct CloudReadout<'a> {
    pub title: &'a str,
    pub lanes: &'a [CloudLane<'a>],
    /// The viewpoint, in degrees.
    pub yaw: f32,
    pub tilt: f32,
    /// Bands per harmonic instead of one cloud per lane.
    pub harmonics: bool,
    /// Loudness now, 0.0..=1.0.
    pub energy: f32,
    /// Seconds, always advancing.
    pub time: f32,
    /// Name and value, one line each.
    pub figures: &'a [(&'a str, &'a str)],
    /// The title of the panel with the grains.
    pub trail_title: &'a str,
    pub strokes: &'a [Stroke],
}

impl CloudReadout<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let body = Panel { rect, title: self.title, active: true }.render(fb);
        let (surface, side) = body.split_left(body.w - SIDE_W);
        PixelCloud { lanes: self.lanes, yaw: self.yaw, tilt: self.tilt, harmonics: self.harmonics, energy: self.energy, time: self.time }
            .render(fb, surface);
        for (i, (label, value)) in self.figures.iter().enumerate() {
            Figure { label, value }.render(fb, Rect::new(side.x, side.y + i as i32 * FIGURE_H, side.w, TALL_H));
        }
        let (_, low) = side.split_bottom(TRAIL_H);
        let inner = Panel { rect: low, title: self.trail_title, active: false }.render(fb);
        GrainTrail { strokes: self.strokes }.render(fb, inner);
    }
}
