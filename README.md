# Dotfiles

## Setup

```bash
git clone https://github.com/vjsolanki/dotfiles.git ~/code/dotfiles
cd ~/code/dotfiles
./install.sh
```

This installs Rust (if needed), builds the setup tool, and makes the `dotfiles` command available system-wide via `/usr/local/bin`.

Then run setup steps individually:

```bash
dotfiles              # Run full setup (with skip prompts for each step)
dotfiles homebrew     # Install Homebrew and packages
dotfiles shell        # Install Oh My Zsh, plugins, and NVM
dotfiles ssh          # Generate SSH key
dotfiles git          # Setup git config
dotfiles symlinks     # Symlink dotfiles
dotfiles neovim       # Install and setup Neovim
dotfiles macos        # Configure macOS settings
dotfiles help         # Show available commands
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
