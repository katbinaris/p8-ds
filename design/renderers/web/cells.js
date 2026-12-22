// The cell canvas of the boot pictures (`deck-ui/src/pixel.rs`): 160 x 120 cells, each 4 x 4
// screen pixels, drawn without smoothing. A sheet is the same canvas, see-through, to be laid
// over another.
import { f } from './expr.js';
import { BAYER, CLEAR, Surface } from './ops.js';

export const CELLS_W = 160, CELLS_H = 120;
const CELL_PX = 4;

export class CellSurface extends Surface {
  constructor(palette, fill) {
    super(CELLS_W, CELLS_H, palette, fill);
    // The box drawn in, [left, top, right, bottom], so that laying a small sheet costs its size.
    this.used = fill === CLEAR ? [CELLS_W, CELLS_H, 0, 0] : [0, 0, CELLS_W, CELLS_H];
  }
  mark(left, top, right, bottom) {
    const u = this.used;
    if (left < u[0]) u[0] = left;
    if (top < u[1]) u[1] = top;
    if (right > u[2]) u[2] = right;
    if (bottom > u[3]) u[3] = bottom;
  }
  set(x, y, c) {
    if (x >= 0 && y >= 0 && x < CELLS_W && y < CELLS_H) {
      this.pix[y * CELLS_W + x] = c;
      this.mark(x, y, x + 1, y + 1);
    }
  }
  fill(x, y, w, h, c) {
    const left = Math.max(x, 0), right = Math.min(x + w, CELLS_W), top = Math.max(y, 0), bottom = Math.min(y + h, CELLS_H);
    if (left >= right || top >= bottom) return;
    this.mark(left, top, right, bottom);
    for (let row = top; row < bottom; row++) this.pix.fill(c, row * CELLS_W + left, row * CELLS_W + right);
  }
}

// Copies the cells to the screen, moved by `shake` cells; the edge cells fill what that leaves.
export function presentCells(fb, cells, [sx, sy]) {
  for (let y = 0; y < CELLS_H; y++) {
    const source = Math.min(Math.max(y - sy, 0), CELLS_H - 1) * CELLS_W;
    for (let x = 0; x < CELLS_W; x++) {
      const c = cells.pix[source + Math.min(Math.max(x - sx, 0), CELLS_W - 1)];
      fb.fill(x * CELL_PX, y * CELL_PX, CELL_PX, CELL_PX, c === CLEAR ? 0 : c);
    }
  }
}

// `color` in the cells whose centres lie inside the contours; an inner contour makes a hole.
function cell_poly(fb, contours, color) {
  let low = Infinity, high = -Infinity;
  for (const points of contours)
    for (const p of points) { low = Math.min(low, p[1]); high = Math.max(high, p[1]); }
  const top = Math.max(Math.floor(low), 0), bottom = Math.min(Math.ceil(high), CELLS_H);
  for (let y = top; y < bottom; y++) {
    const at = y + 0.5, cuts = [];
    for (const points of contours) {
      let b = points[points.length - 1];
      for (const a of points) {
        if ((a[1] > at) !== (b[1] > at)) cuts.push(f(f(f(f(b[0] - a[0]) * f(at - a[1])) / f(b[1] - a[1])) + a[0]));
        b = a;
      }
    }
    cuts.sort((a, b) => a - b);
    for (let i = 0; i + 1 < cuts.length; i += 2) {
      const from = Math.ceil(f(cuts[i] - 0.5)), to = Math.ceil(f(cuts[i + 1] - 0.5));
      fb.fill(from, y, to - from, 1, color);
    }
  }
}

function cell_ellipse(fb, [cx, cy], rx, ry, color) {
  if (rx <= 0 || ry <= 0) return;
  for (let y = Math.floor(f(cy - ry)); y <= Math.ceil(f(cy + ry)); y++) {
    const dy = f(f(f(y + 0.5) - cy) / ry);
    if (Math.abs(dy) >= 1) continue;
    const half = f(rx * f(Math.sqrt(f(1 - f(dy * dy)))));
    const from = Math.ceil(f(f(cx - half) - 0.5)), to = Math.floor(f(f(cx + half) - 0.5));
    fb.fill(from, y, to - from + 1, 1, color);
  }
}

// A stroke `width` cells thick.
function cell_line(fb, a, b, width, color) {
  const vx = f(b[0] - a[0]), vy = f(b[1] - a[1]), half = f(width / 2);
  const steps = Math.max(Math.ceil(Math.max(Math.abs(vx), Math.abs(vy))), 1);
  for (let i = 0; i <= steps; i++) {
    const t = f(i / steps), x = f(a[0] + f(vx * t)), y = f(a[1] + f(vy * t));
    if (width <= 1) fb.set(Math.floor(x), Math.floor(y), color);
    else cell_ellipse(fb, [x, y], half, half, color);
  }
}

const cellBayer = (x, y) => BAYER[((y % 4) + 4) % 4][((x % 4) + 4) % 4];

// The sheet `from` over `fb`, moved by (dx, dy): `tint` paints it one colour (null keeps its
// own), on `level` of every 16 cells.
function cell_lay(fb, from, dx, dy, tint, level) {
  const [left, top, right, bottom] = from.used;
  for (let y = top; y < bottom; y++)
    for (let x = left; x < right; x++) {
      const c = from.pix[y * from.w + x];
      if (c !== CLEAR && cellBayer(x + dx, y + dy) < level) fb.set(x + dx, y + dy, tint === null ? c : tint);
    }
}
// The sheet with a one-cell rim of colour `rim` round it.
const CELL_AROUND = [[-1, 0], [1, 0], [0, -1], [0, 1], [1, 1], [-1, -1], [1, -1], [-1, 1]];
function cell_rimmed(fb, from, dx, dy, rim) {
  for (const [ox, oy] of CELL_AROUND) cell_lay(fb, from, dx + ox, dy + oy, rim, 16);
  cell_lay(fb, from, dx, dy, null, 16);
}

export const CELL_OPS = {
  'cell-poly': (fb, a) => cell_poly(fb, a.contours, a.color),
  'cell-ellipse': (fb, a) => cell_ellipse(fb, a.at, a.r[0], a.r[1], a.color),
  'cell-line': (fb, a) => cell_line(fb, a.from, a.to, a.width, a.color),
  // `color` on `level` of every 16 cells of a rectangle.
  'cell-dither': (fb, a) => {
    const [x, y, w, h] = a.rect;
    for (let row = Math.max(y, 0); row < Math.min(y + h, CELLS_H); row++)
      for (let col = Math.max(x, 0); col < Math.min(x + w, CELLS_W); col++) if (cellBayer(col, row) < a.level) fb.set(col, row, a.color);
  },
  'cell-lay': (fb, a) => cell_lay(fb, a.source, a.at[0], a.at[1], a.tint, a.level),
  'cell-rimmed': (fb, a) => cell_rimmed(fb, a.source, a.at[0], a.at[1], a.rim),
};
