use std::fs;
use std::path::Path;

use crate::utils::{backup, confirm, home, prompt};

pub fn setup_gitconfig(dotfiles_dir: &Path) {
    let dest = home().join(".gitconfig");
    if dest.exists() {
        if !confirm("~/.gitconfig already exists. Overwrite?") {
            println!("  Skipping git config setup");
            return;
        }
        backup(&dest);
    }

    println!("🔧 Setting up git config...");

    let name = prompt("Enter your full name for git: ");
    let email = prompt("Enter your email for git: ");

    let template = fs::read_to_string(dotfiles_dir.join("gitconfig.template"))
        .expect("failed to read gitconfig.template");

    let config = template
        .replace("{NAME}", &name)
        .replace("{EMAIL}", &email);

    fs::write(&dest, config).expect("failed to write ~/.gitconfig");
    println!("  ✅ ~/.gitconfig created");
}
