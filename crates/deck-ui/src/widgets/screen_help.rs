//! The help dialog over a screen: the controls on two tabs, and a settings tab that fills the
//! popup's slot with a list.

use super::{HelpPopup, TitledList, NAV_H};
use crate::layout::Rect;
use p8_core::FramebufferTarget;

const BOX: (i32, i32) = (560, 420);
/// Its top on a 480 high screen; a taller one splits what is extra above and below.
const TOP: i32 = 48;

pub struct ScreenHelp<'a, S: AsRef<str>> {
    pub title: &'a str,
    /// 0.0..=1.0 as the box opens.
    pub open: f32,
    pub tabs: &'a [&'a str],
    pub active: usize,
    /// `(button, key, meaning)`; empty on the settings tab.
    pub lines: &'a [(&'a str, &'a str, &'a str)],
    /// Show the key column: only where there is a keyboard.
    pub keys: bool,
    /// The list on the settings tab (the themes); `None` on the others.
    pub settings: Option<TitledList<'a, S>>,
    pub hints: &'a [(&'a str, &'a str)],
}

impl<S: AsRef<str>> ScreenHelp<'_, S> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let (w, h) = BOX;
        let (x, y) = ((rect.w - w) / 2, TOP + (rect.h - 480) / 2);
        let popup = HelpPopup {
            rect: Rect::new(rect.x + x, rect.y + y, w, h),
            backdrop: Rect::new(rect.x, rect.y + NAV_H, rect.w, rect.h - NAV_H),
            title: self.title,
            open: self.open,
            tabs: self.tabs,
            active: self.active,
            lines: self.lines,
            keys: self.keys,
            hints: self.hints,
        };
        if let (Some(slot), Some(settings)) = (popup.render(fb), &self.settings) {
            settings.render(fb, slot);
        }
    }
}
