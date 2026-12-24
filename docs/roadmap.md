# Roadmap

Doug's goal: pixel art and animation that are fast to make, beautiful, and faithful to the drawing,
at the level of hand-made commercial work. The bar is set by seven reference games (sources and
numbers in [references.md](references.md)): Castlevania: Symphony of the Night, Blasphemous 1 and
2, Dead Cells, Katana ZERO, Final Fantasy Tactics, the Kingdom series and Sea of Stars. They are a
quality and technique bar only: every design, palette and name in Doug is original.

Each milestone ends with an **acceptance subject**: an original character made with the new
features, at one reference game's quality tier, that passes `doug lint` and `doug check` and is
judged by eye beside the earlier work.

## Done

Engine v2 ([engine-v2.md](engine-v2.md)): a general 2D pixel-art engine; styles and character
templates are data files.

- [x] M1: region grids, ramps, style passes, `.char`/`.style`, `doug sprite`, pixel text. 30
  reference warriors, 112 drawings and views, pixel-identical to the app.
- [x] M2: one style file for all of them, plus a second style (`flat.style`).
- [x] M3: clips, rig operations and drawn items; pixel text, PNG sheet and GIF. All 1110 clips
  (8903 frames) pixel-identical.
- [x] M4: `turn` (pixel-art rotation with `behind` and `smear=`), keyframes, `follow`, `room`,
  `--beside`; the knight's idle, slash and run in `examples/vults/knight_motion.char`.
- [x] M5: templates: `slot`, `${...}`, `extends`, `clear`, `.parts` libraries, `place`, `doug new`.
- [x] M6: adapters: `doug export --format app|aseprite`, `doug import`, `doug diff`.
- [x] M7: the agent skill `skills/doug-sprites/`, checked by `tools/doug/skill_check.sh`.
- [x] M8: bones with FK and two-bone IK (`bone`, `pose`, `reach`, `steady`, `visible=`),
  cleanEdge rotation by default, `--bones`, `doug check`; `examples/rig/rigman.char`.
- [x] M9: artist quality. `doug lint` (levels from the 112 reference drawings); angle sheets for
  held weapons (redrawn per angle, never turned live) with fidelity in `doug check`; `pass clean`;
  generated Oklab ramps (`gen=`, `from=`); the castellan and the pilgrim (about 64 px) in
  `examples/artist/`, gated in `regress.sh`.

## Next tasks

Each task is a self-contained brief for one agent. Read `CLAUDE.md` first. Finish every task with
`git commit` and `git push`, and show the before and after zoomed (`--scale 8`) side by side: the
checks do not catch an ugly sprite. Work in small steps,
each ending in a picture you have looked at. The task is done when its "Done when" holds and
`bash tools/doug/regress.sh` ends with "all checks passed".

### 1. The skill's idle recipe passes Doug's own checks (small, done)

The idle recipe held a pose for 700 ms (`still` fail), and moving `chest` before `head` stretched
the tunic into the neck and boiled a belly pixel. Fixed in `skills/doug-sprites/reference/motion.md`,
`skills/doug-sprites/starter/goblin.char`, `skills/doug-sprites/examples/imp.char`, `README.md`, and
gated in `tools/doug/skill_check.sh` (with `hop` kept within 3 px per step and `doug lint --clips`
judging clip frames without `dissolve` effects).

- [x] `doug lint --clips` shows no `fail` for the goblin and the imp;
- [x] `doug check --motion` shows 0 faults;
- [x] the recipe text and both files agree;
- [x] the README quick start points `doug lint --clips` and `doug check --motion` back at `imp.char`.

### 2. The bell-warden friar: M11's acceptance (large, done)

An original 64-px bell-warden friar (`examples/artist/friar.char`, painted by `tools/artist/friar.py`,
`friar_rig.txt`, `friar_clips.txt`, checked by `tools/artist/check.sh`) in an oxblood-plum habit
with shaped fold clusters, parchment scapular, burnished bronze yoke, tonsured head with a face in
light and shadow, and a great bronze bell on a two-bone iron chain (`steady`, `angles=32`,
`light=key`, 32/32 faithful). Uses `pass rim`, `pass outline`, `pass aa`, plus `view kneel` for the
2.4 s kneeling vigil `idle` and a 20-frame overhead `attack` with long anticipation, smears,
`hitstop=110`, `shake=1`, dust, sparks, resonant ring and two-beat recovery.

Seen later and fixed: in the attack the torso slid up to 6 px over a skirt that stood still. The
skirt is now a `planted` bone, and `check --motion` finds a body that comes apart (`torn`). Over all
the examples it named two more clips, both converted from Vults: the mobster's `stumble` (the falling
gun left a gap across the body; corrected in Vults and converted again) and the gunslinger's `fail`
(a hat blown off, on purpose). Models are not measured: their parts are solids.

- [x] lint passes on every clip frame;
- [x] `doug check` and `doug check --motion` pass;
- [x] the fixtures are in `tests/sprites/artist/`;
- [x] the README shows it (`tools/doug/readme_media.sh`).
- [x] Reviewed: the attack now leads with the body and keeps the face clear; yoke specular,
  rivet, tonsure fringe, neck and chest emblem fixed.

### 3. `doug watch FILE.char [--clip NAME]` (medium, done)

Re-renders on every save by polling the file's modified time and byte length, plus any files it
reads (`style`, `parts`, `extends`, `include`), with std only (`src/cli.rs`). Writes the PNG (or
GIF with `--clip NAME`, default `--scale 6`, configurable with `-o`, `--scale`, `--view`, `--odd`,
`--bones`, `--set`), prints a one-line lint summary, and keeps running on parse errors. Documented
in `docs/sprites.md` and `skills/doug-sprites/SKILL.md`.

- [x] saving an edit re-renders within a second;
- [x] a unit test covers the change detection.

### 4. Springs that follow bones and turns (medium, M10, done)

`Follow` and `finish` (`spring_float`) in `src/sprite/anim.rs` and `follow_anchor` in
`src/sprite/format.rs` now follow bones and turns: a spring naming a bone swings that bone's angle
about its pinned pivot by running second-order dynamics on its tip in world space (zero tearing); a
group follower tracks its attachment point through parent moves, turning bones and `turn`
operations. In `castellan.char`'s `attack`, `chest` leans (`-4` to `+7` degrees) and `cape` and
`crest` (plume) answer on springs with no manual `pose cape` lines and no tearing; lint passes and
the frames were looked at.

- [x] `follow ... f= z=` follows bone turns and `turn` operations;
- [x] castellan's cloak and plume answer the chest's lean in `attack` with no tearing, lint passes,
  and frames were looked at.

### 5. Metal and wood that read as materials (medium, M11, done)

Done: `wood_haft` in `paint.py` grains the castellan's halberd and the pilgrim's staff (32/32
faithful); the halberd's blade has a dark reflected band and a lighter bounce. The plate already
had its band (`shade(..., metal=True)`), and so has the friar's bell (`shade_bronze`).


Today the plate is a wide ramp with a bright top. Polished metal also shows a **dark reflected
band**: a narrow dark stripe just past the lit crest, then a lighter bounce at the far edge. Wood
has **grain**: 1-pixel streaks one step darker, along the length, broken every few pixels.

- Add both to `tools/artist/paint.py` as shading helpers (the friar's `shade_bronze` in
  `tools/artist/friar.py` already has a reflected band: start from it, and generalise it).
- Apply them to:
  - the castellan's plate and halberd blade;
  - the hafts of the castellan's halberd and the pilgrim's staff.
