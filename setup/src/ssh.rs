use std::fs;

use crate::utils::{command_exists, home, prompt, run, run_shell};

pub fn setup_ssh_key() {
    println!("🔑 SSH key setup...");

    let ssh_dir = home().join(".ssh");
    fs::create_dir_all(&ssh_dir).expect("failed to create ~/.ssh");
    run("chmod", &["700", &ssh_dir.to_string_lossy()]);

    // Ensure ssh config exists with keychain support
    let ssh_config = ssh_dir.join("config");
    if !ssh_config.exists() {
        fs::write(
            &ssh_config,
            "Host *\n    UseKeychain yes\n    AddKeysToAgent yes\n",
        )
        .expect("failed to write ~/.ssh/config");
        println!("  ✅ ~/.ssh/config created with keychain support");
    }

    let key_name = prompt("Enter a name for your SSH key (e.g. github, work): ");
    let key_path = ssh_dir.join(&key_name);

    if key_path.exists() {
        println!("✅ SSH key '{}' already exists", key_name);
        return;
    }

    let email = prompt("Enter your email for SSH key: ");

    run(
        "ssh-keygen",
        &["-t", "ed25519", "-C", &email, "-f", &key_path.to_string_lossy()],
    );

    run_shell("eval \"$(ssh-agent -s)\"");
    run("ssh-add", &["--apple-use-keychain", &key_path.to_string_lossy()]);

    let pub_key_path = key_path.with_extension("pub");
    if command_exists("pbcopy") {
        run_shell(&format!("pbcopy < {}", pub_key_path.display()));
        println!("📋 Public key copied to clipboard — add it to GitHub: https://github.com/settings/keys");
    } else {
        let key = fs::read_to_string(&pub_key_path).unwrap_or_default();
        println!("📋 Your public key:\n{}", key);
        println!("Add it to GitHub: https://github.com/settings/keys");
    }
}
