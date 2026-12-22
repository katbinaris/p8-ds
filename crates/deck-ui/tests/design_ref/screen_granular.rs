use super::super::cloud::{busy_strokes, cloud_fields, lanes, strokes_json, Figures, Lane};
use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{dials, header, hints, list};
use deck_ui::widgets::grain_trail::Stroke;
use deck_ui::widgets::{Chip, CloudLane, CloudReadout, GrainDeck, KeySwitch, RotaryDial, ScreenGranular};
use p8_core::PaletteIndex;

const HINTS: [(&str, &str); 7] =
    [("UP/DN", "VOICE"), ("L/R", "KNOB"), ("L2/R2", "PAGE"), ("B", "SOURCE"), ("Y", "MODE"), ("A", "FREEZE"), ("SEL+B", "HELP")];

fn knob<'a>(label: &'a str, value: f32, value_text: &'a str, focused: bool, dimmed: bool, bipolar: bool) -> RotaryDial<'a> {
    RotaryDial { label, value, value_text, focused, dimmed, bipolar, pulse: if focused { 0.4 } else { 0.0 } }
}

/// A page of the lower half: title, switches, knobs, voices (face, ink) and the page shown.
struct Deck<'a> {
    title: &'a str,
    switches: [KeySwitch<'a>; 2],
    knobs: Vec<RotaryDial<'a>>,
    voices: [Chip<'a>; 4],
    page: usize,
}

const PAGES: [&str; 3] = ["SOURCE", "CLOUD", "SPACE"];

fn deck_json(d: &Deck) -> String {
    let switches = list(d.switches.iter().map(|s| format!("{{\"key\":{},\"name\":{},\"ink\":{}}}", text(s.key), text(s.name), s.ink.0)));
    let voices = list(d.voices.iter().map(|c| format!("{{\"name\":{},\"face\":{},\"ink\":{}}}", text(c.name), c.face.0, c.ink.0)));
    format!(
        "{{\"title\":{},\"switches\":{switches},\"knobs\":{},\"voices\":{voices},\"pages\":{},\"page\":{}}}",
        text(d.title), dials(&d.knobs), texts(&PAGES), d.page
    )
}

pub(super) fn add(cases: &mut Cases) {
    let chip = |name, face, ink| Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(ink) };
    let switch = |key, name, ink| KeySwitch { key, name, ink: PaletteIndex::new(ink) };
    let strokes = busy_strokes();
    let pad: Figures = [("MODE", "PAD"), ("SOURCE", "ADDITIVE"), ("GRAINS", "24/S"), ("SIZE", "80MS")];
    let file: Figures = [("MODE", "GLITCH"), ("FILE", "AMEN-LOOP"), ("SLICE", "1/16"), ("REPEAT", "X4")];
    let pad_deck = || Deck {
        title: "GRN2  //  CLOUD",
        switches: [switch("B", "ADDITIVE", 6), switch("Y", "PAD", 6)],
        knobs: vec![
            knob("SIZE", 0.4, "80MS", false, false, false), knob("DENSITY", 0.6, "24/S", true, false, false),
            knob("SPRAY", 0.2, "20%", false, false, false), knob("PITCH", 0.5, "+0", false, false, false),
            knob("SLIDE", 0.7, "+12", false, false, true),
        ],
        voices: [chip("GRN1", 5, 0), chip("GRN2", 6, 0), chip("GRN3", 2, 11), chip("GRN4", 2, 11)],
        page: 1,
    };
    let file_deck = || Deck {
        title: "GRN4  //  SOURCE: OFF, A FILE IS LOADED",
        switches: [switch("B", "FILE", 3), switch("Y", "GLITCH", 6)],
        knobs: vec![
            knob("BRIGHT", 0.5, "50%", false, true, false), knob("ODD-EVEN", 0.3, "30%", true, true, false),
            knob("MOTION", 0.9, "90%", false, true, false), knob("LOW CUT", 0.1, "10%", false, false, false),
        ],
        voices: [chip("GRN1", 2, 11), chip("GRN2", 5, 0), chip("GRN3", 2, 11), chip("GRN4", 6, 0)],
        page: 0,
    };
    let busy = lanes(1, true);
    let rest = lanes(3, false);
    // (name, header, lanes, view, harmonics, energy, time, figures, strokes, deck)
    #[allow(clippy::type_complexity)]
    let all: [(&str, bool, &[Lane], (f32, f32), bool, f32, f32, &Figures, &[Stroke], Deck); 4] = [
        ("pad voice", true, &busy, (30.0, 30.0), false, 0.6, 1.1, &pad, &strokes, pad_deck()),
        ("glitch voice from a file", true, &rest, (-60.0, 45.0), true, 0.2, 3.4, &file, &[], file_deck()),
        ("no header", false, &busy, (0.0, 20.0), false, 0.0, 0.0, &pad, &strokes, pad_deck()),
        ("resting", true, &rest, (30.0, 30.0), false, 0.0, 7.7, &file, &[], pad_deck()),
    ];
    for (name, with_header, lanes, (yaw, tilt), harmonics, energy, time, figures, strokes, deck) in all {
        let (top, top_inputs) = header(4, &["GRN2", "SIZE"]);
        let title = format!("GRAIN SOURCE CLOUD  //  {}", lanes.iter().find(|l| l.active).map_or("-", |l| l.label));
        let cloud_inputs = format!(
            "{{{},\"title\":{},\"figures\":{},\"trail_title\":\"GRAINS // L-R\",\"strokes\":{}}}",
            cloud_fields(lanes, yaw, tilt, harmonics, energy, time), text(&title), hints(figures), strokes_json(strokes)
        );
        let inputs = format!(
            "{{\"header\":{},\"cloud\":{cloud_inputs},\"deck\":{},\"hints\":{},\"time\":0}}",
            if with_header { top_inputs } else { "null".to_string() },
            deck_json(&deck), hints(&HINTS)
        );
        let views: Vec<CloudLane> = lanes.iter().map(Lane::view).collect();
        let screen = ScreenGranular {
            header: with_header.then_some(top),
            cloud: CloudReadout { title: &title, lanes: &views, yaw, tilt, harmonics, energy, time, figures, trail_title: "GRAINS // L-R", strokes },
            deck: GrainDeck { title: deck.title, switches: &deck.switches, knobs: &deck.knobs, voices: &deck.voices, pages: &PAGES, page: deck.page },
            hints: &HINTS,
            time: 0.0,
        };
        for (size, suffix) in SIZES {
            cases.add_screen("screen-granular", &format!("{name}{suffix}"), size, 0, inputs.clone(), |fb, rect| screen.render(fb, rect));
        }
    }
}
