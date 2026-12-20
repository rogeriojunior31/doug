# Sprites (engine v2)

A sprite is a text file (`.char`) holding a drawing as a **region grid**, one char per pixel
naming the part it belongs to, and a **style** (`.style`) that turns the grid into pixels. The
plan behind it is in [engine-v2.md](engine-v2.md). An AI agent should read the skill,
[`skills/doug-sprites/SKILL.md`](../skills/doug-sprites/SKILL.md), which walks the same steps with
checks, recipes and pitfalls.

## Start in five minutes

```sh
cargo build --release
PATH="$PWD/target/release:$PATH"          # in Git Bash on Windows too; or call target/release/doug
mkdir -p out/try && cd out/try

# 1. A small character to start from, and the style it names
cp ../../skills/doug-sprites/starter/goblin.char imp.char
cp ../../examples/vults/vults.style .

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
doug import knight.json -o knight_sheet.char                             # a sheet as an editable .char
doug diff a.json b.json                                                  # two sheets, frame by frame
```

Pixel text lists the frame's colours, one letter each in order of first use, then letter rows:
two frames are pixel-identical exactly when their pixel text is byte-identical.

## `.char` lines

| Line | Meaning |
|---|---|
| `sprite NAME WxH` | Name and size in pixels |
| `style FILE` / `include FILE` | Read another file's lines here (path relative to this file) |
| `ramp NAME #c0 #c1 ...` | A material's tones, dark to light (2 or more; the shade pass is tuned for 4) |
| `region C RAMP` | Char `C` is shaded from a ramp |
| `region C RAMP tone=N` | Always step `N` of a ramp, never shaded |
| `region C #rrggbb` | One flat colour |
| `region "#" ...` | Quote a char a line would read as a comment or a quote |
| `mark X0,Y0 X1,Y1 C` | A seam: a 4-connected stroke of `C`, only over ink, main drawing only |
| `glint X,Y [on=CHARS]` | Two bright pixels from (X, Y) rightwards, optionally only over some chars |
| `lamp X,Y r=R #rrggbb` | A local light (half pixels allowed) |
| `flicker C #rrggbb` | A flat region's colour on odd frames |
| `spark F X,Y` / `sparks-need C` | Spark pixels on even (0) or odd (1) frames, only while `C` is drawn |
| `rows` ... `end` | The drawing, one row per line, tokens separated by spaces: a run is a count then a char (`8. 5h k 2y k 7v` is 8 empty, 5 `h`, `k`, 2 `y`, `k`, 7 `v`); any other token is its chars, one per pixel (`..hhk`). A row shorter than the width is padded with empty cells, a longer one cut |
| `view NAME` ... `end` | Another drawing of the same character |
| `group NAME SEL` | A named selection of cells clips move (`group head chars=hvyk rows=0-10`) |
| `piece NAME chars=CHARS pivot=X,Y [angle=A] [rows=A-B] [cols=A-B] [fill=X,Y0-Y1,C]` | Part of the drawing a frame can place again, turned (a held weapon), see below |
| `pic NAME C=COLOUR ...` ... `end` | A small picture, literal rows (one char per pixel), each char's colour; a char with no colour of its own takes its flat `region`'s colour |
| `clip NAME [canvas=WxH] [at=X,Y] [room=N or L,T,R,B] [loop] [floor]` ... `end` | An animation, see below |
| `sheet KEY [JSON]` | A field the sheet adapter writes (see Adapters): carried as written; the core does not read it |

`doug sprite FILE.char --grid -o OUT.txt [--view NAME]` writes a drawing's region grid as a
`rows` (or `view NAME`) block, one char per pixel, indented under an x ruler with a `# y=N`
comment every ten rows: paste it over the block, edit chars in place, render again. A blank line
in a drawing block is not a row (write `.` for an empty one).

Rows may be pasted from code as they are: on a line with quotes, each quoted string is one row
(`"", "12. 4h", "10. 8h",`). A comment starts with `# `; inside a `rows` or `view` block, where
`#` can be a region char, only a whole line starting with `# ` is a comment.

