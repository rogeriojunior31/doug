# Sprites (engine v2)

A sprite is a text file (`.char`) holding a drawing as a **region grid**, one char per pixel
naming the part it belongs to, and a **style** (`.style`) that turns the grid into pixels. The
plan behind it is in [engine-v2.md](engine-v2.md). An AI agent should read the skill,
[`skills/doug-sprites/SKILL.md`](../skills/doug-sprites/SKILL.md), which walks the same steps with
checks, recipes and pitfalls. New to Doug? [getting-started.md](getting-started.md) comes first.

## Start in five minutes

```sh
cargo build --release
PATH="$PWD/target/release:$PATH"          # in Git Bash on Windows too; or call target/release/doug
mkdir -p out/try && cd out/try

# 1. A small character to start from
cp ../../skills/doug-sprites/starter/goblin.char imp.char

# 2. Draw it, 10 times enlarged, and open imp.png
doug sprite imp.char -o imp.png --scale 10

# 3. See the drawing one char per pixel; edit the rows in imp.char (or paste this block over them)
doug sprite imp.char --grid -o imp.grid.txt

# 4. Its idle clip: imp_idle.png (frames in a row), .json (durations), .gif, .txt
doug sprite imp.char --clip idle -o imp_idle --scale 6

# 5. A sheet for a game engine: imp_sheet.png and Aseprite-style JSON
doug export imp.char --format aseprite -o imp_sheet.json

# Or a warrior from the humanoid template in one command
doug new ../../examples/vults/humanoid.char --set name=hero --set head=head-condor --set weapon=spear -o hero.char
doug sprite hero.char --clip attack -o hero_attack --scale 4
```

The file is plain text: change a `ramp` line's colours, a `region` line's ramp, or chars in the
rows, and render again. The rest of this page is the reference.

```
doug sprite examples/vults/knight.char -o knight.png --scale 8     # a picture, 8x enlarged
doug sprite examples/vults/knight.char -o knight.png --view front  # another drawing of him
doug sprite examples/vults/pyromancer.char -o odd.png --odd        # the odd frame (flicker, sparks)
doug sprite examples/vults/knight.char -o knight.txt               # pixel text, to compare
doug sprite examples/vults/knight.char --grid -o knight.grid.txt    # the region grid, to edit
doug sprite examples/rig/rigman.char --bones -o rig.png --scale 8   # the bones over the drawing
doug sprite examples/vults/knight.char --every-clip -o out/clips                  # every clip as pixel text, one run
doug sprite examples/vults/knight_motion.char --angles sword --compare -o sword.png --scale 8
    # a held weapon's angle sheet (under each angle turned live); -o sword.txt: angle blocks to paste
doug check examples/vults/knight_motion.char                        # held items show in every frame
doug check examples/artist/castellan.char --motion                  # pops, head jumps, stillness, cadence
doug lint examples/vults/knight.char                                # artist quality checks (see Lint)
doug look imp.char --clip idle [--frames 0-3] [--area 4,4,20,20]     # a few frames large, and what moved
doug live [DIR|FILE] [--port N] [--no-open]                         # a page in the browser that follows every change
doug notes imp.char [--done N "ANSWER"] [-o MARKED.png]              # the notes left on that page
doug watch imp.char [--clip idle] [-o OUT] [--scale 6]              # re-render on save, one-line lint summary
doug scene examples/scene/cloister.scene -o duel.gif               # characters and scenery on one picture (see Scenes)
doug sprite examples/vults/knight.char --clip signature -o out/slash --scale 4
    # every frame of a clip: out/slash.txt (pixel text), .png (sheet) + .json, .gif
doug sprite examples/vults/knight.char --clip signature \
    --beside examples/vults/knight_motion.char:slash -o out/compare.gif --scale 8
    # two clips side by side on one timeline
doug new examples/vults/humanoid.char --set head=head-turkey --set weapon=staff --set hold=side -o my.char
    # a new character from a template: a plain .char to edit (see Templates)
doug sprite examples/vults/humanoid.char --set head=head-condor -o try.png --scale 6
    # a template drawn directly, its slots set on the command line
doug export examples/vults/knight.char --format app -o knight.json        # an app sheet (see Adapters)
doug export examples/vults/knight.char --format aseprite -o knight.json   # Aseprite JSON + knight.png
doug sprite examples/artist/hunter.char --palette crimson -o hunter_red.png --scale 8   # a colourway
doug export examples/artist/hunter.char --format aseprite --palette all -o hunter.json  # one sheet per colourway
doug sprite examples/artist/castellan.char --normals -o castellan_n.png      # its normal map
doug sprite examples/artist/castellan.char --light all -o lit.png --scale 4  # as drawn, day, dusk, night, neon
doug sprite examples/artist/courier.char --light neon --rim '#ffe070' -o c.png  # neon: magenta key, a rim on the far edge (--rim sets its colour)
doug sprite examples/artist/castellan.char --gradient gen=#4a7a5a:6 -o jade.png   # a gradient map: every colour by its lightness through a ramp
doug sprite examples/artist/castellan.char --gradient '#1a1020,#4a2030,#9a3a30,#e08040,#f8d890' -o ember.png
doug sprite examples/artist/castellan.char --mirror -o left.png   # facing the other way
doug sprite examples/artist/castellan.char --silhouette -o shadow.png --scale 4  # filled black: does it read by its shape alone? (--silhouette '#rrggbb' for another colour)
doug sprite examples/artist/castellan.char --upscale 2 -o big.png --scale 3  # MMPX 2x: diagonals smoothed, no new colour
doug export examples/artist/courier.char --format aseprite --upscale 2 -o c2.json  # the sheet at 2x
doug sprite examples/artist/castellan.char --water --light night -o pond.png --scale 5  # at a water's edge, its reflection rippling
doug sprite examples/artist/monk.char --clip idle --water '#2a4a5a' -o monk_pond.gif --scale 5  # the ripple moves frame to frame
doug export examples/artist/castellan.char --format aseprite --normals -o c.json  # + c_n.png, frame for frame
doug export examples/artist/castellan.char --format aseprite --split-fx -o c.json # body in c.png, smears, dust and afterimages in c_fx.png
doug import knight.json -o knight_sheet.char                             # a sheet as an editable .char
doug diff a.json b.json                                                  # two sheets, frame by frame
```

Pixel text lists the frame's colours, one letter each in order of first use, then letter rows:
two frames are pixel-identical exactly when their pixel text is byte-identical.

## Make and spec

`doug make FILE.char` is the whole loop in one command. It writes a folder (`out/NAME`, or `-o DIR`):

| File | Holds |
|---|---|
| `look.png` | Every drawing and view, and every clip's pictures with their frame numbers (one held over several frames is shown once, a clip of more than 24 as an even choice), as large as fits about 1560 pixels |
| `CLIP.gif` | Each clip (`--scale N` sets its size) |
| `fix.png` | When a check found pixels: the worst picture of up to six rules, those pixels framed in magenta |
| `report.json` | The same report as data (`--json` prints it): `result`, the files, `clips`, and `todo`, each with `rule`, `grade`, `what`, `where`, `in` (the materials), `found` and `fix` |

