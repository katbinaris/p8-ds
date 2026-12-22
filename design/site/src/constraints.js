// The four constraints, in the cards of the live page's principles.
import { div, el } from './base.js';
import { SITE } from './data.js';

export function constraints() {
  const screens = SITE.parts.filter(p => p.level === 'screen');
  const square = screens.filter(p => (SITE.cases[p.id] || []).some(c => c.w === 720 && c.h === 720)).length;
  const card = (no, title, text, part, link) => el('article', {}, el('span', { class: 'principle-no' }, no), el('h3', {}, title),
    el('p', {}, ...[text].flat()), el('a', { href: `#/part/${part}` }, link));
  return el('section', { class: 'principles four' },
    div('section-intro', el('p', { class: 'eyebrow' }, 'CONSTRAINTS'), el('h2', {}, 'The device makes the rules.')),
    card('01', 'Screen', `Built for today's emulators and embedded devices. 640 × 480: few pixels, big impact. ${square === screens.length ? `All ${square}` : `${square} of ${screens.length}`} screens also come in 720 × 720.`, 'screen-pattern', 'See a screen →'),
    card('02', 'Input', [el('strong', {}, 'No pointer, no problem.'), ' Buttons, switches and knobs give a true tactile feel. No touchscreens.'], 'hint-bar', 'See the hint bar →'),
    card('03', 'Colour', `${SITE.roles.length} colours. A part names a colour by its role, never by its value.`, 'knob', 'See a part’s roles →'),
    card('04', 'Motion', 'The contract says what moves and what drives it. The recipe draws every frame.', 'knob', 'See a moving part →'));
}
