use super::*;
use crate::IndexedFramebuffer;

fn draw(value: f32, focused: bool, dimmed: bool, rect: Rect) -> IndexedFramebuffer {
    let mut fb = IndexedFramebuffer::default();
    RotaryDial { label: "", value, value_text: "", focused, dimmed, bipolar: false, pulse: 0.0 }.render(&mut fb, rect);
    fb
}

/// Dimmed (no lit arc) and pointing straight up, the outline of the knob is the same left and right of its centre.
#[test]
fn outline_is_mirror_symmetric() {
    let fb = draw(0.5, false, true, Rect::new(0, 0, 100, 100));
    for y in 0..100 {
        for x in 1..=26 {
            // Index 1 is all but black: a sliver of an edge, which may fall either way.
            let lit = |x: i32| fb.get_pixel(x, y).0 > 1;
            assert_eq!(lit(50 - x), lit(50 + x), "at {x},{y}");
        }
    }
}

#[test]
fn stays_inside_its_rect_at_every_size() {
    for (w, h) in [(56, 44), (60, 71), (120, 100)] {
        let rect = Rect::new(100, 100, w, h);
        for value in [0.0, 0.3, 1.0] {
            let fb = draw(value, true, false, rect);
            for y in 0..480 {
                for x in 0..640 {
                    if fb.get_pixel(x, y).0 != 0 {
                        assert!(x >= rect.x && x < rect.x + w && y >= rect.y && y < rect.y + h, "{w}x{h}: {x},{y}");
                    }
                }
            }
        }
    }
}

#[test]
fn value_focus_and_dimming_change_the_picture() {
    let rect = Rect::new(0, 0, 80, 80);
    let base = draw(0.3, false, false, rect);
    for other in [draw(0.7, false, false, rect), draw(0.3, true, false, rect), draw(0.3, false, true, rect)] {
        assert!(base.pixels != other.pixels);
    }
}
