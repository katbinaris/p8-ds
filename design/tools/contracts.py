#!/usr/bin/env python3
"""Checks contracts/<level>/<id>.json against inventory.json and the Rust code."""
import json, pathlib, re, sys
sys.dont_write_bytecode = True
import compose

DESIGN = pathlib.Path(__file__).resolve().parent.parent
ROOT = DESIGN.parent
LEVELS = ["operation", "atom", "molecule", "organism", "group", "picture", "screen"]
TYPES = {"string", "number", "integer", "boolean", "enum", "list", "record", "colour", "rect", "point", "callback"}
# Arguments that say where to draw: every renderer has its own, so they are not inputs.
PLACE = {"fb", "inner", "rect", "cell", "area", "body", "canvas", "c", "g"}
REQUIRED = ["id", "level", "status", "summary", "use_when", "source", "bounds", "inputs", "colours", "composes"]

def uncomment(text):
    return re.sub(r"//.*", "", text)

def fields(text, name):
    m = re.search(rf"\bstruct\s+{name}\b[^{{;]*\{{([^}}]*)\}}", text, re.S)
    return None if not m else set(re.findall(r"\bpub\s+(\w+)\s*:", m.group(1)))

def params(text, name):
    m = re.search(rf"\bfn\s+{name}\b(?:<[^(]*>)?\(", text)
    if not m:
        return None
    depth, at, parts, last = 1, m.end(), [], m.end()
    while depth:
        ch = text[at]
        depth += ch in "([<" 
        depth -= ch in ")]" or (ch == ">" and text[at - 1] != "-")
        if ch == "," and depth == 1:
            parts.append(text[last:at]); last = at + 1
        at += 1
    parts.append(text[last:at - 1])
    return {p.split(":")[0].strip().removeprefix("mut ") for p in parts if ":" in p}

def variants(text, name):
    m = re.search(rf"\benum\s+{name}\b\s*\{{(.*?)\n\}}", text, re.S)
    return None if not m else {v.lower() for v in re.findall(r"(?m)^\s*([A-Z]\w*)", m.group(1))}

def scrim(c, code):
    """A part that dims what is behind it says over what, how and how much."""
    s = c.get("scrim")
    if not isinstance(s, dict):
        return ["needs a scrim entry"]
    wrong = []
    if s.get("part") != "dim-backdrop" or "dim-backdrop" not in c["composes"]:
        wrong.append("scrim part must be dim-backdrop, and listed in composes")
    if c["inputs"].get(s.get("over"), {}).get("type") != "rect":
        wrong.append("scrim over must name a rect input")
    if s.get("pattern") != "4x4 ordered dither":
        wrong.append("scrim pattern must be 4x4 ordered dither")
    if not s.get("amount") or s["amount"] not in code:
        wrong.append(f"scrim amount {s.get('amount')!r} is not in the code")
    return wrong

def recipes(parts):
    """A recipe draws a part, or says it is a helper of other recipes."""
    wrong = []
    for path in sorted((DESIGN / "recipes").glob("*.json")):
        r = json.loads(path.read_text())
        if r.get("id") != path.stem:
            wrong.append(f"recipe {path.name}: id does not match the file name")
        if r.get("helper") and path.stem in parts:
            wrong.append(f"recipe {path.stem}: a part cannot be marked helper")
        if not r.get("helper") and path.stem not in parts:
            wrong.append(f"recipe {path.stem}: not a part; mark it helper")
    return wrong

def check():
    inventory = json.loads((DESIGN / "inventory.json").read_text())
    parts = {c["id"]: c for c in inventory["components"]}
    roles = inventory["tokens"]["colour"]["names"]
    errors, contracts = recipes(parts), {}
    for path in sorted((DESIGN / "contracts").glob("*/*.json")):
        c = json.loads(path.read_text())
        if path.stem != c.get("id") or path.parent.name != c.get("level"):
            errors.append(f"{path.name}: file name or folder does not match id and level")
        contracts[c["id"]] = c
    errors += [f"no contract: {i}" for i in parts if i not in contracts]
    errors += [f"contract without a part: {i}" for i in contracts if i not in parts]
    used = {}
    for ident, c in contracts.items():
        say = lambda text: errors.append(f"{ident}: {text}")
        built = "source" in parts.get(ident, c)
        missing = [k for k in REQUIRED if k not in c and (built or k != "source")]
        if missing:
            say(f"missing {', '.join(missing)}"); continue
        if ident not in parts:
            continue
        if (c["level"], c.get("source")) != (parts[ident]["level"], parts[ident].get("source")):
            say("level or source differs from the inventory")
        for name, spec in list(c["inputs"].items()) + [(f, s) for r in c.get("records", {}).values() for f, s in r["fields"].items()]:
            if spec.get("type") not in TYPES:
                say(f"input {name} has unknown type {spec.get('type')}")
        for colour in c["colours"]:
            if colour not in roles:
                say(f"unknown colour role {colour}")
        for child in c["composes"] + [h for r in c.get("regions", []) for h in r["holds"]]:
            if child not in parts:
                say(f"composes unknown part {child}")
            elif child in c["composes"] and c["level"] not in ("picture", "screen") and parts[child]["level"] not in ("group", "picture") \
                    and LEVELS.index(parts[child]["level"]) > LEVELS.index(c["level"]):
                say(f"composes {child}, which is a higher level")
        if not built:
            if c["status"] == "checked":
                say("is not built, so it cannot be checked")
            continue
        path, symbol = c["source"].split("#")
        text = uncomment((ROOT / path).read_text())
        if ident == "modal" or "dim-backdrop" in c["composes"]:
            for wrong in scrim(c, text):
                say(wrong)
        for colour in c["colours"]:
            used.setdefault(path, set()).add(roles.index(colour) if colour in roles else -1)
        if c["status"] != "checked":
            continue
        want = {s.get("rust", n) for n, s in c["inputs"].items()}
        if (have := fields(text, c.get("call", symbol))) is not None and "call" not in c:
            have -= PLACE
        elif (have := variants(text, symbol)) is not None and "call" not in c:
            want = set(c["inputs"]["kind"]["values"])
        else:
            have = params(text, c.get("call", symbol))
            have = None if have is None else have - PLACE
        if have != want:
            say(f"inputs {sorted(want)} differ from the code's {sorted(have or [])}")
        for name, record in c.get("records", {}).items():
            have = fields(uncomment((ROOT / record["source"]).read_text()), name)
            want = {s.get("rust", n) for n, s in record["fields"].items()}
            if have != want:
                say(f"record {name}: {sorted(want)} differ from the code's {sorted(have or [])}")
    # Bare colour numbers in a widget file must all be declared by a contract for that file.
    for path, declared in used.items():
        if "/widgets/" not in path or any(c["status"] == "internal" and c.get("source", "").startswith(path) for c in contracts.values()):
            continue
        code = uncomment((ROOT / path).read_text()).split("#[cfg(test)]\nmod ")[0]
        bare = {int(n) for n in re.findall(r"(?:PaletteIndex::new|\bink)\((\d+)\)", code)}
        if bare - declared:
            errors.append(f"{path}: colours {sorted(roles[n] for n in bare - declared)} are in no contract")
    return errors + compose.check(parts, contracts)

if __name__ == "__main__":
    import sys
    found = check()
    print("\n".join(found) if found else "ok: contracts match")
    sys.exit(1 if found else 0)
