// A screen taken apart: each part the screen's recipe uses, as its own transparent picture.
// A copy of the recipe gets a `mark` before and after each `use`; the parts are untouched.
import { OPS, Surface } from '../../renderers/web/ops.js';
import { narrow, renderer } from '../../renderers/web/render.js';
import { el, theme } from './base.js';
import { SITE } from './data.js';
import { paintCanvas } from './draw.js';

let recording = null;
OPS.mark = (fb, a) => {
  if (recording && fb.mask) recording(fb, a.done || 'ground');
};
const marked = body => body.flatMap(node => {
  const copy = { ...node };
  for (const k of ['then', 'else', 'do']) if (copy[k]) copy[k] = marked(copy[k]);
  return copy.use ? [{ op: 'mark' }, copy, { op: 'mark', done: `'${copy.use}'` }] : [copy];
});
let split = null;

// The first 640 x 480 case of a screen.
const firstState = id => SITE.cases[id].find(c => c.w === 640 && c.h === 480);

const cache = new Map();
export function screenOf(id) {
  const key = `${id}|${theme}`;
  if (cache.has(key)) return cache.get(key);
  split ||= Object.fromEntries(Object.entries(SITE.recipes).map(([k, r]) => [k, r]));
  split[`${id}~`] ||= { ...SITE.recipes[id], body: marked(SITE.recipes[id].body) };
  const c = firstState(id), palette = SITE.palettes[SITE.recipes[id].palette || theme];
  const fb = new Surface(c.w, c.h, palette, 0);
  fb.track();
  const pieces = [];
  recording = (surface, part) => {
    let l = c.w, t = c.h, r = 0, b = 0;
    surface.mask.forEach((m, i) => {
      if (!m) return;
      const x = i % c.w, y = Math.floor(i / c.w);
      if (x < l) l = x; if (y < t) t = y; if (x >= r) r = x + 1; if (y >= b) b = y + 1;
    });
    if (r) {
      const w = r - l, h = b - t, canvas = el('canvas');
      paintCanvas(canvas, w, h, i => {
        const at = (t + Math.floor(i / w)) * c.w + l + (i % w);
        return surface.mask[at] ? surface.pix[at] : null;
      });
      pieces.push({ part, x: l, y: t, w, h, canvas });
    }
    surface.mask.fill(0);
  };
  renderer(split, SITE.glyphs, {}, palette, SITE.palettes.grey)(`${id}~`,
    narrow({ rect: { x: 0, y: 0, w: c.w, h: c.h }, ...c.inputs }), fb);
  recording(fb, 'ground');
  recording = null;
  // The whole screen as the renderer draws it, shown once the parts are in place.
  const flat = new Surface(c.w, c.h, palette, 0);
  renderer(SITE.recipes, SITE.glyphs, {}, palette, SITE.palettes.grey)(id, narrow({ rect: { x: 0, y: 0, w: c.w, h: c.h }, ...c.inputs }), flat);
  const whole = el('canvas'), pix = flat.pix;
  paintCanvas(whole, c.w, c.h, i => pix[i]);
  const out = { whole, ground: pieces.filter(p => p.part === 'ground'), parts: pieces.filter(p => p.part !== 'ground') };
  cache.set(key, out);
  return out;
}
