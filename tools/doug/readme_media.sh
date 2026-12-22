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
for spec in castellan:attack castellan:walk castellan:idle hunter:thrust hunter:dash hunter:idle pilgrim:attack pilgrim:idle friar:attack friar:idle; do
  f=${spec%%:*}; c=${spec##*:}
  "$exe" sprite "examples/artist/$f.char" --clip "$c" -o "$tmp/${f}_$c.gif" --scale 4
done
for c in dash slash roll idle; do
  "$exe" sprite examples/artist/courier.char --clip "$c" -o "$tmp/courier_$c.gif" --scale 7
done
for c in turn attack idle hurt; do
  "$exe" sprite examples/artist/monk.char --clip "$c" -o "$tmp/monk_$c.gif" --scale 6
done
"$exe" sprite examples/artist/monk.char --light all -o "$tmp/monk_light.png" --scale 5
for c in vults/knight artist/warden artist/courier; do
  "$exe" sprite "examples/$c.char" --light all -o "$tmp/lit_${c#*/}.png" --scale 4
done
for l in day night; do
  "$exe" sprite examples/artist/rider.char --clip gallop --water --light "$l" -o "$tmp/rider_gallop_$l.gif" --scale 6
done
for c in walk cast hit; do
  "$exe" sprite examples/artist/warden.char --clip "$c" -o "$tmp/warden_$c.gif" --scale 6
done
for t in blue red green gold; do
  "$exe" sprite examples/artist/warden.char --palette "$t" -o "$tmp/wb_${t}_0.png" --scale 4
  "$exe" sprite examples/artist/warden.char --palette "$t" --mirror -o "$tmp/wb_${t}_1.png" --scale 4
  "$exe" sprite examples/artist/warden.char --palette "$t" --view back -o "$tmp/wb_${t}_2.png" --scale 4
  "$exe" sprite examples/artist/warden.char --palette "$t" --view back --mirror -o "$tmp/wb_${t}_3.png" --scale 4
done
for c in slash run idle; do
  "$exe" sprite examples/vults/knight_motion.char --clip "$c" -o "$tmp/knight_motion_$c.gif" --scale 5
done
for f in castellan hunter pilgrim friar courier monk rider warden; do
  "$exe" sprite "examples/artist/$f.char" -o "$tmp/$f.png" --scale 4
done
mkdir -p docs/media
# The slime of `doug spec start`, and the scene as `doug scene` draws it.
"$exe" spec start | awk '/^```char/ { on = 1; next } /^```/ { on = 0 } on' > "$tmp/slime.char"
"$exe" sprite "$tmp/slime.char" --clip idle -o docs/media/slime.gif --scale 10
for c in idle walk; do "$exe" sprite examples/asked/cat.char --clip "$c" -o "docs/media/cat_$c.gif" --scale 5; done
"$exe" scene examples/scene/cloister.scene -o docs/media/cloister.gif
if python -c "import PIL" 2>/dev/null; then
  python tools/doug/readme_media.py "$tmp" docs/media
elif command -v uv >/dev/null 2>&1; then
  uv run --with pillow python tools/doug/readme_media.py "$tmp" docs/media
else
  python tools/doug/readme_media.py "$tmp" docs/media
fi
echo "docs/media rebuilt"
