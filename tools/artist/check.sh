#!/usr/bin/env bash
# The artist characters are painted by scripts: tools/artist/NAME.py writes examples/artist/NAME.char
# (the drawing from shaded forms and hand-placed tones, then NAME_rig.txt and NAME_clips.txt). This
# checks every script still writes its .char byte for byte, so an edit made only in the .char (and
# lost at the next run) is caught. Plain Python 3, no packages.
#   bash tools/artist/check.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
py=python3; command -v "$py" > /dev/null || py=python
for n in castellan hunter pilgrim friar courier monk rider warden; do
  "$py" "tools/artist/$n.py" "$tmp/$n.char" > /dev/null
  if ! cmp -s "$tmp/$n.char" "examples/artist/$n.char"; then
    echo "FAIL: tools/artist/$n.py does not write examples/artist/$n.char"; diff "$tmp/$n.char" "examples/artist/$n.char" | head -10; exit 1
  fi
done
echo "ok: tools/artist writes the 8 artist characters byte for byte"