A colour in a `pic`, a clip or an item is `#rrggbb` or `RAMP:STEP`, a step of a ramp defined
above it (`plateS:3`).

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
| `move SEL by=DX,DY [fill=F]` | Moves the cells by whole pixels; cells moved off the grid are lost |
| `cut SEL [fill=F]` | Takes the cells away (a weapon put down, the body closing over it with `fill=side`) |
| `set SEL to=C` | Turns the cells into region char `C`, `to=.` empties them (a blink, a dropped arm) |
| `turn SEL about=X,Y angle=A [fill=F] [behind] [smear=C] [depth=D]` | Turns the cells `A` degrees (clockwise) about the point `X,Y`, with a pixel-art rotation (see Turning). `behind`: the turned cells only land on empty cells, so the part passes behind the body. `smear=C`: the arc the part swept since the previous frame is filled with region char `C` (see Smears) |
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
| `follow SEL to=GROUP\|body [lag=N] [drag=D] [fill=F]` | Secondary motion: the cells move as the parent moved `lag` frames earlier (default 1), see Followers |

Operations run in the order written. `F`, what a moved or cut cell leaves behind: `none` (empty,
the default), `below` (the cell below, else left, else right: a head lifted off its neck), `side`
(left, else right, else below: gear lifted off the body) or one region char (the body under a limb).

