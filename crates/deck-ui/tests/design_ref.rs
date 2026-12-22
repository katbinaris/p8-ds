//! The reference side of the design system's drawing test (`design/README.md`): the font and
//! palettes another renderer needs, and pictures of parts as the Rust widgets draw them.
//! `design/tools/compare.py` draws the same cases from `design/recipes/` and compares.

#[path = "design_ref/arrange.rs"]
mod arrange;
#[path = "design_ref/blocks.rs"]
mod blocks;
#[path = "design_ref/boot.rs"]
mod boot;
#[path = "design_ref/chips.rs"]
mod chips;
#[path = "design_ref/cloud.rs"]
mod cloud;
#[path = "design_ref/composed.rs"]
mod composed;
#[path = "design_ref/deck.rs"]
mod deck;
#[path = "design_ref/drums.rs"]
mod drums;
#[path = "design_ref/groups.rs"]
mod groups;
#[path = "design_ref/lists.rs"]
mod lists;
#[path = "design_ref/mixing.rs"]
mod mixing;
#[path = "design_ref/notes.rs"]
mod notes;
#[path = "design_ref/parts.rs"]
mod parts;
#[path = "design_ref/pictures.rs"]
mod pictures;
#[path = "design_ref/screens.rs"]
mod screens;
#[path = "design_ref/sized.rs"]
mod sized;
#[path = "design_ref/sound.rs"]
mod sound;

use p8_core::{PALETTE_RETRO_CREAM, PALETTE_RETRO_GREY};
use deck_ui::font::glyph_bitmap;
use deck_ui::widgets::{key_cap, Badge, BadgeStyle, NavBar, RotaryDial, NAV_H};
use deck_ui::{IndexedFramebuffer, Rect};
use std::cell::Cell;
use std::path::Path;

fn portable_data() -> String {
    let glyphs: Vec<String> = (32u8..127)
        .map(|c| format!("    \"{c}\": {:?}", glyph_bitmap(c as char)))
        .collect();
    let palette = |lut: &[[u8; 4]; 16]| {
        let colours: Vec<String> = lut.iter().map(|c| format!("[{}, {}, {}]", c[0], c[1], c[2])).collect();
        format!("[{}]", colours.join(", "))
    };
    format!(
        "{{\n  \"glyphs\": {{\n{}\n  }},\n  \"palettes\": {{\n    \"grey\": {},\n    \"cream\": {}\n  }}\n}}\n",
        glyphs.join(",\n"),
        palette(&PALETTE_RETRO_GREY),
        palette(&PALETTE_RETRO_CREAM)
    )
}

fn design() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design")
}

#[test]
fn the_exported_font_and_palettes_match_the_code() {
    let file = design().join("tokens/render-data.json");
    if std::env::var_os("DESIGN_WRITE").is_some() {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, portable_data()).unwrap();
    }
    let found = std::fs::read_to_string(&file).unwrap_or_default();
    assert!(found == portable_data(), "run design/tools/compare.py --write to refresh design/tokens/render-data.json");
}

