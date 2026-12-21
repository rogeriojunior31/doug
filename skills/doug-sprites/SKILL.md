---
name: doug-sprites
description: Make, edit, animate and export pixel-art characters with Doug's sprite engine (.char, .style, .parts files; doug sprite, new, export, import, diff). Use when asked to draw a character or sprite, give one clips (idle, attack, hurt, death), make one from a template, or export a sheet for a game engine or Aseprite.
---

# Making characters with Doug

A character is a `.char` text file: a drawing in **region chars** (one char per pixel, each char a
part such as skin or armour), the materials those chars take, a **rig** (named selections), and
**clips** (frames that move, turn and recolour parts). A `.style` file turns the region grid into
finished pixels: shading from ramps, outline, glints. You write text; Doug renders; you **look at
the PNG** and iterate. The image is the only real check of how a sprite looks.

The full line reference is `docs/sprites.md` in the Doug repo. This skill is the workflow; the
reference files beside it hold the recipes:

- [reference/drawing.md](reference/drawing.md): the drawing, materials, rows, styles, pixel-art rules. Read before step 3.
- [reference/motion.md](reference/motion.md): clips, operations, timing and recipes (idle, attack, hurt, death, hop, step), each a clip of [examples/imp.char](examples/imp.char). Read before step 4.
- [reference/templates.md](reference/templates.md): `doug new`, the humanoid template, part libraries, writing your own. Read when starting from a template.
- [reference/export.md](reference/export.md): every output, Aseprite and app sheets, import, diff. Read before step 5.
- [reference/quality.md](reference/quality.md): artist quality: `doug lint` (lone pixels, jaggies, doubled corners, banding, pillow shading, ramps, boil), clean-up passes, angle sheets for held weapons. Read before steps 3 and 4.

**With MCP:** if your client can run an MCP server, add `doug mcp` (`{"command": "/path/to/doug",
"args": ["mcp"]}`). Then each step below is one tool call: `render` returns the picture itself with
the file's problems and lint findings beside it (no PNG to open, no grep), `grid` the editable rows,
`slots` and `new` a template's menu and a new character, `check` and `export` as below. The
workflow and its "Done when" lines stay the same.

Commands below are bash (Git Bash on Windows). Set `DOUG_REPO` to the Doug checkout
(`export DOUG_REPO=/path/to/doug`). Work in your own directory, not inside the repo's `examples/`.

## 0. Make `doug` callable

```sh
(cd "$DOUG_REPO" && cargo build --release)
PATH="$(cd "$DOUG_REPO/target/release" && pwd):$PATH"
doug help | tail -1
```

Shell state may not persist between your tool calls: repeat the `PATH=` line in each call that
runs `doug`, or call `"$DOUG_REPO/target/release/doug"` directly.

**Done when** the last command prints the line starting `Commands: doug sprite`.

## 1. Start from something that renders

Pick one:

| You want | Start |
|---|---|
| Your own small character | the starter below, then redraw it |
| A humanoid warrior quickly (helm or species head, cape, weapon) | `doug new` on the humanoid template ([templates.md](reference/templates.md)) |
| An existing sheet in the app format | `doug import SHEET.json -o NAME.char` ([export.md](reference/export.md)) |

The starter is an 18x22 goblin with a rig and an idle clip; its `style` line names `vults.style`,
so copy that beside it:

```sh
cp "$DOUG_REPO/skills/doug-sprites/starter/goblin.char" imp.char
cp "$DOUG_REPO/examples/vults/vults.style" .
```

From the template instead (a plain file you then edit; its paths already point into the repo):

```sh
doug new "$DOUG_REPO/examples/vults/humanoid.char" --set name=hero --set head=head-condor --set weapon=spear --set cloth=wine -o hero.char
```

Rename it on its `sprite NAME WxH` line.

**Done when** `doug sprite FILE.char -o FILE.png` exits without an error.

## 2. Render and look

```sh
doug sprite imp.char -o imp.png --scale 10
doug sprite imp.char -o imp.txt
grep -qi ff00ff imp.txt && echo "magenta: a char has no region line" || echo "no magenta"
doug validate imp.char
```

`doug validate` lists what renders without an error but is wrong: a char with no region (magenta),
a group a clip names that does not exist (it moves nothing), with a near name to use.

Open `imp.png` with your image-reading tool and describe what you see: silhouette, face, where the
light falls, any stray or missing pixel. Magenta pixels are chars with no `region` line.

**Done when** you have looked at the PNG, written down every flaw you see (or "none"), the
grep prints `no magenta` and `doug validate` prints `ok`.

## 3. Draw and fix

See the drawing as editable rows, one char per pixel, with an x ruler and `# y=N` row marks:

```sh
doug sprite imp.char --grid -o imp.grid.txt
```

The output is a complete `rows` ... `end` block (or `view NAME` ... `end` with `--view NAME`):
paste it over the file's block and edit pixels in place. Change the size on the `sprite` line when
you change the rows' length or count. Add or change `ramp` and `region` lines for new materials,
`glint X,Y` for highlights. Rules and recipes: [drawing.md](reference/drawing.md).

