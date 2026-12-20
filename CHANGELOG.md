# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[SemVer](https://semver.org/).

## [Unreleased]

### Changed

- `knight_motion.char`: every clip uses the knight's own greatsword. `slash` starts and ends on
  the idle pose (sword planted), winds up behind him and cuts in short arcs with a thin tip smear
  (one pivot for every turn); a new `run` swings the sword with the stride and lifts arms, fist
  and sword with the body. Its recorded frames and Aseprite export are re-recorded.

### Added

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
