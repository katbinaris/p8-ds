#!/usr/bin/env python3
"""Draws the parts that have a recipe with the web renderer and compares every pixel with the
Rust widgets. Writes target/design/compare.html to look at them side by side.
Needs `jsc` (on the PATH, or the one macOS ships); without it, says so and does nothing.
Usage: compare.py          compare only; fails if the guarded font and palettes are stale
       compare.py --write  first refresh design/tokens/render-data.json from the code"""
import json, os, pathlib, re, shutil, subprocess, sys
sys.dont_write_bytecode = True
import tokens

ROOT = pathlib.Path(__file__).resolve().parents[2]
WEB = ROOT / "design/renderers/web"
FRAMEWORK = "/System/Library/Frameworks/JavaScriptCore.framework/Versions"
JSC = shutil.which("jsc") or next((p for v in ("Current", "A")
                                   if os.path.exists(p := f"{FRAMEWORK}/{v}/Helpers/jsc")), None)

def plain(module):
    """A renderer module as a plain script: no imports, no `export`."""
    return re.sub(r"(?m)^import .*\n|^export ", "", module)

def run(workspace=ROOT, write=False, env={}):
    """Compares the widgets built in `workspace`, under its tokens, with the recipes here.
    Returns what differs."""
    out = workspace / "target/design"
    env = {**{k: v for k, v in os.environ.items() if k != "DESIGN_WRITE"}, **env}
    if write:
        env["DESIGN_WRITE"] = "1"
    subprocess.run(["cargo", "test", "-q", "-p", "deck-ui", "--test", "design_ref", "--", "--include-ignored"],
                   cwd=workspace, env=env, check=True, stdout=subprocess.DEVNULL)
    reference = json.loads((out / "reference.json").read_text())
    data = json.loads((workspace / "design/tokens/render-data.json").read_text())
    values = tokens.load(workspace / "design/tokens")
    recipes = {p.stem: json.loads(p.read_text()) for p in sorted((ROOT / "design/recipes").glob("*.json"))}

    # compare.html opens from disk, where modules do not load: join them into one script.
    scripts = [plain((WEB / name).read_text()) for name in ("expr.js", "ops.js", "pen.js", "cells.js", "extra.js", "render.js")]
    bundle = f"const T={json.dumps(values)};\n" + "".join(scripts) + f"const REF={json.dumps(reference)}, DATA={json.dumps(data)}, RECIPES={json.dumps(recipes)};\n"
    runner = bundle + """
print(JSON.stringify(REF.cases.map(c => {
  // Only what is compared: `pix` itself would print as an object, a number a pixel.
  try { const d = drawCase(c, RECIPES, DATA, REF.keys); return { pixels: d.pixels, slot: d.slot }; } catch (e) { return { error: e.message }; }
})));
"""
    (out / "run.js").write_text(runner)
    drawn = json.loads(subprocess.run([JSC, str(out / "run.js")], check=True, capture_output=True, text=True).stdout)

    failed, tally = [], {}
    for case, ours in zip(reference["cases"], drawn):
        wrong = -1 if "error" in ours else sum(a != b for a, b in zip(ours["pixels"], case["pixels"]))
        slot = wrong >= 0 and ours["slot"] != case["slot"]
        good, total = tally.get(case["part"], (0, 0))
        tally[case["part"]] = (good + (wrong == 0 and not slot), total + 1)
        if wrong or slot:
            what = "error: " + ours["error"] if wrong < 0 else f"{wrong} pixels differ"
            if slot:
                what += f", slot {ours['slot']} should be {case['slot']}"
            failed.append(f"{case['part']} '{case['name']}' {case['theme']}: {what}")

    page = """<!doctype html><meta charset="utf-8"><title>Recipes against the app</title>
<style>body{background:#777;font:13px system-ui;padding:16px}canvas{image-rendering:pixelated;display:block}
.case{display:inline-block;margin:0 18px 18px 0;vertical-align:top}.row{display:flex;gap:8px;flex-wrap:wrap}</style>
<h2>Left: the Rust widget. Middle: the recipe in the web renderer. Right: differing pixels in pink.</h2><div id="all"></div>
<script>""" + bundle + """
function canvas(c, colour) {
  const el = document.createElement('canvas'); el.width = c.w; el.height = c.h;
  const zoom = c.w > 300 ? 1 : 2; el.style.width = c.w * zoom + 'px';
  const g = el.getContext('2d'), image = g.createImageData(c.w, c.h);
  for (let i = 0; i < c.w * c.h; i++) image.data.set([...colour(i), 255], 4 * i);
  g.putImageData(image, 0, 0); return el;
}
for (const c of REF.cases) {
  let ours = '0'.repeat(c.w * c.h);
  try { ours = drawCase(c, RECIPES, DATA, REF.keys).pixels; } catch (e) { console.log(c.part, e.message); }
  const palette = DATA.palettes[c.theme];
  const wrong = [...ours].filter((p, i) => p !== c.pixels[i]).length;
  const box = document.createElement('div'); box.className = 'case';
  box.innerHTML = `<div>${c.part}: ${c.name} (${c.theme}) ${wrong ? wrong + ' differ' : 'identical'}</div><div class="row"></div>`;
  box.lastChild.append(canvas(c, i => palette[parseInt(c.pixels[i], 16)]), canvas(c, i => palette[parseInt(ours[i], 16)]),
    canvas(c, i => (ours[i] === c.pixels[i] ? palette[parseInt(ours[i], 16)].map(v => v >> 2) : [255, 0, 200])));
  document.getElementById('all').append(box);
}
</script>"""
    (out / "compare.html").write_text(page)
    for part, (good, total) in tally.items():
        print(f"{part}: {good}/{total} cases identical")
    drawn_parts = {name for name, r in recipes.items() if not r.get("helper")}
    failed += [f"{name}: a recipe without a reference case" for name in sorted(drawn_parts - set(tally))]
    print("\n".join(failed[:20]))
    good = sum(g for g, _ in tally.values())
    print(f"recipes: {good}/{len(drawn)} cases identical, {len(tally)} parts")
    return failed

if __name__ == "__main__":
    if not JSC:
        print("recipes: SKIPPED, no jsc on this machine")
        sys.exit(0)
    sys.exit(1 if run(write="--write" in sys.argv) else 0)
