use super::super::pictures::{heard_json, history, pairs};
use super::super::{text, texts, Cases};
use super::{dial, dials, header, hints, SCREEN};
use deck_ui::widgets::{DualStream, EffectPicture, Heard, PingHops, RotaryDial, ScreenEffects, TailRidges, TapeDeck};

const DELAY_HINTS: [(&str, &str); 6] =
    [("L2/R2", "PAGE"), ("A", "DELAY MODE"), ("X", "KNOB"), ("R-STICK", "TURN"), ("START", "PLAY"), ("L1/R1", "VIEW")];
const REVERB_HINTS: [(&str, &str); 5] = [("L2/R2", "PAGE"), ("X", "KNOB"), ("R-STICK", "TURN"), ("START", "PLAY"), ("L1/R1", "VIEW")];
/// With both rows of knobs on screen, L2/R2 jumps between them.
const DELAY_ROW_HINTS: [(&str, &str); 6] =
    [("L2/R2", "ROW"), ("A", "DELAY MODE"), ("X", "KNOB"), ("R-STICK", "TURN"), ("START", "PLAY"), ("L1/R1", "VIEW")];
const REVERB_ROW_HINTS: [(&str, &str); 5] = [("L2/R2", "ROW"), ("X", "KNOB"), ("R-STICK", "TURN"), ("START", "PLAY"), ("L1/R1", "VIEW")];
const PLUS: (i32, i32) = (720, 720);

