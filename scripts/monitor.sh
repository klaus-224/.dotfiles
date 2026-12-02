#!/usr/bin/env bash
set -euo pipefail

session="monitor"

# Create the monitor session with an optional agent pane.
if ! tmux has-session -t "=$session" 2>/dev/null; then
    tmux new-session -d \
        -s "$session" \
        -c "$HOME" \
        -n btm 'btm'

    if command -v abtop >/dev/null; then
        tmux split-window -h -t "$session:btm" 'abtop'
    fi
fi

if [[ -n "${TMUX:-}" ]]; then
    tmux switch-client -t "=$session"
else
    tmux attach-session -t "=$session"
fi
