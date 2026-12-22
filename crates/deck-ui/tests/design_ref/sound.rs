//! Reference cases for the parts of the sound screens: the knob's pieces, plots, value cells
//! and the panels around them.

use super::Cases;
use deck_ui::widgets::{BarNote, EnvelopeBlocks, PatternKnobs, RotaryDial, ScrollArrow, ValueBar, HeldNote, NoteBar, CurveLane, EnvelopeCurve, FlashRing, KnobFace, MarkerLine, ModGrid, MotionLane, PlotLine, SynthScope, ValueCell};
use p8_core::PaletteIndex;
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    knob_parts(cases);
    plots(cases);
    grids(cases);
    lanes(cases);
    bars(cases);
    knob_rows(cases);
    knob_row_atoms(cases);
    super::deck::add(cases);
}

fn plots(cases: &mut Cases) {
    let wave: Vec<f32> = (0..64).map(|i| (i as f32 * 0.29).sin() * 1.3).collect();
    for (name, points, (w, h)) in [
        ("wave", wave.clone(), (130, 90)),
        ("flat", vec![0.0; 64], (130, 90)),
        ("narrow", wave.clone(), (40, 24)),
    ] {
        let inputs = format!("{{\"points\":{points:?}}}");
        cases.add("synth-scope", name, (w, h), 0, inputs, |fb| SynthScope { points: &points }.render(fb, Rect::new(0, 0, w, h)));
    }
    let zig: Vec<(i32, i32)> = (0..40).map(|i| (4 + i, 4 + (i * 7 % 24))).collect();
    for (name, points, baseline) in [
        ("joined", vec![(2, 30), (14, 4), (26, 18), (46, 18)], None),
        ("one point", vec![(20, 20)], None),
        ("stems", zig.clone(), Some(18)),
    ] {
        let list: Vec<[i32; 2]> = points.iter().map(|p| [p.0, p.1]).collect();
        let inputs = format!("{{\"points\":{list:?},\"color\":13,\"baseline\":{}}}", baseline.map_or("null".into(), |b: i32| b.to_string()));
        cases.add("plot-line", name, (50, 34), 0, inputs, |fb| {
            PlotLine { points: &points, color: PaletteIndex::new(13), baseline }.render(fb);
        });
    }
    for (name, attack, decay, sustain, release) in [("silent", 0.3f32, 0.3f32, 0.0f32, 0.4f32), ("over full", 0.8, 0.6, 0.5, 0.9)] {
        let inputs = format!("{{\"attack\":{attack},\"decay\":{decay},\"sustain\":{sustain},\"release\":{release}}}");
        cases.add("envelope-curve", name, (120, 50), 0, inputs, |fb| {
            EnvelopeCurve { attack, decay, sustain, release }.render(fb, Rect::new(0, 0, 120, 50));
        });
    }
}

fn grids(cases: &mut Cases) {
    for (name, value, range, ground) in [("up", 30i8, 48i8, 2u8), ("down", -48, 48, 8), ("over", 120, 48, 3), ("nought", 0, 48, 2)] {
        let inputs = format!("{{\"value\":{value},\"range\":{range},\"ground\":{ground}}}");
        cases.add("value-cell", name, (24, 38), 0, inputs, |fb| {
            ValueCell { value, range, ground: PaletteIndex::new(ground) }.render(fb, Rect::new(0, 0, 24, 38));
        });
    }
    let up: [i8; 16] = std::array::from_fn(|i| ((i as i32 - 4) * 12).clamp(-127, 127) as i8);
    let down: [i8; 16] = std::array::from_fn(|i| (90 - i as i32 * 12) as i8);
    // (name, names, range, cursor, playhead, height)
    for (name, names, range, cursor, playhead, h) in [
        ("three rows", &["SLIDE", "MOD", "PAN"][..], 48i8, (2usize, 15usize), Some(0usize), 100),
        ("no cursor", &["SLIDE"][..], 48, (1, 4), None, 22),
        ("no range", &["SLIDE"][..], 0, (0, 0), None, 22),
    ] {
        let rows: [&[i8]; 3] = [&up, &down, &up];
        let values = &rows[..names.len()];
        let inputs = format!(
            "{{\"names\":{},\"values\":{:?},\"range\":{range},\"cursor\":[{},{}],\"playhead\":{}}}",
            super::texts(names),
            values,
            cursor.0,
            cursor.1,
            playhead.map_or("null".to_string(), |p| p.to_string())
        );
        cases.add("mod-grid", name, (400, h), 0, inputs, |fb| {
            ModGrid { names, values, range, cursor, playhead }.render(fb, Rect::new(0, 0, 400, h));
        });
    }
}

