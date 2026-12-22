//! A framed box drawn over whatever screen is underneath, which is dimmed with a
//! dither so it still shows through. `open` runs 0.0..=1.0 as the box opens or closes.

use crate::tokens::{RING_W, TALL_H};
use crate::draw::{fill_rect, tall_width};
use crate::layout::Rect;
use crate::widgets::{Align, Frame, Label, LabelSize};
use p8_core::{FramebufferTarget, PaletteIndex};

const BAYER_4X4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
/// Corner radius of a box over the screen: rounder than the keys and cells under it.
pub(crate) const BOX_RADIUS: i32 = crate::tokens::BOX_RADIUS;
/// How far the box rises while it opens.
const RISE: f32 = 24.0;

/// Darkens `rect` by painting black over `amount` (0.0..=1.0) of its pixels.
pub fn dim(fb: &mut dyn FramebufferTarget, rect: Rect, amount: f32) {
    let threshold = (amount.clamp(0.0, 1.0) * 16.0) as u8;
    if threshold == 0 {
        return;
    }
    for y in rect.y..rect.y + rect.h {
        let row = &BAYER_4X4[y.rem_euclid(4) as usize];
        for x in rect.x..rect.x + rect.w {
            if row[x.rem_euclid(4) as usize] < threshold {
                fb.set_pixel(x, y, PaletteIndex::new(0));
            }
        }
    }
}

pub struct Modal<'a> {
    /// Where the box sits once open.
    pub rect: Rect,
    /// Area dimmed behind the box.
    pub backdrop: Rect,
    pub title: &'a str,
    pub open: f32,
}

impl Modal<'_> {
    /// Draws the frame and returns the body to draw into, or `None` while the box is still
    /// too small to hold content.
    pub fn render(&self, fb: &mut dyn FramebufferTarget) -> Option<Rect> {
        let open = self.open.clamp(0.0, 1.0);
        // Thirteen sixteenths at most: the box stands out, the screen underneath still shows.
        dim(fb, self.backdrop, open * 0.8125);
        let r = self.rect;
        let h = (r.h as f32 * (0.6 + 0.4 * open)) as i32;
        let y = r.y + ((1.0 - open) * RISE) as i32 + (r.h - h) / 2;
        let rect = Rect::new(r.x, y, r.w, h);
        let black = Some(PaletteIndex::new(0));
        let ring = Some(PaletteIndex::new(if open >= 1.0 { 4 } else { 3 }));
        // The solid shadow lifts the box off the screen.
        Frame { radius: BOX_RADIUS, ring_w: RING_W, shadow: black, ..Frame::soft(black, ring) }.render(fb, rect);
        Label { text: self.title, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(5) }
            .render(fb, Rect::new(rect.x + 16, rect.y + 5, tall_width(self.title), TALL_H));
        fill_rect(fb, Rect::new(rect.x + 8, rect.y + 5 + TALL_H, rect.w - 16, 1), PaletteIndex::new(3)); // layout: the rule under the title
        let body = Rect::new(rect.x, rect.y + TALL_H + 6, rect.w, rect.h - TALL_H - 6);
        (open > 0.7).then(|| body.inset(8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    #[test]
    fn dim_paints_a_share_of_the_pixels() {
        let mut fb = IndexedFramebuffer::default();
        fb.clear(PaletteIndex::new(5));
        dim(&mut fb, Rect::new(0, 0, 8, 8), 0.5);
        let dark = fb.pixels.chunks(640).take(8).flat_map(|r| &r[..8]).filter(|&&p| p == 0);
        assert_eq!(dark.count(), 32);
    }

    #[test]
    fn content_waits_until_mostly_open() {
        let mut fb = IndexedFramebuffer::default();
        let mut modal = Modal {
            rect: Rect::new(100, 100, 200, 150),
            backdrop: Rect::new(0, 0, 640, 480),
            title: "T",
            open: 0.2,
        };
        assert!(modal.render(&mut fb).is_none());
        modal.open = 1.0;
        let body = modal.render(&mut fb).expect("open");
        assert!(body.y > 100 && body.y + body.h < 250);
    }
}
