# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[SemVer](https://semver.org/).

## [Unreleased]

## [0.3.0] - 2026-12-24

### Added (install and update)

- One-line installers on every release (`doug-installer.ps1`, `doug-installer.sh`), made by
  [dist](https://github.com/axodotdev/cargo-dist) with the archives (Windows, Linux x86_64 musl and
  ARM, macOS on both chips), a `.sha256` for each, and the updater `doug-update`. The installer
  puts both in `~/.local/bin` and on the PATH.
- `doug update`: installs a newer release the way this copy came. Installed by the installer, it
  runs `doug-update` (the running program can be replaced) and writes the new skill where one was
  installed; by Scoop, `scoop update doug`; by winget or cargo, it says their line, as they own
  the program. `--check` only asks. Once a day a command typed by hand asks GitHub in the
  background and the next one says when a newer release is out; never in a checkout's build, never
  in the MCP server, never with `DOUG_NO_UPDATE_CHECK=1`.
- `doug setup skills`: this program's skill over the ones already installed (Claude Code,
  Antigravity).
- Scoop: `scoop bucket add doug https://github.com/rogeriojunior31/doug`, `scoop install doug`; the
  manifest (`bucket/doug.json`) is written by each release. winget: each release opens its pull
  request to `microsoft/winget-pkgs` (`rogeriojunior31.Doug`). cargo: `cargo install --git
  https://github.com/rogeriojunior31/doug --locked`.

### Removed

- `install.ps1`, `install.sh` and `.github/release-notes.md`: the installers of each release and
  `cargo install` take their place; dist writes the release's text from this file.

### Added (the Godot bridge, the plan's last checks)

- `tools/godot/check.sh` also checks what was only checked by hand: in every idle clip the
  duelist's feet stand within 5 px of the scene's origin, with and without `--fit-top 10`; a
  scene with a renamed `Hitbox` fails the check (so CI shows it red); a scene in format 2 makes
  the addon say "run doug godot-init". A test in `src/model/render.rs`: in every frame of the
  duelist's lunge, the chest less the sword hand and the head holds none of their capsules.

### Added (the Godot bridge, phase 5)

- Every Godot resource and scene says its format and Doug: `metadata/doug_format` (1) and
  `metadata/doug_version`. The runtime script reports a scene newer than itself ("run doug
  godot-init"). `docs/godot.md` is the contract: nodes, tracks, units; changing what one means
  raises the format.
- `.github/workflows/ci.yml`: on every push and pull request, the unit tests and the scenes
  checked in Godot 4.8 headless (`tools/godot/check.sh`, which now ends on a missing node instead
  of hanging, and gives every Godot call a time limit).

### Added (the Godot bridge, phase 4)

- `--hurt JOINT,...` gives the body apart from the weapon: each hurt joint without what the hit
  joints and the other hurt joints carry (`-NAME` leaves a joint out, a cape say), as `hurt` and
  `hurtHulls` in the JSON and the scene's Hurtbox. At the duelist's lunge contact the body ends at
  x 84 and the blade at 103; the chest's polygon used to reach the blade's tip.
- The duelist starter's lunge lands: `event=hit` on its contact frame, `point tip` on the blade,
  `require event hit in lunge` and a `game` line, so `doug export duelist.char --scene` is a ready
  fighter (frame data 21, 4, 33 at 60 a second).

### Fixed

- `require ... in CLIP` with a clip seen from several sides (`dirs=`) looked for a clip of that
  very name and never found it; it now asks it of every way (`lunge-right`, `lunge-left`, ...).

### Added (Antigravity setup)

- `doug setup agy`: installs `skills/doug-sprites` into `~/.gemini/config/skills/doug-sprites` and
  adds the MCP server via `agy mcp add` (and `doug setup` lists it).
- `doug setup claude|agy` writes skill files atomically and removes stale files and empty folders
  left by older versions; `doug setup claude` also updates the registered MCP command path when it
  changed (instead of leaving an older path behind).
- `.agents/skills.json`: Antigravity (`agy`) discovers `skills/doug-sprites` automatically when
  opening this repository.
- Documented Antigravity skill and MCP setup in `README.md`, `docs/getting-started.md`,
  `docs/sprites.md` and `skills/doug-sprites/SKILL.md`.

### Added (the Godot bridge, phase 2)

- `game hit=JOINT,... hurt=JOINT,... points=NAME,... hull=N ticks=HZ`: what `--scene` reads when
  its command line does not say it, so a game's job is `export FILE.char --scene -o art/NAME.json`.
- `doug build JOBS --watch`: builds again on every save of a file a job reads or writes. The
  duelist's scene is rewritten 0.4 s after its `.char` is saved, the same bytes as a cold export.
- Every file Doug writes goes in whole (a temporary file renamed over it, retried for a moment on
  Windows), so Godot never reads half a sheet; a missing `-o` folder is made.

### Added (the Godot bridge, phase 1)

- `doug export --scene [--hurt JOINT,...]`: a ready Godot scene `OUT.doug.tscn` beside the
  `.tres`: the sprite, `Hitbox` polygons (`--areas`, on only on `hit` frames), `Hurtbox` polygons
  (`--hurt`), `Points` and an AnimationPlayer a clip on the physics tick, with a method track for
  the events. The game instances it, calls `play(clip)` and listens to `doug_event`. Implies
  `--format aseprite --godot --hitstop data`; the `.tres` files beside it are lean (the duelist's
  from 705 KB to 32 KB). Without `--scene` every output is byte-identical.
- `doug godot-init DIR`: writes the scenes' runtime script, `DougCharacter`, into a Godot project.
- `tools/godot/check.sh`: the scenes checked in Godot headless, frame by frame, against the JSON.
- `doug build` knows a `--scene` job's files (`.png`, `.tres`, `.doug.tscn`) from `--scene` alone.

### Changed (the Godot bridge, phase 3)

- `doug export --godot`: a model stands on its feet. The resource's `origin` is the ground between
  the feet (`model foot=`, doubled with `--upscale 2`), from a new `ground` slice in the Aseprite
  JSON, where it was the drawing box's bottom middle: the duelist stood 24 px above the floor
  (56,92 against its 56,68). Sprites without a model are as before.

## [0.2.2] - 2026-12-23

### Added (even cadence in a game)

- `seam A B [ms=80] [tween=3]`: a clip `A>B` of the in-betweens from A's last pose to B's first,
  for a game to play when it cuts from one to the other (walk>light, idle>block).

- `doug export --ticks 60`: every frame's time on whole ticks of a game at 60 a second, the
  clip's time kept. In the fighting game's sheets 74 to 95% of the frames (22, 34, 21 ms) were
  off the tick: shown one tick, then two, and some never.

### Added (shared reactions for people)

- `doug:biped` and `doug:biped-clips`: run, hurt, recoil, guardbreak, dazed, juggle, fall, getup
  and die for any body with
  the usual joints, from its own `ready` stance; tried on the duelist and a skeleton guard twice
  its size.
- `include FILE KEY=VALUE` fills the file's `${KEY}`, with `param KEY DEFAULT` lines in it
  (`include doug:biped-clips yaw=70`).
- `h` in a stance's `move`, `reach` and `fly`: times the hips' height, so one stance fits every size.

### Added (parts off the body)

- `fly JOINT POINT [on=JOINT] [turn=...]` in a stance: a joint and all it carries leave the body
  for the point (a thrown sword, a cut arm), and tweens fly them from key to key, turning. `on`
  carries the point by a joint as posed, so the flight leaves from the hand.

### Added (animals on a shared skeleton)

- `include doug:NAME`: files built into Doug, read from anywhere (`doug spec NAME` prints one).
  `doug:quadruped` is a four-legged skeleton with 14 stances written from its joints, and
  `doug:quadruped-clips` its idle, walk, bite, pounce, hurt and die.
- `doug new beast`: a wolf on it; `examples/beasts`: a boar and a stag, the same clips made another
  animal by `build` and their own solids. All three pass `doug make` and `check --motion`.

### Added (frame data, and times from the weight)

- A blow's frame data, startup, active and recovery at 60 a second (active: the frames with an event
  `hit...`, hit-stop left out): in `doug check --motion`, in `doug contact`'s titles and in the
  Godot `.tres` (`metadata/frame_data`, a `Vector3i` a clip). The light fighter's 10 blows give the
  very numbers the game's own move-migration script works out from the sheet.
