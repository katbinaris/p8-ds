# P8-DS design system

Inventory, flows and contracts. It describes the UI as built; nothing has been redrawn.

**Building UI:** find the part in [INDEX.md](INDEX.md), read its contract, assemble. Make a new
part only if none fits, and give it a contract ([contracts/](contracts/README.md)). Above atom
level a part draws nothing itself. Parts
with a contract and no code yet are in [not-built.json](not-built.json).

| File | What |
|---|---|
| [INDEX.md](INDEX.md) | every part, one line each: level, portability, source, flows |
| [flows/](flows/README.md) | what a person does, with diagrams and screens |
| [contracts/](contracts/README.md) | one file per part: inputs, states, sizes, colours, slots |
| [inventory.json](inventory.json) | the source of truth: tokens, flows, parts |
| [tokens/](tokens/tokens.json) | sizes, radii, font metrics and glyphs, layout, motion |
| [recipes/](recipes/README.md) | how the shared widgets are drawn, as data |
| `site/` | documentation site, a Vite app (see Documentation site below); `data/site.json` is exported by `tools/site.py` from `tools/site/` and the rest of this folder; run it after a change here |
| `renderers/web/` | draws recipes (`tools/compare.py` checks them against the app) and, for the site, every operation that has a picture |
| `tools/build.py` | writes the generated files; `--check` compares inventory and contracts with the code |
| `device/` | R36S outline to frame previews, two styles in grey and cream; edit, then run `device/recolor.py` |

## Documentation site

A Vite app in vanilla JavaScript; sources in
`site/src/`. It needs Node (LTS); it does not open from disk.

```sh
cd design/site
npm ci
npm run dev      # or: npm run build && npm run preview
```

The build reads only committed files, so Vercel (`vercel.json`) needs no Rust. The start page
(`start.js`) introduces the system, plays a tour of the app on the handheld beside it (`src/tour/`), assembles screens from their parts, sets out the constraints and
the palette, takes one part apart, and lists every part; counts on it come from `site.json`. A level rail and part list, a canvas and an inspector.
A part with reference cases gets a live page (inputs, tokens, states, docs, recipe, source,
animate, relations); the others show their contract, marked "not drawn yet". Nothing is written
per part: add a recipe and a case in `design_ref`, run `python3 design/tools/site.py`. The parts' theme
follows the site's light or dark (cream, warm grey) until one is picked. The look is warm paper with
eased contrast; on a narrow screen (900 px and less) the rail and part list are a drawer and the
canvas and inspector stack.
A part is shown alone, cropped to what its recipe writes, at whole zoom steps: unwritten pixels
are see-through, and it is drawn on the screen colour (not the fill of its reference case), so
smoothed edges assume that colour. On a part's page "Screen background" (off by default, remembered) shows it on
the screen colour at its full rectangle. `dim-backdrop` and `dither-fade` only change what is
behind them and keep their case's ground. A part up to 320 x 240 shown on the device is also
enlarged beside the outline. "On device" is on by default; the choice is remembered where the browser allows storage. `check.sh` fails if the exported data is stale. It does not build the
site: after editing `site/src/`, build it and load it.

## Tokens

Edit `tokens/tokens.json` or `tokens/font.json`, then run `python3 design/tools/tokens.py`. It
writes `crates/deck-ui/src/tokens.rs`; the recipes read the same values. Sizes quoted in
contracts are those at the default values. `inventory.json` keeps the colour names.

Does not follow the tokens:

- Colours (`deck-core`) and the Mikro's own screen and fonts (`deck-mikro`).
- Screen size: PATTERN, PIANO ROLL, ARRANGER, SAMPLES, MIXER, GRANULAR, SYNTHS, ROUTER, FLOW, DRUMS,
  HELP and the dialogs lay out from the screen rectangle and have 720 x 720 cases.
  `screen_w` and `screen_h` assume 640 x 480.
- Parts drawn inside app views (popups' insides, sample rows).
- Pictures (boot, effect pictures, grain cloud, drum icons).
- Fixed sizes of one part: paddings and tab gaps, knob proportions, meter lamps, popover width,
  pad legend and strip column widths, the fader, the record dot, dash patterns, 1 px lines.
- Row and box heights do not grow with the font: a larger one needs `header_h`, `footer_h`,
  `roll_row_h`, `list_row_h` raised by hand, and long text can clip.
- Glyph width: `glyph_w` needs a redrawn `font.json`; only a taller font is checked.
- `radius` is 14 at most.

## Levels

| Level | Meaning |
|---|---|
| operation | a drawing call every renderer has to supply |
| atom | one visual thing with no inner layout |
| molecule | a few atoms with one job |
| organism | the content of a region or a dialog |
| group | a frame with a label and a slot for content: panel, card, dialog |
| picture | a procedural drawing, kept whole |
| screen | a whole screen |

## Groups

A screen places groups, and a group's slot takes organisms. As built today:

- Slots also take molecules (knobs) and pictures (effects, grain cloud), and one group can sit
  inside another (SCOPE inside the synth line).
- PATTERN, MIXER, DRUMS, ARRANGER, FLOW, SAMPLES (mostly) and the routing page place their
  content straight on the screen, with no group.
- Some organisms draw their own frame (`synth-deck`, `grain-deck`, `piano-roll`). Splitting frame
  from content is work for the component phase.

## Keeping it current

A new or renamed part: edit `inventory.json` and its contract, run `python3 design/tools/build.py`. Who uses a
part and which flows it is in are computed from the code; only views are assigned to flows by
hand (`file_flows`).

## Seen in the code

Not fixed; none of it was checked on a device.

- On the cream theme, knobs smooth their edges with the warm grey palette: a `Sprite` does not
  report the screen's palette.
- The filter popup passes `Q/E` (a Mac key) as a hint, so the R36S would show it too.
- ARRANGER's PATTERN knob divides by 8, but there are 24 patterns, so it is full from H on.
- Never drawn: `draw_circle`, `fill_rect_dithered`, `EnvelopeCurve`.
- The MIXER hint bar is 28 px high and lower case; other screens use 22 px and upper case.

## Limits

- `port` is a judgement from reading the code; only the parts with a recipe prove it.
- Screenshots in `flows/img/` are the warm grey theme on the Mac build.
- 124 parts have recipes; apart from operations, nothing else can be drawn outside the Rust app.
- No operation is left undrawn on the site. `sprite-cache` draws nothing of its own, so it has no
  picture. The `shape` page offers three named shapes, not any inside test. Operation samples are
  not compared with Rust by `check.sh`.
