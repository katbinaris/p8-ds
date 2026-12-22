use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{hints, option};
use deck_ui::widgets::{DialogKind, ScreenDialogs};
use p8_core::PaletteIndex;

const SOUNDS: [&str; 10] = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "GRN3", "GRN4", "MONO", "POLY"];
const FILES: [&str; 6] = ["BUILT-IN", "kick_808.wav", "HAT-CLOSED-LONG-NAME-01.WAV", "pad.wav", "SAMPLE 05.WAV", "SAMPLE 06.WAV"];
const NAMES: [&str; 7] = ["DEFAULT", "BRASS", "ACID BASS", "BELL", "PAD", "PLUCK", "ORGAN"];
/// Names that follow on a taller screen, to fill its longer list.
const MORE: [&str; 12] = ["LEAD", "SUB", "STRINGS", "CHOIR", "MARIMBA", "DRONE", "STAB", "KEYS", "FLUTE", "SITAR", "VOX", "NOISE"];
const LIST_HINTS: [(&str, &str); 3] = [("A", "LOAD"), ("D-PAD", "CHOOSE"), ("B", "CLOSE")];
const SAMPLE_HINTS: [(&str, &str); 5] = [("A", "LOAD"), ("B", "LISTEN"), ("D-PAD", "FILE/SOUND"), ("L2/R2", "PAGE"), ("X", "CLOSE")];

pub(super) fn add(cases: &mut Cases) {
    // (case, kind, title, rows, selected, tag, muted, note, ink, hints, open)
    let list = |kind: &'static str, note: &'static str, ink: u8| match kind {
        "sound" => DialogKind::Sound { note, note_ink: PaletteIndex::new(ink) },
        _ => DialogKind::Preset { note, note_ink: PaletteIndex::new(ink) },
    };
    type Row = (&'static str, &'static str, &'static str, &'static [&'static str], usize, Option<(usize, &'static str)>, Option<usize>);
    let all: [Row; 5] = [
        ("sample picker", "sample", "PICK A SAMPLE", &FILES, 3, Some((1, "LOADED")), Some(0)),
        ("sample picker second row", "sample", "PICK A SAMPLE", &FILES, 0, None, Some(0)),
        ("sound picker", "sound", "POLY SOUNDS", &NAMES, 2, Some((2, "NOW")), None),
        ("preset picker", "preset", "LOAD A PRESET", &NAMES, 0, Some((0, "LOADED")), None),
        ("preset picker armed", "preset", "LOAD A PRESET", &NAMES, 6, None, None),
    ];
    for (case, kind, title, rows, selected, tag, muted) in all {
        for (size, suffix) in SIZES {
            let mut rows = rows.to_vec();
            if !suffix.is_empty() {
                rows.extend(MORE);
            }
            let sample = kind == "sample";
            let sound = if case.ends_with("second row") { 7 } else { 4 };
            let (note, ink) = match case {
                "sound picker" => ("DEFAULT IS THE FACTORY SOUND", 11),
                "preset picker armed" => ("PRESS A AGAIN TO REPLACE YOUR SONG", 6),
                _ => ("YOUR SONG IS BACKED UP FIRST", 11),
            };
            let hint_list: &[(&str, &str)] = if sample { &SAMPLE_HINTS } else { &LIST_HINTS };
            let tag_json = tag.map_or("null".into(), |(i, t)| format!("[{i},{}]", text(t)));
            let inputs = format!(
                "{{\"kind\":{{\"type\":{},\"sounds\":{},\"sound\":{sound},\"note\":{},\"note_ink\":{ink}}},\"title\":{},\"open\":1,\"rows\":{},\"selected\":{selected},\"tag\":{tag_json},\"muted\":{},\"hints\":{},\"time\":0}}",
                text(kind),
                texts(&SOUNDS),
                text(note),
                text(title),
                texts(&rows),
                option(muted),
                hints(hint_list)
            );
            let screen = ScreenDialogs {
                kind: if sample { DialogKind::Sample { sounds: &SOUNDS, sound } } else { list(kind, note, ink) },
                title,
                open: 1.0,
                rows: &rows,
                selected,
                tag,
                muted,
                hints: hint_list,
                time: 0.0,
            };
            cases.add_screen("screen-dialogs", &format!("{case}{suffix}"), size, 5, inputs, |fb, rect| screen.render(fb, rect));
        }
    }
}
