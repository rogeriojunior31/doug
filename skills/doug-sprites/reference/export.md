# Outputs, export and import

Full reference: `docs/sprites.md`, "Clip output" and "Adapters".

## From `doug sprite`

| Command | Writes |
|---|---|
| `doug sprite F.char -o F.png [--scale N] [--view V] [--odd]` | the drawing (or a view; `--odd` the odd frame of flicker and sparks) |
| `doug sprite F.char -o F.txt` | pixel text: colours with letters, then letter rows. Two frames are identical exactly when their pixel text is |
| `doug sprite F.char --grid -o F.grid.txt [--view V]` | the region grid as an editable `rows` block |
| `doug sprite F.char --clip C -o OUT [--scale N]` | `OUT.png` (frames in one row), `OUT.json` (frame size, durations), `OUT.gif`, `OUT.txt` |
| `doug sprite F.char --clip C -o OUT.gif` | only the one output the extension names (`.png`, `.gif`, `.txt`) |
| `doug sprite F.char --clip C --beside G.char:C2 -o OUT.gif` | two clips side by side on one timeline, to compare two takes |

`--set SLOT=VALUE` works on all of them for a template.

## Sheets for engines and editors

```sh
doug export imp.char --format aseprite -o imp_sheet.json
doug export imp.char --format aseprite --clips idle -o imp_idle_sheet.json
```

Aseprite's array-mode sheet JSON plus `imp_sheet.png`: one row per clip, every cell the same size
(the box holding every clip's canvas), `frameTags` per clip, each frame's `duration` in ms,
`"repeat": "1"` on clips without `loop`. It follows Aseprite's documented array-mode export, the
shape engine importers for Aseprite sheets read; no engine or Aseprite build was run against it.
Doug does not read Aseprite files. The PNG is at scale 1.

For a game, give the hit-stop as data: a `hitstop=MS` frame's hold is then left out of the sheet
and the hitting frame carries `"hitstop": MS`, so the game freezes only when the blow lands (a miss
plays in its own time). Without `--hitstop data` the hold is a drawn frame.

```sh
doug export imp.char --format aseprite --hitstop data -o imp_game.json
```

`--trim` cuts each frame to its pixels and keeps a repeated picture once: a sheet many times
smaller. The reader must then place each frame by its `spriteSourceSize` (where the piece sits in
the cell); check that the game's importer does before switching.

```sh
doug export imp.char --format aseprite --trim -o imp_trim.json
```

A game's needs can live in the file: `require clips idle,walk,light,heavy` and
`require event hit in light,heavy` (and `require colours 24` for an indexed palette, which names
the nearest pairs to merge; `export --colours 24` makes them one); `doug check FILE.char` then fails, naming what is missing, before
an export ships a sheet without them.

For a game that lights and recolours in a shader, `--packed` adds `OUT_p.png` (red the palette
index 1 to 31, green and blue the normal x right and y down, alpha 255 less the shine of `glow`
colours, a darker glow colour shining less) and `OUT_palette.png` (32 colours a row), laid out as `OUT.png`; it needs 31 colours or
fewer. `--skins NAME,...` (the file's palettes) adds a palette row each, the same indexes
recoloured; a note names an index the colour cut made one where a skin keeps two colours apart:

```sh
doug export imp.char --format aseprite --colours 24 --packed -o imp_packed.json
```

For hitboxes, a model's file names points (`point edge.R hand.R 0,8,30`, the blade's far end as at
rest) and `--points edge.R,hand.L,foot.L` puts each one's place in every frame's JSON
(`"points": {"edge.R": [x, y]}`, in the cell's pixels), following the swing exactly.
`--areas fist.L,foot.L` (a model's joints) gives the hit area of what a joint carries, the
weapon's own shape as capsules: `"areas": {"fist.L": [[x0, y0, x1, y1, r], ...]}`.
`--hull 8` adds each area as one convex polygon, `"hulls": {"fist.L": [[x, y], ...]}`.
`--mask fist.L,fist.R` writes `OUT_mask.png` beside the sheet, white where each frame shows what
those joints carry (to light a weapon for a telegraph); `--weapon` adds `OUT_weapon.png` and
`OUT_weapon.json`, what they carry on an atlas of its own, to draw over the body exported
without the weapon (`--set weapon=0` where the file has such a slot).

For Godot 4, `--godot` adds `OUT.tres`, a `SpriteFrames` it loads as it is (an animation per clip,
loops, durations, the trimmed PNG as atlas pieces; metadata `events`, `hitstop`, `origin` (a model's
ground between the feet, its `foot=`), and
`points`, `areas`, `hulls` when asked), and one each for `_p`, `_n`, `_mask` and `_fx` beside it:

```sh
doug new golem -o hits_golem.char
doug export hits_golem.char --format aseprite --godot -o golem.json
doug export hits_golem.char --format aseprite --clips slam --areas fist.L,fist.R --hull 8 -o golem_hits.json
doug export hits_golem.char --format aseprite --clips slam --mask fist.L,fist.R -o golem_mask.json
```

A ready Godot scene: `--scene` writes `OUT.doug.tscn` (a sprite, `Hitbox` polygons for `--areas`,
`Hurtbox` ones for `--hurt`, `Points`, an AnimationPlayer a clip; implies `--godot`). The game
instances it, calls `play(clip)` and listens to `doug_event(name, clip, frame)`; `doug godot-init
DIR` puts its script in the Godot project once. A `game hit=JOINT,... hurt=JOINT,... points=NAME,...`
line in the file fills those options, so `--scene -o OUT.json` is enough, and `doug build JOBS
--watch` re-exports on every save (into the Godot project: it reimports by itself):

```sh
doug export hits_golem.char --scene --areas fist.L,fist.R --hurt head,chest,hips -o golem_scene.json
doug godot-init godot_project
```

A game's whole art in one run: a jobs file, each line an `export` or `sprite` command as typed
after `doug`. The lines share the cores and a model is drawn once for all its colourways, so this
is much faster than one `doug` a sheet (and never run several `doug build` at once). A second run
skips each line whose files have not changed (`--force` runs them all).

```sh
printf 'export imp.char --format aseprite -o imp_all.json\nsprite imp.char -o imp_still.png\n' > art.jobs
doug build art.jobs
```

```sh
doug export imp.char --format app -o imp_app.json
```

The app sheet format: a letter palette, frames cropped to their ink as letter rows (each distinct
picture once), clips whose frames place them with their ms. `--fit-top ROW` brings loose ink over
the head down to drawing row `ROW` (the example warriors' app needs `--fit-top -1`).

## Import and compare

```sh
doug import imp_app.json -o imp_back.char
doug export imp_back.char --format app -o imp_app2.json
doug diff imp_app.json imp_app2.json
```

`import` turns an app sheet into a `.char` of flat pictures per frame (letters as flat regions, no
rig): editable pixel by pixel, not by part. `diff` compares two sheets frame by frame (pixels, ms,
loop, length) and exits non-zero when they differ: export before and after an edit to see exactly
which frames changed.
