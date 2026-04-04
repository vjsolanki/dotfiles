#!/bin/bash
set -e

DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Install Rust if not present
if ! command -v cargo &> /dev/null; then
    echo "📦 Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Build and run the setup tool
echo "🔨 Building setup tool..."
cargo build --release --manifest-path "$DOTFILES_DIR/setup/Cargo.toml"
DOTFILES_DIR="$DOTFILES_DIR" "$DOTFILES_DIR/setup/target/release/dotfiles-setup" "$@"
