# Development

## Build and test

```sh
cargo build --release          # target/release/doug(.exe)
cargo test --release           # unit tests
bash tools/doug/regress.sh     # unit tests + recorded frames, three Vults warriors (~20 s)
DOUG_FULL=1 bash tools/doug/regress.sh   # all 30 warriors (a few minutes)
```

On Windows, run `regress.sh` in Git Bash. By default it checks three Vults warriors, which between
them cover what the roster uses: the knight (the humanoid template, the app sheet and Aseprite
exports), the necromancer (robed) and the wing (flying). Run the full check when a change touches
rendering shared by every warrior, and before a release.

### What `regress.sh` guarantees

1. Every unit test passes.
2. **Sprites:** every drawing and view of the checked warriors (all 30 with `DOUG_FULL=1`: 112
   drawings) gives exactly the pixel text in `tests/sprites/vults/`, and every clip (all: 1110
   clips, 8903 frames) exactly the text in
   `tests/sprites/vults/clips/`. Those expected frames come from the original app
   (`node tools/vults/convert.mjs examples/vults tests/sprites/vults`, which also rewrites the
   `.char` files; it reads the Vults checkout at `../Vults`, or the folder in `VULTS_DIR`); they
   are never re-recorded from Doug's own output.
3. **Motion:** the clips remade with milestone-4 and milestone-8 motion
   (`examples/vults/knight_motion.char`, `idle`, `slash` and `run`) give exactly the text in
   `tests/sprites/motion/`. These are recorded from Doug itself (there is no outside reference for
   them): they guard against unintended changes. When a change means to alter them, look at the new GIFs, then re-record with
   `doug sprite examples/vults/knight_motion.char --clip NAME -o tests/sprites/motion/knight_motion.NAME.txt`.
4. **Templates:** `examples/vults/humanoid.char` with its default slots, drawn directly and through
   `doug new`, gives the knight's main drawing and both views exactly (`tests/sprites/vults/`);
   `turkey_knight.char`, `king_hunter.char` and `condor_cleric.char` are byte-identical to what
   `doug new` writes from their templates (the commands are in `regress.sh` and in each file's
   first line), and their drawings and clips give exactly the text in `tests/sprites/templates/`
   (recorded from Doug, as for motion) with no magenta pixel. After changing a part or a template on
   purpose: `python tools/vults/parts.py` (if the cut changed), the three `doug new` commands, look
   at the GIFs, then re-record with `doug sprite examples/vults/W.char [--clip C] -o tests/sprites/templates/W[.C].txt`.
5. **Adapters:** the app sheet in `tests/sprites/sheets/knight.json` (a copy of the app's own; with
   the Vults checkout beside Doug, every sheet in it instead) comes back byte for byte from
   `doug import` then `doug export --format app`, and `examples/vults/ID.char` exported with
   `--fit-top -1` matches it in `doug diff` on the 36 clips both have. The Aseprite export of
   `knight_motion.char` is byte-identical to `tests/sprites/sheets/knight_motion_aseprite.json` and
   `.png` (recorded from Doug; re-record with
   `doug export examples/vults/knight_motion.char --format aseprite -o tests/sprites/sheets/knight_motion_aseprite.json`).
   `node tools/vults/sheets.mjs` checks more against the Vults checkout: every imported sheet's
   frames rendered by `doug sprite --clip`, and the converted warriors' exports byte for byte
   against the app sheets cut down to what Doug makes.
6. **Held items:** `doug check` on `examples/rig/rigman.char`, `examples/vults/knight_motion.char`
   and the skill's `imp.char`: in every frame that poses bones, each bone with `visible=F` (a held
   weapon) shows at least that share of its cells; every angle of an angle sheet is faithful to
   the item at rest, and no frame cuts or changes the entry it draws.
7. **Lint:** `doug lint --summary` on the 30 warriors (their 112 drawings): the spread of every
   artist quality rule is printed as a report, and the run fails if a hand-made drawing passes a
   rule's fail level (the levels must let hand-made art pass; see sprites.md, Lint).
8. **Artist:** `examples/artist/*.char` (original characters for milestone 9): `doug lint --clips`
   must pass on every drawing and every clip frame, `doug check` must pass, no clip may tear a
   body in two (`torn` of `doug check --motion`), and their drawings and clips must match `tests/sprites/artist/` (re-record only after looking at the frames).
