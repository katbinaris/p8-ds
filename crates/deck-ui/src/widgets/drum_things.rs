//! The hats, the cowbell and the clapping hands.

use super::drum_icon::{pick, DrumIcon, DrumKind, INK, INK_EDGE, SOFT};
use super::drum_pen::{arc, oval, Pen, P};

/// A right hand, fingers up and together, thumb to the right.
const HAND: [P; 34] = [
    (-9.0, 22.0), (-12.0, 8.0), (-13.0, -8.0), (-13.0, -20.0), (-11.5, -23.0), (-9.0, -23.5),
    (-7.5, -21.0), (-7.0, -17.0), (-6.5, -27.0), (-4.5, -30.0), (-2.0, -30.0), (-0.8, -27.0),
    (-0.3, -21.0), (0.2, -30.5), (2.0, -33.5), (4.8, -33.5), (6.2, -30.5), (6.6, -22.0),
    (7.2, -28.5), (9.0, -31.0), (11.8, -30.5), (13.0, -27.0), (12.6, -8.0), (13.5, -9.0),
    (15.5, -14.5), (18.0, -15.5), (19.5, -13.0), (19.0, -5.0), (16.0, 5.0), (13.0, 12.0),
    (11.0, 16.0), (9.0, 22.0), (4.0, 23.0), (-4.0, 23.0),
];

impl DrumIcon {
    pub(super) fn hats(&self, g: &mut Pen) {
        let (size, drop) = (self.size(), self.drop());
        let rx = 40.0 * size;
        let ry = rx * 0.27;
        let open = if self.kind == DrumKind::OpenHat { 12.0 + 14.0 * self.decay } else { 4.0 + 5.0 * self.decay };
        let gap = open * (1.0 - self.hit * 0.6);
        let (low, high) = (58.0 + gap / 2.0, 56.0 - gap / 2.0 + drop);
        // Brighter metal with TONE, warmer with WARMTH.
        let brass = pick((self.tone + self.warmth) / 2.0, [[7, 12, 9], [6, 7, 12], [15, 6, 7]]);
        g.line(&[(50.0, 58.0), (50.0, 90.0)], 2, SOFT);
        for x in [32.0, 68.0] { g.line(&[(50.0, 82.0), (x, 93.0)], 2, SOFT); }
        g.lit(&oval(50.0, low, rx, ry), 50.0 - rx, 50.0 + rx, brass, Some(INK));
        g.line(&[(50.0, high), (50.0, low)], 2, SOFT);
        g.lit(&oval(50.0, high, rx, ry), 50.0 - rx, 50.0 + rx, brass, Some(INK));
        // Lathe grooves and a glint.
        g.line(&arc(50.0, high, rx * 0.66, ry * 0.62, 0.0, 0.05, 0.45), 1, brass[2]);
        g.line(&arc(50.0, high, rx * 0.82, ry * 0.75, 0.0, 0.54, 0.70), 1, 5);
        let mut dome = arc(50.0, high - 1.0, 10.0, 8.0, 0.0, 0.5, 1.0);
        dome.extend(arc(50.0, high - 1.0, 10.0, 3.0, 0.0, 0.0, 0.5));
        g.lit(&dome, 40.0, 60.0, [5, brass[0], brass[1]], Some(INK));
        g.line(&[(50.0, high - 10.0), (50.0, high - 26.0)], 2, SOFT);
        g.blob((50.0, high - 27.0), 2, SOFT, 5);
        for k in 0..(self.extra * 16.0) as i32 {
            let a = k as f32 * 2.4;
            let d = 0.74 + 0.18 * (k as f32 * 0.618).fract();
            let (x, y) = g.cell((50.0 + rx * d * a.cos(), high + ry * d * a.sin()));
            g.put(x, y, 5);
        }
    }

