// The expressions recipes use. Numbers are 32-bit floats, as in the app, so that rounding
// lands on the same pixel. Every port needs these rules.
import { T } from './tokens.js';

export const f = Math.fround;

const FUNCTIONS = {
  min: Math.min,
  max: Math.max,
  abs: Math.abs,
  ceil: Math.ceil,
  floor: Math.floor,
  int: Math.trunc,                                  // towards zero
  round: v => Math.sign(v) * Math.round(Math.abs(v)), // halves away from zero
  div: (a, b) => Math.trunc(a / b),                 // whole-number division
  mod: (a, b) => ((a % b) + b) % b,
  cos: v => f(Math.cos(v)),
  sin: v => f(Math.sin(v)),
  sqrt: v => f(Math.sqrt(v)),
  exp: v => f(Math.exp(v)),
  fract: v => f(v - Math.trunc(v)),                 // the part after the point, as in Rust
  noise, heard, hits, under, since,                 // the effect pictures; see below
  noise_px,                                         // the boot pictures; see below
  cell: (sheet, x, y) => { // the colour in a cell of a sheet, or -1 where nothing is drawn
    const v = x >= 0 && y >= 0 && x < sheet.w && y < sheet.h ? sheet.pix[y * sheet.w + x] : 255;
    return v === 255 ? -1 : v;
  },
  atan2: (y, x) => f(Math.atan2(y, x)),
  pow: (a, b) => f(Math.pow(a, b)),                 // `powf`
  hypot: (a, b) => f(Math.hypot(a, b)),
  rem: (a, b) => { const r = f(a % b); return r < 0 ? f(r + Math.abs(b)) : r; }, // `rem_euclid`
  noise3, zeros, order, sorted,                     // the grain cloud; see below
  arc, oval,                                        // the drum pictures; see below
  join: (a, b) => [...a, ...b],                     // two lists as one
  clamp: (v, lo, hi) => Math.min(Math.max(v, lo), hi),
  len: list => list.length,
  reverse: list => [...list].reverse(),
  strip: (s, drop) => [...s].filter(c => !drop.includes(c)).join(''),
  text_width: s => [...s].length * T.advance,
  tall_width: s => Math.max([...s].length * T.tall_advance - (T.tall_advance - T.glyph_w - 1), 0),
  at: (list, i, missing) => (i >= 0 && i < list.length ? list[i] : missing),
  take: (list, n) => (typeof list === 'string' ? [...list].slice(0, n).join('') : list.slice(0, n)),
  append: (list, item) => [...list, item],
  tail: (s, n) => [...s].slice(Math.max([...s].length - n, 0)).join(''),
  bit: (mask, i) => Math.floor(mask / 2 ** i) % 2 === 1, // exact up to 53 bits
  str: v => String(v),
  rect: (x, y, w, h) => ({ x, y, w, h }),
  badge: (text, style, control, lit) => ({ text, style, control, lit }),
};

// The effect pictures read what an effect has been playing: loudest sample per frame, newest
// first, 60 a second (`Heard` in `pixel_grid.rs`).
const level = (history, i) => (i < history.length ? history[i] : 0);
// The level `secs` ago, 0..1.
function heard(history, secs) {
  const i = Math.trunc(f(Math.max(secs, 0) * 60));
  return Math.min(Math.max(Math.max(level(history, i), level(history, i + 1)), 0), 1);
}
// Where a sound started: a list of [age in seconds, level], newest first; only those louder than `floor`.
function hits(history, floor = -1) {
  const loudest = (from, to) => history.slice(from, to).reduce((m, v) => Math.max(m, v), 0);
  const found = [];
  for (let i = 0; i < Math.max(history.length - 8, 0); i++) {
    const now = history[i];
    const rose = now > f(f(loudest(i + 2, i + 8) * f(1.6)) + f(0.08));
    const peak = now >= history[i + 1] && now > loudest(Math.max(i - 3, 0), i);
    if (rose && peak && now > floor) found.push([f(i / 60), now]);
  }
  return found;
}
// The first `count` of a list of [seconds, ...] below `limit`.
function under(list, limit, count) {
  return list.filter(e => e[0] < limit).slice(0, count);
}
// Seconds from the first start in `list` that is not before `secs`, or a huge number.
function since(list, secs) {
  for (const e of list) if (f(e[0] - secs) >= 0) return f(e[0] - secs);
  return 3.4028234663852886e38;
}
// A hash to noise in [0, 1): 32-bit, wrapping, as `noise` in `tail_ridges.rs`.
function noise(i) {
  let x = Math.imul((i + 1) | 0, 0x9E3779B1 | 0) >>> 0;
  x = (x ^ (x >>> 15)) >>> 0;
  x = Math.imul(x, 0x85EBCA6B | 0) >>> 0;
  x = (x ^ (x >>> 13)) >>> 0;
  return (x & 0xffff) / 65536;
}

