use super::super::sized::SIZES;
use super::super::{text, Cases};
use super::{header, hints, list};
use deck_ui::widgets::{ChannelStrip, ScreenMixer, StripPart};

const NAMES: [&str; 10] = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "MONO", "POLY", "GRN3", "GRN4"];
const LEVELS: [(f32, &str); 10] = [(1.0, "100"), (0.8, "80"), (0.6, "60"), (0.5, "50"), (0.75, "75"), (0.0, "0"), (0.53, "53"), (0.9, "90"), (0.4, "40"), (0.2, "20")];
const HINTS: [(&str, &str); 4] = [("[LEFT]/[RIGHT]", "channel"), ("[UP]/[DOWN]", "part"), ("[KNOB]", "set"), ("[A]", "toggle")];

pub(super) fn add(cases: &mut Cases) {
    for (name, channel, part, part_name) in [("on a level", 1usize, StripPart::Level, "level"), ("on a mute", 6, StripPart::Mute, "mute")] {
        let strips: Vec<ChannelStrip> = NAMES
            .iter()
            .zip(LEVELS)
            .enumerate()
            .map(|(i, (&name, (level, level_text)))| ChannelStrip {
                name,
                level,
                level_text,
                pan: if i == 4 { 0.2 } else { 0.5 },
                pan_text: if i == 4 { "L60" } else { "C" },
                has_pan: true,
                muted: i == 3,
                soloed: i == 6,
                focus: (i == channel).then_some(part),
                pan_label: "PAN",
                mute_label: "M",
                solo_label: "S",
            })
            .collect();
        let inputs = list(strips.iter().map(|s| {
            format!(
                "{{\"name\":{},\"level\":{},\"level_text\":{},\"pan\":{},\"pan_text\":{},\"has_pan\":true,\"muted\":{},\"soloed\":{},\"focus\":{},\"pan_label\":\"PAN\",\"mute_label\":\"M\",\"solo_label\":\"S\"}}",
                text(s.name), s.level, text(s.level_text), s.pan, text(s.pan_text), s.muted, s.soloed,
                s.focus.map_or("null".to_string(), |_| text(part_name))
            )
        }));
        let path = [NAMES[channel], "LEVEL"];
        let (top, top_inputs) = header(1, &path);
        let inputs = format!("{{\"header\":{top_inputs},\"strips\":{inputs},\"hints\":{},\"time\":0}}", hints(&HINTS));
        let screen = ScreenMixer { header: Some(top), strips: &strips, hints: &HINTS, time: 0.0 };
        for (size, suffix) in SIZES {
            cases.add_screen("screen-mixer", &format!("{name}{suffix}"), size, 0, inputs.clone(), |fb, rect| screen.render(fb, rect));
        }
    }
}
