// The device outline around a screen, 640x480 or 720x720.
// `pixels(seconds)` returns the palette indices of a whole screen.
import { deviceOutline, div, el, theme, ui } from './base.js';
import { SITE } from './data.js';
import { paintCanvas } from './draw.js';

// The screens a part can be shown on, smallest first; `outline` prefixes the outline's name.
const SCREENS = [{ w: 640, h: 480, outline: '' }, { w: 720, h: 720, outline: 'plus-' }];
// The screen of a case: the first it fits, or undefined where it is larger than both.
export const screenFor = c => SCREENS.find(s => c.w <= s.w && c.h <= s.h);
const outlineSvg = screen => SITE.devices[screen.outline + deviceOutline()];
export const outlineBox = screen => outlineSvg(screen).match(/viewBox="([^"]+)"/)[1].split(' ').map(Number).slice(2);

// The screen width that keeps the whole outline within `room`, at most `usual`.
export function deviceWidth(usual, room) {
  const [w] = outlineBox(SCREENS[0]);
  return Math.min(usual, Math.floor(room * 448 / w));
}

// `palette` names the colours of a part that keeps its own in every theme.
export function device(width, pixels, animate, palette, screen = SCREENS[0]) {
  const holder = div('device'), canvas = el('canvas');
  holder.innerHTML = outlineSvg(screen);
  const svg = holder.querySelector('svg'), rect = svg.querySelector('#screen'), box = svg.viewBox.baseVal;
  const n = name => Number(rect.getAttribute(name)), unit = width / n('width');
  svg.removeAttribute('width');
  svg.removeAttribute('height');
  Object.assign(holder.style, { width: box.width * unit + 'px', height: box.height * unit + 'px' });
  Object.assign(canvas.style, { left: n('x') * unit + 'px', top: n('y') * unit + 'px', width: width + 'px', height: width * screen.h / screen.w + 'px' });
  // The square screen is mostly drawn well below its size, where dropping pixels breaks the text:
  // it is smoothed then, as thumbnails are.
  if (screen.outline && width * (window.devicePixelRatio || 1) < screen.w) canvas.style.imageRendering = 'auto';
  holder.append(canvas);
  let at = 1, shown = null;
  // A frame that is the same array as the one on the canvas is not painted again, unless `force`.
  const draw = force => {
    const pix = pixels(at, force);
    if (pix === shown && !force) return;
    shown = pix;
    paintCanvas(canvas, screen.w, screen.h, i => pix[i], palette || theme);
  };
  ui.painters.push(() => draw(true));
  ui.tickers.push(seconds => { if (animate()) { at = seconds; draw(false); } });
  draw(true);
  return holder;
}