// The boot pictures' hash to [0, 1): `noise` in `pixel.rs`. A third hash, not `noise(i)`.
function noise_px(seed) {
  let x = (Math.imul(seed | 0, 0x9E3779B9 | 0) ^ 0x5bd1e995) >>> 0;
  x = (x ^ (x >>> 15)) >>> 0;
  x = Math.imul(x, 0x2C1B3C6D) >>> 0;
  x = (x ^ (x >>> 13)) >>> 0;
  return f((x % 10000) / 10000);
}

// The grain cloud's hash of three whole numbers to [0, 1), 32-bit and wrapping: `noise` in
// `pixel_cloud.rs`. Not the same hash as `noise(i)`.
function noise3(a, b, c) {
  let h = (Math.imul(a, 0x9E3779B1 | 0) ^ Math.imul(b, 0x85EBCA77 | 0) ^ Math.imul(c, 0xC2B2AE3D | 0)) >>> 0;
  h = Math.imul((h ^ (h >>> 15)) >>> 0, 0x2C1B3C6D) >>> 0;
  h = Math.imul((h ^ (h >>> 12)) >>> 0, 0x297A2D39) >>> 0;
  return ((((h ^ (h >>> 15)) >>> 0) >>> 8)) / 16777216;
}
// A list of `n` zeros, to be filled with `put`.
function zeros(n) { return new Array(Math.max(n, 0)).fill(0); }
// The indices of `keys` from the largest key to the smallest; equal keys keep their order.
function order(keys) { return keys.map((k, i) => i).sort((a, b) => keys[b] - keys[a]); }
// A list of lists from the largest first item to the smallest; equal ones keep their order.
function sorted(list) { return [...list].sort((a, b) => b[0] - a[0]); }

// Points of an ellipse arc, as `arc` in `drum_pen.rs`: 49 of them from `from` to `to` turns
// (clockwise from the right), the y of each moved by `shear` times the cosine.
function arc(cx, cy, rx, ry, shear, from, to) {
  const tau = f(2 * Math.PI), out = [];
  for (let i = 0; i <= 48; i++) {
    const a = f(f(from + f(f(f(to - from) * i) / 48)) * tau);
    out.push([f(cx + f(rx * f(Math.cos(a)))), f(f(cy + f(ry * f(Math.sin(a)))) + f(shear * f(Math.cos(a))))]);
  }
  return out;
}
function oval(cx, cy, rx, ry) { return arc(cx, cy, rx, ry, 0, 0, 1); }

const BINARY = [['||'], ['&&'], ['==', '!='], ['<', '<=', '>', '>='], ['+', '-'], ['*', '/']];
const JS_OP = { '==': '===', '!=': '!==', '<': '<', '<=': '<=', '>': '>', '>=': '>=', '||': '||', '&&': '&&' };
// `a + b` adds numbers as 32-bit floats and joins text.
const plus = (a, b) => (typeof a === 'string' || typeof b === 'string' ? a + b : f(a + b));

