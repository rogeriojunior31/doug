#!/usr/bin/env bash
# Checks Doug's Godot scenes in Godot itself: a temporary project with the duelist (also with
# --fit-top: its feet stay on the origin) and a golem whose slam has a hit event, exported with
# --scene, imported headless, and every clip's frame, polygons, points and on/off compared with
# the JSON (tools/godot/check.gd). A scene with a renamed Hitbox must fail, and one in a newer
# format must make the addon say "run doug godot-init".
#   GODOT=/path/to/godot bash tools/godot/check.sh     (default: godot on the PATH)
# Prints "godot: ok" or the differences, and exits 1 on any.
set -euo pipefail
cd "$(dirname "$0")/../.."
godot=${GODOT:-godot}
command -v "$godot" >/dev/null || { echo "godot: no Godot at '$godot' (set GODOT)"; exit 1; }
# A script error can leave Godot running: every call has a time limit.
run_godot() { timeout 300 "$godot" "$@"; }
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
  # --fit-top moves the drawing in its cell: the feet must stay on the origin.
  "$exe" export art/duelist.char --scene --fit-top 10 -o art/duelist_fit.json
  "$exe" new golem -o art/golem.char
  # The golem's slam lands on its 70 ms frame: a hit event, so its fists' window is checked too.
  sed 's/^frame 70 hitstop=90 shake=1$/frame 70 hitstop=90 shake=1 event=hit/' art/golem.char > art/golem_hit.char
  grep -q 'event=hit' art/golem_hit.char || { echo "godot: the golem's slam has changed: fix the sed in check.sh"; exit 1; }
  "$exe" export art/golem_hit.char --scene --areas fist.L,fist.R --hurt head,chest,hips --points fist.R -o art/golem.json
  run_godot --headless --import >/dev/null 2>&1 || true
)
fail=0
for c in duelist duelist_fit golem; do
  feet=; [ $c = golem ] || feet=feet
  out=$(run_godot --headless --path "$tmp" -s check.gd -- "res://art/$c.doug.tscn" "res://art/$c.json" $feet 2>&1) || fail=1
  echo "$out" | grep "godot:" | sed "s/^godot:/godot: $c:/"
done
# A scene whose Hitbox is renamed breaks the contract: the check must fail, and say so.
sed 's/name="Hitbox"/name="Hits"/; s/parent="Hitbox/parent="Hits/' "$tmp/art/golem.doug.tscn" > "$tmp/art/renamed.doug.tscn"
if out=$(run_godot --headless --path "$tmp" -s check.gd -- res://art/renamed.doug.tscn res://art/golem.json 2>&1); then
  echo "godot: a scene without a Hitbox passed"; fail=1
elif echo "$out" | grep -q "no node Hitbox"; then
  echo "godot: a renamed Hitbox fails"
else
  echo "godot: a renamed Hitbox failed without saying why"; echo "$out" | tail -3; fail=1
fi
# A scene from a newer Doug than the project's script: the script says to run doug godot-init.
sed 's/^metadata\/doug_format = [0-9]*/metadata\/doug_format = 2/' "$tmp/art/golem.doug.tscn" > "$tmp/art/future.doug.tscn"
cat > "$tmp/future.gd" <<'GD'
extends SceneTree
func _initialize() -> void:
	root.add_child(load("res://art/future.doug.tscn").instantiate())
	quit()
GD
if run_godot --headless --path "$tmp" -s future.gd 2>&1 | grep -q "run doug godot-init"; then
  echo "godot: a newer format is said"
else
  echo "godot: a scene in a newer format loaded without a word"; fail=1
fi
[ $fail = 0 ] && echo "godot: ok" || { echo "godot: FAILED"; exit 1; }
