use std::path::Path;

use crate::utils::{command_exists, run, run_shell};

pub fn install_homebrew() {
    if command_exists("brew") {
        println!("✅ Homebrew already installed");
        return;
    }

    println!("📦 Installing Homebrew...");
    run_shell("/bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"");

    if std::env::consts::ARCH == "aarch64" {
        run_shell("eval \"$(/opt/homebrew/bin/brew shellenv)\"");
    }
}

pub fn install_brew_packages(dotfiles_dir: &Path) {
    let brewfile = dotfiles_dir.join("Brewfile");
    if brewfile.exists() {
        println!("📦 Installing Homebrew packages...");
        run("brew", &["bundle", "--file", &brewfile.to_string_lossy()]);
    }
}
