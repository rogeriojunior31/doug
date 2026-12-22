# Engine v2: a general pixel-art engine where styles and characters are data

Status: milestones 1 to 8 done, 9 in progress (see [sprites.md](sprites.md) and `skills/doug-sprites/`).

## Goal

Make pixel-art characters and their animations quickly, in any style, with every pixel open to
hand edits. A **style** (how pixels get their tones, outlines and finish) and a **template** (a
reusable character: parts, materials, rig, clips, with slots to customise) are **data files**, not
code. The first style and templates reproduce an existing app's warriors pixel-identically; that
is the acceptance test that the engine is flexible enough, not the engine's purpose. Nothing in
the core knows about any one app.

## Why not render 3D and snap to a palette

An earlier attempt rendered a 3D scene with physical light and snapped the result to a palette.
Against hand-drawn
sprites in the same palette it matched 75 to 82% of the silhouette, and placed the tones visibly
differently: the look of pixel art lives in rules about which tone each pixel gets, and physical
light does not follow them. So v2 starts from the pixel grid and makes those rules explicit and
configurable. 2D comes first; 3D returns later as an optional way to produce the same grid.

## Core model

```
Template ──instantiate(params)──► Sprite ──pose(frame)──► Region grid ──Style passes──► Pixels ──Paint──► Export
 (slots)                           (parts,                 (one part id                  (indexed      (hand
                                    materials,              per pixel)                    colours)      overrides)
                                    rig, clips)
```

- **Part:** a named piece of the character (helm, torso, cape, front arm, blade). Its cells come
  from a text grid, from 2D shapes (rect, ellipse, line, polygon, fill) or both. A part has a
  material, a pivot, a draw order and a parent (the arm hangs from the torso), which makes the rig.
- **Material:** a ramp of tones (dark to light) or a flat colour, plus optional per-material
  settings the style reads (fixed tone, soften outline, glint allowed).
- **Region grid:** the posed frame, one part id per pixel. Everything before it is about shape and
  motion; everything after it is about look. Any front end that writes a region grid (text, shapes,
  later 3D) gets the same look.
- **Style:** an ordered list of passes with parameters, read from a file:
  - `shade`: light direction; band weights and thresholds across each mass; edge rules (faces
    toward the light step up, away step down, the lit corner takes the top tone); small-mass rules;
    `despeckle` passes; dark-edge lift threshold;
  - `outline`: none, full or selective; ink colour; which neighbours count; soften to the
    material's darkest tone under a light material;
  - `marks` (seam strokes over existing ink), `glints` (single bright pixels), `lamp` (a local
    light warming the edges that face it), `dither` (off by default), `hue_shift` (when ramps are
    generated from one colour).
  A new style is a new file. A pass the file does not list does not run.
- **Paint:** per-frame overrides applied last, as rows of part ids (before the style) or of
  colours (after it). The engine never has the last word.

## Animation

- **Rig operations**, per frame: move a part by whole pixels; **rotate** it about its pivot with a
  pixel-art rotation (RotSprite-style, so a swung sword stays clean); flip; swap a part for another
  drawing (open/closed eye, another hand); hide or drop; recolour; squash and stretch; switch view.
  The hole a moved part leaves is filled from the part beneath or left empty, per the operation.
- **Keyframes:** a clip is a few key poses with a duration each; in-betweens are generated with
  easing (linear, ease-in-out, hold), so a 3-key swing becomes a smooth 8-frame swing.
- **Secondary motion:** a part can follow its parent with lag and damping (cape, hood, plume, hair),
  computed from the parent's motion instead of keyed by hand.
