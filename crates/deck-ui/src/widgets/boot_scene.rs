//! The place behind the boot title: a warm dusk, a banded sun, two ranges of wire
//! mountains and a floor of pads running to the horizon.

use crate::pixel::{noise, Canvas, Point, H, W};

pub const HORIZON: i32 = 76;
pub const SUN_R: i32 = 34;
const PAD_COLS: i32 = 8;
const PAD_ROWS: i32 = 4;

pub fn sky(c: &mut Canvas, t: f32, flash: bool) {
    // From night at the top to a warm glow on the horizon, each band dithered into the next.
    let bands: [(i32, u8); 5] = if flash {
        [(0, 9), (26, 3), (44, 10), (58, 4), (69, 11)]
    } else {
        [(0, 0), (30, 1), (48, 8), (60, 9), (70, 12)]
    };
    for (i, &(y, color)) in bands.iter().enumerate() {
        let end = bands.get(i + 1).map_or(HORIZON, |b| b.0);
        c.rect(0, y, W, end - y, color);
        if let Some(&(_, next)) = bands.get(i + 1) {
            for (k, level) in [2u8, 6, 10].into_iter().enumerate() {
                c.dither(0, end - 9 + k as i32 * 3, W, 3, next, level);
            }
        }
    }
    for i in 0..60u32 {
        let (x, y) = ((noise(i) * W as f32) as i32, (noise(i + 70) * 50.0) as i32);
        let twinkle = ((t * 6.0 + noise(i + 3) * 9.0) as i32) % 5 == 0;
        c.put(x, y, if twinkle { 5 } else if i % 3 == 0 { 10 } else { 3 });
        if twinkle && i % 4 == 0 {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                c.put(x + dx, y + dy, 10);
            }
        }
    }
}

/// The sun rising: a dithered halo, bands that melt into each other and widening slits.
pub fn sun(c: &mut Canvas, t: f32) {
    let rise = ((1.0 - (t / 0.45).min(1.0)).powi(2) * 30.0) as i32;
    let centre = HORIZON + rise;
    let r = SUN_R as f32;
    for (grow, color, level) in [(17.0, 12, 4), (10.0, 7, 4), (4.0, 7, 9)] {
        let mut halo = Canvas::layer();
        halo.ellipse(80.0, centre as f32, r + grow, r + grow, color);
        // Only above the horizon.
        halo.clear_below(HORIZON);
        c.stipple(&halo, 0, 0, color, level);
    }
    for y in (centre - SUN_R)..HORIZON {
        let dy = centre - y;
        let half = ((SUN_R * SUN_R - dy * dy) as f32).sqrt() as i32;
        let low = y - (HORIZON - 20);
        if low >= 0 && (low + 24 - (t * 8.0) as i32 % 6) % 6 < 1 + low / 8 {
            // A clean dark slit, so the halo does not show through.
            c.rect(80 - half, y, half * 2, 1, 8);
            continue;
        }
        let down = (y - (centre - SUN_R)) as f32 / SUN_R as f32;
        for x in 80 - half..80 + half {
            // A checker where two bands meet, and a darker rim on the lower right.
            let jitter = if (x + y) % 2 == 0 { 0.04 } else { -0.04 };
            let limb = half > 0 && x - 80 > half * 7 / 10 && (x + y) % 2 == 0;
            let color = match down + jitter {
                d if d < 0.22 => if limb { 15 } else { 5 },
                d if d < 0.40 => if limb { 6 } else { 15 },
                d if d < 0.68 => if limb { 7 } else { 6 },
                _ => if limb { 12 } else { 7 },
            };
            c.put(x, y, color);
        }
    }
}

/// A far range in haze, then a near one with lit ridges and shaded faces.
pub fn mountains(c: &mut Canvas, flash: bool) {
    const FAR: [Point; 9] = [(0.0, 56.0), (8.0, 63.0), (18.0, 47.0), (28.0, 61.0), (36.0, 55.0), (46.0, 66.0), (54.0, 62.0), (62.0, 72.0), (70.0, 76.0)];
    const NEAR: [Point; 7] = [(0.0, 64.0), (11.0, 55.0), (20.0, 66.0), (29.0, 61.0), (42.0, 73.0), (50.0, 71.0), (60.0, 77.0)];
    for (ridge, far) in [(&FAR[..], true), (&NEAR[..], false)] {
        for side in [false, true] {
            let flip = |p: Point| if side { (W as f32 - p.0, p.1 - 1.0) } else { p };
            let mut shape: Vec<Point> = ridge.iter().map(|&p| flip(p)).collect();
            shape.push(flip((0.0, HORIZON as f32 + 1.0)));
            let mut body = Canvas::layer();
            body.poly(&[&shape], 1);
            c.over(&body, 0, 0, Some(if far { 9 } else { 1 }));
            c.stipple(&body, 0, 0, if far { 8 } else { 0 }, if far { 8 } else { 5 });
            for pair in ridge.windows(2) {
                let (a, b) = (flip(pair[0]), flip(pair[1]));
                // The face falling away from the sun is darker.
                if !far && pair[1].1 < pair[0].1 {
                    let mut face = Canvas::layer();
                    face.poly(&[&[a, b, (b.0, HORIZON as f32), (a.0, HORIZON as f32)]], 0);
                    c.stipple(&face, 0, 0, 0, 9);
                }
                let edge = match (far, flash) {
                    (_, true) => 5,
                    (true, false) => 3,
                    (false, false) => 6,
                };
                c.line(a, b, 1.0, edge);
                if !far {
                    c.line(a, flip((pair[0].0 + 3.0, HORIZON as f32)), 1.0, 12);
                }
            }
        }
    }
}

