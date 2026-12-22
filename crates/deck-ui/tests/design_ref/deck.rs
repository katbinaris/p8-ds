//! Reference cases for the synth's knob deck, its motion knobs and the figures beside it.

use super::{text, Cases};
use p8_core::PaletteIndex;
use deck_ui::widgets::{DeckPage, Figure, KnobTrace, MotionKnob, PageDot, RotaryDial, SynthDeck, SynthReadout, TraceMark};
use deck_ui::Rect;

/// One knob of the deck: what its cases say of it.
#[derive(Copy, Clone)]
struct Knob {
    label: &'static str,
    value: f32,
    text: &'static str,
    focused: bool,
    mark: Option<(TraceMark, &'static str)>,
    /// `(head, recording, erased)`
    trace: Option<(Option<usize>, bool, u64)>,
}

fn knob(label: &'static str, value: f32, text: &'static str) -> Knob {
    Knob { label, value, text, focused: false, mark: None, trace: None }
}

fn values() -> Vec<f32> {
    (0..64).map(|i| ((i as f32 * 0.21).sin() + 1.0) / 2.0).collect()
}

fn built<'a>(k: &Knob, values: &'a [f32], records: bool) -> MotionKnob<'a> {
    let dial = RotaryDial { label: k.label, value: k.value, value_text: k.text, focused: k.focused, dimmed: false, bipolar: false, pulse: 0.0 };
    MotionKnob {
        dial,
        mark: k.mark.map(|m| m.0),
        trace: k.trace.map(|(head, recording, erased)| KnobTrace { values, head, recording, erased }),
        records,
    }
}

fn said(k: &Knob, records: bool) -> String {
    let mark = k.mark.map_or("null".to_string(), |m| format!("\"{}\"", m.1));
    let trace = k.trace.map_or("null".to_string(), |(head, recording, erased)| {
        let head = head.map_or("null".to_string(), |h| h.to_string());
        format!("{{\"values\":{:?},\"head\":{head},\"recording\":{recording},\"erased\":{erased}}}", values())
    });
    format!(
        "{{\"dial\":{{\"label\":{},\"value\":{},\"value_text\":{},\"focused\":{},\"dimmed\":false,\"bipolar\":false,\"pulse\":0}},\"mark\":{mark},\"trace\":{trace},\"records\":{records}}}",
        text(k.label),
        k.value,
        text(k.text),
        k.focused
    )
}

