//! A line of text in a box: small, tall or scaled; left, centred or right.

use crate::tokens::{GLYPH_H, TALL_H};
use crate::draw::{draw_text, draw_text_scaled, draw_text_tall, tall_width};
use crate::font::text_width;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LabelSize {
    /// 5 x 7.
    Small,
    /// 6 x 14, the readable size.
    Tall,
    /// The small font in blocks this many pixels square.
    Scaled(i32),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

impl LabelSize {
    pub fn height(self) -> i32 {
        match self {
            LabelSize::Small => GLYPH_H,
            LabelSize::Tall => TALL_H,
            LabelSize::Scaled(scale) => GLYPH_H * scale,
        }
    }
}

pub struct Label<'a> {
    pub text: &'a str,
    pub size: LabelSize,
    pub align: Align,
    pub color: PaletteIndex,
}

impl Label<'_> {
    /// Draws in `rect`, centred on its height. A box as high as the text places its top.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let (width, height) = match self.size {
            LabelSize::Small => (text_width(self.text), GLYPH_H),
            LabelSize::Tall => (tall_width(self.text), TALL_H),
            LabelSize::Scaled(scale) => (text_width(self.text) * scale, GLYPH_H * scale),
        };
        let x = match self.align {
            Align::Left => rect.x,
            Align::Centre => rect.x + (rect.w - width) / 2,
            Align::Right => rect.x + rect.w - width,
        };
        let y = rect.y + (rect.h - height) / 2;
        match self.size {
            LabelSize::Small => draw_text(fb, x, y, self.text, self.color),
            LabelSize::Tall => draw_text_tall(fb, x, y, self.text, self.color),
            LabelSize::Scaled(scale) => draw_text_scaled(fb, x, y, self.text, self.color, scale),
        }
    }
}
