// The two controls that need more than CSS: a slider that fills up to its thumb, and a number
// with a step either side.
import { el } from './base.js';

export function slider(min, max, step, value, set, attrs = {}) {
  const fill = node => node.style.setProperty('--p', `${((node.value - min) / (max - min || 1)) * 100}%`);
  const node = el('input', { ...attrs, type: 'range', min: String(min), max: String(max), step: String(step), value: String(value),
    oninput: () => { fill(node); set(node.value); } });
  fill(node);
  return node;
}

export function stepper(name, value, set, size = 1) {
  const input = el('input', { type: 'number', value: String(value), 'aria-label': name,
    oninput: () => input.value !== '' && set(Number(input.value)) });
  const step = (by, mark, label) => el('button', { type: 'button', 'aria-label': `${label} ${name}`,
    onclick: () => { input.value = String(+(Number(input.value) + by * size).toFixed(6)); input.oninput(); } }, mark);
  return el('div', { class: 'num' }, step(-1, '−', 'Lower'), input, step(1, '+', 'Raise'));
}