It prints what to fix, worst first: the rules of `doug lint --clips`, `doug check` and
`doug check --motion` together, each once with every place it was found and how to fix it (the advice
for a model differs from the one for rows). Two checks are its own: `magenta` (a char with no
`region`) and `edge` (the body cut off at the canvas's left, top or right edge). It exits non-zero
when something fails. `--clips A,B` keeps to some clips, `--set` and `--palette` work as elsewhere. A
mistake in the file is shown with its line and the card to read.

`doug spec [TOPIC]` prints the language on short cards built into the program: `start`, `model`,
`stance`, `clip`, `frame`, `item`, `colour`, `rows`, `rig`, `style`, `cast`, `scene`, `fix` (what each fault means), or
`all`. The whole files on the cards are drawn and checked by the unit tests.

`doug new STARTER -o NEW.char` writes a whole file built into the program, named after the new file:
`golem` (a creature, with variants), `duelist` (a person with a drawn face, hair and a loose cape, and a game's whole set from 4 sides: idle, walk, lunge, hurt, die; `--variant above` for a game seen from above), `hound` (an animal on four legs, walking), `shrine` (scenery, with
a flame), `burst` (an effect: a blast that turns to smoke) or `alchemist` (a hooded person with two weapons).

For a model, `make` names the solids each fault is on (`on:`, as the file writes them) and adds two
checks: `hidden` (a solid of which no picture shows a tenth) and `narrow` (an eye that a view turned
60 degrees or less narrows to 1 pixel).

```sh
doug spec start
doug new golem -o rocky.char
doug make rocky.char
doug make rocky.char --variant all      # out/rocky/cast.png: every version side by side
```

### Casts: many versions of one character

`variant NAME SLOT=VALUE ... [palette=NAME]` names a version of the character: values for its slots
(see Templates) and a colourway. `--variant NAME` on `make`, `sprite`, `lint`, `check`, `export` and
`watch` reads the file as that version (a `--set` beside it wins). `--variant all`:

- `doug make`: the plain character and every variant, a folder each (`out/NAME/VARIANT`), and
  `cast.png` with all of them side by side, at one scale; a line each with what was found.
- `doug export`: a sheet each, `OUT.VARIANT.json`.
- `doug lint`: each linted as its own sprite.

`doug make --each SLOT=A,B,...` (or `--each palette=A,B`) makes every mix of the values given, up to
64, with no `variant` lines. `--pick N --seed S` makes N of the mixes instead (1 to 64, chosen
from as many as 65536), the same ones for the same seed: a crowd of soldiers that differ in helm,
size and colours, written once (`doug make guard.char --each helm=sallet,kettle --each hs=1,1.25
--each palette=dusk,frost --pick 6 --seed 3`). In a model, `scale=K` sizes the figure and `when=VALUE:A,B` keeps a solid
only for some values.

### Every clip on one sheet

`doug contact FILE.char [--clips A,B] [--scale N] [-o OUT.png]` writes `out/NAME/contact.png`: a
row of frames a clip, each cut to the clip's one box so what moves shows, under its number and
time in ms. A frame with an event is framed yellow with its events under it; the hitting frame is
framed red with `stop MS`, its hit-stop folded in. Each clip's title says its frames, its length
(hit-stop included) and `loop`. One look checks a whole fighter's timing: where the hit lands,
how long it holds, which clip is too slow.

### Doug's own skeletons

`include doug:NAME` reads a file built into Doug, anywhere, as `include FILE` reads one beside the
file; `doug spec NAME` prints it. `doug:quadruped`, first in a model block, is an animal on four
legs: hips, chest, neck, head, jaw, tail, hind legs `thigh`, `shin`, `paw` and front legs `arm`,
`wrist`, `hand` (`.L` and `.R`, the paws `steady`), about 30 px tall, and the stances rest,
breathe, alert, walk-a, pass-a, walk-b, pass-b, crouch, leap, land, bite-wind, bite, hurt and
down, every reach written from a joint. `include doug:quadruped-clips` after the model gives it
idle, walk, bite (`event=hit`), pounce, hurt and die, at yaw 70; a clip written after with the
same name replaces one. The animal's own lines are its solids, written for the skeleton as it
stands, its colours, and `build` lines for another animal of the same clips: `doug new beast` is a
wolf, `examples/beasts` a boar (legs .7, body 1.3 thick) and a stag (legs 1.7, neck 1.5). A
`move` in a stance is kept as written, so a long-legged animal kneels in `down`.

`doug:biped`, last in the model block of a person (joints hips, chest, head, arm, elbow, hand,
thigh, shin, foot, as `doug new duelist` has them), after a stance of its own named `ready`
(`stance ready from=guard`), gives the stances of being hit and knocked down: reel-hit,
reel-jolt, reel-daze1, reel-daze2, fall-tip, fall-flat, rise-sit, rise-kneel, die-knees and
die-heap, reel-open, air-hit, air-turn and run-a to run-d, each from `ready`, so the hands keep
their grip. `include doug:biped-clips yaw=70` after the model gives run (a loop), hurt, recoil,
guardbreak (the arms flung up, held 160 ms), dazed (a loop), juggle (hit in the air, landing on
its back), fall (`event=land`, on its back), getup and die (on its face), with the motion faults of a blow and a fall allowed with their reasons. A clip
of the body's own written after it replaces one.

After the file's name, `include FILE KEY=VALUE` fills the file's `${KEY}`; a `param KEY DEFAULT`
line in the file says what it takes and the value when the include gives none
(`doug:quadruped-clips` and `doug:biped-clips` take `yaw`, 70).

### A close look

`doug look FILE.char --clip NAME --frames 4-7` writes up to 4 frames on one large picture, with rulers
in the drawing's pixels (those of every report and note). Beside each frame is what moved since the one
before: green is new, red is gone, yellow changed tone, and what stood still is dark. A torso that
slides over a skirt left behind, a limb that jumps, a part that stays: all show at once there, and
hide in the small pictures of `look.png`. The text lists what the checks found in each frame, where,
and the next frames to look at. With no `--frames`, the first 4; with no `--clip`, the main drawing or
a `--view`. `--area X0,Y0,X1,Y1` enlarges one part. It writes `out/NAME/look-CLIP-4-7.png`, or `-o`.

### The live page

`doug live [DIR|FILE]` opens a page in your browser that shows the characters and scenes of a folder
(and the folders in it) as they change, from the first sketch to the finished clips. It goes to
whatever file changed last, and to the clip that is new in it, while "Follow my agent" is on.

- **Play**: each clip at its own times, at 1x, 0.5x or 0.25x, frame by frame (Space, Left, Right), with
  the frame before behind it (onion skin), on several grounds, enlarged by whole steps. Frames count
  from 0, as in the file and in every report.
- **Notes**: paint over what is wrong with the brush (four sizes; Undo, Clear) and write why. Shift+click
  another frame, or paint on it, and the note covers all the frames between; "Whole clip" covers the
  clip, and a note with nothing painted is about the whole picture. `doug make` and `doug notes` tell the
  agent the clip, the frames and the area's place on the drawing, with the solids and materials in it,
  and `-o` outlines it on the first, middle and last frames. `--done N "ANSWER"` answers note N, and the
  answer shows on the page. An agent that is not working is not woken: the page gives you the line to
  tell it.
- **Versions**: every text of the file that reads is kept, up to 300, named by what it changed. Pick one
  to see it beside the present one, both playing, or to go back to it; what was there is kept too. A
  version is the file's own text: a style or library it reads is taken as it is now.
- **Checks**: what `doug make` would list, each with its frame.

A file that does not read keeps its last picture, with the message over it. Versions and notes are
files in `out/NAME/` beside the character: `versions/` and `notes.json` (`scene-notes.json` for a
scene). The page is served to this computer only (127.0.0.1, port 4177 or the next free one; `--port`
sets it), refuses requests that other sites send, loads nothing from the network, and stops with the
command. `--no-open` only prints the address.

### For agents: the MCP server

`doug mcp [--dir DIR]` serves the same work over the Model Context Protocol on stdin and stdout, so an
agent writes a character and sees the picture in one call, with no other tool. `doug setup claude`
connects Claude Code (it writes the agent skill, which is inside the program, to
`~/.claude/skills/doug-sprites`, and runs `claude mcp add`); `doug setup agy` connects Antigravity
(writes `~/.gemini/config/skills/doug-sprites` and runs `agy mcp add`; in a Doug checkout
`.agents/skills.json` also loads the skill automatically); `doug setup` prints what to paste for
other apps ([getting-started.md](getting-started.md)); `doug setup skills` writes this program's
skill over the ones already installed, as after an update. `doug update` installs a newer release
the way this copy was installed (`--check` only asks); once a day a command says when one is out
([getting-started.md](getting-started.md#updates)). `--dir` is the folder relative names are in,
made when it is not there, for an app with no project folder.

| Tool | Work |
|---|---|
| `doug_spec` | The cards |
| `doug_new` | A starter written to a file, and its text |
| `doug_make` | The picture, the list and the marked pixels. `edits` (each `old` text, there exactly once, becomes `new`) or `text` changes the file first; edits that would break it write nothing. `text` with no `file` is a preview |
| `doug_scene` | A scene's twelve moments, or the one `at` a time, and its GIF; `edits` and `text` as above |
| `doug_contact` | Every clip on one picture, each frame's ms, events and hit-stop marked |
| `doug_look` | Up to 4 frames of a clip, or a drawing, large, with rulers, what moved and what the checks found in each |
| `doug_live` | The live page of the server's folder, opened in the user's browser (`open: false` only returns the address); it ends with the server |
| `doug_notes` | The user's notes on a file, with their pixels marked; `done` answers them. `doug_make` also gives those that wait |
| `doug_read` | A file's text, or the `.char` and `.scene` files in the folder |
| `doug_export` | An Aseprite-style sheet; `hitstop` `data` gives the hit-stop as data, `trim` packs it, `points` names points each frame carries, `areas` joints whose hit areas it carries, `colours` cuts it to that many colours (see Aseprite) |
| `doug_build` | A jobs file run as `doug build` does: each line an export or sprite command; `at_once` lines at a time; lines unchanged since the last build are skipped unless `force` |

It also has ready requests (`draw`, `animate`, `scene`), which Claude Code shows as
`/mcp__doug__draw` and so on. It speaks protocol 2026-07-28 and the
earlier ones that open with `initialize` (2025-11-25 back to 2024-11-05). It reads and writes the
files the agent names, with the rights of whoever starts it.

## `.char` lines

| Line | Meaning |
|---|---|
| `sprite NAME WxH` | Name and size in pixels |
| `style FILE` / `include FILE` | Read another file's lines here (path relative to this file) |
| `ramp NAME #c0 #c1 ...` | A material's tones, dark to light (2 or more; the shade pass is tuned for 4) |
| `glow #c ...` | Colours that give light (a lit tip, an eye, a flame): `--light` leaves them as drawn and pools their colour on what lies near them (further for a lantern's pane than an eye's slit, more as the scene darkens: none by day), and lint does not count them as stray pixels |
| `ramp NAME gen=#base [steps=7] [hue=20] [sat=0.45] [spread=L]` | A generated, hue-shifted ramp made in Oklab (see Ramps) |
| `ramp NAME from=#dark,...,#light [steps=7]` | A ramp through key tones, the in-betweens even in Oklab (see Ramps) |
| `palette NAME RAMP=#c0,#c1,... RAMP=gen:#base ...` | A colourway: the named ramps replaced, each in full (as many steps as it has) or regenerated around a new base with its own `gen=` settings. `--palette NAME` on `sprite`, `lint`, `check`, `export` and `watch` reads the file in it (angle sheets included); `export --palette all` writes `OUT.NAME.json` per colourway. Below the ramps it names |
| `variant NAME SLOT=VALUE ... [palette=NAME]` | A version of the character (see Casts) |
| `region C RAMP` | Char `C` is shaded from a ramp |
| `region C RAMP tone=N` | Always step `N` of a ramp, never shaded |
| `region C #rrggbb` | One flat colour. A char is defined once per file (twice is an error; a file that `extends` another may redefine its parent's) |
| `region "#" ...` | Quote a char a line would read as a comment or a quote |
| `mark X0,Y0 X1,Y1 C` | A seam: a 4-connected stroke of `C`, only over ink, main drawing only |
| `glint X,Y [on=CHARS]` | Two bright pixels from (X, Y) rightwards, optionally only over some chars |
| `lamp X,Y r=R #rrggbb` | A local light (half pixels allowed) |
| `flicker C #rrggbb` | A flat region's colour on odd frames |
| `spark F X,Y` / `sparks-need C` | Spark pixels on even (0) or odd (1) frames, only while `C` is drawn |
| `rows` ... `end` | The drawing, one row per line, tokens separated by spaces: a run is a count then a char (`8. 5h k 2y k 7v` is 8 empty, 5 `h`, `k`, 2 `y`, `k`, 7 `v`); any other token is its chars, one per pixel (`..hhk`). A row shorter than the width is padded with empty cells, a longer one cut |
| `view NAME` ... `end` | Another drawing of the same character |
| `group NAME SEL` | A named selection of cells clips move (`group head chars=hvyk rows=0-10`) |
| `bone NAME SEL pivot=X,Y [parent=BONE] [tip=X,Y] [fill=F] [behind] [steady] [visible=F] [method=M] [angles=N] [limit=A0,A1]` | A bone of the rig: it owns the cells `SEL` takes and turns about `pivot`; see Bones. `angles=N`: drawn from an angle sheet (see Angle sheets) |
| `angle BONE DEG at=X,Y KEY=COLOUR ...` ... `end` | An approved entry of a bone's angle sheet: literal rows (one char per pixel, `.` empty), the top-left cell at (X, Y) in the drawing, each char's colour (see Angle sheets) |
| `piece NAME chars=CHARS pivot=X,Y [angle=A] [rows=A-B] [cols=A-B] [fill=X,Y0-Y1,C] [smooth]` | Part of the drawing a frame can place again, turned (a held weapon); `smooth` turns it with clean edges, see below |
| `pic NAME C=COLOUR ...` ... `end` | A small picture, literal rows (one char per pixel), each char's colour; a char with no colour of its own takes its flat `region`'s colour |
| `clip NAME [canvas=WxH] [at=X,Y] [room=N or L,T,R,B] [dirs=D] [overlap=N] [weight=W] [from=STANCE] [breathe=JOINT[,MS[,PX]]] [loop] [floor] [steps]` ... `end` | An animation, see below; `dirs` makes a model's from every side (see Clips from every side) |
| `sheet KEY [JSON]` | A field the sheet adapter writes (see Adapters): carried as written; the core does not read it |
| `lint allow hue RAMP because REASON` | The ramp breaks the lint's hue rule on purpose, for that reason (see Lint) |
| `lint allow motion CLIP because REASON` | The clip breaks the motion checks on purpose (a roll turns the whole body, so its head jumps): `doug check --motion` prints its faults and the reason, and passes it; `doug lint` leaves out its `pop` |
| `lint allow effect CLIP because REASON` | The clip is an effect (fire, smoke), with no body: the outline, tone and motion checks leave it out |
| `lint allow tile DRAWING because REASON` | The drawing (`main` or a view) is a tile, or a layer of a stage, that fills its canvas: the outline, silhouette, edge and tone-count checks leave it out |
| `require clips A,B,...` | The game needs these clips: `doug check` prints each one missing and fails |
| `require event NAME in A,B,...` | Each of these clips has a frame with `event=NAME`: `doug check` prints each one without it and fails |
| `game hit=JOINT,... hurt=JOINT,... points=NAME,... hull=N ticks=HZ` | What `doug export --scene` reads when its command line does not say it (a flag written there wins): the `--areas`, `--hurt`, `--points`, `--hull` and `--ticks` of the game's scene, so its job is `export FILE.char --scene -o art/NAME.json`; any setting may be left out |
| `require colours N` | The drawing and its clips (those `--clips` names, or all) use at most N colours together, a game's indexed palette (2 to 256): `doug check` renders them, prints how many and, when over, fails naming the nearest pairs (in Oklab) to make one |
| `lint allow props CLIP because REASON` | The clip turns or hides its held items on purpose (a roll turns the weapon with the body): `doug check` prints those frames and the reason, and passes them |

`doug sprite FILE.char --grid -o OUT.txt [--view NAME]` writes a drawing's region grid as a
`rows` (or `view NAME`) block, one char per pixel, indented under an x ruler with a `# y=N`
comment every ten rows: paste it over the block, edit chars in place, render again. A blank line
in a drawing block is not a row (write `.` for an empty one).

Rows may be pasted from code as they are: on a line with quotes, each quoted string is one row
(`"", "12. 4h", "10. 8h",`). A comment starts with `# `; inside a `rows` or `view` block, where
`#` can be a region char, only a whole line starting with `# ` is a comment.

A colour in a `pic`, a clip or an item is `#rrggbb` or `RAMP:STEP`, a step of a ramp defined
above it (`plateS:3`).

## Models

A `model` ... `end` block describes the character as joints and simple solids instead of rows of
pixels. When the file is read, Doug poses it, draws it at final size with no anti-aliasing and
turns each picture into an ordinary drawing, so styles, clips, lint, light and exports work on it
as on drawn rows. It goes below the `sprite` and `ramp` lines and above the clips that use it.

Coordinates are X,Y,Z in pixels: X to the character's left, Y up, Z the way it faces; 0,0,0 is the
ground between the feet. `examples/artist/alchemist.char` and
`skills/doug-sprites/starter/golem.char` are whole characters.

| Line | Meaning |
|---|---|
| `model [foot=X,Y] [pitch=DEG] [light=X,Y,Z] [scale=K]` | Opens the block. `scale` draws the figure K times as big round `foot` (the canvas stays); `foot` is where 0,0,0 sits on the drawing (default the middle, 2 above the bottom); `pitch` how far the view looks down (default 0); `light` points toward the light and stays with the view (default from the upper left) |
| `joint NAME [PARENT] X,Y,Z [axis=X,Y,Z] [loose=K] [spring=F,Z] [steady] [mirror]` | A joint at rest; its parent is above it. `axis` is what `aim` points (default up); `steady` keeps its own direction whatever its parents do (feet); `loose` (0 to 5, 1 a braid) lets it swing by itself in clips, below; `mirror` on a `NAME.L` or `.R` joint makes its twin |
| `solid JOINT RAMP\|#rrggbb SHAPE ... [folds=N] [strands=N] [smear=RAMP] [when=VALUE:A,B] [mirror]` | A solid carried by a joint, placed as at rest. `when` keeps it, with its cuts, only while VALUE (a slot, `${hat}`) is one of those listed. `folds` ripples its surface; `strands` parts it into N locks round a ball's crown or along a limb (hair, a pleated cape); `smear` is a blade's trail ramp (default its own) |
| `cut SHAPE ...` | Cuts a shape out of the solid above (and its twin) |
| `part NAME` ... `end part` | A part (a helm, a shield, a pauldron): `solid`, `cut` and `point` lines written round a joint `@` standing at 0,0,0. Nothing is drawn till it is used |
| `use NAME on=JOINT [at=X,Y,Z] [scale=K] [mirror]` | The part on that joint: its points moved to where the joint stands at rest (and `at` further), points and lengths (`r`, `size`, `round`, `width`, `tall`) K times; `mirror` puts it on the twin too. A helm swap is one line |
| `build JOINT [long=K] [wide=K] [thick=K] [mirror]` | Reshapes the body when the block ends: the bone from the joint's parent to it K times as long (`long`; the thigh's length is `build shin.L long=`), its offset across K times (`wide`: shoulders, hips), the solids the joint carries K times as thick (`thick`). What a joint carries moves with it, or stretches along its bone toward the child it lies by; reaches, points and faces follow; the feet (`steady`) stay on the ground. 0.25 to 4. With slots (`long=${legs}`) one file makes many builds |
| `include FILE` | Inside the model: that file's lines read as if written here (a library of parts, shared by several bodies). `doug:NAME` is one of Doug's own, built into the program: `include doug:quadruped` (below) |
| `point NAME JOINT X,Y,Z` | A named point the joint carries, given as at rest (a blade's tip: the blade's far end); `export --points` says where it is in every frame. A joint's name is a point too |
| `face NAME JOINT X,Y,Z front=ROWS [quarter=ROWS] [side=ROWS] CHAR=RAMP:STEP\|#rrggbb ...` | A face drawn by hand over the joint's solids, below |
| `stance NAME [from=OTHER]` | Starts a stance, from a copy of another; the six lines below fill it |
| `turn JOINT LEAN,TWIST,TILT` | Turns a joint, in degrees: lean forward, twist about the vertical, tilt sideways |
| `move JOINT X,Y,Z` | Moves a joint from its rest place. A number ending in `h` in a `move`, `reach` or `fly` is times the hips' rest height (the root joint's height above the ground): `move hips 0,-.8h,0` lays a small body and a tall one down alike |
| `size JOINT K\|X,Y,Z` | Draws the joint and all it holds K times as big (0 to 20; 0 hides it), or so many times along each axis of the rest pose: squash and stretch, a flame that grows, smoke that thins |
| `fly JOINT X,Y,Z\|FROM+X,Y,Z\|FROM [on=JOINT] [turn=LEAN,TWIST,TILT]` | Takes the joint and what hangs on it off the body: its rest place on the point, turned so, whatever its parents do (a thrown sword on its own `sword.R` joint, a cut arm, a helm knocked off). The point is written as a `reach`'s; `on` puts the point and the turn in that joint's frame as the stance poses it, so a throw's first key leaves from the hand. A tween flies straight from one key to the next and turns the short way: a spin is a key every 90 to 120 degrees, and its rest a last key on the ground (`fly sword.R -12,1.6,58`). A `reach` on or under a flown joint is left out |
| `reach JOINT X,Y,Z\|FROM+X,Y,Z\|FROM [on=JOINT] [bend=X,Y,Z]` | Puts a hand or foot on a point by bending its two parents; `on` has another joint carry the point; `bend` is the way the elbow or knee points. `FROM+X,Y,Z` is the point from joint FROM's rest place (`FROM` alone: that place), the same drawing as the point written out, and a `build` that moves FROM moves the point with it: hands written from the chest and feet from their own rest give a stance every build of the body can share |
| `aim JOINT X,Y,Z` | Points the joint's `axis` in a direction |
| `face NAME` | In a stance: wears that face |
| `show VIEW [stance=NAME] [yaw=DEG]` | Makes a drawing: `main` is the main one, any other name a view. Yaw 0 faces the viewer, 90 the right, 180 away |

**Faces.** Solids under 1.5 pixels break up as they turn, so eyes and mouths are drawn: rows from top
to bottom split by `/`, `.` for nothing, other chars coloured by `CHAR=RAMP:STEP` (0 the darkest) or
`CHAR=#rrggbb`. `front` serves a head turned under 22 degrees from the viewer, `quarter` (else
`front`) to 67, `side` to 118; past that no face shows. Draw the turned ones facing the screen's
right; Doug flips them. X,Y,Z is where the drawing's middle lies, a little inside the front of the
face, so it moves across the head as it turns. What stands before the face still covers it. The first
face of a joint is worn until a stance says `face NAME`.

```text
  face calm head 0,41.8,3.4 front=ll...ll/ek...ke/...s.../......./..mm... quarter=ll.ll/ke.ke/...s./...../..mm. side=.ll/.ke/..h/.../..m l=hair:0 k=linen:3 e=coat:0 s=skin:1 h=skin:3 m=hair:1
```

**Loose joints.** In a clip, a `loose` joint lags when the body moves it, swings past and settles, by
the frames' own times; a loop swings into itself. Its `axis` is the way it hangs (a braid:
`axis=0,-1,-.25 loose=1`). Chain two for a whip. Stances and `show` draw it at rest. Stances may still
`turn` it: the swing is added. `skills/doug-sprites/starter/duelist.char` has faces and loose hair.

`spring=F,Z` (with `loose=`) sets the joint's own spring: F swings a second (0.5 to 12, default
2.4) and Z the damping ratio (0.05 rings on, 1 settles without swinging past, default .35). Any
joint can be loose, a hand too: `joint hand.L ... loose=.5 spring=3,.4` makes the blade it holds
lag on the wind-up and overshoot on contact. Give each hand its own (write the `.R` joint instead
of `mirror`) and two blades stop moving in parallel. At 60 ms frames a spring above about 5 has
swung past and back within a frame: keep held blades at 3 to 5.

