Pixel-art characters, animations and scenes from text files, written by you or by
an AI agent you talk to. One program, nothing else to install.

**New in this version**

- Faster: a model's drawings, an export and the PNG writing run on every core, a ray stops at the
  nearest solid, repeated poses are drawn once. A game fighter's sheet exports in 1 to 2 s instead
  of 3 to 6.6 s, the same bytes. `DOUG_THREADS=N` caps the cores, `DOUG_TIME=1` times each step.
- For a game engine: `doug export --trim` (frames cut to their pixels, packed), `--normals` from a
  model's solids, `--packed` (one RGBA texture: palette index, normal, shine in grey steps, with a
  32-wide palette, `--skins` a row each), `--colours N`, `--areas` and `--hull N` (hit areas as
  capsules and convex polygons), `--mask` (what a hand carries, lit), `--points`, `--hitstop data`,
  `--split-fx`.
- Livelier motion: `overlap=`, `ease=spline`, `ease=back`, `settle=`, `weight=light|medium|heavy`,
  springs on loose joints, `steps` for a planted foot, `from=STANCE`, events on frames.
- `doug build` runs many exports in one process and skips what has not changed; `doug live`,
  `doug look` and `doug notes` to see and review; MCP tools for each.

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
