//! The effects screen: a large picture of the shown effect over its knobs, one page for the
//! delay and one for the reverb. A tall screen shows both effects' knobs at once.

use super::{card, DualStream, HeaderContent, HintBar, PingHops, RotaryDial, TabRow, TailRidges, TapeDeck, NAV_H};
use crate::draw::fill_rect;
use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Height of the row of tabs.
const HEAD_H: i32 = 24;
/// Height of the knobs.
const KNOBS_H: i32 = 130;
/// Both rows of knobs are shown where the picture keeps at least this height beside them.
const TWO_ROWS_PICTURE_H: i32 = 240;

/// What the picture shows: the delay in one of its modes, or the reverb.
pub enum EffectPicture<'a> {
    Tape(TapeDeck<'a>),
    Dual(DualStream<'a>),
    Ping(PingHops<'a>),
    Ridges(TailRidges<'a>),
}

pub struct ScreenEffects<'a> {
    /// `None` when the header is drawn over the screen by someone else.
    pub header: Option<HeaderContent<'a>>,
    /// The pages, and the one shown.
    pub tabs: &'a [&'a str],
    pub tab: usize,
    pub picture: EffectPicture<'a>,
    /// The page's knobs, side by side in equal widths.
    pub dials: &'a [RotaryDial<'a>],
    /// The other page's knobs. A tall screen shows them too, the delay's row above the reverb's.
    pub other_dials: Option<&'a [RotaryDial<'a>]>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl ScreenEffects<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: screen ground
        let (_, rest) = rect.split_top(NAV_H);
        let (main, _) = rest.split_bottom(FOOTER_H);
        let main = Rect::new(main.x + 8, main.y + 2, main.w - 16, main.h - 4);
        let (head, body) = main.split_top(HEAD_H);
        let tall = body.h - 2 * KNOBS_H - 8 >= TWO_ROWS_PICTURE_H;
        // The rows from the top: the delay's (page 0), then the reverb's.
        let rows = match self.other_dials.filter(|_| tall) {
            Some(other) if self.tab == 0 => [Some(self.dials), Some(other)],
            Some(other) => [Some(other), Some(self.dials)],
            None => [Some(self.dials), None],
        };
        let count = rows.iter().flatten().count() as i32;
        let (picture, knobs) = body.split_bottom(count * KNOBS_H);
        let picture = Rect::new(picture.x, picture.y + 4, picture.w, picture.h - 8);
        TabRow { names: self.tabs, active: self.tab }.render(fb, head.x, head.y + 2);
        card(fb, picture);
        let inside = picture.inset(3);
        match &self.picture {
            EffectPicture::Tape(p) => p.render(fb, inside),
            EffectPicture::Dual(p) => p.render(fb, inside),
            EffectPicture::Ping(p) => p.render(fb, inside),
            EffectPicture::Ridges(p) => p.render(fb, inside),
        }
        for (row, dials) in rows.iter().flatten().enumerate() {
            let y = knobs.y + row as i32 * KNOBS_H;
            let width = knobs.w / dials.len().max(1) as i32;
            for (i, dial) in dials.iter().enumerate() {
                dial.render(fb, Rect::new(knobs.x + width * i as i32, y, width, KNOBS_H));
            }
        }
        if let Some(header) = &self.header {
            header.render(fb, Rect::new(rect.x, rect.y, rect.w, NAV_H));
        }
        let footer = Rect::new(rect.x, rect.y + rect.h - FOOTER_H, rect.w, FOOTER_H);
        HintBar { hints: self.hints, time: self.time }.render(fb, footer);
    }
}
