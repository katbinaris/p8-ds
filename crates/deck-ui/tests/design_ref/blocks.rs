//! Reference cases for the blocks the app's screens are filled with.

use super::{text, texts, Cases};
use p8_core::PaletteIndex;
use deck_ui::widgets::{
    ArpPage, BarNote, Chip, ControllerOverlay, DrumIcon, DrumKind, DrumKnobs, DrumRow, GrainDeck, HeaderContent, HeldNote,
    KeySwitch, PadLegend, Popover, RotaryDial, SongKnobs, SurfaceStrip, NAV_H,
};
use deck_ui::Rect;

const KINDS: [(&str, DrumKind, &str); 8] = [
    ("BD", DrumKind::Kick, "kick"),
    ("SD", DrumKind::Snare, "snare"),
    ("CLAP", DrumKind::Clap, "clap"),
    ("RIM", DrumKind::Rim, "rim"),
    ("CH", DrumKind::ClosedHat, "closedhat"),
    ("OH", DrumKind::OpenHat, "openhat"),
    ("TOM", DrumKind::Tom, "tom"),
    ("COW", DrumKind::Cowbell, "cowbell"),
];

pub(super) fn add(cases: &mut Cases) {
    drums(cases);
    knob_blocks(cases);
    arp(cases);
    grain(cases);
    overlay(cases);
    header(cases);
}

fn drums(cases: &mut Cases) {
    for (_, kind, name) in KINDS {
        let inputs = format!("{{\"kind\":\"{name}\"}}");
        cases.add("drum-miniatures", name, (72, 66), 0, inputs, |fb| DrumIcon::render_mini(kind, fb, Rect::new(0, 0, 72, 66)));
    }
    let drums = KINDS.map(|k| (k.0, k.1));
    let said: Vec<String> = KINDS.iter().map(|k| format!("{{\"name\":{},\"kind\":\"{}\"}}", text(k.0), k.2)).collect();
    for (name, chosen, live_keys) in [("first chosen", 0, false), ("live", 5, true)] {
        let inputs = format!("{{\"drums\":[{}],\"chosen\":{chosen},\"live_keys\":{live_keys}}}", said.join(","));
        cases.add("drum-row", name, (624, 96), 0, inputs, |fb| {
            DrumRow { drums: &drums, chosen, live_keys }.render(fb, Rect::new(0, 0, 624, 96));
        });
    }
}

fn dial(label: &'static str, value: f32, focused: bool, bipolar: bool) -> RotaryDial<'static> {
    RotaryDial { label, value, value_text: "50%", focused, dimmed: false, bipolar, pulse: 0.0 }
}

fn dials(list: &[RotaryDial]) -> String {
    let said: Vec<String> = list
        .iter()
        .map(|d| {
            format!(
                "{{\"label\":{},\"value\":{},\"value_text\":{},\"focused\":{},\"dimmed\":{},\"bipolar\":{},\"pulse\":{}}}",
                text(d.label), d.value, text(d.value_text), d.focused, d.dimmed, d.bipolar, d.pulse
            )
        })
        .collect();
    format!("[{}]", said.join(","))
}

fn knob_blocks(cases: &mut Cases) {
    let six = [
        dial("TUNE", 0.3, false, true),
        dial("DECAY", 0.7, true, false),
        dial("SNAP", 0.0, false, false),
        dial("TONE", 1.0, false, false),
        dial("WARMTH", 0.5, false, false),
        dial("LEVEL", 0.8, false, false),
    ];
    let inputs = format!("{{\"knobs\":{}}}", dials(&six));
    cases.add("drum-knobs", "six", (376, 260), 0, inputs, |fb| DrumKnobs { knobs: &six }.render(fb, Rect::new(0, 0, 376, 260)));
    let inputs = format!("{{\"knobs\":{}}}", dials(&six[..5]));
    cases.add("song-knobs", "five", (624, 110), 0, inputs, |fb| SongKnobs { knobs: &six[..5] }.render(fb, Rect::new(0, 0, 624, 110)));
}

fn arp(cases: &mut Cases) {
    let held = [HeldNote { name: "C3", level: 0.8 }, HeldNote { name: "G3", level: 0.4 }];
    let notes: Vec<BarNote> = (0..8)
        .map(|i| BarNote { start: i as f32 / 8.0, length: 0.0625, height: (i % 3) as f32 / 2.0, level: 0.75, lit: i == 2 })
        .collect();
    for (name, held, notes, off) in [("playing", &held[..], &notes[..], false), ("off", &[][..], &[][..], true), ("waiting", &[][..], &[][..], false)] {
        let h: Vec<String> = held.iter().map(|n| format!("{{\"name\":{},\"level\":{}}}", text(n.name), n.level)).collect();
        let n: Vec<String> = notes
            .iter()
            .map(|n| format!("{{\"start\":{},\"length\":{},\"height\":{},\"level\":{},\"lit\":{}}}", n.start, n.length, n.height, n.level, n.lit))
            .collect();
        let inputs = format!("{{\"title\":\"ONE BAR OF THE ARP  //  1/16\",\"held\":[{}],\"notes\":[{}],\"off\":{off}}}", h.join(","), n.join(","));
        cases.add("arp-page", name, (624, 200), 0, inputs, |fb| {
            ArpPage { title: "ONE BAR OF THE ARP  //  1/16", held, notes, off }.render(fb, Rect::new(0, 0, 624, 200));
        });
    }
}

fn grain(cases: &mut Cases) {
    let title = "GRN1  //  CLOUD";
    let switches = [
        KeySwitch { key: "B", name: "ADDITIVE", ink: PaletteIndex::new(6) },
        KeySwitch { key: "Y", name: "PAD", ink: PaletteIndex::new(6) },
    ];
    let knobs = [dial("SIZE", 0.4, true, false), dial("DENSITY", 0.6, false, false), dial("SPRAY", 0.2, false, false), dial("SLIDE", 0.5, false, true)];
    let chip = |name, face, ink| Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(ink) };
    let voices = [chip("GRN1", 6, 0), chip("GRN2", 5, 0), chip("GRN3", 2, 11), chip("GRN4", 2, 11)];
    let pages = ["SOURCE", "CLOUD", "SPACE"];
    let s: Vec<String> = switches.iter().map(|s| format!("{{\"key\":{},\"name\":{},\"ink\":{}}}", text(s.key), text(s.name), s.ink.0)).collect();
    let v: Vec<String> = voices.iter().map(|c| format!("{{\"name\":{},\"face\":{},\"ink\":{}}}", text(c.name), c.face.0, c.ink.0)).collect();
    let inputs = format!(
        "{{\"title\":{},\"switches\":[{}],\"knobs\":{},\"voices\":[{}],\"pages\":{},\"page\":1}}",
        text(title), s.join(","), dials(&knobs), v.join(","), texts(&pages)
    );
    cases.add("grain-deck", "cloud page", (624, 190), 0, inputs, |fb| {
        GrainDeck { title, switches: &switches, knobs: &knobs, voices: &voices, pages: &pages, page: 1 }.render(fb, Rect::new(0, 0, 624, 190));
    });
}

