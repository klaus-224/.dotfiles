# Dotfiles layout for adutant

To share Adjutant cleanly across your personal and work laptops without leaking work paths, session IDs, or SQLite history into your personal dotfiles repository, separate your configuration into tracked declarative templates (in your dotfiles) and untracked machine-local state (following XDG Base Directories on macOS).

1. Recommended Directory Layout

Keep portable agent roles, TUI keybindings, and prompt templates in ~/.config/adjutant/ (managed by your dotfiles), while keeping machine-specific runtime bindings and SQLite databases out of Git.

```text
~/dotfiles/
└── adjutant/
    └── .config/
        └── adjutant/
            ├── config.toml          # Shared TUI, keybindings, & global defaults (TRACKED)
            ├── roles.toml           # Desk, Owner, & Specialist role definitions (TRACKED)
            ├── templates/
            │   └── marker-block.md  # Instruction block injected into AGENTS.md / CLAUDE.md (TRACKED)
            └── local.toml.example   # Template showing machine-specific overrides (TRACKED)

# Machine-local files (NOT in dotfiles / gitignored):
~/.config/adjutant/local.toml        # Work vs. personal runtime & workspace bindings
~/.local/share/adjutant/
├── adjutant.sqlite                  # 5-stage request trail, approvals, & session state
└── logs/                            # Local daemon & hook logs
Use code with caution.
```

2. Splitting Shared vs. Machine-Local Config (TOML)

Using a base config.toml that deep-merges an optional local.toml lets you define abstract roles (builder, reviewer, desk) once in your dotfiles, then map those roles to whichever CLI runtimes are authenticated on each laptop.

Tracked in Dotfiles (~/.config/adjutant/config.toml):
```toml
toml
[daemon]
bind = "127.0.0.1"
port = 7420

[tui]
theme = "catppuccin-mocha"
vim_navigation = true

[roles.desk]
description = "Triages requests, routes to owners/specialists, and aggregates results"

[roles.builder]
description = "Implements features and writes tests in the target repo"

[roles.reviewer]
description = "Performs read-only diff reviews and checks edge cases"
```

Untracked Machine Override (~/.config/adjutant/local.toml):
- On your Work Laptop (maps desk and builder to your work Claude Code login, and reviewer to your work Codex login):toml
```toml
[role_bindings]
desk = { runtime = "claude", profile = "default" }
builder = { runtime = "claude", profile = "default" }
reviewer = { runtime = "codex", profile = "default" }

[[workspaces]]
name = "core-api"
path = "/Users/you/work/core-api"
owner_role = "builder"
Use code with caution.
• On your Personal Laptop (maps roles to your personal Codex subscription and OpenCode setup):toml
[role_bindings]
desk = { runtime = "codex", profile = "default" }
builder = { runtime = "codex", profile = "default" }
reviewer = { runtime = "opencode", model = "openai/gpt-5-codex" }

[[workspaces]]
name = "adjutant"
path = "/Users/you/dev/adjutant"
owner_role = "builder"
Use code with caution.

```

3. Safe Integration with Your Existing OpenCode Config

Since you already keep an OpenCode config in your dotfiles:
• Keep opencode.json in your dotfiles for your personal laptop, and simply let local.toml on your personal laptop point its opencode runtime adapter at your existing opencode binary.
• Symlink with stow or a script: Symlink ~/.config/adjutant/config.toml, roles.toml, and templates/ from your dotfiles repo, and have Adjutant automatically create an empty ~/.config/adjutant/local.toml on first run if one does not exist.
Would you like the Rust serde + config / toml struct layout for loading and merging config.toml with local.toml in Adjutant, or should we look at how Adjutant's runtime adapter trait should abstract claude, codex, and opencode?

# How Adjutants runtime adapters should support opencode, claude, and codex

Designing Adjutant's runtime adapters in Rust works best when you separate session transport (how Adjutant sends input and reads state from a terminal pane or PTY) from runtime quirks (how claude, codex, and opencode expect instructions, hooks, and approval responses).

1. Core Trait Design (AgentRuntime)

Because all three tools run as interactive terminal CLIs on your personal and work machines, a single async trait can standardize how Adjutant's daemon interacts with them:
```rust
#[async_trait]
pub trait AgentRuntime: Send + Sync {
    /// Identifier ("claude", "codex", "opencode")
    fn kind(&self) -> RuntimeKind;

    /// Injects or updates Adjutant's marked instruction block in AGENTS.md / CLAUDE.md
    async fn sync_instructions(&self, workspace: &Path, block: &str) -> Result<()>;

    /// Configures lifecycle hooks so the CLI reports turn-end and approval prompts to 127.0.0.1
    async fn install_hooks(&self, daemon_url: &str) -> Result<()>;

    /// Delivers a routed prompt or task to an active session
    async fn send_prompt(&self, session: &SessionHandle, prompt: &str) -> Result<()>;

    /// Sends an approval or denial decision back to a blocked session
    async fn resolve_approval(&self, session: &SessionHandle, approved: bool) -> Result<()>;
}

```

2. How Each CLI Maps to an Adapter

Each runtime has slightly different conventions for instructions, lifecycle hooks, and prompt delivery:

Adapter	Instruction File Target	Hook / Event Mechanism	Input & Approval Delivery
Claude Code (claude)	Marked block in CLAUDE.md	Native hooks in ~/.claude/settings.json (Stop, Notification, PreToolUse) curling Adjutant's local HTTP/Unix socket	tmux send-keys (or PTY write) for prompts; hook HTTP response or keystroke (y/n) for approvals
Codex (codex)	Marked block in AGENTS.md	Native hooks in ~/.codex/hooks.json (or notify command) posting turn completion & approval events to 127.0.0.1	tmux send-keys / PTY write (or codex exec / MCP for one-off specialist runs)
OpenCode (opencode)	Marked block in AGENTS.md (falls back to CLAUDE.md)	Lightweight TypeScript/JS plugin in ~/.config/opencode/plugins/ listening to session.idle and permission.asked	tmux send-keys / PTY write, or OpenCode's local HTTP server API (opencode serve)


3. Decoupling Transport (TmuxBackend vs. PtyBackend)

Keep the terminal I/O out of the individual runtime adapters by giving SessionHandle a transport abstraction:
• TmuxTransport (Best for your setup): Targets an existing tmux pane ID (e.g., %14). Adjutant uses tmux send-keys -t %14 -l "<prompt>" followed by Enter to dispatch work, and tmux capture-pane as a fallback if a hook hasn't fired yet. You can switch to that tmux window anytime to watch or take over manually.
• ManagedPtyTransport (Fallback for headless/background agents): Spawns the CLI inside portable-pty inside Adjutant's daemon for background specialists you don't need open in a tmux pane.

4. Keeping the 5-Stage Trail Reliable

To make sure requests never silently vanish if a tmux pane is closed or busy:
1. Before send_prompt: Check that the target tmux pane exists and its foreground process matches claude, codex, or opencode. If it is down, mark the request queued / session_down in SQLite so Adjutant automatically retries once you reopen it.
2. Callback Correlation: Include a short request ID tag in the routed prompt (or environment variable when spawned) so when the CLI's Stop / session.idle hook fires back to 127.0.0.1, Adjutant matches the output to the exact stage in adjutant.sqlite.
Would you like to look at the hook payload/endpoint protocol between claude / codex / opencode and Adjutant's local 127.0.0.1 server, or the TmuxTransport implementation in Rust?
