// The tour on the R36S: the app's screens, about 25 seconds, looping. Every frame is drawn by the
// site's renderer from the screens' own recipes. Screens change by the app's slide: both are drawn
// once and only moved, a seam between them, and the header's strip travels over them.
import { Surface } from '../../../renderers/web/ops.js';
import { narrow, renderer } from '../../../renderers/web/render.js';
import { theme } from '../base.js';
import { SITE, T } from '../data.js';
import { inputsFor } from './scenes.js';
import { CHANGES, LENGTH, ORDER, STILL } from './script.js';

const W = 640, H = 480, HEADER = 46, SEAM = 6;
// Frames a second at most: the values glide, and the page keeps time for the rest of itself.
const RATE = 30;
// A slow machine draws less often, so that drawing takes at most about a third of the time.
let next_at = 0;
const still = matchMedia('(prefers-reduced-motion: reduce)');

function paint(part, inputs, fb, h = H) {
  const palette = SITE.palettes[theme];
  // No key names are swapped: on the R36S the hints name its own buttons, not the Mac's keys.
  renderer(SITE.recipes, SITE.glyphs, {}, palette, SITE.palettes.grey)(part,
    narrow({ rect: { x: 0, y: 0, w: W, h }, ...inputs }), fb);
}
const surface = () => new Surface(W, H, SITE.palettes[theme], 0);
function screen(part, t) {
  const fb = surface();
  paint(part, inputsFor(part, t), fb);
  return fb.pix;
}

let slid = { key: '' };
// The two screens of change `i`, `p` of the way across.
function slide(i, p, t) {
  const { from, to, dir, at } = CHANGES[i], key = `${theme}|${i}`;
  if (slid.key !== key) slid = { key, a: screen(from, (at || LENGTH) - 0.001), b: screen(to, at) };
  const eased = 1 - (1 - p) ** 3, moved = Math.round(W * eased), old_x = -dir * moved, new_x = dir * (W - moved);
  const fb = surface();
  for (const [pix, x] of [[slid.a, old_x], [slid.b, new_x]])
    for (let y = 0; y < H; y++) fb.pix.set(pix.subarray(y * W + Math.max(-x, 0), y * W + Math.min(W - x, W)), y * W + Math.max(x, 0));
  const seam = new_x > 0 ? new_x : old_x - 1;
  if (seam >= 0 && seam < W) for (let y = 0; y < H; y++) fb.pix[y * W + seam] = SEAM;
  fb.pix.fill(0, 0, W * HEADER);
  paint('header-content', { ...inputsFor(to, t).header, active: ORDER.indexOf(to), offset: dir * (1 - eased) }, fb, HEADER);
  return fb.pix;
}

// The frame `t` seconds into the loop. `looped` is false the first time round, which starts at rest.
function draw(t, looped = true) {
  // L1's change sits at the loop's start; before the next one the screen is the last one gone to.
  const i = CHANGES.findLastIndex(c => t >= c.at), change = CHANGES[i];
  const p = change ? (t - change.at) / T.slide_s : 1;
  const sliding = p < 1 && (looped || change.at > 0);
  const part = change ? change.to : ORDER[0];
  return sliding ? slide(i, p, t) : screen(part, t);
}

// A recipe is slow the first time it is drawn: each screen is drawn once, one a task, before its turn.
let warmed = 0;
function warm() {
  const part = ORDER[warmed++];
  if (!part) return;
  screen(part, part === 'screen-effects' ? 12 : 1);
  if (part === 'screen-effects') screen(part, 16);
  setTimeout(warm, 60);
}
setTimeout(warm, 400);

let start = null, key = '', frame = null;
export const show = { visible: true };
// `moved(t)` is told the loop's time on every tick, for the outline's controls; null is at rest.
export function tour(seconds, force, moved) {
  // Off the page, the last frame is kept and nothing is drawn.
  if (frame && !force && !show.visible) return frame;
  if (!still.matches) start ??= seconds;
  const run = start === null ? 0 : seconds - start;
  const t = still.matches ? STILL : run % LENGTH;
  const looped = run >= LENGTH;
  moved(still.matches ? null : t);
  const at = Math.floor(Math.max(t, 0) * RATE) / RATE, next = `${theme}|${at}`, now = performance.now();
  if (next !== key && (force || !frame || now >= next_at)) {
    key = next;
    frame = draw(still.matches ? STILL : at, looped && !still.matches);
    next_at = now + (performance.now() - now) * 3;
  }
  return frame;
}
