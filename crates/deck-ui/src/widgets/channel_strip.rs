//! One mixer channel: name, pan knob, a vertical level fader, and MUTE / SOLO switches.
//! Generic data only; the app decides what the channel is and which part has focus.

use crate::tokens::{TALL_H};
use super::dial::RotaryDial;
use super::{Align, Frame, Label, LabelSize, MarkerLine, Switch, TrackBar};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Which part of the strip the cursor is on.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum StripPart {
    Level,
    Pan,
    Mute,
    Solo,
}

pub struct ChannelStrip<'a> {
    pub name: &'a str,
    /// 0.0..=1.0.
    pub level: f32,
    pub level_text: &'a str,
    /// 0.0..=1.0, 0.5 in the middle.
    pub pan: f32,
    pub pan_text: &'a str,
    /// A channel with no pan shows the knob greyed out.
    pub has_pan: bool,
    pub muted: bool,
    pub soloed: bool,
    /// The strip the cursor is on, and the part of it.
    pub focus: Option<StripPart>,
    /// The words on the pan knob and the two switches.
    pub pan_label: &'a str,
    pub mute_label: &'a str,
    pub solo_label: &'a str,
}

const DIAL_H: i32 = 96;
const SWITCH_H: i32 = TALL_H + 8;
/// The name over the knob and the value under the fader.
const LINE_H: i32 = TALL_H + 4;

fn ink(index: u8) -> PaletteIndex {
    PaletteIndex::new(index)
}

fn centred(fb: &mut dyn FramebufferTarget, rect: Rect, text: &str, color: u8) {
    Label { text, size: LabelSize::Tall, align: Align::Centre, color: ink(color) }.render(fb, rect);
}

impl ChannelStrip<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let on = |part| self.focus == Some(part);
        if self.focus.is_some() {
            Frame::soft(None, Some(ink(6))).render(fb, rect);
        }
        let (name, rest) = rect.split_top(LINE_H);
        centred(fb, name, self.name, if self.focus.is_some() { 6 } else { 5 });
        let (dial, rest) = rest.split_top(DIAL_H);
        RotaryDial {
            label: self.pan_label,
            value: self.pan,
            value_text: self.pan_text,
            focused: on(StripPart::Pan),
            dimmed: !self.has_pan,
            bipolar: true,
            pulse: 0.0,
        }
        .render(fb, dial);
        let (rest, switches) = rest.split_bottom(2 * SWITCH_H + 6);
        let (rest, value) = rest.split_bottom(LINE_H);
        self.fader(fb, rest.inset(2), on(StripPart::Level));
        centred(fb, value, self.level_text, if on(StripPart::Level) { 6 } else { 15 });
        let (mute, solo) = switches.inset(2).split_top(SWITCH_H);
        self.switch(fb, mute, self.mute_label, 10, self.muted, on(StripPart::Mute));
        self.switch(fb, Rect::new(solo.x, solo.y + 4, solo.w, SWITCH_H), self.solo_label, 6, self.soloed, on(StripPart::Solo));
    }

    /// A groove with the lit part below a flat thumb; the thumb is square, the knobs round.
    fn fader(&self, fb: &mut dyn FramebufferTarget, rect: Rect, focused: bool) {
        let groove = Rect::new(rect.x + rect.w / 2 - 3, rect.y, 6, rect.h);
        let travel = rect.h - 14;
        let top = rect.y + ((1.0 - self.level.clamp(0.0, 1.0)) * travel as f32).round() as i32;
        let lit = if self.muted { 10 } else if focused { 6 } else { 5 };
        let span = Some((top + 7 - rect.y, rect.y + rect.h - top - 7));
        TrackBar { track: ink(3), fill: ink(lit), fraction: 0.0, span }.render(fb, groove);
        let thumb = Rect::new(rect.x + 4, top, rect.w - 8, 14);
        MarkerLine { color: ink(if focused { 6 } else { 9 }) }.render(fb, thumb);
        MarkerLine { color: ink(0) }.render(fb, Rect::new(thumb.x, thumb.y + 6, thumb.w, 2));
    }

    fn switch(&self, fb: &mut dyn FramebufferTarget, rect: Rect, label: &str, lit_face: u8, lit: bool, focused: bool) {
        Switch {
            label,
            face: ink(if lit { lit_face } else { 0 }),
            ink: ink(if lit { 0 } else if focused { 6 } else { 11 }),
            ring: Some(ink(if focused { 6 } else { 3 })),
            rounded: false,
            lift: 0,
            bar: None,
            bar_color: ink(6),
        }
        .render(fb, rect);
    }
}

#[cfg(test)]
#[path = "channel_strip_tests.rs"]
mod tests;
