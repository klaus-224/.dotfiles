#!/bin/bash
set -Eeuo pipefail

# The old login shell can export Nix tool paths, CA files, and Homebrew's
# declarative Brewfile. Start with the same environment as a fresh Mac.
if [[ "${DOTFILES_MIGRATION_CLEAN:-}" != 1 ]]; then
    exec /usr/bin/env -i HOME="$HOME" USER="$(/usr/bin/id -un)" LOGNAME="$(/usr/bin/id -un)" \
        TERM="${TERM:-dumb}" TMPDIR="${TMPDIR:-/tmp}" PATH=/usr/bin:/bin:/usr/sbin:/sbin \
        DOTFILES_MIGRATION_CLEAN=1 /bin/bash "$0" "$@"
fi

case "${1:-}" in
    '') check=false ;;
    --check) check=true ;;
    *) echo "Usage: ${0##*/} [--check]" >&2; exit 2 ;;
esac
[[ $# -le 1 ]] || exit 2
if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 || "$EUID" == 0 ]]; then
    echo 'Run migration as your macOS user in a native Apple Silicon terminal.' >&2
    exit 1
fi
repo="$(cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ ! -d "$HOME/.dotfiles" || "$repo" != "$(cd -P -- "$HOME/.dotfiles" && pwd)" ]]; then
    echo 'Check out the updated dotfiles in ~/.dotfiles before migrating.' >&2
    exit 1
fi
if ! /usr/bin/xcode-select -p >/dev/null 2>&1 || ! /usr/bin/xcrun --find clang >/dev/null 2>&1; then
    echo 'Run xcode-select --install and wait for it to finish.' >&2
    exit 1
fi

cd "$repo"
step='checking migration prerequisites'
trap 'printf "Migration stopped while %s. Resolve the error and rerun this script.\n" "$step" >&2' ERR

/bin/bash scripts/link-configs.sh --from-nix --check
darwin=/run/current-system/sw/bin/darwin-uninstaller
installer=/nix/nix-installer
if [[ -L /run/current-system && ! -x "$darwin" ]]; then
    echo 'The nix-darwin uninstaller is missing. Repair nix-darwin before migrating.' >&2
    exit 1
fi
if [[ -d /nix/store || -e /nix/receipt.json || -x "$darwin" ]]; then
    if [[ ! -x "$installer" || ! -f /nix/receipt.json ]]; then
        echo 'This migration requires the Determinate Nix installer and its receipt.' >&2
        exit 1
    fi
fi

# nix-homebrew uses two store-backed links in this Mac's existing prefix.
# The normal Homebrew installer can adopt the prefix after those are removed.
prefix=/opt/homebrew
brew_links=("$prefix/bin/brew" "$prefix/Library/Homebrew")
for path in "${brew_links[@]}"; do
    if [[ -L "$path" && "$(readlink "$path")" == /nix/store/* ]]; then
        printf 'Replace Nix-backed Homebrew link: %s\n' "$path"
    fi
done
if [[ -d "$prefix/Library/Taps" ]]; then
    taps="$(find "$prefix/Library/Taps" -type l -lname '/nix/store/*' -print)"
    if [[ -n "$taps" ]]; then
        printf 'Back up and convert these Nix-managed taps to ordinary Git taps before migrating:\n%s\n' "$taps" >&2
        exit 1
    fi
fi
if [[ -x "$darwin" ]]; then
    printf 'Run nix-darwin uninstaller: %s\n' "$darwin"
fi
printf 'Install native Homebrew and mise tools using bootstrap.\n'
if [[ -x "$installer" ]]; then
    printf 'After bootstrap succeeds, run Determinate Nix uninstaller: %s\n' "$installer"
fi
if "$check"; then
    exit 0
fi

printf '\nBack up your local files and Nix configuration before continuing.\n'
printf 'This removes nix-darwin and Nix from this Mac. Continue? [y/N] '
read -r answer
[[ "$answer" == y || "$answer" == Y ]] || exit 1

step='uninstalling nix-darwin'
if [[ -x "$darwin" ]]; then
    sudo "$darwin"
    if [[ -L /run/current-system ]]; then
        echo 'nix-darwin is still active; stop before replacing Homebrew.' >&2
        exit 1
    fi
fi

step='replacing Home Manager links'
/bin/bash scripts/link-configs.sh --from-nix

step='converting Homebrew to a native installation'
for path in "${brew_links[@]}"; do
    if [[ -L "$path" && "$(readlink "$path")" == /nix/store/* ]]; then
        printf 'Removing store link %s -> %s\n' "$path" "$(readlink "$path")"
        sudo /bin/rm -- "$path"
    fi
done
if [[ -f "$prefix/.managed_by_nix_darwin" && ! -L "$prefix/.managed_by_nix_darwin" ]]; then
    sudo /bin/rm -- "$prefix/.managed_by_nix_darwin"
fi

step='installing the replacement environment'
/bin/bash scripts/bootstrap.sh

step='verifying the replacement tools'
verify_tools() {
    # Expand tool locations in the child shell after mise activates its tools.
    # shellcheck disable=SC2016
    "$prefix/bin/mise" exec -- /bin/bash -c '
        for tool in git nvim tmux gh rg aws duckdb fzf node python cargo; do
            location="$(command -v "$tool")" || exit 1
            case "$location" in
                /nix/*|/run/current-system/*) printf "Still using Nix: %s\n" "$location" >&2; exit 1 ;;
            esac
            "$tool" --version >/dev/null || exit 1
        done
    '
}
export PATH="$prefix/bin:$prefix/sbin:/usr/bin:/bin:/usr/sbin:/sbin"
verify_tools

step='uninstalling Nix'
if [[ -x "$installer" ]]; then
    sudo "$installer" uninstall
fi
if [[ -d /nix/store || -e /nix/receipt.json ]]; then
    echo 'Nix is still present. Review the uninstaller output before retrying.' >&2
    exit 1
fi

step='verifying tools after Nix removal'
verify_tools
/bin/bash scripts/link-configs.sh --check
# shellcheck disable=SC2016
/bin/zsh -lc '
    for entry in "${path[@]}"; do
        case "$entry" in
            /nix/*|/run/current-system/*) print -u2 "Still on Nix PATH: $entry"; exit 1 ;;
        esac
    done
    for tool in mise nvim tmux gh rg; do
        command -v "$tool" || exit 1
    done
'
printf '\nMigration complete. Restart the Mac to refresh login shells and services.\n'
