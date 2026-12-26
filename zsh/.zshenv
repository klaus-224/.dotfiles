export DOTFILES_HOME="${DOTFILES_HOME:-$HOME/.dotfiles}"
export EDITOR="nvim"
export VISUAL="nvim"
export CODE_DIR="$HOME/code"
export TODO_FILE="$CODE_DIR/todo.md"
export ZSH_CONFIG="$DOTFILES_HOME/zsh/"
export NVIM_CONFIG="$DOTFILES_HOME/nvim/"
export GHOSTTY_CONFIG="$DOTFILES_HOME/ghostty/"
export RAINFROG_CONFIG="$DOTFILES_HOME/rainfrog"
export STARSHIP_CONFIG="$DOTFILES_HOME/starship/starship.toml"
export GH_DASH_CONFIG="$DOTFILES_HOME/git/gh-dash/config.yml"
export GLOBAL_GITIGNORE="$HOME/.gitignore.global"
export RIPGREP_CONFIG_PATH="$DOTFILES_HOME/ripgrep/.ripgreprc"
# read only git processes do not create a lock on the repo
export GIT_OPTIONAL_LOCKS=0

# Non-interactive shells also need native Homebrew and mise tools.
typeset -U path PATH
if [[ -x /opt/homebrew/bin/brew ]]; then
  path=(/opt/homebrew/opt/curl/bin /opt/homebrew/bin /opt/homebrew/sbin "${path[@]}")
fi
if [[ -r /opt/homebrew/etc/ca-certificates/cert.pem ]]; then
  export SSL_CERT_FILE="${SSL_CERT_FILE:-/opt/homebrew/etc/ca-certificates/cert.pem}"
  export CURL_CA_BUNDLE="${CURL_CA_BUNDLE:-$SSL_CERT_FILE}"
fi
path=("$HOME/.local/bin" "${MISE_DATA_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/mise}/shims" "${path[@]}")
# Preserve existing Cargo and Rustup data. Homebrew supplies the default Cargo;
# mise can select a different Rust toolchain inside individual projects.
export CARGO_HOME="${CARGO_HOME:-$HOME/.local/share/cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.local/share/rustup}"
path+=("$CARGO_HOME/bin")
export PATH
