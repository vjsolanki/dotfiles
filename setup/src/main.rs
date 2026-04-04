mod git;
mod homebrew;
mod macos;
mod shell;
mod ssh;
mod symlinks;
mod utils;

use std::env;
use std::path::PathBuf;

fn main() {
    let dotfiles_dir = env::var("DOTFILES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            env::current_exe()
                .expect("failed to get executable path")
                .parent()
                .expect("failed to get parent dir")
                .join("../../..")
                .canonicalize()
                .expect("failed to resolve dotfiles dir")
        });

    println!("🚀 Setting up dotfiles from {}", dotfiles_dir.display());

    homebrew::install_homebrew();
    homebrew::install_brew_packages(&dotfiles_dir);
    shell::install_oh_my_zsh();
    shell::install_zsh_plugins();
    shell::install_nvm();
    ssh::setup_ssh_key();
    git::setup_gitconfig(&dotfiles_dir);
    symlinks::symlink_dotfiles(&dotfiles_dir);
    macos::configure_macos(&dotfiles_dir);

    println!("\n✨ Dotfiles setup complete!");
    println!("\nPlease restart your terminal or run: source ~/.zshrc");
}
