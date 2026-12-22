# Recipes

A recipe says how a part is drawn, so another language can draw it without the Rust code.
The shared parts in `deck-ui` that have a `checked` contract and a reference case have one.
The app does not use them.

A port writes three things once, about 600 lines in the JavaScript version
(`design/renderers/web/`):

1. **Operations** (`ops.js`): `rect soft-rect soft-outline rounded outline line stroke text
   text-tall text-scaled disc arc spoke ring dim`. `soft-outline` under 3 px wide or high is an
   `outline`. The boot pictures add a cell canvas (`cells.js`, 160 x 120 cells of 4 px):
   `cell-poly cell-ellipse cell-line cell-dither cell-lay cell-rimmed`; `rect` and `text-scaled`
   work on it too, and colour 255 in a `rect` makes cells see-through again.
2. **Expressions** (`expr.js`): arithmetic, comparisons, `?:`, `null`, lists, fields, and
   functions. `at(list, i, missing)` reads with a default, `take(list_or_text, n)` the first n,
   `append(list, item)` a longer copy, `tail(text, n)` the last n, `bit(mask, i)` tests a bit, `str(n)` writes a number,
   `sqrt exp fract` as in Rust (`fract` is the part after the point), `+` joins text, `rect(x, y, w, h)` makes a rectangle to hand to another recipe, `badge(text, style, control, lit)`
   a header badge. The effect pictures add what the effect has been playing, as lists newest
   first, 60 a second: `heard(history, secs)` the level `secs` ago, `hits(history, floor)` where a
   sound started as `[age, level]` pairs (`floor` optional), `under(list, limit, n)` the first `n`
   whose first item is below `limit`, `since(hits, secs)` the wait to the first start not before `secs`,
   and `noise(i)` a 32-bit hash to `[0, 1)` (`noise` in `tail_ridges.rs`). The drum pictures add
   `atan2(y, x)`, `join(a, b)` (two lists as one) and `arc(cx, cy, rx, ry, shear, from, to)`, the 49
   points of an ellipse arc as `[x, y]` pairs, `from` and `to` in turns (`oval` is the whole
   ellipse, without `shear`, `from` and `to`). The grain cloud adds `pow(a, b)`, `hypot(a, b)`,
   `rem(a, b)` (`rem_euclid`), `noise3(a, b, c)` (the cloud's own 32-bit hash of three whole
   numbers to `[0, 1)`), `zeros(n)` (a list to fill with `put`), `order(keys)` (the indices from
   the largest key down) and `sorted(list)` (lists from the largest first item down); both sorts
   keep the order of equal ones. The boot pictures add `noise_px(seed)` (the hash of `pixel.rs`) and
   `cell(sheet, x, y)` (the colour there, or -1); `sheet.used` is the box drawn in.
3. **Statements** (`render.js`): `let if for break_if put push use clip layer cells sheet op`. `put` writes
   one item of a list in place (`"put": "cells", "at": "i", "to": "expr"`) and `push` adds one to
   its end (`"push": "dots", "item": "expr"`); a helper that is handed a list changes the caller's. `use` with
   `"slot": "name"` keeps the content rectangle of a group under that name. A helper may
   hand back any value that way (`tape-reel` the colour of a pixel, `ping-hop` a point). `cells`
   draws its body on a new cell canvas and copies it to the screen moved by `[dx, dy]` cells; used
   from a recipe that is already on a cell canvas, it draws straight onto that one, so a picture can
   be composed of others. `sheet` draws its body on a see-through cell canvas kept under that name.

Font and palettes come from `design/tokens/render-data.json`. Sizes and font metrics are
`t.<name>`, from `design/tokens/tokens.json` (`t.radius`, `t.key_lip`, `t.tall_h`); a port sets
the table `T` before `ops.js` runs. Write a size that depends on a token as an expression.

## A recipe file

| Field | Meaning |
|---|---|
| `id` | the file name; a part id from `inventory.json` unless `helper` |
| `helper` | `true` for a piece of other recipes (`header-tab`, `hint-row`, `strip-switch`) |
| `define` | names worked out before the body, in order |
| `body` | the statements |
| `palette` | `'grey'` for a part that keeps that palette in every theme (the boot pictures) |
| `slot` | for groups: `[x, y, w, h]` of the content rectangle, or `null` |

The inputs are those of the contract, plus `rect` (or `x`, `y`) for where to draw. `modal` takes
its rectangle as `box`.

## Rules a port must keep

- Numbers are 32-bit floats, inputs included. `div` divides whole numbers towards zero; `round`
  sends halves away from zero; `mod` is never negative for a positive divisor.
- A smoothed edge takes the nearest palette colour to the mix; never the motion or record colour.
- A `layer` is see-through, reads as `canvas` where nothing is drawn, and blends with the **warm
  grey** palette in every theme. That copies the app (see "Seen in the code").
- `clip` limits writing, not reading.
- `bit` is exact up to 53 bits; the app's masks are 64.

## Checking

`python3 design/tools/follow.py` repeats the comparison with other token values, in a copy under
`target/`.

`python3 design/tools/compare.py` draws each case with the Rust widgets and with the recipes and
compares every pixel and every slot. It writes `target/design/compare.html`. Cases are in
`crates/deck-ui/tests/design_ref.rs` and `design_ref/`. `scripts/check.sh` runs it, and skips it
with a message where there is no `jsc` (it comes with macOS; on Ubuntu, install `libjavascriptcoregtk-bin`). After a change to the font or a
palette, run it with `--write`.

A case covers what its inputs reach; a branch no case takes is unchecked.