- `frame anticipation`, `hold` and `recovery` without a time take it from the clip's weight:
  anticipation and hold 100/167/250 ms, recovery 67/100/150 (light/medium/heavy); a clip with no
  weight keeps the times it had.

### Added (reaches from the body)

- `reach JOINT FROM+X,Y,Z` (or `FROM` alone): a hand or foot put on a point written from a joint's
  rest place, drawn as the point written out, and moved with that joint by a `build`: one stance
  for every build of a body.

### Changed

- An export with every side sheet (normals, packed, mask, weapon, effects, Godot) takes about half
  as long, the same bytes (the heavy fighter 3.8 s to 2.05 s): each pose is traced once, across
  every clip on all the cores, for the normals and the masks together; the side sheets are laid
  out on the sheet's packing instead of packing again; `--split-fx` and the motion checks render
  a changed copy of one clip, not of the whole sprite. `DOUG_TIME=1` times each side sheet.

### Fixed

- `doug export --godot` with an `-o` that does not end in `.json` wrote the sheets and then failed:
  it read the JSON at the path as given, not at `OUT.json` where the export writes it.

### Added (the agent finds what it needs)

- `doug spec game`: a card for a game's character, from weights and hits to `doug contact` and
  every export option (`--godot`, `--weapon`, `--packed`, `--areas`, jobs files). The `model`,
  `clip`, `frame`, `cast`, `style`, `rows`, `rig`, `item` and `start` cards gain the lines and
  options they lacked (`part`, `use`, `include`, `build`, `breathe=`, `frame impact`, `tension=`,
  spring followers, `--pick`, the lamp, lift-dark, glints, sparks and clean passes, `mark`,
  `flicker`, `spark`, `method=`, the `look` and `make` options).
- A test fails when a line, setting or option the program reads is on no card, so the cards (what
  the MCP serves) cannot fall behind again.
- The skill: a "Find what you need" table (task, cards, file, command), `reference/game.md` (a
  character for a game, from timing to Godot, and what goes wrong), and `scripts/review-cast.sh`
  and `scripts/export-cast.sh` (check and contact-sheet a folder of characters; export them all in
  one `doug build`), installed by `doug setup` and run by the skill check.

### Added (a contact sheet)

- `doug contact FILE.char [--clips A,B] [--scale N]`: every clip on one sheet, each frame with its
  time, events framed yellow, the hitting frame framed red with its hit-stop.

## [0.2.1] - 2026-12-23

### Added (parts for models)

- `build JOINT [long=K] [wide=K] [thick=K] [mirror]` in a model: a longer bone, a wider offset or
  thicker solids, the solids, points, faces and reaches following their joints (a limb stretches
  along its bone) and the feet kept on the ground.

- `doug make --each ... --pick N [--seed S]`: N of the mixes, chosen by the seed (the same seed,
  the same ones), from up to 65536.

- `part NAME` ... `end part` and `use NAME on=JOINT [at=X,Y,Z] [scale=K] [mirror]` in a model: a
  helm, shield or pauldron written once round a joint at 0,0,0 and worn by any body, sized to it;
  `include FILE` inside a model reads a library of them.

### Added (life on holds)

- `frame impact`: a contact that lands, its hit-stop and shake from the clip's `weight=` (light
  50 ms and none, medium 70 ms and 1 px, heavy 100 ms and 2 px) unless the frame gives them.

- `clip NAME breathe=JOINT[,MS[,PX]]` on a model: the joint rises PX and settles back every MS
  (2200 and 1 unless given) on top of the clip's poses, the loose joints following; a loop holds a
  whole number of breaths, and one shorter than a breath plays again till it holds one.
- `doug check --motion` measures `dead`: the longest the body holds one picture, in ms, hit-stop
  holds and a one-shot clip's last frame left out.

### Added (Godot)

- `doug export --format aseprite --godot` (MCP `godot`): `OUT.tres` beside the JSON, a Godot 4
  `SpriteFrames` on the trimmed PNG that Godot loads as it is: an `AtlasTexture` a picture whose
  margin keeps its place in the cell, an animation per clip with its loop and its durations in
  milliseconds, and metadata `events`, `hitstop` and `origin` (and `points`, `areas` and `hulls`
  with those options). Each sheet laid out as it (`_p`, `_n`, `_mask`, `_fx`) gets its own `.tres`
  on its own image. New module `adapt::godot`.

