//! The header: screen tabs that slide so the current one stays centred and dither away
//! toward the L1 and R1 keys, over a path line with the transport badges.

use crate::tokens::{CAP_LIP, HEADER_H, TALL_H};
use super::chip::Chip;
use super::dither_fade::DitherFade;
use super::dot::Dot;
use super::frame::Frame;
use super::label::{Align, Label, LabelSize};
use super::status_bar::{key_cap, key_cap_width, CAP_H};
use crate::draw::{fill_rect, tall_width};
use crate::layout::Rect;
use p8_core::{luma, FramebufferTarget, PaletteIndex};

pub const NAV_H: i32 = HEADER_H;
const TAB_GAP: i32 = 14;
const TAB_PAD: i32 = 12;
const TAB_H: i32 = TALL_H + 6;
/// The width of the fade beside each of the L1 and R1 keys.
const FADE_W: i32 = 88;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BadgeStyle {
    Plain,
    Outline,
    Filled,
    /// Recording: white lettering on solid red with a round dot before it. Only the dot
    /// flashes: `lit` is the phase that shows it.
    Record { lit: bool },
    /// A tip: the control in a light box, then the text saying what it does.
    Tip { control: &'static str },
}

/// The record dot: its radius, and the room it takes before the text.
const DOT_R: f32 = 4.5;
const DOT_ROOM: i32 = 13;

impl Badge<'_> {
    fn width(&self) -> i32 {
        let dot = if matches!(self.style, BadgeStyle::Record { .. }) { DOT_ROOM } else { 0 };
        let control = match self.style {
            BadgeStyle::Tip { control } => tall_width(control) + 12,
            _ => 0,
        };
        tall_width(self.text) + 12 + dot + control
    }
}

pub struct Badge<'a> {
    pub text: &'a str,
    pub style: BadgeStyle,
}

pub struct NavBar<'a> {
    pub names: &'a [&'a str],
    pub active: usize,
    /// How far the strip still has to travel, in tabs: from -1.0 to 1.0, 0.0 at rest.
    pub offset: f32,
    /// The path to what has focus; the last part is picked out.
    pub path: &'a [&'a str],
    /// 1.0 just after the focus moved, fading to 0.0: the last part rolls up into place.
    pub roll: f32,
    /// Right-aligned on the path line, in the given order.
    pub badges: &'a [Badge<'a>],
    /// The controls that step back and forward through the tabs, in device names.
    pub keys: [&'a str; 2],
}

/// Tall text with its top left at `(x, y)`.
fn text(fb: &mut dyn FramebufferTarget, x: i32, y: i32, text: &str, color: u8) {
    Label { text, size: LabelSize::Tall, align: Align::Left, color: PaletteIndex::new(color) }
        .render(fb, Rect::new(x, y, tall_width(text), TALL_H));
}

fn tab_width(name: &str) -> i32 {
    tall_width(name) + 2 * TAB_PAD
}

