# Journal

Overnight work, on branches (never pushed, never merged into `main` from here). Each entry: what
changed, why, how it was checked, and which game requests (`DOUG-PEDIDOS.md` in the game repo)
were handled.

## 2026-12-23, branch `night/2026-12-23`

Started from `main` at 0eb1b96 (overlap, flowing keys, overshoot and settle already on `main`).

- Springs on any joint: `joint ... loose=K spring=F,Z`. The fixed loose spring (2.4 Hz, .35) is
  the default, so every existing file draws the same bytes. Checked on the game fighter's heavy:
  hands at `loose=.5 spring=3,.4` and `loose=.4 spring=5,.5` part the two blades on the rise,
  the contact and the recovery; `torn` 0, pops 9 as before. Found: above about 5 Hz a 60 ms frame
  hides the lag. Regression: all checks passed.
- Game requests: `DOUG-PEDIDOS.md` not there yet.
- Speed, measured with the new `DOUG_TIME=1` on the game fighter (522 drawings, a 6000x3640
  sheet): the model's drawing is 75% rays, the PNG 254 ms on one core. Rays: a per-block (8 px)
  list of the solids whose ball reaches the block, and `|dx| > r` before `hypot`; even_edges finds
  each line's first pixel once instead of 48 times; tidy without a Vec per pixel. One thread
  2.30 s to 1.94 s, 16 threads 350 to 300 ms; the PNG byte for byte the same. The PNG's deflate is
  already about 3 ns a byte: faster would change the bytes of every sheet, left for the trimmed
  atlas, which makes the sheet itself smaller. Full regression (`DOUG_FULL=1`): all checks passed
  with the knight's fixture sheet. Against the Vults checkout it fails on `mobster` (stumble frames
  3 to 6): that is from 369cf9b (2026-12-22), which converted the mobster again on purpose while
  the Vults sheet stayed as it was; Doug at 165d093 gives the same 5 frames. Not touched: the
  Vults sheet is for whoever works on Vults to take.
