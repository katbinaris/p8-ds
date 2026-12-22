//! Reference cases for the note widgets: the piano roll, the note lines, and their atoms.

use super::Cases;
use p8_core::PaletteIndex;
use deck_ui::widgets::{
    Align, Frame, Label, LabelSize, NoteDash, NoteRows, NoteStrip, NudgeMark, PianoKey, PianoRoll, PitchCell, RaisedKey,
    RollNote, StepDot, StepMark, StepMarks, SynthNotes, SynthRollLine, SynthStep, TrackBar, ValueBar,
};
use deck_ui::draw::RADIUS;
use deck_ui::tokens::{BOX_RADIUS, RING_W};
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    labels(cases);
    keys_and_cells(cases);
    marks(cases);
    rolls(cases);
    rows(cases);
    lines(cases);
}

fn rect_json(r: Rect) -> String {
    format!("{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}}", r.x, r.y, r.w, r.h)
}

fn note(n: &RollNote) -> String {
    format!(
        "{{\"step\":{},\"tick\":{},\"length\":{},\"pitch\":{},\"velocity\":{}}}",
        n.step, n.tick, n.length, n.pitch, n.velocity
    )
}

fn list<T>(items: &[T], write: impl Fn(&T) -> String) -> String {
    format!("[{}]", items.iter().map(write).collect::<Vec<_>>().join(","))
}

fn number(n: Option<usize>) -> String {
    n.map_or("null".into(), |n| n.to_string())
}

fn n(step: u8, tick: u8, length: u8, pitch: i8, velocity: u8) -> RollNote {
    RollNote { step, tick, length, pitch, velocity }
}

fn labels(cases: &mut Cases) {
    let sizes = [("small", "'small'", LabelSize::Small), ("tall", "'tall'", LabelSize::Tall), ("scaled", "3", LabelSize::Scaled(3))];
    let aligns = [("left", Align::Left), ("centre", Align::Centre), ("right", Align::Right)];
    for (size_name, size_json, size) in sizes {
        for (align_name, align) in aligns {
            // A box the text fits, and one it overflows on every side.
            for (fit, r) in [("fits", Rect::new(6, 4, 101, 30)), ("overflows", Rect::new(40, 14, 11, 4))] {
                let inputs = format!(
                    "{{\"rect\":{},\"text\":\"C#2\",\"size\":{},\"align\":\"{align_name}\",\"color\":6}}",
                    rect_json(r),
                    size_json.replace('\'', "\"")
                );
                cases.add("label", &format!("{size_name} {align_name} {fit}"), (120, 40), 0, inputs, |fb| {
                    Label { text: "C#2", size, align, color: PaletteIndex::new(6) }.render(fb, r);
                });
            }
        }
    }
}

fn keys_and_cells(cases: &mut Cases) {
    let r = Rect::new(2, 2, 36, 18);
    for (name, note, here) in [("white", "D2", false), ("black", "D#2", false), ("c", "C2", false), ("black c", "C#2", false), ("cursor", "F#1", true)] {
        let inputs = format!("{{\"rect\":{},\"name\":\"{note}\",\"here\":{here}}}", rect_json(r));
        cases.add("piano-key", name, (40, 22), 0, inputs, |fb| PianoKey { name: note, here }.render(fb, r));
    }
    let r = Rect::new(2, 2, 33, 18);
    for div in [1, 2, 4] {
        for (name, playing, dark, alternate) in
            [("plain", false, false, false), ("other group", false, false, true), ("black", false, true, true), ("playing", true, false, false), ("black playing", true, true, false)]
        {
            let inputs = format!("{{\"rect\":{},\"div\":{div},\"playing\":{playing},\"dark\":{dark},\"alternate\":{alternate}}}", rect_json(r));
            cases.add("pitch-cell", &format!("{name} in {div}"), (37, 22), 0, inputs, |fb| {
                PitchCell { div, playing, dark, alternate }.render(fb, r);
            });
        }
    }
    for (name, face, edge, lip, w) in [("note", 5, 4, 4, 32), ("held", 6, 7, 4, 68), ("synth", 5, 4, 2, 24), ("sounding", 15, 4, 2, 24), ("narrow", 5, 4, 4, 6)] {
        let r = Rect::new(2, 2, w, 18);
        let inputs = format!("{{\"rect\":{},\"face\":{face},\"edge\":{edge},\"lip\":{lip}}}", rect_json(r));
        cases.add("raised-key", name, (w + 4, 22), 0, inputs, |fb| {
            RaisedKey { face: PaletteIndex::new(face), edge: PaletteIndex::new(edge), lip }.render(fb, r);
        });
    }
}

