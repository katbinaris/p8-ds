//! Reference cases for the effect pictures. A picture is drawn from its state: the settings and
//! what the effect has been playing (`Heard`), so a case stores both.

use super::screens::list;
use super::{text, Cases};
use deck_ui::widgets::{DualStream, Heard, PingHops, TailRidges, TapeDeck};
use deck_ui::Rect;

/// The size of the picture on the effects screen.
pub(super) const SIZE: (i32, i32) = (618, 240);

/// Levels newest first, 60 a second: a sound that started `age` frames ago at `peak`, then died away.
pub(super) fn history(len: usize, sounds: &[(usize, f32)]) -> Vec<f32> {
    (0..len)
        .map(|i| sounds.iter().filter(|s| i <= s.0).map(|s| s.1 * 0.93f32.powi((s.0 - i) as i32)).fold(0.0, f32::max))
        .collect()
}

pub(super) fn floats(v: &[f32]) -> String {
    format!("{v:?}")
}

pub(super) fn pairs(v: &[(f32, f32)]) -> String {
    list(v.iter().map(|e| format!("[{:?},{:?}]", e.0, e.1)))
}

pub(super) fn heard_json(h: &Heard) -> String {
    format!("{{\"sent\":{},\"left\":{},\"right\":{}}}", floats(h.sent), floats(h.left), floats(h.right))
}

pub(super) fn add(cases: &mut Cases) {
    let rect = Rect::new(0, 0, SIZE.0, SIZE.1);
    let quiet = history(0, &[]);
    let sent = history(180, &[(6, 0.9), (70, 0.7), (150, 0.5)]);
    let left = history(180, &[(18, 0.8), (36, 0.6), (54, 0.45), (72, 0.3), (110, 0.25)]);
    let right = history(180, &[(13, 0.7), (27, 0.5), (41, 0.35), (80, 0.3)]);
    let heard = Heard { sent: &sent, left: &left, right: &right };
    let rest = Heard { sent: &quiet, left: &quiet, right: &quiet };

    // Tape delay.
    let tape_echoes = [(0.25, 0.8), (0.5, 0.6), (0.75, 0.4), (1.0, 0.25), (3.2, 0.2)];
    for (name, echoes, feedback, wow, drive, tone, level, every, clock, time, heard) in [
        ("at rest", &[][..], 0.3f32, 0.0f32, 0.0f32, 0.3f32, 0.5f32, 0.25f32, 0.0f32, "1/8 250MS", rest),
        ("playing", &tape_echoes[..], 0.55, 0.4, 0.6, 0.7, 0.8, 0.25, 1.37, "1/8 250MS", heard),
        ("slow, dull", &tape_echoes[..2], 0.9, 0.0, 1.0, 0.2, 1.0, 0.9, 3.1, "900MS", heard),
    ] {
        let inputs = format!(
            "{{\"time\":{},\"echoes\":{},\"feedback\":{feedback},\"wow\":{wow},\"drive\":{drive},\"tone\":{tone},\"level\":{level},\"every\":{every},\"clock\":{clock},\"heard\":{}}}",
            text(time), pairs(echoes), heard_json(&heard)
        );
        let picture = TapeDeck { time, echoes, feedback, wow, drive, tone, level, every, clock, heard };
        cases.add("tape-deck", name, SIZE, 0, inputs, |fb| picture.render(fb, rect));
    }

    // Dual delay.
    let (dl, dr) = ([(0.3, 0.8), (0.6, 0.5), (0.9, 0.3)], [(0.225, 0.7), (0.45, 0.45)]);
    let far = [(2.4, 0.6), (4.8, 0.3)];
    for (name, echoes, ms, wow, drive, tone, clock, heard) in [
        ("at rest", [&[][..], &[][..]], [300.0f32, 225.0f32], 0.0f32, 0.0f32, 0.5f32, 0.0f32, rest),
        ("playing", [&dl[..], &dr[..]], [300.0, 225.0], 0.5, 0.6, 0.4, 2.2, heard),
        ("long times, driven", [&far[..], &dr[..1]], [2400.0, 1800.0], 0.0, 1.0, 1.0, 0.7, heard),
    ] {
        let inputs = format!(
            "{{\"time\":\"1/4 300MS\",\"echoes\":[{},{}],\"ms\":[{:?},{:?}],\"wow\":{wow},\"drive\":{drive},\"tone\":{tone},\"clock\":{clock},\"heard\":{}}}",
            pairs(echoes[0]), pairs(echoes[1]), ms[0], ms[1], heard_json(&heard)
        );
        let picture = DualStream { time: "1/4 300MS", echoes, ms, wow, drive, tone, clock, heard };
        cases.add("dual-stream", name, SIZE, 0, inputs, |fb| picture.render(fb, rect));
    }

    // Ping-pong.
    let hops = [(0.2, 0.8), (0.4, 0.6), (0.6, 0.5), (0.8, 0.35), (1.0, 0.25), (1.2, 0.2), (1.4, 0.1)];
    let ping_sent = history(120, &[(12, 0.9), (50, 0.8)]);
    let ping = Heard { sent: &ping_sent, left: &left, right: &right };
    for (name, echoes, heard) in [("at rest", &hops[..3], rest), ("playing", &hops[..], ping), ("two hops", &hops[..2], ping)] {
        let inputs = format!("{{\"time\":\"1/8 200MS\",\"echoes\":{},\"heard\":{}}}", pairs(echoes), heard_json(&heard));
        let picture = PingHops { time: "1/8 200MS", echoes, heard };
        cases.add("ping-hops", name, SIZE, 0, inputs, |fb| picture.render(fb, rect));
    }

    // Reverb.
    for (name, length, size, predelay, tone, motion, shimmer, level, clock, heard) in [
        ("at rest", 2.5f32, 0.5f32, 0.2f32, 0.5f32, 0.0f32, 0.0f32, 0.6f32, 0.0f32, rest),
        ("playing", 2.5, 0.5, 0.2, 0.5, 0.6, 0.5, 0.8, 1.9, heard),
        ("huge, dull, shimmering", 6.0, 1.0, 0.8, 0.1, 1.0, 1.0, 1.0, 7.3, heard),
        ("small, bright", 0.4, 0.0, 0.0, 1.0, 0.3, 0.2, 0.2, 0.4, heard),
    ] {
        let inputs = format!(
            "{{\"head\":\"TAIL 2.5S  PRE 40MS\",\"length\":{length},\"size\":{size},\"predelay\":{predelay},\"tone\":{tone},\"motion\":{motion},\"shimmer\":{shimmer},\"level\":{level},\"clock\":{clock},\"heard\":{}}}",
            heard_json(&heard)
        );
        let picture = TailRidges { head: "TAIL 2.5S  PRE 40MS", length, size, predelay, tone, motion, shimmer, level, clock, heard };
        cases.add("reverb-ridges", name, SIZE, 0, inputs, |fb| picture.render(fb, rect));
    }
}
