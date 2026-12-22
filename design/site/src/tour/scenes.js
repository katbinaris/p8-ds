// What each screen is given at `t` seconds into the loop. The inputs start from the screen's own
// cases in the site's data, and change only as the presses in script.js say.
import { SITE } from '../data.js';
import { turned } from './ease.js';
import { LEAD, answered } from './script.js';

const given = (id, name) => structuredClone(SITE.cases[id].find(c => c.w === 640 && (!name || c.name === name)).inputs);
const clamp = v => Math.min(Math.max(v, 0), 1);
// 0 before `from`, 1 after `from + long`, eased between.
const ramp = (t, from, long) => { const v = clamp((t - from) / long); return v * v * (3 - 2 * v); };
const mix = (a, b, v) => a + (b - a) * v;
const percent = v => `${Math.round(v * 100)}%`;

// The song starts on the Arranger, is paused by Start on the Mixer and stops while it is held.
const transport = t => (t < 8.5 ? 'STOP' : t < 24.55 ? 'SONG' : t < 25.05 ? 'PAUSED' : 'STOP');
const head = (inputs, path) => Object.assign(inputs.header, path && { path }, { transport: transport(t_now) });
let t_now = 0;

function pattern(t) {
  const inputs = given('screen-pattern', 'track knobs'), { grid } = inputs, row = 2;
  for (let c = 0; c < grid.cols; c++) grid.active_cells[row * grid.cols + c] = false;
  const col = answered('right', Math.min(t, 3.8));
  for (let i = 0; i < answered('a', Math.min(t, 3.8)); i++) grid.active_cells[row * grid.cols + i * 2] = true;
  // The drawn cursor glides to the one the D-pad moved, as in the app.
  const last = [0.9, 1.15, 1.85, 2.1, 2.8, 3.05][col - 1];
  const at = col ? col - 1 + ramp(t, last + LEAD, 0.14) : 0;
  Object.assign(grid, { cursor: [row, col], cursor_at: [row, at], playhead_col: -1, pulse: 0 });
  delete inputs.note_playhead;
  const step = `STEP ${String(col + 1).padStart(2, '0')}`;
  head(inputs, ['CH', step]);
  inputs.tabs = ['TRACK // CH', 'ENVELOPE', step, 'SONG KEY'];
  return inputs;
}

// The cursor crosses to the first empty bar, A held and Up gives it B, and the song starts.
function arranger(t) {
  const inputs = given('screen-arranger', 'stopped'), { timeline } = inputs;
  const cursor = answered('right', t, 5.5), ups = answered('up', t), name = ['-', 'A', 'B'][ups];
  const position = t < 8.5 ? null : (t - 8.5) * 1.25;
  timeline.bars.forEach((bar, i) => {
    const used = i < 3 || (i === 3 && ups > 0), here = position !== null && i === Math.floor(position);
    Object.assign(bar, { used, name: used ? ['A', 'A', 'B', name][i] : '-', inside_loop: true,
      cursor_row: i === cursor ? timeline.cursor_row : null, playing: here, progress: here ? position % 1 : 0 });
  });
  inputs.overview = inputs.overview.map((_, i) => (i < (ups ? 4 : 3) ? 'used' : 'empty'));
  timeline.position = position;
  Object.assign(inputs.knobs[0], { value: [0, 0, 0.25][ups], value_text: name });
  const bar = `BAR ${String(cursor + 1).padStart(2, '0')}`;
  head(inputs, ['CH', bar]);
  inputs.tabs = ['TRACK // CH', bar, 'SONG'];
  return inputs;
}

// What the effect has been playing, newest first, 60 a second: a hit every half second, `late`
// seconds after it was sent.
const history = (t, late, strength) => Array.from({ length: 180 }, (_, i) => {
  const age = ((t - late - i / 60) % 0.5 + 0.5) % 0.5;
  return strength * (age < 0.05 ? age / 0.05 : Math.exp(-(age - 0.05) * 14));
});
const heard = (t, every, feedback) => ({ sent: history(t, 0, 0.9),
  left: history(t, every, 0.9 * feedback), right: history(t, every * 2, 0.9 * feedback * feedback) });

function dial(dials, label, value, text) {
  Object.assign(dials.find(x => x.label === label), { value, value_text: text });
}
const focus = (dials, label) => dials.forEach(d => { d.focused = d.label === label; });

// The tape delay: feedback up, then wow.
function tape(t) {
  const inputs = given('screen-effects', 'tape delay'), { picture, dials } = inputs;
  const feedback = mix(0.3, 0.85, turned(t, 11.6, 13.0)), wow = mix(0.1, 0.8, turned(t, 13.5, 14.6));
  focus(dials, ['TIME', 'FEEDBACK', 'WOW'][answered('x', t)]);
  dial(dials, 'FEEDBACK', feedback, percent(feedback));
  dial(dials, 'WOW', wow, percent(wow));
  Object.assign(picture, { feedback, wow, clock: t, heard: heard(t, picture.every, feedback),
    echoes: [1, 2, 3, 4].map(n => [n * picture.every, 0.9 * feedback ** n]) });
  head(inputs);
  return inputs;
}

// The reverb: a bigger room, then a longer tail.
function reverb(t) {
  const inputs = given('screen-effects', 'reverb'), { picture, dials } = inputs;
  const size = mix(0.25, 0.85, turned(t, 15.3, 16.3)), decay = mix(0.35, 0.85, turned(t, 16.8, 17.7)), length = decay * 4.2;
  focus(dials, answered('x', t, 16) ? 'DECAY' : 'SIZE');
  dial(dials, 'SIZE', size, percent(size));
  dial(dials, 'DECAY', decay, `${length.toFixed(1)}S`);
  Object.assign(picture, { size, length, clock: t, head: `TAIL ${length.toFixed(1)}S  PRE 40MS`, heard: heard(t, 0.04, 0.8) });
  head(inputs);
  return inputs;
}

// The files scroll past the foot of the list; one is loaded into the kick.
function samples(t) {
  const inputs = given('screen-samples', 'listing'), { files, slots } = inputs;
  files.selected = answered('right', t, 18.5);
  if (answered('a', t, 20)) slots.slots[slots.selected][1] = files.files[files.selected];
  head(inputs);
  return inputs;
}

// The snare's fader down, then the closed hat's up.
function mixer(t) {
  const inputs = given('screen-mixer', 'on a level'), { strips } = inputs, second = answered('right', t, 23) > 0;
  const set = (i, level, on) => Object.assign(strips[i], { level, level_text: String(Math.round(level * 100)), focus: on });
  set(1, mix(0.8, 0.3, turned(t, 21.9, 22.9)), second ? null : 'level');
  set(2, mix(0.6, 0.95, turned(t, 23.3, 24.3)), second ? 'level' : null);
  head(inputs, [second ? 'CH' : 'SD', 'LEVEL']);
  return inputs;
}

// A screen the tour only passes on its way, as its first case shows it.
function passing(part) {
  const inputs = given(part);
  head(inputs);
  return inputs;
}

const OWN = { 'screen-pattern': pattern, 'screen-arranger': arranger, 'screen-samples': samples, 'screen-mixer': mixer,
  'screen-effects': t => (answered('r2', t) ? reverb(t) : tape(t)) };

export function inputsFor(part, t) {
  t_now = t;
  return { ...(OWN[part] ? OWN[part](t) : passing(part)), time: t };
}