- **Effects:** smears (an arc of a weapon's tone along its path), sparks, glows, drawn as parts so
  the style shades and outlines them like the body.
- **Shared clip library:** clips address parts by role (`head`, `torso`, `arm_front`, `weapon`,
  `cape`), so one `idle` or `slash` works on every template that names those roles.

## Templates

A template is a character file with **slots**: values a new character fills in. Example slots:
species head (a part drawn per species), body build, outfit parts, weapon, material ramps, size.
`doug new knight --species=turkey --weapon=staff --ramps=cloak:moss` writes a new character file
from a template, which you then edit like any other. A **part library** (heads, helms, hoods,
cloaks, weapons) holds drawings templates can slot in. Templates can extend other templates.

## Files

Plain text, line oriented, readable and editable by a person or an agent:

- `*.style`: passes and parameters.
- `*.char`: one character or template: size, materials, parts (rows and/or shapes), rig, slots,
  clips, paint overrides.
- `*.parts`: a part library.

The run-length row format (`"8. 5h k 2y k 7v"`) is accepted for part grids, so existing hand-drawn
sprites can be pasted in as they are.

## Input and output adapters

Adapters convert at the edges and the core never depends on them:

- Out: PNG frames, animated GIF, spritesheet + JSON (from 0.1), Aseprite JSON.
- In and out: an app's character sheet format (palette letters, parts, clips with per-frame ms).
  The first such adapter reads and writes the warrior sheets the reference sprites ship in.

## Code layout (Rust)

| Module | Holds |
|---|---|
| `grid` | Region grids, run-length rows, connected masses |
| `shape` | 2D shapes rasterised into a part's cells |
| `sprite` | Parts, materials, rig (parents, pivots, draw order) |
| `style` | The style file and its passes: `shade`, `outline`, `marks`, `glints`, `lamp`, `dither` |
| `rotate` | Pixel-art rotation of a part (cleanEdge, RotSprite) |
| `bones` | The rig: bones over cells, forward kinematics, two-bone IK |
| `anim` | Clips, rig operations, frame assembly (milestone 3); keyframes, easing, in-betweens, secondary motion (milestone 4) |
| `draw` | Items drawn around the body: dots, lines, strips, pictures, turned pieces, discs, arcs, rings, bursts, puffs, pillars |
| `template` | Slots, `extends`, part libraries, placing parts, expansion to a plain `.char` |
| `format` | Parsers and writers for `.style`, `.char`, `.parts` |
| `adapt` | JSON, Aseprite sheet JSON, the app sheet format (in and out) |
| `cli` | `sprite` (with `--grid`), `new`, `export`, `import`, `diff` (`watch` to come) |

A 3D front end, when it comes, is a new module that writes region grids; the style passes stay
the only place colour is decided.

## Milestones and checks

1. **Done.** Grid, materials, style passes, text format, pixel text (`doug sprite -o x.txt`; frames
   are identical when their pixel text is). Check met: the reference knight's base frame is
   **pixel-identical** to the app's (0 differing pixels).
2. **Done.** The style is data, not luck. Check met: all 30 reference warriors, 112 drawings,
   views and odd frames, pixel-identical with one style file and no per-character code
   (`tools/doug/regress.sh`); `flat.style` renders the same knight in another look.
3. **Done.** Rig operations and clips: selections and named groups; `move`, `cut`, `set` with
   fill rules; views per frame; whole-body shift with a floor that presses the body onto its feet;
   per-frame recolour, lamp and dissolve; drawn items (`dots`, `line`, `strip`, `pic`, a turned
   `piece` of the drawing, `disc`, `arc`, `ring`, `burst`, `puff`, `pillar`) in four layers;
   `doug sprite --clip` writes pixel text, a PNG sheet with durations and a GIF. Check met: all 37
   of the knight's clips (305 frames) and every clip of all 30 warriors (1110 clips, 8903 frames)
   pixel-identical to the app's frames over the full canvas (`tools/doug/regress.sh`). Limits:
   turning a `piece` item is nearest-pixel, as the app does it (the clean rotation of milestone 4
   is the `turn` operation on the grid); the app's head marks are not converted (its exported
   sheets drop them too); the bird in `fly` is converted as dots, not as a rig.
