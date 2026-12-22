//! Title lettering and effects shared by the boot pictures.

use crate::pixel::{noise, Canvas, Point};

const P: &[&[Point]] = &[
    &[(0.0, 0.0), (15.0, 0.0), (20.0, 4.0), (20.0, 15.0), (15.0, 19.0), (8.0, 19.0), (8.0, 30.0), (0.0, 30.0)],
    &[(8.0, 6.0), (12.0, 6.0), (13.0, 8.0), (13.0, 11.0), (12.0, 13.0), (8.0, 13.0)],
];
const E: &[&[Point]] = &[&[
    (0.0, 0.0), (19.0, 0.0), (18.0, 7.0), (8.0, 7.0), (8.0, 12.0), (16.0, 12.0), (15.0, 18.0), (8.0, 18.0),
    (8.0, 23.0), (19.0, 23.0), (19.0, 30.0), (0.0, 30.0),
]];
const R: &[&[Point]] = &[
    &[(0.0, 0.0), (15.0, 0.0), (20.0, 4.0), (20.0, 14.0), (16.0, 18.0), (22.0, 30.0), (13.0, 30.0), (8.5, 20.0), (8.0, 20.0), (8.0, 30.0), (0.0, 30.0)],
    &[(8.0, 6.0), (12.0, 6.0), (13.0, 8.0), (13.0, 11.0), (12.0, 13.0), (8.0, 13.0)],
];
const U: &[&[Point]] = &[&[
    (0.0, 0.0), (7.0, 0.0), (7.0, 21.0), (8.0, 22.0), (14.0, 22.0), (15.0, 21.0), (15.0, 0.0), (22.0, 0.0),
    (22.0, 26.0), (18.0, 30.0), (4.0, 30.0), (0.0, 26.0),
]];
const N: &[&[Point]] = &[&[
    (0.0, 0.0), (8.0, 0.0), (14.0, 13.0), (14.0, 0.0), (22.0, 0.0), (22.0, 30.0), (14.0, 30.0), (8.0, 17.0),
    (8.0, 30.0), (0.0, 30.0),
]];
const DASH: &[&[Point]] = &[&[(0.0, 12.0), (10.0, 12.0), (10.0, 19.0), (0.0, 19.0)]];
const EIGHT: &[&[Point]] = &[
    &[(4.0, 0.0), (17.0, 0.0), (21.0, 4.0), (21.0, 11.0), (18.0, 15.0), (21.0, 19.0), (21.0, 26.0), (17.0, 30.0), (4.0, 30.0), (0.0, 26.0), (0.0, 19.0), (3.0, 15.0), (0.0, 11.0), (0.0, 4.0)],
    &[(8.0, 6.0), (13.0, 6.0), (13.0, 12.0), (8.0, 12.0)],
    &[(8.0, 18.0), (13.0, 18.0), (13.0, 24.0), (8.0, 24.0)],
];
pub const LETTER_COUNT: usize = 7;
const LETTERS: [(&[&[Point]], f32); LETTER_COUNT] =
    [(P, 20.0), (E, 19.0), (R, 22.0), (U, 22.0), (N, 22.0), (DASH, 10.0), (EIGHT, 21.0)];
const SPACE: f32 = 2.5;
/// How far the letters lean.
const LEAN: f32 = 0.16;
/// Depth of the block behind each letter.
const DEPTH: i32 = 4;

/// The centre of letter `n` of the title and its foot, for dust under it.
pub fn letter_foot(n: usize, top: f32, size: f32) -> Point {
    let before: f32 = LETTERS.iter().take(n).map(|l| l.1 + SPACE).sum();
    (title_left(size) + (before + LETTERS[n].1 / 2.0) * size, top + 30.0 * size)
}

fn title_left(size: f32) -> f32 {
    let wide: f32 = LETTERS.iter().map(|l| l.1 + SPACE).sum::<f32>() - SPACE;
    (crate::pixel::W as f32 - (wide + 30.0 * LEAN) * size) / 2.0
}

/// Letter `n` of PERUN-8 as a heavy block with its top at `top`. `glint` is the column a
/// shine is passing.
pub fn letter(canvas: &mut Canvas, n: usize, top: f32, size: f32, glint: f32) {
    let (contours, _) = LETTERS[n];
    let before: f32 = LETTERS.iter().take(n).map(|l| l.1 + SPACE).sum();
    let left = title_left(size) + before * size;
    let placed: Vec<Vec<Point>> = contours
        .iter()
        .map(|c| c.iter().map(|&(x, y)| (left + (x + (30.0 - y) * LEAN) * size, top + y * size)).collect())
        .collect();
    let shape: Vec<&[Point]> = placed.iter().map(Vec::as_slice).collect();
    let mut face = Canvas::layer();
    face.poly(&shape, 5);
    // Block behind, then a dark rim round the whole.
    let mut block = Canvas::layer();
    for d in (0..=DEPTH).rev() {
        block.over(&face, d / 2, d, Some(if d > 2 { 12 } else { 7 }));
    }
    canvas.stipple(&block, 3, 6, 0, 10);
    canvas.over_rimmed(&block, 0, 0, 0);
    let height = 30.0 * size;
    let (from_x, from_y, to_x, to_y) = face.bounds();
    for y in from_y..to_y {
        for x in from_x..to_x {
            if face.get(x, y).is_none() {
                continue;
            }
            let down = (y as f32 - top) / height;
            // Bands from cream to brick, dithered where they meet.
            let odd = (x + y) % 2 == 0;
            let mut c = match down {
                d if d < 0.30 => 5,
                d if d < 0.38 => if odd { 5 } else { 15 },
                d if d < 0.55 => 15,
                d if d < 0.63 => if odd { 15 } else { 6 },
                d if d < 0.90 => 6,
                _ => 7,
            };
            if face.get(x, y - 1).is_none() || face.get(x - 1, y).is_none() {
                c = 5;
            } else if face.get(x, y + 1).is_none() || face.get(x + 1, y).is_none() {
                c = 7;
            }
            let along = x as f32 + y as f32 * 0.6 - glint;
            if (0.0..5.0).contains(&along) {
                c = 5;
            }
            canvas.put(x, y, c);
        }
    }
}

