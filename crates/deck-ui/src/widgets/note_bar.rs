//! A bar of notes against its beats, with the notes being held listed above, each with a
//! meter of how hard it plays.

use crate::tokens::{GLYPH_H, TALL_H};
use crate::draw::{fill_rect, tall_width};
use crate::font::text_width;
use crate::layout::Rect;
use crate::widgets::{Align, Frame, Label, LabelSize, NoteDash, TrackBar};
use p8_core::{FramebufferTarget, PaletteIndex};

/// A note in the bar. All values are 0.0..=1.0: across the bar, and for `height` from the
/// lowest pitch to the highest.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BarNote {
    pub start: f32,
    pub length: f32,
    pub height: f32,
    pub level: f32,
    pub lit: bool,
}

pub struct HeldNote<'a> {
    pub name: &'a str,
    pub level: f32,
}

pub struct NoteBar<'a> {
    pub held: &'a [HeldNote<'a>],
    pub notes: &'a [BarNote],
    pub beats: u8,
    /// The word before the held notes.
    pub held_label: &'a str,
    /// Shown in place of the notes when there are none.
    pub empty: &'a str,
}

/// The row of held notes and the gap under it.
const CHIP_H: i32 = TALL_H + 8;
const HELD_H: i32 = CHIP_H + 8;
const NOTE_H: i32 = 20;

fn ink(i: u8) -> PaletteIndex {
    PaletteIndex::new(i)
}

impl NoteBar<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let title_w = tall_width(self.held_label);
        text(fb, self.held_label, LabelSize::Tall, 11, Rect::new(rect.x + 2, rect.y + 4, title_w, TALL_H));
        let held_at = title_w + 22;
        let room = rect.w - held_at;
        let step = (room / self.held.len().max(1) as i32).min(108);
        for (i, held) in self.held.iter().enumerate() {
            let chip = Rect::new(rect.x + held_at + i as i32 * step, rect.y, step - 6, CHIP_H);
            Frame::soft(Some(ink(2)), None).render(fb, chip);
            let name_w = tall_width(held.name);
            text(fb, held.name, LabelSize::Tall, 5, Rect::new(chip.x + 4, chip.y + (CHIP_H - TALL_H) / 2, name_w, TALL_H));
            let from = chip.x + 8 + name_w;
            let width = chip.x + chip.w - 4 - from;
            if width > 3 {
                let meter = TrackBar { track: ink(3), fill: ink(6), fraction: held.level, span: None };
                meter.render(fb, Rect::new(from, chip.y + (CHIP_H - 6) / 2, width, 6));
            }
        }

        let plot = Rect::new(rect.x, rect.y + HELD_H, rect.w, rect.h - HELD_H);
        Frame::soft(Some(ink(8)), None).render(fb, plot);
        let beats = i32::from(self.beats.max(1));
        for beat in 0..beats {
            let x = plot.x + beat * plot.w / beats;
            if beat > 0 {
                fill_rect(fb, Rect::new(x, plot.y, 1, plot.h), ink(3)); // layout: beat line
            }
            let number = (beat + 1).to_string();
            text(fb, &number, LabelSize::Small, 10, Rect::new(x + 4, plot.y + 3, text_width(&number), GLYPH_H));
        }
        if self.notes.is_empty() {
            let x = plot.x + (plot.w - tall_width(self.empty)) / 2;
            let at = Rect::new(x, plot.y + plot.h / 2 - TALL_H / 2, tall_width(self.empty), TALL_H);
            text(fb, self.empty, LabelSize::Tall, 4, at);
        }
        // Notes sit between the beat numbers and the bottom edge.
        let travel = (plot.h - NOTE_H - GLYPH_H - 13).max(0);
        for note in self.notes {
            let x = plot.x + 2 + (note.start.clamp(0.0, 1.0) * plot.w as f32) as i32;
            let w = ((note.length * plot.w as f32) as i32 - 1).max(3).min(plot.x + plot.w - x - 2);
            if w <= 0 {
                continue;
            }
            let bottom = plot.y + plot.h - 6 - (note.height.clamp(0.0, 1.0) * travel as f32) as i32;
            let h = 6 + (note.level.clamp(0.0, 1.0) * (NOTE_H - 6) as f32) as i32;
            NoteDash { focused: note.lit, soft: true }.render(fb, Rect::new(x, bottom - h, w, h));
        }
    }
}

/// A line of text in a box that places it exactly.
fn text(fb: &mut dyn FramebufferTarget, text: &str, size: LabelSize, color: u8, rect: Rect) {
    Label { text, size, align: Align::Left, color: ink(color) }.render(fb, rect);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    #[test]
    fn eight_held_and_many_notes_stay_inside() {
        let held: Vec<HeldNote> = (0..8).map(|_| HeldNote { name: "C#3", level: 1.0 }).collect();
        let notes: Vec<BarNote> = (0..49)
            .map(|i| BarNote { start: i as f32 / 48.0, length: 0.2, height: (i % 2) as f32, level: 1.0, lit: i == 0 })
            .collect();
        let rect = Rect::new(20, 40, 560, 170);
        let mut fb = IndexedFramebuffer::default();
        NoteBar { held: &held, notes: &notes, beats: 4, held_label: "HELD", empty: "" }.render(&mut fb, rect);
        let outside = (0..480).flat_map(|y| (0..640).map(move |x| (x, y))).any(|(x, y)| {
            fb.get_pixel(x, y).0 != 0 && !(x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h)
        });
        assert!(!outside);
    }
}
