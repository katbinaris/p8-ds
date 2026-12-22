//! Key caps and the bottom hint bar, which turns through pages when the hints do not fit.

use crate::tokens::{ADVANCE, CAP_LIP, GLYPH_H, GLYPH_W, TALL_CAP_LIP, TALL_H};
use super::hint_key::{HintKey, HINT_KEY_H};
use super::label::{Align, Label, LabelSize};
use super::step_dot::StepDot;
use crate::draw::{draw_text, draw_text_tall, fill_rect, fill_soft_rect, tall_width};
use crate::font::text_width;
use crate::layout::Rect;
use crate::shift::Shifted;
use p8_core::{FramebufferTarget, PaletteIndex};

const PAD: i32 = 8;
/// Seconds each page of hints stays, and takes to roll in.
const PAGE_SECS: f32 = 3.5;
const ROLL_SECS: f32 = 0.25;

/// Height of a key cap's top face; its darker lip adds `CAP_LIP` below.
pub(super) const CAP_H: i32 = GLYPH_H + 4;
/// Height of the tall key cap's face.
const TALL_CAP_H: i32 = TALL_H + 4;

pub(super) fn key_cap_width(legend: &str) -> i32 {
    (text_width(legend) + 7).max(CAP_H + 2)
}

/// A key cap: a light, rounded top face over a darker lip, which gives
/// the key its depth. The legend is black.
pub fn key_cap(fb: &mut dyn FramebufferTarget, x: i32, y: i32, legend: &str, lit: bool) -> i32 {
    let w = key_cap_width(legend);
    let (top, lip) = if lit { (6, 7) } else { (5, 4) };
    fill_soft_rect(fb, Rect::new(x, y + CAP_LIP, w, CAP_H), PaletteIndex::new(lip));
    fill_soft_rect(fb, Rect::new(x, y, w, CAP_H), PaletteIndex::new(top));
    draw_text(fb, x + (w - text_width(legend) + ADVANCE - GLYPH_W) / 2, y + (CAP_H - GLYPH_H) / 2, legend, PaletteIndex::new(0));
    w
}

/// A key cap with the tall legend, for lists that have to be read rather than glanced at.
pub fn tall_key_cap(fb: &mut dyn FramebufferTarget, x: i32, y: i32, legend: &str) {
    let w = tall_width(legend) + 10;
    fill_soft_rect(fb, Rect::new(x, y + TALL_CAP_LIP, w, TALL_CAP_H), PaletteIndex::new(4));
    fill_soft_rect(fb, Rect::new(x, y, w, TALL_CAP_H), PaletteIndex::new(5));
    draw_text_tall(fb, x + 5, y + (TALL_CAP_H - TALL_H) / 2, legend, PaletteIndex::new(0));
}

pub struct HintBar<'a> {
    /// `(control, action)` pairs. Square brackets round a control are dropped: the key cap
    /// frames it.
    pub hints: &'a [(&'a str, &'a str)],
    /// Seconds, always advancing: turns the pages. 0.0 shows the first.
    pub time: f32,
}

fn legend(control: &str) -> String {
    let name: String = control.chars().filter(|c| !matches!(c, '[' | ']')).collect();
    crate::keys::label(&name).to_string()
}

fn hint_width(hint: &(&str, &str)) -> i32 {
    tall_width(&legend(hint.0)) + 10 + 6 + tall_width(hint.1) + 18
}

impl HintBar<'_> {
    /// Where each page starts and ends in `hints`, for a bar `width` wide.
    fn pages(&self, width: i32) -> Vec<(usize, usize)> {
        let (mut pages, mut start, mut used) = (Vec::new(), 0, PAD);
        for (i, hint) in self.hints.iter().enumerate() {
            if i > start && used + hint_width(hint) - 18 > width - PAD {
                pages.push((start, i));
                (start, used) = (i, PAD);
            }
            used += hint_width(hint);
        }
        pages.push((start, self.hints.len()));
        pages
    }

    fn row(&self, fb: &mut dyn FramebufferTarget, (from, to): (usize, usize), x: i32, y: i32) {
        let mut x = x + PAD;
        for &(control, action) in &self.hints[from..to] {
            let key = legend(control);
            let cap = HintKey { legend: &key };
            let w = cap.width();
            cap.render(fb, x, y - 1);
            Label { text: action, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(11) }
                .render(fb, Rect::new(x + w + 6, y + (HINT_KEY_H - TALL_H) / 2, tall_width(action), TALL_H));
            x += w + 6 + tall_width(action) + 18;
        }
    }

    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: black ground under the hints
        let pages = self.pages(rect.w - if self.hints.len() > 1 { 36 } else { 0 });
        let turn = self.time.max(0.0) / PAGE_SECS;
        let page = turn as usize % pages.len();
        let rolled = (turn.fract() * PAGE_SECS / ROLL_SECS).min(1.0);
        let y = rect.y + (rect.h - HINT_KEY_H - 2) / 2;
        let mut clip = Shifted::new(fb, 0, 0, rect);
        if pages.len() == 1 || rolled >= 1.0 || self.time < PAGE_SECS {
            self.row(&mut clip, pages[page], rect.x, y);
        } else {
            let drop = ((1.0 - rolled) * rect.h as f32) as i32;
            self.row(&mut clip, pages[page], rect.x, y + drop);
            self.row(&mut clip, pages[(page + pages.len() - 1) % pages.len()], rect.x, y + drop - rect.h);
        }
        if pages.len() > 1 {
            for i in 0..pages.len() {
                let x = rect.x + rect.w - 8 - (pages.len() - i) as i32 * 9;
                let color = if i == page { 6 } else { 3 };
                StepDot { color: PaletteIndex::new(color) }.render(fb, Rect::new(x, rect.y + rect.h / 2 - 2, 5, 4));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hint_is_on_some_page() {
        let hints = [("A", "A LONG ACTION NAME"); 6];
        let pages = HintBar { hints: &hints, time: 0.0 }.pages(640);
        assert!(pages.len() > 1);
        assert_eq!((pages[0].0, pages[pages.len() - 1].1), (0, 6));
        assert!(pages.windows(2).all(|p| p[0].1 == p[1].0));
    }
}
