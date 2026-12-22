// The drawing operations: all a port has to draw. They match `deck-ui/src/draw.rs` and
// `smooth.rs` pixel for pixel; shapes take the same inside tests in 32-bit floats.
// `T` is the token table of `design/tokens/`.
import { f } from './expr.js';
import { T } from './tokens.js';

export const GRID = 4, CLEAR = 255, KEPT_APART = [13, 14]; // motion and record colours

export class Surface {
  // A screen, or a see-through layer. A layer blends its edges with `palette`.
  constructor(w, h, palette, fill) {
    Object.assign(this, { w, h, palette, pix: new Uint8Array(w * h).fill(fill), clip: [0, 0, w, h], mask: null });
  }
  // From here on, notes which pixels are written, whatever their colour.
  track() { this.mask = new Uint8Array(this.w * this.h); }
  set(x, y, c) {
    const [left, top, right, bottom] = this.clip;
    if (x >= left && y >= top && x < right && y < bottom) {
      this.pix[y * this.w + x] = c;
      if (this.mask) this.mask[y * this.w + x] = 1;
    }
  }
  // Runs `draw` with writes limited to a rectangle; reads are not limited.
  clipped(rect, draw) {
    const was = this.limit(rect);
    draw();
    this.clip = was;
  }
  // Limits writes to a rectangle and returns the limit it replaces, to be put back in `clip`.
  limit([x, y, w, h]) {
    const was = this.clip;
    this.clip = [Math.max(x, was[0]), Math.max(y, was[1]), Math.min(x + w, was[2]), Math.min(y + h, was[3])];
    return was;
  }
  get(x, y) {
    const v = x >= 0 && y >= 0 && x < this.w && y < this.h ? this.pix[y * this.w + x] : 0;
    return v === CLEAR ? 0 : v;
  }
  fill(x, y, w, h, c) {
    const [left, top, right, bottom] = this.clip;
    for (let row = Math.max(y, top); row < Math.min(y + h, bottom); row++)
      for (let col = Math.max(x, left); col < Math.min(x + w, right); col++) {
        this.pix[row * this.w + col] = c;
        if (this.mask) this.mask[row * this.w + col] = 1;
      }
  }
  lay(layer, x, y) {
    for (let row = 0; row < layer.h; row++)
      for (let col = 0; col < layer.w; col++) {
        const v = layer.pix[row * layer.w + col];
        if (v !== CLEAR) this.set(x + col, y + row, v);
      }
  }
}

// The palette colour nearest to `under` covered by `over` to `covered` of the GRID x GRID cells.
// Edges ask for the same few mixes again and again, so each is searched for once per palette.
const mixes = new WeakMap();
function mix(palette, under, over, covered) {
  let known = mixes.get(palette);
  if (!known) mixes.set(palette, known = new Map());
  const key = (under << 16) | (over << 8) | covered;
  let best = known.get(key);
  if (best === undefined) known.set(key, best = nearest(palette, under, over, covered / (GRID * GRID)));
  return best;
}
function nearest(palette, under, over, cover) {
  const a = palette[under], b = palette[over];
  const want = [0, 1, 2].map(i => f(a[i] + f(f(b[i] - a[i]) * cover)));
  let best = 0, least = Infinity;
  for (let i = 0; i < 16; i++) {
    if (KEPT_APART.includes(i) && under !== i && over !== i) continue;
    let d = 0;
    for (let c = 0; c < 3; c++) { const e = f(palette[i][c] - want[c]); d = f(d + f(e * e)); }
    if (d < least) { least = d; best = i; }
  }
  return best;
}

// Where inside a pixel `paint` looks first, then the cell centres it counts when the first look disagrees.
const PROBES = [0, 0, -0.5, -0.5, 0.5, -0.5, -0.5, 0.5, 0.5, 0.5];
const CELLS = Array.from({ length: GRID }, (_, k) => f((k + 0.5) / GRID - 0.5));
export function paint(fb, cx, cy, reach, inside, color) {
  const n = Math.ceil(reach) + 1;
  for (let dy = -n; dy <= n; dy++)
    for (let dx = -n; dx <= n; dx++) {
      let hits = 0;
      for (let k = 0; k < PROBES.length; k += 2) if (inside(f(dx + PROBES[k]), f(dy + PROBES[k + 1]))) hits++;
      if (!hits) continue;
      const x = cx + dx, y = cy + dy;
      if (hits === PROBES.length / 2) { fb.set(x, y, color); continue; }
      let covered = 0;
      for (let i = 0; i < GRID * GRID; i++)
        if (inside(f(dx + CELLS[i % GRID]), f(dy + CELLS[Math.floor(i / GRID)]))) covered++;
      if (covered) fb.set(x, y, mix(fb.palette, fb.get(x, y), color, covered));
    }
}

