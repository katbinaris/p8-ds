// Facts under the hero's buttons, each one shown by the repository. The icons are our own line
// drawings, in the manner of the rail's, but for Rust: `assets/rust-logo.svg` is the official logo from
// rust-lang.org, shown whole and in one colour, as a label of fact and not as an endorsement.
import RUST from './assets/rust-logo.svg?raw';
import { el } from './base.js';
import { SITE } from './data.js';

// Drawn on a 20 grid, inside 2 to 18, outlines only.
const ICONS = {
  code: '<path d="M6.5 5.5L2 10l4.5 4.5M13.5 5.5L18 10l-4.5 4.5M11.5 4l-3 12"/>',
  pixels: '<path d="M3 3h14v14H3zM3 7.7h14M3 12.3h14M7.7 3v14M12.3 3v14"/>',
  box: '<path d="M10 2l7 4v8l-7 4-7-4V6zM3 6l7 4 7-4M10 10v8"/>',
  eye: '<path d="M1.5 10C4 5.8 6.8 4.5 10 4.5s6 1.3 8.5 5.5c-2.5 4.2-5.3 5.5-8.5 5.5S4 14.2 1.5 10zM10 7.5a2.5 2.5 0 110 5 2.5 2.5 0 010-5z"/>',
  sprite: '<path d="M6 3h8v3h3v8h-3v3h-2v-3H8v3H6v-3H3V6h3zM7.5 8.5v2M12.5 8.5v2"/>',
  spark: '<path d="M8.5 4l1.8 4.7L15 10.5l-4.7 1.8L8.5 17l-1.8-4.7L2 10.5l4.7-1.8zM15.5 2v5M13 4.5h5"/>',
};

// The official file as it is: only the empty border round the mark is cropped, so that it sits
// at the size of the other icons.
export function rust() {
  const holder = el('span', {});
  holder.innerHTML = RUST;
  const svg = holder.querySelector('svg');
  for (const name of ['width', 'height']) svg.removeAttribute(name);
  svg.setAttribute('viewBox', '19 19 104 104');
  svg.setAttribute('class', 'rust');
  return svg.outerHTML;
}

export function facts() {
  return el('ul', { class: 'facts' }, [['rust', 'Made for Rust'], ['code', 'Open source (MIT)'],
    ['pixels', `${SITE.reference_cases} pixel-exact cases`], ['box', 'No dependencies in p8-core'], ['spark', 'AI can assemble it']]
    .map(([icon, text]) => fact(icon, text)));
}

// One icon and its words; the colour section uses it too.
export function fact(icon, text) {
  const mark = el('span', { 'aria-hidden': 'true' });
  mark.innerHTML = icon === 'rust' ? rust() : `<svg viewBox="0 0 20 20">${ICONS[icon]}</svg>`;
  return el('li', {}, mark, el('span', {}, text));
}