**What the drawing cleans up.** A straight blade (`curve` 0.3 or less) turns up to a few degrees to a
slope whose steps are even; a silhouette that steps 1, 4, 1 gets a pixel so the steps change
steadily; in a loop with `loose` joints, a pixel that alone changes and comes back is held still.

Shapes:

| Shape | Is |
|---|---|
| `ball X,Y,Z r=R\|RX,RY,RZ` | A ball or an ellipsoid |
| `limb X,Y,Z X,Y,Z ... r=R\|R0,R1\|one a point [flat=K across=X,Y,Z]` | A rounded tube through points, tapering; `flat` squeezes it K times along `across` |
| `box X,Y,Z size=X,Y,Z [round=R]` | A box, its edges rounded |
| `drum X,Y,Z r=R [tall=H] [deep=K]` | An upright cylinder; `deep` scales it front to back |
| `cloth y=HEM,TOP r=HEM,TOP [deep=K] [open=W] [folds=N] [at=X,Z]` | A skirt, coat or cape; `open` leaves a gap in front, `folds` pleats it, the pleats opening toward the hem |
| `blade X,Y,Z X,Y,Z [width=W] [curve=C] [edge=X,Y,Z]` | A blade from guard to point; `edge` is the side that cuts |

In a clip, `stance NAME [yaw=DEG] [trail=JOINT,...]` gives a frame its picture. The yaw carries on
from the frame before. In-betweens (`tween=`) swing each joint, so a hand moves on an arc, and a
foot on the same point in both stances stays planted. `trail` smears the blades of those joints from
where they were in the frame before. The other frame lines (`hitstop=`, `shake=`, `shift`, `fx`,
`over`) work as usual, so a pixel can be corrected in one frame with `over` or `set`.

```text
clip cut
frame 90
  stance wind yaw=80
frame 35 tween=2 ease=in
  stance hit trail=hand.R
frame 45 hitstop=50
  stance hit
end
```

A ramp's cells are a group of the ramp's name (`group` lines may replace it), and lint counts each
ramp as one material. 

### Clips from every side

`clip NAME ... dirs=D` on a clip of stances writes it once and makes a clip a way, `NAME-WAY`: D is `4`
(down, right, up, left), `8` (the diagonals too), `diagonal` (those four alone, for isometric games)
or names (`dirs=right,left`). `down` faces the viewer; the names say where the figure goes on the
screen. Each way is drawn, not mirrored: the light stays where it is and a weapon stays in its hand.
The first stance's `yaw` is the way itself, and a later `yaw=` turns from it.

An effect must turn with the figure, so in such a clip every item is placed on the model:
`on=JOINT` puts its points at that joint (`0,0`, or left out, is the joint; other points are pixels
from it), `rest=X,Y,Z` at a point the joint carries, given as at rest like a solid's, and `on=ground`
at a point that turns with the figure and does not move with its pose. An `fx`
whose point the figure hides is drawn beneath it. `on=` works in any clip of stances.

```text
clip walk loop dirs=8
frame 60 tween=2
  stance step-a
  fx puff #8a8490 r=1 on=ground rest=4,1,-8
...
```

`doug make` shows each way once in `look.png` and all their frames in `NAME-ways.png`; `--clips NAME`
means every way, `--clips NAME-up` one. An export has a row and a tag a way. For a game seen from
above, `pitch=30` to `40` on the `model` line, and `foot=` higher, as near feet are drawn lower.

## Clips

A clip is a named list of frames. Each frame starts from a drawing, poses its region grid with
**operations** before the style runs (so the frame is shaded as one whole drawing and never smears),
then puts the body on the clip's **canvas** with **items** drawn around it:

```
clip slash canvas=64x44 at=2,8 floor loop
frame 220
  view bare
  cut chars=sgq fill=side
  move upper by=-1,0 fill=below
  over piece weapon 21,10 angle=-90
  over pic fist-iron 19,8
frame 70
  move head by=0,1 fill=below
  shift 0,-2
  recolor y #ffffff
  fx arc 19,15 r=19 from=-150 to=0 #eef3f7 width=3 inner=#bcc6d2
end
```

