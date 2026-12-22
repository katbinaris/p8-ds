// The right column: the device with the tour, its caption, and the credits at the foot. The
// device's top is level with the hero's first line.
import { el, ui } from '../base.js';
import { device, deviceWidth, outlineBox, screenFor } from '../device.js';
import { controls } from './outline.js';
import { show, tour } from './tour.js';

const still = matchMedia('(prefers-reduced-motion: reduce)');
// The height kept for what is above and below the device in its own column.
const AROUND = 190;

// One call can carry several changes; the last is the current one.
const watch = new IntersectionObserver(entries => { show.visible = entries.at(-1).isIntersecting; });

export function column(narrow) {
  const [w, h] = outlineBox(screenFor({ w: 640, h: 480 }));
  const room = window.innerWidth > 1360 ? 388 : 328;
  const outline = narrow ? Math.min(360, window.innerWidth - 32) : Math.min(room, Math.floor((window.innerHeight - AROUND) * w / h));
  // The device draws once before its outline can be reached, so the controls join after.
  let pose = () => {};
  const unit = device(deviceWidth(1000, outline), (at, force) => tour(at, force, t => pose(t)), () => !still.matches);
  pose = controls(unit.querySelector('svg'));
  pose(null);
  const aside = el('aside', { class: 'preview tour' }, unit,
    el('p', { class: 'small dim tour-caption' }, 'PERUN-8 on an R36S: pattern, arranger, effects, samples, mixer.'),
    el('div', { class: 'small dim tour-credits' },
      el('p', {}, 'MIT licence. © 2026 Karol Malota.'),
      el('p', {}, el('a', { href: 'https://github.com/katbinaris/r36-deck' }, 'Made for PERUN-8 ', el('span', { 'aria-hidden': 'true' }, '↗')))));
  watch.disconnect();
  watch.observe(aside);
  if (!narrow) ui.mounted.push(() => {
    const first = document.querySelector('.intro .eyebrow');
    const svg = aside.querySelector('.device svg');
    // The outline's drawing starts a little inside its box; the capitals a little inside their line.
    const inside = (svg.getBBox().y - svg.viewBox.baseVal.y) * svg.getScreenCTM().a;
    aside.style.paddingTop = `${Math.max(first.getBoundingClientRect().top + 4 - inside - aside.getBoundingClientRect().top, 0)}px`;
  });
  return aside;
}
