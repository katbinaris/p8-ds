// The editor of an input that is more than one plain value, built from the value's shape: a record
// is a labelled row per field, a list numbered rows, both folding. A fold builds its rows only when
// it is first opened. Edits change the value in place and hand the whole input back, so the page
// is not built again and folds and scrolling stay as they are.
import { div, el, view } from './base.js';
import { stepper } from './controls.js';

// Which folds and raw views are open, by part and path, so that they stay so when a page is rebuilt.
const open = new Set(), raw = new Set();
// The last item taken from a list, to add back to one that was emptied.
const spare = new WeakMap();

const flags = v => Array.isArray(v) && v.length > 1 && v.every(x => typeof x === 'boolean');
// Points, rects and pairs go on one line.
const inline = v => Array.isArray(v) && v.length > 0 && (v.length <= 8 && v.every(x => typeof x === 'number')
  || v.length <= 2 && v.every(x => typeof x === 'string' || typeof x === 'number'));
const folds = v => v !== null && typeof v === 'object' && !inline(v) && !flags(v);

// What a closed fold holds: a name where the value has one, or its size.
function hint(v) {
  if (!Array.isArray(v)) {
    const name = v.label ?? v.name ?? v.title ?? v.text ?? v.kind;
    return typeof name === 'string' && name ? name : `${Object.keys(v).length} fields`;
  }
  return v.length === 1 ? '1 item' : `${v.length} items`;
}

function parsed(node, err, set) {
  let value, ok = true;
  try { value = JSON.parse(node.value); } catch { ok = false; }
  node.classList.toggle('bad', !ok);
  err.hidden = ok;
  if (ok) set(value);
}
const error = () => el('span', { class: 'err', hidden: true }, 'Not valid JSON');

function leaf(label, value, set) {
  if (typeof value === 'boolean') return el('input', { type: 'checkbox', checked: value, 'aria-label': label, onchange: e => set(e.target.checked) });
  if (typeof value === 'number') return stepper(label, value, set, Number.isInteger(value) ? 1 : 0.05);
  if (typeof value === 'string') return el('input', { type: 'text', value, 'aria-label': label, oninput: e => set(e.target.value) });
  // Nothing to take a shape from: typed as JSON.
  const err = error();
  return div('raw-line', el('input', { type: 'text', value: JSON.stringify(value), 'aria-label': label, spellcheck: 'false',
    onchange: e => parsed(e.target, err, set) }), err);
}

function line(label, value, set, cols) {
  const row = (wide, node) => el('div', { class: wide ? 'row wide' : 'row' }, el('span', { title: label }, label), node);
  if (flags(value)) {
    const node = div('bits', value.map((on, i) => el('input', { type: 'checkbox', checked: on, title: `${label}[${i}]`,
      onchange: e => { value[i] = e.target.checked; set(value); } })));
    node.style.gridTemplateColumns = `repeat(${cols || Math.min(16, value.length)}, minmax(0, 1fr))`;
    return row(true, node);
  }
  if (inline(value)) return row(value.length > 2, div('tuple', value.map((item, i) => el('input', {
    type: typeof item === 'number' ? 'number' : 'text', step: 'any', value: String(item), 'aria-label': `${label} ${i}`,
    oninput: e => {
      const text = e.target.value;
      if (typeof item === 'number' && text === '') return;
      value[i] = typeof item === 'number' ? Number(text) : text;
      set(value);
    } }))));
  return row(false, leaf(label, value, set));
}

function fold(key, label, value, set) {
  const body = div('fields');
  let built = false;
  const build = () => { if (!built) { built = true; (Array.isArray(value) ? list : record)(body, key, value, () => set(value)); } };
  const node = el('details', { class: 'group', open: open.has(key), ontoggle: e => {
    open[e.target.open ? 'add' : 'delete'](key);
    if (e.target.open) build();
  } }, el('summary', {}, el('span', {}, label), el('small', {}, hint(value))), body);
  if (open.has(key)) build();
  return node;
}

const field = (key, label, value, set) => (folds(value) ? fold(key, label, value, set) : line(label, value, set));

function record(body, key, value, changed) {
  body.append(...Object.keys(value).map(name => field(`${key}.${name}`, name, value[name], v => { value[name] = v; changed(); })));
}

// Moves the open marks of the rows after `at` up by one, as the rows themselves move.
function forget(set, key, at) {
  const moved = [];
  for (const mark of set) {
    if (!mark.startsWith(`${key}.`)) continue;
    const [index, ...rest] = mark.slice(key.length + 1).split('.');
    if (Number(index) < at) continue;
    set.delete(mark);
    if (Number(index) > at) moved.push([key, Number(index) - 1, ...rest].join('.'));
  }
  moved.forEach(mark => set.add(mark));
}

function list(body, key, value, changed) {
  const draw = () => {
    const rows = value.map((item, i) => div('item', field(`${key}.${i}`, String(i), item, v => { value[i] = v; changed(); }),
      el('button', { class: 'remove', title: `Remove ${i}`, 'aria-label': `Remove ${i}`, onclick: () => {
        spare.set(value, value.splice(i, 1)[0]);
        forget(open, key, i);
        changed();
        draw();
      } }, '×')));
    const last = value.length ? value[value.length - 1] : spare.get(value);
    body.replaceChildren(...rows, el('button', { class: 'add', disabled: last === undefined,
      title: 'Add a copy of the last row', onclick: () => {
        value.push(JSON.parse(JSON.stringify(last)));
        changed();
        draw();
      } }, 'Add'));
  };
  draw();
}

// The whole input: its structured view or, behind the JSON button, its text.
export function editor(name, value, set, note) {
  const key = `${view.id}/${name}`, holder = el('div', { class: 'input', title: note || '' });
  const commit = v => { value = v; set(v); };
  const draw = () => {
    const on = raw.has(key);
    const toggle = el('button', { class: on ? 'json on' : 'json', 'aria-pressed': String(on), 'aria-label': `${name} as JSON`,
      onclick: () => { raw[on ? 'delete' : 'add'](key); draw(); } }, 'JSON');
    if (!on) return holder.replaceChildren(field(key, name, value, commit), toggle);
    const text = JSON.stringify(value, null, 2), err = error();
    holder.replaceChildren(div('row wide', el('span', {}, name), el('textarea', { rows: String(Math.max(3, Math.min(20, text.split('\n').length))),
      value: text, spellcheck: 'false', 'aria-label': `${name} as JSON`, onchange: e => parsed(e.target, err, commit) }), err), toggle);
  };
  draw();
  return holder;
}

// One plain value needs no fold and no JSON button.
export const plain = v => v !== null && typeof v !== 'object';
export const single = (name, value, set, note) => el('div', { class: 'row', title: note || '' }, el('span', {}, name), leaf(name, value, set));
