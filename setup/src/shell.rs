use std::env;
use std::path::PathBuf;

use crate::utils::{home, run, run_shell};

pub fn install_oh_my_zsh() {
    let omz_dir = home().join(".oh-my-zsh");
    if omz_dir.exists() {
        println!("✅ Oh My Zsh already installed");
        return;
    }

    println!("📦 Installing Oh My Zsh...");
    run_shell("sh -c \"$(curl -fsSL https://raw.githubusercontent.com/ohmyzsh/ohmyzsh/master/tools/install.sh)\" \"\" --unattended");
}

pub fn install_zsh_plugins() {
    let zsh_custom = env::var("ZSH_CUSTOM")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".oh-my-zsh/custom"));

    let plugins = [
        ("zsh-autosuggestions", "https://github.com/zsh-users/zsh-autosuggestions"),
        ("zsh-syntax-highlighting", "https://github.com/zsh-users/zsh-syntax-highlighting"),
    ];

    for (name, url) in plugins {
        let plugin_dir = zsh_custom.join("plugins").join(name);
        if plugin_dir.exists() {
            continue;
        }
        println!("📦 Installing {}...", name);
        run("git", &["clone", url, &plugin_dir.to_string_lossy()]);
    }
}

pub fn install_nvm() {
    let nvm_dir = home().join(".nvm");
    if nvm_dir.exists() {
        println!("✅ NVM already installed");
        return;
    }

    println!("📦 Installing NVM...");
    run_shell("curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash");
}
