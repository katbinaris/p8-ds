// Plays the `motion` entries of a contract on top of the inputs now shown.
import { same } from './base.js';
import { SITE, T } from './data.js';
import { BEHIND, markedBox, rendered } from './draw.js';


// The case to open with: the first where everything that moves has something to move.
export function liveCase(id) {
  const moving = (SITE.contracts[id]?.motion || []).map(m => m.driven_by);
  const score = c => moving.filter(name => c.inputs[name]).length;
  if (BEHIND.has(id)) {
    const drawing = SITE.cases[id].filter(c => markedBox(rendered(c, true).mask, c.w));
    const cases = drawing.length ? drawing : SITE.cases[id];
    // A part seen only through what it does to its ground shows nothing at the low end.
    return cases.reduce((best, c) => (score(c) > score(best) ? c : best), cases[cases.length >> 1]);
  }
  // The case with most to move, the first of them; one that draws nothing (a bar at 0) makes no
  // picture to open with. They are tried best first, so that most parts draw one case, not all.
  const best = SITE.cases[id].map((c, i) => [c, i]).sort((a, b) => score(b[0]) - score(a[0]) || a[1] - b[1]).map(([c]) => c);
  return best.find(c => markedBox(rendered(c, true).mask, c.w)) || best[0];
}

export function animator(id) {
  const contract = SITE.contracts[id] || {};
  const moves = (contract.motion || []).map(m => {
    const spec = contract.inputs[m.driven_by] || {};
    // A case caught mid-glide (between cells) is a picture, not a place to stop.
    const stops = SITE.cases[id].map(c => c.inputs[m.driven_by]).filter(v => Array.isArray(v) && v.every(Number.isInteger))
      .filter((v, i, all) => !same(v, all[(i + 1) % all.length]));
    return { ...m, spec, stops };
  });
  const play = (inputs, seconds) => {
    const out = { ...inputs };
    for (const m of moves) {
      if (m.clock) {
        // A time in seconds that runs, starting over after `clock` of them.
        out[m.driven_by] = seconds % m.clock;
      } else if (m.spec.type === 'point') {
        // Glides between the places the cases put it, as the app eases towards a new cursor.
        if (!m.stops.length) continue;
        const beat = 0.7, n = Math.floor(seconds / beat), left = Math.exp(-T.cursor_glide_per_s * (seconds - n * beat));
        const from = m.stops[n % m.stops.length], to = m.stops[(n + 1) % m.stops.length];
        // Snaps once close, as the app does, so that a move always ends exactly on a cell.
        out[m.driven_by] = from.map((v, i) => (Math.abs((to[i] - v) * left) < 0.02 ? to[i] : to[i] - (to[i] - v) * left));
        // The real cursor is where the drawn one is heading: the row name follows it.
        if (m.driven_by === 'cursor_at' && out.cursor) out.cursor = to;
      } else {
        const length = m.seconds || 0.3, t = seconds % (length + 0.5);
        out[m.driven_by] = Math.max(1 - t / length, 0);
      }
    }
    return out;
  };
  play.names = moves.map(m => m.driven_by);
  play.what = moves.map(m => m.what).join(', ');
  return play;
}
