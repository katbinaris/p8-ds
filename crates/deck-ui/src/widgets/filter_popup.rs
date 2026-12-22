//! The quick filter dialog: the track row, the response curve, the knobs and the hints.

use super::{Chip, HintBar, KnobSpec, MarkerLine, Modal, ResponsePlot, RotaryDial};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct FilterPopup<'a> {
    pub title: &'a str,
    pub open: f32,
    /// Area dimmed behind the box.
    pub backdrop: Rect,
    pub tracks: &'a [&'a str],
    pub track: usize,
    /// The tracks whose filter is on.
    pub filtered: &'a [bool],
    pub curve: &'a [f32],
    pub unity: f32,
    pub marker: Option<f32>,
    pub home: Option<f32>,
    pub ticks: &'a [(f32, &'a str)],
    pub knobs: &'a [KnobSpec<'a>],
    pub focused: usize,
    pub pulse: f32,
    pub hints: &'a [(&'a str, &'a str)],
    pub time: f32,
}

impl FilterPopup<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let modal = Modal { rect, backdrop: self.backdrop, title: self.title, open: self.open };
        let Some(body) = modal.render(fb) else { return };
        // The tracks, the one in hand lit; a mark under those with their filter on.
        let step = body.w / self.tracks.len().max(1) as i32;
        for (i, name) in self.tracks.iter().enumerate() {
            let chip = Rect::new(body.x + i as i32 * step, body.y, step - 4, 22);
            let picked = i == self.track;
            let face = PaletteIndex::new(if picked { 6 } else { 2 });
            Chip { name, face, ink: PaletteIndex::new(if picked { 0 } else { 5 }) }.render(fb, chip);
            if self.filtered.get(i) == Some(&true) {
                MarkerLine { color: PaletteIndex::new(6) }.render(fb, Rect::new(chip.x + chip.w / 2 - 8, chip.y + 25, 16, 3));
            }
        }
        ResponsePlot { curve: self.curve, unity: self.unity, marker: self.marker, home: self.home, ticks: self.ticks }
            .render(fb, Rect::new(body.x, body.y + 36, body.w, 156));
        let width = body.w / self.knobs.len().max(1) as i32;
        for (i, knob) in self.knobs.iter().enumerate() {
            RotaryDial {
                label: knob.label,
                value: knob.value,
                value_text: knob.value_text,
                focused: i == self.focused,
                dimmed: false,
                bipolar: false,
                pulse: self.pulse,
            }
            .render(fb, Rect::new(body.x + i as i32 * width, body.y + 202, width, 124));
        }
        HintBar { hints: self.hints, time: self.time }.render(fb, Rect::new(body.x - 4, body.y + 336, body.w + 4, 24));
    }
}
