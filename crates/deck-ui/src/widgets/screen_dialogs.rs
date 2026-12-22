//! The open dialog over a screen: a sample picker, a sound list or a preset list. The header
//! stays clear; the dialog dims the rest.

use super::{ListDialog, SampleDialog, NAV_H};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Widths of the dialogs.
const LIST_W: i32 = 420;
const SAMPLE_W: i32 = 560;
/// Screen left over above and under each dialog: the taller the screen, the longer its list.
const LIST_MARGIN: i32 = 100;
const SAMPLE_TOP: i32 = 56;
const SAMPLE_BOTTOM: i32 = 24;

/// Which dialog is open, with what only it has.
pub enum DialogKind<'a> {
    /// The sounds as chips, `sound` lit.
    Sample { sounds: &'a [&'a str], sound: usize },
    Sound { note: &'a str, note_ink: PaletteIndex },
    Preset { note: &'a str, note_ink: PaletteIndex },
}

pub struct ScreenDialogs<'a, S: AsRef<str>> {
    pub kind: DialogKind<'a>,
    pub title: &'a str,
    /// 0.0..=1.0 as the box opens.
    pub open: f32,
    pub rows: &'a [S],
    pub selected: usize,
    pub tag: Option<(usize, &'a str)>,
    pub muted: Option<usize>,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl<S: AsRef<str>> ScreenDialogs<'_, S> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let backdrop = Rect::new(rect.x, rect.y + NAV_H, rect.w, rect.h - NAV_H);
        let centred = |w: i32, top: i32, bottom: i32| Rect::new(rect.x + (rect.w - w) / 2, rect.y + top, w, rect.h - top - bottom);
        let (title, open, rows, selected, tag, muted, hints, time) =
            (self.title, self.open, self.rows, self.selected, self.tag, self.muted, self.hints, self.time);
        match self.kind {
            DialogKind::Sample { sounds, sound } => {
                SampleDialog { rect: centred(SAMPLE_W, SAMPLE_TOP, SAMPLE_BOTTOM), backdrop, title, open, sounds, sound, rows, selected, tag, muted, hints, time }.render(fb)
            }
            DialogKind::Sound { note, note_ink } | DialogKind::Preset { note, note_ink } => {
                ListDialog { rect: centred(LIST_W, LIST_MARGIN, LIST_MARGIN), backdrop, title, open, rows, selected, tag, muted, note, note_ink, hints, time }.render(fb)
            }
        }
    }
}
