use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{dial, header, hints, list, option};
use deck_ui::widgets::{
    ArpPage, BarNote, CurveLane, DeckPage, HeldNote, KnobTrace, ModGrid, MotionKnob, MotionLane, RollNote, RotaryDial, ScreenSynths,
    SynthDeck, SynthLine, SynthNotes, SynthReadout, SynthRollLine, SynthStep, TraceMark,
};

const LINE_HINTS: [(&str, &str); 14] = [
    ("A", "STEP"), ("UP/DN", "SYNTH"), ("SEL+L1", "ROLL"), ("A+PAD", "NOTE"), ("B", "SLIDE"), ("X", "KNOB"), ("R-STICK", "TURN"),
    ("SEL+UP", "REC"), ("HOLD Y", "ERASE"), ("L2/R2", "PAGE"), ("SEL+L2", "ERASE ALL"), ("SEL+R2", "SOUNDS"), ("SEL+B", "HELP"), ("START", "PLAY"),
];
const ARP_HINTS: [(&str, &str); 7] =
    [("A", "ARP ON/OFF"), ("UP/DN", "SYNTH"), ("LEFT/RIGHT", "KNOB"), ("R-STICK", "TURN"), ("L2/R2", "PAGE"), ("SEL+B", "HELP"), ("START", "PLAY")];
const MONO: [(&str, bool); 7] = [("VCO 1", false), ("VCO 2", false), ("FILTER", true), ("EG", false), ("LFO", true), ("EMBER", false), ("ARP", false)];
const POLY: [(&str, bool); 8] = [("VCO1", false), ("VCO2", false), ("XMOD", false), ("MIX", false), ("VCF", true), ("AMP", false), ("EG", false), ("ARP", false)];

/// A knob of the deck: its dial, its mark, and its trace as `(head, recording, erased)`.
struct Knob<'a> {
    dial: RotaryDial<'a>,
    mark: Option<(TraceMark, &'static str)>,
    trace: Option<(Option<usize>, bool, u64)>,
}

fn knob_json(k: &Knob, records: bool, values: &[f32]) -> String {
    let d = &k.dial;
    let trace = k.trace.map_or("null".to_string(), |(head, recording, erased)| {
        format!("{{\"values\":{values:?},\"head\":{},\"recording\":{recording},\"erased\":{erased}}}", option(head))
    });
    format!(
        "{{\"dial\":{{\"label\":{},\"value\":{},\"value_text\":{},\"focused\":{},\"dimmed\":{},\"bipolar\":{},\"pulse\":{}}},\"mark\":{},\"trace\":{trace},\"records\":{records}}}",
        text(d.label), d.value, text(d.value_text), d.focused, d.dimmed, d.bipolar, d.pulse,
        k.mark.map_or("null".to_string(), |m| format!("\"{}\"", m.1))
    )
}

fn deck_json(title: &str, knobs: &[Knob], records: bool, values: &[f32], shape: (i32, i32, bool, bool), pages: &[(&str, bool)], page: usize) -> String {
    format!(
        "{{\"title\":{},\"knobs\":{},\"knob_w\":{},\"left\":{},\"before\":{},\"after\":{},\"pages\":{},\"page\":{page}}}",
        text(title),
        list(knobs.iter().map(|k| knob_json(k, records, values))),
        shape.0, shape.1, shape.2, shape.3,
        list(pages.iter().map(|p| format!("{{\"name\":{},\"dot\":{}}}", text(p.0), p.1)))
    )
}

fn lane_json(l: &CurveLane, tip: Option<&str>) -> String {
    format!(
        "{{\"tip\":{},\"lane\":{{\"name\":{},\"dimmed\":{},\"name_width\":{},\"columns\":{},\"values\":{:?},\"head\":{},\"marked\":{},\"recording\":{}}}}}",
        tip.map_or("null".to_string(), text), text(l.name), l.dimmed, l.name_w, l.columns, l.values, option(l.head), l.marked, l.recording
    )
}

