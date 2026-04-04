use std::fs;
use std::path::Path;

use crate::utils::{command_exists, home, run, run_shell, symlink};

pub fn setup_neovim(dotfiles_dir: &Path) {
    println!("📝 Setting up Neovim...");

    install_neovim();
    symlink_nvim_config(dotfiles_dir);
    install_lazy_nvim();
    install_plugins();

    println!("✅ Neovim setup complete!");
}

fn install_neovim() {
    if command_exists("nvim") {
        println!("  ✅ Neovim already installed");
        return;
    }

    println!("  📦 Installing Neovim via Homebrew...");
    run("brew", &["install", "neovim"]);
}

fn symlink_nvim_config(dotfiles_dir: &Path) {
    let config_dir = home().join(".config");
    let nvim_dest = config_dir.join("nvim");

    if nvim_dest.is_symlink() || nvim_dest.exists() {
        let target = fs::read_link(&nvim_dest).ok();
        let expected = dotfiles_dir.join("config/nvim");
        if target.as_deref() == Some(&expected) {
            println!("  ✅ Neovim config already symlinked");
            return;
        }
    }

    fs::create_dir_all(&config_dir).expect("failed to create ~/.config");
    symlink(&dotfiles_dir.join("config/nvim"), &nvim_dest);
}

fn install_lazy_nvim() {
    let lazy_path = home().join(".local/share/nvim/lazy/lazy.nvim");

    if lazy_path.exists() {
        println!("  ✅ lazy.nvim already installed");
        return;
    }

    println!("  📦 Installing lazy.nvim...");
    run(
        "git",
        &[
            "clone",
            "--filter=blob:none",
            "https://github.com/folke/lazy.nvim.git",
            "--branch=stable",
            &lazy_path.to_string_lossy(),
        ],
    );
}

fn install_plugins() {
    println!("  📦 Installing plugins via lazy.nvim...");
    run_shell("nvim --headless '+Lazy! sync' +qa");
}
