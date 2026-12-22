//! Reference cases for the boot pictures. Each part is drawn alone on the cell canvas, the
//! way the boot screen calls it; the screen itself is a function of the time.

use super::pictures::floats;
use super::Cases;
use deck_ui::pixel::Canvas;
use deck_ui::widgets::boot_phrase;
use deck_ui::widgets::boot_fx::{bolt, slam_title, sparks};
use deck_ui::widgets::boot::BootScreen;
use deck_ui::widgets::boot_scene::{floor, mountains, sky, sun};
use deck_ui::IndexedFramebuffer;

const SIZE: (i32, i32) = (640, 480);

fn cells(fb: &mut IndexedFramebuffer, draw: impl Fn(&mut Canvas)) {
    let mut c = Canvas::new(0);
    draw(&mut c);
    c.present(fb, (0, 0));
}

fn or_null(v: Option<i32>) -> String {
    v.map_or("null".into(), |v| v.to_string())
}

fn scene(cases: &mut Cases) {
    // (name, time, flash, letters down, fresh column, running column, sway)
    type Scene = (&'static str, f32, bool, usize, Option<i32>, Option<i32>, f32);
    let all: [Scene; 6] = [
        ("sun rising", 0.1, false, 0, None, None, 0.0),
        ("lightning", 0.42, true, 0, None, None, 0.0),
        ("a letter lands", 0.8, false, 2, Some(1), None, 0.0),
        ("all down, beat", 1.9, false, 7, None, Some(3), 0.0),
        ("idle, rows slid", 4.1, false, 7, None, Some(6), 0.37),
        ("slid back", 7.3, false, 7, None, Some(0), -0.43),
    ];
    for (name, time, flash, down, fresh, run, sway) in all {
        let inputs = format!(
            "{{\"time\":{time:?},\"flash\":{flash},\"down\":{down},\"fresh\":{},\"run\":{},\"sway\":{sway:?}}}",
            or_null(fresh),
            or_null(run)
        );
        cases.add("boot-scene", name, SIZE, 0, inputs, |fb| {
            cells(fb, |c| {
                sky(c, time, flash);
                sun(c, time);
                mountains(c, flash);
                floor(c, down, fresh, run, sway);
            })
        });
    }
}

/// The bolt on the sun and the title slamming down, with the timing of the boot screen. The
/// last cases have no bolt and stand elsewhere at another size.
fn effects(cases: &mut Cases) {
    const TARGET: (f32, f32) = (80.0, 42.0);
    // (name, time, strike, top, size, glint, lift of letter n)
    type Effect = (&'static str, f32, Option<f32>, f32, f32, f32, f32);
    let all: [Effect; 11] = [
        ("bolt", 0.43, Some(0.4), 6.0, 0.98, -10.0, 0.0),
        ("bolt forks again", 0.56, Some(0.4), 6.0, 0.98, -10.0, 0.0),
        ("first letter falls", 0.6, Some(0.4), 6.0, 0.98, -10.0, 0.0),
        ("lands with dust", 0.69, Some(0.4), 6.0, 0.98, -10.0, 0.0),
        ("half down", 1.0, Some(0.4), 6.0, 0.98, -10.0, 0.0),
        ("last lands", 1.38, Some(0.4), 6.0, 0.98, -10.0, 0.0),
        ("shine", 1.9, Some(0.4), 6.0, 0.98, 53.0, 0.0),
        ("bobbing", 3.4, Some(0.4), 6.0, 0.98, 120.0, 1.0),
        ("shine at the end", 3.6, None, 6.0, 0.98, 134.0, -1.0),
        ("small and low", 2.0, None, 60.0, 0.6, 70.0, 0.0),
        ("large, mid air", 0.62, None, 10.0, 1.2, -10.0, 0.0),
    ];
    for (name, time, strike, top, size, glint, lift) in all {
        let bob: Vec<f32> = (0..7).map(|n| if n % 2 == 0 { lift } else { -lift }).collect();
        let inputs = format!(
            "{{\"time\":{time:?},\"strike\":{},\"target\":[{:?},{:?}],\"first\":0.66,\"step\":0.11,\"top\":{top:?},\"size\":{size:?},\"glint\":{glint:?},\"bob\":{}}}",
            strike.map_or("null".into(), |s| format!("{s:?}")),
            TARGET.0,
            TARGET.1,
            floats(&bob)
        );
        cases.add("boot-effects", name, SIZE, 0, inputs, |fb| {
            cells(fb, |c| {
                if let Some(at) = strike {
                    if (at..at + 0.22).contains(&time) {
                        c.glow(TARGET.0, TARGET.1, 16.0, 12.0, 5, 6);
                        bolt(c, (104.0, -2.0), TARGET, 3 + ((time - at) * 14.0) as u32 * 20, 3.5);
                        c.ellipse(TARGET.0, TARGET.1, 7.0, 5.0, 5);
                    }
                    sparks(c, TARGET, time - at, 40, 40);
                }
                slam_title(c, time, 0.66, 0.11, top, size, glint, |n| bob[n]);
            })
        });
    }
}

/// The words piling up and the stamp on them, through two rounds of 7 s that start at 0.4.
fn phrase(cases: &mut Cases) {
    for (name, idle) in [
        ("before the round", 0.2f32),
        ("first line slides in", 0.45),
        ("two lines", 1.65),
        ("three lines", 3.2),
        ("stamp falling", 3.85),
        ("impact, flash", 3.94),
        ("between flashes", 4.0),
        ("second flash", 4.07),
        ("chips in flight", 4.25),
        ("stamped", 5.5),
        ("cleared", 6.9),
        ("second round", 8.6),
    ] {
        cases.add("boot-phrase", name, SIZE, 0, format!("{{\"idle\":{idle:?}}}"), |fb| cells(fb, |c| boot_phrase::draw(c, idle)));
    }
}

/// The whole screen by its time: the arrival, the idle loop, the shakes and the stamps.
fn screen(cases: &mut Cases) {
    for (name, time) in [
        ("dusk", 0.05f32),
        ("strike, shaking", 0.43),
        ("second flash", 0.54),
        ("first letter lands", 0.69),
        ("letters landing", 1.04),
        ("last letter lands", 1.36),
        ("prompt and beat", 1.65),
        ("shine", 2.05),
        ("idle begins", 2.45),
        ("bobbing", 3.3),
        ("prompt blinked off", 3.1),
        ("lines", 4.6),
        ("stamp falls", 6.25),
        ("stamp hits", 6.33),
        ("stamped", 7.8),
        ("cleared", 9.0),
        ("second round", 10.4),
        ("second stamp", 13.34),
        ("much later", 61.7),
    ] {
        cases.add("boot-screen", name, SIZE, 0, format!("{{\"time\":{time:?}}}"), |fb| BootScreen { t: time }.render(fb));
    }
}

pub(super) fn add(cases: &mut Cases) {
    scene(cases);
    effects(cases);
    phrase(cases);
    screen(cases);
}
