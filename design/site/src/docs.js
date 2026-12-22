// A part's documents, from its contract, recipe and source alone.
import { REPO, div, drawn, el, partById, theme, view } from './base.js';
import { canvasView } from './canvas.js';
import { codeBlock, pretty } from './code.js';
import { SITE } from './data.js';
import { inspector, relations } from './inspector.js';
import { render } from './shell.js';

// What an operation's contract says about it in words: what it does, its edges, its Rust source
// and how the web renderer draws it.
function operationDoc(id, contract) {
  if (!contract.does) return null;
  const [file, symbol] = contract.source.split('#');
  return [el('h2', {}, 'What it does'), el('p', {}, contract.does),
    el('h2', {}, 'Edge behaviour'), el('ul', {}, contract.edges.map(text => el('li', {}, text))),
    el('h2', {}, 'Rust source'), el('p', {}, el('a', { href: `${REPO}/blob/main/${file}` }, file), ' ', el('code', {}, symbol)),
    el('h2', {}, 'In the web renderer'), el('p', {}, contract.web)];
}

function contractDoc(id) {
  const contract = SITE.contracts[id];
  if (!contract) return [el('p', {}, partById[id].what), el('p', { class: 'dim' }, 'No contract.')];
  const inputs = Object.entries(contract.inputs || {});
  const table = el('table', {}, el('tr', {}, ['Input', 'Type', 'Notes'].map(h => el('th', {}, h))), inputs.map(([name, spec]) => {
    const notes = [spec.range && `${spec.range[0]} to ${spec.range[1]}`, spec.of && `of ${spec.of}`,
      spec.values && spec.values.join(', '), spec.optional && 'optional', spec.note].filter(Boolean).join('; ');
    return el('tr', {}, el('td', {}, el('code', {}, name)), el('td', {}, spec.type), el('td', {}, notes));
  }));
  const colours = div('links', (contract.colours || []).map(role => {
    const swatch = el('span', { class: 'swatch' });
    swatch.style.background = `rgb(${SITE.palettes[theme][SITE.roles.indexOf(role)] || [0, 0, 0]})`;
    return el('span', {}, swatch, role);
  }));
  return [el('p', {}, contract.summary), el('p', {}, el('b', {}, 'Use when '), contract.use_when + '.'),
    operationDoc(id, contract),
    el('h2', {}, 'Inputs'), inputs.length ? table : el('p', { class: 'dim' }, 'None.'),
    el('h2', {}, 'Colours'), (contract.colours || []).length ? colours : el('p', { class: 'dim' }, 'None of its own.'),
    drawn(id) ? [el('h2', {}, 'Usage'), usageBlock(id)] : null,
    el('h2', {}, 'Contract'), codeBlock(SITE.contract_files[id], pretty(contract), 'json'),
    el('p', { class: 'small dim' }, 'Sizes in the contract are those at the default token values.')];
}

// The chosen state as an item of a scene: what a renderer is given to draw it.
function usageBlock(id) {
  const c = view.chosen, { rect: r, ...inputs } = c.inputs;
  const rect = r ? [r.x, r.y, r.w, r.h] : [0, 0, c.w, c.h];
  return codeBlock(`usage: ${id}, state "${c.name}"`, pretty({ part: id, rect, inputs }), 'json');
}

const recipeDoc = id => [codeBlock(`design/recipes/${id}.json`, pretty(SITE.recipes[id]), 'json')];

function sourceDoc(id) {
  const [file, symbol] = partById[id].source.split('#'), text = SITE.sources[partById[id].source];
  return [el('p', { class: 'dim' }, partById[id].what),
    el('p', {}, el('a', { href: `${REPO}/blob/main/${file}` }, 'Open the file'), ' ', el('code', {}, symbol || '')),
    text ? codeBlock(file, text, 'rust') : null];
}

export function partView() {
  const id = view.id, part = partById[id], has = drawn(id);
  const built = 'source' in part;
  const names = has ? ['canvas', 'docs', ...(SITE.recipes[id] ? ['recipe'] : []), 'source'] : ['docs', ...(built ? ['source'] : [])];
  const tab = names.includes(view.tab) ? view.tab : names[0];
  const top = div('top', el('h1', {}, id), el('span', { class: 'dim' }, has ? part.level : SITE.draws_nothing[id] ? `${part.level}, draws nothing of its own`
    : `${part.level}, not ${built ? 'drawn' : 'built'} yet`),
    div('tabs', names.map(n => el('button', { class: n === tab ? 'on' : '', onclick: () => { view.tab = n; render(); } },
      n[0].toUpperCase() + n.slice(1)))));
  const page = (...body) => el('div', { class: 'doc', 'data-scroll': 'doc' }, ...body.flat());
  const centre = tab === 'canvas' ? canvasView()
    : tab === 'docs' ? page(has ? [] : el('p', { class: 'dim' }, SITE.draws_nothing[id] ? `Draws nothing of its own. ${SITE.draws_nothing[id]}`
      : SITE.not_drawn[id] ? `Not drawn: ${SITE.not_drawn[id]}`
      : built ? 'Not drawn yet: there is no recipe, so this part is drawn only by its Rust source. Its contract:'
      : 'Not built yet: there is no code and no recipe. Its contract:'),
      contractDoc(id), el('h2', {}, 'Relations'), relations(id))
      : page(tab === 'recipe' ? recipeDoc(id) : sourceDoc(id));
  return el('main', { class: 'work' }, top, tab === 'canvas' ? div('split', centre, inspector()) : centre);
}
