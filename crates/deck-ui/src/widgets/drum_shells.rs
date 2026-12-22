//! The drums with skins: kick, snare, rim and tom.

use super::drum_icon::{DrumIcon, ACCENT, INK, SOFT};
use super::drum_pen::{arc, oval, Pen, P};

impl DrumIcon {
    /// An upright drum: shaded shell, hoops, lugs and head.
    fn can(&self, g: &mut Pen, top: f32, rx: f32, h: f32) {
        let ry = rx * 0.42;
        let (l, r) = (50.0 - rx, 50.0 + rx);
        let mut side = arc(50.0, top + h, rx, ry, 0.0, 0.0, 0.5);
        side.extend([(l, top), (r, top)]);
        g.lit(&side, l, r, self.shell(), Some(INK));
        // The lower hoop.
        g.line(&arc(50.0, top + h - 4.0, rx - 1.0, ry, 0.0, 0.03, 0.47), 1, SOFT);
        for u in [-0.66f32, -0.2, 0.3, 0.72] {
            let y = top + ry * (1.0 - u * u).sqrt();
            let x = 50.0 + rx * u;
            g.line(&[(x, y + 3.0), (x, y + h - 6.0)], 1, if u < 0.0 { 5 } else { 4 });
            g.blob((x, y + 3.0), 1, 4, 5);
        }
        let head = self.head();
        g.lit(&oval(50.0, top, rx, ry), l, r, head, Some(INK));
        g.line(&arc(50.0, top, rx - 4.0, ry - 2.5, 0.0, 0.0, 1.0), 1, head[2]);
        g.line(&arc(50.0, top, rx - 9.0, ry - 5.0, 0.0, 0.55, 0.69), 1, 5);
    }
    pub(super) fn stick(g: &mut Pen, from: P, tip: P) {
        g.line(&[(from.0, from.1 + 1.5), (tip.0, tip.1 + 1.5)], 2, 7);
        g.line(&[from, tip], 2, 15);
        g.blob(tip, 2, ACCENT, 5);
    }
    pub(super) fn kick(&self, g: &mut Pen) {
        let (size, drop) = (self.size(), self.drop());
        let r = 28.0 * size;
        let d = 6.0 + 15.0 * self.decay;
        let (cx, cy) = (50.0 - d * 0.45, 52.0 + d * 0.22 + drop);
        let (a, b, c) = (r * 0.72, r, r * 0.26);
        let face = |x: f32, y: f32, f: f32| arc(x, y, a * f, b * f, c * f, 0.0, 1.0);
        g.line(&[(cx - a * 0.6, cy + b * 0.6), (cx - a, cy + b + 8.0)], 2, SOFT);
        g.line(&[(cx + a * 0.6, cy + b * 0.9), (cx + a * 0.9, cy + b + 10.0)], 2, SOFT);
        let ramp = self.shell();
        // Back hoop and shell, lit from above.
        g.solid(&face(cx + d, cy - d * 0.5, 1.0), ramp[2], INK);
        let t = (-b).atan2(-0.5 * a - c);
        let at = |t: f32| (a * t.cos(), b * t.sin() + c * t.cos());
        let (p, q) = (at(t), at(t + std::f32::consts::PI));
        let (up, down) = if p.1 < q.1 { (p, q) } else { (q, p) };
        let shift = |v: P, k: f32| (cx + v.0 + d * k, cy + v.1 - d * 0.5 * k);
        let band = |from: f32, to: f32| {
            let mix = |k: f32| (up.0 + (down.0 - up.0) * k, up.1 + (down.1 - up.1) * k);
            let bulge = |k: f32| { let m = mix(k); let out = (std::f32::consts::PI * k).sin() * a * 0.9; (m.0 + out * 0.45, m.1 - out * 0.22) };
            [shift(bulge(from), 0.0), shift(bulge(from), 1.0), shift(bulge(to), 1.0), shift(bulge(to), 0.0)]
        };
        for (from, to, ink) in [(0.0, 0.3, ramp[0]), (0.3, 0.65, ramp[1]), (0.65, 1.0, ramp[2])] {
            g.area(&band(from, to), |_, _| ink, None);
        }
        g.line(&[shift(up, 0.0), shift(up, 1.0)], 1, INK);
        g.line(&[shift(down, 0.0), shift(down, 1.0)], 1, INK);
        let head = self.head();
        g.solid(&face(cx, cy, 1.0), ramp[1], INK);
        g.lit(&face(cx, cy, 0.86), cx - a, cx + a, head, Some(INK));
        g.solid(&face(cx, cy, 0.34), if self.hit > 0.2 { ACCENT } else { 0 }, head[2]);
        g.line(&arc(cx, cy, a * 0.64, b * 0.64, c * 0.64, 0.55, 0.70), 1, 5);
        let back = 6.0 + self.away(18.0 * self.extra);
        let tip = (cx - back, cy);
        g.line(&[(tip.0 - 4.0, cy + b + 8.0), tip], 2, 7);
        g.blob(tip, 4, ACCENT, 5);
    }

    /// Where a snare-shaped drum sits: its radius, depth and top.
    fn flat(&self) -> (f32, f32, f32) {
        let h = 12.0 + 20.0 * self.decay;
        (37.0 * self.size(), h, 58.0 - h * 0.6 + self.drop())
    }

    pub(super) fn snare(&self, g: &mut Pen) {
        let (rx, h, top) = self.flat();
        // The wires under the drum: more of them, more snare.
        let wires = 3 + (self.extra * 10.0) as i32;
        for k in 0..wires {
            let u = -0.72 + 1.44 * k as f32 / (wires - 1) as f32;
            let y = top + h + rx * 0.42 * (1.0 - u * u).sqrt();
            let x = 50.0 + rx * u;
            g.line(&[(x, y), (x + 2.0, y + 6.0 + self.hit * 2.0)], 1, if k % 2 == 0 { 5 } else { 4 });
        }
        self.can(g, top, rx, h);
        Self::stick(g, (8.0, top - 26.0 - self.away(12.0)), (42.0, top - self.away(6.0)));
    }

    pub(super) fn rim(&self, g: &mut Pen) {
        let (rx, h, top) = self.flat();
        self.can(g, top, rx, h);
        // The stick laid across the rim; a harder knock lifts it higher.
        let lift = 2.0 + self.away(14.0 * self.extra);
        Self::stick(g, (6.0, top + 14.0), (50.0 + rx * 1.02, top - 12.0 - lift));
    }

    pub(super) fn tom(&self, g: &mut Pen) {
        let (size, drop) = (self.size(), self.drop());
        let rx = 29.0 * size;
        let h = 20.0 + 24.0 * self.decay;
        let top = 50.0 - h * 0.5 + drop;
        for u in [-1.0f32, 1.0] {
            g.line(&[(50.0 + rx * u, top + h * 0.6), (50.0 + rx * u * 1.22, 93.0)], 2, SOFT);
        }
        self.can(g, top, rx, h);
        let d = 0.15 + 0.45 * self.extra;
        g.lit(&oval(50.0, top + self.extra * 2.0, rx * d, rx * 0.42 * d), 50.0 - rx * d, 50.0 + rx * d, [7, 6, 15], None);
    }
}
