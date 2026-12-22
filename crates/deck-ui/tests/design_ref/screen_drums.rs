use super::super::sized::SIZES;
use super::super::{text, Cases};
use super::{dials, header, hints};
use deck_ui::widgets::{DrumIcon, DrumKind, RotaryDial, ScreenDrums};

const DRUMS: [(&str, DrumKind, &str); 8] = [
    ("BD", DrumKind::Kick, "kick"),
    ("SD", DrumKind::Snare, "snare"),
    ("CLAP", DrumKind::Clap, "clap"),
    ("RIM", DrumKind::Rim, "rim"),
    ("CH", DrumKind::ClosedHat, "closedhat"),
    ("OH", DrumKind::OpenHat, "openhat"),
    ("TOM", DrumKind::Tom, "tom"),
    ("COW", DrumKind::Cowbell, "cowbell"),
];
const HINTS: [(&str, &str); 6] =
    [("D-PAD", "DRUM / KNOB"), ("R-STICK", "TURN"), ("A", "HIT"), ("B", "TRACK"), ("Y", "BOUNCE"), ("SEL+R2", "LIVE")];
const LIVE_HINTS: [(&str, &str); 4] = [("D-PAD", "PADS"), ("ABXY", "PADS"), ("SEL+R2", "LEAVE LIVE"), ("START", "PLAY")];

fn knob<'a>(label: &'a str, value: f32, value_text: &'a str, focused: bool, bipolar: bool) -> RotaryDial<'a> {
    RotaryDial { label, value, value_text, focused, dimmed: false, bipolar, pulse: 0.0 }
}

pub(super) fn add(cases: &mut Cases) {
    let drums: Vec<(&str, DrumKind)> = DRUMS.iter().map(|d| (d.0, d.1)).collect();
    let said: Vec<String> = DRUMS.iter().map(|d| format!("{{\"name\":{},\"kind\":\"{}\"}}", text(d.0), d.2)).collect();
    let six = [
        knob("TUNE", 0.5, "+0", true, true), knob("DECAY", 0.7, "70%", false, false), knob("SNAP", 0.2, "20%", false, false),
        knob("TONE", 0.9, "90%", false, false), knob("WARMTH", 0.5, "50%", false, false), knob("LEVEL", 0.8, "80%", false, false),
    ];
    let moved = [
        knob("TUNE", 0.2, "-3", false, true), knob("DECAY", 0.4, "40%", false, false), knob("SNAP", 0.9, "90%", true, false),
        knob("TONE", 0.1, "10%", false, false), knob("WARMTH", 0.7, "70%", false, false), knob("LEVEL", 1.0, "100%", false, false),
    ];
    // (name, header, chosen, live pads, picture, title, note, knobs, hints)
    type Screen<'a> = (&'a str, bool, usize, bool, DrumIcon, &'a str, &'a str, &'a [RotaryDial<'a>], &'a [(&'a str, &'a str)]);
    let all: [Screen; 4] = [
        ("first drum", true, 0, false, DrumIcon { kind: DrumKind::Kick, tune: 0.5, decay: 0.7, extra: 0.2, tone: 0.9, warmth: 0.5, hit: 0.0 },
            "BD", "TRACK 1 // PAT A", &six, &HINTS),
        ("live pads", true, 5, true, DrumIcon { kind: DrumKind::OpenHat, tune: 0.2, decay: 0.4, extra: 0.9, tone: 0.1, warmth: 0.7, hit: 1.0 },
            "OH", "LIVE PADS", &moved, &LIVE_HINTS),
        ("message", true, 2, false, DrumIcon { kind: DrumKind::Clap, tune: 0.5, decay: 0.7, extra: 0.2, tone: 0.9, warmth: 0.5, hit: 0.5 },
            "CLAP", "SAMPLE LOADED", &six, &HINTS),
        ("no header", false, 7, false, DrumIcon { kind: DrumKind::Cowbell, tune: 0.2, decay: 0.4, extra: 0.9, tone: 0.1, warmth: 0.7, hit: 0.1 },
            "COW", "TRACK 8 // PAT B", &moved, &HINTS),
    ];
    for (name, with_header, chosen, live_keys, picture, title, note, shown, shown_hints) in all {
        let (top, top_inputs) = header(2, &["DRUMS"]);
        let kind = DRUMS.iter().find(|d| d.1 == picture.kind).map_or("kick", |d| d.2);
        let inputs = format!(
            "{{\"header\":{},\"drums\":[{}],\"chosen\":{chosen},\"live_keys\":{live_keys},\"title\":{},\"picture\":{{\"kind\":\"{kind}\",\"tune\":{:?},\"decay\":{:?},\"extra\":{:?},\"tone\":{:?},\"warmth\":{:?},\"hit\":{:?}}},\"note\":{},\"knobs\":{},\"hints\":{},\"time\":0}}",
            if with_header { top_inputs } else { "null".to_string() },
            said.join(","), text(title), picture.tune, picture.decay, picture.extra, picture.tone, picture.warmth, picture.hit,
            text(note), dials(shown), hints(shown_hints)
        );
        let screen = ScreenDrums {
            header: with_header.then_some(top), drums: &drums, chosen, live_keys, title, picture, note, knobs: shown, hints: shown_hints, time: 0.0,
        };
        for (size, suffix) in SIZES {
            cases.add_screen("screen-drums", &format!("{name}{suffix}"), size, 0, inputs.clone(), |fb, rect| screen.render(fb, rect));
        }
    }
}
