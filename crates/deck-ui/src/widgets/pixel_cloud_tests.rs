use super::*;
use crate::IndexedFramebuffer;

fn draw(yaw: f32, tilt: f32, harmonics: bool, time: f32, rect: Rect) -> IndexedFramebuffer {
    let heights = [0.8; 32 * 12];
    let marks = [(1.0, 1.0), (0.0, 0.3)];
    let lane = |label, active| CloudLane { heights: &heights, cols: 32, rows: 12, head: 1.0, window: 0.3, marks: &marks, travel: 0.1, travel_secs: 0.16, label, active };
    let mut fb = IndexedFramebuffer::default();
    PixelCloud { lanes: &[lane("A", true), lane("B", false)], yaw, tilt, harmonics, energy: 1.0, time }
        .render(&mut fb, rect);
    fb
}

fn changed(a: &IndexedFramebuffer, b: &IndexedFramebuffer) -> usize {
    a.pixels.iter().zip(b.pixels.iter()).filter(|(x, y)| x != y).count()
}

#[test]
fn turning_tilting_shape_and_time_all_change_the_picture() {
    let rect = Rect::new(20, 30, 440, 200);
    let base = draw(30.0, 30.0, false, 0.0, rect);
    for other in [draw(45.0, 30.0, false, 0.0, rect), draw(30.0, 75.0, false, 0.0, rect), draw(30.0, 30.0, true, 0.0, rect), draw(30.0, 30.0, false, 0.4, rect)] {
        assert!(changed(&base, &other) > 200);
    }
}

#[test]
fn pixels_stay_inside_the_rect_from_every_side() {
    let rect = Rect::new(60, 60, 440, 200);
    for yaw in (-180..180).step_by(45) {
        for (tilt, harmonics) in [(0.0, false), (90.0, true)] {
            let fb = draw(yaw as f32, tilt, harmonics, 1.0, rect);
            for y in 0..480 {
                for x in 0..640 {
                    if fb.get_pixel(x, y).0 != 0 {
                        assert!(x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h, "yaw {yaw} tilt {tilt} at {x},{y}");
                    }
                }
            }
        }
    }
}
