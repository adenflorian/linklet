use std::path::PathBuf;

const APP_FOLDER_NAME: &str = "linklet";

const RULES_OVERRIDE_ENV_VAR: &str = "LINKLET_RULES";

/// Rules live in roaming AppData so they're easy to find and back up.
/// `LINKLET_RULES` points somewhere else, for trying a rules file before installing it.
pub fn rules_file() -> PathBuf {
    std::env::var_os(RULES_OVERRIDE_ENV_VAR)
        .map(PathBuf::from)
        .unwrap_or_else(|| app_dir("APPDATA").join("rules.txt"))
}

/// The last-opened link is machine-local state for the tray menu.
pub fn last_link_file() -> PathBuf {
    app_dir("LOCALAPPDATA").join("last-link.txt")
}

fn app_dir(env_var: &str) -> PathBuf {
    let base = std::env::var_os(env_var)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(APP_FOLDER_NAME)
}
