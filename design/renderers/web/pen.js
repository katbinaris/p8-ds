// The drum pictures' operations, kept apart from `ops.js` for size.
import { f } from './expr.js';

// The drum pictures' pen (`drum_pen.rs`): shapes and lines on a grid of 3 px cells, `g` being
// the grid as a rectangle (x, y of its corner, w = h = cells across). Points are in a 100 x 100 box.
const CELL = 3;
const cellOf = (g, p) => { const k = f(g.w / 100); return [Math.floor(f(p[0] * k)), Math.floor(f(p[1] * k))]; };
function put(fb, g, x, y, w, c) { // `w` cells of one row, from (x, y)
  const from = Math.max(x, 0), to = Math.min(x + w, g.w);
  if (y >= 0 && y < g.w && to > from) fb.fill(g.x + from * CELL, g.y + y * CELL, (to - from) * CELL, CELL, c);
}
// Which cell centres lie in the polygon, a row of 0/1 each.
function inside(g, pts) {
  const k = f(g.w / 100), rows = [];
  for (let y = 0; y < g.w; y++) {
    const at = f(f(y + 0.5) / k), cuts = [], row = new Uint8Array(g.w);
    let before = pts.length - 1;
    pts.forEach(([ax, ay], i) => {
      const [bx, by] = pts[before];
      before = i;
      if ((ay > at) !== (by > at)) cuts.push(f(f(f(f(bx - ax) * f(at - ay)) / f(by - ay)) + ax));
    });
    cuts.sort((a, b) => a - b);
    for (let i = 0; i + 1 < cuts.length; i += 2) {
      const from = Math.min(Math.max(Math.ceil(f(f(cuts[i] * k) - 0.5)), 0), g.w);
      const to = Math.min(Math.max(Math.ceil(f(f(cuts[i + 1] * k) - 0.5)), 0), g.w);
      for (let x = from; x < to; x++) row[x] = 1;
    }
    rows.push(row);
  }
  return rows;
}
// Colours the polygon with `shade(x, y)`; `ink` rings it with a one-cell line.
function area(fb, g, pts, shade, ink) {
  const m = inside(g, pts), at = (y, x) => (y >= 0 && y < g.w && x >= 0 && x < g.w ? m[y][x] : 0);
  for (let y = 0; y < g.w; y++)
    for (let x = 0; x < g.w; x++) {
      if (!m[y][x]) continue;
      const deep = at(y, x - 1) && at(y, x + 1) && at(y - 1, x) && at(y + 1, x);
      put(fb, g, x, y, 1, ink !== null && !deep ? ink : shade(x, y));
    }
}
// Light, middle and dark from `from` to `to` across the shape, dithered where they meet.
const lit = (g, from, to, ramp) => {
  const k = f(g.w / 100), a = f(from * k), w = Math.max(f(f(to - from) * k), 1);
  return (x, y) => {
    const u = f(f(x - a) / w), even = (x + y) % 2 === 0;
    return u < f(0.22) ? ramp[0] : u < f(0.30) ? (even ? ramp[0] : ramp[1]) : u < f(0.66) ? ramp[1] : u < f(0.76) ? (even ? ramp[1] : ramp[2]) : ramp[2];
  };
};
// A pixel line `w` cells thick, without doubled corners.
function penLine(fb, g, pts, w, c) {
  const cells = [];
  for (let n = 0; n + 1 < pts.length; n++) {
    let [x, y] = cellOf(g, pts[n]);
    const [x1, y1] = cellOf(g, pts[n + 1]);
    const dx = Math.abs(x1 - x), dy = -Math.abs(y1 - y), sx = x < x1 ? 1 : -1, sy = y < y1 ? 1 : -1;
    let e = dx + dy;
    for (;;) {
      const last = cells[cells.length - 1];
      if (!last || last[0] !== x || last[1] !== y) cells.push([x, y]);
      if (x === x1 && y === y1) break;
      const e2 = 2 * e;
      if (e2 >= dy) { e += dy; x += sx; }
      if (e2 <= dx) { e += dx; y += sy; }
    }
  }
  for (let i = 1; i + 1 < cells.length; i++) {
    const a = cells[i - 1], b = cells[i + 1];
    if (Math.abs(a[0] - b[0]) === 1 && Math.abs(a[1] - b[1]) === 1) cells.splice(i, 1);
  }
  for (const [x, y] of cells) for (let dx = 0; dx < w; dx++) for (let dy = 0; dy < w; dy++) put(fb, g, x + dx, y + dy, 1, c);
}

export const PEN_OPS = {
  // The drum pen: `pen-area` one colour, `pen-lit` three shades across `from`..`to`, `pen-check`
  // two colours on a chequer; `ink` (or null) rings the shape. `pen-cell` is one cell, `pen-line` a line.
  'pen-area': (fb, a) => area(fb, a.grid, a.pts, () => a.color, a.ink),
  'pen-lit': (fb, a) => area(fb, a.grid, a.pts, lit(a.grid, a.from, a.to, a.ramp), a.ink),
  'pen-check': (fb, a) => area(fb, a.grid, a.pts, (x, y) => ((x + y) % 2 === 0 ? a.a : a.b), null),
  'pen-line': (fb, a) => penLine(fb, a.grid, a.pts, a.width, a.color),
};
