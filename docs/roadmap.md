# Roadmap

## Done


- [ ] **Engine v2** ([engine-v2.md](engine-v2.md)): a general 2D pixel-art engine; styles and
  character templates are data files.
  - [x] Milestone 1: region grids, ramps, style passes, `.char`/`.style`, `doug sprite`, pixel
    text. 30 reference warriors, 112 drawings and views, pixel-identical.
  - [x] Milestone 2: one style file for all of them, plus a second style (`flat.style`).
  - [x] Milestone 3: clips, rig operations and drawn items; `doug sprite --clip` writes pixel
    text, a PNG sheet and a GIF. All 1110 clips (8903 frames) of the 30 warriors pixel-identical.
  - [x] Milestone 4: better motion. `turn` (RotSprite-style rotation on the region grid, with
    `behind` and `smear=`), keyframes (`frame MS tween=N ease=E`), `follow` (secondary motion with
    lag and drag), clip `room`, `--beside`. The knight's idle, an attack and his run remade in
    `examples/vults/knight_motion.char`, all with his own sword.
  - [x] Milestone 5: templates. `slot`, `${...}`, `extends`, `clear`, `.parts` libraries, `place`
    with roles, `doug new`; a part library cut from the warriors, the `humanoid.char` template
    (default slots: the knight, pixel-identical) and three new warriors made from it.
  - [x] Milestone 6: adapters. `doug export --format app|aseprite`, `doug import`, `doug diff`;
    all 30 app sheets round-trip byte for byte, and the converted warriors export to the app's
    sheets (1080 clips, 7231 frames).
  - [x] Milestone 7: agent skill. `skills/doug-sprites/` (steps with completion criteria,
    pitfalls, reference files, a starter character and a recipe example), checked by
    `tools/doug/skill_check.sh` from `regress.sh`; `doug sprite --grid`; literal row tokens.
  - [x] Milestone 8: bones (`bone`, `pose`, `reach` with two-bone IK, `steady`, `visible=`),
    cleanEdge rotation as the default (`method=rotsprite` kept), `doug sprite --bones`,
    `doug check`; `examples/rig/rigman.char`; the knight's `slash` with both hands on his sword.
  - [ ] Milestone 9: artist quality.
    - [x] `doug lint`: orphans, specks, stipple, speckle, jaggies, doubles, banding, pillow, gaps,
      flat, tones, colours; boil, pop, still, wrap in clips; ramps in Oklab. Levels from the 112
      reference drawings.
    - [x] Angle sheets (`angles=N`, `angle` blocks, `held`, `--angles`), fidelity in `doug check`,
      `pass clean`; the knight's slash and run use his sword's sheet.
    - [x] Generated ramps (`gen=`, `from=`), `outline tones=1`, `follow ... to=BONE`; the artist
      examples (castellan, pilgrim) gated by lint and check in `regress.sh`.
  - [ ] The artist examples' limbs are hand-toned clusters turned live: their light turns with
    them (an arm raised overhead is lit from below), and a turn of a few degrees moves cluster
    edges (lint's speckle and banding warn on attack frames). An artist redraws the key poses; Doug
    has no per-pose redraw of a body part yet (only of held items, as angle sheets).
  - [ ] Faces at 24 to 32 px (pixelcore: eye 1x2 a little below the middle, hair two steps darker
    than skin, nose bump, hands 3 px at least) are not checked; the artist examples hide their
    faces (helm, hood).
  - [ ] Spring followers (`follow ... f= z=`, pixelcore's f 1.2 Hz, z 0.25, one overshoot, 80 to
    120 ms lag) are not built: followers lag whole frames with `drag`.
  - [ ] Lint does not yet check pixelcore's head size (7x7 at least), a figure's contrast with the
    background, the black-fill silhouette at 1x, an eye's jump between frames or a prop appearing;
    nor animation cadence (alternating holds of n and n+1 frames).
  - [ ] Angle sheets redraw straight items drawn along a pixel axis; a weapon drawn at a slant,
    or curved (an axe head, a scythe), is turned with cleanEdge and wants approved `angle` blocks.
    `turn` operations and `piece` items (the converted warriors) do not use sheets.
  - [ ] Sheet entries are flat colours: the body's lamp and `lift-dark` do not reach them, and the
    selective outline is plain ink round them.
  - [ ] Bones turn whole cells: 1-pixel limbs (the knight's arms) read as thin lines at an angle;
    a per-angle redrawn part (or a sub-pixel pass) would help.
  - [ ] IK is two bones; no constraint on joint angles (an elbow can bend backwards if `bend=`
    is wrong); `reach ... to=BONE` is not eased itself.
  - [ ] `follow` does not follow bones (it follows `move`s and the shift).
  - [ ] The skill was followed by the agent that wrote it, not by a fresh agent; a run by another
    agent from the skill alone would show what it leaves out.
  - [ ] No live preview (`doug watch`): each change is a render and a look at the PNG.
  - [ ] App sheet export does not make the app's `takeoff`/`land`, `small` sheet or `bird`; an
    imported sheet carries them unchanged, stale once its frames are edited.
  - [ ] `doug import` gives flat pictures per frame; recovering regions, a drawing and a rig from a
    sheet (so a style can shade it and clips can move parts) is not done. Doug does not read
    Aseprite files.
  - [ ] The part library has one body; more builds (a brute 40x48, a slim robe) would make new
    warriors less alike. Parts do not scale with the `size` slot.
  - [ ] Heads cut from other warriors are anchored by eye at the back of the neck; a neck or collar
    part per head would make the joins cleaner.
  - [ ] Turned `piece` items are still nearest-pixel (as the app draws them); a `smooth` flag using
    the grid rotation on colours would clean the converted clips' swords without changing the
    default.
  - [ ] Followers lag by frames, not milliseconds, and do not follow turns; tweens do not ease
    items (`line` arms, `piece` angles).
  - [ ] The converted `fly` clips carry the app's bird as dots (most of each `.char`'s size); a
    rig for it would make them small and editable.

## Next

- [ ] **3D front end:** a model posed and turned in 3D, written as a region grid (one char per
  material) and finished by the same style passes; 4 or 8 directions in one sheet.
- [ ] Batch rendering (all clips of a file in one call), so `regress.sh` runs faster.

## Ideas

- A `dither` style pass (ordered, off by default) and a `hue-shift` ramp generator.
- Per-material outline colour.
- Quadruped and bird templates.