## [0.2.0] - 2026-12-23

### Changed (speed)

- A model's drawings are shared among the machine's cores: a character of 29 clips reads about three
  times faster, its pixels the same.
- `doug export --clips A,B` draws only those clips of a model, not all of them first.
- `doug sprite` without `--clip` draws none of a model's clips: a portrait that took 6.6 s takes
  0.4 s.
- PNG writing keeps its match chains for the last 64K bytes only (it held one entry per byte of the
  sheet, up to 2 GB for a large one) and sums its checksum a block at a time; a model's drawings
  turn into rows without a string per pixel. A fighter's sheet exports in 1.75 s instead of 3 s.
  Every output is byte for byte the same.
- A model's solids are tried nearest first, only those that reach the row, and a ray stops once it
  is behind the nearest solid met: the game fighters' sheets export in 1.0 to 2.0 s instead of 3.0 to
  6.6 s, the same bytes. The PNG checksum takes one step a byte and matches are compared 8 bytes at
  a time.
- An export draws its clips on all the cores too, and `DOUG_THREADS=N` caps every pool in Doug
  (for a build that runs several Doug processes at once).
- `doug export --palette all` draws a model once for all its colourways.

### Changed (speed)

- A model draws about 15% faster, the same pixels: a pixel tries only the solids whose ball reaches
  its block of 8 across (a cheap test before the round one), the silhouette's steps are evened
  from each line's first pixel found once, and the tone clean-up allocates nothing per pixel.
- `DOUG_TIME=1` prints how long each step of an export took.

### Added (export)

- `doug export --format aseprite --trim` (and `trim` in the MCP `doug_export`): each frame cut to
  its pixels, each repeated picture kept once, packed on shelves; frames carry `trimmed`,
  `spriteSourceSize` and `sourceSize` as Aseprite writes them. A fighter's sheet goes from
  6000x3640 to 1326x1302, every frame the same pixels; `--normals` follows the same layout.
- Faster model drawing: a pixel tries a limb or a blade only when it is near the part's line on
  the picture, not anywhere in the ball round it (the fighter: 1.84 s to 1.43 s on one core, the
  same pictures).
- `doug export --hull N` (MCP `hull`), with `--areas`: each joint's hit area also as one convex
  polygon of at most N corners (`"hulls"`), holding every capsule whole.
- `doug export --mask JOINT,... --weapon` (MCP `weapon`): what the joints carry on an atlas of its
  own, `OUT_weapon.png` and `OUT_weapon.json` (and `OUT_weapon_p.png` with `--packed`), trimmed by
  itself: the frame's colours under the mask and the outline round them, to draw over the body
  exported without the weapon.
- `doug export --mask JOINT,...` (MCP `mask`): `OUT_mask.png`, laid out as the sheet, white where
  each frame shows what the joints carry (a weapon as seen, the body over it left out), for a
  shader that lights a weapon to telegraph a blow. `render::mask` traces it as the drawing is.
- `doug export --packed` (and the MCP's `packed`): `OUT_p.png`, the sheet as one RGBA texture a
  shader lights and recolours (red the palette index 1 to 31, green and blue the normal x right
  and y down, alpha 255 less the shine of `glow` colours, never 0 on a drawn pixel), laid out as
  the colour sheet, and `OUT_palette.png` (32 colours, darkest first). New module `adapt::packed`.
  `--skins NAME,...` (MCP `skins`) adds a palette row per palette of the file, the same indexes
  recoloured, and notes an index the colour cut made one where a skin keeps two colours apart.
  Fixed on the way: `--packed` without `--normals` took a model's normals from the picture.
  The shine comes in grey steps: a `glow` colour shines by its lightness against the file's
  lightest glow, so an ember's dark rim shines less than its core.
- Frames that come to the very same pose (holds, loose joints at rest) are drawn once and copied:
  5 to 11% of a fighter's drawings, 4 to 10% off its model drawing, the same pictures.
- A model frame with a trail is traced once for both its drawings (with the smear, and the bare
  body `--split-fx` and `check --motion` use): 5 to 7% off the fighters' model drawing, the same
  pictures.
- `--trim` goes with `--split-fx`: the pieces are cut round the body and its effects together, so
  the effects and normal sheets lie over the body's piece for piece. Fixed on the way: a trimmed
  normal sheet was packed from the normals, so two frames alike in shape but not colour (a flash)
  could share a piece there and not in the colours.
- A `point` on a blade is where the blade is drawn: a straight blade's small turn to even its
  steps is followed, so `--points` gives the drawn tip (it was up to 0.7 px off).
- Faster PNG writing: past 1 MiB of pixels the picture is deflated in pieces on every core, each
  still matching back into the one before (the fighter's sheet: 235 to 46 ms, 0.06% bigger, the
  same pixels; a smaller picture is written byte for byte as before).
- `doug export --normals` for a model: the body's normals come from its solids (each surface's
  slope where the ray met it), not from the picture; the outline and effects keep the estimate.
- `doug export --colours N` (and `colours` in the MCP tool): the sheet cut to N colours, the
  nearest (hue weighed over lightness) made one, the less used taking the more used one's colour.
- `require colours N`: `doug check` renders the drawing and its clips, counts their colours
  together and fails over N, naming the nearest pairs (in Oklab) to make one.
- `doug sprite --silhouette [#rrggbb]`: the figure (or every frame of a clip) filled with one flat
  colour, black by default, to see that it reads by its shape alone.
- `doug export --areas JOINT,...` (and `areas` in the MCP tool): each frame's hit area of what
  a joint carries, as capsules `[x0, y0, x1, y1, r]` in the cell, from the weapon's own shape in
  that pose (hidden behind the body or not).
- `clip ... from=STANCE`: a model clip's first key with `tween=N` moves out of that stance into
  the key, instead of being one picture N times; the frame count is the same.
- `doug build` skips a line whose words, files read (with includes and parts), Doug and outputs
  are as at its last good run (kept in `JOBS.done`); `--force` (and `force` in the MCP tool) runs
  all. After one character changes, only its lines run.
