//! What a control surface is doing, for the big screen: a strip for the hint bar and a 4 x 4
//! legend of what the pads do now. Generic data, so any app with a pad surface can feed it.

use crate::tokens::{GLYPH_H, TALL_H};
use crate::draw::{fill_rect, tall_width};
use super::chip::Chip;
use super::frame::Frame;
use super::label::{Align, Label, LabelSize};
use super::status_bar::{key_cap, CAP_H};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct SurfaceStrip<'a> {
    /// The surface's name on the left cap, e.g. "MIKRO".
    pub name: &'a str,
    /// "=MAIN" when it follows the app's screen, else the screen it shows on its own.
    pub link: &'a str,
    /// Held mode buttons, in the order pressed.
    pub held: &'a [&'a str],
    /// Latest pressed control, flashing for half a second. Empty for none.
    pub flash: &'a str,
    /// What the pads do when no mode is held, e.g. "KEYS C MIN" or "STEPS".
    pub pads: &'a str,
}

impl SurfaceStrip<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: the strip's ground
        let chip_h = TALL_H + 4;
        let y = rect.y + (rect.h - chip_h - 2) / 2;
        let text_y = y + (chip_h - TALL_H) / 2;
        let mut x = rect.x + 8;
        x += key_cap(fb, x, y + (chip_h + 2 - CAP_H) / 2, self.name, true) + 8;
        let text = |fb: &mut dyn FramebufferTarget, x: i32, text: &str, color: u8| {
            let label = Label { text, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(color) };
            label.render(fb, Rect::new(x, text_y, tall_width(text), TALL_H));
        };
        let chip = |fb: &mut dyn FramebufferTarget, x: i32, name: &str, face: u8| {
            let w = tall_width(name) + 10;
            let chip = Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(0) };
            chip.render(fb, Rect::new(x, y, w, chip_h));
        };
        text(fb, x, self.link, 11);
        x += tall_width(self.link) + 14;
        for held in self.held {
            chip(fb, x, held, 6);
            x += tall_width(held) + 10 + 6;
        }
        let right = rect.x + rect.w - 8;
        let pads = tall_width(self.pads);
        text(fb, right - pads, self.pads, 8);
        if !self.flash.is_empty() {
            chip(fb, right - pads - 14 - (tall_width(self.flash) + 10), self.flash, 5);
        }
    }
}

/// A 4 x 4 grid of pad labels, pad 0 at the bottom left; `hit` is drawn inverted.
pub struct PadLegend<'a> {
    pub title: &'a str,
    pub cells: &'a [String],
    pub hit: Option<usize>,
}

impl PadLegend<'_> {
    pub const W: i32 = 4 * 62 + 5 * 3;
    const TITLE_H: i32 = GLYPH_H + 7;
    const CELL_H: i32 = GLYPH_H + 8;
    pub const H: i32 = Self::TITLE_H + 4 * (Self::CELL_H + 2) + 3;

    pub fn render(&self, fb: &mut dyn FramebufferTarget, x: i32, y: i32) {
        let panel = Rect::new(x, y, Self::W, Self::H);
        fill_rect(fb, panel, PaletteIndex::new(0)); // layout: the legend's ground
        Frame { radius: 0, ..Frame::soft(None, Some(PaletteIndex::new(6))) }.render(fb, panel);
        small(self.title, Align::Left, 11).render(fb, Rect::new(x + 5, y + 4, Self::W - 10, GLYPH_H));
        for pad in 0..16usize {
            let (col, row) = ((pad % 4) as i32, 3 - (pad / 4) as i32);
            let cell = Rect::new(x + 3 + col * 65, y + Self::TITLE_H + row * (Self::CELL_H + 2), 62, Self::CELL_H);
            let on = self.hit == Some(pad);
            let label = self.cells.get(pad).map_or("", String::as_str);
            // A chip with no name is the face; its own text is tall, the pads' is small.
            let face = PaletteIndex::new(if on { 6 } else { 2 });
            Chip { name: "", face, ink: face }.render(fb, cell);
            small(label, Align::Centre, if on { 0 } else { 10 }).render(fb, cell);
        }
    }
}

fn small(text: &str, align: Align, color: u8) -> Label<'_> {
    Label { text, size: LabelSize::Small, align, color: PaletteIndex::new(color) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    fn lit(fb: &IndexedFramebuffer, r: Rect, color: u8) -> bool {
        (r.y..r.y + r.h).any(|y| (r.x..r.x + r.w).any(|x| fb.get_pixel(x, y).0 == color))
    }

    #[test]
    fn the_strip_draws_in_its_rect_and_the_flash_only_when_named() {
        let (rect, mut fb) = (Rect::new(0, 458, 640, 22), IndexedFramebuffer::default());
        let strip = |flash| SurfaceStrip { name: "MIKRO", link: "=MAIN", held: &["MUTE"], flash, pads: "STEPS" };
        strip("").render(&mut fb, rect);
        assert!(lit(&fb, rect, 6), "held mode chip is amber");
        assert!(!lit(&fb, Rect::new(0, 0, 640, 458), 6));
        assert!(!lit(&fb, rect, 5), "no flash chip");
        strip("PAD 6").render(&mut fb, rect);
        assert!(lit(&fb, rect, 5));
    }

    #[test]
    fn only_the_hit_cell_is_inverted() {
        let cells: Vec<String> = (1..=16).map(|n| n.to_string()).collect();
        let mut fb = IndexedFramebuffer::default();
        PadLegend { title: "T", cells: &cells, hit: Some(0) }.render(&mut fb, 0, 0);
        // Pad 0 is the bottom left cell: amber there, and nowhere in the top row.
        assert!(lit(&fb, Rect::new(3, 14 + 3 * 17, 62, 15), 6));
        assert!(!lit(&fb, Rect::new(3, 14, 62 * 4, 15), 6));
    }

    #[test]
    fn short_cell_lists_leave_the_rest_blank() {
        let mut fb = IndexedFramebuffer::default();
        PadLegend { title: "T", cells: &[], hit: None }.render(&mut fb, 0, 0);
    }
}
