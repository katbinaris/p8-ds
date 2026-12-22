use p8_core::{ColorLut, FramebufferTarget, PaletteIndex, PALETTE};

pub const SCREEN_W: usize = crate::tokens::SCREEN_W as usize;
pub const SCREEN_H: usize = crate::tokens::SCREEN_H as usize;

pub struct IndexedFramebuffer {
    pub pixels: Box<[u8; SCREEN_W * SCREEN_H]>,
    pub palette: ColorLut,
}

impl Default for IndexedFramebuffer {
    fn default() -> Self {
        Self::new(PALETTE)
    }
}

impl IndexedFramebuffer {
    pub fn new(palette: ColorLut) -> Self {
        Self {
            pixels: Box::new([0u8; SCREEN_W * SCREEN_H]),
            palette,
        }
    }

    pub fn blit_rgba(&self, out_rgba: &mut [u8]) {
        for (idx, chunk) in self.pixels.iter().zip(out_rgba.chunks_exact_mut(4)) {
            let c = self.palette[(*idx & 0x0F) as usize];
            chunk.copy_from_slice(&c);
        }
    }

    pub fn blit_argb_u32(&self, out_argb: &mut [u32]) {
        for (idx, dst) in self.pixels.iter().zip(out_argb.iter_mut()) {
            let [r, g, b, a] = self.palette[(*idx & 0x0F) as usize];
            *dst = ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
        }
    }
}

impl FramebufferTarget for IndexedFramebuffer {
    fn palette(&self) -> &ColorLut {
        &self.palette
    }

    fn set_palette(&mut self, palette: &ColorLut) {
        self.palette = *palette;
    }

    #[inline]
    fn width(&self) -> usize {
        SCREEN_W
    }

    #[inline]
    fn height(&self) -> usize {
        SCREEN_H
    }

    fn clear(&mut self, color: PaletteIndex) {
        self.pixels.fill(color.0 & 0x0F);
    }

    #[inline]
    fn set_pixel(&mut self, x: i32, y: i32, color: PaletteIndex) {
        if x >= 0 && y >= 0 && (x as usize) < SCREEN_W && (y as usize) < SCREEN_H {
            self.pixels[(y as usize) * SCREEN_W + (x as usize)] = color.0 & 0x0F;
        }
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: PaletteIndex) {
        let (left, right) = (x.max(0), x.saturating_add(w).min(SCREEN_W as i32));
        let (top, bottom) = (y.max(0), y.saturating_add(h).min(SCREEN_H as i32));
        if left >= right {
            return;
        }
        for row in top..bottom {
            let start = row as usize * SCREEN_W;
            self.pixels[start + left as usize..start + right as usize].fill(color.0 & 0x0F);
        }
    }

    fn blit(&mut self, x: i32, y: i32, row: &[u8]) {
        if y < 0 || y >= SCREEN_H as i32 {
            return;
        }
        let from = (-x).max(0) as usize;
        let to = row.len().min((SCREEN_W as i32 - x).max(0) as usize);
        if from < to {
            let start = y as usize * SCREEN_W + (x + from as i32) as usize;
            self.pixels[start..start + (to - from)].copy_from_slice(&row[from..to]);
        }
    }

    #[inline]
    fn get_pixel(&self, x: i32, y: i32) -> PaletteIndex {
        if x >= 0 && y >= 0 && (x as usize) < SCREEN_W && (y as usize) < SCREEN_H {
            PaletteIndex::new(self.pixels[(y as usize) * SCREEN_W + (x as usize)])
        } else {
            PaletteIndex::new(0)
        }
    }
}
