//! Draws into part of another target, moved by an offset. Screen transitions use it to
//! draw two whole screens side by side without an offscreen buffer.

use crate::layout::Rect;
use p8_core::{ColorLut, FramebufferTarget, PaletteIndex};

pub struct Shifted<'a> {
    inner: &'a mut dyn FramebufferTarget,
    dx: i32,
    dy: i32,
    /// Visible area in the inner target's coordinates.
    clip: Rect,
}

impl<'a> Shifted<'a> {
    /// Pixels drawn at `(x, y)` land at `(x + dx, y + dy)`, and only inside `clip`.
    pub fn new(inner: &'a mut dyn FramebufferTarget, dx: i32, dy: i32, clip: Rect) -> Self {
        Self { inner, dx, dy, clip }
    }

    fn visible(&self, x: i32, y: i32) -> bool {
        let c = self.clip;
        x >= c.x && y >= c.y && x < c.x + c.w && y < c.y + c.h
    }
}

impl FramebufferTarget for Shifted<'_> {
    fn palette(&self) -> &ColorLut {
        self.inner.palette()
    }

    fn set_palette(&mut self, palette: &ColorLut) {
        self.inner.set_palette(palette);
    }

    fn width(&self) -> usize {
        self.inner.width()
    }

    fn height(&self) -> usize {
        self.inner.height()
    }

    /// Clears the visible area only; the rest belongs to another screen.
    fn clear(&mut self, color: PaletteIndex) {
        let c = self.clip;
        self.inner.fill(c.x, c.y, c.w, c.h, color);
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: PaletteIndex) {
        let c = self.clip;
        let (x, y) = (x + self.dx, y + self.dy);
        let (left, top) = (x.max(c.x), y.max(c.y));
        let (right, bottom) = ((x + w).min(c.x + c.w), (y + h).min(c.y + c.h));
        if left < right && top < bottom {
            self.inner.fill(left, top, right - left, bottom - top, color);
        }
    }

    #[inline]
    fn set_pixel(&mut self, x: i32, y: i32, color: PaletteIndex) {
        let (x, y) = (x + self.dx, y + self.dy);
        if self.visible(x, y) {
            self.inner.set_pixel(x, y, color);
        }
    }

    fn get_pixel(&self, x: i32, y: i32) -> PaletteIndex {
        self.inner.get_pixel(x + self.dx, y + self.dy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    #[test]
    fn offsets_and_clips() {
        let mut fb = IndexedFramebuffer::default();
        {
            let mut half = Shifted::new(&mut fb, -100, 0, Rect::new(0, 0, 50, 480));
            half.clear(PaletteIndex::new(3));
            half.set_pixel(110, 5, PaletteIndex::new(6)); // lands at x 10
            half.set_pixel(200, 5, PaletteIndex::new(6)); // x 100, outside the clip
        }
        assert_eq!(fb.get_pixel(10, 5), PaletteIndex::new(6));
        assert_eq!(fb.get_pixel(49, 0), PaletteIndex::new(3));
        assert_eq!(fb.get_pixel(50, 0), PaletteIndex::new(0));
        assert_eq!(fb.get_pixel(100, 5), PaletteIndex::new(0));
    }
}
