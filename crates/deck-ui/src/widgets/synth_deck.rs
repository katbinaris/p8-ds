//! A synth's knobs a page at a time, over the chips that name the pages.

use crate::draw::{tall_width, GAP};
use crate::layout::Rect;
use crate::widgets::{Chip, MotionKnob, PageDot, Panel, ScrollArrow};
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct DeckPage<'a> {
    pub name: &'a str,
    /// Its knobs hold motion.
    pub dot: bool,
}

pub struct SynthDeck<'a> {
    pub title: &'a str,
    /// The knobs in view.
    pub knobs: &'a [MotionKnob<'a>],
    pub knob_w: i32,
    /// Margin left of the first knob.
    pub left: i32,
    /// Knobs lie off the row, before and after.
    pub before: bool,
    pub after: bool,
    pub pages: &'a [DeckPage<'a>],
    pub page: usize,
}

fn ink(i: u8) -> PaletteIndex {
    PaletteIndex::new(i)
}

/// The page chips: equal where every name fits that way, else each as wide as its name with
/// the room left over shared out, so a long name is not cut off.
pub fn page_chips(names: &[&str], strip: Rect) -> Vec<Rect> {
    let count = names.len().max(1) as i32;
    let width = (strip.w / count).min(78);
    let widths: Vec<i32> = names.iter().map(|n| tall_width(n)).collect();
    let fits = widths.iter().all(|&w| w + 2 <= width - 4 - 2 * GAP);
    let spare = (strip.w - widths.iter().sum::<i32>()) / count;
    let mut x = strip.x;
    widths
        .into_iter()
        .map(|name| {
            let step = if fits { width } else { name + spare };
            let chip = Rect::new(x, strip.y + 8, step - if fits { 4 + 2 * GAP } else { 2 + GAP }, 22);
            x += step;
            chip
        })
        .collect()
}

impl SynthDeck<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let body = Panel { rect, title: self.title, active: true }.render(fb);
        let (knobs, strip) = body.split_bottom(34);
        for (slot, knob) in self.knobs.iter().enumerate() {
            knob.render(fb, Rect::new(knobs.x + self.left + slot as i32 * self.knob_w, knobs.y, self.knob_w, knobs.h));
        }
        let middle = knobs.y + knobs.h / 2 - 6;
        if self.before {
            ScrollArrow { left: true, tall: true }.render(fb, knobs.x, middle);
        }
        if self.after {
            ScrollArrow { left: false, tall: true }.render(fb, knobs.x + knobs.w - 8, middle);
        }

        let names: Vec<&str> = self.pages.iter().map(|p| p.name).collect();
        for (i, (page, chip)) in self.pages.iter().zip(page_chips(&names, strip)).enumerate() {
            let (face, text) = if i == self.page { (6, 0) } else { (2, 11) };
            Chip { name: page.name, face: ink(face), ink: ink(text) }.render(fb, chip);
            if page.dot {
                // On the lit chip the amber would not show.
                let color = if i == self.page { ink(0) } else { PaletteIndex::MOTION };
                PageDot { color }.render(fb, Rect::new(chip.x + chip.w - 9, chip.y + 3, 6, 6));
            }
        }
    }
}
