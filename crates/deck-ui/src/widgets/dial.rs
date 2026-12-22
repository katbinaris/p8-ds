//! The knob used on every screen, drawn for a small display: a `KnobFace` with its label
//! above and its value below, and a ring that flashes as it takes focus.

use crate::tokens::{GLYPH_H, TALL_H};
use crate::draw::tall_width;
use crate::font::text_width;
use crate::layout::Rect;
use crate::widgets::{Align, FlashRing, KnobFace, Label, LabelSize};
use p8_core::{FramebufferTarget, PaletteIndex};

/// Radius of the whole knob at full size; all other lengths are parts of it.
const FULL: f32 = 31.0;
/// How far the lip reaches below the centre, in the same units.
const FOOT: f32 = 27.6;
/// Height the label and the value take besides the knob itself.
const TEXT_ROOM: i32 = LABEL_H + TALL_H + 9;

/// Height of the label line.
const LABEL_H: i32 = TALL_H;

pub struct RotaryDial<'a> {
    pub label: &'a str,
    pub value: f32, // 0.0 ..= 1.0
    /// Shown under the knob. Square brackets are dropped.
    pub value_text: &'a str,
    pub focused: bool,
    /// Greyed out, for a knob that has no effect just now.
    pub dimmed: bool,
    /// The arc is lit from the middle to the value, not from the start.
    pub bipolar: bool,
    /// 0.0..=1.0: a ring that flashes and fades when the knob takes focus.
    pub pulse: f32,
}

impl RotaryDial<'_> {
    /// The radius, the height of the lip, the top of the label and the centre in `rect`.
    fn layout(rect: Rect) -> (f32, i32, i32, (i32, i32)) {
        let fit = ((rect.h - TEXT_ROOM - 4) / 2).min(rect.w / 2 - 1);
        let r = (fit as f32).clamp(9.0, FULL);
        let foot = (FOOT * r / FULL).round() as i32;
        let block = r as i32 + foot + TEXT_ROOM;
        let top = rect.y + (rect.h - block).max(0) / 2;
        (r, foot, top, (rect.x + rect.w / 2, top + LABEL_H + 2 + r as i32))
    }

    /// Where a mark beside the label goes, drawn in `rect`: just left of it, level with it.
    pub fn mark_at(&self, rect: Rect) -> (i32, i32) {
        let (_, _, top, at) = Self::layout(rect);
        (at.0 - tall_width(self.label).min(rect.w) / 2 - 8, top + TALL_H / 2)
    }

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let (r, foot, top, at) = Self::layout(rect);
        let radius = r as i32;
        let (label_ink, ink) = match (self.dimmed, self.focused) {
            (true, _) => (10, 10),
            (false, true) => (6, 6),
            (false, false) => (5, 15),
        };
        // A name too long for the large font is set small, a little higher than centred.
        let y = top + (LABEL_H - GLYPH_H) / 2 - 1;
        line(fb, self.label, rect.w, at.0, (top, y), PaletteIndex::new(label_ink));

        KnobFace { value: self.value, focused: self.focused, dimmed: self.dimmed, bipolar: self.bipolar }.render(fb, at, radius);
        if self.focused {
            FlashRing { pulse: self.pulse }.render(fb, at, radius);
        }

        let text: String = self.value_text.chars().filter(|c| !matches!(c, '[' | ']')).collect();
        let y = at.1 + foot + 3;
        line(fb, &text, rect.w, at.0, (y, y), PaletteIndex::new(ink));
    }
}

/// `text` centred on `middle`: large at `tall_y` where it fits in `room`, else small at `small_y`.
fn line(fb: &mut dyn FramebufferTarget, text: &str, room: i32, middle: i32, (tall_y, small_y): (i32, i32), color: PaletteIndex) {
    let (size, width, y) = if tall_width(text) <= room {
        (LabelSize::Tall, tall_width(text), tall_y)
    } else {
        (LabelSize::Small, text_width(text), small_y)
    };
    let rect = Rect::new(middle - width / 2, y, width, size.height());
    Label { text, size, align: Align::Left, color }.render(fb, rect);
}

#[cfg(test)]
#[path = "dial_tests.rs"]
mod tests;
