// The start page: what the system is, its sections, a thumbnail of every drawn part, and the app
// running on the handheld beside them.
import { ABOUT, LEVELS, REPO, div, drawn, el, matching, partLink, view } from './base.js';
import { assembly } from './assembly.js';
import { built } from './built.js';
import { colours } from './colour.js';
import { constraints } from './constraints.js';
import { contract } from './contract.js';
import { SITE } from './data.js';
import { thumb } from './draw.js';
import { facts } from './facts.js';
import { liveCase } from './motion.js';
import { column } from './tour/column.js';

function catalogue() {
  const levels = LEVELS.filter(l => !view.level || l === view.level);
  const sections = levels.map(level => {
    const found = matching(level), seen = found.filter(p => drawn(p.id)), rest = found.filter(p => !drawn(p.id) && !SITE.draws_nothing[p.id]);
    const silent = found.filter(p => SITE.draws_nothing[p.id]);
    if (!found.length) return null;
    return el('section', { class: 'level-section' }, el('h2', {}, level + 's'), el('p', { class: 'level-intro' }, ABOUT[level]),
      seen.length ? div('cards', seen.map(p => el('a', { href: `#/part/${p.id}`, class: 'card', title: p.what },
        thumb(() => liveCase(p.id), [144, 80], p.id), el('span', {}, p.id)))) : null,
      rest.length ? [el('h4', {}, 'Not drawn yet'), div('undrawn-list', rest.map(p => SITE.not_drawn[p.id]
        ? el('div', {}, partLink(p.id), ` ${SITE.not_drawn[p.id]}`) : partLink(p.id)))] : null,
      silent.length ? [el('h4', {}, 'Draws nothing of its own'), div('undrawn-list',
        silent.map(p => el('div', {}, partLink(p.id), ` ${SITE.draws_nothing[p.id]}`)))] : null);
  }).filter(Boolean);
  return sections.length ? sections : [el('p', { class: 'dim' }, 'No part matches.')];
}

function intro() {
  const mark = el('div', { class: 'intro-mark', 'aria-hidden': 'true' });
  mark.innerHTML = SITE.mark;
  const out = () => el('span', { 'aria-hidden': 'true' }, ' ↗');
  return el('section', { class: 'intro' },
    div('intro-copy',
      el('p', { class: 'eyebrow' }, 'P8-DS  /  PIXEL UI SYSTEM'),
      el('h1', {}, 'Small screen. Big opinions. Steal it.'),
      el('p', { class: 'intro-lede' }, 'One contract per part. Rust and web draw it the same, to the pixel.'),
      el('p', { class: 'intro-scope dim' }, 'A pocket groovebox needed it. Now it is yours to build with.'),
      div('intro-actions',
        el('a', { class: 'intro-link primary', href: '#/part/screen-pattern' }, 'Explore the system', out()),
        el('a', { class: 'intro-link', href: REPO }, 'View the source', out()))),
    div('hero-art', mark, div('hero-caption', el('span', {}, 'CONTRACT / PIXELS'), el('span', {}, '16 COLOURS · 640 × 480'))),
    facts());
}

export function startView() {
  const library = el('section', { class: 'library-section' },
    div('catalogue-heading', div('', el('p', { class: 'eyebrow' }, 'THE LIBRARY'), el('h2', {}, 'Explore the building blocks'))),
    catalogue());
  const grid = el('div', { class: 'catalogue', 'data-scroll': 'catalogue' });
  // A level or a search in the left menu shows the catalogue alone.
  if (view.level || view.query) {
    grid.append(library);
    return el('main', { class: 'home full' }, grid);
  }
  grid.append(intro(), assembly(), constraints(), colours(), contract(), built(), library);
  // The device's column does not scroll with the page. Without room for it, it sits in the flow.
  if (matchMedia('(max-width: 1100px)').matches) {
    library.before(column(true));
    return el('main', { class: 'home' }, grid);
  }
  return el('main', { class: 'home' }, grid, column(false));
}