Repeat step 2 after each edit. For a live preview while editing by hand, run
`doug watch imp.char` (or `doug watch imp.char --clip idle`): it polls the file and any `style`,
`parts` or `extends` files it reads, re-renders the PNG or GIF on every save, prints a one-line
lint summary, and keeps running across parse errors.

`doug lint imp.char` lists what an artist would fix: lone pixels, jaggy curves, doubled outline
corners, banding, pillow shading, flat parts, ramps that do not shift hue
([quality.md](reference/quality.md)).

**Done when** `doug lint` exits 0, every flaw from step 2 is fixed or written down as accepted, the grep prints
`no magenta`, and the last PNG you looked at is of the current file.

## 4. Rig and clips

Name the parts clips move with `group NAME SELECTION` lines (`group head rows=0-9`,
`group eyes chars=e`). Write clips (`clip NAME ...` ... `end`): the starter's `idle` is a working
example; [motion.md](reference/motion.md) has idle, attack, hurt, death and hop recipes, a rig of
bones with IK (for limbs and a held weapon that must follow the hand) and the group probe that
shows what a group selects. Render each clip:

```sh
doug sprite imp.char --clip idle -o imp_idle --scale 6
cat imp_idle.json
```

This writes `imp_idle.png` (every frame in one row), `.json` (durations), `.gif` and `.txt`. Look at
the PNG frame by frame: a part that tears from the body, a hole left behind, a weapon cut off at
the canvas edge (add `room=`), a pose held too short to read. A GIF shows only its first frame in an
image reader; read the PNG. Keep the PNG under about 2000 pixels wide (lower `--scale`) or the
reader shrinks it.

With bones, `doug check imp.char` must pass (a bone with `visible=` shows in every frame) and
`--bones` shows the rig over each frame.

**Done when** every clip renders, you have looked at every frame of each, the durations in the
JSON are the ones you meant, and a looping clip's last frame leads back into its first.

## 5. Export

```sh
doug export imp.char --format aseprite -o imp_sheet.json
doug export imp.char --format app -o imp_app.json
```

The Aseprite export writes `imp_sheet.png` beside its JSON (one row per clip, frame tags,
durations), in the shape Aseprite sheet importers read. `--clips idle,attack` picks clips. More in
[export.md](reference/export.md).

For team or enemy variants, add `palette NAME RAMP=gen:#base ...` lines below the ramps and
export them all with `--palette all` (one sheet per colourway); lint each with `--palette NAME`.

**Done when** the files exist and you have looked at the exported PNG.

## 6. If you changed Doug itself

A change to the engine, the examples or the parts library is checked in the repo, all three
passing:

```sh
cd "$DOUG_REPO" && cargo build --release && cargo test --release && bash tools/doug/regress.sh
```

**Done when** regress ends with `all checks passed`.

## Pitfalls

- **Blank lines are not rows.** An empty row is `.` (or the full row of dots `--grid` writes).
- **A row token is a run or literal chars.** `5h` is five `h`; `..hhk` is five pixels as written;
  a token of digits then one char is a count (`3a` is `aaa`), so with digit region chars `55` is
  five `5`s: write two as `25` or `5 5`.
- **In a `rows` block** a line starting with `# ` is a comment; elsewhere `#` starts a comment, so
  quote it to use it as a region char: `region "#" iron`.
- **Leave one empty pixel round the drawing**: the outline is drawn there, and is cut off at the
  sprite's edge otherwise.
- **`fill=CHAR` fills every cell a part leaves** with that char: a turned weapon leaves a ghost of
  itself. Use the default (`none`) unless the part covered something.
- **Each frame starts from the drawing at rest.** A held pose repeats its operation lines in every
  frame that holds it.
- **A weapon turned about the chest vanishes into the body.** Make it a bone, child of the hand,
  with `visible=0.6`; move the hand with `reach` so the blade sticks out past the shoulder or over
  the head; `doug check` lists frames that hide it.
- **A weapon turned live is not quite the same weapon at each angle.** Give its bone `angles=16`:
  it is drawn from an angle sheet, faithful at every angle ([quality.md](reference/quality.md)).
- **Only moves, turns, bones and the shift are tweened.** `dissolve`, `recolor` and items hold for a key's
  in-betweens: write one frame per step for a dissolve.
- **A follower must not be in its parent's selection** (`group chest ... not=` or `cols=` to keep
  the head out of the chest), or it moves twice. On a big, fast motion (a hop) a follower tears
  away from the body for a frame: keep followers for small motion.
- **Turned or moved parts beyond the drawing** are cut off unless the clip has `room=L,T,R,B`; parts
  beyond the canvas are cut off unless `canvas=` and `at=` make space.
- **`about=X,Y` is in pixel corners**: `13.5,13` is the middle of column 13 at the top of row 13.
- **`--set` values with `${...}`** need single quotes in the shell.
- **Coordinates in clips are the drawing's**, not the canvas's: `at=` only places the drawing.
