//! Reference cases for the other shared widgets.

use super::Cases;
use p8_core::PaletteIndex;
use deck_ui::draw::focus_ring;
use deck_ui::widgets::motion_trace::{CurveLane, KnobTrace, TraceMark};
use deck_ui::widgets::note_bar::{BarNote, HeldNote, NoteBar};
use deck_ui::widgets::{
    tall_key_cap, ChannelStrip, EnvelopeCurve, FlowMap, Group, ModGrid, PadLegend, Popover, ResponsePlot, Source,
    StepMatrix, StripPart, SurfaceStrip, TransferPlot,
};
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    small(cases);
    strips_and_boxes(cases);
    grids(cases);
    plots(cases);
    flow(cases);
}

fn at(w: i32, h: i32) -> Rect {
    Rect::new(0, 0, w, h)
}

fn small(cases: &mut Cases) {
    for color in [6u8, 15] {
        let inputs = format!("{{\"rect\":{{\"x\":4,\"y\":4,\"w\":40,\"h\":22}},\"color\":{color}}}");
        cases.add("focus-ring", &format!("colour {color}"), (48, 30), 2, inputs, |fb| {
            focus_ring(fb, Rect::new(4, 4, 40, 22), PaletteIndex::new(color));
        });
    }
    for legend in ["A", "SEL+L2"] {
        let inputs = format!("{{\"x\":2,\"y\":2,\"legend\":{legend:?}}}");
        cases.add("key-cap-tall", legend, (72, 26), 1, inputs, |fb| tall_key_cap(fb, 2, 2, legend));
    }
    for (kind, mark) in [("motion", TraceMark::Motion), ("rec", TraceMark::Rec), ("erase", TraceMark::Erase)] {
        let inputs = format!("{{\"kind\":\"{kind}\",\"x\":8,\"y\":8}}");
        cases.add("trace-mark", kind, (18, 18), 0, inputs, |fb| mark.render(fb, (8, 8)));
    }
    let values: Vec<f32> = (0..64).map(|i| ((i as f32 * 0.21).sin() + 1.0) / 2.0).collect();
    for (name, head, recording, erased) in
        [("still", None, false, 0u64), ("playing", Some(20), false, 0), ("recording", Some(40), true, 0), ("erasing", Some(9), false, 0xFF00)]
    {
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":90,\"h\":22}},\"values\":{values:?},\"head\":{},\"recording\":{recording},\"erased\":{erased}}}",
            head.map_or("null".to_string(), |h: usize| h.to_string())
        );
        cases.add("knob-trace", name, (90, 24), 0, inputs, |fb| {
            KnobTrace { values: &values, head, recording, erased }.render(fb, at(90, 22));
        });
    }
}

fn strips_and_boxes(cases: &mut Cases) {
    for (name, level, pan, has_pan, muted, soloed, focus) in [
        ("rest", 0.7f32, 0.5f32, true, false, false, None),
        ("level focused", 0.4, 0.2, true, false, true, Some((StripPart::Level, "level"))),
        ("muted", 0.9, 0.8, true, true, false, Some((StripPart::Mute, "mute"))),
        ("no pan", 0.0, 0.5, false, false, false, Some((StripPart::Solo, "solo"))),
    ] {
        let inputs = format!(
            "{{\"pan_label\":\"PAN\",\"mute_label\":\"M\",\"solo_label\":\"S\",\"name\":\"GRN1\",\"level\":{level},\"level_text\":\"70\",\"pan\":{pan},\"pan_text\":\"C\",\"has_pan\":{has_pan},\"muted\":{muted},\"soloed\":{soloed},\"focus\":{}}}",
            focus.map_or("null".to_string(), |f: (StripPart, &str)| format!("\"{}\"", f.1))
        );
        cases.add("channel-strip", name, (64, 400), 0, inputs, |fb| {
            ChannelStrip {
                pan_label: "PAN",
                mute_label: "M",
                solo_label: "S",
                name: "GRN1", level, level_text: "70", pan, pan_text: "C", has_pan, muted, soloed,
                focus: focus.map(|f| f.0),
            }
            .render(fb, at(64, 400));
        });
    }
    for fraction in [0.0f32, 0.63, 1.0, 1.5, -0.5] {
        let inputs = format!("{{\"x\":2,\"y\":2,\"title\":\"TEMPO  BPM\",\"value\":\"128\",\"fraction\":{fraction},\"hint\":\"ENCODER 1 BPM\"}}");
        cases.add("popover", &format!("at {fraction}"), (264, 120), 5, inputs, |fb| {
            Popover { title: "TEMPO  BPM", value: "128", fraction, hint: "ENCODER 1 BPM" }.render(fb, 2, 2);
        });
    }
    for (name, link, held, flash) in [("linked", "=MAIN", &["GROUP", "SHIFT"][..], "PLAY"), ("idle", "MIXER", &[][..], "")] {
        let inputs = format!("{{\"name\":\"MIKRO\",\"link\":{link:?},\"held\":{held:?},\"flash\":{flash:?},\"pads\":\"KEYS C MIN\"}}");
        cases.add("surface-strip", name, (640, 22), 5, inputs, |fb| {
            SurfaceStrip { name: "MIKRO", link, held, flash, pads: "KEYS C MIN" }.render(fb, at(640, 22));
        });
    }
    let cells: Vec<String> = (1..=14).map(|n| format!("PAD {n}")).collect();
    for hit in [None, Some(5usize)] {
        let inputs = format!(
            "{{\"x\":0,\"y\":0,\"title\":\"PADS: GROUP\",\"cells\":{cells:?},\"hit\":{}}}",
            hit.map_or("null".to_string(), |h| h.to_string())
        );
        cases.add("pad-legend", if hit.is_some() { "hit" } else { "rest" }, (263, 85), 5, inputs, |fb| {
            PadLegend { title: "PADS: GROUP", cells: &cells, hit }.render(fb, 0, 0);
        });
    }
}

