# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[SemVer](https://semver.org/).

## [Unreleased]

### Fixed

- `knight_motion.char` `slash`: the swing ran backwards (wind-up in front, cut toward his back);
  it now winds up behind him over the left shoulder and cuts forward and down in front.

### Changed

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