export const squares = (x, y) => f(f(x * x) + f(y * y));

function inBox(x, y, w, h, r) {
  if (x < 0 || y < 0 || x > w || y > h) return false;
  const dx = Math.max(r - x, x - (w - r), 0), dy = Math.max(r - y, y - (h - r), 0);
  return dx * dx + dy * dy <= r * r;
}

function rounded(fb, [x, y, w, h], color, radius, ring) {
  if (w <= 0 || h <= 0) return;
  const r = Math.max(0, Math.min(radius, Math.trunc(w / 2), Math.trunc(h / 2), 16));
  if (ring === 0) {
    fb.fill(x + r, y, w - 2 * r, h, color);
    fb.fill(x, y + r, r, h - 2 * r, color);
    fb.fill(x + w - r, y + r, r, h - 2 * r, color);
  } else {
    fb.fill(x + r, y, w - 2 * r, ring, color);
    fb.fill(x + r, y + h - ring, w - 2 * r, ring, color);
    fb.fill(x, y + r, ring, h - 2 * r, color);
    fb.fill(x + w - ring, y + r, ring, h - 2 * r, color);
  }
  for (let dy = 0; dy < r; dy++)
    for (let dx = 0; dx < r; dx++) {
      let covered = 0;
      for (let s = 0; s < GRID * GRID; s++) {
        const px = dx + ((s % GRID) + 0.5) / GRID, py = dy + (Math.floor(s / GRID) + 0.5) / GRID;
        const hole = ring > 0 && inBox(px - ring, py - ring, 2 * r, 2 * r, Math.max(r - ring, 0));
        if (inBox(px, py, 2 * r, 2 * r, r) && !hole) covered++;
      }
      if (!covered) continue;
      for (const [sx, sy] of [[x + dx, y + dy], [x + w - 1 - dx, y + dy], [x + dx, y + h - 1 - dy], [x + w - 1 - dx, y + h - 1 - dy]])
        fb.set(sx, sy, covered === GRID * GRID ? color : mix(fb.palette, fb.get(sx, sy), color, covered));
    }
}

function glyphs(text, font, each) {
  [...text].forEach((ch, n) => {
    const rows = font[ch.toUpperCase().charCodeAt(0)] || font[63];
    rows.forEach((bits, ry) => each(n, ry, rx => rx < T.glyph_w && ((bits >> (T.glyph_w - 1 - rx)) & 1) === 1));
  });
}

// A 1 px rectangle.
function outline(fb, [x, y, w, h], color) {
  if (w <= 0 || h <= 0) return;
  fb.fill(x, y, w, 1, color);
  fb.fill(x, y + h - 1, w, 1, color);
  fb.fill(x, y, 1, h, color);
  fb.fill(x + w - 1, y, 1, h, color);
}

// A 1 px line between two pixels (Bresenham).
function line(fb, [x0, y0], [x1, y1], color) {
  const dx = Math.abs(x1 - x0), sx = x0 < x1 ? 1 : -1, dy = -Math.abs(y1 - y0), sy = y0 < y1 ? 1 : -1;
  let err = dx + dy;
  for (;;) {
    fb.set(x0, y0, color);
    if (x0 === x1 && y0 === y1) return;
    const twice = 2 * err;
    if (twice >= dy) { err += dy; x0 += sx; }
    if (twice <= dx) { err += dx; y0 += sy; }
  }
}

// A line with a width and flat ends; no smoothing.
function stroke(fb, [x0, y0], [x1, y1], width, color) {
  const half = f(width / 2), vx = f(x1 - x0), vy = f(y1 - y0);
  const len2 = Math.max(f(f(vx * vx) + f(vy * vy)), f(1e-6));
  for (let y = Math.floor(f(Math.min(y0, y1) - half)); y <= Math.ceil(f(Math.max(y0, y1) + half)); y++)
    for (let x = Math.floor(f(Math.min(x0, x1) - half)); x <= Math.ceil(f(Math.max(x0, x1) + half)); x++) {
      const px = f(x - x0), py = f(y - y0), t = f(f(f(px * vx) + f(py * vy)) / len2);
      if (t < 0 || t > 1) continue;
      if (squares(f(px - f(t * vx)), f(py - f(t * vy))) <= f(half * half)) fb.set(x, y, color);
    }
}

