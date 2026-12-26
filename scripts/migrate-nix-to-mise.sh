#!/bin/bash
set -Eeuo pipefail

# Run outside a Nix-owned tmux server before removing its executable.
if [[ -n "${TMUX:-}" && "${1:-}" != --check ]]; then
    echo 'Run migration from a standalone terminal outside tmux.' >&2
    exit 1
fi

# The old login shell can export Nix tool paths, CA files, and Homebrew's
# declarative Brewfile. Start with the same environment as a fresh Mac.
if [[ "${DOTFILES_MIGRATION_CLEAN:-}" != 1 ]]; then
    exec /usr/bin/env -i HOME="$HOME" USER="$(/usr/bin/id -un)" LOGNAME="$(/usr/bin/id -un)" \
        TERM="${TERM:-dumb}" TMPDIR="${TMPDIR:-/tmp}" PATH=/usr/bin:/bin:/usr/sbin:/sbin \
        DOTFILES_MIGRATION_CLEAN=1 /bin/bash "$0" "$@"
fi

case "${1:-}" in
    '') mode=prepare ;;
    --check) mode=check ;;
    --remove-nix) mode=remove ;;
    *) echo "Usage: ${0##*/} [--check | --remove-nix]" >&2; exit 2 ;;
esac
[[ $# -le 1 ]] || exit 2
if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 || "$EUID" == 0 ]]; then
    echo 'Run migration as your macOS user in a native Apple Silicon terminal.' >&2
    exit 1
fi
repo="$(cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ ! -d "$HOME/.dotfiles" || "$repo" != "$(cd -P -- "$HOME/.dotfiles" && pwd)" ]]; then
    if [[ "$mode" == check ]]; then
        echo 'Previewing from a separate checkout. Applying requires the updated ~/.dotfiles checkout.'
    else
        echo 'Check out the updated dotfiles in ~/.dotfiles before migrating.' >&2
        exit 1
    fi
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

prefix=/opt/homebrew
brew_links=("$prefix/bin/brew" "$prefix/Library/Homebrew")
shims="$HOME/.local/share/mise/shims"
nixd="$HOME/.local/share/mise/installs/nix-nixd"
state="$HOME/.local/state/dotfiles"
prepared="$state/nix-migration-prepared"
if [[ -L "$HOME/.local/state" || -L "$state" || -L "$prepared" ||
      ( -e "$prepared" && ! -f "$prepared" ) ]]; then
    echo 'Unexpected migration state path. Inspect before migrating.' >&2
    exit 1
fi
if [[ -L "$prefix" || -L "$prefix/bin" || -L "$prefix/Library" || -L "$shims" ||
      -L "$HOME/.local" || -L "$HOME/.local/share" || -L "$HOME/.local/bin" || -L "$HOME/.local/share/mise" || -L "$HOME/.local/share/mise/installs" ]]; then
    echo 'Unexpected symlink in the Homebrew or mise installation directories. Inspect before migrating.' >&2
    exit 1
fi

