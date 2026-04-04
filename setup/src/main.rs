mod git;
mod homebrew;
mod macos;
mod neovim;
mod shell;
mod ssh;
mod symlinks;
mod utils;

use utils::{confirm, prompt};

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
    let mut completed: Vec<&str> = Vec::new();
    let mut skipped: Vec<&str> = Vec::new();

    if confirm("Install Homebrew and packages?") {
        homebrew::install_homebrew();
        homebrew::install_brew_packages(dir);
        completed.push("homebrew");
    } else {
        skipped.push("homebrew");
    }
    if confirm("Install Oh My Zsh, plugins, and NVM?") {
        shell::install_oh_my_zsh();
        shell::install_zsh_plugins();
        shell::install_nvm();
        completed.push("shell");
    } else {
        skipped.push("shell");
    }
    if confirm("Generate SSH key?") {
        ssh::setup_ssh_key();
        completed.push("ssh");
    } else {
        skipped.push("ssh");
    }
    if confirm("Setup git config?") {
        git::setup_gitconfig(dir);
        completed.push("git");
    } else {
        skipped.push("git");
    }
    {
        let mode = prompt("Link dotfiles — [S]ymlink or [c]opy? ");
        let copy = matches!(mode.to_lowercase().as_str(), "c" | "copy");
        symlinks::symlink_dotfiles(dir, copy);
        completed.push(if copy { "symlinks (copy)" } else { "symlinks" });
    }
    if confirm("Setup Neovim?") {
        neovim::setup_neovim(dir);
        completed.push("neovim");
    } else {
        skipped.push("neovim");
    }
    if confirm("Configure macOS settings?") {
        macos::configure_macos(dir);
        completed.push("macos");
    } else {
        skipped.push("macos");
    }

    println!();
    if completed.is_empty() {
        println!("Nothing to do.");
    } else {
        println!("✨ Done: {}", completed.join(", "));
        if !skipped.is_empty() {
            println!("⏭  Skipped: {}", skipped.join(", "));
        }
    }
}

fn print_help() {
    println!("Usage: dotfiles [command]");
    println!();
    println!("Commands:");
    println!("  (none)      Run full setup");
    println!("  homebrew    Install Homebrew and packages");
    println!("  shell       Install Oh My Zsh, plugins, and NVM");
    println!("  ssh         Generate SSH key");
    println!("  git         Setup git config");
    println!("  symlinks    Symlink dotfiles (use --copy to copy instead)");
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
        Some("symlinks") => {
            let copy = args.iter().any(|a| a == "--copy");
            symlinks::symlink_dotfiles(&dir, copy);
        }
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
