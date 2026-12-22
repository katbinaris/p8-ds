//! A page of grain knobs in a panel, over the voices and the pages as chips.

use crate::layout::Rect;
use crate::tokens::TALL_H;
use crate::widgets::{Chip, KeySwitch, KeySwitches, Panel, RotaryDial};
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct GrainDeck<'a> {
    pub title: &'a str,
    /// On the title line, ending at its right.
    pub switches: &'a [KeySwitch<'a>],
    pub knobs: &'a [RotaryDial<'a>],
    pub voices: &'a [Chip<'a>],
    pub pages: &'a [&'a str],
    pub page: usize,
}

impl GrainDeck<'_> {
    const KNOB_W: i32 = 120;

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let body = Panel { rect, title: self.title, active: true }.render(fb);
        let (area, strip) = body.split_bottom(34);
        // On the panel's title line, clear of the knobs under it.
        KeySwitches { switches: self.switches }.render(fb, area.x + area.w, area.y - 16);
        for (i, knob) in self.knobs.iter().enumerate() {
            let x = area.x + 10 + i as i32 * Self::KNOB_W;
            knob.render(fb, Rect::new(x, area.y, Self::KNOB_W, area.h));
        }
        for (i, voice) in self.voices.iter().enumerate() {
            voice.render(fb, Rect::new(strip.x + i as i32 * 66, strip.y + 8, 60, TALL_H + 8));
        }
        for (i, name) in self.pages.iter().enumerate() {
            let x = strip.x + strip.w - (3 - i as i32) * 78 + 6;
            let (face, ink) = if i == self.page { (5, 0) } else { (2, 4) };
            let chip = Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(ink) };
            chip.render(fb, Rect::new(x, strip.y + 8, 72, TALL_H + 8));
        }
    }
}