- `doug check --motion` measures `slide`: the most a model's planted foot drifts across on the
  ground (the fighter's light 18.8 px, 3.8 with `steps`).
- `clip ... steps`: a planted foot that two stances put apart steps there in an arc instead of
  sliding or dipping through the floor (a lunge's recovery).
- `require clips A,B` and `require event NAME in A,B` lines: `doug check` names a missing clip or a
  clip without the event and fails, so a game's art is checked by Doug, not by its own script.
- `point NAME JOINT X,Y,Z` in a model and `doug export --points NAME,...` (and `points` in the MCP
  `doug_export`): each frame's JSON says where those points (or joints) are in its cell, from the
  frame's final pose, for a game's hitboxes on a blade's tip, a fist or a foot.

### Added (motion)

- `clip NAME overlap=N`: a model's joints move one after another down each chain, N% of a move
  apart (hips, chest, arm, hand, blade), every key pose still exact. A sword swing drags behind
  the body instead of moving with it as one block.
- `ease=spline` reaches a model's joints: each flows through the stances before and after (turns
  as a quaternion spline), so a long tween bends into an arc; it was a straight blend.
- `ease=back` (past the pose by a tenth of the move, back on it at the end) and `settle=MS` on a
  frame (after the key and its hit-stop, a frame past it and the key again): a heavy swing ends with
  a 1-2 px overshoot; on a model the joints further down the chain go further past.
- `clip NAME weight=light|medium|heavy`: overlap, a settle after each hit-stop and an `ease=back`
  recovery for a blow of that weight, where the clip does not say them.
- `overlap=`: a joint that starts late eases over its own part of the move (it caught up at the
  end before, which jolted the hand on landing); `ease=back` starts as gently as `in-out` (it
  started fast, so the body jumped on the first frame).
- `joint ... loose=K spring=F,Z`: a loose joint's own spring (swings a second, damping ratio; the
  default stays 2.4,.35). A hand made loose with its own spring makes its blade lag and overshoot,
  so a fighter's two blades no longer move in parallel.

### Added (hit-stop as data)

- `doug export --format aseprite --hitstop data`: a `hitstop=MS` frame's hold is left out of the
  sheet and the hitting frame carries `"hitstop": MS`, so a game freezes only when the blow lands.
  Without it the hold is drawn, as before.

### Changed (memory)

- `doug build` keeps only the last few drawn models (two for each line running), and runs lines
  that differ only in colourway one after another so they still share one: a game's 616 jobs ran
  out of memory, and now finish.
- A model's pictures are kept in 4 bytes a pixel until they become rows, the solid of each pixel
  in 2, and an export no longer copies its sprite or its sheet to write the PNG: a top-down
  fighter's export peaks at 1.5 GB instead of 3.1 GB, a side one at 0.4 GB instead of 0.9 GB.
  The same bytes.

### Added (builds)

- The MCP server has `doug_build` (a jobs file, as `doug build`), and `doug_export` takes
  `hitstop: data`; the skill shows both. `--palette all` lets its shared drawings go when it ends.

- `doug build JOBS [--jobs N]`: every line an export or sprite command, all run in one process
  that shares the cores among them and draws each model once for its colourways. A fighting game's
  120 jobs take 26 s instead of 43 s in four processes, the same bytes.

### Added (events)

- `frame MS event=NAME[,NAME]`: what happens in the game while the frame shows (a hit, a step). It holds for the
  frames its line makes, and `doug export --format aseprite` writes it on each (`"events"`).
- A blade hidden with `size JOINT 0` (an arm that is gone) no longer leaves a trail, and a hand
  that reaches past a hidden elbow no longer stops Doug.

### Added (the live page)

- `doug live [DIR|FILE] [--port N] [--no-open]`: a page in the browser that shows the characters and
  scenes of a folder as they change. Clips play at their times and step frame by frame with onion skin;
  every version is kept, compared side by side and gone back to; a brush painted over what is
  wrong, on one frame, several or the whole clip, leaves a note.
- The trail of a long blade (over 20 pixels) is whole: it was drawn from 40 points whatever the length,
  and came out striped on a great sword.
- `lint allow tile DRAWING because REASON`: a tile that covers the ground, or a layer of a
  stage, is not judged as a figure.
- The live page fits the figure itself, not the empty canvas round it: a small character on a wide
  canvas shows larger (the duelist at 8x, was 5x).
- The goblin starter and the skill's imp carry their own look: where the skill is installed, they no longer
  ask for a style file that is not there.
- The castellan's halberd blow spreads its weight over more frames, and the rig example's idle no
  longer holds one picture for 750 ms. No example fails its checks, and `regress.sh` keeps it so.
- `doug look FILE.char [--clip NAME] [--frames 4-7] [--view NAME] [--area X0,Y0,X1,Y1]` and the MCP tool
  `doug_look`: up to 4 frames large, with rulers, what moved since the frame before, and what the
  checks found in each. The skill and the server ask an agent to go through every clip with it.
- `doug notes FILE.char [--done N "ANSWER"] [-o MARKED.png]`: the notes that wait, each with its frames,
  its area on the drawing, the solids and materials in it; `doug make` ends with them.
- MCP tools `doug_live` and `doug_notes`. `doug_new` and `doug_make` keep each version of the file in
  `out/NAME/versions/`.
- `doug watch` on a file that uses others, and the live page, follow a scene's characters.

## [0.1.1] - 2026-12-22

### Added (a body that comes apart)

- `doug check --motion` and `doug make` have the rule `torn`: most of a row of the drawing lands over
  2 px across from the row under it, a torso that slides over a skirt standing still. It found the
  friar's old attack (6 px) and the pilgrim's (3 px), and holds the artist characters in `regress.sh`.

### Fixed (the mobster in two)

- The Vults mobster's `stumble`, converted again: the gun he throws falls in front of a whole body.
  `tools/vults/convert.mjs` reads a frame's loose gear as a view of its own.

## [0.1.0] - 2026-12-22

The first release, with archives for Windows, Linux and macOS.

### Added (scenes)

- `doug scene FILE.scene -o OUT.gif|OUT.png [--at MS]`: ground, scenery and characters from `.char`
  files on one picture, each playing its clips on one clock, the lower one in front, with shadows,
  dusk and lamps. `doug spec scene` is its card.
- `examples/scene/`: the duel in the drowned cloister, with the Fen Wight (a whole enemy from 4
  sides: idle, walk, swipe, hurt, die), a set of ruins and a wet grass ground of tiles that join.
