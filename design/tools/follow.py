#!/usr/bin/env python3
"""Checks that widgets and recipes follow the tokens: copies the two library crates to
target/, generates them with other values and compares again. Tracked files are not written."""
import json, os, pathlib, re, shutil, subprocess, sys
sys.dont_write_bytecode = True
import tokens

ROOT = tokens.ROOT
COPY = ROOT / "target/design/follow"
# Every one differs from the default. The last row of `glyph_h` is added blank to the font.
OTHER = {
    "radius": 9, "gap": 3, "ring_w": 3, "box_radius": 12, "lamp_radius": 1,
    "key_lip": 6, "synth_lip": 4, "cap_lip": 4, "tall_cap_lip": 3, "hint_lip": 5, "shadow_offset": 4,
    "row_name_w": 48, "lane_name_w": 90, "roll_col_w": 34, "roll_row_h": 24, "list_row_h": 40, "slot_row_h": 41, "file_row_h": 33,
    "header_h": 56, "glyph_h": 8, "advance": 7, "tall_advance": 9, "tall_row": 3,
}

def copy():
    """A workspace of its own, keeping its build directory from the last run."""
    for part in ("crates", "design"):
        shutil.rmtree(COPY / part, ignore_errors=True)
    for part in ("crates/p8-core", "crates/deck-ui", "design/tokens"):
        shutil.copytree(ROOT / part, COPY / part, copy_function=shutil.copyfile)
    manifest = (ROOT / "Cargo.toml").read_text()
    members = 'members = ["crates/p8-core", "crates/deck-ui"]'
    manifest = re.sub(r"members = \[[^\]]*\]", members, manifest)
    unused = r"(?m)^(?!p8-core )[\w-]+ = .*\n"
    head, shared = manifest.split("[workspace.dependencies]\n")
    (COPY / "Cargo.toml").write_text(head + "[workspace.dependencies]\n" + re.sub(unused, "", shared))
    shutil.copyfile(ROOT / "Cargo.lock", COPY / "Cargo.lock")

    source = COPY / "design/tokens"
    data = json.loads((source / "tokens.json").read_text())
    left = dict(OTHER)
    for section in tokens.SECTIONS:
        for name in data[section]:
            if name in left:
                value = left.pop(name)
                assert value != data[section][name], f"{name} is not changed"
                data[section][name] = value
    assert not left, f"no such token: {list(left)}"
    (source / "tokens.json").write_text(json.dumps(data))
    font = json.loads((source / "font.json").read_text())
    for rows in font["glyphs"].values():
        rows += ["." * len(rows[0])] * (data["type"]["glyph_h"] - len(rows))
    (source / "font.json").write_text(json.dumps(font))
    (COPY / "crates/deck-ui/src/tokens.rs").write_text(tokens.rust(source))

def cases(path):
    return {(c["part"], c["name"], c["theme"]): c["pixels"] for c in json.loads(path.read_text())["cases"]}

if __name__ == "__main__":
    import compare
    if not compare.JSC:
        print("tokens followed: SKIPPED, no jsc on this machine")
        sys.exit(0)
    copy()
    failed = compare.run(COPY, write=True, env={"CARGO_TARGET_DIR": str(COPY / "target")})
    # A run that changes no picture would prove nothing.
    usual, other = cases(ROOT / "target/design/reference.json"), cases(COPY / "target/design/reference.json")
    changed = {key[0] for key in other if other[key] != usual.get(key)}
    same = sorted({key[0] for key in other} - changed)
    print(f"parts that look the same with other values: {', '.join(same)}")
    print(f"tokens followed: {len(changed)} parts look different, "
          f"{'recipes FAIL to match' if failed else 'recipes still match'}")
    sys.exit(1 if failed or not changed else 0)
