//! The drums in a row, each a miniature over its name; the chosen one is framed.

use crate::draw::focus_ring;
use crate::keys;
use crate::layout::Rect;
use crate::tokens::TALL_H;
use crate::widgets::{Align, DrumIcon, DrumKind, Frame, Label, LabelSize};
use p8_core::{FramebufferTarget, PaletteIndex};

/// The buttons that play the drums in order, live.
const BUTTONS: [&str; 8] = ["UP", "RIGHT", "DOWN", "LEFT", "Y", "X", "B", "A"];

pub struct DrumRow<'a> {
    /// Name and picture of each.
    pub drums: &'a [(&'a str, DrumKind)],
    pub chosen: usize,
    /// The pads are live: each drum shows its button.
    pub live_keys: bool,
}

impl DrumRow<'_> {
    /// The cells share `rect`'s width; a cell is as high as `rect`.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let pitch = rect.w / self.drums.len().max(1) as i32;
        for (i, &(name, kind)) in self.drums.iter().enumerate() {
            let cell = Rect::new(rect.x + i as i32 * pitch, rect.y, pitch - 2, rect.h);
            let chosen = i == self.chosen;
            if chosen {
                Frame::soft(Some(PaletteIndex::new(8)), None).render(fb, cell);
                focus_ring(fb, cell.inset(1), PaletteIndex::new(6));
            }
            DrumIcon::render_mini(kind, fb, Rect::new(cell.x + (cell.w - 72) / 2, cell.y + 6, 72, 66));
            let color = PaletteIndex::new(if chosen { 5 } else { 4 });
            Label { text: name, size: LabelSize::Tall, align: Align::Centre, color }
                .render(fb, Rect::new(cell.x, cell.y + 78, cell.w, TALL_H));
            if let Some(button) = BUTTONS.get(i).filter(|_| self.live_keys) {
                let color = PaletteIndex::new(6);
                Label { text: keys::label(button), size: LabelSize::Tall, align: Align::Right, color }
                    .render(fb, Rect::new(cell.x, cell.y + 3, cell.w - 4, TALL_H));
            }
        }
    }
}