- `effect NAME CLIP X,Y at=MS [up=N]` and `shake at=MS [by=N] [for=MS]` in a scene: what a blow
  leaves. `examples/scene/blows.char` has a spark, chips, dust and a fall.

### Fixed (robes that came apart at the belt)

- `bone ... planted`: the part's hem stays on the ground and its top goes with its parent, the rows
  between leaning and closing up to join them. The friar's and the pilgrim's attacks use it: the
  torso used to slide over a skirt that stood still, up to 6 px, as if cut in two.

### Fixed (a clone on Windows)

- `.gitattributes` keeps LF everywhere. With `core.autocrlf` on, the cards built into the program had
  CRLF, and the examples on them were not found.

### Added (easier with an agent)

- `doug setup claude`: the agent skill (now inside the program) and the MCP server in Claude Code, with
  one command and no checkout. `doug setup` prints what to paste for Claude Desktop, Cursor, VS Code,
  Codex and others.
- MCP: `doug_scene`, `doug_read`, and `edits` on `doug_make` and `doug_scene`, so an agent with no file
  tools can do everything; ready requests `draw`, `animate` and `scene`; `doug mcp --dir DIR` for apps
  with no project folder; results give full paths, and a file name needs no `.char`.
- `examples/asked/cat.char`: what a fresh agent made over the MCP server from one line, in about a
  minute. What it tripped on is clearer now: the face row at fault, where `lint allow` goes, tiles.
- `docs/getting-started.md`; the README opens with how to start.

### Changed (GIF)

- A GIF whose frames have no empty pixel (a scene) stores only what changed since the frame before:
  the cloister duel went from 6.3 MB to 1.4 MB. Other GIFs are as they were.

### Fixed (smears)

- A blade's smear was lost on a model with loose joints: the alchemist's combo has its arcs again.
  The duelist's lunge no longer asks for one: a thrust sweeps nothing.

### Added (make and spec)

- `doug make FILE.char`: one picture of every view and every clip's frames, a GIF a clip, the pixels
  to fix marked, and one list of what to fix, worst first, with where and how (also as JSON).
- `doug spec [TOPIC]`: the language on short cards built into the program.
- `doug new golem|alchemist -o NEW.char`: a whole character to change, without the repository.

### Added (casts and MCP)

- `variant NAME SLOT=VALUE ... [palette=NAME]` lines; `--variant NAME|all` on `make`, `export`,
  `lint` and the other drawing commands; `doug make --each SLOT=A,B`. `cast.png` shows all versions.
- `scale=` on `model` and `when=VALUE:A,B` on `solid`. The golem starter has three variants.
- `doug mcp`: a Model Context Protocol server with `doug_spec`, `doug_new`, `doug_make` (which
  returns the pictures) and `doug_export`.

### Added (every side)

- `clip NAME ... dirs=4|8|diagonal|WAY,...`: a model's clip from every side, a clip a way
  (`walk-down`, `walk-right`, ...), each drawn, not mirrored. `doug make` writes `NAME-ways.png`.
- `on=JOINT|ground [rest=X,Y,Z]` on `fx`, `over`, `back` and `under`: an item placed on the model.
- `edge` also finds a model cut off at the bottom of the canvas.

### Added (faces, hair, cloth)

- `face NAME JOINT X,Y,Z front= quarter= side=` in a model: a face drawn by hand, picked and flipped
  as the head turns; `face NAME` in a stance changes it (a blink, a shout).
- `loose=K` on a joint: a braid, scarf or cape lags, swings past and settles by itself in clips.
- `strands=N` on a solid: locks of hair, or a pleated cape.
- Starter `duelist`: a person with four faces, a braid and a half cape, and a game's whole set from 4
  sides: idle, walk, lunge, hurt, die. `--variant above` draws it for a game seen from above. The alchemist's combo is
  drawn from 4 sides, its scarf loose.

### Changed (models)

- A straight `blade` takes the nearest slope that steps evenly (1:1, 3:2, 2:1, 3:1 ...), and a thin one
  keeps its bright edge from every side.
- A silhouette's uneven steps (1, 4, 1) are evened, and in a loop with `loose` joints a pixel that
  flickers alone is held still.
- Pleats of a `cloth` open toward the hem, with creases narrower than the swells, and a line parts two
  solids of one colour where one stands before the other.

### Changed (checks)

- `pillow` only warns on a model: its light comes from one side by construction, so what it finds is
  the shade of a solid over another.

- `check --motion`: a loop's last step may be 1.1 times its biggest inner step (it was 1).

### Added (creatures, scenery, effects, installers)

- `size JOINT K|X,Y,Z` in a stance: a joint and what it holds bigger, smaller, squashed or gone.
- Starters `hound` (four legs, a walk), `shrine` (scenery with a flame) and `burst` (a blast).
- `doug make` names the solids a fault is on, and finds `hidden` solids and `narrow` eyes.
- `lint allow effect CLIP because ...`: a clip of fire or smoke is not judged as a body.
- `install.sh` (Linux, macOS) and `install.ps1` (Windows), and a workflow that builds the archives
  for each system when a `v*` tag is pushed.

### Fixed

- `doug watch --palette NAME` watched the file in its plain colours.
- `doug mcp` ended on a fault inside a tool in release builds: it now answers with an error.

### Changed

- The agent skill is built round models and `doug make`; drawing by hand moved to `reference/rows.md`.
- `doug lint` leaves out `pop` for a clip with `lint allow motion`, as `doug check --motion` does.

### Added (models, milestone 15)

- A `model` block in a `.char`: a character as joints and simple solids (`ball`, `limb`, `box`,
  `drum`, `cloth`, `blade`, with `cut`), posed by `stance`s and drawn at final size from any side
  into ordinary drawings and views. `stance NAME [yaw=] [trail=]` poses a clip frame; in-betweens
  swing the joints, planted feet stay put, blades smear.
- The verdigris alchemist (`examples/artist/alchemist.char`): four views, an idle and a three-hit
  dagger combo, with no hand-drawn rows. The moss golem, the agent skill's starter for models.

### Added (pieces)

- `smooth` on a `piece` line: the piece turns with clean edges (a straight one redrawn as pixel
  lines of constant width, any other with cleanEdge) instead of by nearest pixel. The default is
  unchanged. A bare word on a `piece` line other than `smooth` is now an error; it was ignored.

### Added (light, milestone 13)

