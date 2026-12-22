//! The boot picture: dusk, a bolt on the sun, the name slamming down letter by letter while
//! the pads of the floor light up under it. Then it idles, asking for START, with the
//! letters bobbing, the rows of pads sliding and `boot_phrase` stamping under the name. A
//! function of the time alone.

use super::boot_fx::{bolt, shake, slam_title, sparks, LETTER_COUNT};
use super::boot_phrase;
use super::boot_scene::{floor, mountains, sky, sun, HORIZON, SUN_R};
use super::tall_key_cap;
use crate::pixel::{Canvas, W};
use p8_core::{FramebufferTarget, PALETTE};

/// Seconds between shines across the name, once it stands.
const SHINE_EVERY: f32 = 3.2;

pub struct BootScreen {
    /// Seconds since it began.
    pub t: f32,
}

impl BootScreen {
    /// How long the arrival takes; the idle loop runs from here for as long as it is left.
    pub const INTRO: f32 = 2.4;
    /// When the bolt hits, when the first letter lands and how far apart the next ones
    /// follow, and when the shine crosses: the chime is timed to these.
    pub const STRIKE: f32 = 0.4;
    pub const FIRST: f32 = 0.66;
    pub const STEP: f32 = 0.11;
    pub const SHINE: f32 = 1.75;

    pub fn render(&self, fb: &mut dyn FramebufferTarget) {
        const STRIKE: f32 = BootScreen::STRIKE;
        const FIRST: f32 = BootScreen::FIRST;
        const STEP: f32 = BootScreen::STEP;
        // The boot picture is a dusk scene: it keeps the warm grey in every theme.
        fb.set_palette(&PALETTE);
        let t = self.t;
        let flash = (STRIKE..STRIKE + 0.07).contains(&t) || (STRIKE + 0.12..STRIKE + 0.17).contains(&t);
        let down = if t < FIRST { 0 } else { (((t - FIRST) / STEP) as usize + 1).min(LETTER_COUNT) };
        let fresh = (down > 0 && t - (FIRST + STEP * (down - 1) as f32) < STEP).then(|| down as i32 - 1);
        // Once the name stands, a beat runs over the pads, slower once it idles.
        let beat = t - (FIRST + STEP * (LETTER_COUNT + 1) as f32);
        let pace = if t < Self::INTRO { STEP } else { 0.25 };
        let run = (beat >= 0.0).then(|| (beat / pace) as i32 % 8);
        // Idle motion eases in, so nothing jumps as the arrival ends.
        let idle = (t - Self::INTRO).max(0.0);
        let ease = (idle / 0.8).min(1.0);
        let sway = (idle * 1.6).sin() * 0.45 * ease;
        let bob = |n: usize| ((idle * 4.0 - n as f32 * 0.7).sin() * 1.6 * ease).round();
        let glint = ((t - Self::SHINE).max(0.0) % SHINE_EVERY) * 420.0 - 10.0;

        let mut c = Canvas::new(0);
        sky(&mut c, t, flash);
        sun(&mut c, t);
        mountains(&mut c, flash);
        floor(&mut c, down, fresh, run, sway);
        let target = (80.0, (HORIZON - SUN_R) as f32);
        if (STRIKE..STRIKE + 0.22).contains(&t) {
            c.glow(target.0, target.1, 16.0, 12.0, 5, 6);
            bolt(&mut c, (104.0, -2.0), target, 3 + ((t - STRIKE) * 14.0) as u32 * 20, 3.5);
            c.ellipse(target.0, target.1, 7.0, 5.0, 5);
        }
        sparks(&mut c, target, t - STRIKE, 40, 40);
        slam_title(&mut c, t, FIRST, STEP, 6.0, 0.98, glint, bob);
        let mut hits = vec![(STRIKE, 3.0)];
        hits.extend((0..LETTER_COUNT).map(|n| (FIRST + STEP * n as f32, 1.6)));
        // The arcade prompt, blinking once the picture idles.
        if t >= 1.6 && (idle * 1.25).fract() < 0.7 {
            prompt(&mut c);
        }
        if idle > 0.0 {
            boot_phrase::draw(&mut c, idle);
            hits.extend(boot_phrase::hit(idle).map(|(at, force)| (at + Self::INTRO, force)));
        }
        c.present(fb, shake(t, &hits));
        // A desktop build has no START button: name the key that stands in for it.
        let key = crate::keys::label("START");
        if key != "START" && t >= 1.6 {
            tall_key_cap(fb, 600, 454, key);
        }
    }
}

fn prompt(c: &mut Canvas) {
    const TEXT: &str = "PRESS START";
    let mut words = Canvas::layer();
    let x = (W - (TEXT.len() as i32 * 6 - 1)) / 2;
    words.text(x, 100, TEXT, 5, 1);
    for (dx, dy) in [(1, 2), (2, 2)] {
        c.over(&words, dx, dy, Some(0));
    }
    c.over_rimmed(&words, 0, 0, 0);
}
