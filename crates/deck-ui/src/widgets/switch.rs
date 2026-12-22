//! An on/off cell with its word: square under a ring (a mixer's MUTE and SOLO), or a rounded
//! face with a send level along its foot (the routing grid).

use super::{Align, Label, LabelSize, MarkerLine};
use crate::draw::{draw_soft_rect, fill_rect, fill_soft_rect};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct Switch<'a> {
    pub label: &'a str,
    pub face: PaletteIndex,
    pub ink: PaletteIndex,
    /// A soft ring round the cell.
    pub ring: Option<PaletteIndex>,
    /// The face itself has soft corners.
    pub rounded: bool,
    /// How far the word sits above the middle.
    pub lift: i32,
    /// A level along the foot, 0.0..=1.0.
    pub bar: Option<f32>,
    pub bar_color: PaletteIndex,
}

impl Switch<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if self.rounded {
            fill_soft_rect(fb, rect, self.face);
        } else {
            fill_rect(fb, rect, self.face);
        }
        if let Some(ring) = self.ring {
            draw_soft_rect(fb, rect, ring);
        }
        if let Some(fraction) = self.bar {
            let foot = Rect::new(rect.x + 2, rect.y + rect.h - 5, (fraction.clamp(0.0, 1.0) * (rect.w - 4) as f32) as i32, 4);
            MarkerLine { color: self.bar_color }.render(fb, foot);
        }
        let label = Label { text: self.label, size: LabelSize::Tall, align: Align::Centre, color: self.ink };
        label.render(fb, Rect::new(rect.x, rect.y - self.lift, rect.w, rect.h));
    }
}
