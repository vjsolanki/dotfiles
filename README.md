# Dotfiles

## Setup

```bash
git clone https://github.com/vjsolanki/dotfiles.git ~/code/dotfiles
cd ~/code/dotfiles
./install.sh
```

This installs Rust (if needed), builds the setup tool, and configures everything: Homebrew packages, Oh My Zsh, NVM, SSH key, symlinks, and macOS settings.

Run individual steps:

```bash
./install.sh homebrew   # Install Homebrew and packages
./install.sh shell      # Install Oh My Zsh, plugins, and NVM
./install.sh ssh        # Generate SSH key
./install.sh git        # Setup git config
./install.sh symlinks   # Symlink dotfiles
./install.sh macos      # Configure macOS settings
./install.sh help       # Show available commands
```

## Managing

Dotfiles are symlinked — edit them anywhere and commit when ready.

```bash
# Add a new brew package
brew install <package>
brew bundle dump --force --file=~/code/dotfiles/Brewfile

# Save dock layout
cp ~/Library/Preferences/com.apple.dock.plist ~/code/dotfiles/config/macos/com.apple.dock.plist
```

To track a new dotfile, add it to this repo and add a symlink entry in `setup/src/main.rs`.

## License

MIT
