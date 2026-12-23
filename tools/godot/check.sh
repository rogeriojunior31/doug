#!/usr/bin/env bash
# Checks Doug's Godot scenes in Godot itself: a temporary project with the duelist and a golem
# whose slam has a hit event, exported with --scene, imported headless, and every clip's frame,
# polygons, points and on/off compared with the JSON (tools/godot/check.gd).
#   GODOT=/path/to/godot bash tools/godot/check.sh     (default: godot on the PATH)
# Prints "godot: ok" or the differences, and exits 1 on any.
set -euo pipefail
cd "$(dirname "$0")/../.."
godot=${GODOT:-godot}
command -v "$godot" >/dev/null || { echo "godot: no Godot at '$godot' (set GODOT)"; exit 1; }
cargo build --release --quiet
exe=$PWD/target/release/doug
[ -f "$exe.exe" ] && exe="$exe.exe"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/art"
printf 'config_version=5\n[application]\nconfig/name="doug check"\n' > "$tmp/project.godot"
cp tools/godot/check.gd "$tmp/"
(
  cd "$tmp"
  "$exe" godot-init . >/dev/null
  "$exe" new duelist -o art/duelist.char
  # The duelist's game line says its hit, hurt and points; its lunge lands (event=hit).
  "$exe" export art/duelist.char --scene -o art/duelist.json
  "$exe" new golem -o art/golem.char
  # The golem's slam lands on its 70 ms frame: a hit event, so its fists' window is checked too.
  sed 's/^frame 70 hitstop=90 shake=1$/frame 70 hitstop=90 shake=1 event=hit/' art/golem.char > art/golem_hit.char
  grep -q 'event=hit' art/golem_hit.char || { echo "godot: the golem's slam has changed: fix the sed in check.sh"; exit 1; }
  "$exe" export art/golem_hit.char --scene --areas fist.L,fist.R --hurt head,chest,hips --points fist.R -o art/golem.json
  "$godot" --headless --import >/dev/null 2>&1 || true
)
fail=0
for c in duelist golem; do
  out=$("$godot" --headless --path "$tmp" -s check.gd -- "res://art/$c.doug.tscn" "res://art/$c.json" 2>&1) || fail=1
  echo "$out" | grep "godot:" | sed "s/^godot:/godot: $c:/"
done
[ $fail = 0 ] && echo "godot: ok" || { echo "godot: FAILED"; exit 1; }
