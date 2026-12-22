// The PERUN-8 block: the first app made with the system. The logo is r36-deck's own (docs/img/perun8-logo.gif), the text follows its README.
import LOGO from './assets/perun8-logo.gif';
import { div, el } from './base.js';
import { fact } from './facts.js';

const away = (text, href) => el('a', { class: 'intro-link', href }, text, ' ', el('span', { 'aria-hidden': 'true' }, '↗'));

export function built() {
  // With reduced motion only the first frame is drawn, which is what a canvas takes from a GIF.
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const logo = still ? el('canvas', { width: 640, height: 224, role: 'img', 'aria-label': 'PERUN-8' })
    : el('img', { src: LOGO, width: 640, height: 224, alt: 'PERUN-8' });
  if (still) {
    const source = new Image();
    source.onload = () => logo.getContext('2d').drawImage(source, 0, 0);
    source.src = LOGO;
  }
  return el('section', { class: 'library-section built' },
    div('catalogue-heading', div('', el('p', { class: 'eyebrow' }, 'PERUN-8'), el('h2', {}, 'It started with a groovebox'))),
    logo,
    el('ul', { class: 'facts badge' }, fact('rust', 'Built for Rust')),
    el('p', {}, 'A pocket groovebox for the R36S: drums, synths, grains and a whole song, played with a D-pad, buttons and knobs. It runs under Linux on the handheld and in a simulator on a Mac.'),
    el('p', { class: 'steal' }, 'Clone it, fork it, steal it.'),
    div('intro-actions', away('Get PERUN-8', 'https://github.com/katbinaris/r36-deck'),
      away('Read the manual', 'https://p8.karolmalota.com/')));
}
