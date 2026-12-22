# P8-DS

[![CI](https://github.com/katbinaris/p8-ds/actions/workflows/ci.yml/badge.svg)](https://github.com/katbinaris/p8-ds/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/licence-MIT-blue)](LICENSE)
[![Rust 1.79](https://img.shields.io/badge/Rust-1.79-orange)](Cargo.toml)
[![Live site](https://img.shields.io/badge/live_site-p8ds.karolmalota.com-e09a7c)](https://p8ds.karolmalota.com)

**16 colours, zero redrawing.** A platform-agnostic design system for embedded UIs. People and AI
compose screens from parts, and every part matches its contract pixel for pixel.

**[See it live at p8ds.karolmalota.com](https://p8ds.karolmalota.com)**: screens assembling from
their parts, the palette, and every part to poke at.

| | |
|---|---|
| ![Pattern screen: step grid, track knobs and hint bar](docs/img/pattern.png) | ![Synths screen in the cream theme: note line, drive curve and filter knobs](docs/img/synths.png) |
| ![Drums screen: eight drum pictures, a large bass drum and six knobs](docs/img/drums.png) | ![Effects screen in the cream theme: tape delay with two reels and six knobs](docs/img/effects.png) |

Four screens built from parts, 640x480, straight out of the Rust renderer.

## In real use

P8-DS comes from [PERUN-8](https://github.com/katbinaris/r36-deck), a pocket groovebox app for a
handheld. Its [manual](https://p8.karolmalota.com) shows the whole thing at work.

## How it works

- **A contract per part.** Its interface (inputs, states, sizes, colour roles, slots) is in
  [design/contracts](design/contracts/README.md).
- **A recipe per part.** How it is drawn, written as data, in [design/recipes](design/recipes/README.md).
- **Two renderers, one picture.** The Rust widgets are the reference; a web renderer draws the
  recipes. The check compares them pixel for pixel: today all 1312 reference cases match, across
  124 parts.
- **16 colours.** Parts name colours by role, and themes swap the palette underneath: warm grey or
  cream.
- **Two screen sizes.** Screens are made for 640x480, and all 13 also lay out for 720x720 from the
  same recipe.

| Where | What |
|---|---|
| [design/](design/README.md) | inventory, flows, contracts, recipes, tokens, the documentation site |
| [crates/deck-ui](crates/deck-ui) | the Rust reference: a 4-bit indexed software renderer and widgets |
| [crates/p8-core](crates/p8-core) | colours, palettes and the drawing surface; no dependencies |

## Use it from Rust

```toml
deck-ui = { git = "https://github.com/katbinaris/p8-ds", rev = "<commit>" }
p8-core = { git = "https://github.com/katbinaris/p8-ds", rev = "<commit>" }
```

## Add a part

First look in [design/INDEX.md](design/INDEX.md): if something fits, use it or extend it. If not:

1. Write the widget in `crates/deck-ui/src/widgets/`. Above atom level, compose other parts and
   draw nothing yourself.
2. List it in `design/inventory.json` and give it a contract in `design/contracts/<level>/`.
3. Write its recipe in `design/recipes/` and a reference case in `crates/deck-ui/tests/design_ref/`.
4. Run `python3 design/tools/build.py`, then `python3 design/tools/site.py`.
5. Run `scripts/check.sh`. All green? Open a pull request.

The full rules are in [design/README.md](design/README.md) and
[design/contracts/README.md](design/contracts/README.md).

Forks and contributions are welcome. Bring your own screens.

## Check

`scripts/check.sh` needs Rust and Python 3. The comparison of recipes with the widgets also needs
`jsc` (part of macOS; on Ubuntu, `libjavascriptcoregtk-bin`) and is skipped without it. CI runs the whole
thing on Linux. The site needs
Node: see [design/README.md](design/README.md).

## Licence

MIT, see [LICENSE](LICENSE).
