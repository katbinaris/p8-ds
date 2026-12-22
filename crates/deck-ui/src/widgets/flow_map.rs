//! A signal path in large blocks: sources on the left feeding group boxes, the groups
//! running into the output, and effect returns underneath. Pixels march along live wires.

use crate::tokens::{GLYPH_H, TALL_H};
use super::level_meter::LevelMeter;
use super::node_box::{NodeBox, NodeKind};
use super::signal_wire::SignalWire;
use crate::draw::GAP;
use crate::layout::Rect;
use p8_core::FramebufferTarget;

pub struct Source<'a> {
    pub name: &'a str,
    /// Which group it feeds.
    pub group: usize,
    /// It is sounding now.
    pub lit: bool,
}

pub struct Group<'a> {
    pub name: &'a str,
    pub detail: &'a str,
    /// Its processing is in use.
    pub active: bool,
}

pub struct FlowMap<'a> {
    pub sources: &'a [Source<'a>],
    pub groups: &'a [Group<'a>],
    /// `(name, detail)` of each effect return.
    pub returns: &'a [(&'a str, &'a str)],
    /// The word on the output block.
    pub out_label: &'a str,
    /// Output loudness, 0.0..=1.0.
    pub level: f32,
    /// Seconds, always advancing.
    pub time: f32,
}

const CHIP_W: i32 = 88;
const GROUP_X: i32 = 176;
const GROUP_W: i32 = 176;
const OUT_W: i32 = 132;
/// A return's name at twice the small size over its detail.
const RETURN_H: i32 = 2 * GLYPH_H + TALL_H + 24;
/// The meter starts under the output's name.
const METER_Y: i32 = 2 * GLYPH_H + 18;

impl FlowMap<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if self.sources.is_empty() || self.groups.is_empty() || rect.h < 100 {
            return;
        }
        let pitch = rect.h / self.sources.len() as i32;
        let upper = rect.h - RETURN_H - 8;
        let group_h = upper / self.groups.len() as i32;
        let group_rect = |g: usize| Rect::new(rect.x + GROUP_X, rect.y + g as i32 * group_h + 3, GROUP_W, group_h - 6);
        let out = Rect::new(rect.x + rect.w - OUT_W, rect.y + upper / 4, OUT_W, upper / 2 + 20);
        let phase = (self.time * 20.0) as i32;

        for (i, source) in self.sources.iter().enumerate() {
            let y = rect.y + i as i32 * pitch;
            let group = group_rect(source.group.min(self.groups.len() - 1));
            let start = (rect.x + CHIP_W, y + pitch / 2);
            SignalWire { from: start, to: (group.x, group.y + group.h / 2), live: source.lit, phase }.render(fb);
            let chip = Rect::new(rect.x, y + 1, CHIP_W, pitch - 3 - GAP);
            NodeBox { kind: NodeKind::Chip, name: source.name, detail: "", lit: source.lit }.render(fb, chip);
        }
        for (g, group) in self.groups.iter().enumerate() {
            let at = group_rect(g);
            let live = self.sources.iter().any(|s| s.group == g && s.lit);
            let (from, to) = ((at.x + at.w, at.y + at.h / 2), (out.x, out.y + out.h / 2));
            SignalWire { from, to, live, phase }.render(fb);
            NodeBox { kind: NodeKind::Block, name: group.name, detail: group.detail, lit: group.active }.render(fb, at);
        }

        NodeBox { kind: NodeKind::Titled, name: self.out_label, detail: "", lit: false }.render(fb, out);
        LevelMeter { level: self.level }.render(fb, Rect::new(out.x + 20, out.y + METER_Y, out.w - 40, out.h - METER_Y - 8));

        let count = self.returns.len().max(1) as i32;
        let width = (rect.w - GROUP_X) / count;
        for (i, &(name, detail)) in self.returns.iter().enumerate() {
            let at = Rect::new(rect.x + GROUP_X + i as i32 * width, rect.y + rect.h - RETURN_H, width - 8, RETURN_H);
            NodeBox { kind: NodeKind::Block, name, detail, lit: true }.render(fb, at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    #[test]
    fn stays_inside_its_rect() {
        let rect = Rect::new(8, 70, 624, 376);
        let sources: Vec<Source> = (0..11).map(|i| Source { name: "GRN1", group: i % 3, lit: i == 0 }).collect();
        let groups = [0, 1, 2].map(|_| Group { name: "DRUMS", detail: "FILTER OFF", active: false });
        let mut fb = IndexedFramebuffer::default();
        FlowMap { sources: &sources, groups: &groups, returns: &[("DELAY", "1"), ("REVERB", "0")], out_label: "OUT", level: 1.0, time: 1.0 }
            .render(&mut fb, rect);
        for y in 0..480 {
            for x in 0..640 {
                let inside = x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h;
                assert!(inside || fb.get_pixel(x, y).0 == 0, "{x},{y}");
            }
        }
    }
}
