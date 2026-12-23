#!/usr/bin/env bash
# Checks the agent skill (skills/doug-sprites) against what Doug really does:
# 1. runs every ```sh block of SKILL.md, then of reference/rows.md, export.md, templates.md, quality.md, model.md
#    and game.md,
#    as written, in one shell in an empty directory (the block with regress.sh is skipped: it is this
#    check's caller); each must succeed, and the walkthrough's files must be there, with no magenta;
# 2. every ```char recipe block of reference/motion.md is in examples/imp.char as written, every
#    clip of that file renders with no magenta, and the group probe (the ```text block starting
#    `clip probe`) does show magenta.
# Run from anywhere: tools/doug/skill_check.sh (regress.sh runs it).
set -euo pipefail
cd "$(dirname "$0")/../.."
repo=$(pwd)
skill=skills/doug-sprites
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
exe=target/release/doug
[ -f "$exe.exe" ] && exe="$exe.exe"

# The ```sh blocks of a markdown file, in order, as one script.
blocks() {
  awk -v want="$2" '
    /^```/ { if (inside) { inside = 0; if (keep) printf "%s", buf; buf = ""; next }
             inside = 1; keep = ($0 == "```" want); buf = ""; next }
    inside { buf = buf $0 "\n" }' "$1"
}

{
  echo "set -euo pipefail"
  echo "export DOUG_REPO='$repo'"
  echo "export PATH=\"$repo/target/release:\$PATH\""
  echo "doug help"
  for f in "$skill/SKILL.md" "$skill/reference/rows.md" "$skill/reference/export.md" "$skill/reference/templates.md" "$skill/reference/quality.md" "$skill/reference/model.md" "$skill/reference/game.md"; do
    blocks "$f" sh | grep -v 'regress\.sh'
  done
} > "$work/walk.sh"
n=$(grep -c '^doug ' "$work/walk.sh")
mkdir "$work/w"
if ! (cd "$work/w" && bash "$work/walk.sh" > "$work/walk.log" 2>&1); then
  echo "FAIL: a command of the skill failed"; tail -5 "$work/walk.log"; exit 1
fi
grep -q '^Commands: doug sprite' "$work/walk.log" || { echo "FAIL: doug help has no Commands line"; exit 1; }
for f in imp.png imp.txt imp.grid.txt imp_idle.png imp_idle.json imp_idle.gif imp_sheet.json imp_sheet.png imp_app.json hero.char fox.char fox.json fox.png out/fox/cast.png night.png night.gif; do
  [ -s "$work/w/$f" ] || { echo "FAIL: the walkthrough did not write $f"; exit 1; }
done
if grep -qi "#ff00ff" "$work/w/imp.txt"; then echo "FAIL: the starter has magenta pixels"; exit 1; fi
grep -q '^no magenta$' "$work/walk.log" || { echo "FAIL: the magenta check did not print 'no magenta'"; exit 1; }
echo "ok: the skill's $n doug commands run as written"
for f in knight.json knight.png knight.tres out/knight/contact.png; do
  [ -s "$work/w/$f" ] || { echo "FAIL: game.md did not write $f"; exit 1; }
done

# The scripts: a cast of two starters reviewed and exported as game.md says.
mkdir -p "$work/cast/chars"
(cd "$work/cast" && export PATH="$repo/target/release:$PATH" &&
  doug new duelist -o chars/duelist.char > /dev/null && doug new golem -o chars/golem.char > /dev/null &&
  bash "$repo/$skill/scripts/review-cast.sh" chars > review.log 2>&1 &&
  bash "$repo/$skill/scripts/export-cast.sh" chars game > export.log 2>&1) || {
  echo "FAIL: the skill's scripts"; tail -5 "$work/cast/"*.log; exit 1; }
for f in chars/review/duelist_contact.png chars/review/golem_contact.png game/duelist.tres game/golem.tres game/cast.jobs; do
  [ -s "$work/cast/$f" ] || { echo "FAIL: the scripts did not write $f"; exit 1; }
done
echo "ok: scripts/review-cast.sh and scripts/export-cast.sh check and export a cast"

# The motion recipes are the example's clips, and they render.
imp="$skill/examples/imp.char"
contains() { # is the text of file $1 a run of whole lines in file $2?
  awk 'NR == FNR { want = want $0 "\n"; next } { have = have $0 "\n" } END { exit index(have, want) ? 0 : 1 }' "$1" "$2"
}
k=0
awk '/^```char$/ { inside = 1; k++; next } /^```$/ { inside = 0; next } inside { print > (dir "/recipe" k ".txt") }' dir="$work" "$skill/reference/motion.md"
for r in "$work"/recipe*.txt; do
  contains "$r" "$imp" || { echo "FAIL: a motion.md recipe is not in $imp as written:"; head -3 "$r"; exit 1; }
  k=$((k + 1))
done
clips=$(awk '/^clip / { print $2 }' "$imp")
for c in $clips; do
  "$exe" sprite "$imp" --clip "$c" -o "$work/c.txt"
  if grep -qi "#ff00ff" "$work/c.txt"; then echo "FAIL: $imp clip $c has magenta"; exit 1; fi
done
cp "$imp" "$work/probe.char"
sed -i "s|^style .*|style vults.style|" "$work/probe.char"
cp examples/vults/vults.style "$work/"
awk '/^```text$/ { inside = 1; buf = ""; next } /^```$/ { if (inside && buf ~ /^clip probe/) printf "%s", buf; inside = 0; next } inside { buf = buf $0 "\n" }' "$skill/reference/motion.md" >> "$work/probe.char"
"$exe" sprite "$work/probe.char" --clip probe -o "$work/probe.txt"
grep -qi "#ff00ff" "$work/probe.txt" || { echo "FAIL: the group probe shows no magenta"; exit 1; }
echo "ok: $k motion recipes are clips of examples/imp.char; its $(echo $clips | wc -w) clips render, no magenta; the probe shows its group"

# The starters (goblin and golem as copied to $work/w) and examples/imp.char pass lint --clips and check --motion.
for pair in "starter/goblin.char:$work/w/imp.char" "starter/golem.char:$work/w/golem.char" "starter/duelist.char:$skill/starter/duelist.char" "starter/hound.char:$skill/starter/hound.char" "starter/shrine.char:$skill/starter/shrine.char" "starter/burst.char:$skill/starter/burst.char" "starter/beast.char:$skill/starter/beast.char" "examples/imp.char:$imp"; do
  label=${pair%%:*}; f=${pair#*:}
  if ! "$exe" lint "$f" --clips > "$work/lint.txt"; then
    echo "FAIL: $label fails doug lint --clips"; grep -B2 "fail" "$work/lint.txt" | head -20; exit 1
  fi
  if ! "$exe" check "$f" --motion > "$work/motion.txt"; then
    echo "FAIL: $label fails doug check --motion"; cat "$work/motion.txt"; exit 1
  fi
done
echo "ok: the seven starters and examples/imp.char pass doug lint --clips and doug check --motion"
