// The frame around every page: level rail, part list, light and dark, and the router.
import { LEVELS, copy, div, drawn, el, followChrome, matching, openLevels, partById, repoLink, theme, ui, view } from './base.js';
import { moves } from './canvas.js';
import { SITE } from './data.js';
import { partView } from './docs.js';
import { seen } from './draw.js';
import { closeDrawer, isNarrow, navigation, topBar } from './drawer.js';
import { animator, liveCase } from './motion.js';
import { startView } from './start.js';

const ICONS = {
  operation: 'M3 15L12 6l-3-3 6 0 0 6-3-3', atom: 'M9 6a3 3 0 100 6 3 3 0 000-6z',
  molecule: 'M5 10a3 3 0 100 6 3 3 0 000-6zM13 2a3 3 0 100 6 3 3 0 000-6zM7 11l4-4',
  organism: 'M9 2a3 3 0 100 6 3 3 0 000-6zM4.5 10a3 3 0 100 6 3 3 0 000-6zM13.500 10a3 3 0 100 6 3 3 0 000-6z',
  group: 'M2 5V3h3M13 3h3v2M16 13v2h-3M5 15H2v-2M6 7h6v4H6z', picture: 'M2 3h14v12H2zM2 13l4-4 3 3 3-4 4 5',
  screen: 'M5 2h8v14H5zM7 4h4v5H7zM8 12h2', chrome: 'M9 3a6 6 0 100 12 6 6 0 000-12zM9 3v12M9 6h5M9 9h6M9 12h5',
};
function icon(name) {
  const span = el('span', {});
  span.innerHTML = `<svg viewBox="0 0 18 18"><path d="${ICONS[name]}"/></svg>`;
  return span.firstChild;
}

