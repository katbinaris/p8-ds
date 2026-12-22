// The centre of a drawn part: the toolbar, the large drawing and the strip of states.
import { copy, div, el, repaint, select, themePick, ui, view } from './base.js';
import { SITE } from './data.js';
import { device, outlineBox, screenFor } from './device.js';
import { alone, drawCrop, show, thumb, union } from './draw.js';
import { isNarrow } from './drawer.js';
import { render, screenBgToggle, setOnDevice } from './shell.js';

function current(seconds) {
  return { ...view.chosen, inputs: view.playing ? view.animate(view.inputs, seconds) : view.inputs };
}
export const moves = () => view.animate.names.length > 0;
// What moves, as text: two moments with the same text draw the same picture.
const moving = c => JSON.stringify(view.animate.names.map(n => c.inputs[n]));

export function setPlaying(on) {
  view.playing = on && moves();
  const button = document.querySelector('.animate');
  if (button) button.classList.toggle('on', view.playing);
  repaint();
}

// The part in the middle of an otherwise empty screen. The same array comes back while nothing
// that moves has changed, unless `force`, as after an edit.
let last = { key: null, pix: null };
function onScreen(seconds, force) {
  const c = current(seconds), key = moving(c);
  if (!force && last.pix && last.key === key && last.part === view.chosen) return last.pix;
  const { out } = drawCrop(c), { w, h } = screenFor(c);
  const pix = new Uint8Array(w * h), x0 = (w - c.w) >> 1, y0 = (h - c.h) >> 1;
  for (let y = 0; y < c.h; y++) pix.set(out.pix.subarray(y * c.w, (y + 1) * c.w), (y0 + y) * w + x0);
  last = { key, pix, part: view.chosen };
  return pix;
}

// A part larger than every screen cannot be shown on one; the stored choice is left alone.
const onDevice = () => view.onDevice && !!screenFor(view.chosen);

// Fills the stage once it has a size. A part's pixel is a whole number of screen pixels.
function fillStage(stage, status) {
  const c = view.chosen, room = [stage.clientWidth - 48, stage.clientHeight - 48];
  if (onDevice()) return deviceStage(stage, status, room);
  const canvas = el('canvas', { class: 'part', id: 'live' }), wrap = div(view.bounds ? 'wrap bounds' : 'wrap', canvas);
  const grid = view.grid && div('grid');
  if (grid) wrap.append(grid);
  stage.classList.toggle('alone', alone(c));
  live(canvas, room, (drawing, box, zoom) => {
    if (grid) Object.assign(grid.style, { backgroundSize: `${8 * zoom}px ${8 * zoom}px`,
      backgroundPosition: `${-box[0] * zoom}px ${-box[1] * zoom}px` });
    status.textContent = sizes(c, drawing, box) + ` at ${+zoom.toFixed(2)}x` + (drawing.bare ? '; smoothed edges assume the screen colour' : '');
  }, status);
  stage.append(wrap);
}

const sizes = (c, drawing, box) => `${c.w} x ${c.h} px` + (drawing.bare ? `, ${box[2]} x ${box[3]} drawn` : '');

// Keeps `canvas` showing the chosen part, cropped to what it draws over all of its motion, so
// that it does not change size while it moves. Calls `after(drawing, box, zoom)`.
function live(canvas, room, after, status) {
  let at = 0.69, box = null, shown = null;
  const sweep = () => {
    box = null;
    if (!view.playing) return;
    // Moments that move the same way draw the same, so each is drawn once.
    const done = new Set();
    for (let t = 0; t < 4; t += 0.19) {
      const c = current(t), key = moving(c);
      if (done.has(key)) continue;
      done.add(key);
      box = union(box, alone(c) ? drawCrop(c).box : [0, 0, c.w, c.h]);
    }
  };
  const draw = () => {
    try {
      const c = current(at), drawing = drawCrop(c);
      shown = moving(c);
      box = view.bounds ? [0, 0, c.w, c.h] : union(box, drawing.box);
      const fit = Math.min(room[0] / box[2], room[1] / box[3]);
      // A part wider than a phone is scaled down, and smoothed then, as in thumbnails.
      const zoom = view.zoom || (isNarrow() && fit < 1 ? fit : Math.max(1, Math.min(8, Math.floor(fit))));
      canvas.style.imageRendering = zoom < 1 ? 'auto' : '';
      show(canvas, c, drawing, box, zoom);
      after(drawing, box, zoom);
    } catch (e) { status.textContent = 'Cannot draw: ' + e.message; }
  };
  ui.painters.push(() => { sweep(); draw(); });
  ui.tickers.push(seconds => {
    if (!view.playing) return;
    at = seconds;
    if (moving(current(at)) !== shown) draw();
  });
  sweep();
  draw();
}