# Include dangling links so interrupted migrations can be retried.
nix_link() {
    [[ -L "$1" ]] || return 1
    case "$(readlink "$1")" in
        /nix/*|/run/current-system/*|/etc/profiles/per-user/*) return 0 ;;
        *) return 1 ;;
    esac
}

for path in "${brew_links[@]}"; do
    if nix_link "$path"; then
        if [[ "$mode" != check && ! -w "${path%/*}" ]]; then
            printf 'Homebrew link parent is not writable: %s\n' "${path%/*}" >&2
            exit 1
        fi
        printf 'Back up Nix-backed Homebrew link: %s\n' "$path"
    fi
done
if [[ -d "$prefix" ]]; then
    # This Mac has ordinary Git taps and only two Nix-owned brew links.
    # Stop for other store-backed links rather than deleting unknown packages.
    store_links="$(find "$prefix" -type l \( -lname '/nix/*' -o -lname '/run/current-system/*' -o -lname '/etc/profiles/per-user/*' \) -print)"
    while IFS= read -r path; do
        [[ -z "$path" || "$path" == "${brew_links[0]}" || "$path" == "${brew_links[1]}" ]] && continue
        printf 'Unexpected Nix-backed Homebrew link: %s\n' "$path" >&2
        exit 1
    done <<< "$store_links"
fi
for directory in "$HOME/.local/bin" "$HOME/.local/share/mise/installs"; do
    [[ -d "$directory" ]] || continue
    store_links="$(find "$directory" -type l \( -lname '/nix/*' -o -lname '/run/current-system/*' -o -lname '/etc/profiles/per-user/*' \) -print)"
    while IFS= read -r path; do
        [[ -z "$path" || "$path" == "$nixd/"* ]] && continue
        printf 'Unexpected Nix-backed user tool: %s\n' "$path" >&2
        exit 1
    done <<< "$store_links"
done
for path in "$shims"/*; do
    if nix_link "$path"; then
        printf 'Replace Nix-backed mise shim: %s\n' "$path"
    fi
done
if [[ -e "$nixd" || -L "$nixd" ]]; then
    printf 'Back up the obsolete mise Nix backend installation: %s\n' "$nixd"
fi
printf 'Preparation installs native Homebrew and mise tools; Nix remains installed.\n'
printf 'Removal requires a separate --remove-nix invocation after preparation.\n'
if [[ "$mode" == check ]]; then
    exit 0
fi

export PATH="$prefix/bin:$prefix/sbin:/usr/bin:/bin:/usr/sbin:/sbin"
# Retain old kegs during the transition, including versions used by existing apps.
export HOMEBREW_NO_INSTALL_CLEANUP=1
fingerprint="$(/usr/bin/shasum -a 256 Brewfile mise.toml mise/config.toml \
    scripts/bootstrap.sh scripts/link-configs.sh scripts/migrate-nix-to-mise.sh)"

# Serialize the two phases to avoid moving links or uninstalling concurrently.
mkdir -p "$state"
lock="$state/nix-migration.lock"
if ! mkdir "$lock"; then
    printf 'Migration is already running; inspect %s before retrying.\n' "$lock" >&2
    exit 1
fi
trap 'rmdir -- "$lock"' EXIT

verify_tools() {
    local tool resolved
    /bin/bash scripts/link-configs.sh --check
    for tool in "$prefix/bin/brew" "$prefix/bin/mise" "$prefix/bin/cargo"; do
        resolved="$(readlink -f "$tool")"
        [[ -x "$tool" && "$resolved" == "$prefix/"* ]] || {
            printf 'Replacement executable is unavailable: %s\n' "$tool" >&2
            return 1
        }
    done
    [[ "$("$prefix/bin/brew" --repository)" == "$prefix" ]] || {
        echo 'Homebrew still uses a non-native repository.' >&2
        return 1
    }
    for tool in "$shims"/*; do
        if nix_link "$tool"; then
            printf 'Still using a Nix-backed shim: %s\n' "$tool" >&2
            return 1
        fi
    done
    # Verify the executable behind each tool, including symlink targets and
    # directly linked libraries, while the Nix store still exists.
    # shellcheck disable=SC2016
    "$prefix/bin/mise" exec -- /bin/bash -ec '
        for tool in git nvim tmux gh rg aws duckdb fzf node python cargo pnpm uv; do
            location="$(command -v "$tool")"
            resolved="$(readlink -f "$location")"
            case "$resolved" in
                /nix/*|/run/current-system/*|/etc/profiles/per-user/*)
                    printf "Still using Nix: %s\n" "$resolved" >&2
                    exit 1 ;;
            esac
            libraries="$(/usr/bin/otool -L "$resolved" 2>/dev/null || true)"
            if [[ "$libraries" == *"/nix/store/"* ]]; then
                printf "Still linked against Nix: %s\n" "$resolved" >&2
                exit 1
            fi
            if [[ "$tool" == tmux ]]; then
                "$tool" -V >/dev/null
            else
                "$tool" --version >/dev/null
            fi
        done
    '
    # Check the shims themselves, which are used by non-interactive Zsh.
    for tool in nvim tmux gh rg node python; do
        [[ -x "$shims/$tool" ]] || {
            printf 'Missing replacement shim: %s/%s\n' "$shims" "$tool" >&2
            return 1
        }
        resolved="$(readlink -f "$shims/$tool")"
        case "$resolved" in
            /nix/*|/run/current-system/*|/etc/profiles/per-user/*)
                printf 'Still using Nix: %s\n' "$resolved" >&2
                return 1 ;;
        esac
    done
}

if [[ "$mode" == prepare ]]; then
    printf '\nBack up your local files and Nix configuration before continuing.\n'
    printf 'Prepare standalone Homebrew, configs, and mise tools? [y/N] '
    read -r answer
    [[ "$answer" == y || "$answer" == Y ]] || exit 1

    step='recording migration preparation'
    rm -f -- "$prepared"

    step='replacing Home Manager links'
    /bin/bash scripts/link-configs.sh --from-nix

    step='backing up Nix-owned Homebrew and mise links'
    backup="$(mktemp -d "$HOME/.dotfiles-nix-tooling.XXXXXXXX")"
    printf 'Saving old tooling links in %s\n' "$backup"
    mkdir -p "$backup/shims"
    for path in "${brew_links[@]}"; do
        if nix_link "$path"; then
            mv -- "$path" "$backup/${path##*/}"
        fi
    done
    if [[ -f "$prefix/.managed_by_nix_darwin" && ! -L "$prefix/.managed_by_nix_darwin" ]]; then
        mv -- "$prefix/.managed_by_nix_darwin" "$backup/"
    fi
    for path in "$shims"/*; do
        if nix_link "$path"; then
            mv -- "$path" "$backup/shims/"
        fi
    done
    if [[ -e "$nixd" || -L "$nixd" ]]; then
        mv -- "$nixd" "$backup/"
    fi

    step='installing the replacement environment'
    if ! /bin/bash scripts/bootstrap.sh --prepare; then
        # If installation never created a replacement path, restore the old
        # launcher/library symlinks. Keep any partially installed native files
        # and the backups for inspection and retry.
        if [[ ! -e "$prefix/bin/brew" && ! -L "$prefix/bin/brew" &&
              ! -e "$prefix/Library/Homebrew" && ! -L "$prefix/Library/Homebrew" ]]; then
            for path in "${brew_links[@]}"; do
                if [[ -L "$backup/${path##*/}" ]]; then
                    mv -- "$backup/${path##*/}" "$path"
                fi
            done
            if [[ -f "$backup/.managed_by_nix_darwin" ]]; then
                mv -- "$backup/.managed_by_nix_darwin" "$prefix/"
            fi
        fi
        # Preserve access to old tools when a replacement shim was not created.
        for path in "$backup/shims"/*; do
            destination="$shims/${path##*/}"
            if [[ -L "$path" && ! -e "$destination" && ! -L "$destination" ]]; then
                mv -- "$path" "$destination"
            fi
        done
        printf 'Preparation failed. Nix remains installed; tooling backups are in %s.\n' "$backup" >&2
        exit 1
    fi
    "$prefix/bin/mise" reshim --force
    step='verifying the replacement tools'
    verify_tools
    (umask 077; printf '%s\n' "$fingerprint" > "$prepared")
    printf '\nPreparation complete. Nix and nix-darwin are still installed.\n'
    printf 'Test your tools, then run %s --remove-nix from a standalone terminal.\n' "$0"
    exit 0
