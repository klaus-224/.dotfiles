#!/bin/bash
set -euo pipefail

case "${1:-}" in
    '') check=false ;;
    --check) check=true ;;
    *) echo "Usage: ${0##*/} [--check]" >&2; exit 2 ;;
esac
[[ $# -le 1 ]] || { echo "Usage: ${0##*/} [--check]" >&2; exit 2; }
if [[ "$(uname -s)" != Darwin || "$EUID" == 0 ]]; then
    echo 'Run this script as your macOS user.' >&2
    exit 1
fi

drift=false
failed=false
reload_dock=false
reload_finder=false

set_preference() {
    local domain="$1" key="$2" type="$3" desired="$4" current current_type expected_type
    case "$type" in
        bool) expected_type=boolean ;;
        int) expected_type=integer ;;
        float) expected_type=float ;;
        string) expected_type=string ;;
    esac
    current="$(/usr/bin/defaults read "$domain" "$key" 2>/dev/null)" || current='(unset)'
    current_type="$(/usr/bin/defaults read-type "$domain" "$key" 2>/dev/null)" || current_type=''
    if [[ "$type" == bool ]]; then
        case "$current" in
            1) current=true ;;
            0) current=false ;;
        esac
    fi
    printf '%s %s: %s -> %s' "$domain" "$key" "$current" "$desired"
    if [[ -n "$current_type" && "$current_type" != "Type is $expected_type" ]]; then
        printf ' (%s, expected %s)' "${current_type#Type is }" "$expected_type"
    fi
    printf '\n'
    if [[ "$current" == "$desired" && "$current_type" == "Type is $expected_type" ]]; then
        return 0
    fi
    drift=true
    if "$check"; then
        return 0
    fi
    if ! /usr/bin/defaults write "$domain" "$key" "-$type" "$desired"; then
        failed=true
        return 0
    fi
    case "$domain" in
        com.apple.dock) reload_dock=true ;;
        com.apple.finder) reload_finder=true ;;
    esac
}

set_preference com.apple.dock autohide bool true
set_preference com.apple.dock mru-spaces bool false
set_preference com.apple.dock show-recents bool false
set_preference com.apple.finder AppleShowAllExtensions bool true
set_preference NSGlobalDomain AppleInterfaceStyle string Dark
set_preference NSGlobalDomain KeyRepeat float 2
set_preference NSGlobalDomain InitialKeyRepeat float 15
set_preference NSGlobalDomain com.apple.swipescrolldirection bool false
set_preference com.apple.AppleMultitouchTrackpad Clicking int 0

if "$check" && "$drift"; then
    exit 1
fi
if "$reload_dock"; then
    /usr/bin/killall Dock 2>/dev/null || true
fi
if "$reload_finder"; then
    /usr/bin/killall Finder 2>/dev/null || true
fi
if "$failed"; then
    exit 1
fi
