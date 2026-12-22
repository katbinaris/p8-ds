use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{dial, dials, header, hints, list, option};
use deck_ui::Rect;
use deck_ui::widgets::{EnvelopeBlocks, NoteStrip, RollNote, ScreenPattern, StepMark, StepMatrix};

const TRACKS: [&str; 10] = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "MONO", "POLY", "GRN3", "GRN4"];
const HINTS: [(&str, &str); 6] = [("A", "STEP"), ("A+PAD", "NOTE"), ("X", "KNOB"), ("R-STICK", "TURN"), ("B", "PAT"), ("START", "PLAY")];

pub(super) fn add(cases: &mut Cases) {
    let active: Vec<bool> = (0..160).map(|i| (i < 16 && i % 4 == 0) || i == 20 || i == 28 || (32..48).step_by(2).any(|c| c == i)).collect();
    let lengths: Vec<u8> = (0..160).map(|i| if i == 20 { 3 } else { 1 }).collect();
    let marks = [
        StepMark { row: 0, col: 4, name: "", velocity: 60, chance: 100 },
        StepMark { row: 1, col: 4, name: "D#2", velocity: 100, chance: 50 },
    ];
    let notes = [(0u8, 0i8, 4u8), (4, 7, 2), (8, 3, 4), (12, 12, 4)]
        .map(|(step, pitch, length)| RollNote { step, tick: 0, length, pitch, velocity: 100 });
    let strips = [NoteStrip { row: 6, focused: false, notes: &notes }];
    let track = [
        dial("LEVEL", 0.8, "80%", true),
        dial("PAN", 0.5, "C", false),
        dial("TUNE", 0.5, "0", false),
        dial("TONE", 0.5, "0", false),
        dial("DECAY", 0.3, "30%", false),
        dial("SEND", 0.0, "0%", false),
    ];
    let shape = [dial("ATTACK", 0.1, "5MS", true), dial("DECAY", 0.4, "300MS", false), dial("SUSTAIN", 0.5, "50%", false), dial("RELEASE", 0.3, "200MS", false)];
    let tabs = ["TRACK // BD", "ENVELOPE", "STEP 01", "SONG KEY"];
    for ((w, h), suffix) in SIZES {
        let columns = EnvelopeBlocks::columns(ScreenPattern::knobs_rect(Rect::new(0, 0, w, h), TRACKS.len()), shape.len());
        let levels: Vec<f32> = (0..columns)
            .map(|c| c as f32 / columns as f32)
            .map(|t| if t < 0.1 { t * 10.0 } else if t < 0.7 { (1.0 - (t - 0.1) * 2.0).max(0.5) } else { 0.5 * (1.0 - (t - 0.7) / 0.3) })
            .collect();
        for (name, tab, envelope) in [("track knobs", 0usize, None), ("envelope", 1, Some(levels.as_slice()))] {
            let knobs: &[_] = if envelope.is_some() { &shape } else { &track };
            let (top, top_inputs) = header(0, &["BD", "STEP 01", "LEVEL"]);
            let inputs = format!(
                "{{\"header\":{top_inputs},\"grid\":{{\"row_labels\":{},\"rows\":10,\"cols\":16,\"active_cells\":{active:?},\"playhead_col\":8,\"cursor\":[0,4],\"lengths\":{lengths:?},\"muted_rows\":2,\"cursor_at\":[0,4],\"pulse\":0}},\"marks\":{},\"strips\":{},\"note_playhead\":{},\"tabs\":{},\"tab\":{tab},\"dials\":{},\"glided\":0,\"envelope\":{},\"hints\":{},\"time\":0}}",
                texts(&TRACKS),
                list(marks.iter().map(|m| format!("{{\"row\":{},\"col\":{},\"name\":{},\"velocity\":{},\"chance\":{}}}", m.row, m.col, text(m.name), m.velocity, m.chance))),
                list(strips.iter().map(|s| format!("{{\"row\":{},\"focused\":{},\"notes\":{}}}", s.row, s.focused, roll_notes(s.notes)))),
                option(Some(8)),
                texts(&tabs),
                dials(knobs),
                envelope.map_or("null".to_string(), |e| format!("{e:?}")),
                hints(&HINTS),
            );
            let screen = ScreenPattern {
                header: Some(top),
                grid: StepMatrix {
                    row_labels: &TRACKS,
                    rows: 10,
                    cols: 16,
                    active_cells: &active,
                    playhead_col: 8,
                    cursor: (0, 4),
                    lengths: &lengths,
                    muted_rows: 2,
                    cursor_at: Some((0.0, 4.0)),
                    pulse: 0.0,
                },
                marks: &marks,
                strips: &strips,
                note_playhead: Some(8),
                tabs: &tabs,
                tab,
                dials: knobs,
                glided: 0.0,
                envelope,
                hints: &HINTS,
                time: 0.0,
            };
            cases.add_screen("screen-pattern", &format!("{name}{suffix}"), (w, h), 0, inputs, |fb, rect| screen.render(fb, rect));
        }
    }
}

fn roll_notes(notes: &[RollNote]) -> String {
    list(notes.iter().map(|n| {
        format!("{{\"step\":{},\"tick\":{},\"length\":{},\"pitch\":{},\"velocity\":{}}}", n.step, n.tick, n.length, n.pitch, n.velocity)
    }))
}
