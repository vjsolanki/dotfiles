use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn home() -> PathBuf {
    dirs::home_dir().expect("failed to get home directory")
}

pub fn run(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd)
        .args(args)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn run_shell(script: &str) -> bool {
    Command::new("bash")
        .args(["-c", script])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn prompt(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

pub fn confirm(message: &str) -> bool {
    let response = prompt(&format!("{} [y/N] ", message));
    matches!(response.to_lowercase().as_str(), "y" | "yes")
}

pub fn backup(path: &Path) {
    if path.exists() || path.is_symlink() {
        let backup = path.with_extension("backup");
        println!("  ⚠️  {} already exists", path.display());
        println!("  📦 Backing up to {}", backup.display());
        let _ = fs::rename(path, backup);
    }
}

pub fn symlink(src: &Path, dest: &Path) {
    backup(dest);
    std::os::unix::fs::symlink(src, dest).unwrap_or_else(|e| {
        eprintln!("  Failed to symlink {} -> {}: {}", dest.display(), src.display(), e);
    });
    println!("  {} -> {}", dest.display(), src.display());
}

pub fn copy_path(src: &Path, dest: &Path) {
    backup(dest);
    if src.is_dir() {
        copy_dir_recursive(src, dest).unwrap_or_else(|e| {
            eprintln!("  Failed to copy {} -> {}: {}", src.display(), dest.display(), e);
        });
    } else {
        fs::copy(src, dest).unwrap_or_else(|e| {
            eprintln!("  Failed to copy {} -> {}: {}", src.display(), dest.display(), e);
            0
        });
    }
    println!("  {} (copied from {})", dest.display(), src.display());
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> io::Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let target = dest.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
