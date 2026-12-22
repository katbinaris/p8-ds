//! "Open source, fork it, copy it" piling up under the name while the boot screen idles,
//! then a STEAL IT stamp landing on the pile. A function of the idle time alone.

use crate::font::ADVANCE;
use crate::pixel::{noise, Canvas, W};

/// Seconds of one round.
const CYCLE: f32 = 7.0;
/// Idle seconds before the first round.
const LEAD: f32 = 0.4;
const LINES: [&str; 3] = ["OPEN SOURCE,", "FORK IT,", "COPY IT,"];
const STEAL: &str = "STEAL IT";
/// When each of the three lines comes, when the stamp lands and when all is cleared.
const AT: [f32; 3] = [0.0, 1.1, 2.2];
const HIT: f32 = 3.5;
const GONE: f32 = 6.4;
/// The stamp at rest: one step larger than the lines, so it reads as the punchline.
const STEAL_SCALE: i32 = 2;

/// Seconds into the round, if one is running.
fn round(idle: f32) -> Option<f32> {
    (idle >= LEAD).then(|| (idle - LEAD) % CYCLE)
}

/// The stamp's impact in this round, as `(idle time, force)` for the screen shake.
pub fn hit(idle: f32) -> Option<(f32, f32)> {
    round(idle).map(|p| (idle - p + HIT, 2.0))
}

fn width(text: &str, scale: i32) -> i32 {
    (text.len() as i32 * ADVANCE - 1) * scale
}

pub fn draw(c: &mut Canvas, idle: f32) {
    let Some(p) = round(idle).filter(|&p| p < GONE) else { return };
    let after = p - HIT;
    for (n, &line) in LINES.iter().enumerate() {
        let age = p - AT[n];
        // The stamp knocks the pile apart.
        if age < 0.0 || after >= 0.35 {
            continue;
        }
        let w = width(line, 1) + 8;
        let slide = ((1.0 - (age / 0.18).min(1.0)).powi(2) * 120.0) as i32;
        let side = if n % 2 == 0 { -1 } else { 1 };
        let knock = (after.max(0.0) * 420.0) as i32;
        let x = (W - w) / 2 + side * (slide + knock);
        let y = 43 + n as i32 * 11 + if after > 0.0 { (n as i32 - 1) * knock / 8 } else { 0 };
        c.rect(x, y - 1, w, 11, 0);
        c.rect(x + 1, y, w - 2, 9, 1);
        c.text(x + 4, y + 1, line, 5, 1);
    }
    if after >= -0.1 {
        // Falls the last stretch at its own size, then the box stamps round it.
        let lift = ((-after).max(0.0) / 0.1 * 14.0) as i32;
        let w = width(STEAL, STEAL_SCALE);
        let (x, y) = ((W - w) / 2, 59 - 7 * STEAL_SCALE / 2 - lift);
        if after >= 0.0 {
            let (left, top, box_w, box_h) = (x - 6, y - 5, w + 13, 7 * STEAL_SCALE + 12);
            for (inset, color) in [(0, 0), (1, 6), (2, 6), (3, 0)] {
                c.rect(left + inset, top + inset, box_w - inset * 2, box_h - inset * 2, color);
            }
        }
        let flash = (0.0..0.08).contains(&after) || (0.14..0.2).contains(&after);
        lettering(c, x, y, STEAL_SCALE, flash);
        // Thrown clear of the box, so no spark lands on a letter.
        chips(c, W / 2, 76, after);
    }
}

/// STEAL IT: cream on top, brick below, over a shallow block.
fn lettering(c: &mut Canvas, x: i32, y: i32, scale: i32, flash: bool) {
    let mut face = Canvas::layer();
    face.text(x, y, STEAL, 5, scale);
    for d in (1..=scale).rev() {
        c.over_rimmed(&face, d, d, 0);
    }
    for d in (1..=scale).rev() {
        c.over(&face, d, d, Some(12));
    }
    c.over_rimmed(&face, 0, 0, 0);
    let (left, top, right, bottom) = face.bounds();
    for row in top..bottom {
        for col in left..right {
            if face.get(col, row).is_some() {
                let low = (row - y) * 2 >= 7 * scale;
                c.put(col, row, if flash { 5 } else if low { 6 } else { 15 });
            }
        }
    }
}

/// Chips flying from under the stamp.
fn chips(c: &mut Canvas, x: i32, y: i32, age: f32) {
    if !(0.0..0.55).contains(&age) {
        return;
    }
    for i in 0..60 {
        let angle = noise(900 + i) * std::f32::consts::TAU;
        let speed = 100.0 * (0.4 + noise(1200 + i));
        let px = x as f32 + angle.cos() * speed * age * 1.6;
        let py = y as f32 + angle.sin() * speed * age * 0.5 + 60.0 * age * age;
        let big = if age < 0.2 { 2 } else { 1 };
        let color = if age < 0.2 { 5 } else if age < 0.38 { 6 } else { 7 };
        c.rect(px as i32, py as i32, big, big, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_round_is_blank_at_both_ends_and_repeats() {
        let drawn = |idle: f32| {
            let mut c = Canvas::layer();
            draw(&mut c, idle);
            c.bounds().3 > 0
        };
        assert!(!drawn(LEAD - 0.1) && !drawn(LEAD + GONE + 0.1));
        assert!(drawn(LEAD + 0.5) && drawn(LEAD + HIT + 0.5) && drawn(LEAD + CYCLE + 0.5));
        assert!(hit(LEAD + CYCLE + 1.0).is_some_and(|(at, _)| (at - LEAD - CYCLE - HIT).abs() < 0.001));
    }
}
