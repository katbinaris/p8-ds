use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::{dial, dials, header, hints, list, option};
use deck_ui::widgets::{BarState, ScreenArranger, SongBar, SongTimeline, TrackName};

const TRACKS: [&str; 10] = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "MONO", "POLY", "GRN3", "GRN4"];
/// Tracks enough to fill the rows of a 720 x 720 screen.
const MORE_TRACKS: [&str; 10] = ["GRN5", "GRN6", "GRN7", "GRN8", "BASS", "LEAD", "PAD", "PERC", "VOX", "FX"];
const LETTERS: [&str; 8] = ["A", "A", "B", "B", "C", "D", "A", "-"];
const HINTS: [(&str, &str); 6] = [("A", "ON/OFF"), ("SEL+L2", "START"), ("SEL+R2", "END"), ("X", "KNOB"), ("B", "EDIT"), ("START", "PLAY")];
const CELLS: [u32; 20] =
    [0x1111, 0x1010, 0x5555, 0, 0, 0, 0x0909, 0xffff, 0, 0, 0x0101, 0, 0x2222, 0x8080, 0x0001, 0x4949, 0x000f, 0x8888, 0, 0x1001];

fn bar(b: &SongBar) -> String {
    format!(
        "{{\"name\":{},\"used\":{},\"playing\":{},\"inside_loop\":{},\"progress\":{},\"steps\":{},\"cells\":{:?},\"cursor_row\":{}}}",
        text(b.name), b.used, b.playing, b.inside_loop, b.progress, b.steps, b.cells, option(b.cursor_row)
    )
}

pub(super) fn add(cases: &mut Cases) {
    let knobs = [
        dial("PATTERN", 0.25, "B", true),
        dial("SWING", 0.0, "0%", false),
        dial("LEVEL", 1.0, "100%", false),
        dial("VOLUME", 0.8, "80%", false),
        dial("TEMPO", 0.3, "120", false),
    ];
    let tabs = ["TRACK // CH", "BAR 03", "SONG"];
    let all: Vec<&str> = TRACKS.iter().chain(&MORE_TRACKS).copied().collect();
    for (size, suffix) in SIZES {
        let names: &[&str] = if suffix.is_empty() { &TRACKS } else { &all };
        for (name, scroll, loop_bars, position, loop_text) in
            [("stopped", 0.0f32, None, None, "NO LOOP"), ("playing a loop", 1.4, Some((2usize, 4usize)), Some(2.3f32), "LOOP 3-5")]
        {
            let inside = |i: usize| loop_bars.map_or(true, |(a, b)| (a..=b).contains(&i));
            let bars: Vec<SongBar> = LETTERS
                .iter()
                .enumerate()
                .map(|(i, &name)| {
                    let playing = position.is_some_and(|p| p as usize == i);
                    SongBar {
                        name,
                        used: name != "-",
                        playing,
                        inside_loop: inside(i),
                        progress: if playing { 0.3 } else { 0.0 },
                        steps: 16,
                        cells: &CELLS[..names.len()],
                        cursor_row: (i == 2).then_some(2),
                    }
                })
                .collect();
            let overview: Vec<BarState> = (0..64)
                .map(|i| match (i < 40, inside(i)) {
                    (false, _) => BarState::Empty,
                    (true, true) => BarState::Used,
                    (true, false) => BarState::Outside,
                })
                .collect();
            let tracks: Vec<TrackName> = names
                .iter()
                .enumerate()
                .map(|(row, &name)| TrackName { name, hit: position.is_some() && row == 0, muted: row == 1 })
                .collect();
            let states = list(overview.iter().map(|b| {
                text(match b {
                    BarState::Empty => "empty",
                    BarState::Used => "used",
                    BarState::Outside => "outside",
                })
            }));
            let (top, top_inputs) = header(5, &["CH", "BAR 03"]);
            let inputs = format!(
                "{{\"header\":{top_inputs},\"overview\":{states},\"timeline\":{{\"bars\":{},\"tracks\":{},\"head\":\"BAR\",\"cursor_row\":2,\"shown\":4,\"scroll\":{scroll},\"loop_bars\":{},\"position\":{},\"name_w\":44}},\"tabs\":{},\"tab\":1,\"loop_text\":{},\"knobs\":{},\"hints\":{},\"time\":0}}",
                list(bars.iter().map(bar)),
                list(tracks.iter().map(|t| format!("{{\"name\":{},\"hit\":{},\"muted\":{}}}", text(t.name), t.hit, t.muted))),
                loop_bars.map_or("null".to_string(), |(a, b)| format!("[{a},{b}]")),
                option(position),
                texts(&tabs),
                text(loop_text),
                dials(&knobs),
                hints(&HINTS),
            );
            let screen = ScreenArranger {
                header: Some(top),
                overview: &overview,
                timeline: SongTimeline { bars: &bars, tracks: &tracks, head: "BAR", cursor_row: 2, shown: 4, scroll, loop_bars, position, name_w: 44 },
                tabs: &tabs,
                tab: 1,
                loop_text,
                knobs: &knobs,
                hints: &HINTS,
                time: 0.0,
            };
            cases.add_screen("screen-arranger", &format!("{name}{suffix}"), size, 0, inputs, |fb, rect| screen.render(fb, rect));
        }
    }
}
