# gws: pick a git worktree with fzf and cd into it.
# The `gws` binary (scripts/src/bin/gws.rs) prints the path; a child process
# cannot change this shell's directory, so this function does the cd.
unalias gws 2>/dev/null
gws() {
  local out
  out="$(command gws "$@")" || return
  if [[ -d $out ]]; then
    cd "$out"
  else
    # --help and similar output is not a path.
    print -r -- "$out"
  fi
}
