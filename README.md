# macOS Dotfiles

Personal development setup for an Apple Silicon Mac. Bootstrap installs the
development tools and the AeroSpace, Ghostty, and SketchyBar desktop setup.

## Bootstrap after a reset

1. Install Apple's Command Line Tools and wait for the installer to finish.

   ```sh
   xcode-select --install
   ```

2. Clone over HTTPS and run bootstrap from your macOS user account.

   ```sh
   git clone https://github.com/klaus-224/.dotfiles.git ~/.dotfiles
   /bin/bash ~/.dotfiles/scripts/bootstrap.sh
   ```

   Check out the prepared bootstrap revision before running it if it lives on a
   different branch. Homebrew may ask for your password. Keep the checkout at
   `~/.dotfiles` because config links, Git hooks, and shell shortcuts refer to it.

3. Open Ghostty and AeroSpace. Grant AeroSpace Accessibility access when
   prompted. See the [SketchyBar guide](sketchybar/README.md) for its permission
   prompts.

You can rerun bootstrap after resolving a reported failure. Homebrew installs
the required packages from the [Brewfile](Brewfile), and mise installs runtimes,
language tooling, and CLI tools from [mise/config.toml](mise/config.toml). Run
`mise install` after changing that manifest. Run the optional app picker separately.

```sh
/bin/bash ~/.dotfiles/scripts/install-macos-apps.sh
```

Install Xcode separately through Apple if you need the full IDE. Govee Lite is
also a separate installation. Sign into the apps you choose to install.
Restore your Git identity and signing configuration in
`~/.dotfiles/git/.gitconfig.local`, which the tracked Git config includes.

## Migrate an existing Nix Mac

You can keep your current macOS installation, apps, account, and personal
files. Back up your Mac, including the existing Nix configuration, and
preserve local dotfiles changes before updating the checkout at
`~/.dotfiles` to the revision containing this script.

Open a standalone terminal outside tmux. On an existing Mac the migration
runs in two phases, so a failed replacement install leaves nix-darwin and Nix
available. Keep both phases on the same updated dotfiles revision.

```sh
# Read-only preview (also works from a separate checkout)
/bin/bash ~/.dotfiles/scripts/migrate-nix-to-mise.sh --check

# Prepare the replacement environment, keeping Nix installed
/bin/bash ~/.dotfiles/scripts/migrate-nix-to-mise.sh
```

The script supports the personal Apple Silicon Mac's nix-darwin, Home Manager,
nix-homebrew and Determinate Nix Installer setup. Preparation:

1. Checks config destinations, the existing Homebrew prefix, and uninstaller
   availability before requesting confirmation.
2. Replaces known Home Manager symlinks with direct dotfile links and records
   their original targets in a private `~/.dotfiles-nix-links.*` directory.
   GitHub CLI credentials and other unrelated files are preserved.
3. Backs up the Nix-backed Homebrew launcher and library links, old mise
   shims, and the obsolete nixd installation in a private
   `~/.dotfiles-nix-tooling.*` directory. The official Homebrew installer
   adopts the existing prefix without uninstalling its packages and casks.
4. Installs the replacement tools and required apps, rebuilds helpers,
   regenerates mise shims, and checks executable and library paths and
   versions while Nix is still available.

If preparation fails, resolve the error and rerun it. Keep the backup
directories and avoid rebooting or running `darwin-rebuild switch` between
the phases. The old Nix configuration can otherwise reapply its package
cleanup policy.
Use the new mise executable explicitly to test tools during the transition.

```sh
/opt/homebrew/bin/mise exec -- tmux -V
/opt/homebrew/bin/mise exec -- nvim --version
/opt/homebrew/bin/mise exec -- gh --version
```

Once preparation completes, test your usual tools, confirm your off-machine
backup, and close Nix-dependent terminal sessions. Then run the removal phase
from a standalone terminal.

```sh
/bin/bash ~/.dotfiles/scripts/migrate-nix-to-mise.sh --remove-nix
```

