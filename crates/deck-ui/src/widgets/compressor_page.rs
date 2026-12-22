//! The compressor page: the transfer curve in a card, a state line under it and a knob row.

use super::{card, Align, Label, LabelSize, RotaryDial, TransferPlot};
use crate::draw::tall_width;
use crate::layout::Rect;
use crate::tokens::TALL_H;
use p8_core::{FramebufferTarget, PaletteIndex};

/// One knob of a row.
pub struct KnobSpec<'a> {
    pub label: &'a str,
    pub value: f32,
    pub value_text: &'a str,
}

pub struct CompressorPage<'a> {
    pub curve: &'a [f32],
    pub threshold: f32,
    pub reduction: f32,
    /// Top left of the plot: how much is being taken off.
    pub reducing: &'a str,
    /// The line under the plot.
    pub note: &'a str,
    pub knobs: &'a [KnobSpec<'a>],
    pub focused: usize,
    pub pulse: f32,
}

impl CompressorPage<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let (upper, row) = rect.split_bottom(130);
        let (picture, info) = upper.split_bottom(24);
        let picture = Rect::new(picture.x, picture.y + 4, picture.w, picture.h - 8);
        card(fb, picture);
        TransferPlot { curve: self.curve, threshold: self.threshold, reduction: self.reduction }.render(fb, picture.inset(6));
        let ink = PaletteIndex::new(6);
        let reducing = Label { text: self.reducing, size: LabelSize::Tall, align: Align::Left, color: ink };
        reducing.render(fb, Rect::new(picture.x + 12, picture.y + 8, tall_width(self.reducing), TALL_H));
        Label { text: self.note, size: LabelSize::Tall, align: Align::Centre, color: ink }.render(fb, info);
        let width = row.w / self.knobs.len().max(1) as i32;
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
            .render(fb, Rect::new(row.x + width * i as i32, row.y, width, row.h));
        }
    }
}
