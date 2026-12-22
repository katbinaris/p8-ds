//! Reference cases for list rows, lists and the dialogs built from them.

use super::{text, texts, Cases};
use p8_core::PaletteIndex;
use deck_ui::widgets::*;
use deck_ui::Rect;

const AT: &str = "\"box\":{\"x\":40,\"y\":56,\"w\":560,\"h\":400},\"backdrop\":{\"x\":0,\"y\":46,\"w\":640,\"h\":434}";
const BOX: Rect = Rect { x: 40, y: 56, w: 560, h: 400 };
const BACKDROP: Rect = Rect { x: 0, y: 46, w: 640, h: 434 };
const HINTS: [(&str, &str); 3] = [("A", "LOAD"), ("D-PAD", "CHOOSE"), ("B", "CLOSE")];

fn pairs(hints: &[(&str, &str)]) -> String {
    let list: Vec<String> = hints.iter().map(|h| texts(&[h.0, h.1])).collect();
    format!("[{}]", list.join(","))
}

fn tagged(tag: Option<(usize, &str)>) -> String {
    tag.map_or("null".into(), |(i, t)| format!("[{i},{}]", text(t)))
}

fn number(n: Option<usize>) -> String {
    n.map_or("null".into(), |n| n.to_string())
}

fn rows_json(rows: &[&str], selected: usize, tag: Option<(usize, &str)>, muted: Option<usize>) -> String {
    format!("\"rows\":{},\"selected\":{selected},\"tag\":{},\"muted\":{}", texts(rows), tagged(tag), number(muted))
}

fn rect_json(w: i32, h: i32) -> String {
    format!("\"rect\":{{\"x\":0,\"y\":0,\"w\":{w},\"h\":{h}}}")
}

pub(super) fn add(cases: &mut Cases) {
    rows(cases);
    lists(cases);
    dialogs(cases);
    help(cases);
}

fn rows(cases: &mut Cases) {
    for (case, face, size, word, ink, at) in [
        ("picker", Some(6u8), LabelSize::Tall, "tall", 0u8, (8, 9)),
        ("no face", None, LabelSize::Tall, "tall", 5, (8, 9)),
        ("slot", Some(8), LabelSize::Scaled(2), "2", 5, (8, 11)),
        ("small", Some(5), LabelSize::Small, "small", 0, (4, 3)),
    ] {
        let size_json = if matches!(size, LabelSize::Scaled(_)) { word.to_string() } else { text(word) };
        let inputs = format!(
            "{{{},\"face\":{},\"text\":\"GRN1\",\"size\":{size_json},\"ink\":{ink},\"at\":[{},{}]}}",
            rect_json(160, 33),
            number(face.map(usize::from)),
            at.0,
            at.1
        );
        cases.add("list-row", case, (160, 34), 0, inputs, |fb| {
            let face = face.map(PaletteIndex::new);
            ListRow { face, text: "GRN1", size, ink: PaletteIndex::new(ink), at }.render(fb, Rect::new(0, 0, 160, 33));
        });
    }
    cases.add("track-bar", "thumb", (8, 64), 0, format!("{{{},\"track\":2,\"fill\":4,\"fraction\":0,\"span\":[10,20]}}", rect_json(3, 60)), |fb| {
        let (track, fill) = (PaletteIndex::new(2), PaletteIndex::new(4));
        TrackBar { track, fill, fraction: 0.0, span: Some((10, 20)) }.render(fb, Rect::new(0, 0, 3, 60));
    });
}

fn lists(cases: &mut Cases) {
    let themes = ["WARM GREY", "CREAM"];
    let inputs = format!("{{{},\"heading\":\"THEME\",{}}}", rect_json(300, 130), rows_json(&themes, 1, Some((0, "NOW")), None));
    cases.add("theme-settings", "themes", (300, 130), 0, inputs, |fb| {
        TitledList { heading: "THEME", rows: &themes, selected: 1, tag: Some((0, "NOW")), muted: None }
            .render(fb, Rect::new(0, 0, 300, 130));
    });

    let names = ["BD", "SD", "GRN1"];
    for (case, selected, fills) in [("file chosen", 0usize, [Some("A VERY LONG FILE NAME.WAV"), None, Some("kick.wav")]), ("built in chosen", 1, [None, None, Some("x")])] {
        let slots: Vec<(&str, Option<&str>)> = names.iter().copied().zip(fills).collect();
        let list: Vec<String> = slots.iter().map(|(n, f)| format!("[{},{}]", text(n), f.map_or("null".into(), text))).collect();
        let inputs = format!("{{{},\"slots\":[{}],\"selected\":{selected},\"empty\":\"BUILT-IN\"}}", rect_json(248, 120), list.join(","));
        cases.add("sample-slots", case, (248, 120), 0, inputs, |fb| {
            SlotList { slots: &slots, selected, empty: "BUILT-IN" }.render(fb, Rect::new(0, 0, 248, 120));
        });
    }

    let many: Vec<String> = (1..=12).map(|n| format!("SAMPLE NUMBER {n} WITH A VERY LONG FILE NAME.WAV")).collect();
    let empty = ["NO WAV FILES FOUND.", "PUT FILES IN THE FOLDER"];
    let long = "/HOME/ARK/ROMS/PORTS/R36DECK/SAMPLES/A/VERY/DEEP/FOLDER/OF/SOUNDS";
    for (case, count, selected, path) in [("scrolled", 12, 9usize, long), ("empty", 0, 0, "NONE")] {
        let files = &many[..count];
        let shown: Vec<&str> = files.iter().map(String::as_str).collect();
        let message = "A: LOAD   X: LISTEN   Y: BUILT-IN AND MORE TEXT";
        let inputs = format!(
            "{{{},\"title\":\"SAMPLES\",\"files\":{},\"selected\":{selected},\"empty\":{},\"message\":{},\"caption\":\"FOLDER\",\"path\":{}}}",
            rect_json(376, 300),
            texts(&shown),
            texts(&empty),
            text(message),
            text(path)
        );
        cases.add("sample-files", case, (376, 300), 0, inputs, |fb| {
            FileList { title: "SAMPLES", files, selected, empty: &empty, message, caption: "FOLDER", path }
                .render(fb, Rect::new(0, 0, 376, 300));
        });
    }
}