pub(super) fn add(cases: &mut Cases) {
    let sent = history(180, &[(6, 0.9), (70, 0.7), (150, 0.5)]);
    let left = history(180, &[(18, 0.8), (36, 0.6), (54, 0.45), (72, 0.3), (110, 0.25)]);
    let right = history(180, &[(13, 0.7), (27, 0.5), (41, 0.35), (80, 0.3)]);
    let heard = Heard { sent: &sent, left: &left, right: &right };
    let heard_inputs = heard_json(&heard);
    let (echoes, other) = ([(0.25, 0.8), (0.5, 0.6), (0.75, 0.4), (1.0, 0.25)], [(0.19, 0.7), (0.38, 0.45)]);

    let delay_dials = [
        dial("TIME", 0.5, "1/8", true), dial("FEEDBACK", 0.55, "55%", false), dial("WOW", 0.4, "40%", false),
        dial("DRIVE", 0.6, "60%", false), dial("TONE", 0.7, "70%", false), dial("LEVEL", 0.8, "80%", false),
    ];
    let verb_dials = [
        dial("SIZE", 0.5, "50%", false), dial("DECAY", 0.6, "2.5S", true), dial("PRE", 0.2, "40MS", false), dial("TONE", 0.5, "50%", false),
        dial("MOTION", 0.6, "60%", false), dial("SHIMMER", 0.5, "50%", false), dial("LEVEL", 0.8, "80%", false),
    ];
    let tape = || TapeDeck { time: "1/8 250MS", echoes: &echoes, feedback: 0.55, wow: 0.4, drive: 0.6, tone: 0.7, level: 0.8, every: 0.25, clock: 1.37, heard };
    let tape_json = format!(
        "{{\"kind\":\"tape\",\"time\":\"1/8 250MS\",\"echoes\":{},\"feedback\":0.55,\"wow\":0.4,\"drive\":0.6,\"tone\":0.7,\"level\":0.8,\"every\":0.25,\"clock\":1.37,\"heard\":{heard_inputs}}}",
        pairs(&echoes)
    );
    let dual = || DualStream { time: "1/4 300MS", echoes: [&echoes, &other], ms: [300.0, 225.0], wow: 0.5, drive: 0.6, tone: 0.4, clock: 2.2, heard };
    let dual_json = format!(
        "{{\"kind\":\"dual\",\"time\":\"1/4 300MS\",\"echoes\":[{},{}],\"ms\":[300.0,225.0],\"wow\":0.5,\"drive\":0.6,\"tone\":0.4,\"clock\":2.2,\"heard\":{heard_inputs}}}",
        pairs(&echoes), pairs(&other)
    );
    let mut both: Vec<(f32, f32)> = echoes.iter().chain(&other).copied().collect();
    both.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ping = || PingHops { time: "1/8 200MS", echoes: &both, heard };
    let ping_json = format!("{{\"kind\":\"ping\",\"time\":\"1/8 200MS\",\"echoes\":{},\"heard\":{heard_inputs}}}", pairs(&both));
    let head = "TAIL 2.5S  PRE 40MS";
    let ridges = || TailRidges { head, length: 2.5, size: 0.5, predelay: 0.2, tone: 0.5, motion: 0.6, shimmer: 0.5, level: 0.8, clock: 1.9, heard };
    let ridges_json = format!(
        "{{\"kind\":\"ridges\",\"head\":{},\"length\":2.5,\"size\":0.5,\"predelay\":0.2,\"tone\":0.5,\"motion\":0.6,\"shimmer\":0.5,\"level\":0.8,\"clock\":1.9,\"heard\":{heard_inputs}}}",
        text(head)
    );

    let tabs = ["DELAY", "REVERB"];
    let all: [(&str, Option<usize>, usize, EffectPicture, String, &[RotaryDial], &[(&str, &str)]); 4] = [
        ("tape delay", Some(8), 0, EffectPicture::Tape(tape()), tape_json.clone(), &delay_dials, &DELAY_HINTS),
        ("dual delay", None, 0, EffectPicture::Dual(dual()), dual_json.clone(), &delay_dials, &DELAY_HINTS),
        ("ping-pong", None, 0, EffectPicture::Ping(ping()), ping_json.clone(), &delay_dials, &DELAY_HINTS),
        ("reverb", Some(8), 1, EffectPicture::Ridges(ridges()), ridges_json.clone(), &verb_dials, &REVERB_HINTS),
    ];
    for (name, with_header, tab, picture, picture_json, shown, shown_hints) in all {
        let (top, top_inputs) = header(with_header.unwrap_or(8), &["EFFECTS"]);
        let inputs = format!(
            "{{\"header\":{},\"tabs\":{},\"tab\":{tab},\"picture\":{picture_json},\"dials\":{},\"hints\":{},\"time\":0}}",
            if with_header.is_some() { top_inputs } else { "null".to_string() },
            texts(&tabs), dials(shown), hints(shown_hints)
        );
        let screen = ScreenEffects { header: with_header.map(|_| top), tabs: &tabs, tab, picture, dials: shown, other_dials: None, hints: shown_hints, time: 0.0 };
        cases.add("screen-effects", name, (640, 480), 0, inputs, |fb| screen.render(fb, SCREEN));
    }

    // 720 x 720: both rows at once, and only the selected effect's row has a focused knob.
    let calm = |dials: &[RotaryDial<'static>]| -> Vec<RotaryDial<'static>> {
        dials.iter().map(|d| RotaryDial { focused: false, ..*d }).collect()
    };
    let (delay_calm, verb_calm) = (calm(&delay_dials), calm(&verb_dials));
    let plus: [(&str, usize, EffectPicture, &str, &[RotaryDial], &[RotaryDial], &[(&str, &str)]); 4] = [
        ("720 tape delay", 0, EffectPicture::Tape(tape()), &tape_json, &delay_dials, &verb_calm, &DELAY_ROW_HINTS),
        ("720 dual delay", 0, EffectPicture::Dual(dual()), &dual_json, &delay_dials, &verb_calm, &DELAY_ROW_HINTS),
        ("720 ping-pong", 0, EffectPicture::Ping(ping()), &ping_json, &delay_dials, &verb_calm, &DELAY_ROW_HINTS),
        ("720 reverb", 1, EffectPicture::Ridges(ridges()), &ridges_json, &verb_dials, &delay_calm, &REVERB_ROW_HINTS),
    ];
    for (name, tab, picture, picture_json, shown, other, shown_hints) in plus {
        let (top, top_inputs) = header(8, &["EFFECTS"]);
        let inputs = format!(
            "{{\"header\":{top_inputs},\"tabs\":{},\"tab\":{tab},\"picture\":{picture_json},\"dials\":{},\"other_dials\":{},\"hints\":{},\"time\":0}}",
            texts(&tabs), dials(shown), dials(other), hints(shown_hints)
        );
        let screen = ScreenEffects { header: Some(top), tabs: &tabs, tab, picture, dials: shown, other_dials: Some(other), hints: shown_hints, time: 0.0 };
        cases.add_screen("screen-effects", name, PLUS, 0, inputs, |fb, rect| screen.render(fb, rect));
    }
}
