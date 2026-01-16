#!/bin/bash
# macOS System Settings Configuration
# This script configures dock and menu bar settings

set -e

DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "🍎 Configuring macOS settings..."

# =============================================================================
# Dock Configuration
# =============================================================================

echo "📌 Configuring Dock..."

# Restore dock plist if available
DOCK_PLIST="$DOTFILES_DIR/private_dot_config/macos/com.apple.dock.plist"
if [ -f "$DOCK_PLIST" ]; then
    echo "  Restoring dock configuration..."
    cp "$DOCK_PLIST" ~/Library/Preferences/com.apple.dock.plist
    killall Dock 2>/dev/null || true
    echo "  ✅ Dock configuration restored"
else
    echo "  ⚠️  No saved dock configuration found, setting defaults..."
    # Dock preferences
    defaults write com.apple.dock autohide -bool false
    defaults write com.apple.dock minimize-to-application -bool true
    defaults write com.apple.dock launchanim -bool false
    defaults write com.apple.dock "expose-group-apps" -bool false
    killall Dock 2>/dev/null || true
fi

# =============================================================================
# Menu Bar Configuration
# =============================================================================

echo "📊 Configuring Menu Bar..."

# Show battery percentage (if supported)
defaults write com.apple.menuextra.battery ShowPercent -string "YES"

# Menu bar clock format (24-hour)
defaults write com.apple.menuextra.clock DateFormat -string "EEE d MMM  HH:mm"

# =============================================================================
# Other macOS Preferences
# =============================================================================

echo "⚙️  Configuring other macOS preferences..."

# Show hidden files in Finder
defaults write com.apple.finder AppleShowAllFiles -bool true

# Show path bar in Finder
defaults write com.apple.finder ShowPathbar -bool true

# Show status bar in Finder
defaults write com.apple.finder ShowStatusBar -bool true

# Disable "Are you sure you want to open this application?" dialog
defaults write com.apple.LaunchServices LSQuarantine -bool false

# Restart affected apps
echo "🔄 Restarting affected apps..."
killall Finder 2>/dev/null || true
killall SystemUIServer 2>/dev/null || true

echo "✅ macOS settings configured!"
