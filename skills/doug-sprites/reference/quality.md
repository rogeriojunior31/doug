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
| `specks` | an orphan whose 8 neighbours are all one colour | a dot in a flat field; pixelcore: under 0.15 % of the frame |
| `stipple` | the centre of a full 3x3 checker of two colours | dithering at sprite scale turns to mush in motion; pixelcore: under 0.25 % |
| `speckle` | a 1-pixel tone island inside a material | clusters of 2 pixels or more read as form; single tone pixels as dirt |
| `jaggies` | on the silhouette, a step run longer or shorter than both its neighbours (1,3,1) | a curve's steps must grow or shrink steadily (1,1,2,2,3), a straight line's stay even (Derek Yu's and Pedro Medeiros's line tutorials) |
| `doubles` | an L-corner in the outline that the line does not need | the pixel-perfect rule: a 1-pixel line is 8-connected, never thickened at its turns |
| `banding` | a 1-2 pixel band of one tone whose two edges step in parallel for 3 steps or more | tones stacked beside the outline (or each other) flatten the form; shade by light, not by edge distance |
| `pillow` | a material mass whose edges are darker than its inside on all four sides, evenly | pillow shading ignores the light; the lit side must be lighter than the shadow side |
| `gaps` | an outline pixel that is not dark on the side away from the light | a selective outline may open on the lit side; the shadow side stays closed |
| `flat` | a material mass of 12 pixels or more in one tone | a part with no form reads as a cut-out (pixelcore readability) |
| `tones` | tones besides the ink, in a figure 24 pixels tall or more | fewer than 4 cannot model a form (pixelcore) |
| `colours` | colours in the frame | Blasphemous-scale figures sit around 30 to 60 |
| `boil` | in a loop, a ramp-tone pixel that changes and comes back within 2 frames while nothing round it moves | shading that flickers on parts that should be still |
| `pop` | a step where the figure's box jumps (width by over 4, height by over 3) | a jump that is not motion; an attack's smears may cause a few |
| `still` | in a looping idle, the longest time nothing changes (ms) | an idle frozen for over a third of a second looks paused (pixelcore) |
| `wrap` | in a loop, the step from the last frame to the first over the biggest inner step | a loop must close without a jump |

Ramps are checked once per file: 4 to 10 steps; Oklab lightness steps between 0.06 (closer reads
as one tone) and 0.15 (wider is a jump); lights warmer than darks unless the ramp is grey (Slynyrd's
Pixelblog on palettes, Pedro Medeiros's colour tutorials, pixelcore's style reference); saturation
highest between the ends. These are warnings: a ramp that breaks the hue rule on purpose says why,
`lint allow hue RAMP because REASON`.

**Done when** `doug lint` exits 0 on the drawings, and for new art every clip frame too
(`doug lint FILE.char --clips`).