Clip settings: `canvas=WxH` is the frame size (the sprite's size by default), `at=X,Y` where the
sprite's top-left pixel sits on it, `loop` marks a looping clip, and `floor` makes the ground hold
the feet: a body shifted down past the sprite's bottom keeps its lowest rows and everything above
comes down onto them (the legs a step shorter) instead of sinking out of the frame. `room=L,T,R,B`
(or `room=N` on every side) adds empty cells round the drawing for the clip's operations, so a
part moved or turned out past the drawing (a sword swung out in front) is kept and shaded instead of
cut off; coordinates stay the drawing's, and the floor stays the drawing's bottom row.

`overlap=N` (a model's clip; N a percent, 0 to 60) breaks a move down each chain instead of
moving every joint at once: a joint waits N% of the move behind its parent, so the hips lead, the
chest follows, then the arm, the hand and the blade it holds, each making up the rest by the key.
Every key pose is drawn exactly as written; only the in-betweens change, so a swing drags behind
the body and a recovery settles from the trunk out. Each joint that starts late eases over its own
part of the move, so it lands as softly as the hips. 15 to 25 reads as weight; past 40 the limbs
seem to snap at the end of each move.

`from=STANCE` on a model's clip is where a first key with `tween=N` comes from: its N frames
then move out of that stance (the guard, say) into the key, the last of them the key itself.
Without it, outside a loop, such a key is the same picture N times (a hold, which a game counting
frames may want). Its frame count does not change either way.

`steps` on a model's clip makes a planted foot step instead of slide: where two poses put a
`steady` foot (`reach foot.L ...`) on the ground at the same height but a unit or more apart (up
to 24), it goes there along the ground smoothly and lifted in an arc a third of the way's length
(3 units at most), down on both keys. Without it the foot is left to the leg's joints between the
two and drags, or dips through the floor. A lunge's recovery is the case it is for.

`breathe=chest` on a model's clip lifts that joint (and what hangs on it) and lets it back, a
breath every 2200 ms and 1 px high unless it says (`breathe=chest,3000,2`), on top of the clip's
own poses: a held pose keeps breathing, and the loose joints follow the lift. A loop holds a
whole number of breaths; one shorter than a breath plays again until it holds one (an idle of
675 ms becomes 2025 ms, each round a different moment of the breath), so it still closes.

`weight=light|medium|heavy` on a clip gives what a blow of that weight has, where the clip does not
say it itself: on a model an `overlap` of 10, 18 or 25; a `settle` of 40, 60 or 90 ms on every frame
with a `hitstop=` (write `settle=0` on one to keep it still); and the last key, a recovery of
`tween=3` or more with no `ease=` or kind of its own, lands with `ease=back`.

### Selections

Operations pick cells with a selection: an optional group name, then any of `chars=CHARS` (only
these region chars), `not=CHARS`, `rows=Y0-Y1`, `cols=X0-X1` (inclusive; `A-B` may start negative).
Every test given must hold; empty cells are never picked. `move head rows=0-4 by=0,1` moves the cells
of group `head` that are also in rows 0 to 4.

### Frame lines

| Line | Does |
|---|---|
| `frame MS [tween=N] [ease=E]` | Starts a frame shown for `MS` milliseconds; the lines after it belong to it. With `tween=N` it is a **key**: see Keyframes |
| `view NAME` | Starts from another drawing (a profile, a pose without the weapon) |
| `move SEL by=DX,DY [fill=F] [behind]` | Moves the cells by whole pixels; cells moved off the grid are lost. `behind`: they land only on empty cells (and their own holes) |
| `cut SEL [fill=F]` | Takes the cells away (a weapon put down, the body closing over it with `fill=side`) |
| `set SEL to=C` | Turns the cells into region char `C`, `to=.` empties them (a blink, a dropped arm) |
| `turn SEL about=X,Y angle=A [fill=F] [behind] [smear=C] [depth=D] [method=M]` | Turns the cells `A` degrees (clockwise) about the point `X,Y`, with a pixel-art rotation (see Turning; `method=cleanedge`, the default, or `rotsprite`). `behind`: the turned cells only land on empty cells, so the part passes behind the body. `smear=C`: the arc the part swept since the previous frame is filled with region char `C` (see Smears) |
| `pose BONE [angle=A] [by=DX,DY] [behind] [smear=C] [depth=D]` | Turns a bone `A` degrees from its parent (clockwise) and moves it by whole pixels, its children with it (see Bones) |
| `reach BONE to=X,Y\|BONE2 [bend=+\|-] [behind] [smear=C] [depth=D]` | Two-bone IK: the bone and its parent turn so the bone's tip is on the point, or on `BONE2`'s pivot (see Bones) |
| `shift DX,DY` | Moves the whole body on the canvas |
| `recolor C COLOUR` | Region `C` is one flat colour this frame (a glow, a flash) |
| `lamp X,Y r=R COLOUR` / `lamp none` | The frame's own lamp, or none |
| `dissolve K [edge=COLOUR]` | Burns the body away: pixels whose noise (stable per pixel, 0 to 1) is under `K` vanish, the next 0.12 take `edge` |
| `under ITEM` | Drawn first, beneath the body, unoutlined, fixed on the canvas |
| `back ITEM` | Beneath the body, outlined in the style's ink, moves with the shift (a weapon in the far hand) |
| `over ITEM` | Over the body, outlined, moves with the shift (a weapon, an arm, a glove) |
| `fx ITEM` | Over everything, unoutlined, fixed on the canvas (smears, light, dust) |

Clip lines outside any frame:

| Line | Does |
|---|---|
| `follow SEL to=GROUP\|BONE\|body [lag=N] [drag=D] [fill=F] [behind]` | Secondary motion: the cells move as the parent moved `lag` frames earlier (default 1), see Followers; `behind`: they pass behind what is there (a cape behind a held sword) |

Operations run in the order written. `F`, what a moved or cut cell leaves behind: `none` (empty,
the default), `below` (the cell below, else left, else right: a head lifted off its neck), `side`
(left, else right, else below: gear lifted off the body) or one region char (the body under a limb).

A frame is built in this order: drawing, operations, style (with the frame's colours, lamp and the
frame's parity for flicker and sparks), floor, dissolve; then on the canvas `under` items, `back`
items and their outline, the body at its shift, `over` items and their outline, `fx` items.

### Turning

`turn` (and a posed bone) works on region chars before the style runs. Two methods:

- `cleanedge` (the default): each output cell's centre is turned back onto the part, and the char
  there is chosen by torcado's [cleanEdge](https://torcado.com/cleanEdge/) rules (MIT licence):
  in the 5x5 cells round the sampled one it finds 45-degree and 2:1 edges and cuts the cell along
  them, so an edge that was straight stays straight and a thin line keeps its width. When two chars
  compete for a cut, the one with fewer cells in the part (a thin detail) wins, and any char wins
  over empty.
- `rotsprite`: the part is enlarged 8 times with Scale2x (which rounds diagonals instead of
  blocking them), turned by nearest sample, and sampled back at each cell's centre.

With either, a lone cell left over is dropped and a one-cell hole closed. Measured on a 2-pixel
blade 14 long with a 6-wide guard and on the knight's greatsword turned 15 to 75 degrees: both keep
the blade 2 cells wide (rows and columns across its middle) with no blade cell joined only by a
corner; cleanEdge keeps the part's cell counts closer to the drawing (the guard keeps its 6 cells at
30 degrees where RotSprite leaves 4; the blade keeps 28 of 28 at 15 degrees where RotSprite keeps
26) and leaves fewer guard cells joined only by a corner on the knight's sword (8 against 10 over
the five angles), so it is the default. At 45 degrees a 2-pixel blade becomes a staircase of
2-cell runs, as one is drawn by hand. The method makes no new colour (every turned cell is one of the part's own chars) and the style shades and
outlines the turned part with the body, so its light side follows the light, not the part. Quarter
turns (0, 90, 180, 270 degrees) are exact. `about` is in pixel corners: `21.5,16` is the middle of
pixel column 21, on the top edge of row 16. The hole the part leaves is filled by `fill` as for
`move`. Two turns in one frame compose (a forearm turned about the elbow, then the whole arm about
the shoulder), each resampling once.

### Bones

A rig of **bones** poses parts by angle instead of by hand-placed pivots each frame. A bone owns
the cells its selection takes (as `group` lines write it: a group name, `chars=`, `not=`, `rows=`,
`cols=`; a cell two bones take belongs to the one defined later), turns about its `pivot` (pixel
corners), and carries its children: a held weapon is just a child of the hand, so it follows the
hand in every frame. A bone is defined after its parent, above the clips.

```
bone hips chars=TB pivot=12.5,19
bone arm chars=U pivot=14,10.5 parent=hips fill=T            # upper arm, over the torso
bone fore chars=F pivot=14.5,15.5 parent=arm tip=21,17 fill=side
bone hand chars=N pivot=21,17 parent=fore
bone sword chars=sgq pivot=21,17 parent=hand visible=0.6     # follows the hand, must show
bone shin chars=K pivot=14.5,25.5 parent=thigh tip=15,32
bone foot chars=O pivot=15,32 parent=shin steady             # stays flat on the ground

clip slash ...
frame 70 tween=3 ease=out
  pose hips angle=-6 by=-1,1          # lean back, a pixel down: everything on it follows
  reach fore to=9,4                   # the hand goes up behind the head (the elbow bends)
  pose hand angle=40                  # the sword turned in the hand
  reach shin to=15,32 bend=+          # the foot stays planted
```

- `tip=X,Y`: the bone's end, what `reach` puts on the target and what `--bones` draws; by default
  the centre of its own cell farthest from the pivot.
- `fill=F`: what its cells leave when it moves (`none`, `below`, `side` or a region char, as for
  `move`). `behind`: it only lands on empty cells (a far arm or leg). `steady`: it goes where its
  parent takes it but keeps its own angle on screen (a foot flat on the ground; a held weapon whose
  angle is written as it shows: 0 as drawn, 90 a quarter clockwise). `method=`: its rotation, as
  for `turn`. `planted`: its lowest row stays on the ground and its top goes with the parent, the
  rows between leaning and closing up, or stretching, to join them: a robe or a long skirt under a
  body that leans or lunges (`bone skirt chars=@body rows=36-90 pivot=24,35 parent=hips planted`).
  Without it the torso slides over the skirt and the figure looks cut in two at the belt.
  `visible=F`: a held item that must show (see Checking held items). `limit=A0,A1`:
  the joint's range, degrees from its parent (an elbow or a knee that bends one way only); a
  `reach` takes the side asked for (or as drawn) if both joints stay in range, else the other
  side, else clamps. Set it where the IK would bend a joint backwards, not on every joint: a
  tight range also straightens a slightly bent arm.
- `pose BONE angle=A by=DX,DY`: its angle relative to its parent (0 is as drawn) and a whole-pixel
  move, both passed to its children. `behind` on a `pose` or `reach` puts that bone behind for the
  frame.
- `reach BONE to=X,Y`: two-bone inverse kinematics. The bone (lower: from its pivot, the joint, to
  its tip) and its parent (upper: from the parent's pivot to the joint) turn so the tip is on the
  point; a point out of reach gets the chain straight, pointing at it. `bend=+` bends the joint
  clockwise from upper to lower on screen, `-` the other way; without it, the way it bends as drawn
  (draw limbs with a slight bend, or write `bend=`). A bone without a parent turns alone to point
  at the target. `to=BONE2` reaches the pivot of another bone as solved so far (written after the
  lines that move it): a second hand that stays on a two-handed grip.
- Every frame is solved from the drawing as drawn, never from the frame before, so nothing drifts.
  Poses are set first, then each `reach` in the order written. Each moved bone is turned by its
  angle on screen about its own pivot and then moved by whole pixels to where its pivot landed, so
  its cells stay on the pixel grid (a joint may sit up to half a pixel off its parent's end).
- Order: the cells of every moved bone are taken out and their holes filled by each bone's `fill`,
  then the moved bones are drawn in file order (children over parents, a `behind` bone only on
  empty cells). The frame's other operations (`move`, `turn`, `set`, followers...) then run on the
  posed grid; selections there see the posed cells.
- Keyframes ease bones: a `pose`'s angle and move and a `reach`'s target (so a hand travels in a
  straight line). One the frame before lacks starts from where that frame's rig put the bone (its
  solved angle, or its tip), and one only the frame before has eases to where this frame's rig puts
  it, so a clip can switch a limb between `pose` and `reach` without a jump. `reach ... to=BONE2`
  is not eased (it follows the other bone, which is).
- `smear=C` on a `pose` or `reach` fills the empty cells the bone's own cells swept since the frame
  before, from the bone's angle on screen then to now, about its pivot (see Smears).

`doug sprite FILE.char --bones -o OUT.png` draws each bone over the drawing: a blue line from its
pivot to its tip, the tip orange, the pivot green (the pixel whose top-left corner is nearest).
With `--clip NAME --bones` every frame shows its posed bones (the PNG, GIF and text alike), to see
what a `pose` or `reach` did.

**Checking held items.** A weapon turned so it lies inside the body's silhouette, or passed
`behind` it, can vanish for frames on end, which never reads. `visible=F` on a bone (a share from 0
to 1; 0.6 suits a weapon: its guard and most of its blade) and `doug check FILE.char [--clips
A,B]` list every frame that poses bones in which less than that share of the bone's cells shows
(not hidden behind the body or another bone, not covered by a later operation, not off the clip's
canvas), and fail when there is one. `regress.sh` runs it on the examples. Keep a held weapon out
of the silhouette: move the hands (with `reach`) so the blade sticks out past the shoulder or over
the head, rather than turning it about a point in the chest.

### Angle sheets

A held item turned live every frame drifts: each angle resamples it, the style re-shades it by its
new box (the blade's light edge moves), and in-betweens land on free angles, so the same sword
differs from frame to frame. `angles=N` (16 or 32; 4 to 64) on its bone makes Doug draw the item
once at each of N angles (k * 360 / N degrees) and every frame takes an entry, never a live turn:

- The item at rest is styled once (the main drawing as the style shades it) and every entry is
  made of those colours, so a turned blade keeps its tones and no new colour appears.
- A **straight** item (its axis, pivot to tip, within 12 degrees of a pixel axis; every slice
  across it one run) is **redrawn** from its measured parts: its slices group into segments of one
  width (pommel, grip, guard, blade, tip). One 8-connected line runs along the axis; each long
  segment's lanes are that line moved one pixel per lane along its minor axis (so lanes are
  parallel, touching and the width constant, with no doubled corner); a wide segment (the guard)
  is a line across through the axis pixel at its slice, centred on the blade. Each pixel takes the
  colour its slice and lane had at rest.
- Any other item is turned with cleanEdge on its colours (each colour a symbol, so none is new).
- Entry 0 is the drawing itself (its region chars, shaded with the body as at rest).
- In a clip, the entry changes only when the bone's angle is more than 0.6 of a step from the
  entry it has (hysteresis), so an angle wavering between two
  steps does not flicker between entries. Outside clips, and for `held` items, the nearest entry.
- The entries are flat colours to the style: the body's outline is drawn round them, nothing
  re-shades them.

**Limbs on sheets.** A body part is a sheet bone as well: `bone fore fore pivot=... tip=...
angles=32 light=key` draws the forearm from 32 entries. A limb's tones are drawn for the light at
rest, so a limb turned past its axis would carry its lit side away from the light (an arm raised
overhead lit from below). With `light=key` each entry whose lit side the turn put away from the
light has its tones mirrored across the bone's axis, so the lit side faces the key (the shade
pass's lit corner) at every angle. The castellan's `arm` and `fore` use it. An artist fixes an
entry with an `angle` block, or adds a named pose: `pose BONE NAME angle=DEG at=X,Y ...` with its
rows joins the sheet and wins near its angle.

`doug sprite FILE.char --angles BONE -o OUT.txt` writes every entry as an `angle` block with its
fidelity (below); paste one into the `.char` (above or below the clips), edit its pixels, and it
replaces the generated entry: the artist's fix of one angle. `-o OUT.png` draws the sheet, 8 angles
a row (`--compare`: each row under the same angles turned live, and in the text the live turn's
fidelity too). `held BONE X,Y angle=A` draws an entry as an item (a sword in a fist drawn with
items).

`doug check` measures every entry against the item at rest: the blade (its longest long segment)
within 1 of its length, its width across constant and equal to the drawn width, the guard (its
widest wide segment) one piece within 1 of its span, every colour kept and none added, no loose
pixel, one piece; and in every clip frame that poses bones, the entry shows cell for cell except
where something covers it (a later `move` that cuts or changes it is a fault). The knight's sword
(`knight_motion.char`, blade 13 by 2, guard 6, grip 3, pommel 2): all 16 entries faithful, and all
32 at `angles=32`; turned live with cleanEdge (its colours kept), 8 of the 15 free angles at 16 and
16 of 31 at 32 are faithful: the others have a blade 2 to 3 wide; and turned live the style
re-shades it, so its tones drift (`out/v2/m9/sword_angles.png`: top rows live, bottom rows sheet).

`examples/rig/rigman.char` is a small swordsman drawn with one region char per limb (upper arm,
forearm, hand, thigh, shin, foot, torso, head, sword) and rigged this way, with `idle`, `walk`
(the feet put on the ground by `reach`) and `slash` clips using bones only.

### Keyframes

A frame with `tween=N` is a key pose reached over `N` frames of `MS` each, starting from the frame
written before it (in a `loop`, the first frame starts from the last; otherwise from itself). The
in-betweens ease by `ease`: `in-out` (the default: the in-betweens bunch next to both keys, slow out
of one pose and slow into the next, as an animator spaces them), `linear` (even), `in` (slow start,
a swing gathering speed), `out` (fast start, settling), or `hold` (stay, then jump on the last
frame). A named kind gives its own (see Key-pose kinds). What eases:
each `move`'s offset and each `turn`'s angle (matched with the same operation, same selection and
pivot, in the frame before; bones as Bones says; one it lacks starts from rest, one only the frame before has eases
back to rest) and the `shift`. Keep one pivot for a part through a clip: a `turn` with another
pivot is another operation, so it eases from rest (and a smear on it sweeps from 0 degrees, round
the whole body). Offsets round to whole pixels. Everything else in the key (its view,
`cut`, `set`, colours, lamp, items) holds for all its frames. The last in-between is exactly the key.

```
frame 400                                     # en garde
  turn arm about=21.5,16 angle=-60
frame 70 tween=3 ease=out                     # 3 frames of 70 ms up to the raised sword
  turn arm behind about=21.5,16 angle=-200
  shift -1,1
```

**Key-pose kinds.** In place of `MS`, a frame may name its kind, which gives its time:
`anticipation` and `hold` 167 ms, `contact`, `impact` and `squash` 67 ms, `recovery` 100 ms, `stretch` 33 ms
(the strike timing of the references: a short wind-up, a fast active part, a longer recovery).
`impact` is a contact that lands: unless the frame says its own, it takes the hit-stop and shake
of the clip's `weight=` (light 50 ms and none, medium 70 ms and 1 px, heavy 100 ms and 2 px;
medium when the clip has no weight), and so the weight's settle after it.
A named kind without a time takes it from the clip's `weight=` (none is medium): `anticipation`
and `hold` 100, 167 or 250 ms, `recovery` 67, 100 or 150; `contact`, `impact` and `squash` 67 and
`stretch` 33 for every weight. `frame anticipation 300` names the kind and overrides the time. `ease=spline tension=T` eases
through the keys on a Catmull-Rom curve. On a model's stances every joint flows through the key
before and the one after (its turn as a quaternion spline), so a long tween bends into an arc
instead of a straight line; planted feet still hold, and with `overlap=` the lag applies too.

**Hit-stop.** `hitstop=MS` on a frame holds it that much longer at contact; `shake=PX` (with
`hitstop=`) jolts the whole picture by that many pixels during the hold.

**Overshoot.** `ease=back` eases out of a pose as gently as `in-out`, goes past the next by about
a tenth of the move near the end and comes back onto it on the tween's last frame (a recovery that lands in the guard with weight).
`settle=MS` on a key adds two frames after it (and after its hit-stop): one a tenth of the move
past it, then the key again, MS between them, with no event, smear or hit-stop of their own. On a
model every joint goes past, the ones further down the chain a little more, so a blade whips.

**Events.** `event=NAME` (or `event=NAME,NAME`) on a frame says what happens in the game while it
shows: a blow that hurts, a foot that lands, an arrow that leaves. It draws nothing and holds for every
frame the line makes (its in-betweens and its hit-stop). `doug export --format aseprite` writes it on
each frame as `"events": ["hit"]`, so the game reads the frames that count from the art, and a clip
redrawn with more frames needs no number changed in the code. Two blows in a row take two names
(`hit1`, `hit2`).

**Edits from the frame before.** `frame ... from=previous` starts from all the operations of the
frame before and changes only the ones it writes (a `pose` of the same bone, a `reach` of the
same bone, and so on): the way an animator makes a new frame by editing the last one, so the
clusters that do not move stay put.

**Afterimages.** `afterimage N COLOUR` inside a frame draws the `N` frames before it (1 to 8) as
fading copies in that colour behind it: a dash's trail, an alternative to a smear. Lint judges a clip's frames without them (a trail has no outline of its own).

### Followers

`follow SEL to=GROUP lag=N` moves the cells of `SEL` each frame by the motion the parent had `lag`
frames earlier: the sum of that frame's `move`s on the group `GROUP` (any `move GROUP ...`), or with
`to=body` the frame's `shift` (the follower is carried by the shift already, so it trails by the
difference). In a `loop` the lag wraps round. `drag=D` (0 to under 1) smooths it: each frame the
follower goes only `1 - D` of the way to where the lag puts it. The follower must not be in the
parent's moves itself (`group chest rows=11-22 not=hvykcw` leaves head and cape to their
followers). Followers are worked out after the tweens, as `move`s added at the end of each frame.
The lag counts frames, not milliseconds. `to=BONE` follows a bone's `pose BONE by=DX,DY`: a tabard,
a cloak or a lantern trailing the hips that carry the torso. A held item drawn from its angle
sheet stays in front of cells a `move` (or a follower) puts over it.

