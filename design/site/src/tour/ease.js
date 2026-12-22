// Where the controls are at `t` seconds of the loop, from script.js's presses. Every value is a
// smooth function of time, so it can be read on any frame, however often the screen is drawn.
import { LEAD, PRESSES } from './script.js';

// A button goes down quickly, stays long enough to be seen, and comes up softer.
const DOWN = 0.07, HELD = 0.26, UP = 0.24;
// Between two presses of one button it starts up this long before the next, so each one shows.
const APART = 0.13;
// A stick takes this long to reach its side and to come back to the centre.
const OUT = 0.26, BACK = 0.34;

const clamp = v => Math.min(Math.max(v, 0), 1);
// Ease in and out: 0 at 0, 1 at 1, at rest at both.
const smooth = v => { const c = clamp(v); return c * c * (3 - 2 * c); };
// The area under smooth(x / long) from 0 to x.
const area = (x, long) => {
  const v = clamp(x / long);
  return long * (v ** 3 - v ** 4 / 2) + Math.max(x - long, 0);
};

// A stick's way to its side: 0 at the centre, 1 over.
const over = (t, from, to) => smooth((t - from) / OUT) - smooth((t - to) / BACK);

// How far a knob held from `from` to `to` has turned, 0 to 1: it turns as fast as the stick is
// over, `LEAD` behind it.
export const turned = (t, from, to) => {
  const x = t - LEAD;
  return clamp((area(x - from, OUT) - area(x - to, BACK)) / (to - from + (BACK - OUT) / 2));
};

const BUTTONS = PRESSES.filter(p => !p.key.includes('-')).map((p, i, all) => {
  const next = all.slice(i + 1).find(q => q.key === p.key);
  // A button held on purpose (A, Start) stays down as long as the script says.
  const end = p.to - p.from > HELD ? p.to : p.from + HELD;
  return { key: p.key, from: p.from, end: Math.max(Math.min(end, next ? next.from - APART : end), p.from + DOWN) };
});
const STICKS = PRESSES.filter(p => p.key.includes('-')).map(p => {
  const [side, way] = p.key.split('-');
  return { ...p, side, way: way === 'right' ? 1 : -1 };
});

// Each button's depth, 0 to 1, and each stick's place, -1 to 1.
export function pose(t) {
  const depth = {}, sticks = { ls: 0, rs: 0 };
  if (t === null) return { depth, sticks };
  for (const b of BUTTONS) {
    const v = smooth((t - b.from) / DOWN) - smooth((t - b.end) / UP);
    if (v > (depth[b.key] || 0)) depth[b.key] = v;
  }
  for (const s of STICKS) sticks[s.side] += s.way * over(t, s.from, s.to);
  return { depth, sticks };
}
