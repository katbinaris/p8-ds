use super::*;
use crate::widgets::{Badge, BadgeStyle, HintBar, NavBar, NAV_H};
use crate::{IndexedFramebuffer, SCREEN_H, SCREEN_W};

/// Writes the mixer preview when `MIXER_PREVIEW` names a file; otherwise only checks drawing.
#[test]
fn eleven_strips_draw_and_can_be_written_out() {
    let mut fb = IndexedFramebuffer::default();
    let names = ["BD", "SD", "CH", "OH", "GRN1", "GRN2", "MONO", "POLY", "GRN3", "GRN4", "BUS"];
    let levels = [0.9, 0.75, 0.5, 0.45, 0.6, 0.6, 0.8, 0.7, 0.55, 0.55, 0.3];
    let pans = [0.5, 0.5, 0.65, 0.35, 0.2, 0.8, 0.5, 0.5, 0.3, 0.7, 0.5];
    let tabs = ["PATTERN", "MIXER", "DRUMS", "SYNTHS", "GRANULAR"];
    NavBar { names: &tabs, active: 1, offset: 0.0, path: &["MONO", "LEVEL"], roll: 0.0, badges: &[Badge { text: "PLAY", style: BadgeStyle::Plain }], keys: ["L1", "R1"] }
        .render(&mut fb, Rect::new(0, 0, SCREEN_W as i32, NAV_H));
    let width = SCREEN_W as i32 / 11;
    let pad = (SCREEN_W as i32 - width * 11) / 2;
    for c in 0..11 {
        let (level, pan): (String, f32) = (format!("{}", (levels[c] * 100.0) as i32), pans[c]);
        let pan_text = match ((pan - 0.5) * 100.0).round() as i32 {
            0 => "C".to_string(),
            n if n < 0 => format!("L{}", -n),
            n => format!("R{n}"),
        };
        let part = [StripPart::Level, StripPart::Pan, StripPart::Mute, StripPart::Solo][1];
        ChannelStrip {
            pan_label: "PAN",
            mute_label: "M",
            solo_label: "S",
            name: names[c],
            level: levels[c],
            level_text: &level,
            pan,
            pan_text: &pan_text,
            has_pan: c != 10,
            muted: c == 3,
            soloed: c == 7,
            focus: (c == 6).then_some(part),
        }
        .render(&mut fb, Rect::new(pad + c as i32 * width, NAV_H + 2, width, SCREEN_H as i32 - NAV_H - 30));
    }
    HintBar { hints: &[("[LEFT]/[RIGHT]", "channel"), ("[UP]/[DOWN]", "part"), ("[KNOB]", "set"), ("[A]", "toggle")], time: 0.0 }
        .render(&mut fb, Rect::new(0, SCREEN_H as i32 - 28, SCREEN_W as i32, 28));
    if let Some(path) = std::env::var_os("MIXER_PREVIEW") {
        let mut out = format!("P6\n{SCREEN_W} {SCREEN_H}\n255\n").into_bytes();
        for &i in fb.pixels.iter() {
            out.extend_from_slice(&fb.palette[(i & 0x0F) as usize][..3]);
        }
        std::fs::write(path, out).unwrap();
    }
}