9. **Scene:** `examples/scene/`: the enemy, the ruins and the effects pass `doug lint --clips`, the enemy passes
   `doug check --motion`, `tools/artist/ground.py` writes the ground as it is, and
   `cloister.scene` draws `docs/media/cloister.gif`, byte for byte.
10. **Examples:** `doug make` finds no `fail` in any character of `examples/artist`, `asked`, `rig` and `scene`,
   nor in the skill's starters and example: what a person opens first is sound.
11. **Setup:** a unit test holds that every file of `skills/doug-sprites/` is in `src/setup.rs` (the program
   carries the skill): a new file there needs its line.
12. **Skill:** `tools/doug/skill_check.sh` runs every ```` ```sh ```` block of
   `skills/doug-sprites/SKILL.md`, `reference/export.md`, `reference/templates.md` and `reference/quality.md` as written,
   in order, in an empty directory (the block running `regress.sh` is skipped), and checks the files
   the walkthrough writes and that it has no magenta pixel; then that every ```` ```char ```` block
   of `reference/motion.md` is in `skills/doug-sprites/examples/imp.char` as written, that all its
   clips render without magenta, and that the group probe shows magenta. A change to a command,
   option or line the skill uses fails here: fix the skill in the same commit.

When a change **means** to alter frames recorded from Doug itself (motion, templates, Aseprite),
look at the new GIFs, re-record them in the same commit and say why in the commit message and the
CHANGELOG. Frames that come from the reference app are never re-recorded from Doug's output.

## Examples and images

- Examples live in `examples/`; outputs (`out/`) stay out of git.
- The README's pictures live in `docs/media` and are rebuilt with `bash tools/doug/readme_media.sh`
  (needs Python with Pillow). Rebuild them when an example they show changes.
- Check pixel art by eye: render with `--scale 8` and look at the PNG or GIF. Tests do not catch
  an ugly sprite.

## Conventions

- Everything in the repository is in English: code, comments, docs, commit messages.
- LF line endings. For scripted edits on Windows, write with `newline=''` (Python) so files don't
  turn CRLF.
- Small commits whose message says what changed and how it was checked.

## Releasing

Releases are made by [dist](https://github.com/axodotdev/cargo-dist): its settings are
`dist-workspace.toml` (and `[profile.dist]` in `Cargo.toml`), and `.github/workflows/release.yml` is
generated from them (`dist generate`; `dist init` moves to a newer dist). A release:

1. `DOUG_FULL=1 bash tools/doug/regress.sh` passes, and CI is green on main.
2. The version in `Cargo.toml`, and `[Unreleased]` in `CHANGELOG.md` becomes `## [X.Y.Z] - DATE`:
   dist makes the release's text from that section and adds the install lines and the downloads.
3. `dist plan` lists what will be built; `dist build --artifacts=local` builds this system's
   archive into `target/distrib/` to try.
4. Commit, then `git tag vX.Y.Z` and `git push origin vX.Y.Z`.

The tag runs `release.yml`: an archive per system (Windows, Linux x86_64 musl and ARM, macOS on
both chips, each with its `.sha256`), the updater `doug-update` for each, the installers
`doug-installer.ps1` and `doug-installer.sh`, and the GitHub release. Then
`.github/workflows/package-managers.yml`:

- Scoop: `bucket/doug.json` is written for the release by `tools/release/scoop.sh` and committed to
  main (`scoop bucket add doug https://github.com/rogeriojunior31/doug` reads it).
- winget: with the secret `WINGET_TOKEN` (a classic token with `public_repo`, and a fork of
  `microsoft/winget-pkgs` on the same account), Komac opens the pull request for the new version.
  The first version is sent once by hand: `komac new rogeriojunior31.Doug --version X.Y.Z --urls
  https://github.com/rogeriojunior31/doug/releases/download/vX.Y.Z/doug-x86_64-pc-windows-msvc.zip
  --submit`. Without the secret the job says so and stops.

A tag with a `-` (`v0.4.0-rc.1`) is a prerelease: it goes to neither, and `doug update` skips it.
On a pull request `release.yml` only plans. dist on Windows writes the package-managers job as
`uses: $/.github/...`: after `dist generate` there, put back `./.github/...` (`allow-dirty = ["ci"]`
lets dist take the fixed file).

The program checks once a day for a newer release and `doug update` installs it the way that copy
was installed (`src/cli/update.rs`; a package manager's copy is left to it). A build in a checkout
never asks.
