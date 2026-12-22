//! Whole screens at any size: the app's framebuffer is fixed at 640 x 480, so the cases of a
//! screen are drawn on a surface as large as the screen they show.

use super::{Cases, Slot};
use deck_ui::Rect;
use p8_core::{ColorLut, FramebufferTarget, PaletteIndex};

/// The screens drawn: the size, and what its case names end with.
pub(crate) const SIZES: [((i32, i32), &str); 2] = [((640, 480), ""), ((720, 720), " 720")];

struct Surface {
    w: i32,
    h: i32,
    pixels: Vec<u8>,
    palette: ColorLut,
}

impl Surface {
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }
}

impl FramebufferTarget for Surface {
    fn width(&self) -> usize {
        self.w as usize
    }

    fn height(&self) -> usize {
        self.h as usize
    }

    fn palette(&self) -> &ColorLut {
        &self.palette
    }

    fn clear(&mut self, color: PaletteIndex) {
        self.pixels.fill(color.0 & 0x0F);
    }

    fn set_pixel(&mut self, x: i32, y: i32, color: PaletteIndex) {
        if let Some(i) = self.index(x, y) {
            self.pixels[i] = color.0 & 0x0F;
        }
    }

    fn get_pixel(&self, x: i32, y: i32) -> PaletteIndex {
        PaletteIndex::new(self.index(x, y).map_or(0, |i| self.pixels[i]))
    }
}

impl Cases {
    /// Draws a screen's case in both themes on a surface of the size given.
    pub(crate) fn add_screen(&mut self, part: &str, name: &str, size: (i32, i32), ground: u8, inputs: String, draw: impl Fn(&mut dyn FramebufferTarget, Rect)) {
        for (theme, palette) in super::themes() {
            let mut fb = Surface { w: size.0, h: size.1, pixels: vec![ground; (size.0 * size.1) as usize], palette };
            draw(&mut fb, Rect::new(0, 0, size.0, size.1));
            self.keep(part, name, theme, size, ground, &Slot::default(), &inputs, fb.pixels.iter().copied());
        }
    }
}