- `--light neon` (a magenta key low on the right, a cyan rim, deep violet shade) and `--rim
  #rrggbb`: a light's rim, the outer pixel on the side away from it mixed toward the rim colour.
- Glowing colours light what lies near them in a relit preview: none by day, half at dusk, in full
  at night; a lantern's pane further than an eye's slit. The Vults knight's eye glows.

### Changed (animation, milestone 10)

- A key with no `ease=` and no kind now spaces its in-betweens `in-out` (bunched next to the keys)
  instead of evenly; `ease=linear` gives the old spacing. `limit=A0,A1` on a bone is documented.

### Added (palettes, milestone 12)

- The lantern warden (`examples/artist/warden.char`, painted by `tools/artist/warden.py`): a
  32-px tactics unit, two facings mirrored to four, four team rows; walk, cast and hit.
- `--gradient #c0,#c1,...|gen=#base[:steps]` on `doug sprite`: a gradient map, each colour by
  its lightness through a ramp, the darkest on the first step and the lightest on the last.
- `doug lint --palette all` lints every colourway; a ramp whose Oklab hue turns back is a warning.
- `--mirror` on `doug sprite`: the drawing facing the other way.

### Added (water, milestone 14)

- The wayfarer on a stag (`examples/artist/rider.char`, painted by `tools/artist/rider.py`):
  26 px, a 3-beat idle and a 6-beat gallop, shown over water by day and night.
- `glow #c ...`: colours that give light stay as drawn under `--light` and are not stray pixels to
  lint; the courier's baton tip glows at night.
- `--upscale 2` on `doug sprite` and `doug export --format aseprite`: MMPX, the pixel-art-aware
  2x scaler (McGuire and Gagiu, 2021); diagonals smoothed, no colour added.
- `doug sprite --water [#rrggbb]`: the drawing or clip at a water's edge with its rippling
  reflection; with `--light night` for a night pond.

### Added (light, milestone 13)

- The ember monk (`examples/artist/monk.char`, painted by `tools/artist/monk.py`): 40 px, a
  quarterstaff, side, front and back drawings with a turnaround, combat idle, hurt and an attack.
  `write_char` in `tools/artist/paint.py` writes views.
- The night courier (`examples/artist/courier.char`, painted by `tools/artist/courier.py`): 36 px,
  a shock baton with a cyan tip, idle, dash, a one-frame slash and a roll.
- `lint allow motion CLIP because ...` and `lint allow props CLIP because ...`: a clip that breaks
  the motion or held-item checks on purpose (a roll turns the whole body) is reported and passes.

- Normal maps per frame, worked out from the finished frame (silhouette and material domes):
  `doug sprite --normals`, and `doug export --format aseprite --normals` writes `OUT_n.png`.
- `doug export --format aseprite --split-fx`: the body in `OUT.png`, smears, effects and
  afterimages alone in `OUT_fx.png`, frame for frame.
- Light preview: `doug sprite --light day|dusk|night|all` relights a drawing or a clip in four
  bands; glints and sparks stay unlit.

### Added (palettes, milestone 12)

- `palette NAME RAMP=#c0,... RAMP=gen:#base`: colourways of one drawing, applied as the file is
  read (angle sheets included). `--palette NAME` on `sprite`, `lint`, `check`, `export` and `watch`;
  `export --palette all` writes a sheet per colourway. The hunter has four team colourways.

### Added (lint)

- Three readability rules: `head` (the head's smaller side, at least 7 px), `silhouette` (the
  figure's share of its convex hull: a blob does not read at 1x) and `ground` (`doug lint --ground
  #rrggbb`: edge pixels lost on the background). Levels measured on the artist characters and the
  30 Vults warriors; all pass.

### Added (faces)

- `paint_face` (`tools/artist/paint.py`): a face's features placed from the head's centre and
  radius, in three moods (calm, stern, pained) and two looks; the hunter and the friar use it (the
  friar now stern, his eyes lowered when kneeling). Sheet: `docs/media/faces.png`.

### Changed (materials)

- Wood reads as wood: `wood_haft` (`tools/artist/paint.py`) grains the castellan's halberd and the
  pilgrim's staff with 2 to 3 pixel streaks that survive the angle sheets (32/32 faithful). The
  halberd's blade has a dark reflected band slanting below its lit top and a lighter bounce.

### Added

- Spring followers (`follow SEL to=PARENT f= z= [slack=]`) now follow bones and turns
  (`src/sprite/anim.rs`, `src/sprite/format.rs`): when `SEL` names a bone, second-order dynamics
  run on its tip in world space and swing its angle about its pinned pivot (zero tearing); when
  `SEL` is a group, it tracks its attachment point through parent moves, turning bones and `turn`
  operations. `castellan.char`'s `attack` now leans `chest` (`-4` to `+7` degrees) with `cape` and
  `crest` (plume) swinging on springs instead of manual `pose cape` frames (`castellan.idle.txt`,
  `castellan.attack.txt` and `docs/media/castellan_attack.gif` updated).
- `doug watch FILE.char [--clip NAME] [-o OUT] [--scale N] [--view NAME] [--odd] [--bones]
  [--set SLOT=VALUE ...]`: polls `FILE.char` and every file it reads (`style`, `parts`, `extends`,
  `include`) every 150 ms using std only; on each save writes the PNG (or GIF with `--clip`),
  prints a one-line lint summary, and keeps running on parse errors.

### Changed (the friar, reviewed)

- `friar.char`: the attack leads with the body (leaning back onto the heels in the anticipation,
  the hips driving forward in the swing, dropping into the knees at the contact, the head a frame
  behind) and the bell is hoisted over the shoulder, clear of the face. The yoke's highlight is a
  sharp line on its top edge instead of a pale blob, its rivet one bronze pixel instead of a slate
  square; the tonsure's fringe is a lit band, not a dark block; the neck reads apart from the
  beard; the chest emblem is a bell.

### Fixed

- The skill's `idle` recipe (`skills/doug-sprites/reference/motion.md`, `starter/goblin.char`,
  `examples/imp.char`) now breathes in 300 ms holds and 150 ms transition beats with `head` lifted
  before `chest` (no `still` failure, no boiling belly pixel, and the neck stays intact), and `hop`
  steps within 3 px per frame (no `pop`). `doug lint --clips` judges clip frames without `dissolve`
  effects (as it already does for `afterimage` trails). `tools/doug/skill_check.sh` gates both
  `starter/goblin.char` and `examples/imp.char` with `doug lint --clips` and `doug check --motion`,
  and the `README.md` quick start runs both on `imp.char`.