- Watch the angle sheets: a straight haft must stay faithful at all 32 angles. `doug check`
  prints the count, so keep the grain clusters 2 or more pixels long.
- Done when:
  - the before and after show the band and the grain;
  - lint, `doug check` (32/32 on hafts) and `check --motion` pass;
  - fixtures and README media are re-recorded.

### 6. Face templates (medium, M11, done)

Done: `paint_face` in `tools/artist/paint.py`; the hunter's face is drawn by it byte for byte, the
friar's takes its eye, brow, nose and mouth from it (stern standing, eyes lowered kneeling); the
sheet of moods is `docs/media/faces.png` (`tools/artist/faces_sheet.py`).


The faces were placed by hand in each script. Make them reusable: `paint_face(cv, cx, cy,
facing, size, mood)` in `tools/artist/paint.py`, for a head 7 to 12 px wide:

- the eye 1x2 a little below the middle;
- hair two steps darker than skin;
- a nose bump that shows the facing;
- a brow line;
- the jaw in shadow.

The moods are `calm`, `stern` and `pained` (brow and mouth change by a pixel or two).

- Re-paint the hunter's and the friar's faces with it, so they look the same or better.
- Done when:
  - both characters use `paint_face`;
  - a sheet of the three moods at two sizes is shown;
  - `tools/artist/check.sh` and `regress.sh` pass.

### 7. Lint for readability: head, silhouette, ground (medium, M11, done)

