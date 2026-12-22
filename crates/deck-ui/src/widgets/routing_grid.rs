//! Where each sound goes: a row for each channel, one large cell for each switch or send.

use super::{Align, Label, LabelSize, Switch};
use crate::draw::{focus_ring, tall_width, GAP};
use crate::layout::Rect;
use p8_core::{FramebufferTarget, PaletteIndex};

pub struct RouteCell<'a> {
    /// A switch that is on.
    pub lit: bool,
    /// A send's level, 0.0 where there is none.
    pub send: f32,
    pub text: &'a str,
}

pub struct RoutingGrid<'a> {
    pub channels: &'a [&'a str],
    pub columns: &'a [&'a str],
    /// Row by row, one for each column.
    pub cells: &'a [RouteCell<'a>],
    /// `(channel, column)`.
    pub cursor: (usize, usize),
    /// Room for the channel names.
    pub name_w: i32,
}

impl RoutingGrid<'_> {
    pub fn render(&self, fb: &mut dyn FramebufferTarget, rect: Rect) {
        if self.channels.is_empty() || self.columns.is_empty() {
            return;
        }
        let (header, body) = rect.split_top(20);
        let width = (rect.w - self.name_w) / self.columns.len() as i32;
        let height = body.h / self.channels.len() as i32;
        let column = |c: usize, y: i32, h: i32| Rect::new(rect.x + self.name_w + c as i32 * width + 2, y, width - 4 - 2 * GAP, h - GAP);
        for (c, name) in self.columns.iter().enumerate() {
            let color = PaletteIndex::new(if c == self.cursor.1 { 6 } else { 11 });
            Label { text: name, size: LabelSize::Tall, align: Align::Centre, color }.render(fb, column(c, header.y, 18));
        }
        for (channel, name) in self.channels.iter().enumerate() {
            let y = body.y + channel as i32 * height;
            let color = PaletteIndex::new(if channel == self.cursor.0 { 6 } else { 5 });
            let label = Label { text: name, size: LabelSize::Tall, align: Align::Left, color };
            label.render(fb, Rect::new(rect.x + 4, y, tall_width(name), height));
            for c in 0..self.columns.len() {
                let Some(cell) = self.cells.get(channel * self.columns.len() + c) else { return };
                let at = column(c, y + 2, height - 4);
                let send = cell.send > 0.0;
                let ink = if cell.lit { 0 } else if send { 6 } else { 10 };
                Switch {
                    label: cell.text,
                    face: PaletteIndex::new(if cell.lit { 6 } else { 2 }),
                    ink: PaletteIndex::new(ink),
                    ring: None,
                    rounded: true,
                    lift: 1,
                    bar: send.then_some(cell.send),
                    bar_color: PaletteIndex::new(6),
                }
                .render(fb, at);
                if (channel, c) == self.cursor {
                    focus_ring(fb, at, PaletteIndex::new(15));
                }
            }
        }
    }
}
