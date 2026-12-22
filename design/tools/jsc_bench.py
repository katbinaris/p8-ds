#!/usr/bin/env python3
"""Times the web renderer in jsc, ms per frame of the cloud parts and the granular screen.
Usage: jsc_bench.py [renderer dir, default design/renderers/web] [rounds]"""
import json, pathlib, subprocess, sys, tempfile
sys.dont_write_bytecode = True
import compare

ROOT = compare.ROOT
web = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else compare.WEB
rounds = int(sys.argv[2]) if len(sys.argv) > 2 else 10
site = json.loads((ROOT / "design/site/data/site.json").read_text())
scripts = "".join(compare.plain((web / n).read_text()) for n in ("expr.js", "ops.js", "pen.js", "cells.js", "extra.js", "render.js"))
ids = ["pixel-cloud", "cloud-view", "cloud-hits", "grain-trail", "cloud-readout", "screen-granular"]
code = f"const T={json.dumps(site['tokens'])};\n{scripts}\nconst S={json.dumps({k: site[k] for k in ('cases', 'recipes', 'palettes', 'glyphs', 'keys')})};\n" + """
const D = { palettes: S.palettes, glyphs: S.glyphs };
for (const id of %s) for (const c of S.cases[id]) {
  const run = () => drawCase({ ...c, theme: 'grey' }, S.recipes, D, S.keys, true);
  run();
  const t = Date.now();
  for (let i = 0; i < %d; i++) run();
  print(id.padEnd(16), c.name.padEnd(32), ((Date.now() - t) / %d).toFixed(1), 'ms');
}
""" % (json.dumps(ids), rounds, rounds)
with tempfile.NamedTemporaryFile("w", suffix=".js", delete=False) as f:
    f.write(code)
print(subprocess.run([compare.JSC, f.name], check=True, capture_output=True, text=True).stdout)
