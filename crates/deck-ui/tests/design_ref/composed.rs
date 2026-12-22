//! Reference cases for the states of the sequencer and the signal path, and of their atoms.

use super::Cases;
use deck_ui::widgets::{FlowMap, Group, LevelMeter, NodeBox, NodeKind, RowLabel, SignalWire, Source, StepCell, StepMatrix, TieBar};
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    sequencer_atoms(cases);
    matrix_states(cases);
    flow_atoms(cases);
    flow_states(cases);
}

fn sequencer_atoms(cases: &mut Cases) {
    // (name, on, playing, muted, alternate, pulse)
    for (name, on, playing, muted, alternate, pulse) in [
        ("off", false, false, false, false, 0.0f32),
        ("off, other group", false, false, false, true, 0.0),
        ("off under the playhead", false, true, false, true, 0.0),
        ("on", true, false, false, false, 0.0),
        ("playing", true, true, false, false, 0.0),
        ("playing, low flash", true, true, false, false, 0.3),
        ("playing, high flash", true, true, false, false, 1.0),
        ("muted", true, false, true, false, 0.0),
        ("muted under the playhead", true, true, true, false, 1.0),
    ] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":6,\"y\":6,\"w\":20,\"h\":20}},\"on\":{on},\"playing\":{playing},\"muted\":{muted},\"alternate\":{alternate},\"pulse\":{pulse}}}"
        );
        cases.add("step-cell", name, (32, 32), 0, inputs, |fb| {
            StepCell { on, playing, muted, alternate, pulse }.render(fb, Rect::new(6, 6, 20, 20));
        });
    }
    for (name, muted, playing) in [("held", false, false), ("playing", false, true), ("muted", true, true)] {
        let inputs = format!("{{\"rect\":{{\"x\":2,\"y\":2,\"w\":26,\"h\":8}},\"muted\":{muted},\"playing\":{playing}}}");
        cases.add("tie-bar", name, (30, 12), 0, inputs, |fb| TieBar { muted, playing }.render(fb, Rect::new(2, 2, 26, 8)));
    }
    for (name, selected, muted, sounding, h) in [
        ("rest", false, false, false, 25),
        ("selected", true, false, false, 25),
        ("muted", false, true, false, 25),
        ("selected and muted", true, true, false, 25),
        ("sounding", true, false, true, 25),
        ("small", false, false, false, 14),
    ] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":2,\"y\":2,\"w\":40,\"h\":{h}}},\"text\":\"GRN1\",\"selected\":{selected},\"muted\":{muted},\"sounding\":{sounding}}}"
        );
        cases.add("row-label", name, (44, h + 4), 0, inputs, |fb| {
            RowLabel { text: "GRN1", selected, muted, sounding }.render(fb, Rect::new(2, 2, 40, h));
        });
    }
}

fn point(p: Option<(f32, f32)>) -> String {
    p.map_or("null".to_string(), |c| format!("[{},{}]", c.0, c.1))
}

fn matrix_states(cases: &mut Cases) {
    let labels = ["BD", "SD", "CH", "OH"];
    let active: Vec<bool> = (0..64).map(|i| i % 4 == 0 || i == 17 || i == 34).collect();
    let lengths: Vec<u8> = (0..64).map(|i| if i == 17 { 3 } else if i == 60 { 6 } else { 0 }).collect();
    // (name, playhead, muted rows, cursor, gliding cursor, pulse, height)
    type Case = (&'static str, usize, u32, (usize, usize), Option<(f32, f32)>, f32, i32);
    let all: [Case; 6] = [
        ("sounding, no flash", 0, 0b100, (0, 0), Some((0.0, 0.0)), 0.0, 100),
        ("sounding, low flash", 0, 0, (1, 0), None, 0.3, 100),
        ("first column, high flash, muted cursor row", 0, 0b100, (2, 0), Some((2.0, 0.0)), 1.0, 100),
        ("tail under the playhead", 2, 0, (3, 2), Some((3.0, 2.0)), 0.6, 100),
        ("muted tail under the playhead", 2, 0b10, (0, 2), None, 0.6, 100),
        ("small rows", 0, 0b100, (1, 1), Some((1.0, 1.0)), 0.8, 56),
    ];
    for (name, playhead, muted_rows, cursor, cursor_at, pulse, h) in all {
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":420,\"h\":{h}}},\"row_labels\":{labels:?},\"rows\":4,\"cols\":16,\"active_cells\":{active:?},\"playhead_col\":{playhead},\"cursor\":[{},{}],\"lengths\":{lengths:?},\"muted_rows\":{muted_rows},\"cursor_at\":{},\"pulse\":{pulse}}}",
            cursor.0,
            cursor.1,
            point(cursor_at)
        );
        cases.add("step-matrix", name, (424, h + 4), 0, inputs, |fb| {
            StepMatrix {
                row_labels: &labels, rows: 4, cols: 16, active_cells: &active, playhead_col: playhead, cursor,
                lengths: &lengths, muted_rows, cursor_at, pulse,
            }
            .render(fb, Rect::new(0, 0, 420, h));
        });
    }
}

