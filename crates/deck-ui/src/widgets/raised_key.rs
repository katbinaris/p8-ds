//! A raised key: a face over a darker lip.

use crate::draw::fill_soft_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct RaisedKey {
    pub face: PaletteIndex,
    /// The colour of the lip.
    pub edge: PaletteIndex,
    /// Pixels of lip under the face.
    pub lip: i32,
}

impl RaisedKey {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_soft_rect(fb, rect, self.edge);
        fill_soft_rect(fb, Rect::new(rect.x, rect.y, rect.w, rect.h - self.lip), self.face);
    }
}
