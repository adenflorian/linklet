//! Remembers only the single most recent link, locally, so the tray can offer a rule for it.

use crate::paths;

pub fn save(url: &str) {
    let path = paths::last_link_file();
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    // Losing this is harmless, so a failed write shouldn't interrupt opening the link.
    let _ = std::fs::write(&path, url.trim());
}

pub fn load() -> Option<String> {
    let text = std::fs::read_to_string(paths::last_link_file()).ok()?;
    let url = text.trim();
    (!url.is_empty()).then(|| url.to_string())
}
