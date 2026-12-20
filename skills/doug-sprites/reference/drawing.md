# Drawing: rows, materials, styles

Full line tables: `docs/sprites.md` (".char lines", "`.style` lines").

## The file, top to bottom

```text
sprite imp 21x22            # name and size in pixels (the rows' length and count)
style vults.style           # the look; path relative to this file
include ramps.txt           # optional: shared ramp lines (examples/vults/ramps.txt has ~130)

ramp skin #4a1416 #7a2224 #b83a34 #e0604c    # tones, dark to light; 4 suit the shade pass
region h skin               # char h is shaded from the ramp
region e #ffd25a            # char e is one flat colour (eyes, gems, a mouth)
region t brass tone=2       # always step 2 of the ramp, never shaded

rows
    ....hhhh....            # one char per pixel, '.' empty; indentation is ignored
    3. 6h 3.                # or runs: a count then the char
end
glint 7,3                   # two bright pixels from (7, 3) rightwards
mark 5,12 9,12 b            # a seam stroke of char b, only over ink
view front                  # another drawing of the same character, same size
    ...
end
```

Render a view with `doug sprite FILE.char --view front -o front.png`; see or edit its rows with
`--grid --view front`.

## How the style reads the grid

- Each **connected mass** (4-neighbour cells of one char) is shaded on its own, in bands across its
  box, lit from the top left: edges facing the light step up a tone, edges facing away step down.
  So a separate part gets its own char even when it shares a ramp: the starter's arms are `a`, the
  head `h`, both `skin`. One char over two touching parts shades them as one lump.
- **Outline**: one pixel of ink round the ink, drawn on empty cells. Keep one empty pixel round the
  drawing for it.
- **Adjacent materials need contrast** in their middle tones, or the shading blurs the boundary.
- Masses under 3 cells across take simpler edge rules: thin limbs and shafts come out as a light
  and a dark side, as intended.

## Styles

| Style | Look |
|---|---|
| `examples/vults/vults.style` | Ramp shading from the top left, despeckle, lamp, glints, sparks, selective outline (dark ink, softened under light materials) |
| `examples/vults/flat.style` | Each part its ramp's step 1, black full outline |

Your own style is a few lines: `ink #rrggbb`, then `pass NAME key=value` lines in the order they
run (`shade`, `despeckle`, `lamp`, `lift-dark`, `glints`, `sparks`, `outline`); a pass not listed
does not run. `pass shade light=top-right` lights from the right.

## Rules for small sprites

- **Silhouette first**: fill the shape in one char, render, and check it reads as the thing at
  scale 1 before adding detail.
- **Faces**: eyes are 1 to 2 pixels of a flat bright colour in a darker frame; a 1-pixel flat dark
  mouth. The eyes are what a viewer finds first.
- **Few materials**: 4 to 7 regions for a 20-pixel character. Each must earn its colours.
- **Ramps**: 4 tones, darkest near the ink colour, lightest well below white; shift the hue slightly
  along the ramp (darks cooler, lights warmer) so it does not look grey.
- **Glints** go on metal, eyes and wet things, sparingly: one or two per part.
- **Symmetry is boring**: a front-facing figure reads better with a weapon or arm breaking it.
- **Size**: 16 to 32 pixels tall suits a game character; set the canvas a little larger in clips.

## Editing the grid

`doug sprite FILE.char --grid -o FILE.grid.txt` writes the drawing one char per pixel. Edit pixels
by replacing chars in those rows, keeping each row the drawing's width (a longer row is cut, a
shorter one padded with empty). To grow the drawing, change `sprite NAME WxH` and add the same
number of chars to every row (or rows). After growing it left or up, every coordinate in the file
(glints, marks, groups' `rows=`/`cols=`, pivots, items) moves with it.
