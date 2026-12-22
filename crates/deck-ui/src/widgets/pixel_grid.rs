//! The coarse grid the effect pictures are drawn on: odd width, so the mirror has a
//! middle column and the two halves match exactly.

use crate::draw::{draw_text_scaled, fill_rect};
use crate::font::text_width;
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub const CELL: i32 = 3;

pub struct Grid<'a> {
    fb: &'a mut dyn FramebufferTarget,
    left: i32,
    top: i32,
    pub w: i32,
    pub h: i32,
    pub mid: i32,
}

impl<'a> Grid<'a> {
    pub fn new(fb: &'a mut dyn FramebufferTarget, rect: Rect) -> Self {
        let w = (rect.w / CELL - 1) | 1;
        let left = rect.x + (rect.w - w * CELL) / 2;
        Self { fb, left, top: rect.y, w, h: rect.h / CELL, mid: w / 2 }
    }

    pub fn block(&mut self, x: i32, y: i32, wide: i32, tall: i32, color: u8) {
        let (x1, y1) = ((x + wide).min(self.w), (y + tall).min(self.h));
        let (x, y) = (x.max(0), y.max(0));
        if x1 > x && y1 > y {
            let at = Rect::new(self.left + x * CELL, self.top + y * CELL, (x1 - x) * CELL, (y1 - y) * CELL);
            fill_rect(self.fb, at, PaletteIndex::new(color));
        }
    }

    pub fn put(&mut self, x: i32, y: i32, color: u8) {
        self.block(x, y, 1, 1, color);
    }

    /// The pixel and its mirror image across the middle column.
    pub fn pair(&mut self, x: i32, y: i32, color: u8) {
        self.put(x, y, color);
        self.put(self.w - 1 - x, y, color);
    }

    /// A circle one pixel thick; `dotted` leaves every other pixel out.
    pub fn ring(&mut self, cx: i32, cy: i32, r: i32, color: u8, dotted: bool) {
        for dy in -r - 1..=r + 1 {
            for dx in -r - 1..=r + 1 {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if (d - r as f32).abs() < 0.5 && (!dotted || (dx.abs() + dy.abs()) % 3 == 0) {
                    self.put(cx + dx, cy + dy, color);
                }
            }
        }
    }

    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, color: u8) {
        for dy in -r..=r {
            let half = (((r as f32 + 0.35).powi(2) - (dy * dy) as f32).max(0.0)).sqrt() as i32;
            self.block(cx - half, cy + dy, 2 * half + 1, 1, color);
        }
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, color: u8) {
        let at = (self.left + x * CELL, self.top + y * CELL);
        draw_text_scaled(self.fb, at.0, at.1, text, PaletteIndex::new(color), CELL);
    }

    pub fn centred(&mut self, x: i32, y: i32, text: &str, color: u8) {
        self.text(x - text_width(text) / 2, y, text, color);
    }

    /// Mode at the top left, time at the top right.
    pub fn head(&mut self, mode: &str, time: &str) {
        self.text(3, 2, mode, 6);
        self.text(self.w - 3 - text_width(time), 2, time, 5);
    }
}

/// What the effect has been playing, loudest sample per frame, newest first, 60 a second.
#[derive(Clone, Copy, Default)]
pub struct Heard<'a> {
    pub sent: &'a [f32],
    pub left: &'a [f32],
    pub right: &'a [f32],
}

impl Heard<'_> {
    /// The level `secs` ago, 0.0..=1.0.
    pub fn at(history: &[f32], secs: f32) -> f32 {
        let i = (secs.max(0.0) * 60.0) as usize;
        let level = |i: usize| history.get(i).copied().unwrap_or(0.0);
        level(i).max(level(i + 1)).clamp(0.0, 1.0)
    }

    /// Ages in seconds at which a sound started, newest first, with its level.
    pub fn hits(history: &[f32]) -> impl Iterator<Item = (f32, f32)> + '_ {
        (0..history.len().saturating_sub(8)).filter_map(move |i| {
            let now = history[i];
            let loudest = |h: &[f32]| h.iter().fold(0.0f32, |m, &v| m.max(v));
            // The peak of a rise well above what came just before it.
            let rose = now > loudest(&history[i + 2..i + 8]) * 1.6 + 0.08;
            let peak = now >= history[i + 1] && now > loudest(&history[i.saturating_sub(3)..i]);
            (rose && peak).then(|| (i as f32 / 60.0, now))
        })
    }
}