    pub(super) fn cowbell(&self, g: &mut Pen) {
        let (size, drop) = (self.size(), self.drop());
        let long = 0.82 + 0.3 * self.decay;
        let p = |x: f32, y: f32| (50.0 + (x - 52.0) * size * long, 50.0 + drop + (y - 46.0) * size);
        let ramp = self.shell();
        // The post it is clamped to.
        g.line(&[p(42.0, 58.0), (p(42.0, 0.0).0, 92.0)], 2, SOFT);
        g.solid(&[p(34.0, 60.0), p(51.0, 58.0), p(51.0, 66.0), p(34.0, 68.0)], 10, INK);
        g.blob(p(54.0, 62.0), 2, 4, 5);
        // Lying on its side: top, flank, and the open mouth.
        g.solid(&[p(13.0, 36.0), p(25.0, 27.0), p(80.0, 15.0), p(72.0, 25.0)], ramp[0], INK);
        g.lit(&[p(13.0, 36.0), p(72.0, 25.0), p(78.0, 70.0), p(15.0, 57.0)], p(13.0, 0.0).0, p(84.0, 0.0).0, ramp, Some(INK));
        let lip = [p(72.0, 25.0), p(80.0, 15.0), p(91.0, 34.0), p(91.0, 56.0), p(78.0, 70.0)];
        g.solid(&lip, ramp[2], INK);
        g.solid(&[p(75.5, 27.0), p(80.5, 21.0), p(87.5, 36.0), p(87.5, 54.0), p(79.5, 63.0)], 0, ramp[1]);
        g.line(&[p(18.0, 39.0), p(66.0, 30.0)], 1, 5);
        g.line(&[p(18.0, 52.0), p(73.0, 63.0)], 1, ramp[2]);
        let back = self.away(16.0 * self.extra);
        Self::stick(g, p(6.0, 8.0 - back), p(38.0 - back, 29.0 - back));
    }

    pub(super) fn clap(&self, g: &mut Pen) {
        let (size, drop) = (self.size(), self.drop());
        // Two flat hands, fingers together, one crossing in front of the other.
        let apart = self.away(6.0 * self.extra);
        let turn = 0.62f32;
        let skin = [pick(self.tone, [[11u8, 4, 10], [5, 11, 4], [5, 5, 11]]), [4, 10, 3]];
        for (front, dir) in [(false, 1.0f32), (true, -1.0)] {
            let (cx, cy) = (49.0 + dir * (7.0 * size + apart * 0.6), 52.0 + drop - dir * (3.5 * size + apart * 0.4));
            let p = |(x, y): P| (cx + (x * turn.cos() + y * turn.sin()) * size, cy + (-x * turn.sin() + y * turn.cos()) * size);
            let map = |pts: &[P]| pts.iter().map(|&v| p(v)).collect::<Vec<P>>();
            // The far hand's thumb is behind it.
            let shape: Vec<P> = HAND.iter().map(|&(x, y)| if !front && x > 13.0 { (13.0, y.max(-6.0) + 4.0) } else { (x, y) }).collect();
            let hand = map(&shape);
            let x = hand.iter().fold((100.0f32, 0.0f32), |m, q| (m.0.min(q.0), m.1.max(q.0)));
            let ramp = if front { skin[0] } else { skin[1] };
            g.lit(&map(&[(-10.5, 24.0), (10.0, 24.0), (12.0, 39.0), (-13.0, 39.0)]), x.0, x.1, self.shell(), Some(INK));
            g.solid(&map(&[(-10.0, 21.0), (9.5, 21.0), (10.0, 26.0), (-10.5, 26.0)]), ramp[1], INK);
            // A dark gap round the front hand, to part it from the other.
            if front {
                let mut around = shape.to_vec();
                around.push(shape[0]);
                for (dx, dy) in [(1.6, 0.0), (-1.6, 0.0), (0.0, 1.6), (0.0, -1.6), (2.4, 0.0), (0.8, -0.8)] {
                    let moved: Vec<P> = map(&around).iter().map(|q| (q.0 + dx, q.1 + dy)).collect();
                    g.line(&moved, 1, 0);
                }
            }
            g.lit(&hand, x.0, x.1, ramp, Some(INK));
            for (from, to) in [((-7.0, -17.0), (-7.0, -4.0)), ((-0.3, -21.0), (-0.3, -5.0)), ((6.6, -22.0), (6.4, -6.0))] {
                g.line(&[p(from), p(to)], 1, INK_EDGE);
            }
            g.line(&[p((12.6, -8.0)), p((9.0, 3.0)), p((3.0, 9.0))], 1, INK_EDGE);
        }
    }
}
