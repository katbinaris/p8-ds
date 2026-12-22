// Times the web renderer: ms per frame of each cloud part and the whole granular screen.
// Run in node (or jsc with a shim): node design/tools/bench.mjs [rounds]
import { readFileSync } from 'node:fs';
import { drawCase } from '../renderers/web/render.js';
import { T } from '../renderers/web/tokens.js';

const SITE = JSON.parse(readFileSync(new URL('../site/data/site.json', import.meta.url)));
Object.assign(T, SITE.tokens);
const data = { palettes: SITE.palettes, glyphs: SITE.glyphs };
const rounds = Number(process.argv[2]) || 10;
const ids = ['pixel-cloud', 'cloud-view', 'cloud-hits', 'grain-trail', 'cloud-readout', 'screen-granular'];
for (const id of ids) {
  for (const c of SITE.cases[id]) {
    const run = () => drawCase({ ...c, theme: 'grey' in SITE.palettes ? Object.keys(SITE.palettes)[0] : 'grey' }, SITE.recipes, data, SITE.keys, true);
    run();
    const t = performance.now();
    for (let i = 0; i < rounds; i++) run();
    console.log(id.padEnd(16), c.name.padEnd(30), ((performance.now() - t) / rounds).toFixed(2), 'ms');
  }
}
