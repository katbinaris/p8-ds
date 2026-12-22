#!/usr/bin/env python3
"""Exports the data of the documentation site (design/site/, a Vite app) as committed JSON, so
that building the site needs no Rust: parts, contracts, recipes, tokens, device outlines and
sources, with the reference cases that compare.py checks as the states of a part. Also writes
the site's icon. The inputs only this export reads are in site/.
Usage: site.py          write the files
       site.py --check  fail if they are stale"""
import json, pathlib, subprocess, sys
sys.dont_write_bytecode = True
import tokens
sys.path.append(str(pathlib.Path(__file__).parent / "site"))
import mark, source

ROOT = tokens.ROOT
DESIGN = ROOT / "design"
SOURCE = DESIGN / "tools/site"
OUT = DESIGN / "site/data/site.json"
ICON = DESIGN / "site/public/favicon.svg"

def reference():
    subprocess.run(["cargo", "test", "-q", "-p", "deck-ui", "--test", "design_ref", "--",
                    "--include-ignored"], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
    return json.loads((ROOT / "target/design/reference.json").read_text())

def limits():
    """The list of what tokens do not reach, as design/README.md words it."""
    text = (DESIGN / "README.md").read_text()
    block = text.split("Does not follow the tokens:\n", 1)[1].split("\n## ", 1)[0]
    items = []
    for line in block.strip().splitlines():
        if line.startswith("- "):
            items.append(line[2:])
        elif items:
            items[-1] += " " + line.strip()
    if not items:
        sys.exit("site.py: no token limits found in design/README.md")
    return items

def data():
    inventory = json.loads((DESIGN / "inventory.json").read_text())
    contracts = {p.stem: json.loads(p.read_text()) for p in sorted((DESIGN / "contracts").glob("*/*.json"))}
    recipes = {p.stem: json.loads(p.read_text()) for p in sorted((DESIGN / "recipes").glob("*.json"))}
    scene = json.loads((SOURCE / "scene.json").read_text())
    ref = reference()
    cases = {}
    for c in ref["cases"]:
        # Both themes have the same inputs; the page picks the palette.
        if c["theme"] == "grey":
            cases.setdefault(c["part"], []).append(
                {k: c[k] for k in ("part", "name", "w", "h", "ground", "inputs")})
    ids = {c["id"] for c in inventory["components"]}
    missing = sorted(p for p in cases if p not in contracts or p not in recipes or p not in ids)
    if missing:
        sys.exit(f"site.py: a reference case without contract, recipe or inventory entry: {missing}")
    parts = [{**{k: c[k] for k in ("id", "level", "what", "source") if k in c},
              "composes": contracts.get(c["id"], {}).get("composes", [])} for c in inventory["components"]]
    texts = {}
    for part in (p for p in parts if "source" in p):
        file, _, symbol = part["source"].partition("#")
        texts.setdefault(part["source"], source.item((ROOT / file).read_text(), symbol))
    operations = json.loads((SOURCE / "operations.json").read_text())
    listed = sorted([*operations["drawn"], *operations["not_drawn"], *operations["draws_nothing"]])
    if listed != sorted(p["id"] for p in parts if p["level"] == "operation"):
        sys.exit("site.py: site/operations.json must list every operation of the inventory once")
    for name, op in operations["drawn"].items():
        cases[name] = [{"part": name, "w": op["w"], "h": op["h"], "ground": 0, **s} for s in op["states"]]
    render = json.loads((DESIGN / "tokens/render-data.json").read_text())
    return {
        "parts": parts,
        "sources": texts,
        "contract_files": {p.stem: str(p.relative_to(ROOT)) for p in sorted((DESIGN / "contracts").glob("*/*.json"))},
        "mark": mark.svg(),
        # The cases compare.py checks; the start page states the count.
        "reference_cases": len(ref["cases"]),
        "contracts": contracts,
        "cases": cases,
        "recipes": recipes,
        "not_drawn": operations["not_drawn"],
        "draws_nothing": operations["draws_nothing"],
        "roles": inventory["tokens"]["colour"]["names"],
        "tokens": tokens.load(),
        "glyphs": render["glyphs"],
        "palettes": render["palettes"],
        "keys": ref["keyboard"],
        "limits": limits(),
        "scene": scene,
        "devices": {p.stem.removeprefix("r36s-"): p.read_text()
                    for p in sorted((DESIGN / "device").glob("r36s-*.svg"))},
    }

def files():
    # Indented so that a change to one part shows as a small diff.
    return {OUT: json.dumps(data(), indent=1) + "\n", ICON: mark.svg() + "\n"}

if __name__ == "__main__":
    for path, text in files().items():
        name = path.relative_to(ROOT)
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != text:
                sys.exit(f"{name} is stale: run python3 design/tools/site.py")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
            print(f"wrote {name} ({len(text) // 1024} KB)")
    if "--check" in sys.argv:
        print("ok: site data")
