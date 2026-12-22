use super::*;
use crate::framebuffer::IndexedFramebuffer;
use p8_core::PALETTE;

const KINDS: [DrumKind; 8] = [
    DrumKind::Kick,
    DrumKind::Snare,
    DrumKind::Clap,
    DrumKind::Rim,
    DrumKind::ClosedHat,
    DrumKind::OpenHat,
    DrumKind::Tom,
    DrumKind::Cowbell,
];

fn drawn(icon: DrumIcon) -> Vec<u8> {
    let mut fb = IndexedFramebuffer::new(PALETTE);
    icon.render(&mut fb, Rect::new(20, 20, 210, 210));
    fb.pixels.to_vec()
}

#[test]
fn every_picture_reacts_to_its_knobs_and_to_a_hit() {
    for kind in KINDS {
        let base = DrumIcon { kind, tune: 0.5, decay: 0.5, extra: 0.5, tone: 0.5, warmth: 0.5, hit: 0.0 };
        let still = drawn(base);
        for turned in [
            DrumIcon { tune: 0.0, ..base },
            DrumIcon { decay: 1.0, ..base },
            DrumIcon { extra: 1.0, ..base },
            DrumIcon { warmth: 1.0, ..base },
            DrumIcon { hit: 1.0, ..base },
        ] {
            assert!(drawn(turned) != still, "{}", kind as usize);
        }
    }
}

#[test]
fn every_miniature_is_drawn_inside_its_cell() {
    for kind in KINDS {
        let art = sprite(kind);
        assert!(art.len() <= 22 && art.iter().all(|row| row.len() == art[0].len() && row.len() <= 24));
        let mut fb = IndexedFramebuffer::new(PALETTE);
        DrumIcon::render_mini(kind, &mut fb, Rect::new(100, 100, 76, 70));
        assert!(fb.pixels.iter().any(|&p| p != 0));
    }
}
