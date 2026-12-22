//! Reference cases for the mixing parts.

use super::Cases;
use p8_core::PaletteIndex;
use deck_ui::widgets::{CompressorPage, FilterPopup, KnobSpec, PlotArea, RouteCell, RoutingGrid, Switch};
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    compressor(cases);
    filter(cases);
    area(cases);
    switches(cases);
    routing(cases);
}

fn switches(cases: &mut Cases) {
    for (name, label, face, ink, ring, rounded, lift, bar) in [
        ("square off", "M", 0u8, 11u8, Some(3u8), false, 0i32, None),
        ("square lit, focused", "S", 6, 0, Some(6), false, 0, None),
        ("rounded on", "ON", 6, 0, None, true, 1, None),
        ("rounded send", "40", 2, 6, None, true, 1, Some(0.4f32)),
    ] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":2,\"y\":2,\"w\":60,\"h\":24}},\"label\":{label:?},\"face\":{face},\"ink\":{ink},\"ring\":{},\"rounded\":{rounded},\"lift\":{lift},\"bar\":{},\"bar_color\":6}}",
            ring.map_or("null".to_string(), |r: u8| r.to_string()),
            bar.map_or("null".to_string(), |b: f32| b.to_string())
        );
        cases.add("switch", name, (64, 28), 0, inputs, |fb| {
            Switch {
                label,
                face: PaletteIndex::new(face),
                ink: PaletteIndex::new(ink),
                ring: ring.map(PaletteIndex::new),
                rounded,
                lift,
                bar,
                bar_color: PaletteIndex::new(6),
            }
            .render(fb, Rect::new(2, 2, 60, 24));
        });
    }
}

fn routing(cases: &mut Cases) {
    let cell = |lit, send, text| RouteCell { lit, send, text };
    let cells = [cell(true, 0.0, "ON"), cell(false, 0.6, "60"), cell(false, 0.0, "-"), cell(false, 0.0, "-")];
    let list: Vec<String> = cells
        .iter()
        .map(|c| format!("{{\"lit\":{},\"send\":{},\"text\":{:?}}}", c.lit, c.send, c.text))
        .collect();
    for (name, row, column) in [("first", 0usize, 0usize), ("on a send", 1, 1)] {
        let inputs = format!(
            "{{\"channels\":[\"BD\",\"SD\"],\"columns\":[\"COMP\",\"DELAY\"],\"cells\":[{}],\"cursor\":[{row},{column}],\"name_w\":96}}",
            list.join(",")
        );
        cases.add("routing-grid", name, (300, 100), 0, inputs, |fb| {
            RoutingGrid { channels: &["BD", "SD"], columns: &["COMP", "DELAY"], cells: &cells, cursor: (row, column), name_w: 96 }
                .render(fb, Rect::new(0, 0, 300, 100));
        });
    }
}

fn area(cases: &mut Cases) {
    let tops: Vec<i32> = (0..40).map(|i| 4 + (i - 12i32).abs()).collect();
    let inputs = format!("{{\"x\":4,\"tops\":{tops:?},\"base\":40,\"fill\":12,\"edge\":6}}");
    cases.add("plot-area", "slope", (50, 44), 0, inputs, |fb| {
        PlotArea { x: 4, tops: &tops, base: 40, fill: PaletteIndex::new(12), edge: PaletteIndex::new(6) }.render(fb);
    });
}

fn knobs_json(knobs: &[KnobSpec]) -> String {
    let list: Vec<String> = knobs
        .iter()
        .map(|k| format!("{{\"label\":{:?},\"value\":{},\"value_text\":{:?}}}", k.label, k.value, k.value_text))
        .collect();
    format!("[{}]", list.join(","))
}

fn compressor(cases: &mut Cases) {
    let curve: Vec<f32> = (0..49).map(|i| (i as f32 / 48.0).min(0.6)).collect();
    let knobs = [
        KnobSpec { label: "THRESH", value: 0.6, value_text: "-18DB" },
        KnobSpec { label: "RATIO", value: 0.3, value_text: "4:1" },
        KnobSpec { label: "ATTACK", value: 0.1, value_text: "5MS" },
    ];
    for (name, reduction, reducing, note, focused) in [
        ("reducing", 0.4f32, "REDUCING 9DB", "SIDECHAIN: KEY DUCKS THE COMP TRACKS", 1usize),
        ("off", 0.0, "REDUCING 0DB", "OFF: LOWER THRESH TO START", 0),
    ] {
        let inputs = format!(
            "{{\"curve\":{curve:?},\"threshold\":0.6,\"reduction\":{reduction},\"reducing\":{reducing:?},\"note\":{note:?},\"knobs\":{},\"focused\":{focused},\"pulse\":0}}",
            knobs_json(&knobs)
        );
        cases.add("compressor-page", name, (400, 320), 0, inputs, |fb| {
            CompressorPage { curve: &curve, threshold: 0.6, reduction, reducing, note, knobs: &knobs, focused, pulse: 0.0 }
                .render(fb, Rect::new(0, 0, 400, 320));
        });
    }
}

fn filter(cases: &mut Cases) {
    let curve: Vec<f32> = (0..32).map(|i| if i < 16 { 0.75 } else { 0.75 * (1.0 - (i - 16) as f32 / 16.0) }).collect();
    let knobs = [KnobSpec { label: "CUTOFF", value: 0.5, value_text: "1.2K" }, KnobSpec { label: "RESO", value: 0.2, value_text: "20%" }];
    let tracks = ["BD", "SD", "CH", "OH"];
    let filtered = [false, true, false, true];
    let ticks = [(0.2f32, "100"), (0.65, "2K")];
    let hints = [("Q/E", "TURN"), ("B", "OFF")];
    let backdrop = Rect::new(0, 46, 640, 434);
    for (name, open, track, marker) in [("open", 1.0f32, 1usize, Some(0.55f32)), ("opening", 0.8, 0, None), ("barely", 0.3, 2, None)] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":40,\"y\":56,\"w\":560,\"h\":402}},\"title\":\"FILTER  //  SD\",\"open\":{open},\"backdrop\":{{\"x\":0,\"y\":46,\"w\":640,\"h\":434}},\"tracks\":[\"BD\",\"SD\",\"CH\",\"OH\"],\"track\":{track},\"filtered\":{filtered:?},\"curve\":{curve:?},\"unity\":0.75,\"marker\":{},\"home\":0.7,\"ticks\":[[0.2,\"100\"],[0.65,\"2K\"]],\"knobs\":{},\"focused\":0,\"pulse\":0,\"hints\":[[\"Q/E\",\"TURN\"],[\"B\",\"OFF\"]],\"time\":0}}",
            marker.map_or("null".to_string(), |m| m.to_string()),
            knobs_json(&knobs)
        );
        cases.add("filter-popup", name, (640, 480), 5, inputs, |fb| {
            FilterPopup {
                title: "FILTER  //  SD",
                open,
                backdrop,
                tracks: &tracks,
                track,
                filtered: &filtered,
                curve: &curve,
                unity: 0.75,
                marker,
                home: Some(0.7),
                ticks: &ticks,
                knobs: &knobs,
                focused: 0,
                pulse: 0.0,
                hints: &hints,
                time: 0.0,
            }
            .render(fb, Rect::new(40, 56, 560, 402));
        });
    }
}
