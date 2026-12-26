[[ -n "${ZSH_VERSION:-}" && -o interactive ]] || return 0
emulate -LR zsh
if (( $+commands[mise] )); then
	eval "$(mise activate zsh)"
fi

if (( $+commands[starship] )); then
	eval "$(starship init zsh)"
fi

[[ -r "$DOTFILES_HOME/zsh/.zshrc.d/vim-mode.zsh" ]] && source "$DOTFILES_HOME/zsh/.zshrc.d/vim-mode.zsh"

for file in "$DOTFILES_HOME"/zsh/.zshrc.d/*.zsh(N); do
	[[ "$file:t" == (vim-mode|keybinds).zsh ]] && continue
	[[ -f "$file" ]] || continue
	source "$file"
done

[[ -d /opt/homebrew/share/zsh/site-functions ]] && fpath=(/opt/homebrew/share/zsh/site-functions $fpath)
[[ -d /opt/homebrew/share/zsh-completions ]] && fpath=(/opt/homebrew/share/zsh-completions $fpath)
[[ -d "$HOME/.zsh/completions" ]] && fpath=("$HOME/.zsh/completions" $fpath)

mkdir -p "$HOME/.cache/zsh"
autoload -Uz compinit
compinit -d "$HOME/.cache/zsh/zcompdump-$ZSH_VERSION"

setopt AUTO_PUSHD
setopt PUSHD_IGNORE_DUPS
setopt PUSHD_SILENT

if [[ -r /opt/homebrew/share/zsh-autosuggestions/zsh-autosuggestions.zsh ]]; then
	source /opt/homebrew/share/zsh-autosuggestions/zsh-autosuggestions.zsh
fi
if [[ -r /opt/homebrew/share/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh ]]; then
	source /opt/homebrew/share/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh
fi
