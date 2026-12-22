// One part taken apart: contract, recipe and a live result.
import CONTRACT from '../../contracts/molecule/knob.json?raw';
import RECIPE from '../../recipes/knob.json?raw';
import { div, el, partLink, ui } from './base.js';
import { codeBlock, pretty } from './code.js';
import { slider } from './controls.js';
import { SITE } from './data.js';
import { drawCrop, show } from './draw.js';

const STATES = ['rest', 'focused', 'dimmed', 'bipolar low', 'full'];
const given = name => SITE.cases.knob.find(c => c.name === name);
// Each state's inputs in one rectangle and under one label, so that only the state differs.
const caseOf = name => ({ ...given('rest'), name, inputs: { ...given(name).inputs, label: 'CUTOFF' } });
const knob = { value: 38, focused: true, dimmed: false, bipolar: false };

// One crop for every drawing, so that the knob is the same size and place in each: what any of
// the states marks, with its middle kept in the middle.
function crop() {
  const boxes = STATES.map(name => drawCrop(caseOf(name)).box);
  const { w } = caseOf('rest');
  const half = Math.max(...boxes.map(([x, , bw]) => Math.max(w / 2 - x, x + bw - w / 2))) + 2;
  const top = Math.min(...boxes.map(b => b[1])), bottom = Math.max(...boxes.map(b => b[1] + b[3]));
  return [Math.floor(w / 2 - half), top, Math.ceil(half * 2), bottom - top];
}

// `zoom` is the largest whole step wanted; a narrow page takes a smaller one.
function picture(of, zoom) {
  const canvas = el('canvas', { class: 'part', role: 'img', 'aria-label': 'knob' });
  const fill = () => { const c = of(); show(canvas, c, drawCrop(c), crop(), zoom); };
  ui.painters.push(fill);
  fill();
  return { canvas, fill };
}

// The four knobs under the pattern screen, with the inputs the home page's scene gives them. The
// controls drive the first one.
const ROW = SITE.scene.items.filter(item => item.part === 'knob');

function live() {
  const base = caseOf('rest');
  const inputsOf = (item, i) => (i ? item.inputs
    : { ...item.inputs, ...knob, value: knob.value / 100, value_text: `${knob.value}%` });
  const knobs = ROW.map((item, i) => picture(() => ({ ...base, inputs: { ...base.inputs, ...inputsOf(item, i) } }),
    window.innerWidth < 600 ? 1 : 2));
  const given = el('code', { class: 'given' });
  const update = () => {
    knobs[0].fill();
    given.textContent = `value ${(knob.value / 100).toFixed(2)} · focused ${knob.focused} · dimmed ${knob.dimmed} · bipolar ${knob.bipolar}`;
  };
  update();
  const check = name => el('label', {}, el('input', { type: 'checkbox', checked: knob[name], onchange: e => { knob[name] = e.target.checked; update(); } }), name);
  return div('result', div('stage-frame', div('knob-row', knobs.map(k => k.canvas))), div('result-bar',
    div('tools', el('label', { class: 'value' }, 'value', slider(0, 100, 1, knob.value, v => { knob.value = Number(v); update(); }, { 'aria-label': 'value' })),
      check('focused'), check('dimmed'), check('bipolar')), given));
}

export function contract() {
  return el('section', { class: 'library-section doc contract' },
    div('catalogue-heading', div('', el('p', { class: 'eyebrow' }, 'ONE PART'), el('h2', {}, 'One spec. Two renderers. Not a pixel apart.'))),
    el('p', {}, 'Meet ', partLink('knob'), '. Here is everything it is made of.'),
    div('two', div('', el('h4', {}, 'Contract: inputs, states, sizes, colour roles'), codeBlock('knob contract', pretty(JSON.parse(CONTRACT)), 'json')),
      div('', el('h4', {}, 'Recipe: how it is drawn'), codeBlock('knob recipe', pretty(JSON.parse(RECIPE)), 'json'))),
    el('h4', {}, 'Live: turn it'), live(),
    div('intro-actions', el('a', { class: 'intro-link', href: '#/', onclick: e => {
      e.preventDefault();
      document.querySelector('.home .library-section:has(.level-section)').scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
    } }, 'Explore more parts')));
}
