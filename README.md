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
  them. Install agent tooling separately if needed.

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

For a brief list of scripts and CLI helpers, see the [scripts README](scripts/README.md).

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

## Agent tools

Global mise installs the Codex and OpenCode CLIs. Run `mise install codex opencode`
after linking the mise configuration. Both tools get their settings from
[agent-configs](https://github.com/klaus-224/agent-configs). Run `uv run setup.py`
from that checkout to apply them.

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

## References

- [mintlify-wiki](https://mintlify.wiki/explore)
- [awesome-modern-cli](https://github.com/thegdsks/awesome-modern-cli)
- [getdesign.md](https://getdesign.md/)
- [stitch](https://stitch.withgoogle.com/)
- [awesome-opencode](https://github.com/awesome-opencode/awesome-opencode)
- [useful-scripts-adamchainz](https://github.com/adamchainz/scripts)
- [GitHub cheat sheet](https://github.com/tiimgreen/github-cheat-sheet)
