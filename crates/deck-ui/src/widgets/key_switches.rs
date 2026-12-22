//! Switches stepped by one button each: a key cap, then the value between chevrons.

use super::label::{Align, Label, LabelSize};
use super::status_bar::key_cap;
use crate::font::text_width;
use crate::layout::Rect;
use crate::tokens::GLYPH_H;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct KeySwitch<'a> {
    /// The legend on the cap, as it should read on this machine.
    pub key: &'a str,
    pub name: &'a str,
    pub ink: PaletteIndex,
}

pub struct KeySwitches<'a> {
    /// The first one ends at the right edge; the others follow to its left.
    pub switches: &'a [KeySwitch<'a>],
}

impl KeySwitches<'_> {
    /// `x` is the right edge, not the left.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, x: i32, y: i32) {
        let mut x = x;
        for switch in self.switches {
            let text = format!("< {} >", switch.name);
            let width = text_width(&text);
            x -= width + 30;
            key_cap(fb, x, y, switch.key, false);
            let label = Label { text: &text, size: LabelSize::Small, align: Align::Left, color: switch.ink };
            label.render(fb, Rect::new(x + 20, y + 2, width, GLYPH_H));
        }
    }
}
