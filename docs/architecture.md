# Architecture

Doug turns text files into pixel-art frames. Only `cli.rs` (with `cli/live.rs` and `cli/update.rs`) reads and writes files; every other
module computes.

```
.char / .style / .parts ──► sprite::template (slots, extends, part libraries) ──► sprite::format (parse)
                                                                                        │
                                                                                        ▼
                         frame: region grid (sprite::grid) ◄── pose (sprite::anim, sprite::rotate)
                                                                                        │
                         style passes (sprite::style) ◄─────────────────────────────────┘
                                │  drawn items (sprite::draw), layers, floor
                                ▼
                  Frame (pixels) ──► io (PNG, GIF, strip) / format::pixel_text / adapt (app sheet, Aseprite)
```

| Module | Holds |
|---|---|
| `main.rs` | Entry point |
| `review.rs` | The checks in one place: `look` (lint over drawings and clips), `held` (held items and sheets), `todos` (everything to fix, by rule, with places, materials and the fix), `spot` (what one pixel is), `FIXES` (the advice) |
| `make.rs` | A sprite drawn and checked at once: the board, the marked pixels, the GIFs and the report (`doug make`, the MCP server) |
| `model::Owners` | Which solid each pixel of a drawing comes from, kept on the sprite for `review.rs` |
| `scene.rs` | Scenes: ground, things and actors on one picture and one clock, with depth, shadows and lamps (`doug scene`); reads no files |
| `look.rs` | A few pictures large, with what moved between them and each one's faults (`doug look`); `board::close` lays them out with rulers |
| `live.rs`, `live/` | The live page: its requests, a character as JSON with its pictures, notes and what a version changed; `live/` is the page itself (HTML, CSS, script), built into the program |
| `cli/update.rs` | Part of `cli.rs`: `doug update` and the daily check (curl to GitHub, the answer kept in the user's cache folder, how this copy was installed) |
| `cli/live.rs` | Part of `cli.rs`: `doug live` and `doug notes`, the files, the socket on 127.0.0.1, the folder's changes, versions and notes on disk |
| `mcp.rs` | The Model Context Protocol, a line of JSON a message, for clients of both generations; the tools' work is `cli.rs`'s |
| `setup.rs` | The agent skill inside the program, and how each app starts the MCP server (`doug setup`) |
| `board.rs` | A board: many labelled pictures on one ground, enlarged alike, cells marked (`doug make`) |
| `spec/` | The language on cards (`doug spec`, one `.md` a topic; `library/` the files `include doug:NAME` reads, built in, `game` for a game's character and sheet), and the starters `doug new` writes. A test reads the parsers' `match` arms, their named settings and `USAGE`'s options and fails on any an agent finds on no card (or in `NOT_ON_A_CARD` with why) |
| `cli.rs` | The commands: `make`, `spec`, `sprite` (drawings, views, clips, `--grid`, `--beside`, `--bones`), `new`, `export`, `import`, `diff`, `check`, `lint`, `scene`, `setup`, `mcp`, `look`, `contact`, `live`, `notes` |
| `par.rs` | Work shared among the cores with std threads (`each`, in order; `each_by`, at most N jobs at once); every pool in Doug goes through it, so `DOUG_THREADS` caps them all, and a pool inside a pool gets its worker's share of the threads |
| `io.rs` | RGBA conversion and scaling, frame strips, PNG (with its own deflate) and animated GIF (its own LZW, an exact colour table per frame) |
| `sprite/mod.rs` | `Sprite`, `Region`, `Frame`, colour helpers |
| `sprite/grid.rs` | Region grids, run-length rows, marks, connected masses |
| `sprite/style.rs` | The style passes: `shade`, `despeckle`, `lamp`, `lift-dark`, `glints`, `sparks`, `outline` |
| `sprite/anim.rs` | Clips, selections, rig operations, tweens and easing, followers, smears, frame assembly |
| `sprite/rotate.rs` | Pixel-art rotation of part of a region grid: cleanEdge (a port of torcado's shader, the default) or RotSprite (Scale2x up, nearest turn, sample down) |
| `sprite/sheet.rs` | Angle sheets: a held item measured at rest (straight: its segments), redrawn or turned once per angle, hysteresis, fidelity (`measure`) |
| `sprite/clean.rs` | Clean-up of turned cells on the region grid (pixel-perfect corners, lone cells, bites) |
| `sprite/bones.rs` | The rig: bones, forward kinematics, two-bone IK (`solve`), where a drawn point lands (`place`) |
| `sprite/ramp.rs` | Generated ramps in Oklab: `gen=` (hue-shifted round a base), `from=` (through key tones) |
| `sprite/lint.rs` | Artist quality rules on rendered frames (orphans, specks, stipple, speckle, jaggies, doubles, banding, pillow, gaps, flat, tones, colours), clip rules (boil, pop, still, wrap), ramp checks in Oklab; their warn and fail levels |
| `sprite/draw.rs` | Items drawn around the body: dots, lines, strips, pictures, turned pieces (by nearest pixel, or `smooth` through `sheet.rs`), discs, arcs, rings, bursts, puffs, pillars |
| `sprite/format.rs` | Parsers for `.char`, `.style` and `.parts`; pixel text and clip text writers |
| `sprite/template.rs` | Slots, `${...}`, `extends`, part libraries, `place`, expansion to a plain `.char` |
| `model/` | Models: joints and stances (`pose.rs`), solids as distance functions (`solid.rs`), drawing one pose at final size and blade smears (`render.rs`), the `model` block's lines (`parse.rs`), vectors and quaternions (`vec.rs`). `mod.rs::turn_clips` makes a `dirs=` clip one a way, `pose.rs::hang` swings loose joints, `render.rs::face` draws faces, `render.rs::hits` gives each pixel its solid and normal from one trace (normals and masks share it), `even`, `even_edges` and `settle` clean blades, silhouettes and loops, `Pin`s place `on=` items. `mod.rs::build` runs when a file is read and turns `show` lines and clip `stance`s into the sprite's rows and views (`CLIP#FRAME`), so nothing downstream knows about models |
| `adapt/` | Other programs' formats, never called by the sprite core: JSON (`json`), the app sheet format in and out (`appsheet`), Aseprite sheet JSON (`aseprite`: a `plan` packs a sheet once, `pixels` lays any sheet of the same frames on it), the packed sheet (`packed`: palette index, normal and shine in one RGBA texture, and its palette), Godot's `SpriteFrames` and ready character scene (`.doug.tscn`) from an Aseprite JSON (`godot`) |

## How a frame is made

1. The file is expanded (template slots, `extends`, placed library parts) and parsed into a `Sprite`.
2. The frame's drawing or view becomes a region grid, with its marks stroked over ink.
3. The frame's bones are solved (`pose`, then `reach`) and drawn (`anim::apply_bones`; a bone with
   an angle sheet takes its entry for the frame, the others are turned), then its operations pose the grid: `move`, `cut`, `set`, `turn` (with smears), followers, the whole-body
   shift and the floor.
4. The style's passes turn the grid into colours, in the order the style file lists them.
5. Drawn items and layers (`under`, `back`, `over`, `fx`) are added; `back` and `over` are
   outlined in the style's ink.
6. The frame goes out as pixel text, a PNG, a strip of frames, a GIF or an adapter's format.

## Tools

- `tools/doug/regress.sh`: unit tests and every recorded frame (see development.md).
- `tools/doug/skill_check.sh`: runs the agent skill's commands as written.
- `godot/addons/doug/doug_character.gd`: the runtime script of the exported scenes, built into the
  program and written into a Godot project by `doug godot-init`.
- `tools/godot/check.sh` (and `check.gd`): exports characters as scenes into a temporary Godot
  project and checks them in Godot headless against their JSON (`GODOT=`), and that a scene in a
  newer format is reported; `.github/workflows/ci.yml` runs it and the unit tests on every push,
  on Godot 4.8. What it checks is the contract in `godot.md` (`FORMAT` in `adapt/godot.rs`).
- Releases (`development.md`, Releasing): `dist-workspace.toml` and the `release.yml` dist
  generates from it; `.github/workflows/package-managers.yml` after each release, with
  `tools/release/scoop.sh` writing `bucket/doug.json`.
- `doug check FILE.char`: held items (`visible=`) show in every frame that poses bones, angle
  sheets are faithful at every angle and drawn entries are not cut;
  `regress.sh` runs it on the examples.
- `doug lint FILE.char`: artist quality checks with warn and fail levels; `regress.sh` reports
  them for the reference drawings.
- `tools/vults/`: scripts that read the reference warriors app (read only) to regenerate the
  examples and their expected frames.
