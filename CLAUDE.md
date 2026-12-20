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

## Where code goes

The sprite core (`src/sprite/`) knows no app: anything one app needs is data (`examples/`), an
adapter (`src/adapt/`) or a tool (`tools/`). Tests sit beside the code in `#[cfg(test)]` modules.

## Gotchas

- Scripted edits on Windows: write files with LF (`newline=''` in Python). Otherwise whole files
  turn CRLF.
- In `.char` drawing blocks `#` is a region char: only a whole line starting with `# ` is a comment.
- Check pixel art visually: render with `--scale 8` and look at it. Unit tests do not catch an ugly
  sprite.
