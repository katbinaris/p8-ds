// What every view shares: state, elements, drawing and token watching.
// `drawCase` and `renderer` are the web renderer that compare.py checks; nothing is redrawn here.
import { SITE, T } from './data.js';
import { render } from './shell.js';

export function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attrs))
    if (name === 'value' || (name in node && typeof value !== 'string')) node[name] = value;
    else node.setAttribute(name, value);
  node.append(...children.flat(Infinity).filter(c => c !== null && c !== undefined && c !== false));
  return node;
}
export const div = (cls, ...kids) => el('div', { class: cls }, ...kids);
export const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
export const copy = v => JSON.parse(JSON.stringify(v));

// From whole screens down to the operations: the order of the rail, the part list and the catalogue.
export const LEVELS = ['screen', 'organism', 'molecule', 'atom', 'group', 'picture', 'operation'];
// What each level is, shown under its heading.
export const ABOUT = {
  screen: 'Whole views, assembled.',
  organism: 'Whole regions of a screen.',
  molecule: 'A few atoms, one job.',
  atom: 'One visual thing. The smallest piece.',
  group: 'A labelled frame with a slot.',
  picture: 'Procedural drawings, kept whole.',
  operation: 'The drawing calls under it all.',
};
// The outline follows the site's light or dark: grey ink on light, cream ink on dark.
export const deviceOutline = () => (document.documentElement.dataset.chrome === 'dark' ? 'ink-cream' : 'ink-grey');
// `theme` is the parts' palette; the site's own light or dark is the `data-chrome` attribute.
export let theme = 'grey';
let themeChosen = false;
export const followChrome = mode => { if (!themeChosen) theme = mode === 'dark' ? 'grey' : 'cream'; };
export const view = { page: 'start', id: '', level: '', query: '', tab: 'canvas', zoom: 0, grid: false, bounds: false,
  onDevice: true, screenBg: false, playing: true, chosen: null, inputs: null, animate: null, drawer: false };
export const openLevels = new Set(), openFolds = new Map([['Inputs', true], ['About', true], ['Relations', true]]);
// What the page on screen redraws: `painters` on a change, `tickers` each frame.
export const ui = { painters: [], tickers: [], mounted: [], used: new Set() };

export const partById = Object.fromEntries(SITE.parts.map(p => [p.id, p]));
export const drawn = id => !!SITE.cases[id];
const byName = (a, b) => a.id.localeCompare(b.id);
export const matching = level => SITE.parts.filter(p => p.level === level
  && `${p.id} ${p.what}`.toLowerCase().includes(view.query)).sort(byName);
export const REPO = 'https://github.com/katbinaris/p8-ds';
// The GitHub mark, filled; shown in the rail and, on a narrow screen, in the top bar.
export function repoLink(cls) {
  const link = el('a', { href: REPO, class: cls, 'aria-label': 'View the source on GitHub', 'data-label': 'GitHub' });
  link.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0016 8c0-4.42-3.58-8-8-8z"/></svg>';
  return link;
}

export const partLink = id => (partById[id] ? el('a', { href: `#/part/${id}`, title: drawn(id) || SITE.draws_nothing[id] ? partById[id].what : 'not drawn yet',
  class: drawn(id) ? '' : 'dim' }, id) : el('span', { class: 'dim' }, id));
// Many changes in one frame (a slider dragged) are drawn once, on the next frame.
let repainting = false;
export const repaint = () => {
  if (repainting) return;
  repainting = true;
  requestAnimationFrame(() => { repainting = false; ui.painters.forEach(f => f()); });
};

// Runs `draw` and notes the tokens it reads, so that a page offers only the sliders that reach it.
// The renderer reads them from the one table `T`, so the noting wraps its entries for a moment.
export function watching(draw) {
  const values = Object.entries(T);
  for (const [name, value] of values)
    Object.defineProperty(T, name, { configurable: true, enumerable: true, get: () => (ui.used.add(name), value) });
  try { draw(); } finally {
    for (const [name, value] of values)
      Object.defineProperty(T, name, { configurable: true, enumerable: true, writable: true, value });
  }
}

export function select(label, values, value, set) {
  const node = el('select', { onchange: e => set(e.target.value) }, values.map(([v, text]) => el('option', { value: v }, text)));
  node.value = value;
  return el('label', {}, label, node);
}
export const themePick = () => select('Part theme', [['grey', 'warm grey'], ['cream', 'cream']], theme, v => { theme = v; themeChosen = true; render(); });
export function fold(title, ...body) {
  return el('details', { open: !!openFolds.get(title), ontoggle: e => openFolds.set(title, e.target.open) },
    el('summary', {}, title), el('div', {}, ...body));
}
