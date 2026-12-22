//! One step of a sequencer: off, on, playing or muted.

use crate::draw::{draw_soft_rect, fill_soft_rect, KEY_LIP};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct StepCell {
    /// The step plays a note: a raised key.
    pub on: bool,
    /// The playhead is on it.
    pub playing: bool,
    /// Its row is muted, so an on step is dimmed.
    pub muted: bool,
    /// Lightens an off step, to tell every other group of four apart.
    pub alternate: bool,
    /// 0.0..=1.0: flashes a sounding step the moment it plays.
    pub pulse: f32,
}

impl StepCell {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, cell: Rect) {
        if !self.on {
            let idle = if self.playing { 4 } else if self.alternate { 8 } else { 2 };
            return fill_soft_rect(fb, cell, PaletteIndex::new(idle));
        }
        let face = match (self.muted, self.playing) {
            (true, _) => 12,
            (false, true) => 15,
            (false, false) => 5,
        };
        // A raised step, like a Quadra key cap: the face over a darker lip.
        let lip = if face == 12 { 2 } else { 4 };
        fill_soft_rect(fb, cell, PaletteIndex::new(lip));
        fill_soft_rect(fb, Rect::new(cell.x, cell.y, cell.w, cell.h - KEY_LIP), PaletteIndex::new(face));
        // A step that is sounding now jumps out past its cell.
        if self.playing && !self.muted {
            draw_soft_rect(fb, cell.inset(-1), PaletteIndex::new(6));
            if self.pulse > 0.0 {
                let flare = cell.inset(-2 - (self.pulse * 2.0) as i32);
                draw_soft_rect(fb, flare, PaletteIndex::new(if self.pulse > 0.5 { 15 } else { 7 }));
            }
        }
    }
}
