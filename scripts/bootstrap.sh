#!/bin/bash
set -Eeuo pipefail

case "${1:-}" in
    '') prepare=false ;;
    --prepare) prepare=true ;;
    *) echo "Usage: ${0##*/} [--prepare]" >&2; exit 2 ;;
esac
[[ $# -le 1 ]] || exit 2

if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 || "$EUID" == 0 ]]; then
    echo 'Run bootstrap as your macOS user in a native Apple Silicon terminal.' >&2
    exit 1
fi
repo="$(cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ ! -d "$HOME/.dotfiles" || "$repo" != "$(cd -P -- "$HOME/.dotfiles" && pwd)" ]]; then
    echo 'Clone the repository to ~/.dotfiles before running bootstrap.' >&2
    exit 1
fi
if ! /usr/bin/xcode-select -p >/dev/null 2>&1 || ! /usr/bin/xcrun --find clang >/dev/null 2>&1; then
    echo 'Run xcode-select --install, then rerun bootstrap after the install finishes.' >&2
    exit 1
fi

cd "$repo"
step='checking config links'
trap 'printf "Bootstrap failed while %s. Resolve the error above and rerun bootstrap.\n" "$step" >&2' ERR
/bin/bash scripts/link-configs.sh --check

step='installing Homebrew'
brew=/opt/homebrew/bin/brew
if [[ ! -x "$brew" ]] || ! "$brew" --version >/dev/null 2>&1; then
    installer="$(mktemp -t dotfiles-homebrew)"
    trap 'rm -f -- "$installer"' EXIT
    /usr/bin/curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh -o "$installer"
    /bin/bash "$installer"
    rm -f -- "$installer"
    trap - EXIT
fi
export PATH="/opt/homebrew/bin:/opt/homebrew/sbin:$PATH"

step='installing required Homebrew packages'
"$brew" bundle install --file="$repo/Brewfile" --no-upgrade

step='linking configs'
/bin/bash scripts/link-configs.sh

step='installing mise tools'
export PATH="/opt/homebrew/opt/curl/bin:$PATH"
if [[ -r /opt/homebrew/etc/ca-certificates/cert.pem ]]; then
    export SSL_CERT_FILE=/opt/homebrew/etc/ca-certificates/cert.pem
    export CURL_CA_BUNDLE="$SSL_CERT_FILE"
fi
mise trust "$repo/mise.toml"

step='installing prebuilt cargo-binstall'
mise install github:cargo-bins/cargo-binstall
binstall_dir="$(mise where github:cargo-bins/cargo-binstall)"
"$binstall_dir/cargo-binstall" -V
export PATH="$binstall_dir:$PATH"

step='installing mise tools'
mise install

step='building local Rust helpers'
mise run install-scripts
mise run install-sketchybar-helper --if-needed

step='checking SbarLua for Homebrew Lua'
module_dir="$HOME/.local/share/sketchybar_lua"
lua=/opt/homebrew/bin/lua
check_module() {
    LUA_PATH=';' LUA_CPATH="$1/?.so" "$lua" -e 'assert(require("sketchybar"))'
}

if ! check_module "$module_dir" 2>/dev/null; then
    step='building SbarLua'
    scratch="$(mktemp -d -t dotfiles-sbarlua)"
    trap 'rm -rf -- "$scratch"' EXIT
    git -C "$scratch" init -q
    git -C "$scratch" fetch --depth=1 https://github.com/FelixKratz/SbarLua.git dba9cc421b868c918d5c23c408544a28aadf2f2f
    git -C "$scratch" checkout --detach --quiet FETCH_HEAD
    make -C "$scratch" install INSTALL_DIR="$scratch/module"
    check_module "$scratch/module"
    mkdir -p -- "$module_dir"
    mv -f -- "$scratch/module/sketchybar.so" "$module_dir/sketchybar.so"
    rm -rf -- "$scratch"
    trap - EXIT
fi
check_module "$module_dir"

if "$prepare"; then
    printf '\nReplacement packages and helpers installed.\n'
    exit 0
fi

step='applying macOS preferences'
/bin/bash scripts/macos-settings.sh

step='starting SketchyBar'
"$brew" services start felixkratz/formulae/sketchybar
printf '\nBootstrap complete. Open Ghostty to start a fresh shell.\n'
