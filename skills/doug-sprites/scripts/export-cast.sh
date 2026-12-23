#!/usr/bin/env bash
# Exports every character of a folder for a game, in one `doug build` run (every core, and a
# second run redoes only what changed).
#   bash export-cast.sh DIR OUT [OPTION ...]
# Each DIR/NAME.char becomes OUT/NAME.json, OUT/NAME.png and, by default, OUT/NAME.tres (Godot 4
# SpriteFrames) with hit-stops as data. OPTIONs go on every line instead of the default
# `--godot --hitstop data`: e.g. --godot --hitstop data --normals --points tip.
# The jobs file stays as OUT/cast.jobs, to run again with `doug build OUT/cast.jobs`.
set -euo pipefail
dir=${1:?usage: export-cast.sh DIR OUT [OPTION ...]}
out=${2:?usage: export-cast.sh DIR OUT [OPTION ...]}
shift 2
opts=("$@")
[ ${#opts[@]} -gt 0 ] || opts=(--godot --hitstop data)
mkdir -p "$out"
jobs="$out/cast.jobs"
: > "$jobs"
shopt -s nullglob
n=0
for f in "$dir"/*.char; do
  name=$(basename "$f" .char)
  echo "export $f --format aseprite ${opts[*]} -o $out/$name.json" >> "$jobs"
  n=$((n + 1))
done
[ $n -gt 0 ] || { echo "no .char file in $dir"; exit 1; }
doug build "$jobs"
echo "$n characters exported to $out (jobs: $jobs)"
