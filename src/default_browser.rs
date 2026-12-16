//! Checks whether Windows sends clicked links to linklet, and opens the page that changes it.
//!
//! Browsers like Firefox ask to become the default and quietly take links away from linklet,
//! so the tray and the debug window both say when that has happened.

use crate::win32;

/// Must match `$progId` in scripts/install.ps1.
const LINKLET_PROG_ID: &str = "linkletURL";
const DEFAULT_APPS_PAGE: &str = "ms-settings:defaultapps?registeredAppUser=linklet";
const URL_ASSOCIATIONS_KEY: &str = r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations";
const LINK_SCHEMES: [&str; 2] = ["https", "http"];

/// Which app handles https links when it isn't linklet, by friendly name.
/// None means linklet gets both http and https links.
pub fn other_handler() -> Option<String> {
    LINK_SCHEMES
        .iter()
        .filter_map(|scheme| handler_prog_id(scheme))
        .find(|prog_id| !prog_id.eq_ignore_ascii_case(LINKLET_PROG_ID))
        .map(|prog_id| friendly_name(&prog_id))
}

pub fn open_settings() {
    win32::open_settings_page(DEFAULT_APPS_PAGE);
}

/// Newer Windows 11 builds keep the real choice under `UserChoiceLatest\ProgId` and leave a stale
/// one in `UserChoice`, so the newer key wins when it's there.
fn handler_prog_id(scheme: &str) -> Option<String> {
    let scheme_key = format!(r"{URL_ASSOCIATIONS_KEY}\{scheme}");
    win32::read_user_registry_string(&format!(r"{scheme_key}\UserChoiceLatest\ProgId"), "ProgId")
        .filter(|prog_id| !prog_id.is_empty())
        .or_else(|| win32::read_user_registry_string(&format!(r"{scheme_key}\UserChoice"), "ProgId"))
}

fn friendly_name(prog_id: &str) -> String {
    let lower = prog_id.to_ascii_lowercase();
    let name = if lower.starts_with("firefox") {
        "Firefox"
    } else if lower.starts_with("chrome") {
        "Chrome"
    } else if lower.starts_with("msedge") {
        "Edge"
    } else {
        prog_id
    };
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_common_browsers() {
        assert_eq!(friendly_name("FirefoxURL-CA9422711AE1A81C"), "Firefox");
        assert_eq!(friendly_name("ChromeHTML"), "Chrome");
        assert_eq!(friendly_name("MSEdgeHTM"), "Edge");
        assert_eq!(friendly_name("BraveHTML"), "BraveHTML");
    }
}