fn marks(cases: &mut Cases) {
    for offset in [2, 33] {
        let r = Rect::new(2, 6, 32, 18);
        let inputs = format!("{{\"rect\":{},\"offset\":{offset}}}", rect_json(r));
        cases.add("nudge-mark", &format!("offset {offset}"), (40, 30), 0, inputs, |fb| NudgeMark { offset }.render(fb, r));
    }
    for value in [0, 10, 55, 100] {
        let r = Rect::new(2, 2, 5, 42);
        let inputs = format!("{{\"rect\":{},\"value\":{value},\"color\":11,\"blocks\":null}}", rect_json(r));
        cases.add("value-bar", &format!("value {value}"), (9, 46), 0, inputs, |fb| {
            ValueBar { value, color: PaletteIndex::new(11), blocks: None }.render(fb, r);
        });
    }
    for (name, focused, soft, h) in [("focused=false", false, false, 3), ("focused=true", true, false, 3), ("round", false, true, 14), ("round lit", true, true, 14)] {
        let r = Rect::new(2, 2, 20, h);
        let inputs = format!("{{\"rect\":{},\"focused\":{focused},\"soft\":{soft}}}", rect_json(r));
        cases.add("note-dash", name, (24, h + 4), 0, inputs, |fb| NoteDash { focused, soft }.render(fb, r));
    }
    let r = Rect::new(2, 2, 4, 4);
    let inputs = format!("{{\"rect\":{},\"color\":7}}", rect_json(r));
    cases.add("step-dot", "chance", (8, 8), 0, inputs, |fb| StepDot { color: PaletteIndex::new(7) }.render(fb, r));
    frames(cases);
}

