#!/usr/bin/env bash
# Checks every character of a folder before export: each .char's motion and its contact sheet.
#   bash review-cast.sh DIR [OUT]
# Writes OUT/NAME_contact.png for each (OUT is DIR/review when left out) and prints a line each:
# the clips checked, the faults, and the picture to open. Ends non-zero when any file has faults.
# Open every contact sheet it names: the numbers do not show an ugly or late hit.
set -uo pipefail
dir=${1:?usage: review-cast.sh DIR [OUT]}
out=${2:-$dir/review}
mkdir -p "$out"
bad=0
shopt -s nullglob
files=("$dir"/*.char)
[ ${#files[@]} -gt 0 ] || { echo "no .char file in $dir"; exit 1; }
for f in "${files[@]}"; do
  name=$(basename "$f" .char)
  report=$(doug check "$f" --motion 2>&1)
  ok=$?
  summary=$(printf '%s\n' "$report" | tail -1)
  sheet="look at $out/${name}_contact.png"
  doug contact "$f" -o "$out/${name}_contact.png" > /dev/null 2>&1 || sheet="no contact sheet: no clips, or the file does not read"
  if [ $ok -ne 0 ]; then
    bad=1
    echo "FAIL $name: $summary"
    printf '%s\n' "$report" | grep -v ': ok$' | head -8 | sed 's/^/    /'
  else
    echo "ok   $name: $summary"
  fi
  echo "     $sheet"
done
exit $bad