fn flow_atoms(cases: &mut Cases) {
    for (name, kind, kind_name, text, detail, lit, w, h) in [
        ("chip", NodeKind::Chip, "chip", "GRN1", "", false, 88, 31),
        ("chip lit", NodeKind::Chip, "chip", "GRN1", "", true, 88, 31),
        ("block", NodeKind::Block, "block", "DRUMS", "NO FILTERS", false, 176, 80),
        ("block lit", NodeKind::Block, "block", "DELAY", "2 TRACKS", true, 176, 52),
        ("titled", NodeKind::Titled, "titled", "OUT", "", false, 132, 90),
    ] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":2,\"y\":2,\"w\":{w},\"h\":{h}}},\"kind\":\"{kind_name}\",\"name\":\"{text}\",\"detail\":\"{detail}\",\"lit\":{lit}}}"
        );
        cases.add("node-box", name, (w + 4, h + 4), 0, inputs, |fb| {
            NodeBox { kind, name: text, detail, lit }.render(fb, Rect::new(2, 2, w, h));
        });
    }
    for (name, from, to, live, phase) in [
        ("idle, falling", (2, 4), (88, 56), false, 0),
        ("live, rising", (2, 56), (88, 4), true, 0),
        ("live, later phase", (2, 56), (88, 4), true, 7),
        ("live, level", (2, 30), (88, 30), true, 3),
    ] {
        let inputs = format!(
            "{{\"from\":[{},{}],\"to\":[{},{}],\"live\":{live},\"phase\":{phase}}}",
            from.0, from.1, to.0, to.1
        );
        cases.add("signal-wire", name, (92, 60), 0, inputs, |fb| SignalWire { from, to, live, phase }.render(fb));
    }
    for level in [0.0f32, 0.5, 0.95, 1.0] {
        let inputs = format!("{{\"rect\":{{\"x\":2,\"y\":2,\"w\":92,\"h\":178}},\"level\":{level}}}");
        cases.add("level-meter", &format!("level {level}"), (96, 182), 8, inputs, |fb| {
            LevelMeter { level }.render(fb, Rect::new(2, 2, 92, 178));
        });
    }
}

fn flow_states(cases: &mut Cases) {
    let names = ["BD", "SD", "CH", "OH", "GRN1", "GRN2"];
    let groups = [
        Group { name: "DRUMS", detail: "4 FILTERED", active: true },
        Group { name: "GRAINS", detail: "NO FILTERS", active: false },
    ];
    for (name, lit, returns, level, time) in [
        ("silent, one return", false, &[("DELAY", "0 TRACKS")][..], 0.5f32, 0.2f32),
        ("all lit, full meter, no returns", true, &[][..], 1.0, 0.45),
    ] {
        let sources: Vec<Source> = names.iter().enumerate().map(|(i, &name)| Source { name, group: i / 3, lit }).collect();
        let s: Vec<String> = sources.iter().map(|s| format!("{{\"name\":{:?},\"group\":{},\"lit\":{}}}", s.name, s.group, s.lit)).collect();
        let g: Vec<String> = groups.iter().map(|g| format!("{{\"name\":{:?},\"detail\":{:?},\"active\":{}}}", g.name, g.detail, g.active)).collect();
        let r: Vec<[&str; 2]> = returns.iter().map(|r| [r.0, r.1]).collect();
        let inputs = format!("{{\"out_label\":\"OUT\",\"sources\":[{}],\"groups\":[{}],\"returns\":{r:?},\"level\":{level},\"time\":{time}}}", s.join(","), g.join(","));
        cases.add("flow-map", name, (624, 400), 0, inputs, |fb| {
            FlowMap { out_label: "OUT", sources: &sources, groups: &groups, returns, level, time }.render(fb, Rect::new(0, 0, 624, 400));
        });
    }
}
