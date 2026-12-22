//! The round part of a knob: a plain dark cap with a bright rim on a layered lip, a thick
//! pointer, and a wide arc lit to the value with a dot at its end. Edges are smoothed per
//! pixel, so every circle is round, and each look is drawn once and kept.

use crate::smooth::{disc, paint};
use crate::sprite::cached;
use p8_core::FramebufferTarget;
use std::f32::consts::{PI, TAU};

/// The knob turns through 270 degrees, from lower left round to lower right.
const START: f32 = 0.75 * PI;
const SWEEP: f32 = 1.5 * PI;

pub struct KnobFace {
    pub value: f32, // 0.0 ..= 1.0
    pub focused: bool,
    /// Greyed out, for a knob that has no effect just now.
    pub dimmed: bool,
    /// The arc is lit from the middle to the value, not from the start.
    pub bipolar: bool,
}

/// Palette indices for one state of the knob.
struct Inks {
    /// Pointer and end dot.
    ink: u8,
    /// The lit part of the arc, if the knob shows its value.
    lit: Option<u8>,
    track: u8,
    rim: u8,
    /// Upper and lower layer of the lip.
    lip: (u8, u8),
}

impl KnobFace {
    fn inks(&self) -> Inks {
        match (self.dimmed, self.focused) {
            (true, _) => Inks { ink: 10, lit: None, track: 2, rim: 10, lip: (2, 8) },
            (false, true) => Inks { ink: 6, lit: Some(6), track: 3, rim: 6, lip: (10, 3) },
            (false, false) => Inks { ink: 15, lit: Some(5), track: 3, rim: 5, lip: (3, 9) },
        }
    }

    /// Centred on `at`, with `radius` out to the edge of the arc.
    pub fn render(&self, fb: &mut dyn FramebufferTarget, at: (i32, i32), radius: i32) {
        let r = radius as f32;
        // The drawing is laid out on a 27 unit radius.
        let s = r / 27.0;
        let value = self.value.clamp(0.0, 1.0);
        // The round parts are costly to smooth, so each look of a knob is drawn once.
        let half = r.ceil() as i32 + 2;
        let key = u64::from(value.to_bits()) << 16
            | (r as u64) << 4
            | u64::from(self.focused) << 2
            | u64::from(self.dimmed) << 1
            | u64::from(self.bipolar);
        cached(key, 2 * half, 2 * half, |sprite| self.draw(sprite, (half, half), s, value))
            .draw(fb, at.0 - half, at.1 - half);
    }

    /// The lip, cap, arc and pointer, centred on `at`, at scale `s`.
    fn draw(&self, fb: &mut dyn FramebufferTarget, at: (i32, i32), s: f32, value: f32) {
        let inks = self.inks();
        let cap = 19.0 * s;
        disc(fb, (at.0, at.1 + (5.0 * s).round() as i32), cap, |_, _| inks.lip.1);
        disc(fb, (at.0, at.1 + (2.0 * s).round() as i32), cap, |_, _| inks.lip.0);
        disc(fb, at, cap, |_, _| inks.rim);
        disc(fb, at, cap - (2.5 * s).max(1.5), |_, _| 8);

        let (inner, outer) = (21.3 * s, 25.6 * s);
        let mut arc = |from: f32, upto: f32, color: u8| {
            let inside = |x: f32, y: f32| {
                let d = x * x + y * y;
                // Screen y points down, so this angle runs clockwise.
                d >= inner * inner && d <= outer * outer && (from * SWEEP..=upto * SWEEP).contains(&(y.atan2(x) - START).rem_euclid(TAU))
            };
            paint(fb, at, outer, inside, |_, _| color);
        };
        arc(0.0, 1.0, inks.track);
        let (sin, cos) = (START + value * SWEEP).sin_cos();
        if let Some(lit) = inks.lit {
            let zero = if self.bipolar { 0.5 } else { 0.0 };
            if value != zero {
                arc(value.min(zero), value.max(zero), lit);
            }
            let middle = (inner + outer) / 2.0;
            let end = (at.0 + (middle * cos).round() as i32, at.1 + (middle * sin).round() as i32);
            disc(fb, end, (3.3 * s).max(2.0), |_, _| inks.ink);
        }

        // The pointer: a stroke with round ends, edged in black so it stands off the rim.
        let (from, to) = (4.0 * s, 14.5 * s);
        let mut stroke = |half: f32, color: u8| {
            let inside = |x: f32, y: f32| {
                let along = (x * cos + y * sin).clamp(from, to);
                (x - along * cos).hypot(y - along * sin) <= half
            };
            paint(fb, at, to + half, inside, |_, _| color);
        };
        stroke((3.0 * s).max(1.8), 0);
        stroke((2.0 * s).max(1.0), inks.ink);
    }
}
