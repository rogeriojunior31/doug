#!/usr/bin/env bash
# Doug regression check: unit tests, then the example drawings, views and clips against their
# recorded frames (tests/sprites), templates, adapters and the agent skill. Run from anywhere:
#   tools/doug/regress.sh            three Vults warriors (the knight and two others), about 30 s
#   DOUG_FULL=1 tools/doug/regress.sh  all 30 warriors and their 1110 clips, a few minutes
# The three cover what the roster uses: the humanoid template and its knight (adapters, Aseprite),
# a robed warrior (necromancer) and a flying one (wing).
set -euo pipefail
cd "$(dirname "$0")/../.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [ -n "${DOUG_FULL:-}" ]; then
  pick() { cat; }
else
  pick() { grep -E "/(knight|necromancer|wing)[./]"; }
fi

echo "== cargo test"
cargo test --release --quiet 2>&1 | grep -E "test result|FAILED|panicked|^error" -A4
cargo build --release --quiet 2>/dev/null
exe=target/release/doug
[ -f "$exe.exe" ] && exe="$exe.exe"

echo "== sprites (examples/vults/*.char against tests/sprites/vults/*.txt)"
ok=0
for want in $(ls tests/sprites/vults/*.txt | pick); do
  b=$(basename "$want" .txt); id=${b%%.*}; rest=${b#"$id"}; rest=${rest#.}
  case "$rest" in "") set -- ;; odd) set -- --odd ;; *) set -- --view "$rest" ;; esac
  "$exe" sprite "examples/vults/$id.char" -o "$tmp/sprite.txt" "$@"
  if ! cmp -s "$tmp/sprite.txt" "$want"; then
    echo "FAIL: $b differs"; diff "$tmp/sprite.txt" "$want" | head -10; exit 1
  fi
  ok=$((ok+1))
done
echo "ok: $ok frames pixel-identical"
echo "== clips (examples/vults/*.char --clip against tests/sprites/vults/clips/*.txt)"
ok=0
# Every clip of a warrior in one run (--every-clip), then each recorded clip compared.
mkdir -p "$tmp/clips"
for id in $(ls tests/sprites/vults/clips/*.txt | pick | sed 's|.*/||; s|\..*||' | sort -u); do
  "$exe" sprite "examples/vults/$id.char" --every-clip -o "$tmp/clips" || { echo "FAIL: $id clips do not render"; exit 1; }
done
for want in $(ls tests/sprites/vults/clips/*.txt | pick); do
  b=$(basename "$want")
  if ! cmp -s "$tmp/clips/$b" "$want"; then
    echo "FAIL: clip $b differs"; diff "$tmp/clips/$b" "$want" | head -10; exit 1
  fi
  ok=$((ok+1))
done
frames=$(cat $(ls tests/sprites/vults/clips/*.txt | pick) | grep -c '^frame ')
echo "ok: $ok clips, $frames frames pixel-identical"
echo "== motion (milestone-4 clips against tests/sprites/motion/*.txt, recorded from Doug itself)"
ok=0
for want in tests/sprites/motion/*.txt; do
  b=$(basename "$want" .txt); id=${b%%.*}; clip=${b#"$id".}
  "$exe" sprite "examples/vults/$id.char" --clip "$clip" -o "$tmp/clip.txt"
  if ! cmp -s "$tmp/clip.txt" "$want"; then
    echo "FAIL: motion clip $b differs"; diff "$tmp/clip.txt" "$want" | head -10; exit 1
  fi
  ok=$((ok+1))
done
echo "ok: $ok motion clips unchanged"
echo "== templates (examples/vults/humanoid.char and the warriors made from it)"
# The template with its default slots is the knight: drawn directly, and through `doug new`.
"$exe" new examples/vults/humanoid.char -o examples/vults/.knight_new.char
trap 'rm -rf "$tmp" examples/vults/.knight_new.char' EXIT
for v in "" bare front; do
  want=tests/sprites/vults/knight${v:+.$v}.txt
  for f in examples/vults/humanoid.char examples/vults/.knight_new.char; do
    "$exe" sprite "$f" -o "$tmp/sprite.txt" ${v:+--view $v}
    if ! cmp -s "$tmp/sprite.txt" "$want"; then
      echo "FAIL: $f ${v:-main} is not the knight"; diff "$tmp/sprite.txt" "$want" | head -10; exit 1
    fi
  done
done
rm -f examples/vults/.knight_new.char
echo "ok: the template's defaults draw the knight (main, bare, front) pixel-identically"
# The new warriors are what `doug new` writes, and draw as recorded, with no unknown (magenta) pixel.
"$exe" new examples/vults/humanoid.char --set name=turkeyknight --set head=head-turkey --set weapon=staff --set hold=side --set cloth=moss -o examples/vults/.t1.char
"$exe" new examples/vults/humanoid.char --set name=kinghunter --set head=head-king --set gear=hood-hunter --set cape=cape-hunter --set metal=leather --set metal_dark=walnut --set trim=bronze -o examples/vults/.t2.char
"$exe" new examples/vults/robed.char --set name=condorcleric --set head=head-condor --set gear=ruff-condor -o examples/vults/.t3.char
trap 'rm -rf "$tmp" examples/vults/.t[123].char' EXIT
for pair in 1:turkey_knight 2:king_hunter 3:condor_cleric; do
  if ! cmp -s "examples/vults/.t${pair%%:*}.char" "examples/vults/${pair#*:}.char"; then
    echo "FAIL: examples/vults/${pair#*:}.char is not what doug new writes"; diff "examples/vults/.t${pair%%:*}.char" "examples/vults/${pair#*:}.char" | head -10; exit 1
  fi
done
rm -f examples/vults/.t[123].char
ok=0
for want in tests/sprites/templates/*.txt; do
  b=$(basename "$want" .txt); id=${b%%.*}; clip=${b#"$id"}; clip=${clip#.}
  if [ -z "$clip" ]; then "$exe" sprite "examples/vults/$id.char" -o "$tmp/t.txt"; else "$exe" sprite "examples/vults/$id.char" --clip "$clip" -o "$tmp/t.txt"; fi
  if grep -qi "#ff00ff" "$tmp/t.txt"; then echo "FAIL: $b has unknown-region (magenta) pixels"; exit 1; fi
  if ! cmp -s "$tmp/t.txt" "$want"; then
    echo "FAIL: $b differs"; diff "$tmp/t.txt" "$want" | head -10; exit 1
  fi
  ok=$((ok+1))
done
echo "ok: 3 warriors made with doug new; $ok drawings and clips as recorded, no magenta"
echo "== adapters (app sheets in and out, Aseprite)"
# An app sheet imported and exported again comes back byte for byte; the converted warrior exported
# as an app sheet is, clip by clip and frame by frame, the app's own (doug diff compares the clips
# both have: all but the app's takeoff and land and Doug's fly). The fixture is the knight's sheet;
# with the Vults checkout beside Doug, all its sheets (tools/vults/sheets.mjs also checks bytes).
sheets=tests/sprites/sheets/knight.json
[ -n "${DOUG_FULL:-}" ] && [ -d "${VULTS_DIR:-../Vults}"/ui/src/character/casts/warriors ] && sheets=$(ls "${VULTS_DIR:-../Vults}"/ui/src/character/casts/warriors/*.json | grep -v -e cast.json -e pack.json)
ok=0; frames=0
for sh in $sheets; do
  id=$(basename "$sh" .json)
  "$exe" import "$sh" -o "$tmp/imp.char"
  "$exe" export "$tmp/imp.char" --format app -o "$tmp/rt.json"
  if ! cmp -s "$tmp/rt.json" "$sh"; then echo "FAIL: $id: import + export is not byte-identical"; "$exe" diff "$sh" "$tmp/rt.json" | tail -5; exit 1; fi
  "$exe" export "examples/vults/$id.char" --format app --fit-top -1 -o "$tmp/own.json"
  if ! "$exe" diff "$sh" "$tmp/own.json" > "$tmp/diff.txt"; then echo "FAIL: $id: the converted warrior's export differs from its sheet"; tail -5 "$tmp/diff.txt"; exit 1; fi
  grep -q "^36 clips" "$tmp/diff.txt" || { echo "FAIL: $id: expected 36 clips in common"; tail -1 "$tmp/diff.txt"; exit 1; }
  frames=$((frames + $(tail -1 "$tmp/diff.txt" | sed -E 's/.* ([0-9]+) frames compared.*/\1/')))
  ok=$((ok+1))
done
echo "ok: $ok app sheets round-trip byte-identically; the converted warriors' exports match them ($frames frames)"
"$exe" export examples/vults/knight_motion.char --format aseprite -o "$tmp/knight_motion_aseprite.json"
# The sheet names the version that wrote it; the recorded one stays as it is.
sed -i.bak 's/"app":"doug","version":"[^"]*"/"app":"doug","version":"0.1.0"/' "$tmp/knight_motion_aseprite.json"
for e in json png; do
  if ! cmp -s "$tmp/knight_motion_aseprite.$e" "tests/sprites/sheets/knight_motion_aseprite.$e"; then echo "FAIL: the Aseprite export ($e) changed"; exit 1; fi
done
echo "ok: Aseprite export as recorded"
echo "== held items (doug check: every bone with visible= shows in every frame)"
for f in examples/rig/rigman.char examples/vults/knight_motion.char skills/doug-sprites/examples/imp.char; do
  if ! "$exe" check "$f" > "$tmp/check.txt"; then echo "FAIL: $f hides a held item"; cat "$tmp/check.txt"; exit 1; fi
  tail -1 "$tmp/check.txt"
done
echo "== lint (artist quality: the reference drawings as a report, which must stay under the fail levels)"
ids=$(ls tests/sprites/vults/*.txt | pick | sed -E 's#.*/([a-z]+)\..*#\1#; s#.*/([a-z]+)\.txt#\1#' | sort -u)
files=$(for id in $ids; do echo "examples/vults/$id.char"; done)
if ! "$exe" lint $files --summary > "$tmp/lint.txt"; then echo "FAIL: a reference drawing fails lint (its levels must let hand-made art pass)"; cat "$tmp/lint.txt"; exit 1; fi
cat "$tmp/lint.txt"
echo "== artist (examples/artist: new art must pass lint with every clip frame, and check; drawings and clips as recorded)"
if ! "$exe" lint examples/artist/*.char --clips > "$tmp/artist.txt"; then echo "FAIL: new art fails lint"; grep -B2 "fail" "$tmp/artist.txt" | head -20; exit 1; fi
ok=0
for f in examples/artist/*.char; do
  "$exe" check "$f" > /dev/null || { echo "FAIL: doug check $f"; "$exe" check "$f"; exit 1; }
  if "$exe" check "$f" --motion 2> /dev/null | grep "torn: "; then echo "FAIL: $f: a body comes apart"; exit 1; fi
  id=$(basename "$f" .char)
  "$exe" sprite "$f" -o "$tmp/a.txt"
  cmp -s "$tmp/a.txt" "tests/sprites/artist/$id.txt" || { echo "FAIL: $id differs"; exit 1; }
  for want in tests/sprites/artist/$id.*.txt; do
    clip=$(basename "$want" .txt); clip=${clip#"$id".}
    "$exe" sprite "$f" --clip "$clip" -o "$tmp/a.txt"
    cmp -s "$tmp/a.txt" "$want" || { echo "FAIL: $id clip $clip differs"; diff "$tmp/a.txt" "$want" | head -10; exit 1; }
    ok=$((ok+1))
  done
done
echo "ok: examples/artist pass lint (every clip frame) and check; $ok clips as recorded"
bash tools/artist/check.sh
echo "== scene (examples/scene: the enemy, the ruins and the effects pass lint, the ground is what its script writes, the duel is the README's GIF)"
if ! "$exe" lint examples/scene/wight.char examples/scene/ruins.char examples/scene/blows.char --clips > "$tmp/scene.txt"; then echo "FAIL: scene art fails lint"; grep -B2 "fail" "$tmp/scene.txt" | head -20; exit 1; fi
"$exe" check examples/scene/wight.char --motion > "$tmp/scene.txt" || { echo "FAIL: doug check wight"; cat "$tmp/scene.txt"; exit 1; }
cp examples/scene/ground.char "$tmp/ground.char"
py=python3; command -v "$py" > /dev/null || py=python
"$py" tools/artist/ground.py
cmp -s examples/scene/ground.char "$tmp/ground.char" || { cp "$tmp/ground.char" examples/scene/ground.char; echo "FAIL: ground.char is not what tools/artist/ground.py writes"; exit 1; }
"$exe" scene examples/scene/cloister.scene -o "$tmp/cloister.gif"
cmp -s "$tmp/cloister.gif" docs/media/cloister.gif || { echo "FAIL: the cloister scene differs from docs/media/cloister.gif (look at it, then: doug scene examples/scene/cloister.scene -o docs/media/cloister.gif)"; exit 1; }
"$exe" lint examples/asked/cat.char --clips > "$tmp/asked.txt" || { echo "FAIL: examples/asked/cat.char fails lint"; exit 1; }
echo "== examples (doug make: no example a person opens has a fail)"
mkdir "$tmp/made"
for f in examples/artist/*.char examples/asked/*.char examples/rig/*.char examples/scene/*.char skills/doug-sprites/starter/*.char skills/doug-sprites/examples/*.char; do
  id=$(basename "$f" .char)
  { "$exe" make "$f" -o "$tmp/made/$id" > "$tmp/made/$id.log" 2>&1 || echo "FAIL: doug make $f" >> "$tmp/made/$id.log"; } &
  while [ "$(jobs -r | wc -l)" -ge 4 ]; do wait -n || true; done
done
wait
if grep -E "^[0-9]+\. fail|^FAIL|^error" "$tmp"/made/*.log; then echo "FAIL: an example fails its own checks (doug make names what and where)"; exit 1; fi
echo "ok: doug make finds no fail in $(ls "$tmp"/made/*.log | wc -l) examples"
echo "== skill (skills/doug-sprites: its commands as written, its motion recipes)"
bash tools/doug/skill_check.sh
echo "all checks passed"
