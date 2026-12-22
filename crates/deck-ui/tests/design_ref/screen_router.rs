use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{header, hints, list};
use deck_ui::widgets::{CompressorPage, KnobSpec, RouteCell, RoutingGrid, ScreenRouter};

const CHANNELS: [&str; 10] = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "GRN3", "GRN4", "MONO", "POLY"];
const COLUMNS: [&str; 4] = ["COMP", "KEY", "DELAY", "REVERB"];
const TABS: [&str; 2] = ["ROUTING", "COMPRESSOR"];
const ROUTING_HINTS: [(&str, &str); 6] = [("L2/R2", "PAGE"), ("D-PAD", "CELL"), ("A/B", "SET"), ("Y", "OFF"), ("R-STICK", "SEND"), ("START", "PLAY")];
const COMPRESSOR_HINTS: [(&str, &str); 5] = [("L2/R2", "PAGE"), ("X", "KNOB"), ("R-STICK", "TURN"), ("START", "PLAY"), ("L1/R1", "VIEW")];

fn knobs_json(knobs: &[KnobSpec]) -> String {
    list(knobs.iter().map(|k| format!("{{\"label\":{},\"value\":{},\"value_text\":{}}}", text(k.label), k.value, text(k.value_text))))
}

pub(super) fn add(cases: &mut Cases) {
    // Routing: a switch lit, a send with a level, and the rest empty.
    let texts_of: Vec<String> = (0..40).map(|i| match i % 4 {
        0 => if i % 8 == 0 { "ON".into() } else { "OFF".into() },
        1 => if i % 3 == 0 { "ON".into() } else { "OFF".into() },
        _ => if i % 5 == 0 { "60".into() } else { "-".into() },
    }).collect();
    let cells: Vec<RouteCell> = (0..40)
        .map(|i| {
            let column = i % 4;
            let on = texts_of[i] != "OFF" && texts_of[i] != "-";
            RouteCell { lit: column < 2 && on, send: if column >= 2 && on { 0.6 } else { 0.0 }, text: &texts_of[i] }
        })
        .collect();
    let cells_json = list(cells.iter().map(|c| format!("{{\"lit\":{},\"send\":{},\"text\":{}}}", c.lit, c.send, text(c.text))));
    let (top, top_inputs) = header(6, &["ROUTER"]);
    let inputs = format!(
        "{{\"header\":{top_inputs},\"tabs\":{},\"tab\":0,\"routing\":{{\"channels\":{},\"columns\":{},\"cells\":{cells_json},\"cursor\":[2,1],\"name_w\":96}},\"compressor\":null,\"hints\":{},\"time\":0}}",
        texts(&TABS),
        texts(&CHANNELS),
        texts(&COLUMNS),
        hints(&ROUTING_HINTS)
    );
    let screen = ScreenRouter {
        header: Some(top),
        tabs: &TABS,
        tab: 0,
        routing: Some(RoutingGrid { channels: &CHANNELS, columns: &COLUMNS, cells: &cells, cursor: (2, 1), name_w: 96 }),
        compressor: None,
        hints: &ROUTING_HINTS,
        time: 0.0,
    };
    for (size, suffix) in SIZES {
        cases.add_screen("screen-router", &format!("routing{suffix}"), size, 0, inputs.clone(), |fb, rect| screen.render(fb, rect));
    }

    // Compressor: the curve bends at the threshold.
    let curve: Vec<f32> = (0..49).map(|i| if i < 30 { i as f32 / 48.0 } else { 0.625 + (i - 30) as f32 * 0.004 }).collect();
    let knobs = [
        KnobSpec { label: "THRESH", value: 0.6, value_text: "-18DB" },
        KnobSpec { label: "RATIO", value: 0.3, value_text: "4:1" },
        KnobSpec { label: "ATTACK", value: 0.1, value_text: "5MS" },
        KnobSpec { label: "RELEASE", value: 0.4, value_text: "120MS" },
        KnobSpec { label: "MAKEUP", value: 0.5, value_text: "0DB" },
    ];
    for (name, reduction, reducing, note, focused, pulse) in [
        ("compressor reducing", 0.4f32, "REDUCING 9DB", "SIDECHAIN: KEY DUCKS THE COMP TRACKS", 1usize, 0.5f32),
        ("compressor off", 0.0, "REDUCING 0DB", "OFF: LOWER THRESH TO START", 0, 0.0),
    ] {
        let (top, top_inputs) = header(6, &["ROUTER"]);
        let inputs = format!(
            "{{\"header\":{top_inputs},\"tabs\":{},\"tab\":1,\"routing\":null,\"compressor\":{{\"curve\":{curve:?},\"threshold\":0.6,\"reduction\":{reduction},\"reducing\":{},\"note\":{},\"knobs\":{},\"focused\":{focused},\"pulse\":{pulse}}},\"hints\":{},\"time\":0}}",
            texts(&TABS),
            text(reducing),
            text(note),
            knobs_json(&knobs),
            hints(&COMPRESSOR_HINTS)
        );
        let screen = ScreenRouter {
            header: Some(top),
            tabs: &TABS,
            tab: 1,
            routing: None,
            compressor: Some(CompressorPage { curve: &curve, threshold: 0.6, reduction, reducing, note, knobs: &knobs, focused, pulse }),
            hints: &COMPRESSOR_HINTS,
            time: 0.0,
        };
        for (size, suffix) in SIZES {
            cases.add_screen("screen-router", &format!("{name}{suffix}"), size, 0, inputs.clone(), |fb, rect| screen.render(fb, rect));
        }
    }
}
