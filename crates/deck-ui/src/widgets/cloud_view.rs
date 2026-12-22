//! The turnable orthographic view behind the pixel cloud.

use crate::layout::Rect;

/// Size of the floor, along the lanes and across them, and the tallest point.
const LENGTH: f32 = 300.0;
const DEPTH: f32 = 180.0;
const HEIGHT: f32 = 60.0;
/// Room kept clear at the sides for lane names.
const MARGIN: f32 = 32.0;

pub struct Projection {
    yaw: (f32, f32),
    tilt: (f32, f32),
    scale: f32,
    offset: (f32, f32),
}

impl Projection {
    /// A view at `yaw` and `tilt` degrees, scaled and centred to fill `rect`.
    pub fn fit(yaw: f32, tilt: f32, rect: Rect) -> Self {
        let mut view = Self {
            yaw: yaw.to_radians().sin_cos(),
            tilt: tilt.to_radians().sin_cos(),
            scale: 1.0,
            offset: (0.0, 0.0),
        };
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for (u, w, h) in (0..8).map(|i| ((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32 * HEIGHT)) {
            let (x, y) = view.point(u, w, h);
            lo = (lo.0.min(x), lo.1.min(y));
            hi = (hi.0.max(x), hi.1.max(y));
        }
        view.scale = ((rect.w as f32 - 2.0 * MARGIN) / (hi.0 - lo.0).max(1.0))
            .min((rect.h as f32 - 8.0) / (hi.1 - lo.1).max(1.0))
            .min(1.4);
        view.offset = (
            rect.x as f32 + rect.w as f32 / 2.0 - (lo.0 + hi.0) / 2.0 * view.scale,
            rect.y as f32 + rect.h as f32 / 2.0 - (lo.1 + hi.1) / 2.0 * view.scale,
        );
        view
    }

    /// Distance into the screen of the floor point under `(u, w)`; larger is farther.
    pub fn depth(&self, u: f32, w: f32) -> f32 {
        -(u - 0.5) * LENGTH * self.yaw.0 + (w - 0.5) * DEPTH * self.yaw.1
    }

    /// The screen position of `u` along the lanes, `w` across them and height `h`.
    pub fn point(&self, u: f32, w: f32, h: f32) -> (f32, f32) {
        let x = (u - 0.5) * LENGTH * self.yaw.1 + (w - 0.5) * DEPTH * self.yaw.0;
        let y = -self.depth(u, w) * self.tilt.0 - h * self.tilt.1;
        (self.offset.0 + x * self.scale, self.offset.1 + y * self.scale)
    }
}
