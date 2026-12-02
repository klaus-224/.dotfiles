#!/bin/bash
set -euo pipefail

case "${1:-}" in
    '') check=false ;;
    --check) check=true ;;
    *) echo "Usage: ${0##*/} [--check]" >&2; exit 2 ;;
esac
[[ $# -le 1 ]] || { echo "Usage: ${0##*/} [--check]" >&2; exit 2; }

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

check_link() {
    local source="$1" destination="$2" parent="${2%/*}"
    if [[ ! -e "$source" ]]; then
        printf 'Missing link source: %s\n' "$source" >&2
        return 1
    fi
    while [[ -n "$parent" && "$parent" != "$HOME" ]]; do
        if [[ -L "$parent" || ( -e "$parent" && ! -d "$parent" ) ]]; then
            printf 'Conflicting parent: %s\n' "$parent" >&2
            return 1
        fi
        parent="${parent%/*}"
    done
    if [[ -L "$destination" && "$(readlink "$destination")" == "$source" ]]; then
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
if "$check"; then
    exit 0
fi
for index in "${!sources[@]}"; do
    destination="${destinations[index]}"
    [[ -L "$destination" && "$(readlink "$destination")" == "$repo/${sources[index]}" ]] && continue
    mkdir -p -- "${destination%/*}"
    ln -sh -- "$repo/${sources[index]}" "$destination"
done
