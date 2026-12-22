//! A knob with its recorded motion: a mark beside the name and a trace under the knob.

use crate::layout::Rect;
use crate::widgets::motion_trace::TRACE_H;
use crate::widgets::{KnobTrace, RotaryDial, TraceMark};
use p8_core::FramebufferTarget;

pub struct MotionKnob<'a> {
    pub dial: RotaryDial<'a>,
    pub mark: Option<TraceMark>,
    pub trace: Option<KnobTrace<'a>>,
    /// Leaves room for the trace; a knob that never records is drawn at full size.
    pub records: bool,
}

impl MotionKnob<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, area: Rect) {
        if !self.records {
            return self.dial.render(fb, area);
        }
        let body = Rect::new(area.x, area.y, area.w, area.h - TRACE_H);
        let mark_at = self.dial.mark_at(body);
        self.dial.render(fb, body);
        if let Some(mark) = self.mark {
            mark.render(fb, mark_at);
        }
        if let Some(trace) = &self.trace {
            trace.render(fb, Rect::new(area.x, area.y + area.h - TRACE_H + 1, area.w, TRACE_H));
        }
    }
}
