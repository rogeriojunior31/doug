# tools/artist: the painters of examples/artist

Each character in `examples/artist/` is written by a script here. Edit the script, never the
`.char` alone. `check.sh`, run by `regress.sh`, fails when a `.char` no longer matches its script.

| Files | Writes |
|---|---|
| `castellan.py`, `castellan_rig.txt`, `castellan_clips.txt` | `examples/artist/castellan.char` |
| `hunter.py`, `hunter_rig.txt`, `hunter_clips.txt` | `examples/artist/hunter.char` |
| `pilgrim.py`, `pilgrim_rig.txt`, `pilgrim_clips.txt` | `examples/artist/pilgrim.char` |
| `friar.py`, `friar_rig.txt`, `friar_clips.txt` | `examples/artist/friar.char` |
| `courier.py`, `courier_rig.txt`, `courier_clips.txt` | `examples/artist/courier.char` |
| `warden.py`, `warden_rig.txt`, `warden_clips.txt` | `examples/artist/warden.char` (two diagonal facings, a `steady` lantern, four team `palette` rows) |
| `rider.py`, `rider_rig.txt`, `rider_clips.txt` | `examples/artist/rider.char` (a quadruped: four leg bones, a `despeckle` pass for its 24-px scale) |
| `monk.py`, `monk_rig.txt`, `monk_clips.txt` | `examples/artist/monk.char` (three drawings: `write_char(..., views=)` writes the front and back as `view` blocks) |
| (none) | `examples/artist/alchemist.char` is a model (`docs/sprites.md`, "Models"), not a painted drawing: edit the `.char` itself |
| `ground.py` | `examples/scene/ground.char` (three 64x64 grass tiles that join on every side). The other files in `examples/scene/` are models: edit them directly |
| `paint.py` | The painter they share (plain Python 3, no packages) |

## How a script paints

1. A `Canvas` holds, per pixel, a part (a future bone or group), a material (a ramp) and a tone
   (a step of that ramp).
2. Forms are filled with `poly_cells`, `ellipse_cells` and `capsule_cells`.
3. `shade` lights the forms from the top left with `sphere_normal`, `cyl_normal` or
   `plane_normal`, and quantises the light to the ramp's steps.
4. Details are placed by hand with `c.put(x, y, part, material, tone)`: folds, seams, the eye,
   the nose.
5. `wood_haft` paints a 2-pixel haft with grain: streaks one step darker, 2 or 3 pixels long at
   uneven spacing, so an angle sheet keeps them. `shade(..., metal=True)` gives polished metal its
   dark reflected band and specular.
6. `paint_face(cv, cx, cy, r, mood=, look=)` places a face's features from the head's centre and
   radius (heads 7 to 12 px wide): the eye 1x2, the brow, a nose bump past the outline, the mouth,
   the ear and the jaw's shadow. Moods: `calm`, `stern`, `pained`; `look="down"` lowers the eye.
   `faces_sheet.py` draws the three moods at two sizes (`docs/media/faces.png`).
7. `clean_lone` removes lone tones.
8. `write_char` turns every (part, material, tone) into a region char (`region C ramp tone=T`)
   and writes the header, the ramps and the rows.
9. The script appends `NAME_rig.txt` and `NAME_clips.txt`. In them, `chars=@part@part` names
   parts; the script replaces it with those parts' chars, which change whenever the drawing does.

## The loop for a change

```sh
python tools/artist/pilgrim.py examples/artist/pilgrim.char
doug sprite examples/artist/pilgrim.char -o out/p.png --scale 8           # look at it
doug sprite examples/artist/pilgrim.char --clip attack -o out/p_attack --scale 4
doug lint examples/artist/pilgrim.char --clips      # no "fail" in any frame of any clip
doug check examples/artist/pilgrim.char             # held items visible in every frame
doug check examples/artist/pilgrim.char --motion    # no pop, jump or frozen idle
```

When the frames look right, re-record the fixtures: `doug sprite FILE -o
tests/sprites/artist/NAME.txt`, and `--clip CLIP -o tests/sprites/artist/NAME.CLIP.txt` for each
clip. If a README picture changed, also run `bash tools/doug/readme_media.sh`.

Fix a lint failure in the art, not by loosening the rule. The usual fixes:

- an in-between fewer or an `ease=out` (speckle in a fast recovery);
- a limb put on an angle sheet with `angles=32` (speckle on a live-turned limb);
- angles at least one sheet step apart (an idle that `still` calls frozen).
