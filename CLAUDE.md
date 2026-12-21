# Doug

Pixel-art characters and animations from text files: region grids finished by style passes, clips
with rig operations and motion, templates, adapters. Stable Rust, no dependencies.

Everything in the repository is in English (code, comments, docs, CHANGELOG, commit messages).
Chat replies to the user follow the user's language.

## Every change ships with its docs

A change is done when all of these hold:

- `bash tools/doug/regress.sh` ends with "all checks passed" (what it guarantees and how to
  re-record Doug-made frames: `docs/development.md`).
- `CHANGELOG.md` has the change under `[Unreleased]`.
- A user-visible line, operation, option or command is in `docs/sprites.md`; one the agent skill
  uses is in `skills/doug-sprites/` too (`skill_check.sh` runs its commands as written).
- `docs/roadmap.md` has the item checked, or a newly found limitation added.
- A new module or hook is in `docs/architecture.md`.

## The quality bar and how to work

- The bar is hand-made pixel art at the level of the references in `docs/references.md`
  (Blasphemous, Symphony of the Night, Dead Cells, Katana ZERO, Final Fantasy Tactics, the
  Kingdom series, Sea of Stars). Learn their technique; every character, palette and name in Doug
  is original.
- Doug stands alone: no names, code or terms from other projects go into it. Vults is its first
  style and template set (`examples/vults/`, `tools/vults/`), never built into `src/sprite/`.
- Work in small steps, each ending in a picture or GIF you have looked at. Compare before and
  after side by side.
- Run the full regression (`DOUG_FULL=1`) only when a change touches rendering every warrior
  shares.
- The artist characters are written by scripts: edit `tools/artist/`, never `examples/artist/*.char`
  alone (`tools/artist/README.md`).
- The next tasks, with what done means for each: `docs/roadmap.md`, "Next tasks".

## Where code goes

The sprite core (`src/sprite/`) knows no app: anything one app needs is data (`examples/`), an
adapter (`src/adapt/`) or a tool (`tools/`). Tests sit beside the code in `#[cfg(test)]` modules.

## Gotchas

- Scripted edits on Windows: write files with LF (`newline=''` in Python). Otherwise whole files
  turn CRLF.
- In `.char` drawing blocks `#` is a region char: only a whole line starting with `# ` is a comment.
- Check pixel art visually: render with `--scale 8` and look at it. Unit tests do not catch an ugly
  sprite.
