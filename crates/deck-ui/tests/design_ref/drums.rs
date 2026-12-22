//! Reference cases for the drum pictures. The pen is checked on its own; the drums are drawn from
//! the knobs and a hit.

use super::{text, Cases};
use deck_ui::widgets::drum_pen::{arc, oval, Pen, P};
use deck_ui::widgets::{DrumIcon, DrumKind};
use deck_ui::Rect;

/// One pen stroke, as the widget draws it and as a recipe takes it.
enum Stroke {
    Area(Vec<P>, u8, Option<u8>),
    Lit(Vec<P>, f32, f32, [u8; 3], Option<u8>),
    Check(Vec<P>, u8, u8),
    Line(Vec<P>, i32, u8),
    Blob(P, i32, u8, u8),
    Put(i32, i32, u8),
}

fn points(pts: &[P]) -> String {
    format!("[{}]", pts.iter().map(|p| format!("[{:?},{:?}]", p.0, p.1)).collect::<Vec<_>>().join(","))
}

fn ink(ink: Option<u8>) -> String {
    ink.map_or("null".into(), |c| c.to_string())
}

impl Stroke {
    fn draw(&self, pen: &mut Pen) {
        match self {
            Stroke::Area(pts, c, i) => pen.area(pts, |_, _| *c, *i),
            Stroke::Lit(pts, from, to, ramp, i) => pen.lit(pts, *from, *to, *ramp, *i),
            Stroke::Check(pts, a, b) => pen.area(pts, |x, y| if (x + y) % 2 == 0 { *a } else { *b }, None),
            Stroke::Line(pts, w, c) => pen.line(pts, *w, *c),
            Stroke::Blob(at, r, c, shine) => pen.blob(*at, *r, *c, *shine),
            Stroke::Put(x, y, c) => pen.put(*x, *y, *c),
        }
    }

    fn json(&self) -> String {
        match self {
            Stroke::Area(pts, c, i) => format!("{{\"kind\":\"area\",\"pts\":{},\"color\":{c},\"ink\":{}}}", points(pts), ink(*i)),
            Stroke::Lit(pts, from, to, ramp, i) => format!(
                "{{\"kind\":\"lit\",\"pts\":{},\"from\":{from:?},\"to\":{to:?},\"ramp\":{ramp:?},\"ink\":{}}}",
                points(pts), ink(*i)
            ),
            Stroke::Check(pts, a, b) => format!("{{\"kind\":\"check\",\"pts\":{},\"a\":{a},\"b\":{b}}}", points(pts)),
            Stroke::Line(pts, w, c) => format!("{{\"kind\":\"line\",\"pts\":{},\"width\":{w},\"color\":{c}}}", points(pts)),
            Stroke::Blob(at, r, c, shine) => {
                format!("{{\"kind\":\"blob\",\"at\":[{:?},{:?}],\"r\":{r},\"color\":{c},\"shine\":{shine}}}", at.0, at.1)
            }
            Stroke::Put(x, y, c) => format!("{{\"kind\":\"put\",\"x\":{x},\"y\":{y},\"color\":{c}}}"),
        }
    }
}

fn pen_cases(cases: &mut Cases) {
    let hoop = oval(50.0, 40.0, 30.0, 12.0);
    let wedge = vec![(10.0, 90.0), (50.0, 55.0), (92.0, 88.0)];
    let strokes_a = vec![
        Stroke::Check(oval(50.0, 91.0, 34.0, 6.0), 9, 0),
        Stroke::Lit(hoop.clone(), 20.0, 80.0, [10, 3, 9], Some(5)),
        Stroke::Area(wedge.clone(), 7, None),
        Stroke::Area(vec![(60.0, 60.0), (95.0, 60.0), (95.0, 80.0), (60.0, 80.0)], 4, Some(6)),
        Stroke::Line(vec![(5.0, 5.0), (40.0, 30.0), (22.0, 52.0)], 1, 15),
        Stroke::Line(arc(50.0, 70.0, 20.0, 8.0, 3.0, 0.55, 0.9), 2, 6),
        Stroke::Blob((30.0, 70.0), 3, 6, 5),
        Stroke::Put(1, 1, 12),
        Stroke::Put(-1, 4, 12),
    ];
    // Shapes and lines that run past the edge of the picture are cut there.
    let strokes_b = vec![
        Stroke::Area(vec![(-20.0, 30.0), (70.0, -15.0), (130.0, 40.0), (60.0, 120.0)], 11, Some(5)),
        Stroke::Lit(vec![(-10.0, 50.0), (110.0, 50.0), (110.0, 110.0), (-10.0, 110.0)], 0.0, 100.0, [6, 7, 12], Some(10)),
        Stroke::Line(vec![(-20.0, -10.0), (50.0, 50.0), (120.0, 105.0)], 3, 5),
        Stroke::Blob((98.0, 2.0), 4, 4, 5),
        Stroke::Put(200, 3, 1),
    ];
    for (name, rect, strokes) in [
        ("shapes", Rect::new(0, 0, 210, 210), &strokes_a),
        ("wide box", Rect::new(0, 0, 300, 240), &strokes_a),
        ("small", Rect::new(0, 0, 100, 100), &strokes_a),
        ("tiny", Rect::new(0, 0, 20, 20), &strokes_a),
        ("cut at the edge", Rect::new(0, 0, 210, 210), &strokes_b),
        ("cut, offset box", Rect::new(7, 5, 163, 150), &strokes_b),
    ] {
        let said: Vec<String> = strokes.iter().map(Stroke::json).collect();
        let inputs = format!("{{\"rect\":{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}},\"strokes\":[{}]}}", rect.x, rect.y, rect.w, rect.h, said.join(","));
        let size = (rect.x + rect.w, rect.y + rect.h);
        cases.add("drum-pen", name, size, 0, inputs, |fb| {
            let mut pen = Pen::new(fb, rect);
            for s in strokes {
                s.draw(&mut pen);
            }
        });
    }
}

