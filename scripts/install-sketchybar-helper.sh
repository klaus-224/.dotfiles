#!/bin/bash
set -euo pipefail

case "${1:-}" in
    '') if_needed=false ;;
    --if-needed) if_needed=true ;;
    *) echo "Usage: ${0##*/} [--if-needed]" >&2; exit 2 ;;
esac
[[ $# -le 1 ]] || { echo "Usage: ${0##*/} [--if-needed]" >&2; exit 2; }

repo="$(cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
directory="$HOME/.local/share/sketchybar-helper"
app="$directory/SketchyBarHelper.app"
binary="$app/Contents/MacOS/sbar-helper"
link="$HOME/.local/bin/sbar-helper"

if [[ -L "$HOME/.local/bin" || -L "$directory" || -L "$app" ||
    ( -e "$app" && ! -d "$app" ) ||
    ( -L "$link" && "$(readlink "$link")" != "$binary" ) ||
    ( -e "$link" && ! -L "$link" ) ]]; then
    printf 'Conflicting helper install path under %s or %s\n' "$directory" "$HOME/.local/bin" >&2
    exit 1
fi

if "$if_needed" && [[ -x "$binary" ]] && /usr/bin/codesign --verify "$app" 2>/dev/null; then
    printf 'Reusing %s\n' "$app"
else
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$repo/sketchybar-helper/target}"
    cargo build --release --locked --manifest-path "$repo/sketchybar-helper/Cargo.toml"
    mkdir -p -- "$directory"
    stage="$(mktemp -d "$directory/.install.XXXXXXXX")"
    trap 'rm -rf -- "$stage"' EXIT
    staged_app="$stage/SketchyBarHelper.app"
    mkdir -p -- "$staged_app/Contents/MacOS"
    cp "$repo/sketchybar-helper/Info.plist" "$staged_app/Contents/Info.plist"
    cp "$CARGO_TARGET_DIR/release/sbar-helper" "$staged_app/Contents/MacOS/sbar-helper"
    /usr/bin/codesign --force --sign - "$staged_app"
    /usr/bin/codesign --verify "$staged_app"

    if [[ -d "$app" ]]; then
        mv -- "$app" "$stage/previous.app"
    fi
    if ! mv -- "$staged_app" "$app"; then
        if [[ -d "$stage/previous.app" ]]; then
            trap - EXIT
            mv -- "$stage/previous.app" "$app" || printf 'Previous bundle is in %s\n' "$stage" >&2
        fi
        exit 1
    fi
    printf 'Installed %s\n' "$app"
fi

mkdir -p -- "$HOME/.local/bin"
if [[ ! -L "$link" ]]; then
    ln -sh -- "$binary" "$link"
fi
