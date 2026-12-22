#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PaletteIndex(pub u8);

impl PaletteIndex {
    /// Bright red, for recording and nothing else: no other drawing may use it.
    pub const REC: Self = Self(14);
    /// Bright amber, for recorded knob motion and nothing else.
    pub const MOTION: Self = Self(13);

    #[inline]
    pub const fn new(idx: u8) -> Self {
        Self(idx & 0x0F)
    }

    #[inline]
    pub const fn index(self) -> usize {
        (self.0 & 0x0F) as usize
    }
}

pub type ColorLut = [[u8; 4]; 16];

/// Greys and one warm yellow-amber, matching the Quadra knob's own 240x240 screen
/// (github.com/katbinaris/Quadra): pure black ground, white values, grey labels and
/// frames, amber for what is selected or live.
pub const PALETTE_QUADRA_MONO: ColorLut = [
    [0x00, 0x00, 0x00, 0xFF], // 0: Black (canvas)
    [0x0A, 0x0A, 0x0A, 0xFF], // 1: Near black (panel ground)
    [0x26, 0x26, 0x26, 0xFF], // 2: Dark grey (idle cells, tracks)
    [0x3A, 0x3A, 0x3A, 0xFF], // 3: Frame grey (frames, rules, unlit)
    [0x8A, 0x8A, 0x8A, 0xFF], // 4: Label grey (secondary text, keycap lip)
    [0xE4, 0xE4, 0xE4, 0xFF], // 5: Light (values, keycap top)
    [0xFF, 0xC9, 0x4D, 0xFF], // 6: Amber (selected, live, focused)
    [0xB0, 0x82, 0x24, 0xFF], // 7: Deep amber (amber keycap lip, trails)
    [0x1A, 0x1A, 0x1A, 0xFF], // 8: Dither step 1
    [0x30, 0x30, 0x30, 0xFF], // 9: Dither step 2
    [0x5E, 0x5E, 0x5E, 0xFF], // 10: Dither step 3
    [0xB5, 0xB5, 0xB5, 0xFF], // 11: Dither step 4
    [0x4A, 0x38, 0x14, 0xFF], // 12: Dim amber
    [0xFF, 0xE0, 0x8A, 0xFF], // 13: Bright amber highlight
    [0xDC, 0x14, 0x14, 0xFF], // 14: Record red (REC only)
    [0xFF, 0xFF, 0xFF, 0xFF], // 15: White peak
];

/// Retro warm grey, cream and brick: the colours the app draws with. Every text pair is at
/// least 5:1 and the selection stands 1.8:1 from the values.
pub const PALETTE_RETRO_GREY: ColorLut = [
    [0x2A, 0x27, 0x23, 0xFF], // 0: Canvas
    [0x33, 0x30, 0x2B, 0xFF], // 1: Panel ground
    [0x3B, 0x36, 0x31, 0xFF], // 2: Idle cells, tracks
    [0x5D, 0x55, 0x48, 0xFF], // 3: Frames, rules, unlit
    [0xBD, 0xB0, 0x9C, 0xFF], // 4: Label grey (secondary text, keycap lip)
    [0xEE, 0xE3, 0xCB, 0xFF], // 5: Cream (values, keycap top)
    [0xE0, 0x9A, 0x7C, 0xFF], // 6: Brick (selected, live, focused)
    [0x8E, 0x66, 0x54, 0xFF], // 7: Deep brick (brick keycap lip, trails)
    [0x37, 0x33, 0x2E, 0xFF], // 8: Dither step 1
    [0x4C, 0x46, 0x3C, 0xFF], // 9: Dither step 2
    [0x8D, 0x82, 0x72, 0xFF], // 10: Dither step 3
    [0xD6, 0xCA, 0xB4, 0xFF], // 11: Dither step 4
    [0x5F, 0x4C, 0x42, 0xFF], // 12: Dim brick
    [0xE8, 0xC5, 0x47, 0xFF], // 13: Amber (recorded motion only)
    [0xDC, 0x14, 0x14, 0xFF], // 14: Record red (REC only)
    [0xE5, 0xA9, 0x90, 0xFF], // 15: Peak
];

