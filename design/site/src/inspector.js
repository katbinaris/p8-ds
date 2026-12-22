// The right-hand column of a drawn part: inputs, tokens, about and relations.
import { div, el, fold, partById, partLink, repaint, ui, view, watching } from './base.js';
import { setPlaying } from './canvas.js';
import { slider, stepper } from './controls.js';
import { SITE, T } from './data.js';
import { drawIt, forgetDrawings } from './draw.js';
import { editor, plain, single } from './editor.js';
import { render } from './shell.js';

function control(name, spec, value, set) {
  const type = spec.type || typeof value;
  let node, extra = null;
  if (type === 'boolean') node = el('input', { type: 'checkbox', checked: !!value, onchange: e => set(e.target.checked) });
  else if (type === 'number' && spec.range) {
    extra = el('code', {}, String(value));
    node = slider(spec.range[0], spec.range[1], 0.01, value, v => { extra.textContent = v; set(Number(v)); });
  } else if (type === 'integer' || type === 'number')
    node = stepper(name, value, set);
  else if (type === 'string') node = el('input', { type: 'text', value: String(value ?? ''), oninput: e => set(e.target.value) });
  else if (type === 'enum') {
    node = el('select', { onchange: e => set(e.target.value) }, (spec.values || []).map(v => el('option', {}, v)));
    node.value = value;
  } else return plain(value) ? single(name, value, set, spec.note) : editor(name, value, set, spec.note);
  return el('div', { class: 'row', title: spec.note || '' }, el('span', {}, name), node, extra);
}

function inputsPanel() {
  const contract = SITE.contracts[view.id];
  // An operation's controls are its sample inputs: a callback or an input with no sample has none.
  const own = partById[view.id].level === 'operation' ? [] : Object.keys(contract?.inputs || {});
  const names = [...new Set([...own, ...SITE.cases[view.id].flatMap(c => Object.keys(c.inputs))])]
    .filter(n => n !== 'rect' || !contract);
  return names.map(name => control(name, contract?.inputs[name] || {}, view.inputs[name] ?? null, v => {
    view.inputs[name] = v;
    // A moving input would overwrite what was just set.
    if (view.animate.names.includes(name)) setPlaying(false);
    repaint();
  }));
}

// One slider for each token that the drawings on this page read.
// Which tokens a page reads does not change, so it is found once: `key` names the page.
const usedBy = new Map();
export function tokensPanel(draw, key) {
  if (!usedBy.has(key)) { ui.used = new Set(); watching(draw); usedBy.set(key, ui.used); }
  ui.used = usedBy.get(key);
  const derived = { tall_h: 'tall_row' }, fixed = ['glyph_w', 'glyph_h', 'screen_w', 'screen_h'];
  const names = [...new Set([...ui.used].map(n => derived[n] || n))]
    .filter(n => n in SITE.tokens && !fixed.includes(n)).sort();
  const range = name => {
    const usual = SITE.tokens[name];
    if (name === 'radius') return [0, 14];
    if (name.endsWith('_radius')) return [0, 16];
    if (name.endsWith('_s') || name.endsWith('_per_s')) return null;
    if (name.includes('advance')) return [usual - 1, usual + 4];
    if (name.endsWith('_w') && usual > 8 || name.endsWith('_h')) return [Math.round(usual / 2), usual * 2];
    if (name === 'tall_row') return [1, 4];
    return [0, usual * 2 + 4];
  };
  const panel = div('tokens');
  for (const name of names) {
    const limits = range(name);
    if (!limits) continue;
    const value = el('code', {}, String(T[name]));
    const row = div(T[name] === SITE.tokens[name] ? 'row' : 'row changed', el('span', { title: name }, name),
      slider(limits[0], limits[1], 1, T[name], v => {
        T[name] = Number(v);
        forgetDrawings();
        T.tall_h = T.glyph_h * T.tall_row;
        value.textContent = v;
        row.classList.toggle('changed', T[name] !== SITE.tokens[name]);
        repaint();
      }, { 'aria-label': name }), value);
    panel.append(row);
  }
  panel.append(
    el('button', { class: 'reset', onclick: () => { Object.assign(T, SITE.tokens); forgetDrawings(); render(); } }, 'Reset all tokens'),
    el('p', { class: 'small dim' }, 'At the default values the drawings are what compare.py proves against the app; other values are not ' +
      'checked, except by design/tools/follow.py, which tries one other set. Changes are not saved. To change the app, edit design/tokens/.'),
    el('details', { class: 'small dim' }, el('summary', {}, 'What does not follow the tokens'),
      el('ul', {}, SITE.limits.map(text => el('li', {}, text.replaceAll('`', ''))))));
  return panel;
}

export function relations(id) {
  const links = ids => (ids.length ? div('links', ids.map(partLink)) : div('dim', 'nothing'));
  return [el('h4', {}, 'Built from'), links(partById[id].composes),
    el('h4', {}, 'Used by'), links(SITE.parts.filter(p => p.composes.includes(id)).map(p => p.id))];
}

export function inspector() {
  const contract = SITE.contracts[view.id];
  return el('aside', { class: 'inspector', 'data-scroll': 'inspector' },
    fold('Inputs', inputsPanel()),
    fold('Tokens', tokensPanel(() => SITE.cases[view.id].forEach(c => drawIt(c, false)), view.id)),
    fold('About', contract ? [el('p', {}, contract.summary), el('h4', {}, 'Use when'), el('p', {}, contract.use_when),
      contract.web ? [el('h4', {}, 'In the web renderer'), el('p', {}, contract.web)] : null]
      : el('p', {}, partById[view.id].what)),
    fold('Relations', relations(view.id)));
}
