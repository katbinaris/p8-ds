//! The header filled in: which badges show, and in what order.

use crate::layout::Rect;
use crate::widgets::{Badge, BadgeStyle, NavBar};
use p8_core::FramebufferTarget;

pub struct HeaderContent<'a> {
    pub names: &'a [&'a str],
    pub active: usize,
    pub offset: f32,
    pub path: &'a [&'a str],
    pub roll: f32,
    /// The control that opens the filter, told while no controller is there to do it.
    pub filter_tip: Option<&'static str>,
    pub freeze: bool,
    /// A controller has been used: whether it follows this screen.
    pub controller: Option<bool>,
    /// Recording: whether the dot is in its lit phase.
    pub record: Option<bool>,
    pub transport: &'a str,
    pub tempo: &'a str,
    pub pattern: &'a str,
    /// The two controls that step through the tabs.
    pub keys: [&'a str; 2],
}

impl HeaderContent<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let mut badges = Vec::with_capacity(7);
        if let Some(control) = self.filter_tip {
            badges.push(Badge { text: "FILTER", style: BadgeStyle::Tip { control } });
        }
        if self.freeze {
            badges.push(Badge { text: "FREEZE", style: BadgeStyle::Filled });
        }
        // Filled while it follows this screen, outlined on its own.
        if let Some(follows) = self.controller {
            let style = if follows { BadgeStyle::Filled } else { BadgeStyle::Outline };
            badges.push(Badge { text: "MIKRO", style });
        }
        if let Some(lit) = self.record {
            badges.push(Badge { text: "REC", style: BadgeStyle::Record { lit } });
        }
        badges.push(Badge { text: self.transport, style: BadgeStyle::Outline });
        badges.push(Badge { text: self.tempo, style: BadgeStyle::Plain });
        badges.push(Badge { text: self.pattern, style: BadgeStyle::Filled });
        let Self { names, active, offset, path, roll, keys, .. } = *self;
        NavBar { names, active, offset, path, roll, badges: &badges, keys }.render(fb, rect);
    }
}
