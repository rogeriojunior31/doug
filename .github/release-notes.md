Pixel-art characters, animations and scenes from text files, written by you or by
an AI agent you talk to. One program, nothing else to install.

**New in this version**

- Smoother in a game: `doug export --ticks 60` puts every frame on whole ticks of the game, so
  no drawing is shown one tick and then two, or never; `seam A B` makes a clip `A>B` of the
  in-betweens from one clip's end to the next one's start, for the cuts a game makes.
- Shared bodies: `include doug:quadruped` and `doug:quadruped-clips` (a wolf, a boar and a stag
  from the same clips, `doug new beast`), and `doug:biped` and `doug:biped-clips` (run, hurt,
  recoil, guardbreak, dazed, juggle, fall, getup, die for any person). Sized by `h`, the hips'
  height; `include FILE yaw=70` fills a file's parameters.
- Parts off the body: `fly JOINT POINT [on=JOINT] [turn=...]` for a thrown sword or a cut arm.
- For fighting games: frame data (startup, active, recovery at 60 a second) in `check`,
  `doug contact` (a sheet of every clip with its times, events and hits) and the `.tres`;
  `reach JOINT FROM+X,Y,Z` for stances that fit every build; the full export in half the time.

**Install.** Download the archive for your system, unpack it, and in its folder run:

| System | Archive | Command |
|---|---|---|
| Windows | `x86_64-pc-windows-msvc.zip` | `powershell -ExecutionPolicy Bypass -File .\install.ps1 -AddPath` |
| Linux | `x86_64-unknown-linux-musl.tar.gz` | `./install.sh` |
| macOS, Apple chip | `aarch64-apple-darwin.tar.gz` | `xattr -dr com.apple.quarantine . && ./install.sh` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` | `xattr -dr com.apple.quarantine . && ./install.sh` |

The programs are not signed, so Windows or macOS may warn about them. `SHA256SUMS.txt` has the sums.
The Intel macOS program is built but was not run.

**Connect.** `doug setup claude` for Claude Code, `doug setup agy` for Antigravity; `doug setup` prints what to paste for the others.
Then ask: "Draw me a fat orange cat with a crown, standing and walking."

**What is in it**

- Characters from simple solids on joints, drawn from 1, 4 or 8 sides, or by hand in rows of pixels.
- Clips from poses, with smears, springs, hit-stop and effects; six starters to change.
- Scenes: ground, scenery and characters on one clock, with lamps and dusk.
- Checks for the usual faults of pixel art and motion, with where each one is.
- PNG, GIF, sprite sheets and Aseprite JSON; an MCP server and an agent skill.

Everything is in `CHANGELOG.md` and `docs/`.
