#!/bin/bash
set -e

DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Install Rust if not present
if ! command -v cargo &> /dev/null; then
    echo "📦 Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Build the setup tool
echo "🔨 Building setup tool..."
cargo build --release --manifest-path "$DOTFILES_DIR/setup/Cargo.toml"

# Make it available system-wide
INSTALL_DIR="$HOME/.local/bin"
mkdir -p "$INSTALL_DIR"
ln -sf "$DOTFILES_DIR/setup/target/release/dotfiles-setup" "$INSTALL_DIR/dotfiles"
echo "✅ Installed 'dotfiles' to $INSTALL_DIR/dotfiles"

# Ensure ~/.local/bin is on PATH for this session
export PATH="$INSTALL_DIR:$PATH"

# Show available commands
echo ""
DOTFILES_DIR="$DOTFILES_DIR" dotfiles help
