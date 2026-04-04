mod git;
mod homebrew;
mod macos;
mod neovim;
mod shell;
mod ssh;
mod symlinks;
mod utils;

use utils::confirm;

use std::env;
use std::path::PathBuf;

fn dotfiles_dir() -> PathBuf {
    env::var("DOTFILES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            env::current_exe()
                .expect("failed to get executable path")
                .parent()
                .expect("failed to get parent dir")
                .join("../../..")
                .canonicalize()
                .expect("failed to resolve dotfiles dir")
        })
}

fn run_all(dir: &PathBuf) {
    if confirm("Install Homebrew and packages?") {
        homebrew::install_homebrew();
        homebrew::install_brew_packages(dir);
    }
    if confirm("Install Oh My Zsh, plugins, and NVM?") {
        shell::install_oh_my_zsh();
        shell::install_zsh_plugins();
        shell::install_nvm();
    }
    if confirm("Generate SSH key?") {
        ssh::setup_ssh_key();
    }
    if confirm("Setup git config?") {
        git::setup_gitconfig(dir);
    }
    if confirm("Symlink dotfiles?") {
        symlinks::symlink_dotfiles(dir);
    }
    if confirm("Setup Neovim?") {
        neovim::setup_neovim(dir);
    }
    if confirm("Configure macOS settings?") {
        macos::configure_macos(dir);
    }
}

fn print_help() {
    println!("Usage: dotfiles-setup [command]");
    println!();
    println!("Commands:");
    println!("  (none)      Run full setup");
    println!("  homebrew    Install Homebrew and packages");
    println!("  shell       Install Oh My Zsh, plugins, and NVM");
    println!("  ssh         Generate SSH key");
    println!("  git         Setup git config");
    println!("  symlinks    Symlink dotfiles");
    println!("  neovim      Install and setup Neovim");
    println!("  macos       Configure macOS settings");
    println!("  help        Show this help");
}

fn main() {
    let dir = dotfiles_dir();
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(|s| s.as_str());

    match command {
        None => {
            println!("🚀 Setting up dotfiles from {}", dir.display());
            run_all(&dir);
            println!("\n✨ Dotfiles setup complete!");
            println!("\nPlease restart your terminal or run: source ~/.zshrc");
        }
        Some("homebrew") => {
            homebrew::install_homebrew();
            homebrew::install_brew_packages(&dir);
        }
        Some("shell") => {
            shell::install_oh_my_zsh();
            shell::install_zsh_plugins();
            shell::install_nvm();
        }
        Some("ssh") => ssh::setup_ssh_key(),
        Some("git") => git::setup_gitconfig(&dir),
        Some("symlinks") => symlinks::symlink_dotfiles(&dir),
        Some("neovim") => neovim::setup_neovim(&dir),
        Some("macos") => macos::configure_macos(&dir),
        Some("help") | Some("--help") | Some("-h") => print_help(),
        Some(unknown) => {
            eprintln!("Unknown command: {}", unknown);
            print_help();
            std::process::exit(1);
        }
    }
}