/// A forked lightning stroke from `a` to `b`; `seed` changes its shape.
pub fn bolt(canvas: &mut Canvas, a: Point, b: Point, seed: u32, wide: f32) {
    const PARTS: usize = 9;
    let mut points = [a; PARTS + 1];
    for (i, p) in points.iter_mut().enumerate() {
        let t = i as f32 / PARTS as f32;
        let jag = if i == 0 || i == PARTS { 0.0 } else { (noise(seed + i as u32) - 0.5) * 18.0 };
        *p = (a.0 + (b.0 - a.0) * t + jag, a.1 + (b.1 - a.1) * t);
    }
    for (extra, color) in [(wide + 2.0, 7u8), (wide, 6), (wide / 2.0, 5)] {
        for s in points.windows(2) {
            canvas.line(s[0], s[1], extra, color);
        }
        for k in [3usize, 6] {
            let from = points[k];
            let side = if noise(seed + 40 + k as u32) > 0.5 { 1.0 } else { -1.0 };
            let elbow = (from.0 + side * 9.0, from.1 + 6.0);
            let end = (elbow.0 + side * 4.0, elbow.1 + 10.0);
            canvas.line(from, elbow, extra * 0.55, color);
            canvas.line(elbow, end, extra * 0.4, color);
        }
    }
}

/// Chunks and sparks thrown from `at`, `age` seconds after an impact.
pub fn sparks(canvas: &mut Canvas, at: Point, age: f32, count: u32, seed: u32) {
    if !(0.0..0.5).contains(&age) {
        return;
    }
    for i in 0..count {
        let n = seed + i * 3;
        let angle = -std::f32::consts::PI * (0.05 + 0.9 * noise(n));
        let speed = 30.0 + 80.0 * noise(n + 1);
        let x = at.0 + angle.cos() * speed * age;
        let y = at.1 + angle.sin() * speed * age + 140.0 * age * age;
        let big = if age < 0.22 && noise(n + 2) > 0.5 { 2 } else { 1 };
        canvas.rect(x as i32, y as i32, big, big, if age < 0.18 { 5 } else if age < 0.34 { 6 } else { 7 });
    }
}

/// A rolling puff of dust either side of `at`.
pub fn dust(canvas: &mut Canvas, at: Point, age: f32) {
    if !(0.0..0.4).contains(&age) {
        return;
    }
    let spread = 4.0 + age * 40.0;
    let size = 3.5 * (1.0 - age / 0.4);
    for side in [-1.0f32, 1.0] {
        for (k, lift) in [(1.0, 0.0), (0.6, 2.5), (1.35, 1.0)] {
            let (x, y) = (at.0 + side * spread * k, at.1 + 1.0 - lift - age * 8.0);
            canvas.ellipse(x, y, size + 1.0, size, 4);
            canvas.ellipse(x - 0.5, y - 0.8, size * 0.6, size * 0.5, 11);
        }
    }
}

/// Screen offset in cells for impacts at `hits` seconds, dying away.
pub fn shake(t: f32, hits: &[(f32, f32)]) -> (i32, i32) {
    for &(at, force) in hits.iter().rev() {
        let age = t - at;
        if (0.0..0.18).contains(&age) {
            let amp = force * (1.0 - age / 0.18);
            let flip = if ((age * 30.0) as i32) % 2 == 0 { 1.0 } else { -1.0 };
            return ((amp * 0.5 * flip).round() as i32, (amp * flip).round() as i32);
        }
    }
    (0, 0)
}

/// When each letter of the title lands, `first` and then `step` apart. Draws the letters
/// that are falling or down, with their dust. `glint` is the column a shine is passing, and
/// `bob` how far above its place each standing letter is.
pub fn slam_title(canvas: &mut Canvas, t: f32, first: f32, step: f32, top: f32, size: f32, glint: f32, bob: impl Fn(usize) -> f32) {
    for n in 0..LETTERS.len() {
        let land = first + step * n as f32;
        let fall = 0.11;
        if t < land - fall {
            continue;
        }
        let drop = ((land - t).max(0.0) / fall).powi(2) * (top + 40.0);
        // One small bounce after landing.
        let age = t - land;
        let hop = if (0.0..0.1).contains(&age) { (age / 0.1 * std::f32::consts::PI).sin() * 3.0 } else { 0.0 };
        letter(canvas, n, top - drop - hop - bob(n), size, glint);
    }
    for n in 0..LETTERS.len() {
        let age = t - (first + step * n as f32);
        dust(canvas, letter_foot(n, top, size), age);
        sparks(canvas, letter_foot(n, top, size), age, 7, 500 + n as u32 * 37);
    }
}