### Added (milestone 11)

- `examples/artist/friar.char` (milestone 11's acceptance subject), painted by
  `tools/artist/friar.py`, `friar_rig.txt` and `friar_clips.txt` (checked by
  `tools/artist/check.sh`, recorded in `tests/sprites/artist/`): an original 64-px bell-warden
  friar in an oxblood-plum habit with shaped fold clusters, parchment scapular, burnished bronze
  yoke, tonsured head with a face in light and shadow, and a great bronze bell (`steady`,
  `angles=32`, `light=key`, 32/32 faithful) on a two-bone iron chain, with `pass rim`,
  `pass outline` and `pass aa`. Clips: a 2.4 s kneeling vigil `idle` (`view kneel`) and a 20-frame
  overhead `attack` with long anticipation, bronze smears, `hitstop=110`, `shake=1`, dust, sparks,
  a resonant ring and a two-beat eased recovery. Passes `doug lint --clips`, `doug check` and
  `doug check --motion`; shown in `README.md` and `docs/media/`.

### Added (milestone 11, first part)

- A README with the artist characters' clips as GIFs on a dark ground, the craft before and after,
  and a Vults warrior; `tools/doug/readme_media.sh` rebuilds its pictures into `docs/media`.
- `pilgrim.char`: a face in profile in the hood's shadow (brow, the eye's glint, the nose catching
  the most light, lip and chin falling back into shade), where only the glint showed before
  (`out/v2/m11/pilgrim_face_before_after.png`).
- `pass aa mix=`: selective anti-aliasing. A line pixel at a stair's elbow takes the nearest step of
  its neighbours' ramps toward them, so hoods, helms and shoulders read round; no new colour. The
  three artist characters take it (`out/v2/m11/aa_before_after.png`).
- `pass rim side= steps= depth= ramps=`: a rim of light on one side of the silhouette, lit only
  in runs of two or more. The castellan, the hunter and the pilgrim take `side=right steps=2`, a
  back light that sets them off a dark ground (`out/v2/m11/rim_before_after.png`).
- `castellan.char`: the plate ramp spreads wider (0.8), so polished plate has a bright specular
  against near-black shadow, as metal does (`out/v2/m11/castellan_metal_before_after.png`).
- `pilgrim.char`: the attack's recovery is two beats (the body settles, then the staff rises), so
  the motion check finds no pop; all three artist characters now pass `doug check --motion`.

### Added (milestone 10, first part)

- Key-pose kinds for frames (`anticipation`, `hold`, `contact`, `recovery`, `squash`, `stretch`)
  with default times; `hitstop=MS` and `shake=PX`; `frame ... from=previous`; `afterimage N
  COLOUR`; `ease=spline tension=T`; spring followers (`follow ... f= z= slack=`).
- `doug check --motion`: pop, eye, prop, still, cadence and wrap per clip.
- `examples/artist/hunter.char`: a 48-px scholar hunter (idle, dash with afterimages, rapier
  thrust with a hit-stop), the milestone's acceptance subject.
- `doug lint` judges clip frames without their afterimages (a trail has no outline of its own).
- `doug sprite FILE --every-clip -o DIR`: every clip as pixel text in one run; `regress.sh`
  compares the 1110 Vults clips from 30 runs instead of 1110.

### Fixed

- A region char defined twice in one file is now an error (a file that `extends` another may still
  redefine its parent's). The hunter's and the pilgrim's smear colour had reused a char of their
  own drawing, so a forearm tone (hunter) and a hand tone (pilgrim) were drawn pale steel and pale
  wood; both now use their own char.

### Changed

- The scripts that paint the artist characters are in the repo (`tools/artist/`); `check.sh`, run
  by `regress.sh`, fails when a `.char` no longer matches its script. `CLAUDE.md` states the
  quality bar and how to work; `docs/roadmap.md` opens with briefs for the next tasks.

- `regress.sh` checks three Vults warriors by default (knight, necromancer, wing: about 20 s);
  `DOUG_FULL=1` checks all 30 as before.

- `pilgrim.char`: the robe's folds are shaped clusters (a lit ridge, its trough on the side away
  from the light, narrow under the belt and widening and leaning out toward the hem, the hem
  dipping under each), not vertical stripes.
- `hunter.char`: a smaller head; the sleeve's back edge darkest so the arm reads apart from the
  coat; the legs on angle sheets (a live-turned leg speckled in the dash).

- The castellan's arm and forearm are sheet bones with `light=key`: raised, they stay lit from
  above (`out/v2/m10/arm_light_before_after.png`).

- `examples/artist/castellan.char` `attack`: the body leads: he leans back in the wind-up, lunges
  about 5 px into the chop with a hit-stop and dust, and his cloak is a bone hung from his shoulders
  that swings its hem back on the lunge, so it stays on him and in view.

### Documentation

- `docs/references.md`: seven reference games (Symphony of the Night, Blasphemous 1 and 2, Dead
  Cells, Katana ZERO, Final Fantasy Tactics, the Kingdom series, Sea of Stars) with sourced facts.
- `docs/roadmap.md` reordered: M10 to M15, each with an original acceptance subject at one
  reference game's quality tier.

### Fixed

- `knight_motion.char` `slash`: the swing ran backwards (wind-up in front, cut toward his back);
  it now winds up behind him over the left shoulder and cuts forward and down in front.

### Changed

- Lint: `pillow` leaves out a selective outline drawn in the material's darkest step on the lit
  side; `boil` only counts a pixel when nothing within 2 pixels of it changes (a turning limb is
  motion, not boil); `pop` measures the trunk (the frame eroded 3 times, its largest piece), so a
  weapon or an arm swinging out is not a pop. The Vults baseline numbers in sprites.md are
  re-measured (no drawing fails).
- Angle sheets: an item's head (consecutive wide slices, as an axe or halberd head) is sampled
  back per pixel, so it stays whole at every angle; the blade's length is checked within 1 pixel
  or 5% (a long shaft measured through its head). A held item drawn from a sheet stays in front of
  cells a `move` or a follower puts over it.

