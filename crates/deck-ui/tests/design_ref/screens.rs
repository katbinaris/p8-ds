//! Reference cases for whole screens, and the inputs they share.

#[path = "screen_pattern.rs"]
mod pattern;
#[path = "screen_arranger.rs"]
mod arranger;
#[path = "screen_flow.rs"]
mod flow;
#[path = "screen_mixer.rs"]
mod mixer;
#[path = "screen_router.rs"]
mod router;
#[path = "screen_synths.rs"]
mod synths;
#[path = "screen_samples.rs"]
mod samples;
#[path = "screen_dialogs.rs"]
mod dialogs;
#[path = "screen_help.rs"]
mod help;
#[path = "screen_effects.rs"]
mod effects;
#[path = "screen_drums.rs"]
mod drums;
#[path = "screen_piano_roll.rs"]
mod piano_roll;
#[path = "screen_granular.rs"]
mod granular;

use super::{text, texts, Cases};
use deck_ui::widgets::{HeaderContent, RotaryDial};
use deck_ui::Rect;

pub(super) const SCREEN: Rect = Rect::new(0, 0, 640, 480);

const TABS: [&str; 10] = ["PATTERN", "MIXER", "DRUMS", "SYNTHS", "GRANULAR", "ARRANGER", "ROUTER", "FLOW", "EFFECTS", "SAMPLES"];

pub(super) fn add(cases: &mut Cases) {
    pattern::add(cases);
    piano_roll::add(cases);
    mixer::add(cases);
    arranger::add(cases);
    flow::add(cases);
    router::add(cases);
    samples::add(cases);
    synths::add(cases);
    dialogs::add(cases);
    help::add(cases);
    effects::add(cases);
    drums::add(cases);
    granular::add(cases);
}

pub(super) fn option<T: std::fmt::Display>(value: Option<T>) -> String {
    value.map_or("null".to_string(), |v| v.to_string())
}

pub(super) fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

/// The header of the screen at `active`, and its inputs.
pub(super) fn header<'a>(active: usize, path: &'a [&'a str]) -> (HeaderContent<'a>, String) {
    let header = HeaderContent {
        names: &TABS,
        active,
        offset: 0.0,
        path,
        roll: 0.0,
        filter_tip: Some("SEL+STICK"),
        freeze: false,
        controller: None,
        record: None,
        transport: "STOP",
        tempo: "120",
        pattern: "PAT A",
        keys: ["L1", "R1"],
    };
    let inputs = format!(
        "{{\"names\":{},\"active\":{active},\"offset\":0,\"path\":{},\"roll\":0,\"filter_tip\":\"SEL+STICK\",\"freeze\":false,\"controller\":null,\"record\":null,\"transport\":\"STOP\",\"tempo\":\"120\",\"pattern\":\"PAT A\",\"keys\":[\"L1\",\"R1\"]}}",
        texts(&TABS),
        texts(path)
    );
    (header, inputs)
}

pub(super) fn dial<'a>(label: &'a str, value: f32, value_text: &'a str, focused: bool) -> RotaryDial<'a> {
    RotaryDial { label, value, value_text, focused, dimmed: false, bipolar: false, pulse: 0.0 }
}

pub(super) fn dials(dials: &[RotaryDial]) -> String {
    list(dials.iter().map(|d| {
        format!(
            "{{\"label\":{},\"value\":{},\"value_text\":{},\"focused\":{},\"dimmed\":{},\"bipolar\":{},\"pulse\":{}}}",
            text(d.label), d.value, text(d.value_text), d.focused, d.dimmed, d.bipolar, d.pulse
        )
    }))
}

pub(super) fn hints(hints: &[(&str, &str)]) -> String {
    list(hints.iter().map(|h| texts(&[h.0, h.1])))
}