4. **Done.** Better motion: `turn` (RotSprite-style rotation of a set of chars about a pivot, on the
   region grid, so no new colour and the style shades it; `behind`); keys with `tween=N` and `ease`
   (linear, in, out, in-out, hold) easing moves, turns and the shift; `follow` (a part repeating a
   group's or the body's motion with a lag and drag); smears (the swept arc of a turn as a region
   the style shades and outlines); `room` round the drawing for parts turned out past it;
   `--beside` to compare two clips. Check met: unit tests (a quarter turn is exact, a zero turn is
   the identity, a free turn keeps the part's chars, one piece and no lone cell; easing endpoints
   exact; tween keys exact; lag and drag; the smear's sweep), and `examples/vults/knight_motion.char`
   remakes the knight's `idle` and an attack (`slash`), rendered beside the app's `idle` and
   `signature` (`docs/sprites.md`); all 112 drawings and 1110 clips still pixel-identical. The
   remade clips are recorded in `tests/sprites/motion/` against unintended change. Limits: whether
   the motion *looks* better is a human call, not a test; a follower's lag counts frames, not
   milliseconds; a follower follows moves and the shift, not turns; tweens ease operation amounts
   only (items, such as the app-style `line` arms, are not tweened); a part turned twice in one
   frame is resampled twice.
5. **Done.** Templates, slots, part library, `doug new`: `slot`, `${...}` values (nesting),
   `extends` with later definitions replacing earlier ones and `clear`, `.parts` libraries, `place`
   (anchor, views, `under`, `map=`, `swap=`, roles with their chars, points, char lists and values),
   `doug new TEMPLATE --set ... -o NEW.char` writing a plain file, `doug sprite --set`. A library of
   16 parts cut from the warriors by `tools/vults/parts.py` (a body, 5 species heads, 3 hoods/halos/
   ruffs, 3 capes, 4 weapons), the `humanoid.char` template (clips `idle`, `attack`, `cheer` by role)
   and `robed.char` extending it (`cast`). Check met: the template with its default slots draws the
   knight's main drawing and both views pixel-identically, directly and through `doug new`; three new
   warriors (`turkey_knight`, `king_hunter`, `condor_cleric`) made with one `doug new` command each,
   with idle and two or three other clips, no magenta pixel, recorded in `tests/sprites/templates/`.
   Limits: the library has one body (the knight's), so every new warrior shares his build and size;
   parts do not scale (`size` only changes the canvas); heads from other warriors sit where their
   neck anchor puts them, tuned by eye, and the seams (a small head on the knight's wide collar) show;
   the converted warriors' own 37-clip sets are not rewritten by role (they keep their per-warrior
   clips); whether the new warriors and clips look good is a human call.
6. **Done.** Adapters (`src/adapt/`, outside the sprite core, with a small JSON reader and writer):
   `doug export FILE.char --format app|aseprite`, `doug import SHEET.json`, `doug diff A.json B.json`;
   `sheet` lines carry a sheet's other fields; a `pic` char without a colour takes its flat region's.
   Check met: all 30 reference sheets round-trip (import, export) byte for byte; every frame of the
   imported files renders as the sheet has it (1140 clips, 7837 frames, pixels and ms); the converted
   warriors exported with `--fit-top -1` (the app's fitting of loose ink under its headroom) equal
   the app's sheets on the 36 clips both have (1080 clips, 7231 frames), byte for byte once the app
   sheet is cut down to what Doug makes; the Aseprite export's PNG cells equal `doug sprite --clip`
   (the knight's 37 clips, 305 frames). Limits: export does not make the app's `takeoff`/`land`
   (cut from `fly` by its exporter), its `small` sheet or `bird` (an imported sheet carries them
   unchanged, so they go stale if its frames are edited); `name` is the sprite's name unless a
   `sheet name` line says otherwise; import gives flat pictures per frame (letters, not regions a
   style shades, and no rig): editable pixel by pixel, not by part; Doug does not read Aseprite files.
7. **Done.** Agent skill: `skills/doug-sprites/SKILL.md` (make `doug` callable; start from the
   starter, a template or a sheet; render and look; draw and fix; rig and clips; export; checks
   when Doug itself changed; each step with a completion criterion; pitfalls) with reference files
   (`drawing.md`, `motion.md` with idle, attack, hurt, death, hop and step recipes, `templates.md`,
   `export.md`), `starter/goblin.char` (18x22, a rig and an idle clip) and `examples/imp.char`
   (the recipes as clips). Two helpers came out of following it: `doug sprite --grid` (a drawing as
   an editable `rows` block, one char per pixel) and literal row tokens (`..hhk`). Check met: the
   skill followed from scratch in an empty directory made an imp (horns, pitchfork) with idle,
   attack, hurt, die, hop and walk clips, exported to Aseprite and app sheets; and
   `tools/doug/skill_check.sh` (in `regress.sh`) runs every shell block of the skill as written in
   an empty directory, checks the walkthrough's files and that no pixel is magenta, that each
   motion recipe is in `examples/imp.char` as written and every clip of it renders, and that the
   group probe shows magenta. Limits: the skill was tested by the agent that wrote it; whether its
   recipes make *good* motion is a human call (the recipes are deliberately small).

8. **Done.** Bones and cleanEdge rotation. `turn` and posed bones rotate with a port of torcado's
   cleanEdge (MIT) on region chars, now the default; `method=rotsprite` keeps the previous
   rotation. A rig of bones over region cells (`bone NAME SEL pivot= [parent=] [tip=] [fill=]
   [behind] [steady] [visible=] [method=]`), posed per frame by `pose` (angle relative to the
   parent, whole-pixel move) and `reach` (two-bone IK to a point or onto another bone's pivot, with
   `bend=`), solved from the drawing every frame; tweens ease angles, moves and reach targets;
   smears on bones; `doug sprite --bones` draws the rig; `doug check` fails frames where a held
   item (`visible=F`) shows less than that share of its cells. `examples/rig/rigman.char` (a
   swordsman with a char per limb: `idle`, `walk`, `slash` by bones only) and the knight's `slash`
   redone with bones (his own `m`/`M` arms and `s`/`g`/`q` sword; both hands on the grip).
   Check met: unit tests (FK composes through a 3-bone chain; a child keeps its offset to its
   parent's tip at any angle; IK reaches a reachable target within 1 px for either bend and
   stretches straight toward an unreachable one; a steady bone keeps its angle; a reach onto a
   bone follows it; 0 and 360 degrees give the original cells with both methods; quarter turns are
   exact with both; cleanEdge makes no new char at any 5-degree step, keeps a 1-pixel line one
   8-connected piece with no lone cell at 9 angles, and keeps a 2-pixel blade 2 wide at 30, 45,
   60, 135 and -45 degrees); measured comparison (see sprites.md, Turning): both methods keep the
   blade 2 wide with no corner-only blade cell, cleanEdge keeps cell counts closer (guard 6 of 6 at
   30 degrees against 4; blade 28 of 28 at 15 degrees against 26); `doug check` passes on the rig,
   the knight and the skill's imp; all 112 drawings and 1110 clips still pixel-identical (they use
   `piece`, not `turn`). The clips that use `turn` (the knight's and the template warriors'
   attacks, casts and cheers) changed by 6 to 97 pixels per clip with the new default and were
   re-recorded after a look. Limits: bones turn whole cells, so a limb 1 pixel thick (the knight's
   arms) reads as a line at an angle; IK has two bones (a third bone is posed, or reached as a
   one-bone aim); a `reach` onto a bone is not eased itself; whether the motion looks good is a
   human call.

9. **In progress.** Artist quality, toward hand-cleaned sprites at the level of Blasphemous (a
   quality and technique bar only: every design is original). `doug lint`: named artist checks on
   rendered frames (orphans, specks, stipple, speckle, jaggies, doubles, banding, pillow, outline
   gaps, flat parts, tones, colours; boil, pop, still and wrap in clips; ramps in Oklab), each with
   a count, its cells and warn and fail levels measured on the 112 reference drawings (all pass;
   their numbers are in sprites.md, Lint). Angle sheets for held items (`angles=N`): straight items
   redrawn per angle from their measured parts with their tones at rest, others turned once with
   cleanEdge; entries snapped with hysteresis, never turned live; approved `angle` blocks;
   fidelity in `doug check` (the knight's sword: 16 of 16 and 32 of 32 angles faithful, against 8
   of 15 and 16 of 31 turned live). `pass clean` for parts turned live. Generated ramps
   (`ramp NAME gen=#base` hue-shifted in Oklab, `from=` through key tones). Two original
   characters at about 64 pixels (`examples/artist/`: the castellan, a knight with a halberd, and
   the pilgrim, robed with a lantern and a staff), hand-toned per pixel, with idle, a 13-frame
   attack and an 8-frame walk; every frame passes `doug lint` and `doug check`, gated in
   `regress.sh`. Followers of bones (`follow ... to=BONE`). Still short of the bar: see roadmap.

## Open questions

- The `.char` syntax in detail (settled in milestone 1 with a real character in it).
- RotSprite-style rotation versus redrawing a part per key angle for very small parts.
- Whether a live preview (`doug watch`) needs a window or a browser page. (A browser page: `doug live`.)
