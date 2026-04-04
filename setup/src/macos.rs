use std::fs;
use std::path::Path;

use crate::utils::{confirm, home, run};

pub fn configure_macos(dotfiles_dir: &Path) {
    println!("🍎 Configuring macOS settings...");
    println!("  This will modify Dock, Menu Bar, and Finder preferences.");

    if !confirm("Proceed with macOS configuration?") {
        println!("  Skipping macOS configuration");
        return;
    }

    configure_dock(dotfiles_dir);
    configure_menu_bar();
    configure_finder();

    println!("🔄 Restarting affected apps...");
    let _ = run("killall", &["Finder"]);
    let _ = run("killall", &["SystemUIServer"]);

    println!("✅ macOS settings configured!");
}

fn configure_dock(dotfiles_dir: &Path) {
    println!("📌 Configuring Dock...");

    let dock_plist = dotfiles_dir.join("config/macos/com.apple.dock.plist");
    if dock_plist.exists() {
        println!("  Restoring dock configuration...");
        let dest = home().join("Library/Preferences/com.apple.dock.plist");
        let _ = fs::copy(&dock_plist, &dest);
        let _ = run("killall", &["Dock"]);
        println!("  ✅ Dock configuration restored");
    } else {
        println!("  ⚠️  No saved dock configuration found, setting defaults...");
        run("defaults", &["write", "com.apple.dock", "autohide", "-bool", "false"]);
        run("defaults", &["write", "com.apple.dock", "minimize-to-application", "-bool", "true"]);
        run("defaults", &["write", "com.apple.dock", "launchanim", "-bool", "false"]);
        run("defaults", &["write", "com.apple.dock", "expose-group-apps", "-bool", "false"]);
        let _ = run("killall", &["Dock"]);
    }
}

fn configure_menu_bar() {
    println!("📊 Configuring Menu Bar...");
    run("defaults", &["write", "com.apple.menuextra.battery", "ShowPercent", "-string", "YES"]);
    run("defaults", &["write", "com.apple.menuextra.clock", "DateFormat", "-string", "EEE d MMM  HH:mm"]);
}

fn configure_finder() {
    println!("⚙️  Configuring Finder...");
    run("defaults", &["write", "com.apple.finder", "AppleShowAllFiles", "-bool", "true"]);
    run("defaults", &["write", "com.apple.finder", "ShowPathbar", "-bool", "true"]);
    run("defaults", &["write", "com.apple.finder", "ShowStatusBar", "-bool", "true"]);
    run("defaults", &["write", "com.apple.LaunchServices", "LSQuarantine", "-bool", "false"]);
}
