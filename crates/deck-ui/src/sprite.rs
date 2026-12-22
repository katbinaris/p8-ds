//! Small pictures that are costly to draw and seldom change, kept and copied back. A sprite
//! is drawn once into its own target; pixels never written stay see-through.

use p8_core::{FramebufferTarget, PaletteIndex};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const CLEAR: u8 = 0xFF;
/// Sprites kept before starting over; a screen holds far fewer.
const KEPT: usize = 256;

pub struct Sprite {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

impl Sprite {
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.width && y < self.height).then(|| (y * self.width + x) as usize)
    }

    /// Copies the drawn pixels so the sprite's `(0, 0)` lands on `(x, y)`.
    pub fn draw(&self, fb: &mut dyn FramebufferTarget, x: i32, y: i32) {
        for (row, pixels) in self.pixels.chunks(self.width.max(1) as usize).enumerate() {
            let mut from = 0;
            for run in pixels.split(|&p| p == CLEAR) {
                if !run.is_empty() {
                    fb.blit(x + from, y + row as i32, run);
                }
                from += run.len() as i32 + 1;
            }
        }
    }
}

impl FramebufferTarget for Sprite {
    fn width(&self) -> usize {
        self.width as usize
    }

    fn height(&self) -> usize {
        self.height as usize
    }

    fn clear(&mut self, color: PaletteIndex) {
        self.pixels.fill(color.0);
    }

    fn set_pixel(&mut self, x: i32, y: i32, color: PaletteIndex) {
        if let Some(i) = self.index(x, y) {
            self.pixels[i] = color.0 & 0x0F;
        }
    }

    /// Unwritten pixels read as black, so smooth edges blend as they would on a panel.
    fn get_pixel(&self, x: i32, y: i32) -> PaletteIndex {
        let value = self.index(x, y).map_or(CLEAR, |i| self.pixels[i]);
        PaletteIndex::new(if value == CLEAR { 0 } else { value })
    }
}

thread_local! {
    static CACHE: RefCell<HashMap<u64, Rc<Sprite>>> = RefCell::new(HashMap::new());
}

/// The sprite for `key`, drawn by `make` the first time. `key` must cover everything the
/// picture depends on.
pub fn cached(key: u64, width: i32, height: i32, make: impl FnOnce(&mut Sprite)) -> Rc<Sprite> {
    if let Some(sprite) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return sprite;
    }
    let mut sprite = Sprite { width, height, pixels: vec![CLEAR; (width.max(0) * height.max(0)) as usize] };
    make(&mut sprite);
    let sprite = Rc::new(sprite);
    CACHE.with(|c| {
        let mut cache = c.borrow_mut();
        if cache.len() >= KEPT {
            cache.clear();
        }
        cache.insert(key, sprite.clone());
    });
    sprite
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedFramebuffer;

    #[test]
    fn a_sprite_is_made_once_and_leaves_the_rest_alone() {
        let mut made = 0;
        let mut fb = IndexedFramebuffer::default();
        fb.clear(PaletteIndex::new(5));
        for _ in 0..3 {
            cached(77, 4, 2, |s| {
                made += 1;
                s.set_pixel(1, 0, PaletteIndex::new(6));
            })
            .draw(&mut fb, 10, 20);
        }
        assert_eq!(made, 1);
        assert_eq!((fb.get_pixel(11, 20).0, fb.get_pixel(10, 20).0, fb.get_pixel(12, 20).0), (6, 5, 5));
    }
}
