# Architecture

Doug turns text files into pixel-art frames. Only `cli.rs` and `mcp.rs` read and write files; every
other module computes.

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
| `cli.rs` | The commands: `sprite` (drawings, views, clips, `--grid`, `--beside`, `--bones`), `new`, `export`, `import`, `diff`, `check`, `lint`, `validate`, `watch`, `mcp`; `par_map` spreads clips over the cores |
| `mcp.rs` | `doug mcp`: the Model Context Protocol server on stdio (JSON-RPC, base64 PNG image blocks), its tools over the same functions as the commands (`check` and `export` run the binary itself), the skill and reference compiled in as resources |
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
| `sprite/validate.rs` | Authoring mistakes that render without an error: chars with no region, unknown groups (with a near name), selection chars no region has |
| `sprite/lint.rs` | Artist quality rules on rendered frames (orphans, specks, stipple, speckle, jaggies, doubles, banding, pillow, gaps, flat, tones, colours), clip rules (boil, pop, still, wrap), ramp checks in Oklab; their warn and fail levels |
| `sprite/draw.rs` | Items drawn around the body: dots, lines, strips, pictures, turned pieces, discs, arcs, rings, bursts, puffs, pillars |
| `sprite/format.rs` | Parsers for `.char`, `.style` and `.parts`; pixel text and clip text writers |
| `sprite/template.rs` | Slots, `${...}`, `extends`, part libraries, `place`, expansion to a plain `.char` |
| `adapt/` | Other programs' formats, never called by the sprite core: JSON (`json`), the app sheet format in and out (`appsheet`), Aseprite sheet JSON (`aseprite`) |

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
- `doug check FILE.char`: held items (`visible=`) show in every frame that poses bones, angle
  sheets are faithful at every angle and drawn entries are not cut;
  `regress.sh` runs it on the examples.
- `doug lint FILE.char`: artist quality checks with warn and fail levels; `regress.sh` reports
  them for the reference drawings.
- `tools/vults/`: scripts that read the reference warriors app (read only) to regenerate the
  examples and their expected frames.