fn themes() -> [(&'static str, p8_core::ColorLut); 2] {
    [("grey", PALETTE_RETRO_GREY), ("cream", PALETTE_RETRO_CREAM)]
}

fn text(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn texts(list: &[&str]) -> String {
    format!("[{}]", list.iter().map(|s| text(s)).collect::<Vec<_>>().join(","))
}

struct Cases(Vec<String>);

/// The content rectangle a group handed back while drawing a case.
#[derive(Default)]
struct Slot(Cell<Option<Rect>>);

impl Cases {
    /// Draws one case in both themes, on the ground colour given, and keeps its pixels.
    fn add(&mut self, part: &str, name: &str, size: (i32, i32), ground: u8, inputs: String, draw: impl Fn(&mut IndexedFramebuffer)) {
        self.add_group(part, name, size, ground, inputs, |fb, _| draw(fb));
    }

    fn add_group(&mut self, part: &str, name: &str, size: (i32, i32), ground: u8, inputs: String, draw: impl Fn(&mut IndexedFramebuffer, &Slot)) {
        for (theme, palette) in themes() {
            let mut fb = IndexedFramebuffer::new(palette);
            fb.pixels.fill(ground);
            let slot = Slot::default();
            draw(&mut fb, &slot);
            let rows = fb.pixels.chunks(640).take(size.1 as usize);
            let pixels = rows.flat_map(|row| &row[..size.0 as usize]).copied();
            self.keep(part, name, theme, size, ground, &slot, &inputs, pixels);
        }
    }

    /// Writes one drawn case down: its inputs and the pixels of its `size`, row by row.
    #[allow(clippy::too_many_arguments)]
    fn keep(&mut self, part: &str, name: &str, theme: &str, size: (i32, i32), ground: u8, slot: &Slot, inputs: &str, pixels: impl Iterator<Item = u8>) {
        let slot = slot.0.get().map_or("null".into(), |r| format!("[{},{},{},{}]", r.x, r.y, r.w, r.h));
        let pixels: String = pixels.map(|index| char::from_digit(u32::from(index), 16).unwrap()).collect();
        self.0.push(format!(
            "{{\"part\":\"{part}\",\"name\":\"{name}\",\"theme\":\"{theme}\",\"w\":{},\"h\":{},\"ground\":{ground},\"slot\":{slot},\"inputs\":{inputs},\"pixels\":\"{pixels}\"}}",
            size.0, size.1
        ));
    }
}

fn key_caps(cases: &mut Cases) {
    for (legend, lit, ground) in [("A", false, 0u8), ("L1", false, 0), ("SPC+Q/E", false, 1), ("MIKRO", true, 0), ("B", true, 2)] {
        let inputs = format!("{{\"x\":4,\"y\":4,\"legend\":{},\"lit\":{lit}}}", text(legend));
        cases.add("key-cap", &format!("{legend} lit={lit}"), (64, 24), ground, inputs, |fb| {
            key_cap(fb, 4, 4, legend, lit);
        });
    }
}

fn knobs(cases: &mut Cases) {
    // (name, size, value, focused, dimmed, bipolar, pulse, label, value text, ground)
    type Knob = (&'static str, (i32, i32), f32, bool, bool, bool, f32, &'static str, &'static str, u8);
    let all: [Knob; 17] = [
        ("rest", (120, 130), 0.38, false, false, false, 0.0, "CUTOFF", "38%", 0),
        ("focused", (120, 130), 0.38, true, false, false, 0.0, "CUTOFF", "38%", 0),
        ("pulse high", (120, 130), 0.75, true, false, false, 1.0, "DECAY", "[75]", 0),
        ("pulse low", (120, 130), 0.75, true, false, false, 0.3, "DECAY", "75", 0),
        ("dimmed", (120, 130), 0.6, false, true, false, 0.0, "DRIVE", "OFF", 0),
        ("bipolar low", (120, 130), 0.2, false, false, true, 0.0, "PAN", "L30", 0),
        ("bipolar middle", (120, 130), 0.5, true, false, true, 0.0, "PAN", "C", 0),
        ("full", (101, 96), 1.0, false, false, false, 0.0, "RESONANCE", "100%", 0),
        ("empty small", (60, 80), 0.0, true, false, false, 0.0, "A VERY LONG NAME", "0", 0),
        ("on a panel", (107, 124), 0.9, false, false, false, 0.0, "LEVEL", "90%", 1),
        ("bipolar high", (120, 130), 0.85, false, false, true, 0.0, "TUNE", "+7", 0),
        ("bipolar focused flash", (120, 130), 0.15, true, false, true, 0.8, "PAN", "L35", 0),
        ("dimmed focused flash", (120, 130), 0.3, true, true, false, 1.0, "ODD", "30%", 0),
        ("dimmed bipolar", (120, 130), 0.9, false, true, true, 0.0, "SLIDE", "+12", 0),
        ("flash unfocused", (120, 130), 0.5, false, false, false, 1.0, "SIZE", "50%", 0),
        ("long value", (60, 80), 0.6, false, false, false, 0.0, "SOURCE", "ADDITIVE SAW", 0),
        ("tall and narrow", (48, 130), 1.0, true, false, false, 0.6, "LFO", "1/16T", 0),
    ];
    for (name, size, value, focused, dimmed, bipolar, pulse, label, value_text, ground) in all {
        let inputs = format!(
            "{{\"value\":{value},\"focused\":{focused},\"dimmed\":{dimmed},\"bipolar\":{bipolar},\"pulse\":{pulse},\"label\":{},\"value_text\":{}}}",
            text(label),
            text(value_text)
        );
        cases.add("knob", name, size, ground, inputs, |fb| {
            RotaryDial { label, value, value_text, focused, dimmed, bipolar, pulse }
                .render(fb, Rect::new(0, 0, size.0, size.1));
        });
    }
}

fn headers(cases: &mut Cases) {
    let names = ["PATTERN", "MIXER", "DRUMS", "SYNTHS", "GRANULAR", "ARRANGER", "ROUTER", "FLOW", "EFFECTS", "SAMPLES"];
    type Badges = &'static [(&'static str, &'static str, &'static str, bool)];
    let plain: Badges = &[("STOP", "outline", "", false), ("120", "plain", "", false), ("PAT A", "filled", "", false)];
    let busy: Badges = &[("FILTER", "tip", "SPC+Q/E", false), ("REC", "record", "", true), ("PLAY", "outline", "", false), ("PAT X", "filled", "", false)];
    let dim: Badges = &[("MIKRO", "outline", "", false), ("REC", "record", "", false), ("SONG", "outline", "", false)];
    // (name, active, offset, path, roll, badges)
    let all: [(&str, usize, f32, &[&str], f32, Badges); 6] = [
        ("first", 0, 0.0, &["BD", "STEP 01", "LEVEL"], 0.0, plain),
        ("middle", 3, 0.0, &["FILTER", "STEP 01", "CUTOFF"], 0.0, busy),
        ("sliding left", 4, -0.5, &["GRN1", "SIZE"], 0.0, plain),
        ("sliding right", 0, 0.7, &["SIGNAL PATH"], 0.5, dim),
        ("last, rolling", 9, 0.0, &["WAV FILES"], 1.0, plain),
        ("long path", 7, 0.0, &["A LONG FIRST PART", "A LONG SECOND PART", "A THIRD THAT CANNOT FIT"], 0.0, busy),
    ];
    for (name, active, offset, path, roll, badges) in all {
        let list: Vec<String> = badges
            .iter()
            .map(|(t, style, control, lit)| format!("{{\"text\":{},\"style\":\"{style}\",\"control\":{},\"lit\":{lit}}}", text(t), text(control)))
            .collect();
        let inputs = format!(
            "{{\"names\":{},\"active\":{active},\"offset\":{offset},\"path\":{},\"roll\":{roll},\"badges\":[{}],\"keys\":[\"L1\",\"R1\"]}}",
            texts(&names),
            texts(path),
            list.join(",")
        );
        cases.add("header", name, (640, NAV_H), 0, inputs, |fb| {
            let badges: Vec<Badge> = badges
                .iter()
                .map(|&(text, style, control, lit)| Badge {
                    text,
                    style: match style {
                        "outline" => BadgeStyle::Outline,
                        "filled" => BadgeStyle::Filled,
                        "record" => BadgeStyle::Record { lit },
                        "tip" => BadgeStyle::Tip { control },
                        _ => BadgeStyle::Plain,
                    },
                })
                .collect();
            NavBar { names: &names, active, offset, path, roll, badges: &badges, keys: ["L1", "R1"] }.render(fb, Rect::new(0, 0, 640, NAV_H));
        });
    }
}

#[test]
#[ignore = "writes reference pictures; run design/tools/compare.py"]
fn write_reference() {
    let mut cases = Cases(Vec::new());
    key_caps(&mut cases);
    knobs(&mut cases);
    headers(&mut cases);
    groups::add(&mut cases);
    parts::add(&mut cases);
    composed::add(&mut cases);
    notes::add(&mut cases);
    chips::add(&mut cases);
    lists::add(&mut cases);
    sound::add(&mut cases);
    mixing::add(&mut cases);
    arrange::add(&mut cases);
    blocks::add(&mut cases);
    pictures::add(&mut cases);
    cloud::add(&mut cases);
    drums::add(&mut cases);
    boot::add(&mut cases);
    screens::add(&mut cases);
    // `keys`: what this build shows, to compare with. `keyboard`: the same on every machine, for the site.
    let table = |name: fn(&'static str) -> &'static str| -> String {
        let keys: Vec<String> = ["L1", "R1", "A", "B", "X", "D-PAD", "L2/R2", "SEL+B", "START", "KNOB", "A+PAD", "R-STICK", "Y", "SEL+L2", "SEL+R2", "SEL+PAD", "SEL+L1", "SEL+L/R", "A+KNOB", "A+L/R", "A+U/D", "X/Y", "SEL", "SEL+X", "L1/R1", "A/B", "UP/DN", "SEL+UP", "HOLD Y", "LEFT/RIGHT", "ABXY"]
            .into_iter()
            .map(|k| format!("\"{k}\":\"{}\"", name(k)))
            .collect();
        keys.join(",")
    };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/design");
    std::fs::create_dir_all(&dir).unwrap();
    let out = format!(
        "{{\"keys\":{{{}}},\"keyboard\":{{{}}},\"cases\":[\n{}\n]}}\n",
        table(deck_ui::keys::label),
        table(deck_ui::keys::keyboard),
        cases.0.join(",\n")
    );
    std::fs::write(dir.join("reference.json"), out).unwrap();
}