// Colour 0 over a share of the pixels, on the 4x4 ordered dither.
export const BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
function dim(fb, [x, y, w, h], amount) {
  const threshold = Math.trunc(f(Math.min(Math.max(amount, 0), 1) * 16));
  for (let row = y; row < y + h; row++)
    for (let col = x; col < x + w; col++) if (BAYER[((row % 4) + 4) % 4][((col % 4) + 4) % 4] < threshold) fb.set(col, row, 0);
}

// Each takes (surface, evaluated statement, font).
export const OPS = {
  'rect': (fb, a) => fb.fill(...a.rect, a.color),
  'soft-rect': (fb, a) => (a.rect[2] < 3 || a.rect[3] < 3 ? fb.fill(...a.rect, a.color) : rounded(fb, a.rect, a.color, T.radius, 0)),
  'soft-outline': (fb, a) => (a.rect[2] < 3 || a.rect[3] < 3 ? outline(fb, a.rect, a.color) : rounded(fb, a.rect, a.color, T.radius, 1)),
  'rounded': (fb, a) => rounded(fb, a.rect, a.color, a.radius, a.ring),
  'outline': (fb, a) => outline(fb, a.rect, a.color),
  'line': (fb, a) => line(fb, a.from, a.to, a.color),
  'stroke': (fb, a) => stroke(fb, a.from, a.to, a.width, a.color),
  'dim': (fb, a) => dim(fb, a.rect, a.amount),
  'text-scaled': (fb, a, font) => glyphs(a.text, font, (n, ry, lit) => {
    for (let rx = 0; rx < T.glyph_w; rx++)
      if (lit(rx)) fb.fill(a.at[0] + (n * T.advance + rx) * a.scale, a.at[1] + ry * a.scale, a.scale, a.scale, a.color);
  }),
  'text': (fb, a, font) => glyphs(a.text, font, (n, ry, lit) => {
    for (let rx = 0; rx < T.glyph_w; rx++) if (lit(rx)) fb.set(a.at[0] + n * T.advance + rx, a.at[1] + ry, a.color);
  }),
  'text-tall': (fb, a, font) => glyphs(a.text, font, (n, ry, lit) => {
    for (let rx = 0; rx < T.glyph_w; rx++)
      if (lit(rx)) fb.fill(a.at[0] + n * T.tall_advance + rx, a.at[1] + T.tall_row * ry, !lit(rx + 1) && lit(rx + 2) ? 1 : 2, T.tall_row, a.color);
  }),
  'disc': (fb, a) => paint(fb, ...a.at, a.r, (x, y) => squares(x, y) <= f(a.r * a.r), a.color),
  // Part of a band: angles run clockwise from `start`, the lit span is `from`..`to`.
  'arc': (fb, a) => {
    const tau = f(2 * Math.PI), in2 = f(a.inner * a.inner), out2 = f(a.outer * a.outer);
    paint(fb, ...a.at, a.outer, (x, y) => {
      const d = squares(x, y);
      if (d < in2 || d > out2) return false;
      let angle = f(f(f(Math.atan2(y, x)) - a.start) % tau);
      if (angle < 0) angle = f(angle + tau);
      return angle >= a.from && angle <= a.to;
    }, a.color);
  },
  // A stroke with round ends along `angle`, from `from` to `to` pixels out.
  'spoke': (fb, a) => {
    const sin = f(Math.sin(a.angle)), cos = f(Math.cos(a.angle));
    paint(fb, ...a.at, f(a.to + a.half), (x, y) => {
      const along = Math.min(Math.max(f(f(x * cos) + f(y * sin)), a.from), a.to);
      return f(Math.hypot(f(x - f(along * cos)), f(y - f(along * sin)))) <= a.half;
    }, a.color);
  },
  // Every pixel whose centre lies between the two radii; no smoothing.
  'ring': (fb, a) => {
    const reach = Math.ceil(a.outer), [cx, cy] = a.at;
    for (let dy = -reach; dy <= reach; dy++)
      for (let dx = -reach; dx <= reach; dx++) {
        const d = dx * dx + dy * dy;
        if (d >= f(a.inner * a.inner) && d < f(a.outer * a.outer)) fb.set(cx + dx, cy + dy, a.color);
      }
  },
};
