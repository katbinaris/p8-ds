//! Reference cases for the arranger's parts.

use super::Cases;
use p8_core::PaletteIndex;
use deck_ui::widgets::{BarCell, BarState, LoopBracket, SongBar, SongOverview, SongTimeline, TrackName};
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    for (name, marks, done) in [("bare", None, 0i32), ("marks", Some(0x8125u32), 0), ("half played", Some(0x8125), 8)] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":2,\"y\":2,\"w\":70,\"h\":19}},\"face\":5,\"marks\":{},\"steps\":16,\"step_w\":4,\"done\":{done}}}",
            marks.map_or("null".to_string(), |m| m.to_string())
        );
        cases.add("bar-cell", name, (76, 24), 0, inputs, |fb| {
            BarCell { face: PaletteIndex::new(5), marks, steps: 16, step_w: 4, done }.render(fb, Rect::new(2, 2, 70, 19));
        });
    }
    for (name, out) in [("start", 0i32), ("end", -9)] {
        let inputs = format!("{{\"rect\":{{\"x\":12,\"y\":2,\"w\":3,\"h\":30}},\"color\":6,\"out\":{out}}}");
        cases.add("loop-bracket", name, (30, 36), 0, inputs, |fb| {
            LoopBracket { color: PaletteIndex::new(6), out }.render(fb, Rect::new(12, 2, 3, 30));
        });
    }
    bars(cases);
    overview(cases);
}

const CELLS: [u32; 3] = [0x1111, 0, 0x8421];

fn bar(name: &'static str, used: bool, playing: bool, inside_loop: bool, progress: f32, cursor_row: Option<usize>) -> SongBar<'static> {
    SongBar { name, used, playing, inside_loop, progress, steps: 16, cells: &CELLS, cursor_row }
}

fn fields(b: &SongBar) -> String {
    format!(
        "\"name\":{:?},\"used\":{},\"playing\":{},\"inside_loop\":{},\"progress\":{},\"steps\":{},\"cells\":{:?},\"cursor_row\":{}",
        b.name, b.used, b.playing, b.inside_loop, b.progress, b.steps, b.cells,
        b.cursor_row.map_or("null".to_string(), |r| r.to_string())
    )
}

fn bars(cases: &mut Cases) {
    let all = [
        ("used", bar("A", true, false, true, 0.0, None)),
        ("cursor", bar("B", true, false, true, 0.0, Some(2))),
        ("playing", bar("C", true, true, true, 0.5, None)),
        ("outside", bar("A", true, false, false, 0.0, None)),
        ("end", bar("-", false, false, true, 0.0, None)),
    ];
    for (name, b) in &all {
        let inputs = format!("{{\"rect\":{{\"x\":0,\"y\":0,\"w\":76,\"h\":93}},{}}}", fields(b));
        cases.add("song-bar", name, (76, 96), 0, inputs, |fb| b.render(fb, Rect::new(0, 0, 76, 93)));
    }
    let song = [
        bar("A", true, false, false, 0.0, None),
        bar("B", true, true, true, 0.3, None),
        bar("C", true, false, true, 0.0, Some(0)),
        bar("-", false, false, false, 0.0, None),
    ];
    let tracks = [
        TrackName { name: "BD", hit: true, muted: false },
        TrackName { name: "SD", hit: false, muted: true },
        TrackName { name: "CH", hit: false, muted: false },
    ];
    let list: Vec<String> = song.iter().map(|b| format!("{{{}}}", fields(b))).collect();
    let names: Vec<String> =
        tracks.iter().map(|t| format!("{{\"name\":{:?},\"hit\":{},\"muted\":{}}}", t.name, t.hit, t.muted)).collect();
    for (name, scroll, loop_bars, position) in [("stopped", 0.0f32, None, None), ("playing a loop", 0.6, Some((1usize, 2usize)), Some(1.3f32))] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":4,\"w\":260,\"h\":93}},\"bars\":[{}],\"tracks\":[{}],\"head\":\"BAR\",\"cursor_row\":2,\"shown\":3,\"scroll\":{scroll},\"loop_bars\":{},\"position\":{},\"name_w\":44}}",
            list.join(","),
            names.join(","),
            loop_bars.map_or("null".to_string(), |(a, b)| format!("[{a},{b}]")),
            position.map_or("null".to_string(), |p: f32| p.to_string())
        );
        cases.add("song-timeline", name, (264, 100), 0, inputs, |fb| {
            SongTimeline { bars: &song, tracks: &tracks, head: "BAR", cursor_row: 2, shown: 3, scroll, loop_bars, position, name_w: 44 }
                .render(fb, Rect::new(0, 4, 260, 93));
        });
    }
}

fn overview(cases: &mut Cases) {
    let bars = [BarState::Used, BarState::Used, BarState::Outside, BarState::Empty, BarState::Used, BarState::Empty];
    let names = "[\"used\",\"used\",\"outside\",\"empty\",\"used\",\"empty\"]";
    for (name, first, position) in [("stopped", 0.0f32, None), ("playing", 1.5, Some(2.25f32))] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":120,\"h\":12}},\"bars\":{names},\"first\":{first},\"shown\":3,\"position\":{}}}",
            position.map_or("null".to_string(), |p: f32| p.to_string())
        );
        cases.add("song-overview", name, (120, 14), 0, inputs, |fb| {
            SongOverview { bars: &bars, first, shown: 3, position }.render(fb, Rect::new(0, 0, 120, 12));
        });
    }
}
