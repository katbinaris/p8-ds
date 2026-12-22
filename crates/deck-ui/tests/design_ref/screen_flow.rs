use super::super::sized::SIZES;
use super::super::{text, Cases};
use super::{header, hints, list};
use deck_ui::widgets::{FlowMap, Group, ScreenFlow, Source};

const NAMES: [&str; 10] = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "GRN3", "GRN4", "MONO", "POLY"];
const HINTS: [(&str, &str); 3] = [("START", "PLAY"), ("L1/R1", "VIEW"), ("SEL+B", "HELP")];

pub(super) fn add(cases: &mut Cases) {
    let groups = [
        Group { name: "DRUMS", detail: "3 FILTERED", active: true },
        Group { name: "GRAINS", detail: "NO FILTERS", active: false },
        Group { name: "SYNTHS", detail: "2 FILTERED", active: true },
    ];
    let kind = |i: usize| match i {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    };
    for (name, lit, returns, level, time) in [
        ("silent", None, &[("DELAY", "1 TRACK"), ("REVERB", "4 TRACKS")][..], 0.0f32, 0.0f32),
        ("playing", Some([0usize, 2, 8]), &[("DELAY", "1 TRACK"), ("REVERB", "4 TRACKS")][..], 0.7, 0.35),
    ] {
        let sources: Vec<Source> = NAMES
            .iter()
            .enumerate()
            .map(|(i, &name)| Source { name, group: kind(i), lit: lit.is_some_and(|l| l.contains(&i)) })
            .collect();
        let sources_json = list(sources.iter().map(|s| format!("{{\"name\":{},\"group\":{},\"lit\":{}}}", text(s.name), s.group, s.lit)));
        let groups_json = list(groups.iter().map(|g| format!("{{\"name\":{},\"detail\":{},\"active\":{}}}", text(g.name), text(g.detail), g.active)));
        let returns_json = list(returns.iter().map(|r| format!("[{},{}]", text(r.0), text(r.1))));
        let (top, top_inputs) = header(7, &["FLOW"]);
        let inputs = format!(
            "{{\"header\":{top_inputs},\"map\":{{\"out_label\":\"OUT\",\"sources\":{sources_json},\"groups\":{groups_json},\"returns\":{returns_json},\"level\":{level},\"time\":{time}}},\"hints\":{},\"time\":{time}}}",
            hints(&HINTS)
        );
        let screen = ScreenFlow {
            header: Some(top),
            map: FlowMap { out_label: "OUT", sources: &sources, groups: &groups, returns, level, time },
            hints: &HINTS,
            time,
        };
        for (size, suffix) in SIZES {
            cases.add_screen("screen-flow", &format!("{name}{suffix}"), size, 0, inputs.clone(), |fb, rect| screen.render(fb, rect));
        }
    }
}
