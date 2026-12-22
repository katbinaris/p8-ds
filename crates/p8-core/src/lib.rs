//! What a renderer of the design system needs and nothing else: the 16 palette slots, the
//! palettes, and the surface the parts are drawn on. No external dependencies.

pub mod color;
pub mod framebuffer;

pub use color::{
    luma, ColorLut, PaletteIndex, PALETTE, PALETTE_QUADRA_MONO, PALETTE_RETRO_CREAM, PALETTE_RETRO_GREY,
};
pub use framebuffer::FramebufferTarget;
