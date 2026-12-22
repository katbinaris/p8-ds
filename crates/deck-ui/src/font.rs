//! The pixel font. Its glyphs and metrics come from `design/tokens/`.

pub use crate::tokens::{ADVANCE, GLYPH_H, GLYPH_W};

/// Width in pixels of a line of text.
pub fn text_width(text: &str) -> i32 {
    text.chars().count() as i32 * ADVANCE
}

pub fn glyph_bitmap(ch: char) -> [u8; GLYPH_H as usize] {
    crate::tokens::glyph(ch.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_digits_and_used_punctuation_have_glyphs() {
        let missing = glyph_bitmap('\u{1}');
        for ch in ('A'..='Z').chain('0'..='9').chain("-:/[]%.,&><+=#()'!?_".chars()) {
            assert_ne!(glyph_bitmap(ch), missing, "{ch}");
        }
    }
}
