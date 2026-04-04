use std::fs;
use std::path::Path;

use crate::utils::{confirm, home, symlink};

pub fn symlink_dotfiles(dotfiles_dir: &Path) {
    println!("🔗 Symlinking dotfiles...");
    println!("  This will replace existing files with symlinks to your dotfiles repo.");
    println!("  Existing files will be backed up with a .backup extension.");

    if !confirm("Proceed with symlinking?") {
        println!("  Skipping symlinks");
        return;
    }

    let home = home();

    // Shell
    symlink(&dotfiles_dir.join(".zshrc"), &home.join(".zshrc"));
    symlink(&dotfiles_dir.join(".zshenv"), &home.join(".zshenv"));

    // Git (gitconfig is generated separately, not symlinked)
    symlink(&dotfiles_dir.join(".gitignore_global"), &home.join(".gitignore_global"));

    // App configs
    let config_dir = home.join(".config");
    fs::create_dir_all(&config_dir).expect("failed to create ~/.config");

    symlink(&dotfiles_dir.join("config/nvim"), &config_dir.join("nvim"));
}
