import { CellSurface, CELL_OPS, presentCells } from './cells.js';
import { generate, translate } from './expr.js';
import { EXTRA_OPS } from './extra.js';
import { BAYER, CLEAR, OPS, Surface } from './ops.js';
import { PEN_OPS } from './pen.js';
import { T } from './tokens.js';

Object.assign(OPS, CELL_OPS, PEN_OPS, EXTRA_OPS);

// Runs a recipe: a list of statements over the drawing operations. See `recipes/README.md`.
//
// A recipe is read once into one JavaScript function (cached per set of recipes): its names
// become local variables, its expressions inline code, a `use` a direct call. So drawing a frame
// walks no statement tree and looks no name up. What a recipe is given by name is passed by
// position: its parameters are the names it reads and never assigns.
const HOST = new Set(['t', 'luma', 'bayer4', 'key_label']);
const compiled = new WeakMap();

// Every name a body assigns: `let`, loop variables, the `slot` of a `use`, and `define`.
function assigned(recipe) {
  const names = new Set(Object.keys(recipe.define || {}));
  const walk = body => {
    for (const node of body) {
      if ('let' in node) Object.keys(node.let).forEach(n => names.add(n));
      if ('for' in node) names.add(node.for);
      if ('use' in node && node.slot) names.add(node.slot);
      if ('sheet' in node) names.add(node.sheet);
      for (const inner of [node.then, node.else, node.do]) if (inner) walk(inner);
    }
  };
  walk(recipe.body);
  return names;
}

// For each recipe, the names that other recipes give it with `use`.
function givenNames(recipes) {
  const given = {};
  const walk = body => {
    for (const node of body) {
      if ('use' in node) for (const key of Object.keys(node.with)) (given[node.use] ||= new Set()).add(key);
      for (const inner of [node.then, node.else, node.do]) if (inner) walk(inner);
    }
  };
  for (const recipe of Object.values(recipes)) walk(recipe.body);
  return given;
}

function build(recipes, id, table, active = []) {
  if (table.has(id)) return table.get(id);
  const recipe = recipes[id];
  if (!recipe) throw new Error(`no recipe ${id}`);
  if (active.includes(id)) throw new Error(`recipe ${id} uses itself`);
  const own = assigned(recipe), reads = new Set(), calls = [], labels = [];
  let unique = 0;
  const next = () => `$${unique++}`;
  const names = source => ({
    read: t => {
      if (own.has(t)) return '$' + t;
      if (HOST.has(t)) return `H.${t}`;
      reads.add(t);
      return '$' + t;
    },
    call: t => `callable(H,${JSON.stringify(t)})`,
  });
  const x = source => translate(source, names(source));
  // A value that may be a list or a number, as source.
  const value = v => (typeof v === 'string' ? x(v) : Array.isArray(v) ? `[${v.map(value).join(',')}]` : JSON.stringify(v));

  const statements = (body, stop) => body.map(node => statement(node, stop)).join('\n');
  // `stop` is the label that a `break_if` leaves.
  function statement(node, stop) {
    if ('let' in node) return Object.entries(node.let).map(([name, v]) => `$${name} = ${value(v)};`).join('\n');
    if ('if' in node) {
      const no = node.else ? ` else {\n${statements(node.else, stop)}\n}` : '';
      return `if (${value(node.if)}) {\n${statements(node.then, stop)}\n}${no}`;
    }
    if ('for' in node) {
      const n = next(), label = '$L' + n, step = 'step' in node ? value(node.step) : '1';
      if ('in' in node)
        return `{ const ${n}l = ${value(node.in)}, ${n}s = ${step};\n${label}: for (let ${n}i = 0; ${n}i < ${n}l.length; ${n}i += ${n}s) {\n$${node.for} = ${n}l[${n}i];\n${statements(node.do, label)}\n} }`;
      return `{ const ${n}s = ${step}, ${n}e = ${value(node.to)};\n${label}: for (let ${n}i = ${value(node.from)}; ${n}i < ${n}e; ${n}i += ${n}s) {\n$${node.for} = ${n}i;\n${statements(node.do, label)}\n} }`;
    }
    if ('put' in node) return `$${node.put}[${value(node.at)}] = ${value(node.to)};`; // changes the list in place
    if ('push' in node) return `$${node.push}.push(${value(node.item)});`; // adds to the end of the list in place
    if ('break_if' in node) return `if (${value(node.break_if)}) break ${stop};`;
    if ('use' in node) {
      const callee = build(recipes, node.use, table, [...active, id]);
      const args = callee.params.map(p => (p in node.with ? value(node.with[p]) : 'undefined'));
      calls.push(callee);
      const call = `K[${calls.length - 1}](X, fb${args.map(a => ', ' + a).join('')})`;
      return node.slot ? `$${node.slot} = ${call};` : call + ';';
    }
    if ('clip' in node) {
      const n = next();
      return `{ const ${n}w = fb.limit(${value(node.clip)});\ntry {\n${statements(node.do, stop)}\n} finally { fb.clip = ${n}w; } }`;
    }
    if ('layer' in node) {
      // Drawn on its own see-through surface, then laid over: edges blend with black.
      const n = next(), label = '$L' + n;
      return `{ const ${n}o = fb, ${n}z = ${value(node.layer.size)}, ${n}p = ${value(node.layer.at)};\n`
        + `fb = new Surface(${n}z[0], ${n}z[1], X.layer, CLEAR);\n${label}: {\n${statements(node.do, label)}\n}\n`
        + `const ${n}l = fb; fb = ${n}o; fb.lay(${n}l, ${n}p[0], ${n}p[1]); }`;
    }
    if ('cells' in node) {
      // On the screen: a cell canvas of its own, copied up when done. Already on one (a part
      // used by another boot picture): drawn straight onto it.
      const n = next();
      return `{ const ${n}o = fb.used ? null : fb;\nif (${n}o) fb = new CellSurface(${n}o.palette, 0);\n${statements(node.do, stop)}\n`
        + `if (${n}o) { presentCells(${n}o, fb, ${value(node.cells)}); fb = ${n}o; } }`;
    }
    if ('sheet' in node) {
      // A see-through cell canvas, kept under a name to be laid with `cell-lay`.
      const n = next(), label = '$L' + n;
      return `{ const ${n}o = fb;\nfb = $${node.sheet} = new CellSurface(${n}o.palette, CLEAR);\n${label}: {\n${statements(node.do, label)}\n}\nfb = ${n}o; }`;
    }
    if (!OPS[node.op]) return `throw new Error(${JSON.stringify('unknown operation ' + node.op)});`;
    const args = Object.entries(node).filter(([name]) => name !== 'op').map(([name, v]) => `${JSON.stringify(name)}: ${value(v)}`);
    return `OPS[${JSON.stringify(node.op)}](fb, {${args.join(', ')}}, X.font);`;
  }

  const define = Object.entries(recipe.define || {}).map(([name, v]) => `$${name} = ${value(v)};`).join('\n');
  const body = statements(recipe.body, '$top');
  const slot = 'slot' in recipe ? value(recipe.slot) : 'null';
  // What it reads and never assigns, and what it assigns but is also given (and so starts with).
  table.given ||= givenNames(recipes);
  const params = [...reads, ...[...own].filter(n => table.given[id]?.has(n))];
  // A name the recipe assigns may be one of the host's: it reads the host's until it is assigned.
  const locals = ['_', ...[...own].filter(n => !params.includes(n))].map(n => '$' + n + (HOST.has(n) ? ` = H.${n}` : ''));
  const code = `const H = X.host;\nlet ${locals.join(', ')};\n${define}\n$top: {\n${body}\n}\nreturn ${slot};`;
  const run = generate(['X', 'fb', ...params.map(p => '$' + p)], code, { OPS, Surface, CellSurface, presentCells, CLEAR, K: calls.map(c => (...a) => c.run(...a)) });
  const out = { params, own, run };
  table.set(id, out);
  return out;
}