Done: `head`, `silhouette` (a blob check: the figure's share of its convex hull) and `ground`
(`--ground #rrggbb`), levels set over the artist characters and all 30 Vults warriors (worst:
silhouette 93 %, ground 64 % on the README's ground). Not done: comparing a clip's key frames
(a silhouette that collapses between keys).


Three new `doug lint` rules, in `src/sprite/lint.rs`, documented in `docs/sprites.md` (the
rules table):

- `head`: the head group's box is at least 7x7 pixels, when the sprite has a `head` group or bone.
- `silhouette`: the frame filled black at 1x still reads. Its area against its convex hull and
  its count of limbs (pieces of the outline that stick out) must not collapse between the clip's
  key frames.
- `ground`: contrast with a given background (`--ground #1b1a22`, the README's) is at least a
  set Oklab lightness difference for the outline-facing pixels.

Set the levels so that the four artist characters and the three checked Vults warriors pass:
report their values before choosing.

- Done when:
  - the rules have unit tests;
  - the artist characters pass;
  - `regress.sh` passes.

### 8. Palette rows: one drawing, many colourways (large, M12, done)

Done as `palette NAME RAMP=#..,... RAMP=gen:#base` (a row per ramp, same step count), applied when
the file is read so angle sheets take the new colours; `--palette` on sprite, lint, check, export
(`all`: a sheet per colourway) and watch. The hunter has green, crimson, slate and ochre, each
passing lint and check (`docs/media/teams.png`).


A character renders against named rows of colours with the same index layout:

```text
palette team red=#8a2a2a,#c04a3a,... blue=#2a3a8a,...
```

A ramp names a row's slice. `doug sprite FILE --palette blue` renders the blue row, and every
row is exported as its own sheet (`doug export --palette all`).

- Parse in `src/sprite/format.rs`, render through the existing ramp lookup, and document it in
  `docs/sprites.md`.
- Example: four team rows for the hunter's coat (green, crimson, slate, ochre). All of them must
  pass lint (`--palette` on `doug lint` too).
- Done when:
  - `--palette` works in `sprite`, `lint` and `export`;
  - a sheet of the four rows is shown;
  - unit tests cover the parser and a recolour;
  - `regress.sh` passes.

### 9. MMPX 2x upscaling for export (medium, M14, done)

`doug export ... --upscale 2` (and `doug sprite ... --upscale 2`) doubles every frame with MMPX, the
pixel-art-aware 2x scaler (Morgan McGuire and Mara Gagiu, 2021, MIT): each pixel becomes 2x2, and
its rules round off diagonal stairs without adding a single colour. Implement it in
`src/sprite/upscale.rs` from the paper's rules, not from another project's code.

Done when: unit tests show a 1-px diagonal line stays 1 px wide at 2x with no stair, and a frame's
colour set is unchanged; the castellan and the courier at 2x are shown beside a plain 2x
(nearest); `regress.sh` passes.

### 10. The rider on a stag: M14's acceptance (large, M14, done)

A **Kingdom-tier** 24-px rider on an original mount, a stag, painted by `tools/artist/rider.py`
(the way `tools/artist/courier.py` paints the courier): a 2 to 3 frame idle and a 6-frame gallop,
the rider's cloak on a spring. Shown over water (`--water`) by day, dusk and night (`--light`).

Done when: lint (every frame, `--ground #1b1a22`) and `check --motion` pass with speck and speckle
at zero; the gallop's six frames are shown zoomed; the README shows the gallop over water at
night; `regress.sh` passes.

## The Godot bridge (2026-12-23)

Saving a `.char` rewrites the character's scene inside the Godot project in under a second, and
the editor reloads it: sprite, animations, the weapon's hitbox, the body's hurtbox, points and
events, the feet on the ground. The game instances the scene and listens to signals; no script
of the game puts anything together. Doug is already fast (a duelist exports in 0.16 s, a cast of
4 in 0.3 s on 4 cores): the slow part is the way to the game. Measured on 0.2.2 (64d428a).

Phases run in this order: 3, 1, 2, 4, 5, 6, 7 (the origin first, so the scene and its Godot check
are born with it). One phase a branch (`fase-N`), its "Done when" run before the next. The game
side (phase 6) lives in the game's own repository; Doug's tests use its own examples. Godot
version: the game's (4.8), pinned in CI too.

- [x] **Phase 3, origin at the feet.** The `.tres` origin is the drawing box's bottom middle
  (the duelist: 56,92) while its model says `foot=56,68`: placed on the ground it floats 24 px.
  The Aseprite JSON gains a `ground` slice whose pivot is `Model.foot` in the cell (doubled by
  `--upscale 2`; checked with `--fit-top`, `canvas=` and `at=`); `sprite_frames` takes it when
  there, else as before. Done when: the duelist's origin is `Vector2(56.0, 68.0)`, with and
  without `--fit-top`; sprites without a model are unchanged. Done: 56,68 plain, with
  `--fit-top` and `--trim`, 112,136 with `--upscale 2`; every clip's soles end 1 to 2 px under it
  (their outline), where they ended 22 px above the old origin.
- [x] **Phase 1, the character as a ready scene.** `doug export ... --scene` writes
  `BASE.doug.tscn`: a `Node2D` root (`res://addons/doug/doug_character.gd`), an
  `AnimatedSprite2D` (not playing, `centered = false`, offset = -origin), `Hitbox` and `Hurtbox`
  (`Area2D`, one `CollisionPolygon2D` per joint; `--hurt JOINT,...`), `Points` (`Marker2D`s), an
  `AnimationPlayer` (`callback_mode_process` physics, so areas and frames move on the same tick)
  with a discrete track per sprite frame, polygon, point and `disabled` (on only on `hit` frames;
  a frame with no polygon or under 3 corners stays disabled), and a method track calling
  `_doug_event`. Hit-stop goes as `metadata/hitstop`, never frozen by itself. `--scene` implies
  `--format aseprite --godot --hitstop data`, and `job_outputs` knows its outputs (`.png`,
  `.tres`, `.doug.tscn`) from `--scene` alone. With `--scene` every `.tres` written (the side
  sheets `_p`, `_n`, `_fx`, `_mask` too) leaves out points, areas and hulls; without it the
  output is byte-identical. The scene uses the colour sheet; `--packed` keeps its own `.tres` for
  a shader, chosen by the game. `doug godot-init DIR` writes the addon (`DougCharacter`:
  `doug_event(name, clip, frame)`, `play`, `hitstop_ms`), built into the binary.
  `tools/godot/check.sh` (with `GODOT=`) imports a temporary project and compares every clip's
  frame, polygons and points with the JSON. Done when: tests and `regress.sh` pass, `check.sh`
  prints `godot: ok`, and an export without `--scene` is byte-identical to before. Done: the
  duelist (20 clips, 164 frames) and a golem with a hit (2 clips) pass in Godot 4.8; played live,
  the golem's `doug_event("hit", "slam", 8)` fires on tick 39 (its startup is 38) with
  `hitstop_ms` 90; every output without `--scene` (normals, packed, effects, mask, weapon) is the
  same bytes. Found: the duelist's `chest` hurt polygon holds the arm and the sword (phase 4).
- [x] **Phase 2, one command from save to Godot.** A `game hit= hurt= points= hull= ticks=` line
  in the `.char` fills every one of those for `--scene` (a flag written on the line wins).
  `-o` creates its folder. `io::write_atomic` writes a unique `.tmp` and renames it, retrying a
  few times (on Windows the editor or an antivirus may hold the file for a moment).
  `doug build JOBS --watch` re-exports what changed. For a side view the `game` card advises
  `dirs=right` and mirroring in Godot with `scale.x = -1` on the root (never `flip_h`: it would
  leave the areas, points and normals unmirrored). Done when: an export with only the `game` line
  works into a missing folder, and a watch test sees the new `.doug.tscn` in under 1 s,
  byte-identical to a cold export. Done: `export duelist.char --scene -o art/nao/existe/duelist.json`
  with only `game hit=hand.R hurt=head,chest,hips points=foot.L,foot.R,hand.R ticks=60` in the
  file; with `build --watch` running, a new lunge timing saved is in the scene 388 ms later, the
  same bytes as a cold export, and Godot checks it (20 clips). A file saved while a round builds
  starts the next round at once.
- [x] **Phase 4, body and weapon apart; a blow has an active window.** `render::area` gives a
  joint everything under it: the duelist's `chest` reaches the blade's tip. `area_except` stops at
  the hit joints and the other hurt joints (`-JOINT` leaves cape or braid out), written as
  `hurt`/`hurtHulls` per frame. The game's duelist (a copy, in the game) gets `point tip`,
  `event=hit` and `require event hit in lunge`; Doug's own test uses one of its examples. Done
  when: at the lunge's contact the hurt hulls stop short of the blade, `frame_data` is written,
  and `doug check` fails when the hit event is taken away. Done: at the duelist's lunge contact
  the body's polygons end at x 84.3, the blade at 103.2; `frame_data` is 21, 4, 33; check fails
  without the event. The duelist starter itself got the hit (`event=hit`, `point tip`, `require`,
  `game`). Found and fixed: `require` never found a clip with `dirs=`.
- [x] **Phase 5, a versioned contract, tested in Godot on every push.** `FORMAT` and the Doug
  version in the `.tres` and the scene; the addon errors on a newer format ("run doug
  godot-init"); `docs/godot.md` holds the contract (nodes, tracks, units, mirroring by
  `scale.x`); `.github/workflows/ci.yml` runs the tests and `check.sh` on Godot 4.8 headless.
  Done when: CI is green, a renamed `Hitbox` turns it red, and a newer format errors in Godot.
  Done locally: `check.sh` passes on Godot 4.8, says "the scene has no node Hitbox" and exits 1
  for a renamed one (it used to hang: a script error never reached `quit`), and a scene in format
  999 prints "run doug godot-init". On GitHub the first run on main was green in 2.5 minutes:
  225 tests, the duelist and the golem checked in Godot 4.8 on Linux.
- [x] **The plan's checks that were only run by hand, now in `check.sh` and the tests.** The feet
  of every idle clip within 5 px of the origin, with and without `--fit-top` (a foot lifted 10 px
  in the scene is caught); a renamed `Hitbox` fails `check.sh` with "no node Hitbox", in CI too; a
  scene in format 2 (not only 999) makes the addon speak; `render.rs` tests `area_except(chest,
  skip=[hand.R, head])` on the duelist's lunge: no capsule of the blade or the head.
- [ ] **Phase 6 (the game's repository), a playable duel on the scene.** Two duelists from
  `duelist.doug.tscn` (an inherited scene), hit on hurt freezes both by `hitstop_ms`, blade on
  blade in the active window is a parry; a headless test of both. Done when: both cases pass,
  changing the lunge's timing in the `.char` changes the game with `build --watch` running, and
  the game has no script reading `points`, `areas` or `hulls`. Found before starting (2026-12-24),
  the plan written for a new repository meets a game that has grown: its fight core is
  `core/combat_core.gd` (the plan said `nucleo/luta.gd`), it already has fighters, modes and
  headless tests, and it has no `addons/doug/` yet. So the phase is fitted to it: `doug
  godot-init .` in the game, a copy of the duelist (with `event=hit`, `point tip`, `require`,
  `game`) and an `art/JOBS` line exporting it with `--scene`; a fighter inheriting
  `duelist.doug.tscn` driven by the core's states; the rules (hit, block, parry in its frames,
  simultaneous blows and who has the turn) stay in the core, never in the fighter's script; the
  four headless cases of the plan (open hit with freeze, parry 3 frames early, double hit without
  the turn, only one hurt with it), the fourth skipped while the core has no turn. No game script
  reads `metadata/points`, `areas` or `hulls` today. Needs first: Doug on the PATH (below).
- [x] **Doug on the PATH, one installed program.** Phase 6 runs `doug` from the game's folder
  (`doug build art/JOBS --watch`), and the plan takes it as installed. Today `doug` is not on
  the PATH: the agents use the repository's `target/release/doug.exe` and an older copy in
  `%LOCALAPPDATA%\Programs\doug`. Done when: one command builds and installs the current Doug
  where the shell finds it (Windows, and the same idea for Linux and macOS), `doug --version`
  from any folder says the repository's version, the MCP servers point at it, and an update
  replaces it while a server runs it. Done (2026-12-24): dist makes each release (one-line
  installers, archives with sha256, the updater `doug-update`); `doug update` updates the way the
  copy came (the installer's updater; `scoop update doug`; winget's and cargo's line), and a
  command says once a day when a release is out. Tried here: dist's installer from a local server
  into a folder of its own (both programs and the receipt), `doug update` calling the updater, and
  Scoop installing from the manifest `tools/release/scoop.sh` writes (hash checked) with `doug
  update` running `scoop update doug` and renewing the skills. Left: the first release made by
  dist (until then the updater finds no release of its kind and the bucket has no manifest), and
  winget's first version sent by hand.
- [ ] **On crates.io.** The name `doug` there is another project's (2017-2019): `cargo install` takes
  the repository (`--git`) until Doug has a name of its own there.
- [ ] **Homebrew and signed programs.** A Homebrew tap (dist writes the formula), and Windows and
  macOS programs signed so the systems do not warn.
- [ ] **Phase 7 (optional), a pose cache for the edit loop.** Model drawing is 60-70% of an
  export (93-113 ms of the duelist); inside `build --watch` a pose already drawn is not drawn
  again. Done when: changing one duration of the lunge shows `model drawn` under 40 ms, the
  output is byte-identical and `DOUG_FULL=1` regression passes. Left out if the bytes differ.
  How (from the plan): in `model::build`, a key per pose (a hash of the model's text without its
  clip lines and of its included files, `format!("{:?} {}", pose, yaw)` as `export_one` already
  keys poses, `w`, `h` and the ramps' steps); the picture kept before the region chars are chosen
  (that choice still runs over every picture, cached or not, so the order stays the same); on only
  when `share_drawings` > 0, with a memory ceiling (the poses of the last N models); the fixed views
  (show main, front, side, back: 17 ms, each solid drawn alone to count pixels) cached too.
- Next, after the bridge: the packed material (palette, normals, glow) attached to the scene; an
  `AnimatedSprite3D` scene; stages (layers, parallax, `--haze`, `lint tile`) exported for Godot.

## Plan for a full game (from the medieval fighter, 2026-12)

Five reviews (speed, the game's sprite pipeline, bodies and roster, stages and floors, effects and
the Godot side) of a Godot fighting game whose art all comes from Doug. Phases run in order; each
item is a task with a "Done when". Game-side items are listed so the engine work keeps them in view.
Everything in `src/sprite/` stays app-agnostic.

Measured before the plan: a full game art build (120 jobs: 98 `export`, 22 `sprite`) took 114 s
on 16 threads. A model's drawings were the only parallel step; turning drawings into rows (1.1 s),
rendering clips one by one (0.4-0.9 s) and writing the PNG (1.5-2.4 s) ran serially per sheet, and
the PNG writer kept one `usize` per byte of the sheet (0.9-2.1 GB per process). A portrait
(`sprite --view`) drew every clip first (18-37 s at 2x). A palette repeats the whole model render.

### Phase 1: speed (outputs byte-identical)

- [x] PNG deflate keeps a 64K ring of match chains instead of one entry per byte; adler32 takes one
  `%` per 5552 bytes. Drawings become rows without a string per pixel. `doug sprite` without a
  clip draws no clip. Done when: the game's 218 outputs are byte-identical, `regress.sh` passes,
  the full build is about twice as fast.
- [x] A sheet's clips render in parallel (the model's thread pool moved to `src/par.rs`, capped by
  `DOUG_THREADS`). Done: a fighter's 35 clips render in 0.1 s, same bytes. Not yet: `pieces` and
  `held` are still worked out again for each clip.
- [x] One model pose per palette set: `parse_only` keeps a drawn model by its expanded text
  (`share_drawings`), and the colourway goes in after; `--palette all` and `doug build` use it.
  Done: same bytes; a colourway costs its angle sheets and clips, not a new drawing.
- [x] `doug build JOBS [--jobs N]`: the lines are export and sprite commands, run in one process
  with one thread budget, sharing drawn models. Done: the game's 120 jobs (206 files, byte for
  byte the same) take 25.8 s, against 43 s in 4 processes and 114-172 s before this phase.
- [x] The game's build script writes a JOBS file of what changed and calls `doug build` once
  (falling back to one process a sheet with an older Doug). Same bytes on its stage jobs.
- [x] Required clips and events (`require` lines) checked by Doug, not by the game's script
  (the game's art files still to take them up).
- [x] A trimmed, packed atlas: `export --trim` (`spriteSourceSize`, each distinct picture once,
  shelves). Done: the game fighter's 340 frames, 6000x3640 to 1326x1302, rebuilt frame by frame
  from the packed sheet pixel for pixel (colours and normals); the PNG 254 to 90 ms. With
  `--split-fx` too (pieces cut round body and effects; 34 frames rebuilt pixel for pixel). Not
  yet: the game's importer reading it (its own task). The packed sheet is the only
  one allocated: the fighter's export peaks at 133 MB instead of 211 MB.
- [x] Faster PNG (table CRC, bit reversal, matches compared 8 bytes at a time), and
  `render::draw` trying solids nearest first, only those whose ball reaches the row, and
  stopping a ray behind the nearest hit (the winner as before: the nearest, ties to the solid
  written first). Done: the game's three fighters export in 1.0, 1.6 and 2.0 s (were 3.0, 4.7
  and 6.6 s), same bytes. Limbs and blades are tried only near their spine on the picture (one core 1.84 to 1.43 s
  on the fighter, same bytes).
- [x] An incremental build: `doug build` skips a line whose words, read files, Doug and outputs
  are unchanged (`JOBS.done`), `--force` runs all. Done: on the game's jobs an edited character
  runs only its own lines.
- [x] PNG writing on every core: deflate in 1 MiB pieces primed with the window before. Done: the
  fighter's sheet 235 to 46 ms, the same pixels.
- [ ] A render seam: the per-frame drawing behind one interface working on independent batches,
  so an optional GPU path can join later without a dependency in the default build.

### Phase 2: game sprites that are easy to make

- [x] Hit areas from the weapon's own shape, per frame: `export --areas hand.R` gives capsules
  of everything a joint carries (the game's roadmap 3.1 asks for "the hit area taken from the
  weapon's mesh, per frame"). Done: the fighter's swords and boots, checked drawn over the frames.
  A `point` on a blade follows the small turn that evens a straight blade's steps, as the areas
  do, so a tip point is the drawn tip (it was up to 0.7 px off).
- [x] A silhouette view: `doug sprite --silhouette` fills the figure black (the game's phase 0
  silhouette test). Done: today's four fighters side by side read apart.
- [x] A colour budget: `require colours N` fails `doug check` over N colours, naming the nearest
  pairs (the game's 3.1: an indexed palette of 16 to 24); `export --colours N` merges them. Done:
  the fighter from 40 to 24 reads the same, at 16 its skirt is still blue (hue weighed 3 times).
- [x] Normals from the 3D render: a model's `export --normals` takes the body's normals from its
  solids (the game's 4.1: "normal map from Doug's 3D render, never from the colour"). Done: the
  fighter's helm reads round and its limbs as cylinders. Not yet: `doug sprite --normals` (a still)
  and the effects keep the estimate. The game's "brilho" mask is glow (embers, candles, eyes), in
  the packed sheet below.
- [x] Hit polygons: `export --areas hand.R --hull 8` writes each area as one convex polygon of at
  most 8 corners (the game's 3.1 hitbox). Done: drawn over the fighter's light, both blades
  covered tip to grip; a test checks a blade's capsule lies wholly inside its 8 corners.
- [x] A weapon mask: `export --mask hand.R,hand.L` writes `OUT_mask.png` in the sheet's layout,
  white where the frame shows what the joints carry (the game's 2.1 telegraph). Done: the
  fighter's light and heavy, trimmed with hit-stop as data, both blades and gloves marked, no
  mask pixel off the drawing. Not yet: the mask in the packed sheet's alpha (3.1).
- [x] The weapon in its own atlas (the game's F5): `export --mask JOINT,... --weapon` writes
  `OUT_weapon.png` and its JSON, trimmed by itself, what the joints carry as seen and the outline
  round it. Done: the fighter's 340 frames, the weapon atlas 580x584 beside the body's 1078x1029;
  drawn in Godot over the body exported with `weapon=0` and the effects sheet, 0.51% of the drawn
  pixels differ from the whole frame (4.5% before the outline went with the weapon), the rest the
  weapon's shading on the body near it.
- [x] The packed sheet: `export --packed` writes the game's F5 texture (red the palette index 1 to
  31, green and blue the normal x right and y down, alpha 255 less the shine) and its 32-wide
  palette, laid out as the colour sheet. Done: the fighter at `--colours 24 --trim`, 633719 drawn
  pixels, each one's palette colour and normal equal to the colour and normal sheets'; relit from
  the left and the right it lights the side that faces the light. Shine in grey steps: done, a
  `glow` colour shines by its lightness against the lightest (the game's torch: four steps, its
  pale core full, its dark rim at 152). The weapon in its own atlas: done, `--weapon` below. Skins: `--skins` adds a palette
  row each (done: the fighter's `dusk`, with no cut each colour is one colour of the skin; cut to 24
  the plume shares the helm's white, and the export names that index). Found: weighing the skins
  in the colour cut (two colours as far as in their farthest skin) put the wrong hue on a third of
  the pixels it had (22802 against 67631) but the wrong lightness on 30% of the body: kept out.
- [x] `doug export --godot`: a `SpriteFrames` `.tres` with a trimmed, deduplicated atlas,
  durations, loop flags, events and an origin. Done: Godot 4.8 loads the fighter's (27 clips) and
  the torch's, and against the game's own `build_frames.gd` run on the untrimmed sheet every one
  of the 321 frames is the same picture (premultiplied), with the same durations, loops and event
  frames. Found: the origin was the drawing's bottom middle, not the foot; now a model's
  `foot=` (the Godot bridge, phase 3). Points, areas and hulls go in its metadata, and the packed, normal,
  mask and effects sheets get a resource each: in Godot their frames cover the colour sheet's
  pixel for pixel (93117 drawn pixels of three clips), and the heavy's hulls read from the
  resource sit over both blades.
- [x] Hit-stop as data: `doug export --hitstop data` leaves the hold out and writes `hitstop`
  on the hitting frame. Done (Doug side): a heavy's sheet is 854 ms with `"hitstop": 90` on its
  hitting frame, instead of 944 ms with the hold drawn; the default output is unchanged.
- [ ] The game asks for `--hitstop data` and freezes from `hitstop` only on contact (its own
  freeze in `impact.gd` then replaces the drawn hold).
- [x] Per-frame named points: `point NAME JOINT X,Y,Z` in a model, `export --points` in the
  Aseprite JSON (cell pixels, the frame's final pose). Done: the game fighter's heavy with its two
  blade tips, a foot and the head marked on the sheet, every mark on its place through the swing
  and the smear. Not yet: the Godot export (no Godot export yet), hurtbox shapes (boxes per
  solid), points of grid sprites (bones).
- [x] `require clips ...` / `require event NAME in CLIPS` lines that `doug check` fails on (with
  or without `--motion`), each missing clip or event named.
- [x] Detached parts: `fly JOINT POINT [on=JOINT] [turn=...]` in a stance, the joint and what
  it carries off the body. Done: the swallow throws a sword on its own joint, which leaves the
  hand, tumbles in three keys and lies on the ground. Found: a flight is straight from key to key,
  so an arc or a spin takes a key every 90 to 120 degrees; a `spin=` and an arc from two keys
  (a throw's speed and gravity) would make it one line.
- [ ] Move and reaction templates with timing targets (`contact=80ms`, lead-in from the guard)
  and clip libraries retargeted by joint names, so a new fighter gets its moves from a library
  plus overrides. Done: reactions, `doug:biped` and `doug:biped-clips` (run, hurt, recoil,
  guardbreak, dazed, juggle, fall on the back, getup, die on the face) from the body's `ready`,
  sized by `h`, the yaw an include parameter. Missing: charge hold, a boss's phase change, and
  attacks; timing targets. Found: a stance from `ready` keeps the hands' grip, so a lying
  body holds its sword where the guard held it.
- [ ] File composition: `include`, stance and clip inheritance across files, shared `lint allow`.
- [x] The full export: the heavy fighter with every side sheet in 2.05 s instead of 3.8 s, the
  same bytes (its 29 files and the medium fighter's 17 compared). Found: `--split-fx` copied the
  whole sprite once a clip (0.4 s); normals and masks traced each frame apart, two or three times
  for a weapon; every side sheet packed the sheet again (0.13 s each). Left: drawing the model
  (0.55 s) and the 314 traces (0.25 s) are most of what remains.
- [x] The cards cover the language: a test fails on any line, setting or option on no card; a `game`
  card; the skill's task table, `reference/game.md` and two scripts for a cast. Done: 7 lines, 19
  settings and 21 options had been on no card (the MCP's agents never saw `build`, `breathe=`,
  `--godot`); all are on one now.
- [x] A contact sheet of every clip with durations, event and hit-stop frames marked: `doug
  contact`. Done: the light fighter's light, heavy, kick and dazed on one sheet in 0.27 s, the
  hits framed and their stops (40, 90, 40 ms) read off it.

### Phase 2b: fluid motion (body, cloth and weapons)

Movement reads stiff, and the causes are in the engine: `Pose::blend` (`src/model/pose.rs`)
moves every joint with one shared ease, so hips, arm, hand and blade start and stop together; the
default `in-out` ease stops at every key, and `ease=spline` reaches model stances as linear; blades
are welded to the hand and every `loose` joint swings on one fixed spring (2.4 Hz); a first key with
`tween=` tweens from itself (0 px changed); held frames change nothing; feet pin only within 1
unit, so they slide. Technique numbers: a sword attack is about 100/50/50/50/100/50 ms, a spear
200/50/50/50/150/50, a hammer 250/50/50/50/300/100 (follow-through held longest, one smear frame);
hit-stop grows with the blow, 40-110 ms for light hits and 120-200 ms for heavy ones; joints break
in sequence (shoulder, elbow, wrist). Each item ends with a `look` sheet and a GIF looked at.

- [x] Overlap down the chain: `overlap=N` on a clip (a percent of the move each joint waits
  behind its parent, `Pose::blend_down`). Done: the game fighter's heavy at 25 shows the blades
  dragging behind the body on the rise and the recovery, the keys unchanged, `torn` 0. Not yet:
  a `check --motion` "lockstep" metric, and per-joint lag (a heavier blade lagging more).
- [x] Flowing keys: `ease=spline` blends model joints through the keys before and after
  (quaternion spline, `Pose::flow`). Done: the game fighter's heavy rise and recovery bend into
  arcs, `torn` 0. Found: a walk of 8 keys with `tween=2` changes under a pixel (keys too close,
  feet pinned), so arcs pay on long tweens. Not yet: a `flow` default and the "stops" metric.
- [x] Overshoot and settle: `ease=back`, `settle=MS` (a frame past the key and the key again,
  after its hit-stop). Done: the game fighter's heavy with `settle=80` overshoots 2 px past the
  contact, pops unchanged (9), `torn` 0. Not yet: the default on contact and recovery (it would
  change every clip's bytes; it belongs with the weight presets).
- [x] Springs on any joint: `spring=F,Z` on `joint` lines (with `loose=`), the fixed spring now
  the default. Done: the game fighter's hands at `loose=.5 spring=3,.4` and `loose=.4
  spring=5,.5` part the two blades on the rise, the contact and the recovery, `torn` 0, pops 9.
  Found: past about 5 swings a second a 60 ms frame hides the lag. Not yet: the response term
  (`r`, anticipation) and a spring that keeps a blade's direction instead of a point's.
- [x] Life on holds: `breathe=JOINT[,MS[,PX]]` on a model's clip, and `dead` in `check --motion`.
  Done: the light fighter's 675 ms idle with `breathe=chest` plays three rounds (2025 ms), the
  chest and helm 1 px up halfway, the plume swinging after; `torn` 0, `wrap` 0.31. Found: the
  game's fighters hold one picture over 100 ms in many blows (the heavy's `execute` 510 ms,
  `throw` 340), most of them held wind-ups and recoveries, so `dead` is a measure, not a fault.
- [x] Weight presets: `weight=light|medium|heavy` on a clip sets overlap, settle after hit-stop
  and an `ease=back` recovery. Done: the game fighter's heavy with `weight=heavy` alone drags its
  blades, settles after the contact and lands softly (pops 10, allowed for a leap; `torn` 0).
  Found: a settle kicks the loose skirt, which still swings on the recovery (2 pops of 1 to 3 px).
- [x] Hit-stop from the weight: `frame impact` takes the clip's weight's hit-stop and shake
  (light 50 ms, medium 70 ms and 1 px, heavy 100 ms and 2 px). Done: the light fighter's heavy
  with `weight=heavy` and `frame impact` in place of `hitstop=90 shake=1` exports
  `"hitstop": 100` on its hitting frame and the heavy settle after it.
- [x] Times from the weight and frame data: `frame anticipation|hold|recovery` take 100/167/250 and
  67/100/150 ms by weight; `check --motion`, `contact` and the `.tres` give each blow's startup,
  active and recovery at 60 a second. Done: the light fighter's 10 blows match, frame for frame,
  what the game's `migrate_moves.gd` `_timing` works out (6/6/9 for its light, 21/7/23 its heavy).
  Left for the game: its `pace` (a move played faster than drawn) and `throw`/`take` windows.
- [x] Even cadence: `export --ticks 60` puts every frame on whole ticks. Done: the fighting game's
  top-down light fighter, played as Godot plays it, has every drawing for the ticks written
  (without, 8 of its heavy's 33 were a tick long or short), its walk 2 ticks a drawing, its frame
  data unchanged. Found: a loop whose frames rounded one by one would change its length by more
  than a tenth (a dash of 29 ms frames) keeps the uneven ticks; and a clip the game plays at
  another `speed_scale` (a walk at the stick's speed) is off the ticks again.
- [x] Seams between clips: `seam A B` makes `A>B`, the in-betweens from A's end to B's start.
  Done: on the top-down light fighter, walk>light, dash>light, idle>block and block>idle turn
  the cut into three drawings of a move. Found: a loop cut in the middle (a walk on its third
  frame) still jumps, since the seam leaves from the loop's last frame; a seam from each of a
  loop's keys, or the game waiting for the nearest one, would close it. The game plays it only
  once its `play()` looks for `A>B` first.
- [ ] Weight presets, next: `style=brute|nimble` on a model, spring stiffness from the weight.
- [x] Stepping feet: `clip ... steps` lifts a planted foot that two stances put 1 to 24 units
  apart, in an arc, instead of letting it drag (measured with `--points`: the heavy's recovery
  dragged a foot 16 px and 1 px into the ground; now it steps, 3 px up).
- [ ] Planted feet and weight shift, the rest: a foot that should not move held (the light's back
  foot slides 2 px, under a unit, between its stances), `shift=auto` putting the hips over the
  support foot. The "slide" metric is measured (`check --motion`); a fault once tuned on clips.
- [ ] Impact frames, the rest: `frame impact` has the weight's hit-stop and shake (above); not yet
  a squash, an optional flash, and one generated in-between when the trunk jumps more than 12 px
  (found: a smash's contact jumps 23 px on purpose, so it should be asked for, not automatic).
- [x] A first key's `tween` starts from rest or the guard: `clip ... from=STANCE` (same frame
  count, so a game's frame indexes hold). Not a warning: the game's fighter writes
  `frame 35 tween=2` first in 10 clips, and a note on every check would be noise.
- [ ] `check --motion` gains lockstep, stops, dead hold, slide and hand-path straightness, made
  gates once tuned.

### Phase 3: bodies, roster and bosses

- [x] Solids that follow the skeleton: done by `build` (below) instead of a new way to write
  solids: a file renders as before, and a longer thigh (`build shin.L long=`) moves the boot.
- [x] Builds: `build JOINT long= wide= thick=` reshapes a model with its solids following (a
  point moves with its joint, or along the bone toward the nearest child). Done: the light
  fighter 80 px tall at rest, 89 with legs 1.2 and neck 1.12 times as long, 75 stocky (legs .85,
  hips and shoulders 1.3 wide, trunk 1.25 thick), feet on the ground in each; `check --motion`
  finds what it found before (6). Found: a stance's reach to a fixed point stays where it was,
  so a taller body's hands drop to it (the feet are fine: the body lifts over them).
- [ ] Builds, next: named presets over a skeleton's usual joints (`height= shoulders= belly=
  age= posture=`).
- [x] Model parts: `part NAME` ... `end part`, `use NAME on=JOINT [at=] [scale=] [mirror]`, and
  `include FILE` inside a model. Done: the light fighter's sallet written as a part round its head
  joint and worn by the medium fighter in place of its beak mask, and a kettle hat at scale 1 and
  1.25, each swap one line; a used part draws the same as its solids written out by hand.
- [ ] A library of parts that ships with Doug (helms, hoods, pauldrons, capes, shields, hair,
  weapons). Done when: a guard is about 25 lines of `use`. Found: cloth (`y=`, `at=`) is not moved
  by `use`; write a cape on the body.
- [x] Targets relative to the body: `reach hand.R chest+9,9,20`, `reach foot.L foot.L+0,0,10`.
  Done: the light fighter's guard written so renders the very same pixels; on its tall build
  (legs 1.2, neck 1.12) the guard keeps its raised sword, where the fixed points dropped the
  hands. An offset is kept as written, not scaled with the build.
- [x] A quadruped skeleton with shared clips: `include doug:quadruped` and
  `doug:quadruped-clips` (idle, walk, bite, pounce, hurt, die), `doug new beast`. Done: a wolf, a
  boar (legs .7, body 1.3) and a stag (legs 1.7, neck 1.5) from the same clips, nothing failing in
  `make` or `check --motion`. Found: a stance's `move` is not scaled by a build, so the stag
  kneels in `down` where the wolf lies; a `move` from the ground (`move hips to=ground`) would
  lay any build down.
- [x] Seeded variation: `make --each ... --pick N --seed S`. Done: the medium fighter with a helm
  slot (`use ${helm} on=head scale=${hs}`), 4 mixes of helm and size: `--pick 3 --seed 5` made the
  same three twice. Not yet: a build (height, shoulders) to vary, below.
- [ ] A context layer as data and a tool (faction, role, rank, region map to parts, palette,
  gear and motion), outside `src/sprite/`.
- [ ] Auto-canvas (crop to the clips' bounds, anchor in the sheet data); repeated limb chains
  for many-legged bosses; phase variants.
- [ ] Quality: tones held across in-betweens (no boil on near-still frames), a blade material
  (ramp, rim, outline), shaped cloth folds instead of stripes.

### Phase 4: stages, floors and effects

- [ ] Side-view stage scenes: `layer NAME FILE depth=D y=Y [loop]`, written as one PNG per layer
  and a `stage.json` (size, offset, scroll factor, loop width).
- [ ] `--haze #c:amount[:dither]`: colours mixed toward a colour in Oklab, snapped to the
  drawing's ramps (atmospheric depth).
- [ ] `lint tile`: seams checked with wraparound.
- [ ] Ambient loops (banners, mist, embers, rain), light shafts, time-of-day palettes per stage.
- [ ] Effects with their own timing: impact flash, slash sparks by angle, block versus flesh
  sparks, blood sprays, landing and dash dust, special charge and aura, weapon trails as their
  own layer.

## Milestones, in order

### M10: animate like an animator (key poses, then in-betweens), done

What the references share: strong key poses first, in-betweens only next to the keys (Dead
Cells); new frames are edits of the previous one (Blasphemous); impact sold by timing and effects.
Today the body barely moves in an attack and turned limbs carry their light with them.

- [x] **Pose sheets for body parts** (`angles=N light=key` on a limb bone; drawn `pose` blocks), like the weapons' angle sheets: a limb (arm, forearm, leg)
  gets drawn entries per angle or per named pose, redrawn with its light kept from the key side;
  `pose` and `reach` snap to them. Fixes "an arm raised overhead is lit from below" and the
  speckle on small turns; makes 1-pixel arms read at an angle.
- [x] **Key-pose presets**: `anticipation`, `hold`, `contact`, `recovery`, `squash`, `stretch`
  as named frame kinds with default timing (strike about 33 / 67 / 167 ms; smear about 100 ms).
- [x] **`hitstop=MS`** on a contact frame, and **`afterimage`** (earlier frames as fading copies)
  as an alternative to `smear`.
- [x] **Ease next to the keys** as the default in-between spacing (`in-out` for a key with no
  `ease=` or kind); `ease=spline tension=`.
- [x] **Spring followers** in milliseconds: `follow cape to=body f=1.2 z=0.25` (one overshoot,
  80 to 120 ms lag), following bones and turns (bone spring followers swing their angle about their
  pinned pivot; group spring followers track their attachment point through bone turns and `turn`).
  Replaces frame lag; fixes tearing on hops.
- [x] **Frames edited from the previous frame**: a `frame ... from=previous` that changes only the
  named parts, so clusters stay put (no boil).
- [x] **`doug check --motion`** (a report; not yet a gate): no-pop (trunk box width change 4 px, height 3 px at most per
  step, eye jump 4 px, a prop appearing 5 px), idle never still more than about 333 ms, cadence
  (no alternating holds of n and n+1 frames, n up to 5), loops close to the byte.
- [x] Two-bone IK gets joint limits (`limit=A0,A1` on a bone); `reach ... to=BONE` eases; tweens
  ease items (points, radii, angles of the same kind of item in the key before).
- Acceptance (done: `castellan.char` attack, `hunter.char`): the castellan's attack redone with the body leading (hips, shoulders, then the
  halberd), a hit-stop and dust; and a **Symphony of the Night tier** subject: a 48-px scholar
  hunter in a long split coat with a rapier, a dash with afterimages and a thrust with a held
  contact frame.

### M11: material, detail and faces (the Blasphemous tier)

- [x] **Material passes**: metal with sharp specular and a reflected dark band, cloth folds as
  shaped clusters (not stripes), skin, wood grain. (Done: **rim light**, `pass rim`; the pilgrim's
  folds as shaped clusters; the castellan's plate on a wider ramp; the blade's reflected band and
  `wood_haft`'s grain, task 5. Not yet: a top catch light on plate, `side=top ramps=plate`, still
  speckles the castellan's posed frames; grain does not survive a 2-px haft's diagonals, so the
  monk's staff is plain.)
- [x] **Selective anti-aliasing**: `pass aa`, one intermediate tone from the neighbours' ramps at
  each stair's elbow of the line (no new colour).
- [x] **Faces at 24 to 32 px and up**: eye 1x2 a little below the middle, hair two steps darker
  than skin, nose bump for direction, hands 3 px at least; templates for them. (Done: `paint_face`,
  used by the hunter, the friar and the monk; the pilgrim's profile in the hood stays by hand.)
- [x] Lint: head size (7x7 at least), contrast with a given background, black-fill silhouette at
  1x (task 7). Not yet: the palette budget per row (M12).
- Acceptance (done: the castellan and the pilgrim upgraded; `friar.char`): the castellan and the
  pilgrim upgraded (folds, metal, a face for the pilgrim); and a **Blasphemous tier** subject:
  `examples/artist/friar.char`, a 64-px bell-warden friar swinging a great bronze bell on a chain,
  20 frames, long anticipation, hit-stop, dust/spark/ring effects, and a kneeling idle.

### M12: palettes (the Final Fantasy Tactics and Dead Cells approach), done

- [x] **Palette rows**: team, element or cursed variants are rows, not new art (task 8: `palette
  NAME RAMP=...`, `--palette`). Not yet: a row as an indexed table of 16 colours or fewer.
- [x] **Gradient maps**: `--gradient #c0,...|gen=#base[:steps]` recolours a sprite by its Oklab
  lightness through a ramp (a biome, a mood, a statue, a curse); ink and `glow` stay as drawn.
  `--mirror` flips the facing.
- [x] Lint: `lint --palette all` checks every row (its colour budget, its ramps); a ramp's hue must
  turn one way; rows keep their layout (a row's step counts must match, checked at parse).
- [x] **The lantern warden** (`examples/artist/warden.char`, tactics tier): 32 px, front and back
  diagonal facings mirrored to four (`--mirror`), four team rows of the `tabard` ramp, walk, cast
  and hit; the lantern `steady` and its pane `glow`. Lint (every team, every frame) leaves one
  warning, the 5-px face under the hat's brim, the tactics tier's norm; check --motion passes.
- Acceptance: a **Final Fantasy Tactics tier** 32-px lantern-warden unit, two facings mirrored to
  four, four team rows that all stay legible; walk, cast, hit.

### M13: effects and light (Dead Cells, Katana ZERO, Sea of Stars, Kingdom)

- [x] **An effects layer**, exported apart: `doug export --format aseprite --split-fx` writes the
  body (no smears, effects or afterimages) to `OUT.png` and the effects alone to `OUT_fx.png`,
  frame for frame. Not yet: effects with their own timing and palette.
- [x] **Normal maps per frame** (`src/sprite/light.rs`): a height from the distance to the
  silhouette's edge plus a smaller one from the distance to another material, its slope the
  normal; worked out from every finished frame (turned weapons and smears included). `--normals`
  on `sprite`, and on `export --format aseprite` as `OUT_n.png` (OpenGL convention, green up).
  Not yet: hand hints per region.
- [x] **Light preview**: `--light day|dusk|night|all`, N.L in four bands, glints and sparks left
  unlit. Glowing colours: `glow #c ...` (the courier's tip, the warden's lantern, the knight's eye).
- [x] **Rim colour and neon pass**: a light may carry a rim, the outer pixel on the side away from
  it (top and sides, never the soles) mixed toward the rim colour; `--light neon` (a magenta sign
  low on the right, a cyan rim, deep violet shade) and `--rim #rrggbb` for any light. Glowing
  colours light their neighbourhood in the dark, by the size of the glow
  (`docs/media/neon.png`).
- [x] **The night courier** (`examples/artist/courier.char`, Katana ZERO tier): 36 px, a shock
  baton (32 of 32 angles faithful), idle, dash with afterimages, a slash with one frame of contact
  (smear, burst, hit-stop) and a roll (the body tucked and turned in quarter-turns; its motion and
  props faults allowed with a reason). Lint and check pass.
- [x] **The ember monk** (`examples/artist/monk.char`, Sea of Stars tier): 40 px, a quarterstaff
  (32 of 32 angles faithful), three drawings (side, front, back) and a turnaround clip, a combat
  idle, hurt, and an attack whose contact frame flashes with a burst and a ring; relit at day,
  dusk and night (`docs/media/monk_light.png`). Lint and check pass.
- Acceptance: a **Katana ZERO tier** 36-px courier with an electric baton (dash, one-frame slash
  arc, roll; readable at quarter speed); a **Sea of Stars tier** 40-px monk with a quarterstaff
  (idle turnaround front / side / back first, combat idle, hurt, an attack whose contact frame is
  a clear timing cue), relit at day and night.

### M14: scenes and speed of work

- [x] **`doug watch`**: re-render on save, live preview.
- [x] **Scenes** (`src/scene.rs`, `doug scene`): characters and scenery on one picture, playing on one
  clock, with depth, shadows and lamps; `examples/scene/` is a duel with an enemy and a set of ruins.
  Blows leave effects (`effect`) and shake the picture (`shake`). Not yet: a camera that follows, a
  thing in front of a lamp that shades the ground behind it.
- [x] **Batch rendering**: `--every-clip`, used by `regress.sh` for the Vults clips.
- [x] **Reflection preview** (`src/sprite/water.rs`): `doug sprite --water [#rrggbb]` mirrors the
  drawing or every clip frame about its feet into a strip of water, the rows shifted by a long
  ripple that moves frame to frame, fading toward the water, with dashed glint lines. A clip keeps
  one waterline. Goes with `--light`.
- [x] **MMPX 2x upscaling** (`src/sprite/upscale.rs`): `--upscale 2` on `sprite` and `export
  --format aseprite` (normals and the effects sheet too); diagonals move a pixel a row instead of
  in 2x2 stairs, no colour added (task 9).
- [x] **The wayfarer on a stag** (`examples/artist/rider.char`, Kingdom tier, task 10): 26 px with
  the antlers, four leg bones, a 3-beat idle and a 6-beat bounding gallop, the cloak on a spring;
  shown over water by day and night in the README. Speck and speckle zero in every frame; lint
  and check --motion pass.
- Acceptance: a **Kingdom tier** 24-px rider on an original mount (a stag), a 2 to 3 frame idle
  and a 6-frame gallop, shown over water with its reflection at day, dusk and night; speck and
  speckle at zero.

### M15: 3D front end (the Dead Cells tier)

- [x] A model posed and turned in 3D, rendered at final size with no anti-aliasing into a region
  grid (one char per material and tone), finished by the same style passes: the `model` block
  (`src/model/`, written new; nothing came from `doug-legacy`).
- [x] `boil` passes on every rendered clip; per-frame pixel overrides are the frame's `set` and
  `over` lines. `pop` passes, except clips that lunge on purpose (`lint allow motion`: the
  alchemist's combo, the golem's slam).
- [x] 4 or 8 directions in one sheet: `dirs=` on a clip draws it from every side, its effects placed on
  the model (`on=`).
- Acceptance: a **Dead Cells tier** 50-px hooded alchemist with twin daggers, a fast three-hit
  combo of key poses eased next to the keys, normal map per frame.

### M16: easy to create with

- [x] `doug make`: picture, clips and a list of what to fix in one command; `doug spec`: the
  language on cards inside the program; starters without the repository.
- [x] Batches of variants from one file (`variant`, `--variant all`, `--each`; colourways, sizes with
  `scale=`, parts with `when=`) and an MCP server (`doug mcp`) that returns the picture and the report.
- [x] What a fresh agent tripped on while making a character over `doug mcp` (it made one in 6 makes):
  `jaggies` and `pillow` do not name the solid at fault, and nothing tells of a solid that is hidden
  in every view or of eyes narrowed to 1 px by a turned view. Now `make` names the solids, and
  `hidden` and `narrow` are checks.
- [x] The skill rebuilt round models and `doug make`, with creatures, scenery and effects;
  installers for Windows, Linux and macOS. Done when a fresh agent makes a character with them:
  one made a hermit crab in a teapot, idle and attack, in 5 makes, with the skill alone.
- [x] Models: drawn faces, locks of hair, pleats that open to the hem, loose joints that swing by
  themselves (`duelist`), and a hero's whole set from 4 sides, level and from above; even blade
  slopes, even silhouette steps, steady loops.
- [x] One command to connect an agent (`doug setup claude`), the skill inside the program, and an MCP
  server that is enough by itself (edits, scenes, reading, ready requests).
- [x] Antigravity connected the same way: `doug setup agy` writes the skill to
  `~/.gemini/config/skills/doug-sprites` and runs `agy mcp add` (which adds or updates, so a run
  after an update moves the server to the new program); `.agents/skills.json` loads the skill in a
  Doug checkout. Setup now writes the skill's files whole and removes files an older skill left,
  and `doug setup claude` moves its server to a new program path. Not yet: a test that runs `agy`.
- [x] The installers and the release workflow: each archive is installed and draws a golem on Windows,
  Linux and macOS (Apple chip) before the draft release is made.
- [x] The live page (`doug live`, `doug_live`): follows the agent from the first sketch, plays and steps
  clips, compares versions and goes back to one, and takes notes on a painted area, over one frame or
  several, that reach the agent with the solids and materials in it.
- [x] `doug look` (`doug_look`): an agent goes through a clip up close, with rulers and what moved. On the
  friar's old attack it shows the torso moving and the skirt standing still, which `look.png` hid.
- [ ] A tile is not checked for its seams: `lint allow tile` only leaves out what does not concern it.
- [ ] What an agent finds with `doug look` is not marked on the live page for the user.
- [ ] The live page shows a file as it is written: no choice of slots, `palette` or `variant` yet. Its
  words are English only. A scene's checks are not listed.
- [ ] A note waits until the agent draws or reads it: an MCP server cannot wake an idle agent.
- [ ] The Intel macOS program is built but never run, and no program is signed.

## Open points (not yet assigned)

- [ ] Angle sheets redraw straight items drawn along a pixel axis; slanted or curved weapons are
  turned with cleanEdge and want approved `angle` blocks. `turn` operations and `piece` items
  (the converted warriors) do not use sheets.
- [x] The skill was followed by the agent that wrote it, not by a fresh agent (done in M16).
- [x] The skill's idle recipe (`reference/motion.md`, the starter goblin and the imp) holds a pose
  for 700 ms, which `doug lint --clips` now fails as `still` (and a belly pixel boils as the chest
  moves): rewritten as 300 ms / 150 ms beats with `head` lifted before `chest`, gated in
  `tools/doug/skill_check.sh`.
- [ ] App sheet export does not make the app's `takeoff`/`land`, `small` sheet or `bird`.
- [ ] `doug import` gives flat pictures per frame; recovering regions and a rig from a sheet is not
  done. Doug does not read Aseprite files.
- [ ] The part library has one body; more builds (a brute 40x48, a slim robe) would make new
  warriors less alike. Parts do not scale with the `size` slot. Heads cut from other warriors
  join at the neck by eye.
- [x] Turned `piece` items are nearest-pixel (as the app draws them): `smooth` on the `piece` line
  turns them with clean edges, the default unchanged. Not yet: a small open head (the
  astromancer's staff tip) loses its symmetry a few degrees off upright.
- [ ] The converted `fly` clips carry the app's bird as dots; a rig for it would make them small.

## Ideas

- A `dither` style pass (ordered, off by default), for seams of 6 px or less only.
- Quadruped and bird templates.
