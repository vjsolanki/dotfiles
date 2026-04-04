use std::fs;
use std::path::Path;

use crate::utils::{confirm, copy_path, home, symlink};

pub fn symlink_dotfiles(dotfiles_dir: &Path, copy: bool) {
    let mode = if copy { "Copying" } else { "Symlinking" };
    println!("🔗 {} dotfiles...", mode);
    if copy {
        println!("  This will copy files from your dotfiles repo (changes won't sync back).");
    } else {
        println!("  This will replace existing files with symlinks to your dotfiles repo.");
    }
    println!("  Existing files will be backed up with a .backup extension.");

    if !confirm(&format!("Proceed with {}?", mode.to_lowercase())) {
        println!("  Skipping");
        return;
    }

    let home = home();
    let link = if copy { copy_path } else { symlink };

    // Shell
    link(&dotfiles_dir.join(".zshrc"), &home.join(".zshrc"));
    link(&dotfiles_dir.join(".zshenv"), &home.join(".zshenv"));

    // Git (gitconfig is generated separately, not symlinked)
    link(&dotfiles_dir.join(".gitignore_global"), &home.join(".gitignore_global"));

    // App configs
    let config_dir = home.join(".config");
    fs::create_dir_all(&config_dir).expect("failed to create ~/.config");

    link(&dotfiles_dir.join("config/nvim"), &config_dir.join("nvim"));
}
