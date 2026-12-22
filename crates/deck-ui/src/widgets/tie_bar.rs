//! The low bar across the cells a held step still sounds in.

use crate::draw::fill_rect;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct TieBar {
    /// Its row is muted.
    pub muted: bool,
    /// The playhead is on this stretch.
    pub playing: bool,
}

impl TieBar {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let color = match (self.muted, self.playing) {
            (true, _) => 3,
            (false, true) => 10,
            (false, false) => 4,
        };
        fill_rect(fb, rect, PaletteIndex::new(color));
    }
}
