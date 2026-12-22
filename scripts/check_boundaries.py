#!/usr/bin/env python3
"""Enforce the crate boundaries and size rule.

Stdlib only. Exit code 1 if any ERROR is found. WARNINGs never fail the run.
Keep the tables below current when a boundary changes.
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_LINES = 300

# Allowed normal (non-dev) dependencies per crate.
ALLOWED = {"p8-core": set(), "deck-ui": {"p8-core"}}


def main() -> int:
    meta = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT
        )
    )
    errors: list[str] = []
    warnings: list[str] = []

    for pkg in meta["packages"]:
        name = pkg["name"]
        # kind is None for normal dependencies; dev/build deps are not checked here.
        deps = {d["name"] for d in pkg["dependencies"] if d.get("kind") is None}
        if name not in ALLOWED:
            errors.append(f"{name} is not in the boundary table; add it to check_boundaries.py")
        for dep in sorted(deps - ALLOWED.get(name, set())):
            errors.append(f"{name} depends on '{dep}'")

    for base in ("crates",):
        for path in sorted((ROOT / base).rglob("*.rs")):
            lines = len(path.read_text(encoding="utf-8").splitlines())
            if lines > MAX_LINES:
                rel = path.relative_to(ROOT)
                warnings.append(f"{rel} has {lines} lines (> ~{MAX_LINES}); split the module")

    for w in warnings:
        print(f"WARN  {w}")
    for e in errors:
        print(f"ERROR {e}")
    if not errors and not warnings:
        print("boundaries OK")
    print(f"{len(errors)} error(s), {len(warnings)} warning(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
