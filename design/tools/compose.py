#!/usr/bin/env python3
"""Compose, do not redraw. A part above atom level is assembled from other parts:
its code calls no drawing primitive. Also the list of parts that are not built yet
(design/not-built.json): they have no code, and the list may only shrink."""
import json, pathlib, re, subprocess

DESIGN = pathlib.Path(__file__).resolve().parent.parent
ROOT = DESIGN.parent
LIST = "design/not-built.json"
# Operations and atoms are what draws; pictures are procedural drawings kept whole.
EXEMPT = {"operation", "atom", "picture"}
# Operations a composed part may name: they redirect or cache drawing and put down no shape.
PASSIVE = {"clip-shift", "sprite-cache"}
SCANNED = ("crates/deck-ui/src/widgets/*.rs",)

SCREEN = re.compile(
    r"\b(fill_rect|fill_rect_dithered|draw_rect|draw_line|draw_circle|fill_annulus|thick_line|draw_text"
    r"|draw_text_tall|draw_text_scaled|fill_soft_rect|draw_soft_rect)\b"
    r"|(?<![.\w])(rounded|disc|paint)\s*\(|\.(fill|set_pixel)\s*\(")
# A plain rectangle that only separates or grounds content: nothing another screen would want.
LAYOUT = re.compile(r"//\s*layout:\s*\S")
LAYOUT_OPS = {"fill_rect", "fill"}

def clean(text):
    """Code without tests, comments, strings and `use` lines, keeping every line number."""
    text = text.split("#[cfg(test)]\nmod ")[0]
    text = re.sub(r'"(?:\\.|[^"\\])*"', '""', text)
    text = re.sub(r"//.*", "", text)
    return re.sub(r"(?m)^[ \t]*(?:pub(?:\([\w ]+\))? )?use [^;]*;", lambda m: "\n" * m[0].count("\n"), text)

def block_end(code, at):
    depth = 1
    while depth and at < len(code):
        depth += {"{": 1, "}": -1}.get(code[at], 0)
        at += 1
    return at

def functions(code):
    """(name, type it is a method of or None, start, end) of every function."""
    impls = []
    for m in re.finditer(r"(?m)^[ \t]*impl\b([^{;]*)\{", code):
        head = m[1]
        while (shorter := re.sub(r"<[^<>]*>", "", head)) != head:
            head = shorter
        impls.append((re.findall(r"\w+", head)[-1], m.end(), block_end(code, m.end())))
    found = []
    for m in re.finditer(r"\bfn\s+(\w+)(?:[^\[{;]|\[[^\]]*\])*\{", code):
        owner = next((o for o, a, b in impls if a <= m.start() < b), None)
        found.append((m[1], owner, m.start(), block_end(code, m.end())))
    return found

def calls(code, fn, fns, other_parts):
    body = code[fn[2]:fn[3]]
    names = set(re.findall(r"(?:\bself\.|\bSelf::|(?<![.\w:]))(\w+)\s*\(", body)) - {fn[0]} - other_parts
    return [f for f in fns if f[0] in names and f[1] in (None, fn[1])]

def body_of(code, symbol, fns, other_parts):
    """The functions that draw one part of a file that holds several."""
    todo = [f for f in fns if f[1] == symbol or (f[1] is None and f[0] == symbol)]
    seen = set()
    while todo:
        fn = todo.pop()
        if fn not in seen:
            seen.add(fn)
            todo += calls(code, fn, fns, other_parts)
    return seen

def hits(text, code):
    """(line, primitive, is a marked layout fill) for every primitive call in a file."""
    lines = text.split("\n")
    for m in SCREEN.finditer(code):
        line = code.count("\n", 0, m.start())
        op = next(g for g in m.groups() if g)
        if re.search(r"\bfn\s+$", code[:m.start()]):
            continue
        yield m.start(), line, op, op in LAYOUT_OPS and bool(LAYOUT.search(lines[line]))

def drawing(parts):
    """For each part above atom level: its primitive calls and whether it has layout fills.
    Also the lines that draw but belong to no part."""
    files = {}
    for ident, part in parts.items():
        if "source" not in part:
            continue
        path, symbol = part["source"].split("#")
        files.setdefault(path, []).append((ident, symbol))
    paths = sorted({p.relative_to(ROOT).as_posix() for g in SCANNED for p in ROOT.glob(g)
                    if not p.stem.endswith("_tests")} | set(files))
    found, orphans = {}, []
    for path in paths:
        text = (ROOT / path).read_text()
        code = clean(text)
        all_hits = list(hits(text, code))
        mine = files.get(path, [])
        fns = functions(code)
        symbols = {s for _, s in mine}
        claimed = set()
        for ident, symbol in mine:
            if len(mine) == 1:
                own = all_hits
            else:
                spans = body_of(code, symbol, fns, symbols - {symbol})
                own = [h for h in all_hits if any(f[2] <= h[0] < f[3] for f in spans)]
            claimed.update(h[0] for h in own)
            if parts[ident]["level"] not in EXEMPT:
                found[ident] = ([f"{path}:{h[1] + 1} {h[2]}" for h in own if not h[3]], any(h[3] for h in own))
        orphans += [f"{path}:{h[1] + 1} {h[2]}" for h in all_hits if h[0] not in claimed and not h[3]]
    return found, orphans

def ceiling():
    """The ids every committed version of the list holds: nothing else may be on it."""
    def git(*args):
        return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    try:
        allowed = None
        for commit in git("log", "--format=%H", "--diff-filter=AM", "--", LIST).split():
            ids = set(json.loads(git("show", f"{commit}:{LIST}"))["parts"])
            allowed = ids if allowed is None else allowed & ids
        return allowed
    except (OSError, subprocess.CalledProcessError):
        return None

def check(parts, contracts):
    listed = json.loads((ROOT / LIST).read_text())["parts"]
    found, orphans = drawing(parts)
    errors = [f"{o}: draws outside every part" for o in orphans]
    if listed != sorted(set(listed)):
        errors.append(f"{LIST}: keep it sorted, each id once")
    if (allowed := ceiling()) is not None:
        errors += [f"{LIST}: {i} was added; the list may only shrink" for i in sorted(set(listed) - allowed)]
    errors += [f"{LIST}: {i} is not a part" for i in listed if i not in parts]
    for ident, (calls_, layout) in found.items():
        named = {c for c in contracts.get(ident, {}).get("composes", []) if parts.get(c, {}).get("level") == "operation"}
        wrong = named - PASSIVE - ({"rect"} if layout else set())
        if calls_:
            errors.append(f"{ident}: draws itself ({', '.join(calls_[:3])}{', ...' if len(calls_) > 3 else ''}); "
                          "compose parts")
        elif wrong:
            errors.append(f"{ident}: its contract composes the operations {sorted(wrong)}; compose parts")
    return errors
