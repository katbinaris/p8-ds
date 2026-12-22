// What the hands do during the tour, on the app's own controls (r36-deck, docs/OPERATION.md).
// Everything on the screen follows from this list, and the outline's controls move by it.

// A press shows this long before the screen answers.
export const LEAD = 0.1;
export const LENGTH = 25.4;
// The one screen shown with reduced motion: the pattern with its steps on.
export const STILL = 3.9;

const tap = (key, at, long = 0.18) => ({ key, from: at, to: at + long });
const taps = (key, ...at) => at.map(t => tap(key, t));
// A stick held to one side; `key` is the stick and the direction.
const hold = (key, from, to) => ({ key, from, to });

export const PRESSES = [
  // Pattern: A puts a step on, two to the right, again.
  ...taps('a', 0.5, 1.45, 2.4, 3.35),
  ...taps('right', 0.9, 1.15, 1.85, 2.1, 2.8, 3.05),
  // R1 to the Arranger, a screen a press.
  ...taps('r1', 3.9, 4.2, 4.5, 4.8, 5.1),
  // Three bars right; hold A and press Up twice for pattern B; Start plays the song.
  ...taps('right', 5.6, 5.9, 6.2), tap('a', 6.6, 1.3), ...taps('up', 6.95, 7.4), tap('start', 8.4, 0.25),
  ...taps('r1', 10.1, 10.4, 10.7),
  // Delay: X picks the knob, the right stick turns it. R2 changes to the reverb.
  tap('x', 11.3), hold('rs-right', 11.6, 13.0), tap('x', 13.2), hold('rs-right', 13.5, 14.6), tap('r2', 14.9),
  hold('rs-right', 15.3, 16.3), tap('x', 16.5), hold('rs-right', 16.8, 17.7),
  tap('r1', 18.0),
  // Samples: right steps through the files, A loads one.
  ...taps('right', ...Array.from({ length: 9 }, (_, i) => 18.55 + i * 0.22)), tap('a', 20.7),
  ...taps('r1', 21.1, 21.4),
  // Mixer: SD down, one right, CH up. Start held stops the song; L1 goes back to the pattern.
  hold('rs-left', 21.9, 22.9), tap('right', 23.05), hold('rs-right', 23.3, 24.3),
  tap('start', 24.45, 0.75), tap('l1', LENGTH - LEAD),
];

// The order L1 and R1 step through, as in the app.
export const ORDER = ['screen-pattern', 'screen-mixer', 'screen-drums', 'screen-synths', 'screen-granular',
  'screen-arranger', 'screen-router', 'screen-flow', 'screen-effects', 'screen-samples'];

// Each change of screen: when, which way, from which and to which. L1's comes at the loop's start.
export const CHANGES = (() => {
  let at = 0;
  return PRESSES.filter(p => p.key === 'r1' || p.key === 'l1')
    .map(p => ({ at: (p.from + LEAD) % LENGTH, dir: p.key === 'r1' ? 1 : -1 }))
    .map(c => ({ ...c, at: c.at < 1e-6 || c.at > LENGTH - 1e-6 ? 0 : c.at }))
    .sort((a, b) => (a.at || LENGTH) - (b.at || LENGTH))
    .map(c => {
      const from = at;
      at = (at + c.dir + ORDER.length) % ORDER.length;
      return { ...c, from: ORDER[from], to: ORDER[at] };
    })
    .sort((a, b) => a.at - b.at);
})();

// How many presses of `key` the screen has answered between `since` and `t`.
export const answered = (key, t, since = 0) => PRESSES.filter(p => p.key === key && p.from >= since && p.from + LEAD <= t).length;