**Springs.** `follow SEL to=PARENT f=HZ z=DAMPING [r=R] [slack=PX]` makes the follower a spring
in milliseconds instead of a frame lag: `f` its frequency (about 1.2 to 3 Hz for cloth, lower is
heavier), `z` its damping (0.25 to 0.4 gives one overshoot; 1 or more none), `slack` the most it may
trail, in pixels (default 3). A spring has no `lag=` or `drag=`. When `SEL` names a **bone** (such
as `bone cape chars=... pivot=SHOULDER parent=chest behind` or a helm plume bone), the spring runs
on the bone's tip in world space and swings its angle about its pinned pivot — so a long cloak or
plume answers both the parent bone's motion and its turn with no tearing (as in the castellan's
attack: `follow cape to=chest f=1.6 z=0.4 slack=7 behind`). When `SEL` is a group, the spring
tracks its attachment point through parent moves, bones and `turn` operations.

### Motion check

`doug check FILE.char --motion [--clips A,B]` measures each clip frame to frame (on the body:
afterimages, smears and effects left out) and lists what an animator would call a fault:

| Rule | Fault when |
|---|---|
| pop | the trunk's box changes more than 4 px wide or its top moves more than 3 px in one step |
| eye | the head (group `eyes`, else `head`) jumps more than 4 px in one step, travel (`shift`) left out |
| prop | a piece of 4 pixels or more appears more than 5 px from everything of the frame before |
| torn | most of a row of the drawing lands over 2 px across from the row under it: a torso that slides over a skirt standing still (rows only; a `planted` bone cures it) |
| still | a looping idle holds one picture more than 350 ms |
| cadence | holds alternate n and n+1 sixtieths of a second (n up to 5) over four steps |
| wrap | a loop's last step changes over 1.1 times the pixels of its biggest step inside |
| dead | measured, not a fault: the longest the body holds one picture, in ms, hit-stop holds and a one-shot clip's last frame left out (a pose with no life; a held wind-up is often meant, so read it, and `breathe=` or a loose joint gives a hold life) |
| slide | measured, not yet a fault: of a model's `steady` feet, the most one drifts across over frames in which it stays within a pixel of its lowest place (a foot dragged on the ground; `steps` on the clip lifts it) |

The numbers come from the references (see `docs/references.md` and the roadmap). It is a report,
not a gate in `regress.sh`, but for `torn` on the artist characters: the fast frames of a strike may snap on purpose (the castellan's
lunge jumps the head 6.7 px in a 50 ms frame), so read its faults by eye.

### Smears