Removal requires a completed preparation for the current bootstrap revision
and rechecks the native tools before running the installed nix-darwin
uninstaller. It verifies the tools again before running the Determinate Nix
uninstaller, then checks the new shell, applies tracked macOS preferences,
and starts SketchyBar. Both uninstallers may ask for confirmation and
administrator access. If either fails, inspect its output and rerun the
removal phase. Keep a separate backup if you need to restore Nix itself,
as saved symlinks become dangling once the Nix store is removed.

Restart the Mac when migration completes, open Ghostty, and check
`mise doctor` and your usual development tools. Review app permissions and
relaunch existing applications if needed. Optional apps can still be installed
with the separate picker.

See the [nix-darwin uninstaller](https://nix-darwin.github.io/nix-darwin/#uninstalling)
and [Determinate Nix uninstaller](https://docs.determinate.systems/guides/migrating-from-upstream-nix/)
for the underlying removal procedures.

## Config links and macOS settings

Use the standalone scripts to preview or apply changes. The config check
reports conflicts before creating links. Move any conflicting files or old
symlinks to a backup location before retrying. The settings check exits with
status 1 when a preference differs.

```sh
~/.dotfiles/scripts/link-configs.sh --check
~/.dotfiles/scripts/macos-settings.sh --check
cd ~/.dotfiles
mise run link-configs
mise run macos-settings
mise tasks
```

Run `python3 tests/macos-bootstrap.test.py` from the checkout to exercise the
setup scripts with mocked system commands and a temporary home.

Edit `scripts/macos-settings.sh` to change the tracked values. It manages Dock
auto-hide, Spaces ordering, recent Dock apps, Finder file extensions, dark
appearance, keyboard repeat, natural scrolling, and built-in trackpad
tap-to-click. Dock and Finder reload when their preferences change. Log out
and back in if appearance, keyboard, or trackpad changes have yet to take
effect.

To enable Touch ID for `sudo`, enroll a fingerprint in System Settings. On a
fresh installation, use `/etc/pam.d/sudo_local.template` as the starting point
for `/etc/pam.d/sudo_local` and uncomment its `pam_tid.so` line with
`sudoedit /etc/pam.d/sudo_local`. If there is already a local PAM configuration,
inspect it and preserve its other entries.

## Before erasing the Mac

- Verify from another device or a separate backup that you can retrieve the
  exact bootstrap revision. Back up uncommitted changes, local-only branches,
  and worktrees separately. A remote clone contains only published Git history.
- Make a backup and spot-check that important files open from it. Include
  machine-local settings, app data, Docker volumes you need, SSH and signing
  keys, and any OpenCode state you intend to restore. Keep credentials and
  runtime files in an appropriate private backup.
- Verify access to your Apple Account, password manager, GitHub, recovery codes,
  and a second factor before erasing. Follow [Apple's reset guide](https://support.apple.com/en-ie/102664)
  when the backup is ready.
- After setup, sign in again and grant app permissions as needed. Import your
  chosen [Raycast export](raycast/) and [Keychron layout](keychron/) if you use
  them. Install agent tooling separately if needed. Use the in-place migration above if you decide to keep the current Mac installation.

## Upgrade mise tools

The global manifest is `mise/config.toml`. The repo-root `mise.toml`
contains tasks and inherits the global tools. Homebrew provides Cargo and
its compiler for global CLI installs and the dotfiles Rust helpers. There is
no global mise Rust pin or standalone cargo-binstall dependency. Mise can
download published Cargo CLI binaries itself when available.

For a project that needs a specific Rust compiler or rust-analyzer, configure
Rust in that project's mise manifest (for example, `mise use rust@stable`).
The shell and mise retain the existing Cargo and Rustup data directories.

Run these commands from your home directory to use the global manifest.

```sh
mise outdated
mise upgrade --dry-run
mise upgrade
mise reshim
mise doctor
```

The manifest's minimum release age skips releases younger than 24 hours.
Run `mise reshim` after adding executables outside mise with Cargo or npm.
Update mise itself with `brew upgrade mise` and the system Cargo with
`brew upgrade rust`. If rust-analyzer reports
`infinite recursion detected`, check the active Rust configuration with
`mise ls --current rust` and ensure its toolchain has the rust-analyzer component.

## Helper scripts

- Helpers such as `gbd`, `gwd`, `gmm`, `awv`, and `pjs` are Rust binaries in `scripts/src/bin/`;
  shared process helpers live in `scripts/src/lib.rs`.
- `gws [query]` picks a worktree of the current repo with fzf and changes to it.
  The binary prints the path, and the shell function in
  `zsh/.zshrc.d/gws.zsh` changes the working directory.
- The agent tools `cwt` and `claude-tmux` live in a separate tools repo. They are
  installed into `~/.local/bin`, so tmux and the shell find them on `PATH`.
- Add a helper by creating `scripts/src/bin/<name>.rs`. Parse arguments with
  clap's `#[derive(Parser)]` so `--help` and errors stay consistent; `ctx` is the
  exception because it forwards every argument to `ctx7`.
- `mise run install-scripts` compiles them into `~/.local/bin`. Rerun it after
  changing a helper. `mise run check-scripts` runs rustfmt, Clippy, and the tests.

## Merging main into a branch

```sh
gmm             # fetch origin/main, preview with merge-tree, merge if clean
gmm --resolve   # on conflicts: start the merge and open `git mergetool`
gmm develop     # merge origin/develop instead
```

- Refuses on a detached HEAD or with uncommitted tracked changes.
- The preview uses `git merge-tree --write-tree`, which merges in memory; a
  conflicting preview lists the files and exits 1 without touching the worktree.
- The real merge is a plain `git merge`; `prepare-commit-msg` rewrites its
  subject to `merge: merge remote-tracking branch 'origin/main' into <branch>`.
- After `--resolve`, finish with `git merge --continue` or `git merge --abort`.

## Claude worktree workflow

Create a task worktree, optionally dispatch Claude into it, then open it in tmux:

```sh
cwt current feat/auth-refresh                     # from this checkout's HEAD
cwt main fix/login-timeout "Fix login timeouts"   # from fetched origin/main, plus `claude --bg`
```

- Worktrees live beside the main checkout: `~/code/app` → `~/code/app-worktrees/<branch>`.
- `current` starts from committed HEAD; uncommitted changes stay behind.
- An ignored `.env.local` is copied once as an independent snapshot; later edits
  do not sync. Install dependencies and adjust ports in the worktree yourself.
- `ctrl-a + o` (Ghostty `cmd+shift+o`) runs `claude-tmux` in a popup. It lists
  `claude agents --json --all` background sessions, including finished ones, and
  opens a new window in the calling session: `nvim .` left, a shell top right,
  and `claude attach <id>` bottom right. It works over Agent View, but picks from
  its own list rather than Agent View's highlighted row. If attach fails, for
  example because the session is open elsewhere, the error stays above a shell.

Review from the task worktree against its integration base: the parent branch
for `current` tasks (use it as the PR base for stacked work), usually `main` for
`main` tasks. Ask Claude to review the diff (`/code-review` where installed).

```sh
git diff main...HEAD
git status --short
git diff && git diff --cached
git diff --check && git diff --cached --check
```

Merge from the destination checkout without switching it to the task branch:
`git merge feat/auth-refresh`. Merging brings commits, not uncommitted files; a
branch checked out in one worktree cannot be checked out in another, and a
worktree lock only guards removal, not merges.

Clean up once the work is committed and integrated:

1. `claude stop <id>` for the session. `claude rm <id>` deletes it and may also
   remove its worktree, so run it only after the work is integrated.
2. Close tmux panes and dev processes still using the worktree.
3. Run `gwd` (worktrees) or `gbd` (branches) and pick what to delete.

```sh
gwd                # pick worktrees with fzf (TAB to multi-select); branches stay
gwd --branch       # also delete each picked worktree's branch
gwd -b --remote    # ...and the branch on origin
gbd                # pick local branches, with or without a worktree, and delete them
gbd --remote       # also delete the picked branches on origin
```

- Each row is tagged `merged`, `gone` (upstream deleted), `wt`, `dirty`,
  `locked`, and its pull request from `gh`: `pr#12:open`, `pr#12:merged`,
  `pr#12:closed`, or `no-pr`. The preview shows recent commits and the
  worktree's status.
- The default branch, the main worktree's branch, and the worktree you are in
  are hidden.
- A worktree is removed before its branch.
- It asks before discarding a dirty worktree, before removing a branch with no
  pull request or an open one, and before deleting a branch not merged into the
  default branch. Any "no" keeps that entry. It asks once more before running.
- A merged pull request whose head matches the local branch counts as merged,
  so squash-merged branches do not trigger the unmerged question.
- Without `gh`, or outside GitHub, the pull request checks are skipped.
- Locked worktrees are skipped; `git worktree unlock <path>` only for a stale
  lock nothing needs.

Worktrees created by `claude --worktree` belong to Claude; `claude rm <id>` removes
them when it is safe. `cwt` worktrees are yours to remove.

## Window Management

- AeroSpace manages tiled windows and workspaces.
- SketchyBar draws the island bar: workspaces, media, apps (messaging and
  containers), agents and system status.

Workspace assignments:

- `1`: Ghostty
- `2`: browsing
- `3`: communication
- `4`: Spotify
- `5`: Chrome

- Move focus: `option-h/j/k/l`.
- Move the focused window: `option-shift-h/j/k/l`.
- Switch workspaces: `option-1` through `option-5`.
- Move a window to a workspace: add `shift` to its workspace shortcut.
- Focus the next monitor: `option-tab`.

- `scripts/aerospace-home.sh` switches to an app's home workspace and opens or
  focuses the app.
- Repair a misplaced window with:

```sh
~/.dotfiles/scripts/aerospace-home.sh --repair 1 com.mitchellh.ghostty
```

- `scripts/link-configs.sh` links the `aerospace/` and `sketchybar/` configs into
  `~/.config`.
- See the [SketchyBar guide](sketchybar/README.md) for its layout, theme and
  data sources.
- After a change, reload AeroSpace or restart the services:

```sh
aerospace reload-config
brew services restart sketchybar
```

## SSH Keys

1. Generate a key and add it to the SSH agent:

   ```sh
   ssh-keygen -t ed25519 -C "your_email@example.com"
   eval "$(ssh-agent -s)"
   ssh-add ~/.ssh/id_ed25519
   cat ~/.ssh/id_ed25519.pub
   ```

2. Add the key at [GitHub SSH settings](https://github.com/settings/ssh/new).
3. Test the connection:

   ```sh
   ssh -T git@github.com
   ```

## Tmux Commands

- `ctrl-a + r`: reload tmux
- `ctrl-a + o`: open a Claude background session in a new window (`claude-tmux`)

## Optional agent setup

The [OpenCode configuration and profile installer](opencode/README.md) are
available for separate setup and eventual extraction. Install your agent tools
before using the matching tmux shortcuts.

## TODO
- [ ] [solid-craft](https://github.com/tangency-labs/solidcraft)
- [ ] remove binaries from dotfiles
- [ ] build a better opencode harness
    - memory
    - cloud env
    - secretes management
- [ ] configure plannotator [plannotator config](https://docs.plannotator.ai/open-source/reference/configuration)
- [ ] configure btm
- [ ] tools to look at
    - [age](https://github.com/FiloSottile/age): file encryption/decryption
    - [e1s](https://github.com/keidarcy/e1s): TUI to manage ECS
    - [book of secret knowledge](https://github.com/trimstray/the-book-of-secret-knowledge)
    - [zshkit](https://github.com/bkerley/zshkit): example zsh config
    - croc
    - ttyd
    - zsh suffix alias
    - hammerspoon
    - [evermeer/CodingAgentOrchestration: Quick start for using an AI Coding Agent - OpenCode Setup Guide / Orchestration](https://github.com/evermeer/CodingAgentOrchestration)
    - [arnavpisces/opencode-sidebar: A sidebar for opencode. Multiple sessions in the terminal powered by tmux](https://github.com/arnavpisces/opencode-sidebar)
    - [saqibameen/agent-dotfiles: Write AI coding rules once, sync to every agent. Claude, CommandCode, Cursor, Copilot, Codex. https://x.com/saqibameen](https://github.com/saqibameen/agent-dotfiles)
    - [numman-ali/openskills: Universal skills loader for AI coding agents - npm i -g openskills](https://github.com/numman-ali/openskills)
    - [tickernelz/opencode-mem: OpenCode plugin that gives coding agents persistent memory using local vector database](https://github.com/tickernelz/opencode-mem)
    - [AnganSamadder/opentmux](https://github.com/AnganSamadder/opentmux)
    - [Mark1708/opencode-agents-sidebar: Universal OpenCode TUI sidebar for browsing provider agents and subagents](https://github.com/Mark1708/opencode-agents-sidebar)
    - [Randroids-Dojo/ManageSkills](https://github.com/Randroids-Dojo/ManageSkills)
    - [Opencode-DCP/opencode-dynamic-context-pruning: Dynamic context pruning plugin for OpenCode - intelligently manages conversation context to optimize token usage](https://github.com/Opencode-DCP/opencode-dynamic-context-pruning)
    - [mksglu/context-mode: Context window optimization for AI coding agents. Sandboxes tool output (98% reduction), persists session memory, and enforces routing across 17 platforms via MCP + hooks.](https://github.com/mksglu/context-mode)
    - [darrenhinde/OpenAgentsControl: AI agent framework for plan-first development workflows with approval-based execution. Multi-language support (TypeScript, Python, Go, Rust) with automatic testing, code review, and validation built for OpenCode](https://github.com/darrenhinde/OpenAgentsControl)
    - [nektos/act: Run your GitHub Actions locally 🚀](https://github.com/nektos/act)
    - [whyisdifficult/jiratui: A Textual User Interface for interacting with Atlassian Jira from your shell](https://github.com/whyisdifficult/jiratui)
    - [modem-dev/hunk: Review-first terminal diff viewer for agentic coders](https://github.com/modem-dev/hunk)

## CLI Tool Reference

- [book of secret knowledge](https://github.com/trimstray/the-book-of-secret-knowledge)
- [gh-dash](https://www.gh-dash.dev/getting-started): TUI dashboard for GitHub PRs and issues
- [age](https://github.com/FiloSottile/age): file encryption/decryption
- [e1s](https://github.com/keidarcy/e1s): TUI to manage ECS
- [jsongrep](https://github.com/micahkepe/jsongrep): search JSON, YAML, and TOML
- [dasel](https://github.com/tomwright/dasel): query and modify JSON, YAML, TOML, and XML
- [m-cli](https://github.com/rgcr/m-cli): macOS commands
- [RustScan](https://github.com/bee-san/RustScan): port scanner
- [zshkit](https://github.com/bkerley/zshkit): example zsh config
- [diss](https://github.com/yazgoo/diss): dissociates a program from the current terminal
- [xleak](https://github.com/bgreenwell/xleak): XLSX viewer
- [csvlens](https://github.com/YS-L/csvlens): CSV viewer


## References

- [mintlify-wiki](https://mintlify.wiki/explore)
- [awesome-modern-cli](https://github.com/thegdsks/awesome-modern-cli)
- [getdesign.md](https://getdesign.md/)
- [stitch](https://stitch.withgoogle.com/)
- [awesome-opencode](https://github.com/awesome-opencode/awesome-opencode)
- [useful-scripts-adamchainz](https://github.com/adamchainz/scripts)
- [GitHub cheat sheet](https://github.com/tiimgreen/github-cheat-sheet)