fn grids(cases: &mut Cases) {
    let labels = ["BD", "SD", "CH", "OH"];
    let active: Vec<bool> = (0..64).map(|i| i % 4 == 0 || i == 17 || i == 34).collect();
    let lengths: Vec<u8> = (0..64).map(|i| if i == 17 { 3 } else if i == 60 { 6 } else { 0 }).collect();
    for (name, names, playhead, muted_rows, cursor_at, pulse, h) in [
        ("edited", &labels[..], 8usize, 0b100u32, Some((1.0f32, 1.0f32)), 1.0f32, 100),
        ("gliding", &labels[..], 17, 0, Some((0.5, 2.3)), 0.3, 100),
        ("shown only", &[][..], 9999, 0, None, 0.0, 56),
    ] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":420,\"h\":{h}}},\"row_labels\":{names:?},\"rows\":4,\"cols\":16,\"active_cells\":{active:?},\"playhead_col\":{playhead},\"cursor\":[1,1],\"lengths\":{lengths:?},\"muted_rows\":{muted_rows},\"cursor_at\":{},\"pulse\":{pulse}}}",
            cursor_at.map_or("null".to_string(), |c: (f32, f32)| format!("[{},{}]", c.0, c.1))
        );
        cases.add("step-matrix", name, (424, h + 4), 0, inputs, |fb| {
            StepMatrix {
                row_labels: names, rows: 4, cols: 16, active_cells: &active, playhead_col: playhead, cursor: (1, 1),
                lengths: &lengths, muted_rows, cursor_at, pulse,
            }
            .render(fb, at(420, h));
        });
    }
    let slide: Vec<i8> = (0..16).map(|i| [0, 24, -24, 12, 60, -60, 0, 8][i % 8]).collect();
    let flat = vec![0i8; 16];
    for (name, playhead) in [("stopped", None), ("playing", Some(4usize))] {
        let inputs = format!(
            "{{\"names\":[\"SLIDE\",\"MOD\"],\"values\":[{slide:?},{flat:?}],\"range\":48,\"cursor\":[0,2],\"playhead\":{}}}",
            playhead.map_or("null".to_string(), |p| p.to_string())
        );
        cases.add("mod-grid", name, (400, 56), 0, inputs, |fb| {
            ModGrid { names: &["SLIDE", "MOD"], values: &[&slide, &flat], range: 48, cursor: (0, 2), playhead }
                .render(fb, at(400, 56));
        });
    }
}

