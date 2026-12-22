#!/bin/sh
# Installs doug on Linux or macOS, from a downloaded release (doug beside this file) or a checkout
# (built with cargo). Uses no network of its own.
#   ./install.sh [--to DIR] [--skill [DIR]]
#     --to DIR       where the program goes (default ~/.local/bin)
#     --skill [DIR]  also the agent skill (default ~/.claude/skills/doug-sprites)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
to="$HOME/.local/bin"
skill=""
while [ $# -gt 0 ]; do
  case "$1" in
    --to) [ $# -gt 1 ] || { echo "--to needs a folder" >&2; exit 1; }; to=$2; shift 2 ;;
    --skill)
      skill="$HOME/.claude/skills/doug-sprites"; shift
      case "${1:-}" in ""|--*) ;; *) skill=$1; shift ;; esac ;;
    *) echo "usage: ./install.sh [--to DIR] [--skill [DIR]]" >&2; exit 1 ;;
  esac
done
if [ -f "$here/doug" ]; then
  exe="$here/doug"
elif [ -f "$here/Cargo.toml" ]; then
  command -v cargo >/dev/null || { echo "No doug beside this file and no cargo to build it: get Rust from https://rustup.rs, or a release." >&2; exit 1; }
  (cd "$here" && cargo build --release)
  exe="${CARGO_TARGET_DIR:-$here/target}/release/doug"
else
  echo "No doug and no Cargo.toml beside $0" >&2; exit 1
fi
mkdir -p "$to"
# Beside it, then in its place: a doug that is running keeps its own file.
cp "$exe" "$to/.doug.new"
chmod 755 "$to/.doug.new"
mv -f "$to/.doug.new" "$to/doug"
"$to/doug" help >/dev/null
echo "installed: $to/doug"
if [ -n "$skill" ]; then
  if [ -e "$skill" ] && ! grep -q '^name: doug-sprites$' "$skill/SKILL.md" 2>/dev/null; then
    echo "not touched: $skill is there and is not this skill" >&2; exit 1
  fi
  rm -rf "$skill"
  mkdir -p "$(dirname "$skill")"
  cp -R "$here/skills/doug-sprites" "$skill"
  echo "installed: $skill"
fi
case ":$PATH:" in
  *":$to:"*) echo "next: doug setup (connect Claude or another agent), or: doug new golem -o rocky.char && doug make rocky.char" ;;
  *) echo "add it to your PATH: export PATH=\"$to:\$PATH\"" ;;
esac
