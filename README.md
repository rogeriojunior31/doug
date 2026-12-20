# Doug

**Pixel-art characters and animations from plain text.** You (or your AI agent) write a character
as a small text file: a drawing in region chars, its materials, a rig and its clips. Doug shades
it through a style file (ramps, light, outline, glints), animates it (moves, pixel-art rotation,
keyframes with easing, secondary motion, smears) and writes PNG, GIF, sprite sheets and
Aseprite-style JSON. Stable Rust, no dependencies, native on Windows, Linux and macOS.

## In five minutes

```sh
cargo build --release
PATH="$PWD/target/release:$PATH"
mkdir -p out/try && cd out/try
cp ../../skills/doug-sprites/starter/goblin.char imp.char     # a small character to start from
cp ../../examples/vults/vults.style .                          # the style it names
doug sprite imp.char -o imp.png --scale 10                     # draw it
doug sprite imp.char --grid -o imp.grid.txt                    # its rows, one char per pixel, to edit
doug sprite imp.char --clip idle -o imp_idle --scale 6         # its idle clip: .png, .json, .gif, .txt
doug export imp.char --format aseprite -o imp_sheet.json       # a sheet for a game engine
doug new ../../examples/vults/humanoid.char --set name=hero --set head=head-condor --set weapon=spear -o hero.char
```

- [Sprites](docs/sprites.md): the `.char`, `.style` and `.parts` files, clips and motion,
  templates, export and import.
- [Agent skill](skills/doug-sprites/SKILL.md): the same workflow for an AI agent, step by step,
  with recipes (idle, attack, hurt, death, hop) and pitfalls.
- `examples/vults/`: 30 hand-drawn warriors with all their clips, a humanoid template and a part
  library.

## Documentation

- [Sprites](docs/sprites.md): every file, line, operation and command
- [Engine plan](docs/engine-v2.md): the design and its milestones, each with its check
- [Architecture](docs/architecture.md): modules and how a frame is made
- [Development](docs/development.md): build, tests, what the regression check guarantees
- [Roadmap](docs/roadmap.md) and [CHANGELOG](CHANGELOG.md)

## License

MIT. See [LICENSE](LICENSE).