// The outline around a screen. A part much smaller than the screen is hard to make out there, so
// it is also shown alone and enlarged beside it.
function deviceStage(stage, status, room) {
  const c = view.chosen, small = c.w <= 320 && c.h <= 240;
  const screen = screenFor(c), [w, h] = outlineBox(screen), size = `${screen.w} x ${screen.h}`;
  // Too narrow to stand side by side: the enlarged part goes under the outline.
  const stacked = small && room[0] < 560;
  const beside = small && !stacked ? Math.min(336, Math.floor(room[0] * 0.4)) : 0;
  const under = stacked ? 220 : 0;
  const width = Math.floor(Math.min(room[0] - (beside && beside + 12), (room[1] - under) * w / h) * 448 / w);
  const wrap = div(stacked ? 'wrap pair stacked' : 'wrap pair', device(width, onScreen, () => view.playing, SITE.recipes[c.part]?.palette, screen));
  status.textContent = `${c.w} x ${c.h} px on a ${size} screen`;
  if (small) {
    const canvas = el('canvas', { class: 'part', id: 'live' }), loupe = div(alone(c) ? 'loupe alone' : 'loupe', canvas);
    loupe.style.width = (stacked ? room[0] : beside) + 'px';
    wrap.append(loupe);
    live(canvas, stacked ? [room[0] - 24, under - 36] : [beside - 24, room[1] - 24], (drawing, box, zoom) => {
      status.textContent = `${sizes(c, drawing, box)} on a ${size} screen; enlarged ${+zoom.toFixed(2)}x ${stacked ? 'below' : 'beside it'}`
        + (drawing.bare ? '; smoothed edges assume the screen colour' : '');
    }, status);
  }
  stage.append(wrap);
}

function toolbar() {
  const device = onDevice(), screen = screenFor(view.chosen);
  // Zoom, grid and bounds belong to the bare drawing; on the device the outline sets the size.
  const bare = 'Turn off On device to use';
  const flip = (label, key, title) => el('button', { class: view[key] ? 'on' : '', disabled: device,
    title: device ? bare : title, onclick: () => { view[key] = !view[key]; render(); } }, label);
  const ground = screenBgToggle();
  const zoom = select('Zoom', [[0, 'fit'], [1, '1x'], [2, '2x'], [4, '4x']], view.zoom, v => { view.zoom = Number(v); render(); });
  if (device) Object.assign(zoom.querySelector('select'), { disabled: true, title: bare });
  return div('tools', themePick(), zoom, ground,
    flip('Grid', 'grid', 'Overlay an 8 px grid'), flip('Bounds', 'bounds', 'Outline the part’s rectangle'),
    el('button', { class: device ? 'on' : '', disabled: !screen,
      title: screen ? `Show on a ${screen.w} x ${screen.h} screen in the device outline` : 'Larger than the 720 x 720 screen',
      onclick: () => { setOnDevice(!view.onDevice); render(); } }, 'On device'),
    el('button', { class: view.playing ? 'animate on' : 'animate', disabled: !moves(),
      title: moves() ? 'Play ' + view.animate.what : 'This part has no motion', onclick: () => setPlaying(!view.playing) }, 'Animate'));
}

function states() {
  return el('div', { class: 'dock', 'data-scroll': 'states' }, SITE.cases[view.id].map(c =>
    el('button', { class: c === view.chosen ? 'state on' : 'state', title: c.name, onclick: () => {
      view.chosen = c; view.inputs = copy(c.inputs); view.playing = false; render();
    } }, thumb(c, [112, 56]), el('span', {}, c.name))));
}

export function canvasView() {
  const stage = div('stage'), status = el('span', { class: 'small dim' });
  ui.mounted.push(() => fillStage(stage, status));
  return div('centre', toolbar(), stage, div('status', status), states());
}
