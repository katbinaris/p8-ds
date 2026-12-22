use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{header, hints, list};
use deck_ui::widgets::{FileList, ScreenSamples, SlotList};

const SOUNDS: [&str; 10] = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "GRN3", "GRN4", "MONO", "POLY"];
const HINTS: [(&str, &str); 6] =
    [("D-PAD", "CHOOSE"), ("A", "LOAD"), ("B", "LISTEN"), ("L2/R2", "PAGE"), ("Y", "BUILT-IN"), ("L1/R1", "VIEW")];
const EMPTY: [&str; 3] = ["NO WAV FILES FOUND.", "PUT FILES IN THE FOLDER", "BELOW, THEN COME BACK."];

pub(super) fn add(cases: &mut Cases) {
    let assigned: [Option<&str>; 10] = [Some("kick_808.wav"), None, Some("HAT-CLOSED-LONG-NAME-01.WAV"), None, None, Some("pad.wav"), None, None, None, None];
    let slots: Vec<(&str, Option<&str>)> = SOUNDS.iter().copied().zip(assigned).collect();
    let many: Vec<String> = (1..=14).map(|n| format!("SAMPLE {n:02}.WAV")).collect();
    // Enough to fill the list of a 720 x 720 screen.
    let more: Vec<String> = (1..=30).map(|n| format!("SAMPLE {n:02}.WAV")).collect();
    let folder = "/HOME/ARK/ROMS/PORTS/R36DECK/SAMPLES";
    for (size, suffix) in SIZES {
        // The file in hand in the scrolled case, past the end of the first screenful.
        let (files_of_size, scrolled) = if suffix.is_empty() { (&many, 12) } else { (&more, 25) };
        let loaded = format!("LOADED SAMPLE {:02}.WAV", scrolled + 1);
        for (name, selected, files, file, message, path) in [
            ("listing", 0usize, &files_of_size[..], 3usize, "A: LOAD   B: LISTEN   Y: BUILT-IN", folder),
            ("scrolled", 5, &files_of_size[..], scrolled, &loaded, folder),
            ("no files", 9, &[][..], 0, "A: LOAD   B: LISTEN   Y: BUILT-IN", "NONE"),
        ] {
            let slots_json = list(slots.iter().map(|(n, f)| format!("[{},{}]", text(n), f.map_or("null".into(), text))));
            let files_json = texts(&files.iter().map(String::as_str).collect::<Vec<_>>());
            let (top, top_inputs) = header(9, &["SAMPLES"]);
            let inputs = format!(
                "{{\"header\":{top_inputs},\"slots\":{{\"slots\":{slots_json},\"selected\":{selected},\"empty\":\"BUILT-IN\"}},\"files\":{{\"title\":\"SAMPLES\",\"files\":{files_json},\"selected\":{file},\"empty\":{},\"message\":{},\"caption\":\"FOLDER\",\"path\":{}}},\"hints\":{},\"time\":0}}",
                texts(&EMPTY),
                text(message),
                text(path),
                hints(&HINTS)
            );
            let screen = ScreenSamples {
                header: Some(top),
                slots: SlotList { slots: &slots, selected, empty: "BUILT-IN" },
                files: FileList { title: "SAMPLES", files, selected: file, empty: &EMPTY, message, caption: "FOLDER", path },
                hints: &HINTS,
                time: 0.0,
            };
            cases.add_screen("screen-samples", &format!("{name}{suffix}"), size, 0, inputs, |fb, rect| screen.render(fb, rect));
        }
    }
}
