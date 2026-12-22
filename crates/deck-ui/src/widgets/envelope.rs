use crate::layout::Rect;
use crate::widgets::PlotLine;
use p8_core::{FramebufferTarget, PaletteIndex};

/// Attack, decay and release are fractions of the width; sustain is a level.
pub struct EnvelopeCurve {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl EnvelopeCurve {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if rect.w <= 0 || rect.h <= 4 {
            return;
        }
        let x0 = rect.x;
        let x1 = rect.x + rect.w - 1;
        let at = |fraction: f32| x0 + ((x1 - x0) as f32 * fraction.clamp(0.0, 1.0)) as i32;
        let y_bot = rect.y + rect.h - 2;
        let y_top = rect.y + 2;
        let sy = y_bot - ((y_bot - y_top) as f32 * self.sustain.clamp(0.0, 1.0)) as i32;
        let ax = at(self.attack);
        let dx = at(self.attack + self.decay);
        let sx = at(1.0 - self.release).max(dx);

        let line = [(x0, y_bot), (ax, y_top), (dx, sy), (sx, sy), (x1, y_bot)];
        PlotLine { points: &line, color: PaletteIndex::new(6), baseline: None }.render(fb);
    }
}
