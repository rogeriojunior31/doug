# Artist quality: lint, clean-up, angle sheets

What separates a sprite that looks drawn by an artist from one that looks generated is a set of
small habits: no lone pixels, lines without doubled corners, curves whose steps grow steadily,
tones that follow the form instead of the outline, ramps that shift hue, a weapon that keeps its
shape at every angle, loops that do not flicker. `doug lint` measures them; the clean-up passes and
the angle sheet fix the ones rotation causes. The table of levels is in `docs/sprites.md` (Lint).

## Lint

```sh
doug lint imp.char
```

It renders every drawing and view (and with `--clips`, every frame of every clip, plus the clip
rules) and prints, per frame, each rule that warns or fails with its count, value and the first
cells (x,y on the frame). `--json` gives everything; `--strict` fails on a warning too;
`--summary` prints the spread of each rule over all the files given. It exits non-zero when a
value passes its fail level.

| Rule | Finds | Why it matters |
|---|---|---|
| `orphans` | a pixel no 8-neighbour shares its colour with | a lone pixel reads as noise unless it is meant (an eye, a glint; the style's glints, sparks and flicker colours are never counted) |
| `specks` | an orphan whose 8 neighbours are all one colour | a dot in a flat field; keep under 0.15 % of the frame |
| `stipple` | the centre of a full 3x3 checker of two colours | dithering at sprite scale turns to mush in motion; keep under 0.25 % |
| `speckle` | a 1-pixel tone island inside a material | clusters of 2 pixels or more read as form; single tone pixels as dirt |
| `jaggies` | on the silhouette, a step run longer or shorter than both its neighbours (1,3,1) | a curve's steps must grow or shrink steadily (1,1,2,2,3), a straight line's stay even (Derek Yu's and Pedro Medeiros's line tutorials) |
| `doubles` | an L-corner in the outline that the line does not need | the pixel-perfect rule: a 1-pixel line is 8-connected, never thickened at its turns |
| `banding` | a 1-2 pixel band of one tone whose two edges step in parallel for 3 steps or more | tones stacked beside the outline (or each other) flatten the form; shade by light, not by edge distance |
| `pillow` | a material mass whose edges are darker than its inside on all four sides, evenly | pillow shading ignores the light; the lit side must be lighter than the shadow side |
| `gaps` | an outline pixel that is not dark on the side away from the light | a selective outline may open on the lit side; the shadow side stays closed |
| `flat` | a material mass of 12 pixels or more in one tone | a part with no form reads as a cut-out |
| `tones` | tones besides the ink, in a figure 24 pixels tall or more | fewer than 4 cannot model a form |
| `colours` | colours in the frame | Blasphemous-scale figures sit around 30 to 60 |
| `silhouette` | the figure's pixels as a share of its convex hull | a figure must read filled black at 1x: limbs, weapon and cloth standing out of the mass; near 100 % is a blob |
| `ground` | with `--ground #rrggbb`: edge pixels as dark (or light) as the background | the silhouette melts into the ground there; a rim light or a lighter edge material fixes it |
| `head` | the head's smaller side, in pixels | under 7 a face cannot hold an eye, a brow and a nose |
| `boil` | in a loop, a ramp-tone pixel that changes and comes back within 2 frames while nothing round it moves | shading that flickers on parts that should be still |
| `pop` | a step where the figure's box jumps (width by over 4, height by over 3) | a jump that is not motion; an attack's smears may cause a few |
| `torn` | in a clip's frame, how far most of a row slid over the row under it (over 2 px fails) | a body cut in two at the belt; give the robe's skirt a `planted` bone, so its hem stays and its top follows |
| `still` | in a looping idle, the longest time nothing changes (ms) | an idle frozen for over a third of a second looks paused |
| `wrap` | in a loop, the step from the last frame to the first over the biggest inner step | a loop must close without a jump |

Ramps are checked once per file: 4 to 10 steps; Oklab lightness steps between 0.06 (closer reads
as one tone) and 0.15 (wider is a jump); lights warmer than darks unless the ramp is grey (Slynyrd's
Pixelblog on palettes, Pedro Medeiros's colour tutorials); saturation
highest between the ends. These are warnings: a ramp that breaks the hue rule on purpose says why,
`lint allow hue RAMP because REASON`.

**Done when** `doug lint` exits 0 on the drawings, and for new art every clip frame too
(`doug lint FILE.char --clips`).

## Ramps

Generate them, do not guess them: `ramp NAME gen=#base steps=6` makes even Oklab steps, darks
cool and lights warm, saturation highest in the middle; `ramp NAME from=#dark,#mid,#light steps=7`
fills even steps between key tones you chose. 5 to 8 steps a material at 64 px, 4 at 24 to 32 px.
Keep shared darks near one near-black, and the lit side of each material at least two steps over
its shadow side.

```text
ramp plate gen=#5a5f6e steps=8 hue=70 sat=0.35 spread=0.68
ramp robe gen=#5e5248 steps=7 hue=24 sat=0.4 spread=0.52
```

## Motion numbers

Timings at 60 fps, distances by the figure's height H:

| What | Number |
|---|---|
| Strike | 33 ms wind-up tail, 67 ms active, about 167 ms recovery; a smear about 100 ms |
| Holds | anticipation, impact and settle at least 2 frames each, even in a short clip |
| Poses | 6 to 12 a cycle; extremes at least 3 px apart |
| Idle | breath 2.4 to 4 s; nothing still longer than 333 ms; blink 100 ms every 3 to 6 s |
| Hit flash | 2 + 2 frames, keeping the outline and the eye |
| Landing | squash 2 px then 1 px |
| Walk | half stride 0.17 to 0.2 H; foot on the ground 60 to 72% of the cycle; foot lift 5 to 7% H; arms ±0.3 to 0.45 rad, a loaded arm ±0.1 to 0.15 rad with the weapon a frame behind |
| Run | half stride 0.3 H; on the ground 35 to 50%; foot lift 12 to 20% H |
| Secondary | a spring, about 1.2 Hz with little damping: one overshoot, 80 to 120 ms late (a dangling tip faster) |
| Faces at 24 to 32 px | eye 1x2 in the outline colour a little below the middle; hair 2+ steps darker than skin; a nose bump; hands 3 px at least |

## Held weapons: the angle sheet

A weapon turned live every frame is never quite the same weapon: each angle resamples it, the
style re-shades it (its light edge wanders) and in-betweens land on free angles. Give its bone
`angles=16` (or 32): Doug draws it once per angle and every frame takes the nearest entry, with
hysteresis, never a live turn. A straight weapon (blade, shaft: drawn along a pixel axis) is
redrawn from its measured parts with clean pixel lines, constant width and its own tones; any
other is turned with cleanEdge on its colours.

```text
bone sword sword pivot=15,18.5 parent=rfore steady fill=side visible=0.6 angles=16
```

Look at the sheet, and check it:

```sh
doug sprite "$DOUG_REPO/examples/vults/knight_motion.char" --angles sword --compare -o sword_angles.png --scale 6
doug sprite "$DOUG_REPO/examples/vults/knight_motion.char" --angles sword -o sword_angles.txt
doug check "$DOUG_REPO/examples/vults/knight_motion.char"
```

The PNG shows each angle turned live above the sheet's entry. The text has one `angle` block per
entry with its fidelity (blade length within 1, constant width, whole guard, same colours, no
loose pixel). When an angle reads wrong, paste its block into the `.char`, fix the pixels, and it
replaces the generated one; `doug check` measures approved entries too, and fails a frame where a
later operation cuts or changes the drawn entry (a cape `follow` should be `behind`). A weapon
drawn as an item (over a fist) is `over held BONE X,Y angle=A`, from the same sheet.

## Clean-up after turning

Parts turned live (limbs, a `turn`) can leave the habits rotation causes. `pass clean` (in the
`.char` or the style) runs on the cells a free turn put there, before shading, so the outline is
drawn again round them: `perfect` takes out an L-corner of a 1-pixel line, `orphans` a cell
cut off from its char; `notches=1` also fills one-cell bites (off by default: it fills a star's
points too). It never touches an unturned drawing.

## The artist's workflow

1. Key poses first: draw or pose the extremes (contact, anticipation, impact) and look at each at
   1x and at scale 6.
2. In-betweens with tweens and easing; secondary motion with followers (`follow ... behind` for a
   cape behind a weapon).
3. Weapon from the angle sheet; fix any angle that reads wrong as an approved `angle` block.
4. `doug lint FILE.char --clips` and `doug check FILE.char`: fix what they list, by hand in the
   rows or with a frame's `set`, until both pass.
5. Look again: tile every frame (`--columns 8 --bg #1c1a20 --scale 6`) and read it like an artist.

`examples/artist/castellan.char` and `pilgrim.char` in the Doug repo are worked examples: one
region char per part, material and tone (`region C plate tone=3`), the style only
`pass outline mode=selective soften=0 tones=1`, ramps from `gen=`, the weapon a bone with
`angles=32`, cloth and lantern as followers of the hips (`follow tabard to=hips lag=1`).