- `clip ... weight=light|medium|heavy`. Testing it showed two flaws in today's motion work, both
  fixed: with `overlap=` a late joint caught up at the end of the move (the hand jolted on
  landing; now each eases over its own window: the heavy's pops 9 to 8 at `overlap=25`), and
  `ease=back` started 4.7 times faster than linear (now a smoothstep with a bump: as gentle as
  in-out at the start, about 9% past near the end). `weight=heavy` alone on the heavy: pops 10
  (8 with none of it), `torn` 0; the two extra are the loose skirt still swinging from the
  settle. Looked at the sheet: blades drag, the contact settles, the recovery rises evenly.
- `export --trim`: a trimmed, packed atlas, opt-in so the game's sheets do not change under it.
  The fighter: 6000x3640 to 1326x1302, PNG 957 KB to 385 KB and 254 to 90 ms. Checked by
  rebuilding all 340 frames from the packed sheet and the JSON and comparing with the full sheet:
  0 pixels differ, colours and normal map. MCP `doug_export` takes `trim`; skill and docs say it.
  Peak memory of the fighter's export: 211 MB, 133 MB trimmed.
- Named points for hitboxes: `point NAME JOINT X,Y,Z` and `export --points`. Each frame keeps its
  final pose (`ClipFrame.posed`) from the model's build, so a point follows loose joints, overlap
  and splines exactly. Checked by marking the points on the heavy's frames: blade tips at the
  tips, the foot on the foot, through the smear frame. Unit tests: a point turns with its joint;
  points land in cell pixels, leave with a hold, are absent where none were asked.
- `require clips A,B` / `require event NAME in A,B`: `doug check` names what is missing and fails
  (checked on a copy of the skill's imp asking for a `block` clip and a `hit` event).
- Feet, measured with `--points foot.L,foot.R`: the heavy's recovery dragged the front foot 16 px
  back along the ground and 1 px into it; the light's lunge slid it. `clip ... steps` lifts a
  planted foot that moves between stances in an arc (up to 3 px here), smooth along the ground;
  pops unchanged (light 1, heavy 8), the recovery looked at side by side. Opt-in, so the game's
  sheets do not change until its clips ask.
- `check --motion` measures `slide` (a planted foot's drift on the ground): light 18.8 px and
  heavy 18.3 px as the game has them, 3.8 and 2.4 with `steps`. Reported, not a fault yet.
- Incremental `doug build`: a line whose words, read files, Doug binary and outputs are unchanged
  is skipped (`JOBS.done` holds each line's fingerprint and files; a drawing found in the shared
  cache brings the files it read, so a colourway job still knows its includes). On 12 of the
  game's jobs: 12 run, then 0 (12 up to date), an edited clips file runs only its character's 8,
  a deleted sheet runs its one, `--force` all 12.
- Tried a note for a first key with `tween=N` (it repeats one picture N times). The game's
  fighter does it in 10 clips and counts those frames for hitboxes, so the note was dropped; the
  roadmap now asks for a `from=STANCE` on the clip line instead.
- `clip ... from=STANCE`: the fighter's light with `from=guard` opens on an in-between out of the
  guard instead of two equal pictures; same frame count, pops unchanged (1).
- Speed: a limb or blade is now tried by a pixel only near its spine on the picture (`Shape::spine`,
  every point of the part within its widest radius of that line). The fighter's sheet: model drawn
  1841 to 1432 ms on one core, 275 to 248 ms on 16, PNG identical; full regression passed.
- Counted the ray loop on the fighter (one core): 9.6M pixel-solid pairs, 1.9M marches, 15M
  distance evaluations, 0.86M hits; of the misses 0.56M stop behind a nearer part, 0.47M pass by.
  Tried a radius per segment, ordering by the spine's front and starting marches there: 11% fewer
  marches but no time saved (and the last changed bytes), so none kept. What is left is the
  evaluations themselves.
- Read the game's ROTEIRO for what it will ask of Doug: 3.1 wants the hit area from the weapon's
  mesh, per frame. `export --areas JOINT,...`: capsules of what a joint and those under it carry
  (limbs and blades a capsule a segment, other solids their circle), in cell pixels like points.
  Drawn over the fighter's light: the capsules sit on both swords and the boot, and on the swing
  frame on the blade, not its smear. Also seen: a `point` on a straight blade is up to 0.7 px off
  the drawn blade, which is turned a little so its line steps evenly; the areas follow the drawing.
- `doug sprite --silhouette`: the game's phase 0 asks for the rework's characters "in flat black, at
  the game's scale, each told apart by its shadow alone". The four of today's cast side by side
  read apart (short blade and crest, spear, horns, round shield).
- `require colours N` for the game's "indexed palette of 16 to 24 colours". The fighter today:
  40 colours; the nearest pairs are two whites 0.007 apart and greys repeated across the steel
  and plate ramps, which is where merging starts.
- `export --colours N`: greedy merge of the nearest pair, the less used taking the more used one's
  colour. In plain Oklab the fighter at 16 lost its blue skirt to grey (the blue is used less);
  with hue and chroma weighed 3 times lightness it keeps a short blue ramp. 32 and 24 read as the
  original side by side.
- Normals from the solids for a model's `export --normals` (the game's 4.1). The ray loop is now
  `render::trace`, generic over what a hit keeps (the drawing keeps its light, the normals the
  surface's slope), so both share it; a first version kept every hit and mapped after, which cost
  10% (1.42 to 1.58 s) and was undone. Same bytes for the drawing. Side by side with the estimate,
  the fighter's helm is round and arms are cylinders instead of one bevel round the silhouette.
- PNG: an export's phases now (the fighter, 16 threads): model drawn 251 ms, clips 33, layout 19,
  PNG 235, the PNG on one core. Deflate in 1 MiB pieces side by side, each a fixed-code block
  primed with the 32K before it (so its matches are those a single pass finds, but for the last
  bytes of a piece), joined by an empty stored block; Adler-32 in pieces too, joined by its sum
  rule. 235 to 46 ms; 617 bytes more in 958 KB; Python's zlib reads it and checks the sum. Under
  a piece nothing changes, so the regression's reference sheet stays byte for byte.
- 120 of the game's jobs (`doug build --force`): 20.7 s before tonight (b25e809), 18.7 s now. In a
  build the jobs already ran side by side, so the PNG on one core cost less than in one export.
  Summed over the jobs: model drawn 28 s, clips 6 s, PNG 4.5 s, layout 1 s. In one draw the ray
  loop is 72% (1.01 of 1.41 s on one core), the passes after it 0.18 s, the shading 0.06 s. What
  is left there changes where rays stop, so bytes; not done blind.
- Fixed: a `point` on a blade now follows `even` (the blade's turn for even steps); the light's
  tips marked on three frames land on the drawn tips, and a tip point equals its area's end.
- `--trim --split-fx`: sheets that lie over the body (effects, normals) are laid by
  `aseprite::export_like` from one layout, the body and its effects together. Found doing it: the
  trimmed normal sheet was packed from the normals themselves, and frames alike in shape but not in
  colour have equal normals, so its pieces could differ from the colours'. Checked by rebuilding
  the light and heavy (34 frames, 2521 effect pixels) from the trimmed sheets: every pixel equals
  the untrimmed sheets'.
- Waste found: a frame with `trail=` was drawn twice from the same rays, bare and smeared (the
  smear is laid over after). `render::draw_both` returns both; the bare job is folded into the
  trailed one when both are new. One core: 1410 to 1308 ms, 2838 to 2691, 3457 to 3283 on the
  three fighters; sheets and split effects byte for byte.
- More waste: with loose joints each frame was its own drawing even when its final pose equalled
  another's (18 of 340, 21 of 361, 39 of 353 on the three fighters). Jobs are now keyed by the
  pose itself (its exact numbers, yaw, trail) and the duplicates copied. One core: 1308 to 1252,
  2691 to 2520, 3283 to 2959 ms; sheets, split effects and `check --motion` byte for byte.
- Read the game's spec (read only) for what its exporter needs: F5 packs a sprite as one RGBA8
  texture (R palette index, G and B normal, A 255 less the shine) with a 32-wide palette, and
  its 0.6 shader is already proven. `export --packed` writes exactly that from the colour and
  normal sheets, laid out as them (`adapt::packed`). Checked pixel for pixel on the fighter at 24
  colours, and relit from both sides in a script that reads only the packed sheet and palette.
  Its "brilho" is glow (embers, eyes): the file's `glow` colours shine at 254.
- `--skins` for the packed sheet: a palette row per palette of the file, each index the colour
  most of its pixels have there (counted pixel against pixel before the hold frames and the
  colour cut). Looked at side by side: unreduced, each colour of the fighter is one colour of
  `dusk`; cut to 24, the plume shared the helm's white and came out white. Tried two cuts that
  weigh the skins (farthest and summed distance): wrong hues fell to a third but wrong lightness
  rose to 30% of the body, so the cut stays as it was and the export notes each index a skin
  splits. Also fixed: `--packed` alone used the 2D normal estimate on a model.
- `--mask JOINT,...` for the game's 2.1 (the blade lit to telegraph a blow): `render::mask` traces
  the frame and marks the pixels whose ray meets the joints' solids first, so the hand over the
  grip and the body before the blade are not lit. Overlaid in red on the fighter's light and
  heavy: both blades and gloves, nothing off the drawing.
- `--hull N`: the game's 3.1 asks for a convex polygon of up to 8 corners per hitting frame. The
  first cut (drop the corner of least area) shortened a blade by 0.3 px at its tip, so corners
  are dropped by carrying the neighbouring sides out till they meet: the polygon only grows. The
  circles are sampled on their circumscribed 16-gon for the same reason.
- Shine in grey steps (the game's 4.1 asks for a grey glow mask): a `glow` colour's shine is its
  Oklab lightness against the file's lightest glow, 1 to 254. The game's torch (four glow
  colours) comes out in four steps, its pale core at 254 and its dark rim at 152; looked at
  beside the colour sheet, the core is white and the flame's edge grey. A file with one glow
  colour packs as before.
- `--godot`: a `SpriteFrames` `.tres` from the trimmed sheet's JSON (`adapt::godot`). Checked in a
  scratch Godot 4.8 project: the fighter's 27 clips and the torch load with no error, and a script
  built the same sheet with the game's `build_frames.gd` (on the untrimmed sheet, as the game runs
  it) and compared frame by frame: 321 frames, the same pictures, durations, loops and events. The
  first comparison found every frame different: Godot's importer fills the colour under clear
  pixels, so pictures are compared premultiplied. Rendered six frames of the heavy from the
  `.tres` and looked at them: they stand where they were drawn.
- `--godot`, the rest of what the game reads: points, areas and hulls as metadata (a dictionary a
  frame, `Vector2`, `PackedFloat32Array` and `PackedVector2Array`), and a `.tres` for each sheet
  laid out as the colour one. In Godot the packed, normal and mask frames cover the colour
  frames' pixels exactly over light, heavy and kick; the heavy's hitting frame with its hulls
  drawn from the resource: both blades inside.
- `--weapon`: the weapon on an atlas of its own (F5). Checked in Godot: the fighter's body
  exported with `weapon=0`, the weapon sheet and the effects drawn over it, against the whole
  frames. First 6.5% of the drawn pixels were off: the blade's trail (an effect: with
  `--split-fx` it goes on the effects sheet, 4.5% left) and the outline the style draws round the
  blade, which no ray meets, so the mask missed it. Drawn pixels no solid is under that touch the
  mask now go with the weapon: 0.51% left, the shading the blade puts on the body near it. The
  weapon atlas is 580x584, the body's 1078x1029.
- v0.2.0 published: the Apple-chip macOS build waited twice for a GitHub machine ("not acquired
  by Runner ... due to capacity") and ran on the third try; the Windows archive was checked
  (sums, `--version`, a golem drawn and exported) before the draft was published.
- `breathe=`: the light fighter's idle with `breathe=chest,2200,1`. A 675 ms loop with a 2.2 s
  breath at first breathed once a loop (the loop must close); now a loop shorter than a breath
  plays again till it holds one, 27 frames, 2025 ms. Frames 0, 9 and 18, the same pose: the chest,
  shoulders and helm a pixel higher at 9, the plume after them. `dead` measured on the three
  fighters: 45 to 510 ms, the long ones held wind-ups, recoveries and the rest after a death; at
  100 ms as a fault it would fail most of their blows, so it is a measure.
- `frame impact`: the light fighter's heavy, `hitstop=90 shake=1` written as `frame impact` in a
  `weight=heavy` clip: the export's hitting frame says `"hitstop": 100`, and the clip is 944 ms
  with the two settle frames (854 before). The generated in-between when the trunk jumps over
  12 px (the same roadmap item) is not done: the heavy's contact jumps 23 px in one step by
  design (a smash), and filling it would soften the blow.
- Parts for models: `part`/`end part`, `use NAME on=JOINT`, `include` inside a model. The light
  fighter's sallet, moved to round its head joint, on the medium fighter's head in place of its
  beak mask: it fits with no number changed (crests, eye slit and all). A kettle hat: first drawn
  as a long bar, because `deep=` is a ratio and I had sized it as a length; `use` no longer scales
  `deep`. At `scale=1.25 at=0,1,0` it sits wider and higher. A unit test checks a used part draws
  the very rows its solids written by hand do.
- `make --each ... --pick N --seed S`: the medium fighter with `slot helm` and `slot hs` and
  `use ${helm} on=head scale=${hs}`; `--pick 3 --seed 5` of the 4 mixes made sallet at 1 and 1.25
  and the kettle at 1.25, the same three on a second run. The cast shows each helm on the same
  body. SplitMix64 for the shuffle: no dependency.
- `build JOINT long= wide= thick=`: the light fighter at rest is 80 px tall. My first tall build
  lengthened `thigh.L` and grew 2 px: `long` lengthens the bone that ends at a joint, and the
  thigh joint sits beside the hips, so I had widened the hips. With `shin.L` and `foot.L` (the
  thigh and shin bones) at 1.2 and `head` at 1.12 it is 89 px, the knee pads, skirt and helm
  all where they belong and the boots on the ground; stocky 75 px. In the guard pose the legs
  gain less: its reaches put the feet on fixed points, so longer legs bend more.
- Doug 0.2.1 released (godot-export merged into main). `doug contact`: the light fighter's four
  clips on one sheet in 0.27 s; the hit frames and stops read at a glance (light 396 ms, heavy
  944 ms with a 90 ms stop).
- Timing the export: the heavy fighter's plain sheet 0.8 s, everything (normals, packed, mask,
  weapon, effects, Godot) 3.7 s. Found and fixed on the way: `--godot` failed after writing when
  `-o` had no `.json`. Normals and packed draw the clips a second time (62 ms becomes 384 ms) and
  the side sheets' writing is not timed: about 0.7 s of each option goes unseen by `DOUG_TIME`.
- What the agent sees: the skill had the new features, the MCP's cards did not (`build`,
  `breathe=`, `frame impact`, `--godot`, `--weapon`, `doug contact` on none). A script found 7
  lines, 19 settings and 21 options on no card; they are all on one now, a `game` card added, and
  a test reads the parsers and USAGE so it cannot happen again. The skill gained a task table,
  `reference/game.md` and two scripts (review a cast, export it for Godot), both run by the skill
  check. `motion.md` stays one file: it is all hand-drawn rows and bones, already apart from the
  model clips in `model.md`.
- The full export, timed step by step with new `DOUG_TIME` laps: 3.8 s for the heavy fighter
  with everything. Spreading the per-frame work over the cores alone did nothing: the cost was
  elsewhere. Three causes: `render_clip_bare` cloned the whole sprite (every model drawing) once
  a clip, 0.4 s of `--split-fx`; each frame was traced for its normals, its mask and again for a
  weapon, the long clip on one core; and each side sheet packed the sheet again. Now one trace a
  pose for all clips (`render::hits`), one plan for every side sheet (`aseprite::plan`), a copy
  of one clip. 2.05 s, every file the same bytes.
- Reaches from the body: `reach hand.R chest+-13,-1,4`. The light fighter's guard rewritten so
  renders the same pixels. On the tall build the difference is in the hands, not the legs as I
  had noted: a fixed point holds the hand where it was, so the taller fighter's sword dropped; from
  the chest it keeps the guard's raised sword. The roadmap note is corrected.
- Frame data. The game's `tools/migrate_moves.gd` works out each move's startup, active and
  recovery at 60 Hz from the sheet's durations and hit events. Doug now gives the same numbers
  (`check --motion`, `contact`, `metadata/frame_data` in the `.tres`): a Python copy of the game's
  rule and Doug agree on all 10 of the light fighter's blows. And named frames take their time
  from the clip's weight; no fighter of the game uses them yet, so nothing it has changes.
- Animals on one skeleton: `doug:quadruped` (the hound's joints, its walk rewritten from the
  joints, and new stances: alert, crouch, leap, land, bite, hurt, down) and its clips, built into
  Doug. A wolf, a boar and a stag share them; each is its solids and a few `build` lines. Fixed on
  the way: the bite first dropped the head (the neck turned 22 degrees: now 6, the head forward
  and the jaw open); lying down sank the chest under the ground and opened its outline; the idle
  held 360 ms at its seam. The stag kneels where the wolf lies: `move` is not scaled by a build.
- Parts off the body: `fly JOINT POINT` puts a joint, and all it carries, where the line says,
  whatever its parents do; tweens fly it from key to key. Tried on a copy of the swallow with the
  far sword on a joint of its own: the first key written from the hand's rest left the sword in
  the air beside the body, since the hand in the cut is elsewhere, so `on=hand.R` carries the
  point by the hand as posed, and the whole flight reads as a throw.
- Reactions for people: every humanoid enemy of the game writes its own hurt, dazed and die on
  the same joints. `doug:biped` gives them from the body's own `ready` stance, sized by a new
  unit, `h` (the hips' height), and `include ... yaw=70` takes the side as a parameter. Tried on
  the duelist (hips 22) and a copy of the game's skeleton guard (hips 33): the same lines fall
  each on its back and get each up. The first names clashed with the bodies' own stances
  (`struck`, `jolt`): the library's now carry what they do (`reel-`, `fall-`, `rise-`, `die-`).
  From the front (yaw 0) a fall backward does not read; at 70 it does.
- Run, guard break and a hit in the air in doug:biped. The guard break first spread the arms to
  the sides, which a side view hardly shows, then, carried by a chest leaning back, put the sword
  behind the head: the hands now go up from their rest and `aim` the weapons up. The big guard's
  run popped (stride .42h, one drawing a step): .36h and a drawing between each two keys.
- Even cadence for the game. Looked at how the fighting game plays its sheets: Godot's
  AnimatedSprite2D with times in ms, at 60 ticks a second. 74 to 95% of the frames in its sheets
  are off the tick (22, 34, 21 ms), so a drawing is shown one tick, then two; and with whole ms
  (17, 16, 17) a frame can start and end between two ticks. `--ticks 60` rounds the running time
  at each frame's end to a tick (a loop each frame alone, so a walk stays 2, 2, 2) and writes a
  tick a thousandth short. Simulated playback of the top-down light fighter: every drawing for
  its ticks, against 8 of 33 off in the heavy before; frame data the same.
- Seams. The game's `play()` starts every clip on its first frame, so the body jumps from where
  the last clip left it. `seam A B` writes the in-betweens from A's last pose to B's first as a
  clip `A>B`; on the top-down light fighter, walk>light, dash>light, idle>block and block>idle
  read as moves. It needs the game to play `A>B` before B, and a loop left in its middle still
  jumps.