pub(super) fn add(cases: &mut Cases) {
    let lane = values();
    let plain = knob("CUTOFF", 0.38, "38%");
    let moving = Knob { focused: true, mark: Some((TraceMark::Motion, "motion")), trace: Some((Some(20), false, 0)), ..knob("RESONANCE", 0.6, "60%") };
    let recording = Knob { mark: Some((TraceMark::Rec, "rec")), trace: Some((Some(40), true, 0)), ..knob("DECAY", 0.45, "45%") };
    let erasing = Knob { mark: Some((TraceMark::Erase, "erase")), trace: Some((None, false, 0xFF00)), ..knob("LEVEL", 0.9, "ERASING") };

    for (name, k, records) in [("plain", plain, true), ("motion", moving, true), ("recording", recording, true), ("erasing", erasing, true), ("never records", plain, false)] {
        let inputs = format!("{{\"rect\":{{\"x\":0,\"y\":0,\"w\":120,\"h\":150}},{}", &said(&k, records)[1..]);
        cases.add("motion-knob", name, (120, 150), 0, inputs, |fb| built(&k, &lane, records).render(fb, Rect::new(0, 0, 120, 150)));
    }

    for (name, label, value) in [("short", "NOTE", "C2"), ("long", "SOURCE", "ADDITIVE")] {
        let inputs = format!("{{\"rect\":{{\"x\":0,\"y\":0,\"w\":172,\"h\":14}},\"label\":{},\"value\":{}}}", text(label), text(value));
        cases.add("figure", name, (172, 14), 0, inputs, |fb| Figure { label, value }.render(fb, Rect::new(0, 0, 172, 14)));
    }

    for (name, color) in [("motion", 13u8), ("on the lit chip", 0)] {
        let inputs = format!("{{\"color\":{color}}}");
        cases.add("page-dot", name, (6, 6), 6, inputs, |fb| PageDot { color: PaletteIndex::new(color) }.render(fb, Rect::new(0, 0, 6, 6)));
    }

    let mono: &[(&str, bool)] = &[("VCO 1", false), ("VCO 2", false), ("FILTER", true), ("EG", false), ("LFO", true), ("EMBER", false), ("ARP", false)];
    let poly: &[(&str, bool)] = &[("VCO1", false), ("VCO2", false), ("XMOD", false), ("MIX", false), ("VCF", true), ("AMP", false), ("EG", false), ("LFO", false), ("VOICE", false), ("DLY", false), ("DRIVE", false), ("WIDE", false), ("ARP", false), ("LFO2", false)];
    let long: &[(&str, bool)] = &[("VCO1", false), ("VCO2", false), ("XMOD", false), ("MIX", false), ("VCF", false), ("AMP", false), ("EG", false), ("LFO", true), ("VOICING", false), ("DELAY", false), ("DRIVE", false), ("ARP", false)];
    let five = [plain, moving, recording, erasing, knob("LEVEL", 1.0, "100%")];
    let six = [plain, plain, plain, plain, plain, plain];
    // (name, title, knobs, knob width, left, before, after, pages, page, records)
    for (name, title, knobs, knob_w, left, before, after, pages, page, records) in [
        ("motion", "MONO  //  FILTER", &five[..], 120, 10, false, false, mono, 2usize, true),
        ("scrolled", "POLY  //  VCF", &five[..3], 120, 10, true, true, poly, 4, true),
        ("long names", "POLY  //  VOICING", &five[..], 120, 10, false, false, long, 8, true),
        ("arp", "ARPEGGIATOR  //  MONO + POLY", &six[..], 101, 4, false, false, mono, 6, false),
    ] {
        let list: Vec<String> = knobs.iter().map(|k| said(k, records)).collect();
        let names: Vec<String> = pages.iter().map(|p| format!("{{\"name\":{},\"dot\":{}}}", text(p.0), p.1)).collect();
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":624,\"h\":180}},\"title\":{},\"knobs\":[{}],\"knob_w\":{knob_w},\"left\":{left},\"before\":{before},\"after\":{after},\"pages\":[{}],\"page\":{page}}}",
            text(title),
            list.join(","),
            names.join(",")
        );
        cases.add("synth-deck", name, (624, 180), 0, inputs, |fb| {
            let knobs: Vec<MotionKnob> = knobs.iter().map(|k| built(k, &lane, records)).collect();
            let pages: Vec<DeckPage> = pages.iter().map(|&(name, dot)| DeckPage { name, dot }).collect();
            SynthDeck { title, knobs: &knobs, knob_w, left, before, after, pages: &pages, page }.render(fb, Rect::new(0, 0, 624, 180));
        });
    }

    let wave: Vec<f32> = (0..64).map(|i| (i as f32 * 0.29).sin()).collect();
    let mono_figures: &[(&str, &str)] = &[("NOTE", "C2"), ("SLIDE", "ON"), ("MOTION", "REC"), ("LENGTH", "4/16")];
    let poly_figures: &[(&str, &str)] = &[("NOTE", "REST"), ("MODE", "UNISON"), ("MOTION", "-"), ("DELAY", "1/8D")];
    for (name, figures, title) in [("mono", mono_figures, "SCOPE"), ("poly drive", poly_figures, "DRIVE CURVE")] {
        let list: Vec<String> = figures.iter().map(|f| format!("[{},{}]", text(f.0), text(f.1))).collect();
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":172,\"h\":194}},\"figures\":[{}],\"title\":{},\"points\":{wave:?}}}",
            list.join(","),
            text(title)
        );
        cases.add("synth-readout", name, (172, 194), 0, inputs, |fb| {
            SynthReadout { figures, title, points: &wave }.render(fb, Rect::new(0, 0, 172, 194));
        });
    }
}
