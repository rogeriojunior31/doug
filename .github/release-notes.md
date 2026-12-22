Pixel-art characters, animations and scenes from text files, written by you or by
an AI agent you talk to. One program, nothing else to install.

**New in this version**

- `doug make` and `doug check --motion` find a body that comes apart: a torso that slides over a skirt
  standing still (`torn`), with the frame, the row and how to fix it.
- The Vults mobster stays whole when he throws his gun down.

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