fn dialogs(cases: &mut Cases) {
    let names = ["DEFAULT", "BRASS", "ACID BASS", "BELL", "PAD", "PLUCK", "ORGAN"];
    for (part, case, note, note_ink, tag, selected, open) in [
        ("sound-picker", "open", "DEFAULT IS THE FACTORY SOUND", 11u8, Some((2usize, "NOW")), 2usize, 1.0f32),
        ("sound-picker", "opening", "DEFAULT IS THE FACTORY SOUND", 11, None, 0, 0.5),
        ("preset-picker", "armed", "PRESS A AGAIN TO REPLACE YOUR SONG", 6, Some((0, "LOADED")), 6, 1.0),
        ("preset-picker", "nearly open", "YOUR SONG IS BACKED UP FIRST", 11, None, 0, 0.8),
    ] {
        let inputs = format!(
            "{{{AT},\"title\":\"LOAD A PRESET\",\"open\":{open},{},\"note\":{},\"note_ink\":{note_ink},\"hints\":{},\"time\":0}}",
            rows_json(&names, selected, tag, None),
            text(note),
            pairs(&HINTS)
        );
        cases.add(part, case, (640, 480), 5, inputs, |fb| {
            let note_ink = PaletteIndex::new(note_ink);
            ListDialog { rect: BOX, backdrop: BACKDROP, title: "LOAD A PRESET", open, rows: &names, selected, tag, muted: None, note, note_ink, hints: &HINTS, time: 0.0 }
                .render(fb);
        });
    }
    let sounds = ["BD", "SD", "CH", "OH", "GRN1", "MONO", "POLY", "GRN2", "GRN3", "GRN4"];
    for (case, sound, open) in [("open", 0usize, 1.0f32), ("second row", 7, 1.0), ("opening", 0, 0.3)] {
        let inputs = format!(
            "{{{AT},\"title\":\"PICK A SAMPLE\",\"open\":{open},\"sounds\":{},\"sound\":{sound},{},\"hints\":{},\"time\":0}}",
            texts(&sounds),
            rows_json(&names, 3, Some((0, "LOADED")), Some(0)),
            pairs(&HINTS)
        );
        cases.add("sample-picker", case, (640, 480), 5, inputs, |fb| {
            SampleDialog { rect: BOX, backdrop: BACKDROP, title: "PICK A SAMPLE", open, sounds: &sounds, sound, rows: &names, selected: 3, tag: Some((0, "LOADED")), muted: Some(0), hints: &HINTS, time: 0.0 }
                .render(fb);
        });
    }
}

fn help(cases: &mut Cases) {
    let tabs = ["PATTERN", "EVERY SCREEN", "SETTINGS"];
    let lines = [("L1 / R1", "1 / 2", "PREVIOUS / NEXT SCREEN"), ("A", "Z", "STEP ON / OFF")];
    for (case, active, count, keys, open) in [("with keys", 0usize, 2, true, 1.0f32), ("device", 1, 2, false, 1.0), ("settings", 2, 0, true, 1.0), ("opening", 0, 2, true, 0.4)] {
        let lines = &lines[..count];
        let list: Vec<String> = lines.iter().map(|l| texts(&[l.0, l.1, l.2])).collect();
        let inputs = format!(
            "{{{AT},\"title\":\"HELP // CONTROLS\",\"open\":{open},\"tabs\":{},\"active\":{active},\"lines\":[{}],\"keys\":{keys},\"hints\":{}}}",
            texts(&tabs),
            list.join(","),
            pairs(&HINTS)
        );
        cases.add_group("help-popup", case, (640, 480), 5, inputs, |fb, slot| {
            let popup = HelpPopup { rect: BOX, backdrop: BACKDROP, title: "HELP // CONTROLS", open, tabs: &tabs, active, lines, keys, hints: &HINTS };
            slot.0.set(popup.render(fb));
        });
    }
}
