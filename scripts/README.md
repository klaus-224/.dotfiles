# Scripts

## Shell scripts

| Script | Purpose |
| --- | --- |
| [aerospace-home.sh](aerospace-home.sh) | Focus an app on its assigned workspace or move a misplaced window there. |
| [bootstrap.sh](bootstrap.sh) | Install tools and configure a fresh Apple Silicon Mac. |
| [install-macos-apps.sh](install-macos-apps.sh) | Choose optional macOS apps to install with Homebrew. |
| [install-sketchybar-helper.sh](install-sketchybar-helper.sh) | Build, sign, and install the SketchyBar helper app. |
| [link-configs.sh](link-configs.sh) | Check or create symlinks from the home directory to this checkout. |
| [macos-settings.sh](macos-settings.sh) | Check or apply the tracked macOS preferences. |
| [monitor.sh](monitor.sh) | Open the tmux monitoring session with `btm`. |
| [tmux-floating-notes.sh](tmux-floating-notes.sh) | Edit the notes file in a tmux popup. |
| [tmux-floating-todo.sh](tmux-floating-todo.sh) | Edit the to-do file in a tmux popup. |
| [tmux-session-dispensary.sh](tmux-session-dispensary.sh) | Pick a directory and switch to its tmux session, creating one if needed. |

## Rust CLI tools

Run `mise run install-scripts` from the repository root to install these in `~/.local/bin`.

| Tool | Purpose |
| --- | --- |
| [awv](src/bin/awv.rs) | Browse AWS resources interactively. |
| [ctx](src/bin/ctx.rs) | Forward arguments to the installed Context7 CLI (`ctx7`). |
| [envv](src/bin/envv.rs) | Browse environment variables with fzf. |
| [gbd](src/bin/gbd.rs) | Select Git branches to delete along with their worktrees. |
| [gfd](src/bin/gfd.rs) | Pick a commit for a file and view its diff in Neovim. |
| [gmm](src/bin/gmm.rs) | Fetch and preview a base branch, then merge it into the current branch. |
| [gwd](src/bin/gwd.rs) | Remove selected Git worktrees and optionally their branches. |
| [gws](src/bin/gws.rs) | Pick a worktree for the shell to switch to. |
| [pathv](src/bin/pathv.rs) | Browse entries in `PATH` with fzf. |
| [pjs](src/bin/pjs.rs) | Pick and run a script from the nearest `package.json`. |
| [secrets](src/bin/secrets.rs) | Store secrets in macOS Keychain and pass them to a command. |
| [sqb](src/bin/sqb.rs) | Open a SQL scratch buffer in Neovim, optionally populated from stdin. |
