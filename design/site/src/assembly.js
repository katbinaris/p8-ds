// The assembly under the hero: a screen's parts arrive in place, then the
// screen is rebuilt into the next. A part both screens use, at about the same place, stays.
import { div, el, ui } from './base.js';
import { screenOf } from './pieces.js';
import { present, sizeKey } from './player.js';

const HERO = ['screen-pattern', 'screen-mixer', 'screen-synths', 'screen-arranger', 'screen-effects'];
const LEAVE = 0.4, STEP = 0.16, FLY = 0.45, HOLD = 2.2, RISE = 28;
const still = matchMedia('(prefers-reduced-motion: reduce)');
const hero = { at: 0, last: null, t: 0, playing: !still.matches, then: null };
const ease = v => 1 - (1 - Math.min(Math.max(v, 0), 1)) ** 3;
const screenName = () => HERO[hero.at].replace('screen-', '').toUpperCase();

function timing() {
  const now = screenOf(HERO[hero.at]);
  const before = hero.last === null ? null : screenOf(HERO[hero.last]);
  const free = before ? [...before.parts] : [], kept = new Set();
  for (const p of now.parts) {
    const i = free.findIndex(q => q.part === p.part && Math.hypot(q.x + q.w / 2 - p.x - p.w / 2, q.y + q.h / 2 - p.y - p.h / 2) < 60);
    if (i >= 0) { kept.add(p); free.splice(i, 1); }
  }
  const fresh = now.parts.filter(p => !kept.has(p));
  const leave = free.length ? LEAVE : 0, gap = Math.min(STEP, 1.6 / Math.max(fresh.length, 1));
  const arrived = leave + fresh.length * gap + FLY;
  return { now, before, kept, leaving: free, fresh, leave, gap, arrived, total: arrived + HOLD };
}

// The picture at the screens' own size; player.js shows it at the player's.
const source = Object.assign(document.createElement('canvas'), { width: 640, height: 480 });

function paint(canvas) {
  const m = timing(), t = hero.t, done = t >= m.arrived;
  const key = `${hero.at}|${done ? 'done' : t}|${document.documentElement.dataset.chrome}|${sizeKey(canvas)}`;
  if (canvas.dataset.key === key) return;
  canvas.dataset.key = key;
  const g = source.getContext('2d');
  g.imageSmoothingEnabled = false;
  if (done) {
    g.drawImage(m.now.whole, 0, 0);
    return present(canvas, source);
  }
  const put = (p, alpha = 1, lift = 0) => {
    g.globalAlpha = alpha;
    g.drawImage(p.canvas, p.x, p.y + Math.round(lift));
    g.globalAlpha = 1;
  };
  g.clearRect(0, 0, source.width, source.height);
  for (const p of (t < m.leave ? m.before : m.now).ground) put(p);
  if (t < m.leave) {
    const gone = new Set(m.leaving);
    for (const p of m.before.parts) put(p, gone.has(p) ? 1 - ease(t / m.leave) : 1);
    return present(canvas, source);
  }
  for (const p of m.now.parts) {
    if (m.kept.has(p)) { put(p); continue; }
    const v = ease((t - m.leave - m.fresh.indexOf(p) * m.gap) / FLY);
    if (v > 0) put(p, v, RISE * (1 - v));
  }
  present(canvas, source);
}

function step(by) {
  hero.last = hero.at;
  hero.at = (hero.at + by + HERO.length) % HERO.length;
  // Paused or with reduced motion, the next screen is shown assembled.
  hero.t = hero.playing ? 0 : timing().arrived;
}
// The screen and its control bar. Called on every draw of the page; the animation keeps its place.
export function assembly() {
  const canvas = el('canvas', { width: 640, height: 480, role: 'img', 'aria-label': 'A screen being assembled from its parts' });
  const play = el('button', { type: 'button' });
  const name = el('strong', {}), place = el('span', { class: 'dim' });
  const label = () => {
    play.textContent = hero.playing ? '❚❚ Pause' : '▶ Play';
    name.textContent = screenName();
    place.textContent = `${hero.at + 1} of ${HERO.length}`;
  };
  play.onclick = () => { hero.playing = !hero.playing; label(); };
  const move = (by, text, what) => el('button', { type: 'button', 'aria-label': what, onclick: () => { step(by); label(); paint(canvas); } }, text);
  if (!hero.playing && hero.t === 0 && still.matches) hero.t = timing().arrived;
  const draw = () => { delete canvas.dataset.key; paint(canvas); };
  ui.painters.push(draw);
  draw();
  label();
  ui.tickers.push(seconds => {
    const dt = hero.then === null ? 0 : Math.min(seconds - hero.then, 0.1);
    hero.then = seconds;
    if (hero.playing) {
      hero.t += dt;
      if (hero.t > timing().total) { step(1); label(); }
    }
    paint(canvas);
  });
  return el('section', { class: 'library-section assembly' },
    div('catalogue-heading', div('', el('p', { class: 'eyebrow' }, 'ASSEMBLY'), el('h2', {}, "Don't redraw. Assemble."))),
    el('p', { class: 'lede' }, 'Watch the interface come alive. Modular parts click into sleek, retro screens, and whatever two screens share stays right where it is.'),
    div('player', canvas, div('player-bar',
      div('player-buttons', move(-1, '← Previous', 'Previous screen'), play, move(1, 'Next →', 'Next screen')),
      el('p', { class: 'player-place', 'aria-live': 'off' }, name, place))));
}
still.addEventListener('change', () => { hero.playing = !still.matches; });
