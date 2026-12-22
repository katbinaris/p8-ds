// The operations no recipe uses, drawn for their pages on the site. Each matches its Rust source
// (named in the contract) pixel for pixel; the pictures drawn through them are only samples.
import { CellSurface, CELL_OPS, presentCells } from './cells.js';
import { f } from './expr.js';
import { BAYER, OPS, paint, squares } from './ops.js';

// `draw.rs#fill_rect_dithered`: `a` where the 4x4 matrix is below `threshold`, else `b`.
function dither(fb, [x, y, w, h], a, b, threshold) {
  for (let row = y; row < y + h; row++)
    for (let col = x; col < x + w; col++) fb.set(col, row, BAYER[((row % 4) + 4) % 4][((col % 4) + 4) % 4] < threshold ? a : b);
}

// `draw.rs#draw_circle`: the midpoint circle, 1 px.
function circle(fb, cx, cy, radius, c) {
  let x = radius, y = 0, err = 0;
  while (x >= y) {
    for (const [dx, dy] of [[x, y], [y, x], [-y, x], [-x, y], [-x, -y], [-y, -x], [y, -x], [x, -y]]) fb.set(cx + dx, cy + dy, c);
    y += 1;
    err += 1 + 2 * y;
    if (2 * (err - x) + 1 > 0) { x -= 1; err += 1 - 2 * x; }
  }
}

// Inside tests for `smooth.rs#paint`, which takes any function: data can only name one of these.
export const SHAPES = {
  'diamond': r => (x, y) => f(Math.abs(x) + Math.abs(y)) <= r,
  'half-disc': r => (x, y) => y <= 0 && squares(x, y) <= f(r * r),
  'cross': r => {
    const arm = f(r / 4);
    return (x, y) => (Math.abs(x) <= arm && Math.abs(y) <= r) || (Math.abs(y) <= arm && Math.abs(x) <= r);
  },
};

// `shift.rs#Shifted`: writes land moved by (dx, dy), only inside `clip`; reads are moved too.
export function shifted(inner, dx, dy, [left, top, w, h]) {
  return {
    palette: inner.palette,
    set(x, y, c) {
      const tx = x + dx, ty = y + dy;
      if (tx >= left && ty >= top && tx < left + w && ty < top + h) inner.set(tx, ty, c);
    },
    fill(x, y, wide, tall, c) {
      const from = Math.max(x + dx, left), upper = Math.max(y + dy, top);
      const to = Math.min(x + dx + wide, left + w), lower = Math.min(y + dy + tall, top + h);
      if (from < to && upper < lower) inner.fill(from, upper, to - from, lower - upper, c);
    },
    get: (x, y) => inner.get(x + dx, y + dy),
  };
}

// `widgets/pixel_grid.rs#Grid`: 3 px cells, an odd number across, centred in `rect`.
const MIRROR_PX = 3;
export function mirrorGrid(fb, [rx, ry, rw, rh], font) {
  const w = (Math.trunc(rw / MIRROR_PX) - 1) | 1, h = Math.trunc(rh / MIRROR_PX);
  const left = rx + Math.trunc((rw - w * MIRROR_PX) / 2);
  const block = (x, y, wide, tall, c) => {
    const x1 = Math.min(x + wide, w), y1 = Math.min(y + tall, h), x0 = Math.max(x, 0), y0 = Math.max(y, 0);
    if (x1 > x0 && y1 > y0) fb.fill(left + x0 * MIRROR_PX, ry + y0 * MIRROR_PX, (x1 - x0) * MIRROR_PX, (y1 - y0) * MIRROR_PX, c);
  };
  const put = (x, y, c) => block(x, y, 1, 1, c);
  return {
    w, h, mid: Math.trunc(w / 2), block, put,
    pair(x, y, c) { put(x, y, c); put(w - 1 - x, y, c); },
    ring(cx, cy, r, c, dotted) {
      for (let dy = -r - 1; dy <= r + 1; dy++)
        for (let dx = -r - 1; dx <= r + 1; dx++) {
          const d = f(Math.sqrt(dx * dx + dy * dy));
          if (Math.abs(f(d - r)) < 0.5 && (!dotted || (Math.abs(dx) + Math.abs(dy)) % 3 === 0)) put(cx + dx, cy + dy, c);
        }
    },
    disc(cx, cy, r, c) {
      for (let dy = -r; dy <= r; dy++) {
        const reach = f(r + f(0.35)), half = Math.trunc(f(Math.sqrt(Math.max(f(f(reach * reach) - dy * dy), 0))));
        block(cx - half, cy + dy, 2 * half + 1, 1, c);
      }
    },
    text(x, y, text, color) {
      OPS['text-scaled'](fb, { at: [left + x * MIRROR_PX, ry + y * MIRROR_PX], text, color, scale: MIRROR_PX }, font);
    },
  };
}

export const EXTRA_OPS = {
  'dither': (fb, a) => dither(fb, a.rect, a.a, a.b, a.threshold),
  'circle': (fb, a) => circle(fb, a.cx, a.cy, a.radius, a.color),
  'shape': (fb, a) => paint(fb, ...a.at, a.reach, SHAPES[a.shape]?.(a.reach) ?? (() => false), a.color),
  // Sample picture drawn through the moved target: a box, a disc and a diagonal.
  'clip-shift': (fb, a) => {
    const to = shifted(fb, a.dx, a.dy, a.clip);
    OPS.outline(to, { rect: [4, 4, 56, 24], color: a.color });
    OPS.disc(to, { at: [32, 16], r: 9, color: a.color });
    OPS.line(to, { from: [4, 27], to: [59, 4], color: a.color });
  },
  // `pixel.rs#Canvas`: a sample on a canvas of 4 px cells, copied to the screen moved by `shake`.
  'pixel-canvas': (fb, a, font) => {
    const cells = new CellSurface(fb.palette, 0);
    CELL_OPS['cell-poly'](cells, { contours: [[[2, 20], [11, 3], [20, 20]], [[8, 17], [11, 10], [14, 17]]], color: a.color });
    CELL_OPS['cell-ellipse'](cells, { at: [28, 10], r: [7, 6], color: a.color });
    CELL_OPS['cell-line'](cells, { from: [22, 21], to: [37, 17], width: 2, color: a.color });
    CELL_OPS['cell-dither'](cells, { rect: [37, 2, 10, 12], color: a.color, level: a.level });
    OPS['text-scaled'](cells, { at: [39, 17], text: 'P8', color: a.color, scale: 1 }, font);
    presentCells(fb, cells, a.shake);
  },
  // Sample picture: a mirrored pattern round the middle column.
  'mirror-grid': (fb, a, font) => {
    const g = mirrorGrid(fb, a.rect, font), cy = Math.trunc(g.h / 2);
    g.ring(g.mid, cy, a.radius, a.color, false);
    g.ring(g.mid, cy, a.radius + 4, a.color, true);
    g.disc(g.mid, cy, 3, a.color);
    for (let i = 0; i < 6; i++) g.pair(2 + i, cy - i, a.color);
    g.text(1, 1, 'P8', a.color);
  },
};