fn overlay(cases: &mut Cases) {
    let cells: Vec<String> = (1..=16).map(|n| format!("P{n}")).collect();
    let held = ["MUTE"];
    for (name, tempo, strip, legend) in [("tempo only", true, false, false), ("strip", false, true, false), ("all", true, true, true)] {
        let t = if tempo { "{\"title\":\"TEMPO  BPM\",\"value\":\"128\",\"fraction\":0.4,\"hint\":\"ENCODER 1 BPM  /  TAP x4\"}" } else { "null" };
        let s = if strip { "{\"name\":\"MIKRO\",\"link\":\"=MAIN\",\"held\":[\"MUTE\"],\"flash\":\"PAD 6\",\"pads\":\"STEPS\"}".to_string() } else { "null".into() };
        let l = if legend { format!("{{\"title\":\"PADS: MUTE\",\"cells\":{},\"hit\":5}}", texts(&cells.iter().map(String::as_str).collect::<Vec<_>>())) } else { "null".into() };
        let inputs = format!("{{\"tempo\":{t},\"strip\":{s},\"legend\":{l}}}");
        cases.add("controller-overlay", name, (640, 480), 0, inputs, |fb| {
            ControllerOverlay {
                tempo: tempo.then_some(Popover { title: "TEMPO  BPM", value: "128", fraction: 0.4, hint: "ENCODER 1 BPM  /  TAP x4" }),
                strip: strip.then_some(SurfaceStrip { name: "MIKRO", link: "=MAIN", held: &held, flash: "PAD 6", pads: "STEPS" }),
                legend: legend.then_some(PadLegend { title: "PADS: MUTE", cells: &cells, hit: Some(5) }),
            }
            .render(fb, Rect::new(0, 0, 640, 480));
        });
    }
}

fn header(cases: &mut Cases) {
    let names = ["PATTERN", "MIXER", "DRUMS"];
    let path = ["BD", "STEP 01"];
    for (name, filter_tip, freeze, controller, record) in [
        ("plain", None, false, None, None),
        ("tip, frozen", Some("SPC+Q/E"), true, None, Some(false)),
        ("following, recording", None, false, Some(true), Some(true)),
        ("on its own", None, false, Some(false), None),
    ] {
        let tip = filter_tip.map_or("null".to_string(), text);
        let said = |v: Option<bool>| v.map_or("null".to_string(), |v| v.to_string());
        let inputs = format!(
            "{{\"names\":{},\"active\":1,\"offset\":0,\"path\":{},\"roll\":0,\"filter_tip\":{tip},\"freeze\":{freeze},\"controller\":{},\"record\":{},\"transport\":\"PLAY\",\"tempo\":\"120\",\"pattern\":\"PAT A\",\"keys\":[\"L1\",\"R1\"]}}",
            texts(&names), texts(&path), said(controller), said(record)
        );
        cases.add("header-content", name, (640, NAV_H), 0, inputs, |fb| {
            HeaderContent {
                names: &names, active: 1, offset: 0.0, path: &path, roll: 0.0, filter_tip, freeze, controller, record,
                transport: "PLAY", tempo: "120", pattern: "PAT A", keys: ["L1", "R1"],
            }
            .render(fb, Rect::new(0, 0, 640, NAV_H));
        });
    }
}
