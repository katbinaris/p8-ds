//! The arpeggiator's page: a panel around one bar of what it will play.

use crate::layout::Rect;
use crate::widgets::{BarNote, HeldNote, NoteBar, Panel};
use p8_core::FramebufferTarget;

pub struct ArpPage<'a> {
    pub title: &'a str,
    pub held: &'a [HeldNote<'a>],
    pub notes: &'a [BarNote],
    /// The arpeggiator is off, which the empty bar says.
    pub off: bool,
}

impl ArpPage<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let body = Panel { rect, title: self.title, active: false }.render(fb);
        let empty = if self.off { "ARP IS OFF" } else { "HOLD PADS TO PLAY" };
        NoteBar { held: self.held, notes: self.notes, beats: 4, held_label: "HELD", empty }.render(fb, body);
    }
}
