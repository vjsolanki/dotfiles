# Dotfiles

My personal dotfiles managed with [chezmoi](https://chezmoi.io/).

## What's Included

- **Zsh** configuration with [Oh My Zsh](https://ohmyz.sh/)
- **NVM** (Node Version Manager) for Node.js version management
- **Neovim** configuration with [LazyVim](https://www.lazyvim.org/)
- **Zed** editor configuration
- **Git** configuration with useful aliases and global gitignore
- **Homebrew** packages via Brewfile (including Chrome, NordVPN, eul, Ghostty, Zed)
- **macOS** system settings (Dock, Menu Bar, Finder preferences)

## Quick Start

### New Machine Setup

```bash
# Clone and run installer
git clone https://github.com/YOUR_USERNAME/dotfiles.git ~/code/dotfiles
cd ~/code/dotfiles
./install.sh
```

Or one-liner (after pushing to GitHub):

```bash
curl -sfL https://raw.githubusercontent.com/YOUR_USERNAME/dotfiles/main/install.sh | bash
```

### What the Installer Does

1. Installs Homebrew (if not present)
2. Installs chezmoi via Homebrew
3. Installs Oh My Zsh with plugins
4. Installs NVM (Node Version Manager)
5. Initializes chezmoi with these dotfiles
6. Installs all Homebrew packages from Brewfile
7. Configures macOS system settings (Dock, Menu Bar, Finder)

## Managing Dotfiles

### Add a New Dotfile

```bash
chezmoi add ~/.some-config-file
```

### Edit a Managed File

```bash
chezmoi edit ~/.zshrc
```

### Apply Changes

```bash
chezmoi apply
```

### See What Would Change

```bash
chezmoi diff
```

### Update from Remote

```bash
chezmoi update
```

## File Structure

```
dotfiles/
├── .chezmoi.toml.tmpl      # chezmoi config (prompts for name/email)
├── .chezmoiignore          # Files chezmoi ignores
├── Brewfile                # Homebrew packages
├── install.sh              # Bootstrap script
├── macos-setup.sh          # macOS system settings configuration
├── README.md               # This file
├── dot_zshrc               # Zsh configuration
├── dot_zshenv              # Zsh environment variables
├── dot_gitconfig.tmpl      # Git configuration template
├── private_dot_gitignore_global  # Global gitignore file
└── private_dot_config/
    ├── macos/
    │   └── com.apple.dock.plist  # Dock configuration
    ├── nvim/               # Neovim configuration (LazyVim)
    └── zed/
        └── settings.json    # Zed editor settings
```

### chezmoi Naming Conventions

- `dot_` prefix → `.` (hidden file)
- `private_` prefix → File permissions set to 0600
- `.tmpl` suffix → Template file (uses Go template syntax)

## Customization

### Brewfile

Edit `Brewfile` to add/remove packages:

```bash
# Add packages
brew install <package>
# Then dump to Brewfile
brew bundle dump --force --file=Brewfile
```

### Zsh Plugins

Edit `dot_zshrc` and modify the `plugins` array:

```bash
plugins=(
    git
    zsh-autosuggestions
    zsh-syntax-highlighting
    # Add more plugins here
)
```

### Neovim Configuration

The Neovim configuration uses [LazyVim](https://www.lazyvim.org/), a Neovim distribution. Custom configuration is in `private_dot_config/nvim/lua/config/` and plugins are configured in `private_dot_config/nvim/lua/plugins/`.

### Zed Configuration

Edit `private_dot_config/zed/settings.json` to customize editor settings, themes, and font sizes.

### NVM (Node Version Manager)

NVM is automatically installed and configured. To install a Node.js version:
```bash
nvm install node        # Install latest
nvm install 20          # Install specific version
nvm use 20              # Switch to version
```

### Global Gitignore

A global gitignore file is included that excludes common files (macOS, editors, logs, etc.). It's automatically configured via your gitconfig.

### macOS System Settings

The `macos-setup.sh` script configures:
- **Dock**: Restores your dock app layout and preferences
- **Menu Bar**: Configures clock format and battery display
- **Finder**: Shows hidden files, path bar, and status bar

To update your dock configuration:
```bash
# Save current dock settings
cp ~/Library/Preferences/com.apple.dock.plist ~/code/dotfiles/private_dot_config/macos/com.apple.dock.plist
```

## License

MIT