fi

step='verifying preparation before removing Nix'
if [[ ! -f "$prepared" || "$(cat "$prepared")" != "$fingerprint" ]]; then
    echo 'Complete a successful preparation run for this checkout before removing Nix.' >&2
    exit 1
fi
verify_tools
printf '\nConfirm your backup is recoverable and close Nix-dependent sessions.\n'
printf 'Uninstall nix-darwin and Nix from this Mac? [y/N] '
read -r answer
[[ "$answer" == y || "$answer" == Y ]] || exit 1

step='uninstalling nix-darwin'
if [[ -x "$darwin" ]]; then
    sudo "$darwin"
    if [[ -L /run/current-system ]]; then
        echo 'nix-darwin is still active; stop before uninstalling Nix.' >&2
        exit 1
    fi
fi

# The system uninstaller can change launchd services and shell setup.
# Check the replacement again before the permanent Nix store removal.
step='verifying the replacement after nix-darwin removal'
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
# shellcheck disable=SC2016
/bin/zsh -lc '
    for entry in "${path[@]}"; do
        case "$entry" in
            /nix/*|/run/current-system/*|/etc/profiles/per-user/*)
                print -u2 "Still on Nix PATH: $entry"; exit 1 ;;
        esac
    done
    for tool in mise nvim tmux gh rg cargo; do
        command -v "$tool" || exit 1
    done
    cd "$HOME"
    cargo --version || exit 1
'
step='applying preferences and starting SketchyBar'
/bin/bash scripts/macos-settings.sh
"$prefix/bin/brew" services start felixkratz/formulae/sketchybar
printf '\nMigration complete. Restart the Mac to refresh login shells and services.\n'