pub(super) fn add(cases: &mut Cases) {
    let names = ["C", "D#", "F", "G"];
    let steps: Vec<SynthStep> = (0..16).map(|i| SynthStep { on: i % 3 != 2, pitch: ((i as i32 * 5) % 17 - 4) as i8, name: names[i % 4] }).collect();
    let steps_json = list(steps.iter().map(|s| format!("{{\"on\":{},\"pitch\":{},\"name\":{}}}", s.on, s.pitch, text(s.name))));
    let roll = [RollNote { step: 0, tick: 0, length: 2, pitch: -5, velocity: 100 }, RollNote { step: 4, tick: 0, length: 4, pitch: 7, velocity: 100 }, RollNote { step: 9, tick: 0, length: 3, pitch: 0, velocity: 100 }];
    let roll_json = list(roll.iter().map(|n| format!("{{\"step\":{},\"tick\":{},\"length\":{},\"pitch\":{},\"velocity\":{}}}", n.step, n.tick, n.length, n.pitch, n.velocity)));
    let slides: [i8; 16] = std::array::from_fn(|i| if i % 3 == 0 { 48 } else { 0 });
    let curve: Vec<i8> = (0..64).map(|i| ((i as f32 * 0.19).sin() * 70.0) as i8).collect();
    let wave: Vec<f32> = (0..64).map(|i| (i as f32 * 0.29).sin()).collect();
    let trace: Vec<f32> = (0..64).map(|i| ((i as f32 * 0.21).sin() + 1.0) / 2.0).collect();
    let mono_figures: [(&str, &str); 4] = [("NOTE", "C2"), ("SLIDE", "ON"), ("MOTION", "REC"), ("LENGTH", "4/16")];
    let poly_figures: [(&str, &str); 4] = [("NOTE", "REST"), ("MODE", "UNISON"), ("MOTION", "-"), ("DELAY", "1/8D")];
    let knob = |label, value, text, focused| Knob { dial: RotaryDial { focused, ..dial(label, value, text, false) }, mark: None, trace: None };
    let five = [
        Knob { mark: Some((TraceMark::Motion, "motion")), trace: Some((Some(20), false, 0)), ..knob("CUTOFF", 0.38, "38%", true) },
        Knob { mark: Some((TraceMark::Rec, "rec")), trace: Some((Some(40), true, 0)), ..knob("RESONANCE", 0.6, "60%", false) },
        Knob { mark: Some((TraceMark::Erase, "erase")), trace: Some((None, false, 0xFF00)), ..knob("DECAY", 0.45, "ERASING", false) },
        knob("SUSTAIN", 0.7, "70%", false),
        knob("LEVEL", 1.0, "100%", false),
    ];
    let six: Vec<Knob> = (0..6).map(|i| knob(["RATE", "GATE", "ORDER", "OCTAVES", "SWING", "HOLD"][i], i as f32 / 6.0, "OFF", i == 1)).collect();

    // (name, rolled, playhead, tip, title, figures, readout title, pages, page, deck shape, knobs shown)
    for (name, rolled, playhead, tip, title, figures, readout, pages, page, shape, count) in [
        ("keys, mono", false, None, None, "MONO LINE  //  PAT A", &mono_figures, "SCOPE", &MONO[..], 2usize, (120, 10, false, false), 5usize),
        ("rolled, poly, playing", true, Some(9usize), Some("HOLD TO ERASE"), "POLY LINE  //  PAT B", &poly_figures, "DRIVE CURVE", &POLY[..], 4, (120, 10, true, true), 3),
    ] {
        let grid = ModGrid { names: &["SLIDE"], values: &[&slides], range: 48, cursor: (1, 6), playhead };
        let lane = CurveLane { name: "CUTOFF", dimmed: false, name_w: 80, columns: 16, values: &curve, head: playhead, marked: 0, recording: false };
        let pages_v: Vec<DeckPage> = pages.iter().map(|&(name, dot)| DeckPage { name, dot }).collect();
        let title_deck = if rolled { "POLY  //  VCF" } else { "MONO  //  FILTER" };
        let shown: Vec<MotionKnob> = five[..count].iter().map(|k| built_knob(k, &trace, true)).collect();
        let (top, top_inputs) = header(3, &["SYNTHS"]);
        let line_json = format!(
            "{{\"title\":{},\"notes\":{},\"roll\":{},\"slides\":{{\"names\":[\"SLIDE\"],\"values\":[{slides:?}],\"range\":48,\"cursor\":[1,6],\"playhead\":{}}},\"lane\":{},\"readout\":{{\"figures\":{},\"title\":{},\"points\":{wave:?}}}}}",
            text(title),
            if rolled { "null".to_string() } else { format!("{{\"steps\":{steps_json},\"cursor\":6,\"playhead\":{}}}", option(playhead)) },
            if rolled { format!("{{\"notes\":{roll_json},\"playhead\":{}}}", option(playhead)) } else { "null".to_string() },
            option(playhead),
            lane_json(&lane, tip),
            list(figures.iter().map(|f| texts(&[f.0, f.1]))),
            text(readout)
        );
        let inputs = format!(
            "{{\"header\":{top_inputs},\"line\":{line_json},\"arp\":null,\"deck\":{},\"hints\":{},\"time\":0}}",
            deck_json(title_deck, &five[..count], true, &trace, (shape.0, shape.1, shape.2, shape.3), pages, page),
            hints(&LINE_HINTS)
        );
        let screen = ScreenSynths {
            header: Some(top),
            line: Some(SynthLine {
                title,
                notes: (!rolled).then_some(SynthNotes { steps: &steps, cursor: 6, playhead }),
                roll: rolled.then_some(SynthRollLine { notes: &roll, playhead }),
                slides: grid,
                lane: MotionLane { lane, tip },
                readout: SynthReadout { figures, title: readout, points: &wave },
            }),
            arp: None,
            deck: SynthDeck { title: title_deck, knobs: &shown, knob_w: shape.0, left: shape.1, before: shape.2, after: shape.3, pages: &pages_v, page },
            hints: &LINE_HINTS,
            time: 0.0,
        };
        for (size, suffix) in SIZES {
            cases.add_screen("screen-synths", &format!("{name}{suffix}"), size, 0, inputs.clone(), |fb, rect| screen.render(fb, rect));
        }
    }

    // The arpeggiator's page: one bar of notes over the six knobs, which record nothing.
    let held = [HeldNote { name: "C3", level: 0.8 }, HeldNote { name: "G3", level: 0.4 }];
    let notes: Vec<BarNote> = (0..8).map(|i| BarNote { start: i as f32 / 8.0, length: 0.0625, height: (i % 3) as f32 / 2.0, level: 0.75, lit: i == 2 }).collect();
    let arp_title = "ONE BAR OF THE ARP  //  1/16";
    let held_json = list(held.iter().map(|n| format!("{{\"name\":{},\"level\":{}}}", text(n.name), n.level)));
    let notes_json = list(notes.iter().map(|n| format!("{{\"start\":{},\"length\":{},\"height\":{},\"level\":{},\"lit\":{}}}", n.start, n.length, n.height, n.level, n.lit)));
    let shown: Vec<MotionKnob> = six.iter().map(|k| built_knob(k, &trace, false)).collect();
    let pages_v: Vec<DeckPage> = MONO.iter().map(|&(name, dot)| DeckPage { name, dot }).collect();
    let deck_title = "ARPEGGIATOR  //  MONO + POLY";
    for ((size, suffix), knob_w) in SIZES.into_iter().zip([101, 114]) {
        let (top, top_inputs) = header(3, &["SYNTHS"]);
        let inputs = format!(
            "{{\"header\":{top_inputs},\"line\":null,\"arp\":{{\"title\":{},\"held\":{held_json},\"notes\":{notes_json},\"off\":false}},\"deck\":{},\"hints\":{},\"time\":0}}",
            text(arp_title),
            deck_json(deck_title, &six, false, &trace, (knob_w, 4, false, false), &MONO, 6),
            hints(&ARP_HINTS)
        );
        let screen = ScreenSynths {
            header: Some(top),
            line: None,
            arp: Some(ArpPage { title: arp_title, held: &held, notes: &notes, off: false }),
            deck: SynthDeck { title: deck_title, knobs: &shown, knob_w, left: 4, before: false, after: false, pages: &pages_v, page: 6 },
            hints: &ARP_HINTS,
            time: 0.0,
        };
        cases.add_screen("screen-synths", &format!("arpeggiator{suffix}"), size, 0, inputs, |fb, rect| screen.render(fb, rect));
    }
}

fn built_knob<'a>(k: &Knob<'a>, values: &'a [f32], records: bool) -> MotionKnob<'a> {
    MotionKnob {
        dial: RotaryDial { ..k.dial },
        mark: k.mark.map(|m| m.0),
        trace: k.trace.map(|(head, recording, erased)| KnobTrace { values, head, recording, erased }),
        records,
    }
}
