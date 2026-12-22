//! Reference cases for the grain cloud and the parts under it. The cloud is drawn from its lanes
//! (heights, window, recent triggers) and the viewpoint, so a case stores those.

use super::pictures::{floats, pairs};
use super::screens::hints;
use super::{text, Cases};
use deck_ui::draw::{draw_line, fill_rect};
use deck_ui::widgets::cloud_hits::Hits;
use deck_ui::widgets::cloud_view::Projection;
use deck_ui::widgets::grain_trail::{GrainTrail, Stroke};
use deck_ui::widgets::{CloudLane, CloudReadout, PixelCloud};
use p8_core::PaletteIndex;
use deck_ui::Rect;

const COLS: usize = 24;
const ROWS: usize = 12;

/// A source whose harmonics fall away upwards, with a bump that sits elsewhere in each lane.
fn heights(lane: usize) -> Vec<f32> {
    (0..ROWS * COLS)
        .map(|i| {
            let (row, col) = (i / COLS, i % COLS);
            let t = col as f32 / COLS as f32;
            let bump = ((t * 5.0 + lane as f32 * 1.7).sin() * 0.5 + 0.5) * (1.0 - row as f32 / ROWS as f32 * 0.8);
            (bump * 100.0).round() / 100.0
        })
        .collect()
}

pub(super) struct Lane {
    pub heights: Vec<f32>,
    pub head: f32,
    pub window: f32,
    pub marks: Vec<(f32, f32)>,
    pub travel: f32,
    pub travel_secs: f32,
    pub label: &'static str,
    pub active: bool,
}

impl Lane {
    pub fn view(&self) -> CloudLane<'_> {
        CloudLane {
            heights: &self.heights, cols: COLS, rows: ROWS, head: self.head, window: self.window, marks: &self.marks,
            travel: self.travel, travel_secs: self.travel_secs, label: self.label, active: self.active,
        }
    }

    pub fn json(&self) -> String {
        format!(
            "{{\"heights\":{},\"cols\":{COLS},\"rows\":{ROWS},\"head\":{:?},\"window\":{:?},\"marks\":{},\"travel\":{:?},\"travel_secs\":{:?},\"label\":{},\"active\":{}}}",
            floats(&self.heights), self.head, self.window, pairs(&self.marks), self.travel, self.travel_secs, text(self.label), self.active
        )
    }
}

/// Four voices as on the GRANULAR screen; the second is the one shown.
pub(super) fn lanes(active: usize, busy: bool) -> Vec<Lane> {
    let marks = [vec![(0.3, 1.0), (0.55, 0.62), (0.8, 0.2)], vec![(0.12, 0.9), (0.7, 0.45)], vec![], vec![(0.95, 0.8), (0.02, 0.3), (0.5, 0.05)]];
    ["GRN1", "GRN2", "GRN3", "GRN4"]
        .iter()
        .enumerate()
        .map(|(i, label)| Lane {
            heights: heights(i),
            head: [0.35, 0.6, 0.9, 0.05][i],
            window: [0.2, 0.35, 0.1, 0.5][i],
            marks: if busy { marks[i].clone() } else { vec![] },
            travel: 0.05 + 0.03 * i as f32,
            travel_secs: 0.2 + 0.1 * i as f32,
            label,
            active: i == active,
        })
        .collect()
}

/// The cloud's inputs as the fields of a record, without braces.
pub(super) fn cloud_fields(lanes: &[Lane], yaw: f32, tilt: f32, harmonics: bool, energy: f32, time: f32) -> String {
    let said: Vec<String> = lanes.iter().map(Lane::json).collect();
    format!("\"lanes\":[{}],\"yaw\":{yaw:?},\"tilt\":{tilt:?},\"harmonics\":{harmonics},\"energy\":{energy:?},\"time\":{time:?}", said.join(","))
}

pub(super) fn cloud_json(lanes: &[Lane], rect: Rect, yaw: f32, tilt: f32, harmonics: bool, energy: f32, time: f32) -> String {
    let fields = cloud_fields(lanes, yaw, tilt, harmonics, energy, time);
    format!("{{\"rect\":{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}},{fields}}}", rect.x, rect.y, rect.w, rect.h)
}

