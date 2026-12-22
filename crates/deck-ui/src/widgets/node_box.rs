//! A box in a signal path: a source's chip, a processing block, or a titled frame.

use crate::tokens::{TALL_H};
use crate::draw::{draw_soft_rect, draw_text_scaled, draw_text_tall, fill_soft_rect, tall_width};
use crate::font::text_width;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// A solid chip with its name in the middle.
    Chip,
    /// A frame with its name large at the top left and a detail along the foot.
    Block,
    /// A frame with its name large and centred at the top, for other parts to fill.
    Titled,
}

pub struct NodeBox<'a> {
    pub kind: NodeKind,
    pub name: &'a str,
    /// Only a block shows it.
    pub detail: &'a str,
    /// A chip is sounding, or a block's processing is in use.
    pub lit: bool,
}

impl NodeBox<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if self.kind == NodeKind::Chip {
            fill_soft_rect(fb, rect, PaletteIndex::new(if self.lit { 6 } else { 2 }));
            let x = rect.x + (rect.w - tall_width(self.name)) / 2;
            let ink = PaletteIndex::new(if self.lit { 0 } else { 5 });
            return draw_text_tall(fb, x, rect.y + (rect.h - TALL_H) / 2, self.name, ink);
        }
        // A quiet fill inside a slight grey frame.
        fill_soft_rect(fb, rect, PaletteIndex::new(8));
        draw_soft_rect(fb, rect, PaletteIndex::new(3));
        let x = if self.kind == NodeKind::Titled { rect.x + (rect.w - text_width(self.name) * 2) / 2 } else { rect.x + 12 };
        draw_text_scaled(fb, x, rect.y + 8, self.name, PaletteIndex::new(5), 2);
        if self.kind == NodeKind::Block {
            let color = PaletteIndex::new(if self.lit { 6 } else { 10 });
            draw_text_tall(fb, rect.x + 12, rect.y + rect.h - TALL_H - 6, self.detail, color);
        }
    }
}
