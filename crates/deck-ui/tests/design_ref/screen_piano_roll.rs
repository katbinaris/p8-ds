use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{header, hints, list};
use deck_ui::widgets::{PianoRoll, RollNote, ScreenPianoRoll};

const NAMES: [&str; 14] = ["D3", "C#3", "C3", "B2", "A#2", "A2", "G#2", "G2", "F#2", "F2", "E2", "D#2", "D2", "C#2"];
/// The rows a 720 x 720 screen adds under them.
const LOWER: [&str; 11] = ["C2", "B1", "A#1", "A1", "G#1", "G1", "F#1", "F1", "E1", "D#1", "D1"];
const HINTS: [(&str, &str); 5] = [("A", "NOTE"), ("A+KNOB", "NUDGE"), ("SEL+L/R", "GRID"), ("B", "DELETE"), ("SEL+L1", "BACK")];

fn note(n: &RollNote) -> String {
    format!("{{\"step\":{},\"tick\":{},\"length\":{},\"pitch\":{},\"velocity\":{}}}", n.step, n.tick, n.length, n.pitch, n.velocity)
}

pub(super) fn add(cases: &mut Cases) {
    let notes = [(0u8, 0u8, 2u8, 0i8, 100u8), (4, 0, 4, 3, 70), (4, 0, 2, 7, 90), (10, 4, 3, 5, 100)]
        .map(|(step, tick, length, pitch, velocity)| RollNote { step, tick, length, pitch, velocity });
    // The taller screen has notes in its lower rows too.
    let low = [(2u8, 0u8, 2u8, -3i8, 80u8), (8, 0, 4, -8, 60), (12, 0, 3, -5, 90)]
        .map(|(step, tick, length, pitch, velocity)| RollNote { step, tick, length, pitch, velocity });
    let tall_names: Vec<&str> = NAMES.iter().chain(&LOWER).copied().collect();
    let tall_notes: Vec<RollNote> = notes.iter().chain(&low).copied().collect();
    let title = "PIANO ROLL  //  MONO  //  PAT A";
    let figures = [("NOTE", "F2"), ("LEN", "3/16"), ("VEL", "100%"), ("NUDGE", "+4/16"), ("GRID", "1/32")];
    for (size, suffix) in SIZES {
        let (names, notes): (&[&str], &[RollNote]) = if suffix.is_empty() { (&NAMES, &notes) } else { (&tall_names, &tall_notes) };
        for (name, step, pitch, under, playhead) in [("on a nudged note", 10usize, 5, Some(notes[3]), None), ("empty step, playing", 7, 2, None, Some(12usize))] {
            let (top, top_inputs) = header(0, &["MONO", "STEP 11", "NOTE"]);
            let inputs = format!(
                "{{\"header\":{top_inputs},\"title\":{},\"roll\":{{\"names\":{},\"top\":14,\"step\":{step},\"pitch\":{pitch},\"notes\":{},\"under\":{},\"grid\":2,\"playhead\":{},\"velocity_label\":\"VEL\"}},\"figures\":{},\"hints\":{},\"time\":0}}",
                text(title),
                texts(names),
                list(notes.iter().map(note)),
                under.as_ref().map_or("null".to_string(), note),
                super::option(playhead),
                hints(&figures),
                hints(&HINTS),
            );
            let screen = ScreenPianoRoll {
                header: Some(top),
                title,
                roll: PianoRoll { names, top: 14, step, pitch, notes, under, grid: 2, playhead, velocity_label: "VEL" },
                figures: &figures,
                hints: &HINTS,
                time: 0.0,
            };
            cases.add_screen("screen-piano-roll", &format!("{name}{suffix}"), size, 0, inputs, |fb, rect| screen.render(fb, rect));
        }
    }
}
