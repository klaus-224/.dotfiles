#!/bin/bash
set -euo pipefail

brew=/opt/homebrew/bin/brew
if [[ ! -x "$brew" ]]; then
    echo 'Homebrew is required. Run scripts/bootstrap.sh first.' >&2
    exit 1
fi

casks=(bitwarden chatgpt discord docker-desktop libreoffice mullvad-vpn opera raycast spotify steam stremio)
apps=(Bitwarden ChatGPT Discord Docker LibreOffice 'Mullvad VPN' Opera Raycast Spotify Steam Stremio)
for index in "${!apps[@]}"; do
    label="${apps[index]}"
    [[ "$label" != Docker ]] || label='Docker Desktop'
    printf '%2d. %s\n' "$((index + 1))" "$label"
done
printf 'Enter app numbers separated by spaces, or press Enter to skip: '
read -r -a choices || exit 0
[[ ${choices[0]:-} ]] || exit 0

selected=' '
for choice in "${choices[@]}"; do
    case "$choice" in
        [1-9]|10|11) ;;
        *) printf 'Invalid app number: %s\n' "$choice" >&2; exit 2 ;;
    esac
    selected+="$choice "
done

failed=()
for index in "${!casks[@]}"; do
    [[ "$selected" == *" $((index + 1)) "* ]] || continue
    cask="${casks[index]}"
    app="${apps[index]}"
    if "$brew" list --cask "$cask" >/dev/null 2>&1 ||
        [[ -d "/Applications/$app.app" || -d "$HOME/Applications/$app.app" ]]; then
        printf 'Already installed: %s\n' "$app"
    elif ! "$brew" install --cask "$cask"; then
        failed+=("$app")
    fi
done
if [[ ${failed[0]:-} ]]; then
    printf 'Install failed: %s\n' "${failed[@]}" >&2
    exit 1
fi