- `knight_motion.char`: the sword in `slash` and `run` comes from its angle sheet (16 angles,
  all faithful: the blade keeps its 13 by 2 and its tones, the guard its 6); the run's sword is a
  `held` item instead of a nearest-pixel `piece`; the slash's cape follows `behind` (only the cape
  behind his back), so it no longer overwrites the blade; the file has `pass clean`. Its `slash`
  and `run` frames and its Aseprite export are re-recorded (`idle` is unchanged).

- `turn` rotates with cleanEdge by default (a port of torcado's cleanEdge, MIT, on region chars);
  `turn ... method=rotsprite` keeps the previous rotation. Measured on a 2-pixel blade and the
  knight's sword at 15 to 75 degrees, both keep the blade 2 wide; cleanEdge keeps cell counts
  closer to the drawing. The clips that use `turn` changed by 6 to 97 pixels per clip and were
  re-recorded (`knight_motion` slash and its Aseprite export; the template warriors' `attack`,
  `cast`, `cheer`); the 112 drawings and 1110 reference clips are unchanged.
- `knight_motion.char` `slash` is remade with bones: both hands on his own sword in every frame,
  the sword lifted out past his right shoulder, cut over the head and down across the front.
  Its recorded frames and Aseprite export are re-recorded.

- `knight_motion.char`: every clip uses the knight's own greatsword. `slash` starts and ends on
  the idle pose (sword planted), winds up behind him and cuts in short arcs with a thin tip smear
  (one pivot for every turn); a new `run` swings the sword with the stride and lifts arms, fist
  and sword with the body. Its recorded frames and Aseprite export are re-recorded.

### Added

- Generated ramps: `ramp NAME gen=#base [steps=] [hue=] [sat=] [spread=]` (even Oklab lightness,
  darks turned cool and lights warm, chroma peaking in the middle) and `ramp NAME from=#a,#b,...
  [steps=]` (key tones with even Oklab in-betweens).
- `pass outline ... tones=1`: hand-toned (fixed-tone) regions soften the selective outline.
- `follow ... to=BONE`: followers trail a bone's `pose BONE by=`.
- `examples/artist/castellan.char` and `pilgrim.char`: two original 64-pixel characters, hand-toned
  per pixel, with idle, a 13-frame attack and (the castellan) an 8-frame walk; recorded in
  `tests/sprites/artist/`; `regress.sh` requires them to pass `doug lint --clips` and `doug check`.

- Angle sheets: `bone ... angles=N` draws a held item once per angle and every frame takes the
  nearest entry (with hysteresis in clips), never a live turn. Straight items are redrawn from
  their measured parts (pommel, grip, guard, blade, tip) with clean parallel lines and their tones
  at rest; others are turned with cleanEdge on their colours. `angle BONE DEG at=X,Y KEY=COLOUR`
  ... `end` approves (and hand-fixes) one entry; `doug sprite --angles BONE [--compare]` writes
  the sheet as a picture or as `angle` blocks with each entry's fidelity; `held BONE X,Y angle=A`
  draws an entry as an item. `doug check` measures every entry (blade length within 1, constant
  width, whole guard, same colours, no loose pixel) and fails a frame where a later operation
  cuts or changes the drawn entry.
- `pass clean [perfect=1] [orphans=1] [notches=0]`: clean-up of the cells a free turn put on the
  grid (pixel-perfect L-corners, lone cells, one-cell bites), before shading; never touches an
  unturned drawing.
- `move ... behind` and `follow ... behind`: moved cells land only on empty cells.
- `doug sprite --clip ... --columns N [--bg #rrggbb]`: the PNG in rows of N frames on a background.

- `doug lint FILE.char ... [--clips] [--json] [--strict] [--summary]`: artist quality checks on
  rendered frames (orphans, specks, stipple, speckle, jaggies, doubles, banding, pillow shading,
  outline gaps, flat parts, tones, colours; in clips boil, pop, still, wrap; ramps' Oklab lightness
  steps, hue shift and saturation peak), each with a count, the cells and warn and fail levels set
  from the 112 reference drawings (all pass). `lint allow hue RAMP because ...` in a `.char`.
  `regress.sh` prints the reference drawings' spread. `skills/doug-sprites/reference/quality.md`.

- Bones: `bone NAME SEL pivot=X,Y [parent=] [tip=] [fill=] [behind] [steady] [visible=F]
  [method=]`, posed per frame with `pose BONE angle= by=` (forward kinematics) and
  `reach BONE to=X,Y|BONE2 [bend=+|-]` (two-bone IK), eased by tweens, with smears; solved from
  the drawing every frame.
- `doug sprite --bones` draws each bone (pivot, tip, line) over the drawing or every clip frame.
- `doug check FILE.char`: fails frames where a held item (`visible=F`) shows less than that share
  of its cells; `regress.sh` runs it.
- `examples/rig/rigman.char`: a swordsman with a char per limb, `idle`, `walk` and `slash` by
  bones; the skill's imp has a `jab` recipe with bones and IK.

- Region grids finished by style files: `.char` characters (run-length rows, regions from ramps,
  fixed tones or flat colours, marks, glints, lamp, flicker, sparks, views) and `.style` files
  (ordered passes: `shade`, `despeckle`, `lamp`, `lift-dark`, `glints`, `sparks`, `outline`).
- Clips: rig operations on the region grid (`move`, `cut`, `set`), views, whole-body shift,
  floor, recolor, lamp, dissolve, drawn items (dots, lines, strips, pictures, turned pieces,
  discs, arcs, rings, bursts, puffs, pillars) and layers.
- Motion: `turn` (pixel-art rotation, `behind`, `smear=`), keyframes with easing
  (`frame MS tween=N ease=E`), `follow` (secondary motion with lag and drag).
- Templates: `slot`, `${...}`, `extends`, `clear`, `.parts` libraries, `place` with roles,
  `doug new`.
- Adapters: `doug export --format app|aseprite`, `doug import`, `doug diff`.
- Output: pixel text (byte-identical text means pixel-identical frames), PNG with its own deflate,
  animated GIF with an exact colour table per frame, frame strips with durations JSON.
- Examples: 30 warriors with all their clips, two styles, a humanoid template, a part library and
  three warriors made from it; all reference drawings (112) and clips (1110, 8903 frames) are
  pixel-identical to the reference app's, checked by `tools/doug/regress.sh`.
- Agent skill `skills/doug-sprites/`, its commands checked by `tools/doug/skill_check.sh`.