/// Screen row of the floor `r` pad rows from the horizon.
fn depth(r: f32) -> f32 {
    HORIZON as f32 + 2.0 + (r / PAD_ROWS as f32).powf(1.6) * 46.0
}

fn across(col: f32, y: f32) -> f32 {
    80.0 + (col - PAD_COLS as f32 / 2.0) * (9.0 + (y - HORIZON as f32) * 0.62)
}

/// The top of the pad at `(col, row)`; `col` may be a fraction, for a row that has slid.
fn top(col: f32, row: i32) -> [Point; 4] {
    let (near, far) = (depth(row as f32 + 0.82), depth(row as f32 + 0.08));
    let (l, r) = (col + 0.07, col + 0.93);
    [(across(l, far), far), (across(r, far), far), (across(r, near), near), (across(l, near), near)]
}

/// Pads as solid slabs. `down` letters of the title have landed, `fresh` is the column of
/// the one that just did, and `run` the column of the beat running over them afterwards.
/// `sway` is how many pads the rows have slid, neighbouring rows opposite ways.
pub fn floor(c: &mut Canvas, down: usize, fresh: Option<i32>, run: Option<i32>, sway: f32) {
    c.rect(0, HORIZON, W, H - HORIZON, 0);
    // Light in the gaps between the pads.
    for k in 0..=PAD_COLS {
        c.line((across(k as f32, HORIZON as f32 + 1.0), HORIZON as f32 + 1.0), (across(k as f32, H as f32), H as f32), 1.0, 12);
    }
    for row in 0..PAD_ROWS {
        let thick = 1.0 + row as f32 * 0.9;
        let slide = if row % 2 == 0 { sway } else { -sway };
        // One spare pad each side, to fill what a slid row leaves.
        for col in -1..=PAD_COLS {
            let quad = top(col as f32 + slide, row);
            let set = (col * 5 + row * 3).rem_euclid(7) < 2;
            let hot = fresh == Some(col) || run == Some(col);
            let (face, shine, front) = match () {
                () if hot => (6, 15, 7),
                () if set && col < down as i32 => (5, 5, 10),
                () => (2, 3, 8),
            };
            if hot || (set && col < down as i32) {
                let (x, y) = ((quad[0].0 + quad[2].0) / 2.0, (quad[0].1 + quad[2].1) / 2.0);
                let wide = (quad[2].0 - quad[3].0) * 0.75;
                c.glow(x, y, wide, wide * 0.36, if hot { 7 } else { 3 }, 7);
            }
            // The front of the slab, then its top, lit along the back edge.
            let [_, _, near_r, near_l] = quad;
            let side = [near_l, near_r, (near_r.0, near_r.1 + thick), (near_l.0, near_l.1 + thick)];
            c.poly(&[&side], front);
            let mut under = Canvas::layer();
            under.poly(&[&side], 0);
            c.stipple(&under, 0, 0, 0, 5);
            let mut slab = Canvas::layer();
            slab.poly(&[&quad], face);
            c.over(&slab, 0, 0, None);
            // The nearer half of a face falls into shadow.
            let mid = |a: Point, b: Point| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let [far_l, far_r, ..] = quad;
            let half = [mid(far_l, near_l), mid(far_r, near_r), near_r, near_l];
            let mut shade = Canvas::layer();
            shade.poly(&[&half], 0);
            let tone = match face {
                5 => 11,
                6 => 7,
                _ => 8,
            };
            c.stipple(&shade, 0, 0, tone, 7);
            c.line((far_l.0 + 1.0, far_l.1), (far_r.0 - 1.0, far_r.1), 1.0, shine);
            // A beam rising off the pads that have just been struck.
            if fresh == Some(col) && row > 0 {
                let mut beam = Canvas::layer();
                beam.poly(&[&[(far_l.0 + 1.0, far_l.1 - 14.0), (far_r.0 - 1.0, far_r.1 - 14.0), far_r, far_l]], 6);
                c.stipple(&beam, 0, 0, 6, 3);
            }
        }
    }
    // The sun on the floor, and haze where it meets the sky.
    for k in 0..7u32 {
        let y = HORIZON + 2 + k as i32 * 3;
        let spread = 26 - k as i32 * 2;
        // Broken dashes, like light on water.
        for i in 0..3 {
            let at = 80 + ((noise(k * 7 + i) - 0.5) * 2.0 * spread as f32) as i32;
            let long = 2 + (noise(k * 11 + i + 40) * (9 - k) as f32) as i32;
            c.rect(at - long / 2, y, long, 1, if k < 3 { 6 } else { 7 });
        }
    }
    for (y, color, level) in [(HORIZON + 1, 12, 12), (HORIZON + 3, 12, 8), (HORIZON + 5, 12, 4)] {
        c.dither(0, y, W, 2, color, level);
    }
    c.rect(0, HORIZON, W, 1, 15);
}