fn frames(cases: &mut Cases) {
    let colour = |c: Option<u8>| c.map_or("null".to_string(), |c| c.to_string());
    // (name, ground, ring, radius, ring width, shadow, size)
    type Box = (&'static str, Option<u8>, Option<u8>, i32, i32, Option<u8>, (i32, i32));
    let all: [Box; 6] = [
        ("rest", Some(1), Some(3), RADIUS, 1, None, (60, 23)),
        ("focused", Some(1), Some(6), RADIUS, 1, None, (60, 23)),
        ("ground only", Some(5), None, RADIUS, 1, None, (60, 18)),
        ("wide ring only", None, Some(4), RADIUS + 2, RING_W, None, (60, 30)),
        ("shadowed", Some(1), Some(4), BOX_RADIUS, RING_W, Some(0), (60, 40)),
        ("too small for corners", Some(1), Some(6), RADIUS, 1, None, (2, 20)),
    ];
    for (name, ground, ring, radius, ring_w, shadow, (w, h)) in all {
        let r = Rect::new(2, 2, w, h);
        let inputs = format!(
            "{{\"rect\":{},\"ground\":{},\"ring\":{},\"radius\":{radius},\"ring_w\":{ring_w},\"shadow\":{}}}",
            rect_json(r), colour(ground), colour(ring), colour(shadow)
        );
        let paint = |c: Option<u8>| c.map(PaletteIndex::new);
        // The first two keep their own canvas, to compare with earlier reference pictures.
        let (canvas, under) = if matches!(name, "rest" | "focused") { ((64, 27), 0) } else { ((72, 52), 5) };
        cases.add("frame", name, canvas, under, inputs, |fb| {
            Frame { ground: paint(ground), ring: paint(ring), radius, ring_w, shadow: paint(shadow) }.render(fb, r);
        });
    }
    for fraction in [0.0f32, 0.4, 1.0, 1.5] {
        let r = Rect::new(2, 2, 60, 6);
        let inputs = format!("{{\"rect\":{},\"track\":2,\"fill\":6,\"fraction\":{fraction},\"span\":null}}", rect_json(r));
        cases.add("track-bar", &format!("at {fraction}"), (64, 10), 0, inputs, |fb| {
            TrackBar { track: PaletteIndex::new(2), fill: PaletteIndex::new(6), fraction, span: None }.render(fb, r);
        });
    }
}

fn rolls(cases: &mut Cases) {
    let names = ["C#2", "C2", "B1", "A#1", "A1", "G#1", "G1", "F#1", "F1", "E1", "D#1", "D1", "C#1", "C1"];
    let notes = [
        n(0, 0, 2, 0, 100),
        n(0, 0, 1, 4, 55),
        n(0, 7, 1, 7, 10),
        n(0, 0, 1, 2, 80),
        n(0, 0, 1, 5, 90),
        n(4, 5, 3, 3, 70),
        n(15, 15, 16, 13, 100),
        n(8, 0, 16, 1, 40),
        n(9, 0, 1, 30, 100),
        n(10, 0, 1, -30, 100),
    ];
    // (name, cursor step, cursor pitch, note under it, grid, playhead)
    let all: [(&str, usize, i32, Option<usize>, i32, Option<usize>); 6] = [
        ("empty cursor", 2, 6, None, 1, None),
        ("on a note, playing", 0, 0, Some(0), 1, Some(0)),
        ("nudged note, 1/32", 4, 3, Some(5), 2, Some(6)),
        ("later in a nudged note, 1/64", 5, 3, Some(5), 4, Some(1)),
        ("past the end", 15, 13, Some(6), 4, Some(15)),
        ("black key cursor", 15, 1, Some(7), 1, Some(1)),
    ];
    for (name, step, pitch, under, grid, playhead) in all {
        let under = under.map(|i| notes[i]);
        let body = Rect::new(0, 0, 614, 356);
        let inputs = format!(
            "{{\"velocity_label\":\"VEL\",\"rect\":{},\"names\":{names:?},\"top\":13,\"step\":{step},\"pitch\":{pitch},\"notes\":{},\"under\":{},\"grid\":{grid},\"playhead\":{}}}",
            rect_json(body),
            list(&notes, note),
            under.as_ref().map_or("null".into(), note),
            number(playhead)
        );
        cases.add("piano-roll", name, (614, 356), 0, inputs, |fb| {
            PianoRoll { velocity_label: "VEL", names: &names, top: 13, step, pitch, notes: &notes, under, grid, playhead }.render(fb, body);
        });
    }
}

fn rows(cases: &mut Cases) {
    let wide = [n(0, 0, 2, -12, 100), n(4, 0, 4, 12, 100), n(15, 0, 8, 0, 100)];
    let close = [n(2, 0, 1, 3, 100), n(3, 0, 16, 5, 100)];
    let strips = [
        NoteStrip { row: 0, focused: true, notes: &wide },
        NoteStrip { row: 2, focused: false, notes: &close },
        NoteStrip { row: 3, focused: false, notes: &[] },
    ];
    let grid = Rect::new(0, 0, 624, 100);
    for (name, playhead) in [("stopped", None), ("playing", Some(6))] {
        let written = list(&strips, |s| {
            format!("{{\"row\":{},\"focused\":{},\"notes\":{}}}", s.row, s.focused, list(s.notes, note))
        });
        let inputs = format!(
            "{{\"rect\":{},\"strips\":{written},\"rows\":4,\"cols\":16,\"playhead\":{}}}",
            rect_json(grid),
            number(playhead)
        );
        cases.add("note-rows", name, (624, 100), 0, inputs, |fb| {
            NoteRows { strips: &strips, rows: 4, cols: 16, playhead }.render(fb, grid);
        });
    }
    let mark = |row, col, name, velocity, chance| StepMark { row, col, name, velocity, chance };
    let marks = [
        mark(0, 0, "C#2", 100, 100),
        mark(0, 1, "", 10, 100),
        mark(1, 2, "", 100, 0),
        mark(2, 15, "A-1", 99, 99),
        mark(3, 7, "G", 50, 100),
    ];
    let written = list(&marks, |m| {
        format!("{{\"row\":{},\"col\":{},\"name\":\"{}\",\"velocity\":{},\"chance\":{}}}", m.row, m.col, m.name, m.velocity, m.chance)
    });
    let inputs = format!("{{\"rect\":{},\"marks\":{written},\"rows\":4,\"cols\":16}}", rect_json(grid));
    // Lit steps are light under the marks: their ink is black.
    cases.add("step-marks", "every mark", (624, 100), 5, inputs, |fb| {
        StepMarks { marks: &marks, rows: 4, cols: 16 }.render(fb, grid);
    });
}

fn lines(cases: &mut Cases) {
    let area = Rect::new(0, 0, 424, 120);
    let names = ["C", "D#", "F", "G"];
    for (name, cursor, playhead, spread) in [("stopped", 0, None, 1), ("playing", 1, Some(1), 2), ("playing a rest", 5, Some(2), -1)] {
        let steps: Vec<SynthStep> = (0..16)
            .map(|i| SynthStep { on: i % 3 != 2, pitch: (spread * ((i as i32 * 5) % 17 - 4)) as i8, name: names[i % 4] })
            .collect();
        let written = list(&steps, |s| format!("{{\"on\":{},\"pitch\":{},\"name\":\"{}\"}}", s.on, s.pitch, s.name));
        let inputs = format!(
            "{{\"rect\":{},\"steps\":{written},\"cursor\":{cursor},\"playhead\":{}}}",
            rect_json(area),
            number(playhead)
        );
        cases.add("synth-notes", name, (424, 122), 0, inputs, |fb| {
            SynthNotes { steps: &steps, cursor, playhead }.render(fb, area);
        });
    }
    let wide = [n(0, 0, 2, -12, 100), n(4, 0, 4, 19, 100), n(14, 0, 8, 0, 100)];
    let close = [n(2, 0, 1, 3, 100), n(3, 0, 16, 5, 100)];
    for (name, notes, playhead) in [("empty", &[][..], None), ("wide", &wide[..], Some(5)), ("close", &close[..], Some(0))] {
        let inputs = format!("{{\"rect\":{},\"notes\":{},\"playhead\":{}}}", rect_json(area), list(notes, note), number(playhead));
        cases.add("synth-roll-line", name, (424, 122), 0, inputs, |fb| {
            SynthRollLine { notes, playhead }.render(fb, area);
        });
    }
}