export function renderer(recipes, font, keys, screenPalette, layerPalette) {
  const luma = i => { const c = screenPalette[i]; return c[0] * 299 + c[1] * 587 + c[2] * 114; };
  const host = { t: T, luma, bayer4: (x, y) => BAYER[y % 4][x % 4], key_label: name => keys[name] || name };
  const X = { host, font, layer: layerPalette };
  if (!compiled.has(recipes)) compiled.set(recipes, new Map());
  const table = compiled.get(recipes);
  // Returns the content rectangle of a group (`slot`), or null.
  return (id, given, fb) => {
    const r = build(recipes, id, table);
    for (const key of Object.keys(given)) if (r.own.has(key) && !r.params.includes(key)) throw new Error(`${id} assigns ${key}, which is given to it`);
    return r.run(X, fb, ...r.params.map(p => given[p]));
  };
}

// The app's numbers are 32-bit floats from the start; make the inputs so too.
export function narrow(v) {
  if (typeof v === 'number') return Math.fround(v);
  if (Array.isArray(v)) return v.map(narrow);
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, narrow(x)]));
  return v;
}

// Draws one reference case: pixels as the reference writes them, and the slot. With `track`,
// also `mask`: 1 where the recipe wrote, so that a part can be shown without its ground.
export function drawCase(c, recipes, data, keys, track) {
  // A recipe may keep one palette in every theme (`palette`).
  const theme = recipes[c.part].palette || c.theme;
  const fb = new Surface(c.w, c.h, data.palettes[theme], c.ground);
  if (track) fb.track();
  // The app blends a cached layer with the grey palette whatever the theme; match it.
  const layer = data.palettes.grey;
  const inputs = { rect: { x: 0, y: 0, w: c.w, h: c.h }, ...c.inputs };
  const slot = renderer(recipes, data.glyphs, keys, data.palettes[theme], layer)(c.part, narrow(inputs), fb);
  // `pix` holds the palette indices; `pixels` is the same as hex text, made only when asked for.
  const drawn = { pix: fb.pix, slot, ...(track && { mask: fb.mask }) };
  Object.defineProperty(drawn, 'pixels', { enumerable: true, get: () => Array.from(fb.pix, v => v.toString(16)).join('') });
  return drawn;
}