fn lanes(cases: &mut Cases) {
    for (name, color, (w, h)) in [("playhead", 15u8, (2, 36)), ("underline", 14, (6, 2))] {
        let inputs = format!("{{\"color\":{color}}}");
        cases.add("marker-line", name, (w, h), 0, inputs, |fb| {
            MarkerLine { color: PaletteIndex::new(color) }.render(fb, Rect::new(0, 0, w, h));
        });
    }
    let lane: Vec<i8> = (0..64).map(|i| ((i as f32 * 0.19).sin() * 70.0) as i8).collect();
    let flat = [0i8; 64];
    // (name, values, head, marked, recording, height, tip)
    let all: [(&str, &[i8], Option<usize>, u64, bool, i32, Option<&str>); 4] = [
        ("marked flat", &flat, Some(9), 0xFF, true, 38, None),
        ("odd height", &lane, Some(63), 0, false, 45, None),
        ("tip", &lane, Some(3), 0, false, 38, Some("HOLD TO ERASE")),
        ("tip flat", &flat, None, 0, false, 38, Some("HOLD TO ERASE")),
    ];
    for (name, values, head, marked, recording, h, tip) in all {
        let inputs = format!(
            "\"name\":\"CUTOFF\",\"dimmed\":false,\"name_width\":80,\"columns\":16,\"values\":{values:?},\"head\":{},\"marked\":{marked},\"recording\":{recording}",
            head.map_or("null".to_string(), |h| h.to_string())
        );
        let curve = CurveLane { name: "CUTOFF", dimmed: false, name_w: 80, columns: 16, values, head, marked, recording };
        let rect = Rect::new(0, 0, 400, h);
        if tip.is_none() {
            let curve_inputs = format!("{{\"rect\":{{\"x\":0,\"y\":0,\"w\":400,\"h\":{h}}},{inputs}}}");
            cases.add("curve-lane", name, (400, h + 2), 0, curve_inputs, |fb| curve.render(fb, rect));
        }
        let tip_text = tip.map_or("null".to_string(), super::text);
        let lane_inputs = format!("{{\"rect\":{{\"x\":0,\"y\":0,\"w\":400,\"h\":{h}}},\"tip\":{tip_text},\"lane\":{{{inputs}}}}}");
        cases.add("motion-lane", name, (400, h + 2), 0, lane_inputs, |fb| {
            let lane = CurveLane { name: "CUTOFF", dimmed: false, name_w: 80, columns: 16, values, head, marked, recording };
            MotionLane { lane, tip }.render(fb, rect);
        });
    }
}

fn bars(cases: &mut Cases) {
    let names = ["C#3", "D4", "A#2", "F1", "G5", "B3", "E2", "C6"];
    let held: Vec<HeldNote> = names.iter().enumerate().map(|(i, name)| HeldNote { name, level: i as f32 / 5.0 }).collect();
    let note = |start: f32, length: f32, height: f32, lit: bool| BarNote { start, length, height, level: 1.4, lit };
    let edges = [note(-0.5, 0.0, 2.0, true), note(0.98, 0.5, -1.0, false), note(1.0, 0.2, 0.5, false)];
    // (name, held, beats)
    for (name, count, beats) in [("eight held", 8usize, 4u8), ("edges", 1, 0), ("none held", 0, 8)] {
        let h: Vec<String> = held[..count].iter().map(|n| format!("{{\"name\":{},\"level\":{}}}", super::text(n.name), n.level)).collect();
        let n: Vec<String> = edges
            .iter()
            .map(|n| format!("{{\"start\":{},\"length\":{},\"height\":{},\"level\":{},\"lit\":{}}}", n.start, n.length, n.height, n.level, n.lit))
            .collect();
        let inputs = format!(
            "{{\"held\":[{}],\"notes\":[{}],\"beats\":{beats},\"held_label\":\"HELD\",\"empty\":\"ARP IS OFF\"}}",
            h.join(","),
            n.join(",")
        );
        cases.add("note-bar", name, (600, 150), 0, inputs, |fb| {
            NoteBar { held: &held[..count], notes: &edges, beats, held_label: "HELD", empty: "ARP IS OFF" }.render(fb, Rect::new(0, 0, 600, 150));
        });
    }
}

fn knob_row_atoms(cases: &mut Cases) {
    for (name, left, tall) in [("left", true, false), ("right", false, false), ("left tall", true, true), ("right tall", false, true)] {
        let inputs = format!("{{\"x\":2,\"y\":2,\"left\":{left},\"tall\":{tall}}}");
        cases.add("scroll-arrow", name, (12, 18), 0, inputs, |fb| ScrollArrow { left, tall }.render(fb, 2, 2));
    }
    for (name, value) in [("blocks", 17), ("one block", 1)] {
        let inputs = format!("{{\"value\":{value},\"color\":6,\"blocks\":[11,10]}}");
        cases.add("value-bar", name, (3, 80), 8, inputs, |fb| {
            let blocks = Some((PaletteIndex::new(11), PaletteIndex::new(10)));
            ValueBar { value, color: PaletteIndex::new(6), blocks }.render(fb, Rect::new(0, 0, 3, 80));
        });
    }
}

