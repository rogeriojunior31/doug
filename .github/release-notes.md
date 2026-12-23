Pixel-art characters, animations and scenes from text files, written by you or by
an AI agent you talk to. One program, nothing else to install.

**New in this version**

- Godot 4: `doug export --godot` writes a `SpriteFrames` `.tres` Godot loads as it is (an
  animation per clip, loops, durations, the trimmed PNG as atlas pieces), with events, hit-stop,
  points, hit areas and polygons as metadata, and one for each sheet laid out with it (packed,
  normals, mask, effects).
- `--weapon` (with `--mask`): what the hands carry on an atlas of its own, to draw over the body
  exported without it.
- Motion: `breathe=JOINT` keeps a held pose breathing, `frame impact` takes its hit-stop and shake
  from the clip's weight, and `check --motion` measures each clip's dead hold.
- Bodies: `part` ... `end part` and `use NAME on=JOINT` put a helm, shield or pauldron on any
  body, `build JOINT long= wide= thick=` reshapes one with its solids following, and
  `doug make --each ... --pick N --seed S` picks a few mixes for a crowd.

**Install.** Download the archive for your system, unpack it, and in its folder run:

| System | Archive | Command |
|---|---|---|
| Windows | `x86_64-pc-windows-msvc.zip` | `powershell -ExecutionPolicy Bypass -File .\install.ps1 -AddPath` |
| Linux | `x86_64-unknown-linux-musl.tar.gz` | `./install.sh` |
| macOS, Apple chip | `aarch64-apple-darwin.tar.gz` | `xattr -dr com.apple.quarantine . && ./install.sh` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` | `xattr -dr com.apple.quarantine . && ./install.sh` |

The programs are not signed, so Windows or macOS may warn about them. `SHA256SUMS.txt` has the sums.
The Intel macOS program is built but was not run.

**Connect.** `doug setup claude` for Claude Code; `doug setup` prints what to paste for the others.
Then ask: "Draw me a fat orange cat with a crown, standing and walking."

**What is in it**

- Characters from simple solids on joints, drawn from 1, 4 or 8 sides, or by hand in rows of pixels.
- Clips from poses, with smears, springs, hit-stop and effects; six starters to change.
- Scenes: ground, scenery and characters on one clock, with lamps and dusk.
- Checks for the usual faults of pixel art and motion, with where each one is.
- PNG, GIF, sprite sheets and Aseprite JSON; an MCP server and an agent skill.

Everything is in `CHANGELOG.md` and `docs/`.
