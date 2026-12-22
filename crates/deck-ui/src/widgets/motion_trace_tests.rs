use super::*;
use crate::IndexedFramebuffer;

fn count(fb: &IndexedFramebuffer, color: PaletteIndex) -> usize {
    fb.pixels.iter().filter(|&&p| p == color.0).count()
}

#[test]
fn a_flat_lane_has_no_curve_and_recording_underlines_in_red() {
    let draw = |values: &[i8], marked: u64| {
        let mut fb = IndexedFramebuffer::default();
        let lane = CurveLane { name: "", dimmed: false, name_w: 80, columns: 16, values, head: None, marked, recording: true };
        lane.render(&mut fb, Rect::new(10, 100, 400, 38));
        (count(&fb, PaletteIndex::MOTION), count(&fb, PaletteIndex::REC))
    };
    assert_eq!(draw(&[0; 64], 0), (0, 0));
    let mut values = [0; 64];
    values[8..16].fill(30);
    let (amber, red) = draw(&values, 0xFF00);
    assert!(amber > 0 && red > 0);
}

#[test]
fn a_trace_stays_inside_its_box_and_breaks_where_it_is_erased() {
    let draw = |erased: u64| {
        let mut fb = IndexedFramebuffer::default();
        let values: [f32; 64] = std::array::from_fn(|i| i as f32 / 32.0);
        KnobTrace { values: &values, head: None, recording: false, erased }.render(&mut fb, Rect::new(100, 100, 101, TRACE_H));
        let outside = (0..fb.pixels.len())
            .filter(|&i| fb.pixels[i] == PaletteIndex::MOTION.0)
            .filter(|&i| {
                let (x, y) = (i % 640, i / 640);
                !(100..201).contains(&x) || !(100..100 + TRACE_H as usize).contains(&y)
            })
            .count();
        assert_eq!(outside, 0);
        count(&fb, PaletteIndex::MOTION)
    };
    assert!(draw(!0) < draw(0));
}