/// Retro cream light, brown ink and brick: the light theme. The same roles as the warm grey,
/// so slot 0 is the ground and slot 5 the values, here dark ones.
pub const PALETTE_RETRO_CREAM: ColorLut = [
    [0xEF, 0xE6, 0xD2, 0xFF], // 0: Canvas
    [0xE6, 0xDB, 0xC4, 0xFF], // 1: Panel ground
    [0xD9, 0xCC, 0xB2, 0xFF], // 2: Idle cells, tracks
    [0xB8, 0xA8, 0x8E, 0xFF], // 3: Frames, rules, unlit
    [0x4A, 0x3F, 0x35, 0xFF], // 4: Label brown (secondary text, keycap lip)
    [0x2B, 0x21, 0x1A, 0xFF], // 5: Ink (values, keycap top)
    [0x7A, 0x3A, 0x26, 0xFF], // 6: Brick (selected, live, focused)
    [0xAF, 0x87, 0x73, 0xFF], // 7: Pale brick (brick keycap lip, trails)
    [0xE0, 0xD4, 0xBB, 0xFF], // 8: Dither step 1
    [0xC8, 0xBA, 0xA0, 0xFF], // 9: Dither step 2
    [0x81, 0x74, 0x62, 0xFF], // 10: Dither step 3
    [0x3A, 0x30, 0x28, 0xFF], // 11: Dither step 4
    [0xC4, 0xAC, 0x93, 0xFF], // 12: Dim brick
    [0x8C, 0x66, 0x00, 0xFF], // 13: Amber, dark enough to read on cream (recorded motion only)
    [0xDC, 0x14, 0x14, 0xFF], // 14: Record red (REC only)
    [0x1C, 0x13, 0x0E, 0xFF], // 15: Peak
];

/// How light a colour reads, for choosing lettering on a fill.
pub const fn luma(color: [u8; 4]) -> u32 {
    color[0] as u32 * 299 + color[1] as u32 * 587 + color[2] as u32 * 114
}

/// The palette the app starts with.
pub const PALETTE: ColorLut = PALETTE_RETRO_GREY;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_wraps_to_four_bits() {
        assert_eq!(PaletteIndex::new(0x16).index(), 6);
        assert_eq!(PaletteIndex(0xFF).index(), 15);
    }

    #[test]
    fn every_palette_has_a_bright_red_for_recording() {
        for lut in [PALETTE_QUADRA_MONO, PALETTE_RETRO_GREY, PALETTE_RETRO_CREAM] {
            let [r, g, b, _] = lut[PaletteIndex::REC.index()];
            assert!(r > 0xD0 && g < 0x40 && b < 0x40);
            // The badge is lettered in the lighter of slots 0 and 5: it has to stand out.
            let ink = if luma(lut[0]) > luma(lut[5]) { lut[0] } else { lut[5] };
            assert!(ink[..3].iter().all(|&v| v >= 0xC0));
        }
    }

    #[test]
    fn motion_is_amber_in_every_theme() {
        for lut in [PALETTE_QUADRA_MONO, PALETTE_RETRO_GREY, PALETTE_RETRO_CREAM] {
            let [r, g, b, _] = lut[PaletteIndex::MOTION.index()];
            assert!(r >= g && g >= 0x60 && b < 0x90 && u32::from(g) > u32::from(b) + 0x40);
        }
    }

    #[test]
    fn palette_is_opaque() {
        assert!([PALETTE_QUADRA_MONO, PALETTE_RETRO_GREY, PALETTE_RETRO_CREAM].iter().flatten().all(|c| c[3] == 0xFF));
    }
}
