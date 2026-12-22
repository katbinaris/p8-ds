#!/usr/bin/env bash
# One command to verify the workspace. Run from anywhere. Stops at the first failing step.
# Prints a summary, plus the full output of a failing step. `-v` or CHECK_VERBOSE=1 shows everything.
set -euo pipefail
cd "$(dirname "$0")/.."

verbose="${CHECK_VERBOSE:-}"
[ "${1:-}" = "-v" ] && verbose=1
log="$(mktemp)"
trap 'rm -f "$log"' EXIT
warnings=0

step() { # title, command...
    local title="$1" rc=0
    shift
    echo "== $title"
    if [ -n "$verbose" ]; then
        "$@" 2>&1 | tee "$log" || rc=$?
    else
        "$@" >"$log" 2>&1 || rc=$?
    fi
    if [ "$rc" -ne 0 ]; then
        [ -n "$verbose" ] || cat "$log"
        echo "== FAILED ($rc): $title"
        exit "$rc"
    fi
    # Cargo's per-crate "generated N warnings" lines are totals, not warnings.
    local found
    found=$(grep -iE '^ *warn(ing)?\b' "$log" | grep -cvE 'generated [0-9]+ warning' || true)
    warnings=$((warnings + found))
}

step "1/7 crate boundaries" python3 scripts/check_boundaries.py
step "2/7 design system (tokens, inventory and contracts)" bash -c 'python3 design/tools/tokens.py --check && python3 design/tools/build.py --check'
step "3/7 cargo check --workspace" cargo check --workspace
step "4/7 cargo test --workspace" cargo test --workspace
awk '/^test result:/ { p += $4; f += $6; i += $8 }
     END { printf "   tests: %d passed, %d failed, %d ignored\n", p, f, i }' "$log"

step "5/7 design recipes against the widgets" python3 design/tools/compare.py
tail -n 1 "$log" | sed 's/^/   /'
step "6/7 widgets and recipes under other token values" python3 design/tools/follow.py
tail -n 1 "$log" | sed 's/^/   /'
step "7/7 documentation site is current" python3 design/tools/site.py --check

echo "== all checks passed, warnings: $warnings"