const chromeKey = 'perun-site-chrome';
function setChrome(mode) {
  document.documentElement.dataset.chrome = mode;
  followChrome(mode);
  // Storage can be refused for a page opened from disk; the switch still works without it.
  try { localStorage.setItem(chromeKey, mode); } catch { /* not remembered */ }
}
function firstChrome() {
  try { const kept = localStorage.getItem(chromeKey); if (kept) return kept; } catch { /* not remembered */ }
  return matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

// "On device" starts on; the choice holds across pages and reloads.
const deviceKey = 'perun-site-on-device';
export function setOnDevice(on) {
  view.onDevice = on;
  try { localStorage.setItem(deviceKey, on ? '1' : '0'); } catch { /* not remembered */ }
}
function firstOnDevice() {
  try { return localStorage.getItem(deviceKey) !== '0'; } catch { return true; }
}

// Screen background starts off, so that a part is seen alone; the choice is kept too.
const screenKey = 'perun-site-screen-bg';
function setScreenBg(on) {
  view.screenBg = on;
  try { localStorage.setItem(screenKey, on ? '1' : '0'); } catch { /* not remembered */ }
}
function firstScreenBg() {
  try { return localStorage.getItem(screenKey) === '1'; } catch { return false; }
}
export const screenBgToggle = () => el('button', { class: view.screenBg ? 'on' : '',
  title: 'Show each part on the screen colour, at its full rectangle, as the app draws it',
  onclick: () => { setScreenBg(!view.screenBg); render(); } }, 'Screen background');

// Icons only: the label shows beside the icon on hover and keyboard focus.
function rail() {
  const named = (text, cls) => ({ class: cls, 'aria-label': text, 'data-label': text });
  const item = (level, text) => el('button', { ...named(text, view.level === level ? 'on' : ''), onclick: () => {
    view.level = level; render();
  } }, icon(level));
  const dark = document.documentElement.dataset.chrome === 'dark';
  const logo = el('a', { href: '#/', ...named('P8-DS design system', view.page === 'start' && !view.level ? 'mark on' : 'mark'), onclick: e => {
    view.level = ''; view.query = '';
    // Already at the start page's address, so no change of address draws it again.
    if (view.page === 'start' && ['', '#/'].includes(location.hash)) { e.preventDefault(); render(); }
  } });
  logo.innerHTML = SITE.mark;
  return el('nav', { class: 'rail' }, logo,
    LEVELS.map(l => item(l, l[0].toUpperCase() + l.slice(1) + 's')),
    repoLink('repo'),
    el('button', { ...named(dark ? 'Light site' : 'Dark site', 'chrome'), onclick: () => {
      setChrome(dark ? 'light' : 'dark'); render();
    } }, icon('chrome')));
}

function fillList(list) {
  list.replaceChildren(...LEVELS.filter(l => !view.level || l === view.level).map(level => {
    const found = matching(level), silent = found.filter(p => SITE.draws_nothing[p.id]);
    const rest = found.filter(p => !drawn(p.id) && !SITE.draws_nothing[p.id]);
    if (!found.length) return null;
    const link = p => el('a', { href: `#/part/${p.id}`, title: p.what,
      class: [drawn(p.id) || SITE.draws_nothing[p.id] ? '' : 'undrawn', view.page === 'part' && p.id === view.id ? 'here' : ''].join(' ').trim() }, p.id);
    const forced = view.query || view.level;
    return el('details', { open: !!forced || openLevels.has(level), ontoggle: e => {
      if (!forced) openLevels[e.target.open ? 'add' : 'delete'](level);
    } }, el('summary', {}, level + 's'), found.filter(p => drawn(p.id)).map(link),
    rest.length ? el('h4', {}, 'not drawn yet') : null, rest.map(link),
    silent.length ? el('h4', {}, 'draws nothing') : null, silent.map(link));
  }).filter(Boolean));
}

function explorer() {
  const list = el('div', { class: 'list', 'data-scroll': 'list' });
  fillList(list);
  return el('section', { class: 'explorer' },
    el('input', { type: 'search', placeholder: 'Search parts', 'aria-label': 'Search parts', value: view.query, oninput: e => {
      view.query = e.target.value.trim().toLowerCase();
      fillList(list);
      if (view.page === 'start') render(true);
    } }), list);
}

// Draws the page again, keeping scroll positions and, while typing, the search box.
export function render(typing) {
  const scrolls = [...document.querySelectorAll('[data-scroll]')].map(n => [n.dataset.scroll, n.scrollTop, n.scrollLeft]);
  const kept = typing === true ? document.querySelector('.explorer') : null;
  // The rail is built anew, so keyboard focus is put back on the same place in it.
  const focused = [...document.querySelectorAll('.rail > *')].indexOf(document.activeElement);
  seen.disconnect();
  ui.painters = []; ui.tickers = []; ui.mounted = [];
  document.documentElement.style.setProperty('--ground', `rgb(${SITE.palettes[theme][0]})`);
  const main = view.page === 'part' ? partView() : startView();
  // On a narrow screen the page itself scrolls, not its columns.
  main.dataset.scroll = 'main';
  const shell = document.querySelector('.shell');
  if (kept) { main.inert = view.drawer; shell.querySelector('main').replaceWith(main); }
  else document.getElementById('app').replaceChildren(el('div', { class: view.drawer ? 'shell open' : 'shell' }, topBar(main), navigation(rail(), explorer()), main));
  ui.mounted.forEach(f => f());
  if (focused >= 0) document.querySelectorAll('.rail > *')[focused].focus();
  for (const [name, top, left] of scrolls) {
    const node = document.querySelector(`[data-scroll="${name}"]`);
    if (node) Object.assign(node, { scrollTop: top, scrollLeft: left });
  }
}

function route() {
  const id = location.hash.replace('#/part/', '');
  view.page = partById[id] ? 'part' : 'start';
  view.id = view.page === 'part' ? id : '';
  closeDrawer();
  Object.assign(view, { tab: 'canvas', grid: false, bounds: false, zoom: 0, playing: false });
  if (view.page === 'part') {
    openLevels.add(partById[id].level);
    // A part outside the chosen level (followed from relations) shows the whole list again.
    if (view.level && view.level !== partById[id].level) view.level = '';
  }
  if (view.page === 'part' && drawn(id)) {
    view.chosen = liveCase(id);
    view.inputs = copy(view.chosen.inputs);
    view.animate = animator(id);
    view.playing = moves();
  }
  for (const node of document.querySelectorAll('[data-scroll]:not(.list)')) node.removeAttribute('data-scroll');
  render();
  document.querySelector('.list .here')?.scrollIntoView({ block: 'nearest' });
}

setChrome(firstChrome());
view.onDevice = firstOnDevice();
view.screenBg = firstScreenBg();
window.onhashchange = route;
// A phone's keyboard and address bar resize the window; only a new width needs a new page there.
let width = window.innerWidth;
window.onresize = () => {
  const same = width === window.innerWidth;
  width = window.innerWidth;
  if (!(same && isNarrow())) render();
};
route();
(function tick(now) {
  if (now) ui.tickers.forEach(f => f(now / 1000));
  requestAnimationFrame(tick);
})();
