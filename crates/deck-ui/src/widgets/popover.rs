//! A small box over the middle of the screen with one large value, its place in the range and
//! a line on how to change it. For a value set from a gesture, with no knob on screen.

use crate::layout::Rect;
use crate::tokens::{GLYPH_H, RING_W, TALL_H};
use crate::widgets::overlay::BOX_RADIUS;
use crate::widgets::{Align, Frame, Label, LabelSize, TrackBar};
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct Popover<'a> {
    pub title: &'a str,
    pub value: &'a str,
    /// 0.0..=1.0: where the value sits in its range.
    pub fraction: f32,
    pub hint: &'a str,
}

impl Popover<'_> {
    pub const W: i32 = 260;
    const SCALE: i32 = 5;
    /// The tops of the value, the track and the hint, under the title.
    const VALUE_Y: i32 = 8 + TALL_H + 12;
    const TRACK_Y: i32 = Self::VALUE_Y + GLYPH_H * Self::SCALE + 7;
    const HINT_Y: i32 = Self::TRACK_Y + 6 + 10;
    pub const H: i32 = Self::HINT_Y + TALL_H + 10;

    pub fn render(&self, fb: &mut dyn FramebufferTarget, x: i32, y: i32) {
        let rect = Rect::new(x, y, Self::W, Self::H);
        let ground = Some(PaletteIndex::new(0));
        let ring = Some(PaletteIndex::new(6));
        Frame { radius: BOX_RADIUS, ring_w: RING_W, ..Frame::soft(ground, ring) }.render(fb, rect);
        let mut line = |text: &str, size, color, top: i32, h: i32| {
            Label { text, size, align: Align::Centre, color: PaletteIndex::new(color) }
                .render(fb, Rect::new(x, y + top, Self::W, h));
        };
        line(self.title, LabelSize::Tall, 11, 8, TALL_H);
        line(self.value, LabelSize::Scaled(Self::SCALE), 6, Self::VALUE_Y, GLYPH_H * Self::SCALE);
        line(self.hint, LabelSize::Tall, 4, Self::HINT_Y, TALL_H);
        TrackBar { track: PaletteIndex::new(2), fill: PaletteIndex::new(6), fraction: self.fraction, span: None }
            .render(fb, Rect::new(x + 16, y + Self::TRACK_Y, Self::W - 32, 6));
    }
}