// Helpers the compiled code calls: a name that is not in the scope, and a function that is not known.
function missing(s, name, source) {
  if (!(name in s)) throw new Error(`unknown name ${name} in "${source}"`);
  return s[name];
}
function callable(s, name) {
  const fn = s[name];
  if (!fn) throw new Error(`unknown function ${name}`);
  return fn;
}

// An expression read as JavaScript source, to be made a function. Every number stays a 32-bit
// float: `f` wraps each arithmetic result. `names.read(name)` gives the source for a name and
// `names.call(name)` the one for a function that is not built in.
export function translate(source, names) {
  const tokens = source.match(/\d+\.?\d*|'[^']*'|[A-Za-z_]\w*|\|\||&&|[=!<>]=|\S/g) || [];
  let at = 0;
  const peek = () => tokens[at];
  const take = want => {
    const t = tokens[at++];
    if (want && t !== want) throw new Error(`expected ${want} in "${source}"`);
    return t;
  };
  const list = close => {
    const items = [];
    while (peek() !== close) {
      items.push(ternary());
      if (peek() === ',') take();
    }
    take(close);
    return items;
  };
  const atom = () => {
    const t = take();
    if (t === '(') { const e = ternary(); take(')'); return e; }
    if (t === '[') return `[${list(']').join(',')}]`;
    if (t === '-') return `(-${postfix()})`;
    if (t === '!') return `(!${postfix()})`;
    if (/^\d/.test(t)) return `(${f(Number(t))})`;
    if (t[0] === "'") return JSON.stringify(t.slice(1, -1));
    if (t === 'true' || t === 'false' || t === 'null') return t;
    if (peek() === '(') {
      take();
      const args = list(')').join(',');
      return Object.prototype.hasOwnProperty.call(FUNCTIONS, t) ? `F.${t}(${args})` : `${names.call(t)}(${args})`;
    }
    return names.read(t);
  };
  const postfix = () => {
    let e = atom();
    while (peek() === '.' || peek() === '[') {
      if (take() === '.') e = `${e}[${JSON.stringify(take())}]`;
      else { const index = ternary(); take(']'); e = `${e}[${index}]`; }
    }
    return e;
  };
  const binary = level => {
    if (level === BINARY.length) return postfix();
    let e = binary(level + 1);
    while (BINARY[level].includes(peek())) {
      const op = take(), right = binary(level + 1);
      e = op === '+' ? `plus(${e},${right})` : op in JS_OP ? `(${e} ${JS_OP[op]} ${right})` : `f(${e} ${op} ${right})`;
    }
    return e;
  };
  const ternary = () => {
    const c = binary(0);
    if (peek() !== '?') return c;
    take();
    const yes = ternary();
    take(':');
    return `(${c} ? ${yes} : ${ternary()})`;
  };
  const out = ternary();
  if (at < tokens.length) throw new Error(`left over "${tokens.slice(at).join(' ')}" in "${source}"`);
  return out;
}

// A function of `parameters` with the given JavaScript `body`. It sees `F` (the functions), `f`,
// `plus`, `missing`, `callable` and, as `outer`, any other names given as an object.
export function generate(parameters, body, outer = {}) {
  const names = Object.keys(outer);
  return new Function('F', 'f', 'plus', 'missing', 'callable', ...names, `return function (${parameters.join(', ')}) {\n${body}\n};`)(
    FUNCTIONS, f, plus, missing, callable, ...names.map(n => outer[n]));
}

const inScope = source => ({
  read: t => `(s.${t} ?? missing(s,${JSON.stringify(t)},${JSON.stringify(source)}))`,
  call: t => `callable(s,${JSON.stringify(t)})`,
});

// A recipe value (an expression, or a list of them, or a plain number) as a function of the scope.
const cache = new Map();
export function compile(value) {
  if (typeof value !== 'string') {
    if (!Array.isArray(value)) return () => value;
    const items = value.map(compile);
    return s => items.map(e => e(s));
  }
  let fn = cache.get(value);
  if (!fn) cache.set(value, fn = generate(['s'], `return ${translate(value, inScope(value))};`));
  return fn;
}
export const evaluate = (value, scope) => compile(value)(scope);