/// (name, tune, decay, extra, tone, warmth, hit): the knobs of a drum, and how far into a hit it is.
type Knobs = (&'static str, f32, f32, f32, f32, f32, f32);

const SETS: [Knobs; 7] = [
    ("rest", 0.5, 0.5, 0.5, 0.5, 0.5, 0.0),
    ("all low", 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
    ("all high", 1.0, 1.0, 1.0, 1.0, 1.0, 0.0),
    ("hit", 0.5, 0.5, 0.5, 0.5, 0.5, 1.0),
    ("soft hit", 0.3, 0.8, 0.2, 0.9, 0.1, 0.15),
    ("warm and bright", 0.7, 0.2, 0.9, 0.7, 0.8, 0.5),
    ("cool and dull", 0.2, 0.9, 0.6, 0.2, 0.4, 0.3),
];

const KINDS: [(DrumKind, &str); 8] = [
    (DrumKind::Kick, "kick"),
    (DrumKind::Snare, "snare"),
    (DrumKind::Clap, "clap"),
    (DrumKind::Rim, "rim"),
    (DrumKind::ClosedHat, "closedhat"),
    (DrumKind::OpenHat, "openhat"),
    (DrumKind::Tom, "tom"),
    (DrumKind::Cowbell, "cowbell"),
];

fn drum_inputs(kind: &str, rect: Rect, k: Knobs) -> String {
    format!(
        "{{\"rect\":{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}},\"kind\":{},\"tune\":{:?},\"decay\":{:?},\"extra\":{:?},\"tone\":{:?},\"warmth\":{:?},\"hit\":{:?}}}",
        rect.x, rect.y, rect.w, rect.h, text(kind), k.1, k.2, k.3, k.4, k.5, k.6
    )
}

/// The drum pictures, the drum alone (`skins` or `metals`) or whole.
fn drum_cases(cases: &mut Cases, part: &str, kinds: &[&str], whole: bool) {
    for (kind, said) in KINDS.iter().filter(|k| kinds.contains(&k.1)) {
        for (i, k) in SETS.iter().enumerate() {
            // The first two are drawn large, in a box that is not square; the rest on a small square.
            let rect = if i < 2 { Rect::new(0, 0, 210, 210) } else { Rect::new(4, 3, 150, 150) };
            let icon = DrumIcon { kind: *kind, tune: k.1, decay: k.2, extra: k.3, tone: k.4, warmth: k.5, hit: k.6 };
            let size = (rect.x + rect.w, rect.y + rect.h);
            let draw = |fb: &mut deck_ui::IndexedFramebuffer| if whole { icon.render(fb, rect) } else { icon.render_body(fb, rect) };
            cases.add(part, &format!("{said}, {}", k.0), size, 0, drum_inputs(said, rect, *k), draw);
        }
    }
}

pub(super) fn add(cases: &mut Cases) {
    pen_cases(cases);
    drum_cases(cases, "drum-skins", &["kick", "snare", "rim", "tom"], false);
    drum_cases(cases, "drum-metals", &["closedhat", "openhat", "cowbell", "clap"], false);
    let all = ["kick", "snare", "clap", "rim", "closedhat", "openhat", "tom", "cowbell"];
    drum_cases(cases, "drum-picture", &all, true);
}
