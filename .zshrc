# Path to your oh-my-zsh installation
export ZSH="$HOME/.oh-my-zsh"

# Theme
ZSH_THEME="robbyrussell"

# Plugins
plugins=(
    git
    zsh-autosuggestions
    zsh-syntax-highlighting
    fzf
    z
)

# Load Oh My Zsh
source $ZSH/oh-my-zsh.sh

# =============================================================================
# PATH Configuration
# =============================================================================

# Homebrew (Apple Silicon)
if [[ $(uname -m) == "arm64" ]]; then
    eval "$(/opt/homebrew/bin/brew shellenv)"
fi

# Add local bin to PATH
export PATH="$HOME/.local/bin:$PATH"
export PATH="$HOME/bin:$PATH"

# =============================================================================
# NVM (Node Version Manager)
# =============================================================================

export NVM_DIR="$HOME/.nvm"
if [ -s "$NVM_DIR/nvm.sh" ]; then
    \. "$NVM_DIR/nvm.sh"  # This loads nvm
fi
if [ -s "$NVM_DIR/bash_completion" ]; then
    \. "$NVM_DIR/bash_completion"  # This loads nvm bash_completion
fi

# =============================================================================
# Aliases
# =============================================================================

# Navigation
alias ..="cd .."
alias ...="cd ../.."
alias ....="cd ../../.."

# Modern CLI replacements
if command -v eza &> /dev/null; then
    alias ls="eza --icons"
    alias ll="eza -la --icons --git"
    alias la="eza -a --icons"
    alias lt="eza --tree --icons --level=2"
fi

if command -v bat &> /dev/null; then
    alias cat="bat --paging=never"
fi

if command -v fd &> /dev/null; then
    alias find="fd"
fi

# Git shortcuts
alias g="git"
alias gs="git status"
alias ga="git add"
alias gc="git commit"
alias gp="git push"
alias gl="git pull"
alias gd="git diff"
alias gco="git checkout"
alias gb="git branch"
alias glog="git log --oneline --graph --decorate"

# Misc
alias c="clear"
alias reload="source ~/.zshrc"
alias dotfiles='$(dirname $(readlink ~/.zshrc))/install.sh'

# =============================================================================
# Environment Variables
# =============================================================================

# Editor (use nvim if available, fallback to vim)
if command -v nvim &> /dev/null; then
    export EDITOR="nvim"
elif command -v vim &> /dev/null; then
    export EDITOR="vim"
else
    export EDITOR="vi"
fi
export VISUAL="$EDITOR"

# History settings
HISTSIZE=10000
SAVEHIST=10000
HISTFILE=~/.zsh_history
setopt HIST_IGNORE_DUPS
setopt HIST_IGNORE_SPACE
setopt SHARE_HISTORY

# =============================================================================
# Ghostty Shell Integration
# =============================================================================

# Ghostty shell integration for better terminal features
if [[ -n "$GHOSTTY_RESOURCES_DIR" ]]; then
    source "$GHOSTTY_RESOURCES_DIR/shell-integration/zsh/ghostty-integration"
fi

# =============================================================================
# Tool Integrations
# =============================================================================

# fzf integration
if command -v fzf &> /dev/null; then
    source <(fzf --zsh)
fi

# Starship prompt (optional - uncomment if you prefer it over oh-my-zsh theme)
# eval "$(starship init zsh)"

# =============================================================================
# Functions
# =============================================================================

# Create directory and cd into it
mkcd() {
    mkdir -p "$1" && cd "$1"
}

# Quick find in files
search() {
    rg --color=always --line-number --no-heading --smart-case "$@" | fzf --ansi
}

# Open project in editor
proj() {
    if [ -d ~/code ]; then
        cd ~/code
        if command -v zed &> /dev/null; then
            zed "$(ls -d */ 2>/dev/null | fzf)"
        elif command -v nvim &> /dev/null; then
            cd "$(ls -d */ 2>/dev/null | fzf)" && nvim .
        fi
    fi
}

# Quick directory navigation
c() {
    if [ -z "$1" ]; then
        cd ~/code 2>/dev/null || cd ~
    else
        cd "$1"
    fi
}
