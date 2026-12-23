# A character for a game

From a body to the files the engine loads, in order. Each step ends in something you open and
look at. The lines: `doug spec game`. The export options: [export.md](export.md). Clip timing:
[model.md](model.md), "Clips of a model".

## 1. Body and builds

Start from the nearest starter (`duelist` for a person). Gear that several fighters share goes in a
file of `part` blocks, put on with `use helm on=head` (`doug spec model`). A taller or stockier
fighter from the same file: `build` lines, not new numbers on every solid.

## 2. Clips the game needs

Say them at the top of the file, so `doug check` fails while one is missing:

```text
require clips idle,walk,light,heavy,hurt,die
require event hit in light,heavy
```

Each attack: `weight=light|medium|heavy` on the `clip` line; the wind-up `frame anticipation`; the
blow `frame impact event=hit` (its hit-stop and shake come from the weight); the recovery `tween=4`
or more. `frame anticipation` and `frame recovery` without a time take theirs from the weight
too (light 100 and 67 ms, heavy 250 and 150). The idle and the guard: `breathe=chest` on the clip line, so a held pose is never dead.

## 3. Check, then look at the timing

```sh
doug new duelist -o knight.char
doug check knight.char --motion
doug contact knight.char
```

`check --motion` gives each clip a line: what jumps or slides, and its `dead` hold in ms; for a
blow, `startup 6, active 6, recovery 9 frames at 60 a second` (a light blow: 4 to 8 frames of
startup; a heavy one 15 to 25; recovery longer than startup leaves it open to punish). A long
dead hold in an idle is a fault; in a blow's wind-up it can be meant. Then open
`out/knight/contact.png`: a row a clip, each frame's ms under it, the hitting frame framed red with
its `stop`. Ask of each attack: does the hit land early enough? Is the wind-up readable? Does the
recovery leave the fighter open long enough to punish?

**Done when** `check` passes and you have opened the contact sheet.

## 4. Export

```sh
doug export knight.char --format aseprite --godot --hitstop data -o knight.json
```

`knight.png`, `knight.json` and `knight.tres`. In Godot, the `.tres` is a SpriteFrames for an
AnimatedSprite2D: an animation a clip, its loop and frame times set; `get_meta("events")`,
`"hitstop"`, `"points"`, `"areas"` and `"hulls"` give each clip's data by frame, and
`get_meta("frame_data")[clip]` its `Vector3i(startup, active, recovery)` at 60 a second, as the
sheet plays (with `--hitstop data`, the freeze left out). `--hitstop data`
leaves the freeze to the game, so a miss plays in its own time.

For the cuts the game makes between clips, add `seam walk light`, `seam idle block` and so on
below the clips: each makes a clip `walk>light` of three in-betweens (80 ms) for the game to play
before `light`, so the body does not jump. Add `--ticks 60` (the game's ticks a second) so each drawing lasts whole ticks: frames of 22
or 34 ms are shown unevenly at 60 a second, and one that starts and ends between two ticks is
never seen. Add what the game reads: `--points tip` for a blade's tip, `--areas hand.R --hull 8` for hit
shapes, `--normals` for 2D lights, `--mask hand.R --weapon` for a weapon drawn apart from the body.

**Done when** the files are there and you have opened the PNG.

## 5. A whole cast

Two scripts in this skill's `scripts/` folder, for a folder of `.char` files:

```text
bash scripts/review-cast.sh chars            # check --motion and a contact sheet a file; fails on faults
bash scripts/export-cast.sh chars game       # every file exported for Godot in one doug build
bash scripts/export-cast.sh chars game --godot --hitstop data --normals   # other options
```

Run review first, open each contact sheet it names, then export. `export-cast` leaves
`game/cast.jobs`: `doug build game/cast.jobs` again redoes only what changed.

## What goes wrong

| You see | Why | Do |
|---|---|---|
| The hit lands on the wrong frame in the game | the game counts frames, the sheet has ms | read `events` from the `.tres`, not a frame number |
| The fighter freezes on a miss | the hit-stop is drawn frames | export with `--hitstop data` |
| A taller `build` holds its weapon too low in a pose | the stance's `reach` puts the hand on a fixed point | write it from the chest: `reach hand.R chest+X,Y,Z` |
| `--packed` fails: too many colours | the sheet has more than the palette holds | add `--colours 31` (or fewer) |
| `--godot` says it goes with aseprite | it writes over the aseprite JSON | add `--format aseprite` |
