#!/usr/bin/env python3
"""Writes the R36S outline and the R36S Plus one (square screen, approximate) in both colourways
of both styles. Edit src/*.svg or a ramp below, then run this. `ink` is flat grey cel shading
(grey is the original); `hatch` is manual-style hatching (cream is the original). The preview,
640x480 or 720x720, goes into the rect with id="screen"."""
import pathlib, re

HERE = pathlib.Path(__file__).resolve().parent
# Role: (grey, cream), in the order the source of `ink` uses them.
INK = {
    "#17181a": "#3b2f24", "#2b2d30": "#46392d", "#6f7276": "#7c6c5a", "#77797e": "#85745f",
    "#8b8e93": "#9a8972", "#cfd0d3": "#cfbf9d", "#e4e5e7": "#ddceac", "#e9eaec": "#e2d4b3",
    "#f0f0f1": "#e9ddc1", "#f6f6f7": "#f3e9d2", "#fbfbfa": "#efe4ca", "#ffffff": "#f9f3e4",
}
# Role: (cream, grey), as the source of `hatch` uses them.
HATCH = {"#3b2f24": "#2b2d30", "#efe4ca": "#eeeff0", "#e6d9ba": "#dfe0e3"}

def recolour(text, ramp, colourway):
    """The ramp maps every colour but the glass, which takes its colourway's value."""
    head, tail = GLASS_RULE.split(text, maxsplit=1)
    paint = lambda part: re.sub(r"#[0-9a-f]{6}", lambda m: ramp[m[0]], part)
    return paint(head) + glass_rule(colourway) + paint(tail)

# The 4" 720x720 R36S Plus: the same outline with the screen as high as it is wide (448 units) and
# the upper half longer by the difference. Controls keep their shape and only move down.
GROW, SPLIT = 448 - 336, 403  # SPLIT is the lower edge of the glass: what is below it moves.

def down(y):
    return f"{float(y) + GROW:g}" if float(y) >= SPLIT else y

def path(d):
    """Moves the end points of an absolute path; only M, L, H, V, A and Z are read."""
    def command(m):
        name, args = m[1], re.findall(r"-?[\d.]+", m[2])
        if name in "ML":
            args[1] = down(args[1])
        elif name == "V":
            args[0] = down(args[0])
        elif name == "A":
            args[6] = down(args[6])
            return f"A{args[0]},{args[1]} {args[2]} {args[3]} {args[4]} {args[5]},{args[6]}"
        return name + ",".join(args)
    assert not re.search(r"[a-yBCQST]", d), f"unread path command: {d}"
    return re.sub(r"([MLHVA])([^MLHVAZ]*)", command, d)

def element(line):
    """One top-level element, which the sources keep on one line."""
    attribute = lambda name, change, text, every=1: re.sub(rf'(\s{name}=")([^"]*)', lambda m: m[1] + change(m[2]), text, count=every)
    if line.startswith("<path "):
        return attribute("d", path, line)
    if line.startswith("<circle "):
        return attribute("cy", down, line, 0)  # two circles share a line: move both
    if line.startswith("<use "):
        return attribute("y", down, line)
    if line.startswith("<g "):  # its children are relative to the translation
        return re.sub(r"(translate\([\d.]+,)([\d.]+)", lambda m: m[1] + down(m[2]), line, count=1)
    if line.startswith("<rect "):
        if float(re.search(r'\sy="([^"]+)"', line)[1]) >= SPLIT:
            return attribute("y", down, line)
        # The glass and the screen are the only rects above the split.
        return attribute("height", lambda h: f"{float(h) + GROW:g}", line)
    assert line == "</svg>", f"unread element: {line}"
    return line

def square(text):
    head, body = text.rsplit("</defs>\n", 1)
    height = int(re.search(r'viewBox="0 0 538 (\d+)"', head)[1])
    head = head.replace(f"538 {height}", f"538 {height + GROW}").replace(f'height="{height}"', f'height="{height + GROW}"')
    head = head.replace("R36S outline", "R36S Plus outline")
    return head + "</defs>\n" + "".join(element(line) + "\n" for line in body.splitlines())

# The screen glass is near black in both colourways; it is not on the ramps, because its grey is also
# the outline's line colour.
GLASS = {"grey": "#17181a", "cream": "#241c15"}
GLASS_RULE = re.compile(r"\.glass\{fill:[^}]*\}")

def glass_rule(colourway):
    return f".glass{{fill:{GLASS[colourway]}}}"

def glass(text, colourway):
    return GLASS_RULE.sub(glass_rule(colourway), text, count=1)

for style, first, second, ramp in (("ink", "grey", "cream", INK), ("hatch", "cream", "grey", HATCH)):
    text = (HERE / f"src/{style}.svg").read_text()
    for name, outline in (("r36s", text), ("r36s-plus", square(text))):
        (HERE / f"{name}-{style}-{first}.svg").write_text(glass(outline, first))
        (HERE / f"{name}-{style}-{second}.svg").write_text(recolour(outline, ramp, second))