fn plots(cases: &mut Cases) {
    let lane: Vec<i8> = (0..64).map(|i| ((i as f32 * 0.19).sin() * 70.0) as i8).collect();
    let flat = vec![0i8; 64];
    for (name, values, dimmed, head, marked, recording) in [
        ("curve", &lane, false, Some(21usize), 0u64, false),
        ("recording", &lane, false, Some(40), 0xF0_0000, true),
        ("flat", &flat, true, None, 0, false),
    ] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":400,\"h\":38}},\"name\":\"CUTOFF\",\"dimmed\":{dimmed},\"name_width\":80,\"columns\":16,\"values\":{values:?},\"head\":{},\"marked\":{marked},\"recording\":{recording}}}",
            head.map_or("null".to_string(), |h| h.to_string())
        );
        cases.add("curve-lane", name, (400, 40), 0, inputs, |fb| {
            CurveLane { name: "CUTOFF", dimmed, name_w: 80, columns: 16, values, head, marked, recording }.render(fb, at(400, 38));
        });
    }
    for (name, a, d, s, r) in [("usual", 0.1f32, 0.2f32, 0.6f32, 0.3f32), ("sharp", 0.0, 0.05, 1.0, 0.0)] {
        let inputs = format!("{{\"attack\":{a},\"decay\":{d},\"sustain\":{s},\"release\":{r}}}");
        cases.add("envelope-curve", name, (120, 50), 0, inputs, |fb| {
            EnvelopeCurve { attack: a, decay: d, sustain: s, release: r }.render(fb, at(120, 50));
        });
    }
    let curve: Vec<f32> = (0..32).map(|i| if i < 16 { 0.75 } else { 0.75 * (1.0 - (i - 16) as f32 / 16.0) }).collect();
    let ticks = [(0.2f32, "100"), (0.45, "500"), (0.65, "2K"), (0.85, "8K")];
    for (name, marker, home) in [("filtering", Some(0.55f32), Some(0.7f32)), ("off", None, None)] {
        let list: Vec<String> = ticks.iter().map(|t| format!("[{},{:?}]", t.0, t.1)).collect();
        let inputs = format!(
            "{{\"curve\":{curve:?},\"unity\":0.75,\"marker\":{},\"home\":{},\"ticks\":[{}]}}",
            marker.map_or("null".to_string(), |m| m.to_string()),
            home.map_or("null".to_string(), |m| m.to_string()),
            list.join(",")
        );
        cases.add("response-plot", name, (260, 100), 0, inputs, |fb| {
            ResponsePlot { curve: &curve, unity: 0.75, marker, home, ticks: &ticks }.render(fb, at(260, 100));
        });
    }
    let transfer: Vec<f32> = (0..49).map(|i| { let x = i as f32 / 48.0; if x > 0.5 { 0.5 + (x - 0.5) / 4.0 } else { x } }).collect();
    for (name, threshold, reduction) in [("reducing", 0.5f32, 0.4f32), ("idle", 1.0, 0.0)] {
        let inputs = format!("{{\"curve\":{transfer:?},\"threshold\":{threshold},\"reduction\":{reduction}}}");
        cases.add("transfer-plot", name, (200, 120), 0, inputs, |fb| {
            TransferPlot { curve: &transfer, threshold, reduction }.render(fb, at(200, 120));
        });
    }
    let held = [HeldNote { name: "C3", level: 0.9 }, HeldNote { name: "G#3", level: 0.4 }];
    let notes: Vec<BarNote> = (0..8)
        .map(|i| BarNote { start: i as f32 / 8.0, length: 0.09, height: (i % 4) as f32 / 3.0, level: 0.3 + i as f32 / 12.0, lit: i == 2 })
        .collect();
    for (name, shown) in [("playing", &notes[..]), ("empty", &notes[..0])] {
        let h: Vec<String> = held.iter().map(|n| format!("{{\"name\":{:?},\"level\":{}}}", n.name, n.level)).collect();
        let n: Vec<String> = shown
            .iter()
            .map(|n| format!("{{\"start\":{},\"length\":{},\"height\":{},\"level\":{},\"lit\":{}}}", n.start, n.length, n.height, n.level, n.lit))
            .collect();
        let inputs = format!("{{\"held\":[{}],\"notes\":[{}],\"beats\":4,\"held_label\":\"HELD\",\"empty\":\"HOLD PADS TO PLAY\"}}", h.join(","), n.join(","));
        cases.add("note-bar", name, (400, 140), 0, inputs, |fb| {
            NoteBar { held: &held, notes: shown, beats: 4, held_label: "HELD", empty: "HOLD PADS TO PLAY" }.render(fb, at(400, 140));
        });
    }
}

fn flow(cases: &mut Cases) {
    let sources: Vec<Source> = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "MONO", "POLY"]
        .iter()
        .enumerate()
        .map(|(i, name)| Source { name, group: i / 3, lit: i % 3 == 0 })
        .collect();
    let groups = [
        Group { name: "DRUMS", detail: "NO FILTERS", active: false },
        Group { name: "GRAINS", detail: "1 FILTERED", active: true },
        Group { name: "SYNTHS", detail: "NO FILTERS", active: false },
    ];
    let returns = [("DELAY", "2 TRACKS"), ("REVERB", "1 TRACK")];
    for (name, level, time) in [("quiet", 0.0f32, 0.0f32), ("loud", 0.95, 1.35)] {
        let s: Vec<String> = sources.iter().map(|s| format!("{{\"name\":{:?},\"group\":{},\"lit\":{}}}", s.name, s.group, s.lit)).collect();
        let g: Vec<String> = groups.iter().map(|g| format!("{{\"name\":{:?},\"detail\":{:?},\"active\":{}}}", g.name, g.detail, g.active)).collect();
        let r: Vec<[&str; 2]> = returns.iter().map(|r| [r.0, r.1]).collect();
        let inputs = format!("{{\"out_label\":\"OUT\",\"sources\":[{}],\"groups\":[{}],\"returns\":{r:?},\"level\":{level},\"time\":{time}}}", s.join(","), g.join(","));
        cases.add("flow-map", name, (624, 400), 0, inputs, |fb| {
            FlowMap { out_label: "OUT", sources: &sources, groups: &groups, returns: &returns, level, time }.render(fb, at(624, 400));
        });
    }
}
