use std::path::{Path, PathBuf};
use std::env;
use std::fs;
use tauri::{AppHandle, Manager, Runtime};

pub fn get_hermes_home_with_profile<R: Runtime>(app: Option<&AppHandle<R>>, profile: Option<String>) -> PathBuf {
    let home = get_hermes_home(app);
    if let Some(p) = profile {
        if p != "default" && !p.is_empty() {
            return home.join("profiles").join(p);
        }
    }
    home
}

pub fn get_hermes_home<R: Runtime>(app: Option<&AppHandle<R>>) -> PathBuf {
    // 1. HERMES_HOME env var
    if let Ok(home) = env::var("HERMES_HOME") {
        if !home.trim().is_empty() {
            return normalize_home_path(PathBuf::from(home.trim()));
        }
    }

    // 2. Explicit override file (desktop.json or hermes-home.json)
    if let Some(app) = app {
        let user_data = app.path().app_data_dir().unwrap_or_default();

        // Check hermes-home.json (written by adopt_hermes_home)
        let override_file = user_data.join("hermes-home.json");
        if override_file.exists() {
            if let Ok(content) = fs::read_to_string(&override_file) {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(h) = parsed.get("hermesHome").and_then(|v| v.as_str()) {
                        let p = PathBuf::from(h.trim());
                        if p.exists() {
                            return normalize_home_path(p);
                        }
                    }
                }
            }
        }

        // Check desktop.json (written by Tauri locale/connection settings)
        let desktop_file = user_data.join("desktop.json");
        if desktop_file.exists() {
            if let Ok(content) = fs::read_to_string(&desktop_file) {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(h) = parsed.get("hermesHome").and_then(|v| v.as_str()) {
                        let p = PathBuf::from(h.trim());
                        if p.exists() {
                            return normalize_home_path(p);
                        }
                    }
                }
            }
        }
    }

    // 3. Default: ~/.hermes — use it if it exists and looks like a hermes home
    let default = normalize_home_path(default_hermes_home());
    if looks_like_hermes_home(&default) {
        return default;
    }

    // 4. Last resort: still return the default path even if it doesn't exist yet
    default
}

fn looks_like_hermes_home(path: &Path) -> bool {
    path.join("hermes-agent").exists()
        || path.join("config.yaml").exists()
        || path.join("active_profile").exists()
        || path.join("sessions").exists()
}

fn normalize_home_path(path: PathBuf) -> PathBuf {
    // If user selected /Users/xmli/.hermes/hermes-agent, back up to .hermes
    if path.file_name().map_or(false, |n| n == "hermes-agent") {
        if let Some(parent) = path.parent() {
            return parent.to_path_buf();
        }
    }
    path
}

fn default_hermes_home() -> PathBuf {
    let home_dir = dirs::home_dir().expect("Could not find home directory");
    home_dir.join(".hermes")
}

pub fn get_python_path<R: Runtime>(app: Option<&AppHandle<R>>) -> PathBuf {
    let home = get_hermes_home(app);
    let repo = home.join("hermes-agent");

    let candidates = vec![
        // Windows paths first (OS check is opportunistic — harmless on Unix)
        repo.join("venv").join("Scripts").join("python.exe"),
        repo.join(".venv").join("Scripts").join("python.exe"),
        // Unix paths
        repo.join("venv").join("bin").join("python"),
        repo.join(".venv").join("bin").join("python"),
    ];

    for p in candidates {
        if p.exists() {
            return p;
        }
    }

    repo.join("venv").join("bin").join("python")
}

pub fn get_hermes_repo<R: Runtime>(app: Option<&AppHandle<R>>) -> PathBuf {
    get_hermes_home(app).join("hermes-agent")
}

/// Create a tokio Command for a Python subprocess,
/// with CREATE_NO_WINDOW on Windows to suppress console pop-ups.
#[cfg(target_os = "windows")]
pub fn new_python_command(python_path: &Path) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(python_path);
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd
}

/// Create a tokio Command for a Python subprocess (Unix — no special flags needed).
#[cfg(not(target_os = "windows"))]
pub fn new_python_command(python_path: &Path) -> tokio::process::Command {
    tokio::process::Command::new(python_path)
}

/// Create a blocking std Command for a Python subprocess,
/// with CREATE_NO_WINDOW on Windows to suppress console pop-ups.
#[cfg(target_os = "windows")]
pub fn new_std_python_command(python_path: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(python_path);
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd
}

/// Create a blocking std Command for a Python subprocess (Unix — no special flags needed).
#[cfg(not(target_os = "windows"))]
pub fn new_std_python_command(python_path: &Path) -> std::process::Command {
    std::process::Command::new(python_path)
}