/// The box the cloud sits in, seen from `yaw` and `tilt`: the edges along the lanes, across them and up.
fn view_cases(cases: &mut Cases) {
    for (name, rect, yaw, tilt) in [
        ("turned", Rect::new(0, 0, 442, 197), 30.0f32, 30.0f32),
        ("from the front", Rect::new(0, 0, 442, 197), 0.0, 0.0),
        ("from above", Rect::new(0, 0, 442, 197), 90.0, 90.0),
        ("from behind", Rect::new(0, 0, 300, 220), -135.0, 45.0),
        ("offset, wide and low", Rect::new(11, 9, 500, 80), 20.0, 60.0),
        ("small and tall", Rect::new(0, 0, 100, 200), 60.0, 25.0),
    ] {
        let inputs = format!("{{\"rect\":{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}},\"yaw\":{yaw:?},\"tilt\":{tilt:?}}}", rect.x, rect.y, rect.w, rect.h);
        cases.add("cloud-view", name, (rect.x + rect.w, rect.y + rect.h), 0, inputs, |fb| {
            let view = Projection::fit(yaw, tilt, rect);
            let corner = |i: usize| view.point((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32 * 60.0);
            for i in 0..8 {
                for (bit, color) in [(1, 8), (2, 9), (4, 6)] {
                    if i / bit % 2 == 0 {
                        let (a, b) = (corner(i), corner(i + bit));
                        draw_line(fb, a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, PaletteIndex::new(color));
                    }
                }
            }
        });
    }
}

/// What triggers do along a lane: at each of 192 places a bar for the swell, 2 px wide and up to
/// 60 high, standing on a baseline 16 above the foot, and under it a strip for the light.
fn hit_cases(cases: &mut Cases) {
    let rect = Rect::new(0, 0, 384, 80);
    let many = [(0.3, 1.0), (0.55, 0.62), (0.8, 0.2), (0.12, 0.9)];
    for (name, marks, travel, secs) in [
        ("no triggers", &[][..], 0.1f32, 0.2f32),
        ("fresh", &many[..1], 0.1, 0.2),
        ("fading", &many[1..3], 0.15, 0.35),
        ("four at once", &many[..], 0.08, 0.2),
        ("wraps round the end", &[(0.95, 0.7), (0.02, 1.0)][..], 0.3, 0.5),
        ("stalled and dark", &[(0.4, 0.0), (0.5, 1.0)][..], 0.2, 0.0),
    ] {
        let inputs = format!("{{\"marks\":{},\"travel\":{travel:?},\"travel_secs\":{secs:?}}}", pairs(marks));
        cases.add("cloud-hits", name, (rect.w, rect.h), 0, inputs, |fb| {
            let hits = Hits::new(marks, travel, secs);
            for i in 0..192 {
                let (push, light) = hits.at((i as f32 + 0.5) / 192.0);
                let tall = ((push * 40.0) as i32).min(60);
                fill_rect(fb, Rect::new(i * 2, rect.h - 16 - tall, 2, tall), PaletteIndex::new(6));
                let ink = if light > 0.75 { 15 } else if light > 0.4 { 6 } else if light > 0.15 { 7 } else { 3 };
                fill_rect(fb, Rect::new(i * 2, rect.h - 12, 2, 8), PaletteIndex::new(ink));
            }
        });
    }
}

/// The grains of the last two seconds, as the strokes of the plot under the cloud.
pub(super) fn strokes_json(strokes: &[Stroke]) -> String {
    let said: Vec<String> = strokes.iter().map(|s| format!("{{\"age\":{:?},\"pan\":{:?},\"length\":{:?}}}", s.age, s.pan, s.length)).collect();
    format!("[{}]", said.join(","))
}

fn trail_cases(cases: &mut Cases) {
    let s = |age, pan, length| Stroke { age, pan, length };
    let busy = [
        s(0.0, 0.5, 0.05), s(0.1, 0.1, 0.12), s(0.2, 0.9, 0.03), s(0.24, 0.3, 0.2), s(0.25, 0.7, 0.08), s(0.4, 0.0, 0.1),
        s(0.59, 1.0, 0.06), s(0.6, 0.45, 0.3), s(0.8, 0.2, 0.15), s(0.99, 0.6, 0.02), s(1.0, 0.5, 0.1), s(1.5, 0.5, 0.1),
    ];
    let edge = [s(0.02, -0.3, 0.9), s(0.05, 1.4, 0.0), s(0.3, 0.5, 2.0), s(0.5, 0.5, 0.5), s(0.95, 0.25, 0.6)];
    for (name, rect, strokes) in [
        ("quiet", Rect::new(0, 0, 162, 77), &[][..]),
        ("busy", Rect::new(0, 0, 162, 77), &busy[..]),
        ("strokes at the edges", Rect::new(0, 0, 162, 77), &edge[..]),
        ("offset, wide", Rect::new(9, 5, 301, 60), &busy[..]),
        ("small", Rect::new(0, 0, 30, 20), &busy[..]),
        ("too small for a plot", Rect::new(0, 0, 6, 6), &busy[..]),
    ] {
        let inputs = format!("{{\"rect\":{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}},\"strokes\":{}}}", rect.x, rect.y, rect.w, rect.h, strokes_json(strokes));
        cases.add("grain-trail", name, (rect.x + rect.w, rect.y + rect.h), 0, inputs, |fb| {
            GrainTrail { strokes }.render(fb, rect);
        });
    }
}

/// Strokes of the plot as the GRANULAR screen has them: age and length are shares of two seconds.
pub(super) fn busy_strokes() -> Vec<Stroke> {
    let s = |age, pan, length| Stroke { age, pan, length };
    vec![s(0.02, 0.5, 0.03), s(0.1, 0.15, 0.06), s(0.17, 0.85, 0.02), s(0.3, 0.4, 0.1), s(0.52, 0.7, 0.05), s(0.7, 0.1, 0.08), s(0.93, 0.55, 0.02)]
}

pub(super) type Figures = [(&'static str, &'static str); 4];

/// The upper half of the screen: a title, four voices, the viewpoint, four figures and the plot.
fn readout_cases(cases: &mut Cases) {
    let busy = lanes(1, true);
    let quiet = lanes(3, false);
    let strokes = busy_strokes();
    let pad: Figures = [("MODE", "PAD"), ("SOURCE", "ADDITIVE"), ("GRAINS", "24/S"), ("SIZE", "80MS")];
    let glitch: Figures = [("MODE", "GLITCH"), ("FILE", "AMEN-LOOP"), ("SLICE", "1/16"), ("REPEAT", "X4")];
    // (name, lanes, rect, yaw, tilt, harmonics, energy, time, figures, strokes)
    let all: [(&str, &[Lane], Rect, f32, f32, bool, f32, f32, &Figures, &[Stroke]); 4] = [
        ("pad voice", &busy, Rect::new(0, 0, 624, 222), 30.0, 30.0, false, 0.6, 1.1, &pad, &strokes),
        ("glitch voice, harmonics", &quiet, Rect::new(0, 0, 624, 222), -60.0, 45.0, true, 0.2, 3.4, &glitch, &[]),
        ("narrow, no room for the cloud", &busy, Rect::new(0, 0, 250, 222), 30.0, 30.0, false, 0.6, 1.1, &pad, &strokes),
        ("offset, short", &quiet, Rect::new(8, 4, 500, 150), 0.0, 20.0, false, 0.0, 0.0, &glitch, &strokes),
    ];
    for (name, lanes, rect, yaw, tilt, harmonics, energy, time, figures, strokes) in all {
        let title = format!("GRAIN SOURCE CLOUD  //  {}", lanes.iter().find(|l| l.active).map_or("-", |l| l.label));
        let cloud = cloud_json(lanes, rect, yaw, tilt, harmonics, energy, time);
        let inputs = format!(
            "{},\"title\":{},\"figures\":{},\"trail_title\":\"GRAINS // L-R\",\"strokes\":{}}}",
            cloud.trim_end_matches('}'), text(&title), hints(figures), strokes_json(strokes)
        );
        let views: Vec<CloudLane> = lanes.iter().map(Lane::view).collect();
        cases.add("cloud-readout", name, (rect.x + rect.w, rect.y + rect.h), 0, inputs, |fb| {
            CloudReadout {
                title: &title, lanes: &views, yaw, tilt, harmonics, energy, time, figures, trail_title: "GRAINS // L-R", strokes,
            }
            .render(fb, rect);
        });
    }
}

pub(super) fn add(cases: &mut Cases) {
    readout_cases(cases);
    trail_cases(cases);
    view_cases(cases);
    hit_cases(cases);
    let busy = lanes(1, true);
    let quiet = lanes(0, false);
    let two = &busy[1..3];
    // (name, lanes, rect, yaw, tilt, harmonics, energy, time)
    let all: [(&str, &[Lane], Rect, f32, f32, bool, f32, f32); 8] = [
        ("turned", &busy, Rect::new(0, 0, 442, 197), 30.0, 30.0, false, 0.5, 1.3),
        ("from the front", &busy, Rect::new(0, 0, 442, 197), 0.0, 60.0, false, 1.0, 0.0),
        ("from the side, quiet", &quiet, Rect::new(0, 0, 442, 197), 90.0, 15.0, false, 0.0, 4.2),
        ("from behind, above", &busy, Rect::new(0, 0, 442, 197), -150.0, 80.0, false, 0.8, 2.5),
        ("harmonics", &busy, Rect::new(0, 0, 442, 197), 30.0, 30.0, true, 0.5, 1.3),
        ("harmonics, quiet, flat", &quiet, Rect::new(0, 0, 442, 197), -45.0, 0.0, true, 0.0, 0.7),
        ("two lanes, offset box", two, Rect::new(7, 5, 301, 151), 30.0, 30.0, false, 0.3, 0.4),
        ("too small to draw", &busy, Rect::new(0, 0, 70, 50), 30.0, 30.0, false, 0.5, 1.0),
    ];
    for (name, lanes, rect, yaw, tilt, harmonics, energy, time) in all {
        let inputs = cloud_json(lanes, rect, yaw, tilt, harmonics, energy, time);
        let views: Vec<CloudLane> = lanes.iter().map(Lane::view).collect();
        let size = (rect.x + rect.w, rect.y + rect.h);
        cases.add("pixel-cloud", name, size, 0, inputs, |fb| {
            PixelCloud { lanes: &views, yaw, tilt, harmonics, energy, time }.render(fb, rect);
        });
    }
}
