#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn inset(self, pad: i32) -> Self {
        // `Ord::max` is not const-callable on stable, so clamp by hand.
        let w = self.w - pad * 2;
        let h = self.h - pad * 2;
        Self {
            x: self.x + pad,
            y: self.y + pad,
            w: if w < 0 { 0 } else { w },
            h: if h < 0 { 0 } else { h },
        }
    }

    pub const fn split_top(self, top_h: i32) -> (Self, Self) {
        let clamped = if top_h > self.h { self.h } else { top_h };
        (
            Self::new(self.x, self.y, self.w, clamped),
            Self::new(self.x, self.y + clamped, self.w, self.h - clamped),
        )
    }

    pub const fn split_bottom(self, bottom_h: i32) -> (Self, Self) {
        let clamped = if bottom_h > self.h { self.h } else { bottom_h };
        let top_h = self.h - clamped;
        (
            Self::new(self.x, self.y, self.w, top_h),
            Self::new(self.x, self.y + top_h, self.w, clamped),
        )
    }

    pub const fn split_left(self, left_w: i32) -> (Self, Self) {
        let clamped = if left_w > self.w { self.w } else { left_w };
        (
            Self::new(self.x, self.y, clamped, self.h),
            Self::new(self.x + clamped, self.y, self.w - clamped, self.h),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inset_never_goes_negative() {
        assert_eq!(Rect::new(0, 0, 4, 4).inset(3), Rect::new(3, 3, 0, 0));
    }

    #[test]
    fn split_bottom_clamps_to_height() {
        let (top, bottom) = Rect::new(0, 0, 10, 20).split_bottom(30);
        assert_eq!((top.h, bottom.h), (0, 20));
    }
}
