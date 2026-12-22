# Contracts

One file per part, `<level>/<id>.json`, in terms any language can follow.

## What a part's contract is

The design system is platform agnostic. A part's contract is two files together:

- its **interface** (`<level>/<id>.json`): inputs, states, sizes, colour roles, slots;
- its **recipe** (`../recipes/<id>.json`): how it is drawn, as data.

Every implementation, the Rust reference (`deck-ui`) included, has to match the contract pixel
for pixel. A part without a recipe is not finished. Operations are the exception: they are the
drawing calls a renderer supplies, and the recipes are built from them.

Not yet true of every part: the pictures of the boot and grains, the screens not built yet and `cloud-readout` have no recipe, and the
operation samples are not compared with Rust.

## Fields

| Field | Meaning |
|---|---|
| `id`, `level`, `source`, `version` | the same id, level and source as in `inventory.json` |
| `status` | how far to trust the inputs, see below |
| `summary`, `use_when` | read these to choose |
| `bounds` | how it is placed: `rect` (parent gives a rectangle), `point`, `screen`, `none` |
| `does`, `edges`, `web` | operations no recipe uses: what it does, edge behaviour, whether and how the web renderer draws it |
| `inputs` | name to `type`, with `range`, `values`, `of`, `optional`, `note`, `rust` (name in the code, if different) |
| `records` | shapes of the `record` entries in lists |
| `colours` | palette roles it uses, never numbers or RGB |
| `composes` | parts it is built from |
| `slot` | for groups: what may go inside, and where |
| `regions` | for screens: what goes where |
| `scrim` | required on `modal` and anything that composes `dim-backdrop`: `part`, `over` (a rect input), `pattern`, `amount` (as written in the code) |
| `states`, `size`, `motion`, `rules`, `returns` | where they apply |

Types: `string number integer boolean enum list record colour rect point callback`.
Sizes are pixels on the 640x480 screen; times are seconds. A screen whose `size` has `also` lays out for
that size too, by the same recipe: the layout follows from the screen rectangle.

## Status

| Status | Meaning |
|---|---|
| `checked` | input names are compared with the Rust struct or function; safe to build on |
| `proposed` | the part is drawn inside a view and reads app state; inputs are what a reusable version would take |
| `internal` | a piece of one picture; not for assembly |

## Rules for a new part

1. Look in `INDEX.md` first. Extend a part before adding a near copy.
2. Take plain data, never app state.
3. Name colours by role. `record` is for recording only, `motion` for recorded motion only.
4. Both light and dark themes must read: never assume `canvas` is dark.
5. No pointer: every state is reached by D-pad, buttons or knob.
6. Put content in a group (`panel`, `card`, `modal`); do not draw a new frame.
7. Compose lower levels only; groups and pictures may be composed anywhere. Above atom level,
   draw nothing yourself: compose parts. A part with no code yet has no `source` and is
   listed in `design/not-built.json`.
8. Add it to `inventory.json`, write the contract, run `python3 design/tools/build.py --check`.

## What the check covers

Every part has a contract; ids, levels and sources agree; composed parts exist; a `scrim` is there
where required; a recipe is a part's or is marked `helper`; input names of
`checked` parts match the code; bare colour numbers in widget files are declared; parts above atom level do not draw
(`tools/compose.py`). It does not
check types, ranges, sizes, which colours a part really uses, or anything in `proposed` parts.