const KNOBS: [(&str, f32, &str, bool); 8] = [
    ("LEVEL", 0.8, "80%", false),
    ("PAN", 0.3, "L40", true),
    ("TUNE", 0.5, "+0", true),
    ("DECAY", 0.6, "600MS", false),
    ("ATTACK", 0.0, "0MS", false),
    ("HOLD", 0.2, "40MS", false),
    ("SUSTAIN", 1.0, "100%", false),
    ("RELEASE", 0.4, "OFF", false),
];

fn dials(count: usize, focused: usize) -> Vec<RotaryDial<'static>> {
    KNOBS
        .iter()
        .take(count)
        .enumerate()
        .map(|(i, &(label, value, value_text, bipolar))| RotaryDial { label, value, value_text, focused: i == focused, dimmed: false, bipolar, pulse: 0.0 })
        .collect()
}

fn dial_inputs(count: usize, focused: usize) -> String {
    let list: Vec<String> = dials(count, focused)
        .iter()
        .map(|d| format!("{{\"label\":{},\"value\":{},\"value_text\":{},\"focused\":{},\"dimmed\":false,\"bipolar\":{},\"pulse\":0}}", super::text(d.label), d.value, super::text(d.value_text), d.focused, d.bipolar))
        .collect();
    format!("[{}]", list.join(","))
}

fn knob_rows(cases: &mut Cases) {
    for (name, count, focused, glided) in [("start", 8usize, 0usize, 0.0f32), ("gliding", 8, 3, 2.6), ("end", 8, 7, 7.0), ("all fit", 3, 1, 1.0)] {
        let inputs = format!("{{\"rect\":{{\"x\":4,\"y\":4,\"w\":620,\"h\":120}},\"dials\":{},\"glided\":{glided}}}", dial_inputs(count, focused));
        cases.add("pattern-knobs", name, (628, 128), 0, inputs, |fb| {
            PatternKnobs { dials: &dials(count, focused), glided }.render(fb, Rect::new(4, 4, 620, 120));
        });
    }
    let rect = Rect::new(0, 0, 624, 120);
    let columns = EnvelopeBlocks::columns(rect, 4);
    let falling: Vec<f32> = (0..columns).map(|i| 1.0 - i as f32 / columns as f32).collect();
    let pulse: Vec<f32> = (0..columns + 3).map(|i| if i % 9 < 4 { 1.0 } else { 0.05 }).collect();
    for (name, levels, focused) in [("falling", falling, 0usize), ("pulses", pulse, 3), ("silent", vec![0.0; columns], 1)] {
        let inputs = format!("{{\"rect\":{{\"x\":0,\"y\":0,\"w\":624,\"h\":120}},\"dials\":{},\"levels\":{levels:?}}}", dial_inputs(4, focused));
        cases.add("envelope-blocks", name, (624, 120), 0, inputs, |fb| {
            EnvelopeBlocks { dials: &dials(4, focused), levels: &levels }.render(fb, rect);
        });
    }
}

fn knob_parts(cases: &mut Cases) {
    // (name, radius, value, focused, dimmed, bipolar)
    for (name, radius, value, focused, dimmed, bipolar) in [
        ("rest", 31, 0.38f32, false, false, false),
        ("focused", 31, 0.38, true, false, false),
        ("dimmed", 31, 0.6, false, true, false),
        ("bipolar", 31, 0.2, false, false, true),
        ("bipolar middle", 31, 0.5, true, false, true),
        ("empty", 9, 0.0, false, false, false),
        ("full", 20, 1.0, true, false, false),
    ] {
        let inputs = format!(
            "{{\"x\":36,\"y\":36,\"radius\":{radius},\"value\":{value},\"focused\":{focused},\"dimmed\":{dimmed},\"bipolar\":{bipolar}}}"
        );
        cases.add("knob-face", name, (72, 72), 0, inputs, |fb| {
            KnobFace { value, focused, dimmed, bipolar }.render(fb, (36, 36), radius);
        });
    }
    for (name, radius, pulse) in [("high", 31, 1.0f32), ("low", 31, 0.3), ("small", 9, 0.8), ("off", 31, 0.0)] {
        let inputs = format!("{{\"x\":36,\"y\":36,\"radius\":{radius},\"pulse\":{pulse}}}");
        cases.add("flash-ring", name, (72, 72), 0, inputs, |fb| FlashRing { pulse }.render(fb, (36, 36), radius));
    }
}
