#!/usr/bin/env bash
# Rebuilds the README's pictures in docs/media: each clip as a GIF on a dark ground (so it reads on
# light and dark pages alike) and the banner of the artist characters. Needs Python with Pillow.
#   bash tools/doug/readme_media.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --release --quiet
exe=target/release/doug
[ -x "$exe" ] || exe=target/release/doug.exe
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for spec in castellan:attack castellan:walk castellan:idle hunter:thrust hunter:dash hunter:idle pilgrim:attack pilgrim:idle; do
  f=${spec%%:*}; c=${spec##*:}
  "$exe" sprite "examples/artist/$f.char" --clip "$c" -o "$tmp/${f}_$c.gif" --scale 4
done
for c in slash run idle; do
  "$exe" sprite examples/vults/knight_motion.char --clip "$c" -o "$tmp/knight_motion_$c.gif" --scale 5
done
for f in castellan hunter pilgrim; do
  "$exe" sprite "examples/artist/$f.char" -o "$tmp/$f.png" --scale 4
done
mkdir -p docs/media
python tools/doug/readme_media.py "$tmp" docs/media
echo "docs/media rebuilt"
