//! What a controller adds over a screen: the tempo popover, a strip in place of the hint bar
//! and the pad legend above it.

use crate::layout::Rect;
use crate::tokens::FOOTER_H;
use crate::widgets::{PadLegend, Popover, SurfaceStrip};
use p8_core::FramebufferTarget;

pub struct ControllerOverlay<'a> {
    pub tempo: Option<Popover<'a>>,
    pub strip: Option<SurfaceStrip<'a>>,
    /// Only shown with the strip.
    pub legend: Option<PadLegend<'a>>,
}

impl ControllerOverlay<'_> {
    /// `rect` is the whole screen.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if let Some(tempo) = &self.tempo {
            let (x, y) = (rect.x + (rect.w - Popover::W) / 2, rect.y + (rect.h - Popover::H) / 2);
            tempo.render(fb, x, y);
        }
        let Some(strip) = &self.strip else { return };
        let (_, footer) = rect.split_bottom(FOOTER_H);
        strip.render(fb, footer);
        if let Some(legend) = &self.legend {
            legend.render(fb, rect.x + rect.w - PadLegend::W - 8, footer.y - PadLegend::H - 6);
        }
    }
}
