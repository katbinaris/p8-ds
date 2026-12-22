// On a narrow screen the rail and part list are a slide-out drawer, opened from a top bar. On a
// wide one the same elements are two columns, and the bar and backdrop are not shown.
import { div, el, repoLink, view } from './base.js';

// The same width as in narrow.css.
const query = matchMedia('(max-width: 900px)');
export const isNarrow = () => query.matches;

function apply() {
  const shell = document.querySelector('.shell');
  if (!shell) return;
  shell.classList.toggle('open', view.drawer);
  shell.querySelector('.menu').setAttribute('aria-expanded', String(view.drawer));
  // The page behind an open drawer takes no focus or taps.
  for (const node of shell.querySelectorAll(':scope > main, :scope > .bar')) node.inert = view.drawer;
}

function openDrawer() {
  view.drawer = true;
  apply();
  // Not the search box: that would bring up a phone's keyboard.
  document.querySelector('.nav .rail a').focus();
}

export function closeDrawer(refocus) {
  if (!view.drawer) return;
  view.drawer = false;
  apply();
  if (refocus) document.querySelector('.menu').focus();
}

export function topBar(main) {
  main.inert = view.drawer;
  const button = el('button', { class: 'menu', 'aria-label': 'Open the part list', 'aria-expanded': String(view.drawer),
    onclick: openDrawer }, '☰');
  const bar = el('header', { class: 'bar' }, button, el('a', { href: '#/', onclick: () => { view.level = ''; view.query = ''; } }, 'P8-DS'), repoLink('repo'));
  bar.inert = view.drawer;
  return bar;
}

export function navigation(rail, explorer) {
  // Picking closes it, also when the part picked is the one already shown.
  const nav = el('div', { class: 'nav', onclick: e => e.target.closest('a') && closeDrawer(true) }, rail, explorer);
  const scrim = el('div', { class: 'scrim', onclick: () => closeDrawer(true) });
  if (view.drawer) queueMicrotask(apply);
  return [scrim, nav];
}

addEventListener('keydown', e => { if (e.key === 'Escape') closeDrawer(true); });
query.addEventListener('change', () => closeDrawer());
