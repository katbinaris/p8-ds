use crate::color::{ColorLut, PaletteIndex, PALETTE};

pub trait FramebufferTarget {
    fn width(&self) -> usize;
    fn height(&self) -> usize;
    fn clear(&mut self, color: PaletteIndex);
    fn set_pixel(&mut self, x: i32, y: i32, color: PaletteIndex);
    fn get_pixel(&self, x: i32, y: i32) -> PaletteIndex;

    /// The colours the indices stand for: smooth edges are mixed against these.
    fn palette(&self) -> &ColorLut {
        &PALETTE
    }

    /// Changes the colours. Targets with fixed colours ignore it.
    fn set_palette(&mut self, _palette: &ColorLut) {}

    /// Fills a `w` by `h` block. Targets that can do it a row at a time should: going pixel
    /// by pixel through this trait is what drawing spends most of its time on.
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: PaletteIndex) {
        for row in y..y.saturating_add(h) {
            for column in x..x.saturating_add(w) {
                self.set_pixel(column, row, color);
            }
        }
    }

    /// Writes a run of palette indices starting at `(x, y)`.
    fn blit(&mut self, x: i32, y: i32, row: &[u8]) {
        for (i, &index) in row.iter().enumerate() {
            self.set_pixel(x + i as i32, y, PaletteIndex::new(index));
        }
    }
}
