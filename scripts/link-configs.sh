#!/bin/bash
set -euo pipefail

check=false
from_nix=false
for argument in "$@"; do
    case "$argument" in
        --check) check=true ;;
        --from-nix) from_nix=true ;;
        *) echo "Usage: ${0##*/} [--check] [--from-nix]" >&2; exit 2 ;;
    esac
done

repo="$(cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
config="${XDG_CONFIG_HOME:-$HOME/.config}"
if [[ "$config" != /* ]]; then
    echo 'XDG_CONFIG_HOME must be an absolute path' >&2
    exit 1
fi

sources=(
    nvim ghostty git/gh-dash leaf mise/config.toml aerospace sketchybar gh/config.yml
    tmux/.tmux.conf zsh/.zshenv zsh/.zprofile zsh/.zshrc zsh/.zshrc.d git/.gitconfig
)
destinations=(
    "$config/nvim" "$config/ghostty" "$config/gh-dash" "$config/leaf"
    "$config/mise/config.toml" "$config/aerospace" "$config/sketchybar" "$config/gh/config.yml"
    "$HOME/.tmux.conf" "$HOME/.zshenv" "$HOME/.zprofile" "$HOME/.zshrc"
    "$HOME/.zshrc.d" "$HOME/.gitconfig"
)

# Home Manager created links into a generation's home-manager-files tree.
# Match the exact managed destination, including dangling generation links.
home_manager_link() {
    local destination="$1" relative="${1#"$HOME"/}"
    [[ -L "$destination" && "$(readlink "$destination")" == /nix/store/*-home-manager-files/"$relative" ]]
}

# A Home Manager generation can contain generated files as well as links into
# dotfiles. Only retire the latter (or an already-dangling generation link).
validate_managed_source() {
    local destination="$1" expected="$HOME/.dotfiles/$2"
    if [[ -e "$destination" && "$(readlink -f "$destination")" != "$(readlink -f "$expected")" ]]; then
        printf 'Home Manager link does not resolve to the expected dotfiles source: %s\n' "$destination" >&2
        printf 'Back up its contents and resolve the conflict before migrating.\n' >&2
        return 1
    fi
}

old_mise=false
if "$from_nix" && home_manager_link "$config/mise"; then
    validate_managed_source "$config/mise" mise
    old_mise=true
fi

retired_links=()
check_link() {
    local source="$1" destination="$2" parent="${2%/*}"
    if [[ ! -e "$source" ]]; then
        printf 'Missing link source: %s\n' "$source" >&2
        return 1
    fi
    while [[ -n "$parent" && "$parent" != "$HOME" ]]; do
        if "$old_mise" && [[ "$parent" == "$config/mise" ]]; then
            parent="${parent%/*}"
            continue
        fi
        if [[ -L "$parent" || ( -e "$parent" && ! -d "$parent" ) ]]; then
            printf 'Conflicting parent: %s\n' "$parent" >&2
            return 1
        fi
        parent="${parent%/*}"
    done
    if "$old_mise" && [[ "$destination" == "$config/mise/config.toml" ]]; then
        printf 'Replace Home Manager directory link: %s\n' "$config/mise"
        retired_links+=("$config/mise")
    elif "$from_nix" && home_manager_link "$destination"; then
        validate_managed_source "$destination" "${source#"$repo"/}" || return 1
        printf 'Replace Home Manager link: %s\n' "$destination"
        retired_links+=("$destination")
    elif [[ -L "$destination" && "$(readlink "$destination")" == "$source" ]]; then
        printf 'Linked: %s\n' "$destination"
    elif [[ -e "$destination" || -L "$destination" ]]; then
        printf 'Conflicting destination: %s\n' "$destination" >&2
        return 1
    else
        printf 'Link: %s -> %s\n' "$destination" "$source"
    fi
}

conflicts=false
for index in "${!sources[@]}"; do
    check_link "$repo/${sources[index]}" "${destinations[index]}" || conflicts=true
done
if "$conflicts"; then
    echo 'Resolve the listed conflicts before linking configs.' >&2
    exit 1
fi
if "$from_nix" && home_manager_link "$config/borders"; then
    validate_managed_source "$config/borders" borders
    printf 'Retire Home Manager Borders link: %s\n' "$config/borders"
    retired_links+=("$config/borders")
fi
if "$check"; then
    exit 0
fi
if [[ ${#retired_links[@]} -gt 0 ]]; then
    backup="$(mktemp -d "$HOME/.dotfiles-nix-links.XXXXXXXX")"
    printf 'Saving old link targets in %s\n' "$backup"
    for destination in "${retired_links[@]}"; do
        printf '%s -> %s\n' "$destination" "$(readlink "$destination")" >> "$backup/links.txt"
        mv -- "$destination" "$backup/${destination##*/}"
    done
fi
for index in "${!sources[@]}"; do
    destination="${destinations[index]}"
    [[ -L "$destination" && "$(readlink "$destination")" == "$repo/${sources[index]}" ]] && continue
    mkdir -p -- "${destination%/*}"
    ln -sh -- "$repo/${sources[index]}" "$destination"
done
