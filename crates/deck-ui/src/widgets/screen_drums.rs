//! The drums screen: the eight drums in a row, the chosen one drawn large with its name, and its
//! six knobs beside it, or in one row under it where the screen is tall enough.

use super::{
    Align, DrumIcon, DrumKnobs, DrumKind, DrumRow, HeaderContent, HintBar, Label, LabelSize, RotaryDial, NAV_H,
};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::{FOOTER_H, TALL_H};
use p8_core::{FramebufferTarget, PaletteIndex};

/// Height of a drum in the row.
const CELL_H: i32 = 96;
/// Side of the square the large drum is drawn in, and on a tall screen.
const PICTURE: i32 = 210;
const TALL_PICTURE: i32 = 288;
/// From the drum row down to the large drum.
const PICTURE_AT: i32 = 40;
/// The knob row of a tall screen, and what it takes with the gap under it.
const KNOB_ROW_H: i32 = 140;
const KNOB_ROW_AT: i32 = KNOB_ROW_H + 2;

pub struct ScreenDrums<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    /// Name and kind of each drum, in the row.
    pub drums: &'a [(&'a str, DrumKind)],
    pub chosen: usize,
    /// The pads are live: each drum shows its button.
    pub live_keys: bool,
    /// The chosen drum's name, large.
    pub title: &'a str,
    /// The chosen drum, as its knobs set it.
    pub picture: DrumIcon,
    /// What is said under the picture: a message, where the drum plays, or LIVE PADS.
    pub note: &'a str,
    /// The drum's knobs: two rows of three, or one row on a tall screen.
    pub knobs: &'a [RotaryDial<'a>],
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenDrums<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let top = rect.y + NAV_H + 6;
        let under = top + CELL_H + 8;
        // Tall: room for the large picture over a row of knobs.
        let tall = rect.h >= under - rect.y + PICTURE_AT + TALL_PICTURE + KNOB_ROW_AT + FOOTER_H;
        let (row_x, row_w) = if tall { (8, rect.w - 16) } else { (9, rect.w - 9) };
        DrumRow { drums: self.drums, chosen: self.chosen, live_keys: self.live_keys }
            .render(fb, Rect::new(rect.x + row_x, top, row_w, CELL_H));
        let size = LabelSize::Scaled(3);
        let text_x = rect.x + if tall { 16 } else { 28 };
        Label { text: self.title, size, align: Align::Left, color: PaletteIndex::new(5) }
            .render(fb, Rect::new(text_x, under + 10, PICTURE, size.height()));
        let side = if tall { TALL_PICTURE } else { PICTURE };
        let picture_x = if tall { (rect.w - side) / 2 } else { 20 };
        self.picture.render(fb, Rect::new(rect.x + picture_x, under + PICTURE_AT, side, side));
        let note_y = if tall { under + PICTURE_AT + side + 26 } else { rect.y + rect.h - 40 };
        Label { text: self.note, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(6) }
            .render(fb, Rect::new(text_x, note_y, PICTURE, TALL_H));
        let knobs = if tall {
            Rect::new(rect.x + 8, rect.y + rect.h - FOOTER_H - KNOB_ROW_AT, rect.w - 16, KNOB_ROW_H)
        } else {
            Rect::new(rect.x + 256, under + 24, rect.w - 264, 260)
        };
        DrumKnobs { knobs: self.knobs }.render(fb, knobs);
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
