// The palette as two strips, by role, with what it gives the screen: legibility, computed here
// from the palette values, and the retro pixel style. Values and role names are from the site's
// data, the uses from the comments in p8-core, the part counts from the contracts.
import COLOR from '../../../crates/p8-core/src/color.rs?raw';
import { div, el } from './base.js';
import { SITE } from './data.js';
import { fact } from './facts.js';

const PALETTES = [['grey', 'Warm grey'], ['cream', 'Cream']];
const FAMILIES = [['Surfaces', [0, 1, 2, 3]], ['Text', [4, 5]], ['Accent', [6, 7, 12]], ['Dither steps', [8, 9, 10, 11]], ['Signals', [13, 14, 15]]];
// Shorter wording for the comments that carry a colour name.
const PLAIN = { 'Cream (values, keycap top)': 'Values, keycap top', 'Brick (selected, live, focused)': 'Selected, live, focused',
  'Deep brick (brick keycap lip, trails)': 'Keycap lip, trails', 'Dim brick': 'Dimmed accent',
  'Label grey (secondary text, keycap lip)': 'Secondary text, keycap lip', 'Amber (recorded motion only)': 'Recorded motion only',
  'Record red (REC only)': 'Recording only', 'Canvas': 'Screen ground' };
const USES = COLOR.split('PALETTE_RETRO_GREY: ColorLut = [')[1].split('];')[0].split('\n')
  .filter(l => l.includes('//')).map(l => l.split(/\/\/ \d+: /)[1]).map(t => PLAIN[t] || t);

const hex = (name, i) => '#' + SITE.palettes[name][i].map(v => v.toString(16).padStart(2, '0')).join('');

// Each palette as one unbroken strip, grouped by family; the role picked is spelled out.
function strips() {
  const readout = el('p', { class: 'readout', 'aria-live': 'polite' }), cells = [];
  const pick = i => {
    const role = SITE.roles[i], parts = SITE.parts.filter(p => SITE.contracts[p.id]?.colours?.includes(role)).length;
    cells.forEach(b => b.setAttribute('aria-pressed', String(Number(b.dataset.i) === i)));
    readout.replaceChildren(el('code', {}, `${i} ${role}`), el('span', {}, USES[i]),
      el('span', { class: 'dim' }, `${hex('grey', i)} · ${hex('cream', i)} · ${parts} contracts`));
  };
  const cell = (name, label, i) => {
    const button = el('button', { type: 'button', class: 'cell', 'data-i': String(i), 'aria-label': `${SITE.roles[i]}, ${label} ${hex(name, i)}` });
    button.style.background = hex(name, i);
    button.onclick = button.onfocus = button.onmouseenter = () => pick(i);
    cells.push(button);
    return button;
  };
  const families = FAMILIES.map(([title, slots]) => {
    const family = div('family', el('h4', {}, title), PALETTES.map(([name, label]) => div('run', slots.map(i => cell(name, label, i)))),
      div('numbers', slots.map(i => el('span', {}, String(i)))));
    family.style.flexGrow = slots.length;
    family.style.flexBasis = `${slots.length * 34}px`;
    return family;
  });
  pick(6);
  return [div('families', families), readout];
}

// WCAG contrast of value, label and accent on canvas, panel and cell, in both palettes: the
// lowest of the eighteen, rounded down so that the claim is never above it.
const light = rgb => rgb.map(v => v / 255).map(v => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
  .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
const ratio = (a, b) => (Math.max(light(a), light(b)) + 0.05) / (Math.min(light(a), light(b)) + 0.05);
function contrast() {
  const slot = role => SITE.roles.indexOf(role);
  const all = Object.values(SITE.palettes).flatMap(p => ['value', 'label', 'accent']
    .flatMap(fg => ['canvas', 'panel', 'cell'].map(bg => ratio(p[slot(fg)], p[slot(bg)]))));
  return (Math.floor(Math.min(...all) * 10) / 10).toFixed(1);
}

export function colours() {
  return el('section', { class: 'library-section doc colour-section' },
    div('catalogue-heading', div('', el('p', { class: 'eyebrow' }, 'COLOUR'), el('h2', {}, `${SITE.roles.length} colours, all with a job`))),
    el('p', {}, 'Two palettes, same roles. Warm grey on top, cream below.'),
    strips(),
    el('ul', { class: 'facts palette-facts' }, fact('eye', `Contrast: ${contrast()}:1 or better`), fact('sprite', 'Pixel font, retro look')),
    el('p', { class: 'palette-note' }, 'Calculated for value, label and accent text on canvas, panel and cell, in both palettes.'));
}