impl NavBar<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        fill_rect(fb, rect, PaletteIndex::new(0)); // layout: black ground under the header
        self.tabs(fb, rect);
        self.path_line(fb, rect);
    }

    fn tabs(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let n = self.names.len();
        if n == 0 {
            return;
        }
        // The two keys, and the room they take from the strip.
        let [back, next] = self.keys.map(crate::keys::label);
        let key_w = key_cap_width(self.keys[0]);
        let (lo, hi) = (rect.x + key_w + 17, rect.x + rect.w - key_w - 17);
        let y = rect.y + 4;
        // The strip's centre line, moving from the old tab to the new one.
        let step = |i: usize| (tab_width(self.names[i % n]) + tab_width(self.names[(i + 1) % n])) / 2 + TAB_GAP;
        let neighbour = if self.offset > 0.0 { (self.active + n - 1) % n } else { self.active };
        let shift = (self.offset * step(neighbour) as f32) as i32;
        let centre = rect.x + rect.w / 2 + shift;

        let mut draw = |i: usize, middle: i32| {
            let name = self.names[i];
            let w = tab_width(name);
            let left = middle - w / 2;
            if left < lo || left + w > hi {
                // Cut tabs are left to the fade: draw only what lies inside the strip.
                if left + w <= lo || left >= hi {
                    return;
                }
            }
            let active = i == self.active;
            let visible = Rect::new(left.max(lo), y, (left + w).min(hi) - left.max(lo), TAB_H);
            // The face stops at the strip; a name that does not fit whole is left out.
            let face = PaletteIndex::new(if active { 6 } else { 8 });
            Chip { name: "", face, ink: face }.render(fb, visible);
            let text_x = left + TAB_PAD;
            if text_x >= lo && text_x + tall_width(name) <= hi {
                text(fb, text_x, y + (TAB_H - TALL_H) / 2, name, if active { 0 } else { 4 });
            }
        };
        draw(self.active, centre);
        // Outward on both sides, wrapping round the ring of screens.
        for direction in [1, -1] {
            let (mut index, mut middle) = (self.active, centre);
            for _ in 0..n {
                let next = (index as i32 + direction).rem_euclid(n as i32) as usize;
                middle += direction * ((tab_width(self.names[index]) + tab_width(self.names[next])) / 2 + TAB_GAP);
                index = next;
                if (middle - centre).abs() > rect.w / 2 + 80 {
                    break;
                }
                draw(index, middle);
            }
        }

        // Black cells, denser toward the keys.
        for (from_right, x) in [(false, lo), (true, hi - FADE_W)] {
            DitherFade { color: PaletteIndex::new(0), from_right }.render(fb, Rect::new(x, y, FADE_W, TAB_H));
        }
        let cap_y = y + (TAB_H - CAP_H - CAP_LIP) / 2;
        key_cap(fb, rect.x + 6, cap_y, back, false);
        key_cap(fb, rect.x + rect.w - 6 - key_w, cap_y, next, false);
    }

    fn path_line(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        let y = rect.y + 4 + TAB_H + 6;
        let mut right = rect.x + rect.w - 8;
        for badge in self.badges.iter().rev() {
            let w = badge.width();
            let x = right - w;
            let chip = Rect::new(x, y - 2, w, TALL_H + 3);
            let mut text_x = x + 6;
            let ink = match badge.style {
                BadgeStyle::Plain => 5,
                BadgeStyle::Tip { control } => {
                    let cap = Rect::new(x, chip.y, tall_width(control) + 12, chip.h);
                    Frame::soft(Some(PaletteIndex::new(4)), None).render(fb, cap);
                    text(fb, x + 6, y, control, 0);
                    text_x += cap.w;
                    4
                }
                BadgeStyle::Outline => {
                    Frame::soft(None, Some(PaletteIndex::new(3))).render(fb, chip);
                    4
                }
                BadgeStyle::Filled => {
                    Frame::soft(Some(PaletteIndex::new(6)), None).render(fb, chip);
                    0
                }
                BadgeStyle::Record { lit } => {
                    Frame::soft(Some(PaletteIndex::REC), None).render(fb, chip);
                    // White on the red in every theme: the lighter of the ground and the values.
                    let colors = fb.palette();
                    let light = if luma(colors[0]) > luma(colors[5]) { 0 } else { 5 };
                    if lit {
                        Dot { radius: DOT_R, color: PaletteIndex::new(light) }.render(fb, (x + 10, chip.y + chip.h / 2));
                    }
                    text_x += DOT_ROOM;
                    light
                }
            };
            text(fb, text_x, y, badge.text, ink);
            right = x - 6;
        }
        let mut x = rect.x + 8;
        for (i, part) in self.path.iter().enumerate() {
            let last = i + 1 == self.path.len();
            if x + tall_width(part) + 20 > right {
                break;
            }
            if i > 0 {
                text(fb, x, y, ">", 10);
                x += 16;
            }
            let drop = if last { (self.roll * 6.0).round() as i32 } else { 0 };
            text(fb, x, y + drop, part, if last { 6 } else { 5 });
            x += tall_width(part) + 10;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    const NAMES: [&str; 4] = ["PATTERN", "GRANULAR", "SPECTRAL", "ARRANGER"];

    fn draw(active: usize, offset: f32) -> IndexedFramebuffer {
        let mut fb = IndexedFramebuffer::default();
        NavBar { names: &NAMES, active, offset, path: &["GRN1"], roll: 0.0, badges: &[], keys: ["L1", "R1"] }
            .render(&mut fb, Rect::new(0, 0, 640, NAV_H));
        fb
    }

    /// The badge stays solid red with its lettering; only the dot, as tall as it is wide,
    /// comes and goes.
    #[test]
    fn record_badge_flashes_only_its_round_dot() {
        let badge = |lit| {
            let mut fb = IndexedFramebuffer::default();
            let badges = [Badge { text: "REC", style: BadgeStyle::Record { lit } }];
            NavBar { names: &NAMES, active: 0, offset: 0.0, path: &[], roll: 0.0, badges: &badges, keys: ["L1", "R1"] }
                .render(&mut fb, Rect::new(0, 0, 640, NAV_H));
            fb
        };
        let (on, off) = (badge(true), badge(false));
        let changed: Vec<(i32, i32)> = (0..NAV_H)
            .flat_map(|y| (0..640).map(move |x| (x, y)))
            .filter(|&(x, y)| on.get_pixel(x, y) != off.get_pixel(x, y))
            .collect();
        let (xs, ys): (Vec<i32>, Vec<i32>) = changed.into_iter().unzip();
        let span = |v: &[i32]| v.iter().max().unwrap() - v.iter().min().unwrap();
        assert_eq!(span(&xs), span(&ys));
        assert!(span(&xs) < 12, "nothing but the dot changes");
        assert!(off.get_pixel(xs[0], ys[0]) == PaletteIndex::REC, "red behind the dot");
    }

    /// The active tab is centred at rest and off centre mid-slide, and nothing leaves the bar.
    #[test]
    fn strip_centres_the_active_tab_and_slides() {
        let amber = |fb: &IndexedFramebuffer| {
            let xs: Vec<i32> = (36..604).filter(|&x| fb.get_pixel(x, 5).0 == 6).collect();
            (xs[0] + xs[xs.len() - 1]) / 2
        };
        for active in 0..NAMES.len() {
            assert!((amber(&draw(active, 0.0)) - 320).abs() <= 1);
        }
        assert!(amber(&draw(1, 0.5)) > 340 && amber(&draw(1, -0.5)) < 300);
        let fb = draw(1, 0.3);
        assert!((0..640).all(|x| fb.get_pixel(x, NAV_H).0 == 0));
    }
}