`turn ... smear=C` fills the empty cells the part swept since the previous frame's angle of the
same turn (from the drawing's angle, 0, when there is none) with region char `C`: a crescent out to
the part's reach, `depth` of the reach thick (default 0.5) at the leading edge, where the part is
now, thinning to a line at the trailing edge. Since `C` is a region like any other, the style shades
and outlines the smear (`region Z smear` with a pale ramp); it only takes empty cells, so it stays
behind the body. A held frame (same angle) has no smear. On a bone (`pose`/`reach ... smear=C`) the
arc runs from the bone's angle on screen in the frame before to its angle now.

### Items

Item coordinates are the sprite's pixels and may be fractional: a point lands on the pixel it
rounds to (halves up). Items that flicker use the frame's parity (odd frames).

| Item | Draws |
|---|---|
| `dots COLOUR X,Y X,Y ...` | Single pixels |
| `line X0,Y0 X1,Y1 COLOUR [beside=COLOUR] [offset=N] [every=N]` | A 4-connected line. `offset` moves it N pixels across (right of a steep line, below a flat one), `beside` adds a second pixel one further across (a thick limb with a shaded side), `every=2` keeps every other pixel (a speed trail) |
| `strip X0,Y0 X1,Y1 width=W lanes=C,C,... [lanes2=...]` | A band W pixels wide, coloured lane by lane across it (dark edge, lit edge); `lanes2` colours the half nearer the end. A lane `A/B` is a checker: `A` where x + y is odd, `B` where even (a chain) |
| `pic NAME X,Y` | A `pic`, its top-left at (X, Y) |
| `piece NAME X,Y [angle=A]` | A `piece`, its pivot at (X, Y), pointing at `A` degrees (0 right, 90 down) |
| `held BONE X,Y [angle=A]` | The entry of a bone's angle sheet nearest `A` (the bone's angle on screen: 0 as drawn, clockwise), its pivot at (X, Y): a held weapon drawn exactly as the bone draws it |
| `disc X,Y r=R colours=C,C,... [stops=S,S,...] [pad=P]` | A filled disc in rings: the distance from the centre over `R + P` picks the colour by how many stops it passes |
| `arc X,Y r=R from=A0 to=A1 COLOUR [width=N] [inner=COLOUR]` | An arc thickening toward its end up to N pixels inward, the inner pixels in `inner` (a weapon's smear) |
| `ring X,Y r=R or r=RX,RY COLOUR [dotted]` | An ellipse; `dotted` drops every third point, shifting on odd frames |
| `burst X,Y r=R COLOUR [tip=COLOUR] [core=COLOUR]` | Eight rays, tips and centre in their own colours, turned a little on odd frames |
| `puff X,Y r=R COLOUR [inner=COLOUR]` | A dithered disc of dust, `inner` within 0.6 of the radius |
| `pillar X0,Y0 X1,Y1 COLOUR [edge=COLOUR]` | A column of light: solid core, dithered edge |

`back` and `over` items are outlined together: every empty pixel beside one gets the style's ink.

A **piece** is cut from the main drawing as the style shades it (the resting pose), so a weapon
placed in a hand keeps its exact pixels and colours. Turning samples, for each output pixel, the
piece pixel its centre falls on: the piece keeps its length, width and colours at any angle, but a
diagonal edge comes out ragged. With **`smooth`** a free turn is drawn as an angle sheet's entry is:
a straight piece (a sword) as parallel pixel lines of constant width, when that is faithful at all
32 angles `doug check` measures, and any other with cleanEdge on its colours; the pivot moves by
whole pixels. Quarter turns are the same either way. A small open head (a two-pronged staff tip) can
still lose its symmetry a few degrees off upright: look at it. `angle` says where the piece points
as drawn; `fill=X,Y0-Y1,C` adds the cells at column X, rows Y0 to Y1, that the drawing hides
(a shaft behind the hand), in the colour region `C` has.

### Clip output

`--clip NAME -o OUT` writes `OUT.txt` (pixel text, one block per frame: `frame I ms=MS` and the
frame's pixel text), `OUT.png` (all frames in one row; with `--columns N` in rows of N with a pixel
between frames, and `--bg #rrggbb` puts them on a background) with `OUT.json` (frame size, columns,
rows, count and each frame's duration in ms) and `OUT.gif` (each frame its exact colours and its own duration, rounded
to hundredths of a second, empty pixels transparent). Ending `OUT` in `.txt`, `.png` or `.gif`
writes only that one. `--scale N` enlarges the PNG and the GIF.

### Comparing clips

`--beside OTHER.char:CLIP` (with `--clip`) puts a second clip 2 pixels to the right of the first, on
one timeline: each loops on its own, the whole lasts as long as the longer one, and a frame lasts
until either side changes (GIF delays are whole hundredths of a second, at least 2, so very short
frames there are rounded).

## Scenes

`doug scene FILE.scene -o OUT.gif|OUT.png [--at MS] [--scale N]` puts `.char` files on one picture
and plays their clips on one clock. A GIF is the whole scene (3x by default); a PNG is twelve moments
of it, to look over (2x); `--at MS` is the picture at that time (4x).

| Line | Meaning |
|---|---|
| `scene NAME WxH [ms=MS]` | The first line. The scene ends when every actor has done its `play` lines, or at `ms=` (120000 at most) |
| `back #rrggbb` | The colour where no ground is |
| `use NAME FILE.char [variant=V] [palette=P] [SLOT=VALUE ...]` | A file by a short name, from the scene's folder |
| `ground NAME [X0,Y0 X1,Y1] [views=A,B,...]` | The drawing as tiles over the picture or that area; with `views=`, one of those each tile (`main` is the main drawing), always the same ones |
| `put NAME X,Y [view=V\|clip=C] [shadow=R] [mirror] [flat]` | A thing with its foot at `X,Y`: a model's `foot`, else the middle under the drawing. `flat` lies on the ground, beneath all that stands |
| `actor NAME X,Y [shadow=R] [mirror]` | A character, then its `play` lines |
| `play CLIP [times=N\|for=MS\|until=MS] [to=X,Y]` | The clip once, `N` times, for a time, or till a time of the scene, its foot going to `X,Y` meanwhile. A clip that is no loop holds its last picture. The last `play` with no length goes on to the end |
| `effect NAME CLIP X,Y at=MS [up=N] [mirror]` | The clip once from that time of the scene, then gone. It stands at `X,Y` (which says what it is in front of) and is drawn `N` pixels above |
| `shake at=MS [by=PIXELS] [for=MS]` | The whole picture jumps from side to side, by 2 pixels and for 200 ms unless told, less and less |
| `dusk #rrggbb` | The light where no lamp reaches: every colour is multiplied by it |
| `lamp X,Y r=R [#rrggbb]` | A pool of light on the ground, in three rings; it needs `dusk`. What stands in it is lit whole, by where its foot is |

Who stands lower on the picture is in front. `shadow=R` is an ellipse on the ground, `R` wide and half
as deep from the foot. Colours on a file's `glow` line keep their light in the dark. A GIF holds 255
colours a frame: past that the nearest is taken. It stores only what changed from frame to frame.

`examples/scene/cloister.scene` is a whole one: the duelist (`variant=above`), the Fen Wight
(`wight.char`), a set of ruins (`ruins.char`: one model, a joint a prop, a `show` each that sizes the
others to 0) and a ground (`ground.char`, tiles that join on every side, written by
`tools/artist/ground.py`), and what the blows leave (`blows.char`: a spark, chips, dust). All have `pitch` 35, so they are seen from one height.

## Templates

A **template** is a `.char` with **slots** (values a new character fills) that places **parts** from
a **part library** (`.parts` files) into its drawing. `doug new TEMPLATE.char --set SLOT=VALUE ...
-o NEW.char` writes a plain `.char` from it: base files merged, slots filled, parts pasted into the
rows and views, every `${...}` replaced. The new file has no template lines left; edit it like any
other. `doug sprite` reads a template the same way (expanded first), with `--set` for its slots.

| Line | Meaning |
|---|---|
| `extends FILE` | The base file's lines come in here. A later definition of a named thing replaces the earlier one in its place: `sprite`, `rows`, `view V`, `pic P`, `clip C`, `region C`, `ramp R`, `group G`, `piece P`, `slot S`, `flicker C`, `lamp`, `ink`, `style`, `sparks-need`. Paths in the base are relative to the base |
| `clear KIND` | Drops the lines of that kind above: `marks`, `glints`, `sparks`, `clips`, `views`, `places`, `groups`, `pics`, `pieces`, `flickers` |
| `slot NAME VALUE` | A slot and its default (the rest of the line). `${NAME}` reads it; `--set NAME=VALUE` sets it (a name the file has no slot for is an error) |
| `parts FILE` | A part library whose parts `place` can use |
| `place PART at=X,Y [as=ROLE] [in=V,...] [map=ab,cd] [swap=OLD:NEW,...] [under]` | Pastes a part with its anchor on (X, Y): see below. `PART` `none` places nothing |

`${NAME}` works on any line outside a drawing block (clip lines too), not in comments; names nest,
innermost first (`${body.${hold}}`). An unknown name is an error that lists the known ones.

**Placing.** A part is pasted into the main drawing and into each view the file has (an empty
`view NAME` ... `end` block declares one), using the part's own drawing of that view when it has one
and its rows otherwise (a part's empty view block: not in that view). `in=main,front` limits the
drawings; `under` only fills empty cells (a cape behind the body); otherwise the part's cells cover
what is there. Places are done in file order; a later `place` with the same `as=` takes an earlier
one's turn (a child template swapping the head). The part's `region` lines come with it (`map=hH`
renames part char `h` to `H` first; `swap=cloak:moss` replaces a ramp or colour in its region
lines); the file's own `region` line for a char wins (that is how a part is recoloured), and two
parts that give one char two regions are an error asking for `map=`. Its `glint` and `mark` lines
come too, moved to where it landed.

**Roles.** `as=ROLE` makes the placed part addressable, so a clip works for whatever part fills the
role: `${ROLE.chars}` (the chars it placed), `${ROLE.part}`, `${ROLE.at}`, `${ROLE.NAME}` for each of
its points (moved to where it landed: `14.5,19`), char lists (renamed by `map=`) and values (text,
as written). A role placed as `none` has empty `chars`. So `group head chars=${head.chars}` and
`turn weapon about=${weapon.grip} angle=${weapon.strike}` work for any head and any weapon.

### Part libraries

```
ramp NAME #.. #..             # optional: ramps its parts use
part head-turkey anchor=1,6   # the point that lands on place's at=, in the part's own frame
region A #6a1a1c              # its regions, glints, marks (part coordinates)
glint 3,1
point grip 1.5,18             # named points
chars eyes E                  # a list of its chars (follows map=)
value strike 60               # a value, any text
rows                          # its drawing, run-length rows as in a .char
"3. 2A B"
end
view front                    # its drawing in a view (empty: not in that view)
end
end
```

### The humanoid template

`examples/vults/parts/` is a part library cut from the example warriors by `tools/vults/parts.py`
(a hand-written table of which chars and box each part is, its anchor, eyes and points):

| Library | Parts |
|---|---|
| `bodies.parts` | `body-knight` (torso and legs; points `neck`, `hand` for a weapon held in front, `side` for one held at the side; values `chest`, `waist`) |
| `heads.parts` | `head-black-helm` (knight), `head-turkey` (hunter), `head-king` (cleric), `head-condor` (sentinel), `head-hooded` (necromancer), each with `chars eyes` and `chars lid` for a blink |
| `gear.parts` | `hood-hunter`, `halo-king`, `ruff-condor` |
| `capes.parts` | `cape-knight`, `cape-hunter`, `cape-king` |
| `weapons.parts` | `greatsword`, `glaive`, `staff`, `spear`, each with its hand, `point grip`, `point tip` and the turns its attack uses: `value raise`, `strike`, `rest`, `lift` |

Each role's chars come from its own pool (bodies `a`-`p`, heads `A`-`P`, gear `Q`-`X` and `q`-`t`,
capes `u`-`z`, weapons `Y`, `Z` and symbols), so any head goes with any body without a clash.
Heads, gear and capes are anchored at the back of the neck of the warrior they came from, weapons
at their grip.

`examples/vults/humanoid.char` places `body`, `cape` (under), `head`, `gear` and `weapon` (at the
body's `${body.${hold}}`) with slots `name`, `size` (the canvas; parts do not scale), `body`,
`head`, `gear`, `cape`, `weapon`, `hold`, and the material ramps `metal`, `metal_dark`, `trim`,
`cloth`, `lining` (swapped into the parts' regions). Its clips address roles only: `idle`
(breathing, the head and cape following, a blink), `attack` (the weapon drawn back behind the body,
a swing with a smear, a puff, a return) and `cheer` (a crouch, a hop with the weapon held up, a
landing). With its default slots it **is** the knight: drawn directly or through `doug new`, its
main drawing and both views are pixel-identical to the knight's (`tools/doug/regress.sh`).

`examples/vults/robed.char` extends it: a cleric's defaults (`cape-king`, the staff at the side, pale
`robe` metal) and one more clip, `cast` (the staff lifted, a ring of light round `${weapon.tip}`).
Three warriors were made with `doug new` (commands in their first line): `turkey_knight.char`
(turkey vulture, staff, moss cape), `king_hunter.char` (king vulture in the hunter's hood and cloak,
greatsword, leather armour) and `condor_cleric.char` (from `robed.char`: Andean condor with its
ruff). `regress.sh` checks they are what `doug new` writes, that they draw as recorded in
`tests/sprites/templates/` and that no pixel is magenta (an unknown region).

## Adapters

Adapters convert at the edges (`src/adapt/`); the sprite core never calls them.

### The app sheet format

A character's clips as one JSON file: a letter palette, the frames' pictures as letter rows cropped
to their ink (`parts`, each different picture once), and clips whose frames place them:

```
{ "id": "knight", "name": "Carrion Knight", "size": [30, 36], "perch": 36,
  "palette": { "B": "#15141a", "C": "#b4bccb", ... },
  "parts": { "f0": ["............BBBB", "..........BBCCCCBB", ...], ... },
  "clips": { "idle": { "loop": true, "frames": [ { "ms": 1500, "dx": 0, "dy": 0, "layers": [["f0", 0, 0]] }, ... ] } } }
```

A layer `[PART, X, Y]` puts the part's top-left at (X, Y) from the drawing's top-left pixel
(negative above or left of it); a frame's `dx`, `dy` move all its layers. `perch` is the drawing's
height (rows from its top down to the ground under the feet). Row ends' `.` are dropped.

`doug export FILE.char --format app -o OUT.json [--clips A,B,...] [--fit-top ROW] [--set ...]`
renders every clip (or the ones listed, in that order) and writes the sheet as the app's own
exporter does, so equal frames give equal bytes:

- each frame is cropped to its ink; equal pictures are kept once, named `f0`, `f1`... in order of
  first use; layers are counted from the clip's `at=`; `dx` and `dy` are 0;
- colours get letters in order of first use, from `B C D ... Y a ... y 0 ... 9 ! # $ ...` then
  Greek and Cyrillic letters (no `A`, `K`, `z`: the app reserves them). When every colour is a flat
  `region` whose char is such a letter (an imported sheet), the letters are those chars and the
  palette lists every such region;
- the JSON is written as JavaScript's `JSON.stringify` writes it (compact; keys that are numbers,
  such as palette letters `0` to `9`, first);
- `--fit-top ROW`: in each frame, pieces of ink not joined to the lowest piece (the body on the
  ground) that rise above it come down together until the highest starts on drawing row `ROW`
  (`-1`: one row over the drawing). The app does this to fit effects over the head into a strip
  with little headroom; its sheets need `--fit-top -1`;
- the fields are `id` and `name` (the sprite's name), `size`, `perch`, `palette`, `parts`, `clips`.
  `sheet` lines change that: `sheet KEY JSON` writes that value under `KEY`, `sheet KEY` alone marks
  where a field Doug makes goes, in the order of the lines; fields not listed follow.

`doug import SHEET.json -o OUT.char` writes a `.char` that renders every frame of the sheet as it
is: one flat `region` per palette letter, one `pic` per part (letter rows padded with `.`, coloured
by those regions), a `view empty`, and per clip a canvas that holds every layer, with frames that
start from the empty view and place their pictures as `fx` items (`dx`, `dy` added to the layers).
The main drawing is the first frame. The sheet's other fields (here `species`, `era`, the app's
small sheet and bird) are carried in `sheet` lines as written, so `doug export --format app` of the
imported file gives the sheet back byte for byte. An edited frame is exported as edited; carried
fields are written back unchanged (they are not remade from the frames).

`doug diff A.json B.json [--clips A,B,...]` compares two sheets clip by clip (those both have, or
the ones listed), frame by frame: each frame's pixels (decoded from palette, parts and layers), its
ms and the clip's `loop` and length. It lists what differs and clips only one sheet has, and fails
when a compared frame or clip differs.

**Check** (`tools/doug/regress.sh`, and `node tools/vults/sheets.mjs` for bytes and rendering): for
all 30 of the app's warrior sheets, import then export gives the file back byte for byte; import
then `doug sprite --clip` gives every frame of every clip (1140 clips, 7837 frames) pixel for pixel
and ms for ms; and each converted warrior (`examples/vults/ID.char`) exported with `--fit-top -1`
matches its app sheet on the 36 clips both have (1080 clips, 7231 frames), byte for byte once the
app sheet is cut down to what Doug makes. What Doug does not make: the app's `takeoff` and `land`
(cut by the app's exporter from `fly`, with a hop), its `small` sheet and `bird`, and the fields
`species`, `flockSpecies` and `era`; `name` is the sprite's name, not the app's label. Without
`--fit-top -1`, 762 of the 7231 frames differ.

### Aseprite

`doug export FILE.char --format aseprite -o OUT.json [--clips ...] [--fit-top ROW]` writes `OUT.png`
(every frame) and `OUT.json` in the shape Aseprite's sprite sheet export writes in array mode, which
game engines and importers read: `frames` (each with `filename` `NAME CLIP I`, `frame` rectangle,
`sourceSize`, `duration` in whole ms and, where a frame has them, `events`) and `meta` (`image`, `size`, `frameTags`, one per clip with
its frame range, `"repeat": "1"` on a clip that does not loop; `layers`; the slice `drawing`, the
drawing's box within a cell, and for a model the slice `ground`, the same box with the ground
between the feet (`model foot=`) as its `pivot`). Each clip is one row of the PNG and every cell has one size, the box
that holds every clip's canvas lined up on the drawing, so frames of different clips stay aligned
(a wide clip, such as the warriors' `fly`, widens every cell: list the clips to leave it out).
Checked by decoding the PNG and comparing every cell with `doug sprite --clip` (the knight's 37
clips, 305 frames, and `knight_motion.char`'s 3 clips, 29 frames); `regress.sh` guards the
`knight_motion` export against change (`tests/sprites/sheets/`). Doug does not read Aseprite files.

`--hitstop data` gives a game the hit-stop as data instead of drawn: the held copy a `hitstop=MS`
frame makes is left out of the sheet, and the frame that asked for it carries `"hitstop": MS`
(beside its own `duration`, which is unchanged). The game freezes for that time only when the blow
lands, so a swing that misses plays in its own time. The hold's `shake=` is then the game's to do.
Without it (`--hitstop frames`, the default) the hold is a frame of the sheet, as before.

`--trim` packs the sheet: each frame is cut to the box of its pixels, a picture that repeats (a
hold, a hit-stop, an empty frame) is kept once, and the pieces sit on shelves, tallest first, in a
sheet about as wide as tall. Each frame then has `"trimmed": true`, its `frame` is its piece on the
sheet, `spriteSourceSize` is where the piece sits in the cell and `sourceSize` is the cell, as
Aseprite writes a trimmed sheet: a reader draws the piece at the cell's corner plus
`spriteSourceSize.x, .y`. A fighter's 340 frames go from 6000x3640 to 1326x1302 (the PNG three
times faster to write and less than half the bytes), each frame the same pixels. `--normals` comes
out in the same layout, and so does `--split-fx`'s effects sheet: with either, the pieces are cut
round the body and its effects together, so `OUT_fx.png` and `OUT_n.png` lie over `OUT.png` piece
for piece and one JSON serves all three.

`--points NAME,...` (a model's file) gives each frame the places of the model's named points
(`point` lines) or joints: `"points": {"edge.L": [158, 96.7], "foot.L": [115.4, 125.4]}` (a point
on a blade goes where the blade is drawn, the tip on the tip's pixel), in the
cell's pixels from its top-left (the space of `spriteSourceSize`, so a trimmed frame needs no other
offset), to a tenth of a pixel. They follow the frame's final pose (loose joints swung, overlap,
splines), its shift and the clip's corner; `--upscale 2` doubles them, `--hitstop data` drops them
with the hold. A game puts its hitboxes on them: a blade's tip, a fist, a foot. In a `floor` clip
a body pressed onto its feet is not followed.

`--areas JOINT,...` gives each frame the hit area of those joints: everything the joint and the
joints under it carry (a sword, an axe head, a fist, a boot), as capsules in the same cell pixels:
`"areas": {"hand.R": [[x0, y0, x1, y1, r], ...]}`, each a segment and a radius round it. A limb or
a blade is a capsule a segment, its radius its widest there; any other solid (a ball, a box, a
drum) the circle round it. They are the weapon's own shape as drawn in that frame's pose, whether
the body hides it or not, never its smear; they follow the frame as points do. A game takes the
capsules as they are (a capsule shape each) or a box round them. `--hull 8` adds each joint's as
one convex polygon of at most 8 corners, `"hulls": {"hand.R": [[x, y], ...]}`, for an engine's
polygon shape: it holds every capsule whole (corners are only moved outward, so a blade keeps its
reach).

`seam A B [ms=80] [tween=3] [ease=in-out]`, below two clips of a model, adds a clip `A>B`: the
in-betweens from A's last pose (the stance it was going to) to B's first, `tween` of them in `ms`
all told, without either pose itself and with no events. A game that cuts from one clip to
another starts the next one on its first frame, so the body jumps from where A was to where B
starts; played between them, `walk>light` or `block>idle` turns the cut into a move. A loop's
seam leaves from its last frame, the one going back to its start.

`--ticks HZ` puts every frame's time on whole ticks of a game running at HZ a second (60): the
clip's running time is rounded to the nearest tick at each frame's end, each frame at least one
tick, and a hit-stop as data the same. A drawing of 22 ms at 60 a second is otherwise shown for
one tick, then two; with durations written in whole milliseconds (17, 16, 17) one can start and
end between two ticks and never be seen. A tick's time is written a thousandth short (`16.666`),
so an engine that adds up its ticks (Godot's `AnimatedSprite2D` does) turns each drawing on the
tick it ends. Frame data (`--godot`) and the clip's hits stay where they were.

`--mask hand.R,hand.L` (a model's joints) also writes `OUT_mask.png`, laid out as the sheet: white
where each frame shows what those joints and the joints under them carry (a weapon and the hand
on it), as seen: what the body hides is left out, so a shader that lights the weapon for a
telegraph never lights the body over it. Name the joint of the weapon alone when it has one.

`--weapon` (with `--mask`) puts what those joints carry on an atlas of its own: `OUT_weapon.png`
and `OUT_weapon.json`, trimmed and packed by themselves, each frame in the same cell as the
sheet's. It holds the frame's colours where the mask is, and the outline the style draws round the
weapon (drawn pixels no solid is under, touching it). Drawn over the body exported without the
weapon (a slot such as `--set weapon=0`), it gives the frame back; where the weapon passes behind
the body, nothing of it shows. A blade's trail is an effect: `--split-fx` puts it on `OUT_fx.png`.
What the weapon darkens on the body near it is in neither. With `--packed` it also writes
`OUT_weapon_p.png` on this export's palette, and with `--godot` a `.tres` for each.

```sh
doug export knight.char --format aseprite --mask hand.R,hand.L --weapon --split-fx -o knight.json
doug export knight.char --format aseprite --set weapon=0 -o knight_body.json
```

`--colours N` cuts the whole sheet (every clip, effects too) to N colours, an indexed palette:
the nearest two colours are made one, again and again, the less used taking the more used one's
colour. Nearness is Oklab with hue and chroma counted three times lightness, so a ramp gives up
its in-between steps before a blue turns grey. Each colour left is one the drawing had. With
`require colours N` in the file, `doug check` says whether the drawing fits without it.

`--packed` also writes `OUT_p.png`, the sheet as one RGBA texture a shader lights and recolours,
laid out as `OUT.png` (the same JSON), and `OUT_palette.png`, its colours:

- red: the colour's index in the palette, 1 to 31 (0 where nothing is drawn);
- green and blue: the normal (as `--normals` makes it), x to the right and y down as the image
  runs, -1 to 1 as 0 to 255; the shader makes z;
- alpha: 255 less the shine: 255 where nothing shines; on a `glow` colour, a grey step by its
  lightness against the file's lightest glow (1 there, higher on a darker one: an ember's rim
  shines less than its core); never 0 on a drawn pixel, so an importer that clears colour under
  alpha 0 keeps the index and the normal.

The palette is 32 pixels wide, index 0 empty, the colours darkest first. A sheet of more than 31
colours is refused, so `--packed` goes with `--colours 31` or fewer. A model's normals are its
solids' with or without `--normals`.

`--skins dusk,frost` (palettes of the file) adds a row to `OUT_palette.png` for each: the same
drawing recoloured by an index's row, no sheet of its own. Each index takes the colour most of its
pixels have in that palette. Where `--colours` made one index of colours a skin keeps apart (a
white helm and a plume the skin turns orange), the export says so, naming the index and the two
colours: give more colours or keep the two apart in the file.

```sh
doug export knight.char --format aseprite --colours 24 --packed --trim -o knight.json
doug export knight.char --format aseprite --colours 31 --packed --skins dusk -o knight.json
```

`--godot` writes `OUT.tres` beside the JSON: a Godot 4 `SpriteFrames` resource Godot loads as it
is, on the PNG beside it (the sheet is trimmed, as with `--trim`). Each frame is an `AtlasTexture`
whose margin keeps where its piece sits in the cell, so a frame stands where it was drawn; each
clip is an animation with its loop (a clip without `loop` plays once) and its durations in
milliseconds (speed 1000). Its metadata holds what the JSON adds: `events` (`{clip: {event:
[frames]}}`), `hitstop` (`{clip: {frame: ms}}`, with `--hitstop data`), `frame_data` (`{clip:
Vector3i(startup, active, recovery)}` for a clip with a `hit...` event: below) and `origin`, where the
character stands in the cell: for a model the ground between its feet (`model foot=`, doubled
with `--upscale 2`), else the middle of the drawing's bottom (`sprite.offset = cell / 2 - origin`
stands it there, so `position.y` is the floor for every character). With
`--points`, `--areas` and `--hull` it also holds `points` (`{clip: [{name: Vector2}, ...]}`, a
dictionary a frame), `areas` (`{clip: [{joint: [PackedFloat32Array(x0, y0, x1, y1, r), ...]}]}`)
and `hulls` (`{clip: [{joint: PackedVector2Array}]}`), in the cell's pixels as the frames are.
Each sheet laid out as the colour one gets its own resource on its own image, the same frames:
`OUT_p.tres` (`--packed`), `OUT_n.tres` (`--normals`), `OUT_mask.tres` (`--mask`) and
`OUT_fx.tres` (`--split-fx`). Godot's importer fills the colour under clear pixels; with nearest
filtering that changes nothing on screen.

**A ready Godot scene.** (The contract a game relies on, with its format version: [godot.md](godot.md).)
`doug export FILE.char --scene [--areas JOINT,...] [--hurt JOINT,...]
[--points NAME,...] -o OUT.json` also writes `OUT.doug.tscn`, a scene the game instances as it is
(or inherits): no script of the game puts anything together. `--scene` implies `--format
aseprite`, `--godot` and `--hitstop data`, and `--hull 8` when there are areas. The scene:

| Node | Type | What it holds |
|---|---|---|
| root (the sprite's name) | `Node2D`, script `res://addons/doug/doug_character.gd` | `metadata/hitstop` (`{clip: {frame: ms}}`); 0,0 is where the character stands (`origin`) |
| `Sprite` | `AnimatedSprite2D` on `OUT.tres` | not playing, `centered = false`, `offset = -origin`; the player sets its animation and frame |
| `Hitbox` | `Area2D` | a `CollisionPolygon2D` a `--areas` joint, on only on frames with a `hit...` event |
| `Hurtbox` | `Area2D` | a `CollisionPolygon2D` a `--hurt` joint, on on every frame it has 3 corners or more: the body apart from the weapon (below) |
| `Points` | `Node2D` | a `Marker2D` a `--points` name, moved each frame |
| `AnimationPlayer` | `AnimationPlayer` | an animation a clip (`loop_mode` 1 for a clip with `loop`), discrete tracks for the sprite, each polygon, its `disabled` and each point, and a method track calling `_doug_event(name, frame)` on each event; stepped on the physics tick |

A hurt joint is what it carries without what the hit joints and the other hurt joints carry:
`--areas hand.R --hurt head,chest,hips` gives the head; the trunk and arms without the sword hand;
the hips and legs. They never hold the weapon nor each other, so a blade that touches the other's
blade is a parry, not a hit. A joint written `-NAME` is left out of the body (`--hurt
head,chest,hips,-cape,-braid`: no hurt on cape or braid). The JSON has them per frame as `hurt`
(capsules) and `hurtHulls` (polygons), beside `areas` and `hulls`; an unknown joint is an error.
At the duelist's lunge contact the body's polygons end at x 84, the blade at 103 (before, the
chest's reached the blade's tip).

Positions are pixels less the origin, times the frames' durations in seconds. Godot keeps `.`, `:`,
`@`, `/`, `"` and `%` out of node names, so each becomes `_` (`hand.R` is `Hitbox/hand_R`). With
`--scene` the `.tres` files beside it (the side sheets too) leave out `points`, `areas` and `hulls`
(the scene holds them; the duelist's resource goes from 705 KB to 32 KB); the JSON keeps them.
The scene is on the colour sheet: a game that draws the packed sheet with its shader sets that on
the inherited scene. Mirror a character with `scale.x = -1` on the root, never `flip_h`: the
sprite, the polygons and the points turn together. The hit-stop is data: the scene never freezes
by itself, the game holds both fighters when a blow lands.

With a `game` line in the file, `--scene` alone is enough: `doug export duelist.char --scene -o
art/duelist.json`. For a side view, export `dirs=right` and turn the character left in Godot.

Every `.tres` and scene carries `metadata/doug_format` (the format, now 1) and
`metadata/doug_version`; a scene in a newer format than the project's script says so in Godot's
output (run `doug godot-init` again). `doug godot-init DIR` writes `DIR/addons/doug/doug_character.gd` (once per project, again after
updating Doug): `class_name DougCharacter`, `signal doug_event(name, clip, frame)`, `play(clip)`
and `hitstop_ms(clip, frame)`. `tools/godot/check.sh` (`GODOT=` names the program) exports two
characters into a temporary project, imports it headless and compares every clip's frame,
polygons, their on and off, and points with the JSON; in an idle clip a foot point stands within
5 px of the origin, with and without `--fit-top`. A scene whose `Hitbox` is renamed must fail it,
and one in a newer format must make the script speak.

**Frame data.** A blow's startup, active and recovery, as a fighting game counts them at 60 frames a
second: the frames before its first frame with an event whose name starts with `hit`, from there
to the end of the last such frame (at least 1 each), and the rest. `doug check --motion` prints
them for each clip that hits (hit-stop holds left out), `doug contact` puts them in the clip's
title, and the `.tres` carries them as the sheet plays (`--hitstop data` leaves the freeze out).
A light blow has 4 to 8 frames of startup, a heavy one 15 to 25; a recovery longer than its
startup leaves the fighter open.

```sh
doug export knight.char --format aseprite --godot --hitstop data -o sprites/knight.json
```

`--normals` writes `OUT_n.png`, the normal map frame for frame (red right, green up, blue toward
the viewer, as Godot and Unity read it). A model's body takes its normals from the solids
themselves, the slope of each one's surface where the pixel's ray met it, so a helm is round and
an arm a cylinder whatever their colours; what the solids did not draw (the outline, smears,
effects) and a drawing that is not a model take an estimate from the picture (the distance to the
silhouette's edge and to other materials).

An export draws a model's poses and then its clips on every core of the machine. A build that runs
several Doug processes at once gives each a share with `DOUG_THREADS=N` (a whole number, at least
1); without it each process takes all the cores. `DOUG_TIME=1` says on stderr how long each step
of an export took (reading, drawing the model, colours, the poses traced for normals and masks,
clips, laying out the sheet, the PNG, and each side sheet: effects and mask, weapon, normal maps,
normal sheet, packed), to see where a slow build spends its time. The side sheets cost little
beside the sheet: each pose is traced once for the normals and every mask together, and they are
laid out on the sheet's own packing.

### Many exports in one run

`doug build JOBS [--jobs N] [--force]` runs every line of the file JOBS, each a `doug export` or `doug sprite`
command as it would be typed after `doug` (its own `--set`, `--palette`, `--variant` and options;
paths from the folder Doug runs in; a line starting with `#` is a comment). `N` lines run at once,
a quarter of the cores by default, and each takes an even share of the cores for its own drawing,
so one run fills the machine without starting more threads than it has. A model drawn for one line
serves the lines that draw the same file with other colours (a palette changes colours, never the
drawing): such lines run one after another, and only the last few drawings are kept, so a long
file does not fill the memory. Every line runs; the failed ones are listed after, and Doug ends
with an error.

A line is skipped when nothing it depends on has changed since it last ran well: its words, the
Doug program, every file it read (the `.char`, what it includes or extends, part libraries), and its
outputs still there (`-o`, and an Aseprite export's `.png`). Doug keeps what each line read in
`JOBS.done` beside the jobs file; the summary says how many were up to date. After editing one
character, only its lines run again. `--force` runs every line.

`doug build JOBS --watch` builds, then waits for a save of the jobs file, of any file a line read
(from `JOBS.done`) or of one of its outputs (deleted, say), and builds again, one line a round
(`1 jobs, 0 failed, 0.2 s (197 ms)`); a failed line or a broken file is said and waited out. With
the jobs file in a Godot project and every `-o` inside it, a saved `.char` is in the game in
about 0.4 s (the duelist): the editor reimports it when you go back to it. Every file Doug writes
goes in whole (`.NAME.PID.N.tmp` beside it, renamed over it, retried for a moment on Windows),
so Godot never reads half a sheet, and an `-o` folder that is not there is made.

```
# art.jobs
export swallow.char --format aseprite -o out/swallow.json
export swallow.char --format aseprite -o out/swallow_dusk.json --palette dusk
export swallow.char --format aseprite -o out/swallow_cut.json --set arm=0
sprite swallow_big.char -o out/face_swallow.png --view portrait
```

Each output is the same, byte for byte, as its command run alone. `doug export --palette all` draws
the model once for all its colourways too.

## `.style` lines

`ink #rrggbb` is the outline colour; `pass NAME key=value ...` lines run in order, and a pass not
listed does not run. Before any pass, flat and fixed-tone regions take their colour and shaded
regions their ramp's step 1.

| Pass | Settings (defaults) | Does |
|---|---|---|
| `shade` | `weights=0.45,0.55 cuts=0.3,0.75 light=top-left` | Per connected mass: three bands across its box by position; edges facing the light a step up, facing away a step down, the lit corner the top step; masses under 3 cells across take simpler edge rules. `light=top-right` mirrors it |
| `despeckle` | `times=2` | A tone with no neighbour of its own joins its neighbours' tone |
| `lamp` | `near=0.55 mix=0.42 mix-odd=0.5 far=0.3` | Edges facing the sprite's lamp take the top steps, warmed toward its colour |
| `lift-dark` | `below=0.13` | A shaded edge pixel darker than this luma climbs a step |
| `glints` | `color=#f6f8fb` | The sprite's glints |
| `sparks` | `color=#ffd25a` | The sprite's sparks |
| `rim` | `side=right steps=2 depth=1 ramps=` | A rim of light: the silhouette's edge on `side` (right, left, top or bottom; right is the back light against a top-left key), `depth` pixels in, climbs `steps` steps of its ramp (shaded and fixed-tone regions; flat colours keep theirs). Only runs of two or more along the edge are lit, so a diagonal's stair gets no lone pixel. `ramps=plate,steel` limits it to those ramps. Put it before `outline` |
| `outline` | `mode=selective soften=0.2 tones=0` | One pixel of ink around the ink; `selective` uses a light material's darkest step under or left of it; `full` is all ink; `tones=1`: fixed-tone regions (hand-toned clusters) soften it too |
| `aa` | `mix=0.5` | Selective anti-aliasing, after `outline`: a line pixel at the elbow of a stair in the silhouette (the drawing on two sides at a right angle, line or nothing on the other two, both legs two pixels or longer: a one-pixel jag is left alone) takes the step of its neighbours' ramps nearest its colour mixed `mix` toward them, so curves read round. It adds no colour to the palette |
| `clean` | `perfect=1 orphans=1 notches=0` | Clean-up of the cells a free turn put on the grid (a `turn`, a bone turned live), run on the region grid when a frame is posed, before the other passes, wherever the line stands; an unturned drawing never changes. `perfect`: a cell making an L in a 1-pixel line of its char goes (the pixel-perfect rule); `orphans`: a turned cell with no 8-neighbour of its char takes its neighbours'; `notches`: an empty cell with 3 sides on one turned char is filled (off by default: it also fills a star's points) |

## Ramps

`ramp NAME gen=#base steps=N` makes a ramp around a colour (its middle step) in Oklab, Björn
Ottosson's perceptual space, so its steps are even to the eye (`src/sprite/ramp.rs`):

- Lightness runs evenly over `spread` (0.1 per step by default: Oklab ΔL 0.1, inside the lint's
  0.06 to 0.15 window).
- The hue turns as the steps leave the middle, `hue` degrees at the ends (default 20): the darks
  toward blue (Oklch 265), the lights toward yellow (85), never past them. Shadows cool, lights
  warm: the painter's hue shifting taught by Slynyrd's Pixelblog and Pedro Medeiros's colour
  tutorials, with the darks meeting near one near-black.
- Chroma peaks in the middle: the ends lose `sat` of it (default 0.45) by the square of their
  distance, the lights a little more than the darks (rich darks, desaturated lights). A dark end
  keeps a high HSV saturation at low chroma, so the end steps lose chroma until the saturation (as
  the lint reads it) peaks inside the ramp.

`ramp NAME from=#a,#b,#c steps=N` spaces the given key tones evenly and fills between them in
Oklab: an artist's hand-picked darkest, middle and lightest, with even in-betweens.

```text
ramp plate gen=#5a5f6e steps=8 hue=70 sat=0.35 spread=0.68
ramp crimson gen=#6a2230 steps=7 hue=26 sat=0.4 spread=0.5
ramp stone from=#1c1a22,#6c6470,#d8d0c4 steps=6
```

## Lint

`doug lint FILE.char ... [--clips [A,B,...]] [--ground #rrggbb] [--json] [--strict] [--summary]` runs artist quality
checks on rendered frames at 1x: every drawing and view and the odd frame, and with `--clips` every
frame of every clip (or those listed) plus the clip rules. For each frame it prints the rules that
warn or fail with their count, value and first cells (x,y on the frame), then each ramp's report,
and `result: ok|warn|fail`; it exits non-zero when a value passes its fail level (`--strict`: its
warn level). `--json` writes everything (every rule, value, grade and cell; per ramp its lightness
steps, hue shift and warnings); `--summary` prints the mean, median, 90th percentile and worst value
of each rule over every frame linted. The rules, what they find and why, with their sources, are in
`skills/doug-sprites/reference/quality.md`.

| Rule | Value | Warn over | Fail over |
|---|---|---|---|
| `orphans`: pixel sharing its colour with no 8-neighbour | per 1000 ink px | 92 | 180 |
| `specks`: orphan in a one-colour field | % of ink px | 0.15 | 0.4 |
| `stipple`: centre of a full 3x3 checker | % | 0.25 | 0.5 |
| `speckle`: 1-pixel tone island inside a material | % | 0.7 | 2 |
| `jaggies`: silhouette step run out of order (1,3,1), runs up to 4 long | per 1000 | 4 | 12 |
| `doubles`: L-corner the outline does not need (pixel-perfect rule) | per 1000 | 4 | 7 |
| `banding`: 1-2 px tone band whose edges step in parallel 3+ times | per 1000 band px | 7 | 100 |
| `pillow`: material mass darker on every edge, lit side no lighter (a selective outline in the material's darkest step on the lit side left out); a model only warns | masses | 1 | 2 |
| `gaps`: rim pixel not dark (ink, a ramp's darkest step, luma under 0.2) facing away from the light | per 1000 | 17 | 25 |
| `flat`: material mass of 12+ px in one tone | masses | 3 | 6 |
| `tones`: tones besides the ink in a figure 24+ px tall (a minimum) | tones | under 8 | under 4 |
| `colours`: colours in the frame | colours | 50 | 64 |
| `silhouette`: the figure's pixels as a share of its convex hull; near 100 is a blob that does not read filled black at 1x (limbs, weapon and cloth stand out of a readable one) | % | 93 | 97 |
| `ground` (with `--ground #rrggbb`, the background it is shown on): edge pixels lost on it, where neither the pixel nor one beside it differs from the ground by 0.1 in Oklab lightness | % of edge pixels | 35 | 70 |
| `head` (main drawing, when a `head` group or bone exists): the smaller side of the head's box; under 7 a face cannot hold an eye, a brow and a nose (a minimum) | px | under 7 | under 5 |
| `boil` (loops): ramp-tone pixel changing and coming back within 2 frames, nothing within 2 px of it changing | per 1000 | 1 | 3 |
| `pop`: steps where the trunk's box jumps (width by 5+, height by 4+); the trunk is the frame eroded 3 times, its largest piece (arms, shafts, smears left out) | steps | 2 | 6 |
| `still` (looping idles): longest time with no change | ms | 333 | 1000 |
| `wrap` (loops): last-to-first step over the biggest inner step | times | 1.5 | 3 |

A material is the set of colours of one ramp (as the sprite's regions use them); the ink, flat
colours and the colours the style places on purpose (glints, sparks, flicker) are never orphans,
specks, speckle or boil. The light's side for `gaps` and `pillow` is the `shade` pass's. Clip frames
are judged without their `afterimage` trails or `dissolve` effects.

Ramps (once per file, as warnings): 4 to 10 steps; Oklab lightness steps between 0.06 and 0.15;
lights warmer than darks (warmth: closeness of the HSV hue to 60 degrees; at least 3 degrees warmer)
unless the ramp is grey (mean HSV saturation 0.12 or less) or a `lint allow hue RAMP because ...`
line gives the reason; saturation highest between the ends; the Oklab hue turning one way along the
ramp (a step turning more than 8 degrees back, among steps of chroma 0.025 or more, is a stray
material). `doug lint FILE --palette all` lints every colourway as its own sprite, so each row
keeps its colour budget (`colours`) and its ramps' rules.

**The levels come from the hand-made baseline.** The 112 reference drawings (the 30 warriors' main
drawings, views and odd frames; `doug lint ... --summary`) measured:

| Rule | Mean | Median | 90th pct | Worst |
|---|---|---|---|---|
| orphans | 54.5 | 50.4 | 92.0 | 178.0 |
| specks | 0.03 | 0 | 0.14 | 0.34 |
| stipple | 0.01 | 0 | 0 | 0.19 |
| speckle | 0.21 | 0 | 0.66 | 1.74 |
| jaggies | 0.68 | 0 | 3.77 | 11.40 |
| doubles | 1.51 | 0.87 | 3.92 | 6.45 |
| banding | 3.10 | 0 | 5.86 | 94.6 (the astromancer's rim-lit hat brim) |
| pillow | 0.14 | 0 | 1 | 2 |
| gaps | 5.05 | 2.93 | 16.65 | 23.33 |
| flat | 0.82 | 0 | 3 | 6 |
| tones | 37.7 | 36 | 29 (10th pct) | 23 (fewest) |
| colours | 38.7 | 37 | 49 | 58 |

Fail levels sit just past the worst drawing and warn levels near the 90th percentile, so every
hand-made drawing passes (`regress.sh` runs `--summary` on them and fails if one fails). The
references are small (30x36) and textured, so `orphans` is high in them by design (feathers, bone,
rivets): at 64 pixels tall, clean clusters should sit far under it. The clip rules' levels come from
the literature (no pop, no boil, no frozen idle), not from the reference clips, which
the app made by program: across their 1110 clips boil has a median of 0 and a worst of 45.6 per
1000, pop a median of 0 and a worst of 27 steps (the `fly` transformation), still a worst of 2100
ms (milestone 9's first measure, before `boil` looked 2 pixels round and `pop` at the trunk only:
boil median 0.7, worst 191; pop worst 35). Of the 237
ramps the warriors use, 195 have a warning: most are 4-step ramps whose saturation peaks at the
lightest or darkest step, or whose steps are wider than 0.15.

## Examples

### Artist examples

`examples/artist/` holds original characters made to the quality bar of the best hand-made pixel
art: two about 64 pixels tall from milestone 9 (dark, baroque, devotional fantasy) and one about
48 pixels tall from milestone 10 (gothic action):

- `castellan.char`: a knight in ornate plate (a gilded brow band, gold-rimmed pauldrons), a
  crimson tabard with the gold lozenge of his order and a torn hem, a cloak, a plume, a halberd.
  Clips: `idle` (a 2.65 s breath; tabard, cloak and plume trailing; the cloak's hem swaying),
  `attack` (13 frames: ready, wind-up and a held anticipation, two smear frames, impact with the
  body sinking into the knees, a held follow-through, four frames of recovery), `walk` (8 frames;
  five on the ground and three in the air per foot, body rise by `shift`, the halberd swaying a frame
  behind the arm).
- `pilgrim.char`: a figure in a heavy hooded robe with deep folds (shaped clusters: a lit ridge and
  its trough, widening and leaning out toward the hem), a rope belt with hanging cords, a
  lantern at the hip, a long staff. Clips: `idle` (a breath, the hand sliding on the planted staff,
  the lantern swinging), `attack` (13 frames, an overhead blow with the staff, the lantern swinging
  out behind and settling).

- `hunter.char` (milestone 10): a scholar hunter in a long bottle-green coat split into two tails
  with a crimson lining, a high collar and cravat, a satchel, short dark hair, a visible face (a
  1x2 eye, a nose bump), and a rapier with a brass hilt on a 32-angle sheet (redrawn, all 32
  faithful). Clips: `idle` (1.2 s: a breath and the rapier dipping a step, the tails on springs;
  never one picture over 300 ms), `dash` (a held crouch, three 50 ms frames gliding 34 px with
  afterimages, a skid with dust, back to guard), `thrust` (the arm draws back with the blade
  raised, held; the lunge swings the near leg forward and drives the rapier straight out with a
  smear; a 90 ms hit-stop; a held extension; recovery). It passes `doug lint`, `doug check` and
  `doug check --motion` with no fault.
- `friar.char` (milestone 11): a 64-px bell-warden friar in a heavy oxblood-plum habit with shaped
  fold clusters, a woven parchment scapular, a burnished bronze shoulder yoke, a tonsured head with
  a face in light and shadow, and a great bronze bell on a two-bone iron chain (wide 8-step bronze
  ramp with a sharp specular and dark reflected band; the bell `steady` on a 32-angle sheet, all 32
  faithful). Clips: `idle` (a 2.4 s kneeling vigil in `view kneel`, 300 ms beats, gentle breath and
  bell sway), `attack` (20 frames: long anticipation hoisting the bell high behind the shoulder,
  overhead whip with bronze smears, floor impact with `hitstop=110`, `shake=1`, dust, sparks and a
  resonant ring, held follow-through and a two-beat eased recovery). Passes `doug lint --clips`,
  `doug check` and `doug check --motion`.

Every pixel's tone is placed: one region char per part, material and tone (`region C RAMP tone=T`),
and the style is only `pass outline mode=selective soften=0 tones=1` with a dark violet ink, so
the outline is the material's darkest step on the lit side and the ink on the other. Ramps are
generated (`gen=`, 5 to 8 steps). The tones were laid by shaded primitives per part (planes,
cylinders, spheres lit from the top left; polished metal with a dark reflected band and a hot
specular; cloth with fold clusters) and fixed by hand. The weapons are bones drawn from 32-angle
sheets; the limbs are bones (IK on the legs, the far hand reaching the weapon's grip); tabard,
cloak, plume, cords and lantern are followers of the hips. Their drawings and clips are recorded in
`tests/sprites/artist/`; `regress.sh` requires every frame to pass `doug lint` and each file
`doug check`.

`examples/vults/` holds 30 warrior characters with `vults.style` (ramp shading, selective
outline), `flat.style` (flat tones, black outline: the same knight as `knight_flat.char`) and
`ramps.txt`. `tools/doug/regress.sh` renders every drawing and view of them and checks each
against `tests/sprites/vults/`, the frames the original app draws: all 112 are pixel-identical.

Each warrior also carries the original app's 37 clips (idle, think, run, signature attack, fly and
the rest), converted by `tools/vults/convert.mjs` into groups (`head`, `gear`, `upper`, `eyes`), a
`weapon` piece, pictures for hands and gloves, and clips. `regress.sh` renders every clip and checks
it against `tests/sprites/vults/clips/`, each frame as the app renders it over the whole canvas:
1110 clips, 8903 frames, all pixel-identical. Two things the conversion settles in data rather than
in the engine: the app's bent sleeve is written as two `line`s (the converter computes the elbow),
and the bird a warrior turns into in `fly` is the app's own drawing, written as `dots` (most of each
file's size). The app's marks over the head (`!`, `?`, `z`) are left out, as the app's own exported
sheets leave them out. A clip loops (`loop`) as the app plays it, which for `fail`, `gape`, `hello`
and `signature` differs from the design page the frames come from (it loops them).

`knight_motion.char` is the knight with motion the app does not have (milestone 4), written by
hand on top of `knight.char` (`extends`). Every clip uses the one sword of his drawing (its `s`
blade, `g` guard and `q` grip, the `sword` group, or the `weapon` piece cut from the same cells), so
the clips agree with each other. `idle`: the chest rises over tweened frames, the head follows a
frame late and the cape two frames late; the sword stays planted. `slash` (bones,
milestone 8; the sword from its angle sheet, milestone 9): his arms (`m`, `M`) and the sword are bones; the right forearm reaches with IK and
the left forearm reaches onto the sword's grip, so both hands hold it in every frame. From the idle
pose the hands take the sword back and up over his left shoulder, behind him (anticipation,
held), bring it straight up over the head and cut it forward and down in front of him with a thin
smear on the two fast frames, drive it low in front with a puff of dust (follow-through), and ease
back to planted. He faces right, so back is left: the sword's angle rises from 0 through 130 to
322 degrees, never the other way round. The sword shows in every frame (`visible=0.6`,
checked by `doug check`). `run`: the
app's run with the sword swinging with the stride, the arms, fist and sword rising with the body,
and the cape trailing; the sword is `held` from the same angle sheet as in the slash. The
file's `pass clean` cleans his arms where they are turned live. Compare with the app's clips:

```
doug sprite examples/vults/knight.char --clip signature --beside examples/vults/knight_motion.char:slash -o out/slash.gif --scale 8
doug sprite examples/vults/knight.char --clip idle --beside examples/vults/knight_motion.char:idle -o out/idle.gif --scale 8
doug sprite examples/vults/knight.char --clip run --beside examples/vults/knight_motion.char:run -o out/run.gif --scale 8
```
