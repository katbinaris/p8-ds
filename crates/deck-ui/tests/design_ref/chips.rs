//! Reference cases for chips, tabs and key switches.

use super::{text, texts, Cases};
use p8_core::PaletteIndex;
use deck_ui::widgets::{Chip, DitherFade, Dot, HintKey, HelpTabs, KeySwitch, KeySwitches, TabRow};
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    // (name, chip name, size, face, ink)
    for (case, name, (w, h), face, ink) in [
        ("lit voice", "GRN1", (60, 22), 6u8, 0u8),
        ("playing voice", "GRN2", (60, 22), 5, 0),
        ("unlit voice", "GRN3", (60, 22), 2, 11),
        ("unlit page", "SOURCE", (72, 22), 2, 4),
        ("held", "SHIFT", (50, 18), 6, 0),
        ("odd spare", "MOD", (45, 23), 5, 0),
    ] {
        let inputs = format!("{{\"rect\":{{\"x\":2,\"y\":2,\"w\":{w},\"h\":{h}}},\"name\":{},\"face\":{face},\"ink\":{ink}}}", text(name));
        cases.add("chip", case, (w + 4, h + 4), 1, inputs, |fb| {
            Chip { name, face: PaletteIndex::new(face), ink: PaletteIndex::new(ink) }.render(fb, Rect::new(2, 2, w, h));
        });
    }
    for (case, names, active) in [
        ("first", &["TRACK", "STEP", "KEY"][..], 0usize),
        ("last", &["DELAY", "REVERB"][..], 1),
        ("none lit", &["ONE"][..], 9),
    ] {
        let inputs = format!("{{\"x\":2,\"y\":2,\"names\":{},\"active\":{active}}}", texts(names));
        cases.add("tab-row", case, (240, 22), 0, inputs, |fb| TabRow { names, active }.render(fb, 2, 2));
    }
    for (case, active) in [("screen", 0usize), ("every", 1), ("settings", 2)] {
        let names = ["GRANULAR", "EVERY SCREEN", "SETTINGS"];
        let inputs = format!("{{\"rect\":{{\"x\":2,\"y\":2,\"w\":544,\"h\":22}},\"names\":{},\"active\":{active}}}", texts(&names));
        cases.add("help-tabs", case, (550, 26), 0, inputs, |fb| {
            HelpTabs { names: &names, active }.render(fb, Rect::new(2, 2, 544, 22));
        });
    }
    for (case, legend) in [("round", "A"), ("round lower", "1"), ("wide", "D-PAD"), ("two", "L2")] {
        let inputs = format!("{{\"x\":3,\"y\":2,\"legend\":{}}}", text(legend));
        cases.add("hint-key", case, (60, 24), 5, inputs, |fb| HintKey { legend }.render(fb, 3, 2));
    }
    for (case, from_right, w) in [("left", false, 88), ("right", true, 88), ("short", true, 31)] {
        let inputs = format!("{{\"rect\":{{\"x\":2,\"y\":2,\"w\":{w},\"h\":20}},\"color\":0,\"from_right\":{from_right}}}");
        cases.add("dither-fade", case, (92, 24), 5, inputs, |fb| {
            DitherFade { color: PaletteIndex::new(0), from_right }.render(fb, Rect::new(2, 2, w, 20));
        });
    }
    for (case, radius, color) in [("record", 4.5f32, 5u8), ("small", 3.0, 6)] {
        let inputs = format!("{{\"x\":8,\"y\":8,\"radius\":{radius},\"color\":{color}}}");
        cases.add("dot", case, (16, 16), 14, inputs, |fb| Dot { radius, color: PaletteIndex::new(color) }.render(fb, (8, 8)));
    }
    for (case, source, source_ink, mode) in [("built in", "SHAPE", 6u8, "PAD"), ("file loaded", "WAV FILE", 3, "GLITCH")] {
        let switches = format!(
            "[{{\"key\":\"B\",\"name\":{},\"ink\":{source_ink}}},{{\"key\":\"Y\",\"name\":{},\"ink\":6}}]",
            text(source),
            text(mode)
        );
        let inputs = format!("{{\"x\":296,\"y\":2,\"switches\":{switches}}}");
        cases.add("grain-switches", case, (300, 18), 1, inputs, |fb| {
            let source = KeySwitch { key: "B", name: source, ink: PaletteIndex::new(source_ink) };
            let mode = KeySwitch { key: "Y", name: mode, ink: PaletteIndex::new(6) };
            KeySwitches { switches: &[source, mode] }.render(fb, 296, 2);
        });
    }
}
