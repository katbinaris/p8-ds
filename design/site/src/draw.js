// Putting a drawn case on the page. By default a part is shown alone: the pixels its recipe
// never writes are see-through (not those of any one colour: a part may draw canvas colour
// itself), and the picture is cropped to what is written. "Screen background" shows it as the
// app does, on its ground, at its full rectangle.
import { OPS, Surface } from '../../renderers/web/ops.js';
import { drawCase, narrow } from '../../renderers/web/render.js';
import { div, el, partById, theme, ui, view } from './base.js';
import { SITE } from './data.js';


// Puts palette indices on a canvas at one canvas pixel a screen pixel; null is see-through.
export function paintCanvas(canvas, w, h, index, name = theme) {
  if (canvas.width !== w || canvas.height !== h) Object.assign(canvas, { width: w, height: h });
  const g = canvas.getContext('2d'), image = g.createImageData(w, h), palette = SITE.palettes[name];
  // One 32-bit write a pixel (red, green, blue, opaque: the byte order of the canvas), from colours made once.
  const rgba = new Uint8Array(4), word = new Uint32Array(rgba.buffer), out = new Uint32Array(image.data.buffer);
  const colours = palette.map(([r, gr, b]) => { rgba.set([r, gr, b, 255]); return word[0]; });
  for (let i = 0; i < w * h; i++) {
    const colour = index(i);
    if (colour !== null) out[i] = colours[colour];
  }
  g.putImageData(image, 0, 0);
}
// An operation has no recipe: its sample inputs go straight to the function in ops.js.
function drawOperation(c, track) {
  const fb = new Surface(c.w, c.h, SITE.palettes[theme], c.ground);
  if (track) fb.track();
  OPS[c.part](fb, narrow(c.inputs), SITE.glyphs);
  return { pix: fb.pix, ...(track && { mask: fb.mask }) };
}
export const drawIt = (c, track) => (partById[c.part].level === 'operation' ? drawOperation(c, track)
  : drawCase({ ...c, theme }, SITE.recipes, { palettes: SITE.palettes, glyphs: SITE.glyphs }, SITE.keys, track));

// A drawing of a case from the exported data is kept until the tokens, the theme or what is
// asked for change; cases made on the way (the moving ones) are drawn each time.
const still = new WeakSet(Object.values(SITE.cases).flat());
const kept = new WeakMap();
let tokensChanged = 0;
export const forgetDrawings = () => { tokensChanged++; };
function remember(c, key, make) {
  if (!still.has(c)) return make();
  let mine = kept.get(c);
  if (!mine || mine.tokens !== tokensChanged) kept.set(c, mine = { tokens: tokensChanged, by: new Map() });
  const full = `${theme}|${key}`;
  if (!mine.by.has(full)) mine.by.set(full, make());
  return mine.by.get(full);
}
export const rendered = (c, track) => remember(c, `r${track ? 1 : 0}`, () => drawIt(c, track));

// These only change what is behind them, so without a ground there is nothing to see.
export const BEHIND = new Set(['dim-backdrop', 'dither-fade']);
// The start page has no such switch: its parts are always shown alone.
export const alone = c => (view.page === 'start' || !view.screenBg) && !BEHIND.has(c.part);

// The rectangle [x, y, w, h] around the marked pixels, or null where there are none.
export function markedBox(mask, w) {
  let left = w, top = Infinity, right = 0, bottom = 0;
  for (let i = 0; i < mask.length; i++) {
    if (!mask[i]) continue;
    const x = i % w, y = Math.floor(i / w);
    if (x < left) left = x;
    if (x + 1 > right) right = x + 1;
    if (y < top) top = y;
    if (y + 1 > bottom) bottom = y + 1;
  }
  return right ? [left, top, right - left, bottom - top] : null;
}
export function union(a, b) {
  if (!a || !b) return a || b;
  const x = Math.min(a[0], b[0]), y = Math.min(a[1], b[1]);
  return [x, y, Math.max(a[0] + a[2], b[0] + b[2]) - x, Math.max(a[1] + a[3], b[1] + b[3]) - y];
}

// A case drawn by the renderer compare.py checks, with the box to show. Its ground is the screen
// colour, not the case's own fill: cases use other fills to test what a part leaves alone, which
// would hide a face of that colour (hint-key) and bend the smoothed edges towards it.
export function drawCrop(c) {
  return remember(c, `c${alone(c) ? 1 : 0}`, () => {
    const bare = alone(c), out = drawIt(BEHIND.has(c.part) ? c : { ...c, ground: 0 }, bare);
    return { bare, out, box: (bare && markedBox(out.mask, c.w)) || [0, 0, c.w, c.h] };
  });
}
export function show(canvas, c, { bare, out }, [x, y, w, h], zoom) {
  paintCanvas(canvas, w, h, i => {
    const at = (y + Math.floor(i / w)) * c.w + x + (i % w);
    return !bare || out.mask[at] ? out.pix[at] : null;
  }, SITE.recipes[c.part]?.palette || theme);
  canvas.classList.toggle('alone', bare);
  canvas.style.width = w * zoom + 'px';
  canvas.style.height = h * zoom + 'px';
}

// A small drawing of a case, made when it first scrolls into view. `room` is [width, height].
// One a task, so that the page stays responsive while a row of them is drawn.
const waiting = [];
function paintNext() {
  const box = waiting.shift();
  if (box.isConnected) box.paint();
  if (waiting.length) setTimeout(paintNext);
}
export const seen = new IntersectionObserver(entries => {
  for (const entry of entries) if (entry.isIntersecting) {
    seen.unobserve(entry.target);
    if (waiting.push(entry.target) === 1) setTimeout(paintNext);
  }
}, { rootMargin: '200px' });
// `pick` is a case, or a function that gives one, called when it is first drawn: choosing a part's
// case draws some, which is too much to do for every card as the page is built.
export function thumb(pick, room, part = pick.part) {
  const canvas = el('canvas', { class: 'part' }), box = div(alone({ part }) ? 'thumb alone' : 'thumb', canvas);
  let painted = false, c = typeof pick === 'function' ? null : pick;
  box.paint = () => {
    painted = true;
    c ||= pick();
    const drawing = drawCrop(c), fit = Math.min(room[0] / drawing.box[2], room[1] / drawing.box[3]);
    // Whole steps when enlarged; only a part larger than the room is scaled down, and smoothed
    // then, as dropping pixels turns a dither into blocks.
    canvas.style.imageRendering = fit < 1 ? 'auto' : '';
    show(canvas, c, drawing, drawing.box, fit >= 1 ? Math.min(4, Math.floor(fit)) : fit);
  };
  ui.painters.push(() => painted && box.paint());
  seen.observe(box);
  return box;
}