A frame is built in this order: drawing, operations, style (with the frame's colours, lamp and the
frame's parity for flicker and sparks), floor, dissolve; then on the canvas `under` items, `back`
items and their outline, the body at its shift, `over` items and their outline, `fx` items.

### Turning

`turn` works on region chars before the style runs, RotSprite-style: the part is enlarged 8 times
with Scale2x (which rounds diagonals instead of blocking them), turned by nearest sample, and
sampled back at each cell's centre; a lone cell left over is dropped and a one-cell hole closed. It
makes no new colour (every turned cell is one of the part's own chars) and the style shades and
outlines the turned part with the body, so its light side follows the light, not the part. Quarter
turns (0, 90, 180, 270 degrees) are exact. `about` is in pixel corners: `21.5,16` is the middle of
pixel column 21, on the top edge of row 16. The hole the part leaves is filled by `fill` as for
`move`. Two turns in one frame compose (a forearm turned about the elbow, then the whole arm about
the shoulder), each resampling once.

### Keyframes

A frame with `tween=N` is a key pose reached over `N` frames of `MS` each, starting from the frame
written before it (in a `loop`, the first frame starts from the last; otherwise from itself). The
in-betweens ease by `ease`: `linear` (the default), `in` (slow start, a swing gathering speed),
`out` (fast start, settling), `in-out`, or `hold` (stay, then jump on the last frame). What eases:
each `move`'s offset and each `turn`'s angle (matched with the same operation, same selection and
pivot, in the frame before; one it lacks starts from rest, one only the frame before has eases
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

### Followers

`follow SEL to=GROUP lag=N` moves the cells of `SEL` each frame by the motion the parent had `lag`
frames earlier: the sum of that frame's `move`s on the group `GROUP` (any `move GROUP ...`), or with
`to=body` the frame's `shift` (the follower is carried by the shift already, so it trails by the
difference). In a `loop` the lag wraps round. `drag=D` (0 to under 1) smooths it: each frame the
follower goes only `1 - D` of the way to where the lag puts it. The follower must not be in the
parent's moves itself (`group chest rows=11-22 not=hvykcw` leaves head and cape to their
followers). Followers are worked out after the tweens, as `move`s added at the end of each frame.
The lag counts frames, not milliseconds.

### Smears

`turn ... smear=C` fills the empty cells the part swept since the previous frame's angle of the
same turn (from the drawing's angle, 0, when there is none) with region char `C`: a crescent out to
the part's reach, `depth` of the reach thick (default 0.5) at the leading edge, where the part is
now, thinning to a line at the trailing edge. Since `C` is a region like any other, the style shades
and outlines the smear (`region Z smear` with a pale ramp); it only takes empty cells, so it stays
behind the body. A held frame (same angle) has no smear.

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
| `disc X,Y r=R colours=C,C,... [stops=S,S,...] [pad=P]` | A filled disc in rings: the distance from the centre over `R + P` picks the colour by how many stops it passes |
| `arc X,Y r=R from=A0 to=A1 COLOUR [width=N] [inner=COLOUR]` | An arc thickening toward its end up to N pixels inward, the inner pixels in `inner` (a weapon's smear) |
| `ring X,Y r=R or r=RX,RY COLOUR [dotted]` | An ellipse; `dotted` drops every third point, shifting on odd frames |
| `burst X,Y r=R COLOUR [tip=COLOUR] [core=COLOUR]` | Eight rays, tips and centre in their own colours, turned a little on odd frames |
| `puff X,Y r=R COLOUR [inner=COLOUR]` | A dithered disc of dust, `inner` within 0.6 of the radius |
| `pillar X0,Y0 X1,Y1 COLOUR [edge=COLOUR]` | A column of light: solid core, dithered edge |

`back` and `over` items are outlined together: every empty pixel beside one gets the style's ink.

A **piece** is cut from the main drawing as the style shades it (the resting pose), so a weapon
placed in a hand keeps its exact pixels and colours. Turning samples, for each output pixel, the
piece pixel its centre falls on: the piece keeps its length, width and colours at any angle (a
pixel-art rotation that also cleans up diagonals is milestone 4). `angle` says where the piece
points as drawn; `fill=X,Y0-Y1,C` adds the cells at column X, rows Y0 to Y1, that the drawing hides
(a shaft behind the hand), in the colour region `C` has.

### Clip output

`--clip NAME -o OUT` writes `OUT.txt` (pixel text, one block per frame: `frame I ms=MS` and the
frame's pixel text), `OUT.png` (all frames in one row) with `OUT.json` (frame size, count and each
frame's duration in ms) and `OUT.gif` (each frame its exact colours and its own duration, rounded
to hundredths of a second, empty pixels transparent). Ending `OUT` in `.txt`, `.png` or `.gif`
writes only that one. `--scale N` enlarges the PNG and the GIF.

### Comparing clips

`--beside OTHER.char:CLIP` (with `--clip`) puts a second clip 2 pixels to the right of the first, on
one timeline: each loops on its own, the whole lasts as long as the longer one, and a frame lasts
until either side changes (GIF delays are whole hundredths of a second, at least 2, so very short
frames there are rounded).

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
`sourceSize` and `duration` in whole ms) and `meta` (`image`, `size`, `frameTags`, one per clip with
its frame range, `"repeat": "1"` on a clip that does not loop; `layers`; one slice, `drawing`, the
drawing's box within a cell). Each clip is one row of the PNG and every cell has one size, the box
that holds every clip's canvas lined up on the drawing, so frames of different clips stay aligned
(a wide clip, such as the warriors' `fly`, widens every cell: list the clips to leave it out).
Checked by decoding the PNG and comparing every cell with `doug sprite --clip` (the knight's 37
clips, 305 frames, and `knight_motion.char`'s 3 clips, 29 frames); `regress.sh` guards the
`knight_motion` export against change (`tests/sprites/sheets/`). Doug does not read Aseprite files.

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
| `outline` | `mode=selective soften=0.2` | One pixel of ink around the ink; `selective` uses a light material's darkest step under or left of it; `full` is all ink |

## Examples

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
frame late and the cape two frames late; the sword stays planted. `slash`: from the idle pose, the
sword swung back behind him and held (anticipation), brought over the head and down in front in
short arcs with a thin smear at the tip, driven into the ground in front with a puff of dust
(follow-through), and eased back to planted, so it starts and ends on the idle pose. `run`: the
app's run with the sword swinging with the stride, the arms, fist and sword rising with the body,
and the cape trailing. Compare with the app's clips:

```
doug sprite examples/vults/knight.char --clip signature --beside examples/vults/knight_motion.char:slash -o out/slash.gif --scale 8
doug sprite examples/vults/knight.char --clip idle --beside examples/vults/knight_motion.char:idle -o out/idle.gif --scale 8
doug sprite examples/vults/knight.char --clip run --beside examples/vults/knight_motion.char:run -o out/run.gif --scale 8
```
