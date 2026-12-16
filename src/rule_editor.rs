//! Adds a pattern to the rules file from the tray, keeping the user's comments and layout.

use crate::config::{self, Target};
use crate::url_match::Pattern;

/// Returns the rules text with `pattern` moved into the `section_label` section.
///
/// The same pattern is removed from other sections, so "send this site to X" also undoes an
/// earlier choice. The section is created at the end if it doesn't exist yet.
pub fn add_rule(rules_text: &str, section_label: &str, target: &Target, pattern: &str) -> Result<String, String> {
    let pattern = Pattern::parse(pattern)?.text().to_string();
    let newline = if rules_text.contains("\r\n") { "\r\n" } else { "\n" };

    let mut output: Vec<String> = Vec::new();
    let mut current_section: Option<String> = None;
    let mut target_section_found = false;

    for line in rules_text.lines() {
        let content = config::strip_comment(line).trim();

        if let Some(label) = section_label_of(content) {
            let is_target = label.eq_ignore_ascii_case(section_label);
            output.push(line.to_string());
            if is_target {
                target_section_found = true;
                // Insert right under the header; the final position doesn't matter because
                // the most specific rule wins.
                output.push(pattern.clone());
            }
            current_section = Some(label);
            continue;
        }

        // Drop existing copies: the target section already got a fresh one under its header.
        let is_same_pattern = Pattern::parse(content).is_ok_and(|p| p.text() == pattern);
        if is_same_pattern && current_section.is_some() {
            continue;
        }
        output.push(line.to_string());
    }

    if !target_section_found {
        while output.last().is_some_and(|l| l.trim().is_empty()) {
            output.pop();
        }
        output.push(String::new());
        output.push(format!("[{section_label} -> {target}]"));
        output.push(pattern.clone());
    }

    let mut result = output.join(newline);
    result.push_str(newline);
    Ok(result)
}

fn section_label_of(content: &str) -> Option<String> {
    let inner = content.strip_prefix('[')?.strip_suffix(']')?;
    let label = inner.split_once("->").map_or(inner, |(label, _)| label);
    Some(label.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = "fallback = firefox\n\n# work\n[Work -> chrome: Default]\n*contoso*\nexample.com   # oops\n\n[Client -> chrome: Profile 3]\ndev.azure.com/fabrikamstudio\n";

    #[test]
    fn adds_under_existing_section_and_moves_from_others() {
        let target = Target::Chrome { profile_directory: "Profile 3".into() };
        let result = add_rule(RULES, "Client", &target, "https://Example.com/").unwrap();
        assert_eq!(
            result,
            "fallback = firefox\n\n# work\n[Work -> chrome: Default]\n*contoso*\n\n[Client -> chrome: Profile 3]\nexample.com\ndev.azure.com/fabrikamstudio\n"
        );
        assert!(config::parse(&result).is_ok());
    }

    #[test]
    fn creates_missing_section() {
        let result = add_rule(RULES, "Firefox", &Target::Firefox, "docs.contoso.com").unwrap();
        assert!(result.ends_with("dev.azure.com/fabrikamstudio\n\n[Firefox -> firefox]\ndocs.contoso.com\n"), "{result}");
        let decision = config::parse(&result).unwrap().decide("https://docs.contoso.com/x");
        assert_eq!(decision.label, "Firefox");
    }

    #[test]
    fn adding_twice_keeps_one_copy() {
        let target = Target::Chrome { profile_directory: "Default".into() };
        let once = add_rule(RULES, "Work", &target, "portal.azure.com").unwrap();
        let twice = add_rule(&once, "Work", &target, "portal.azure.com").unwrap();
        assert_eq!(once, twice);
    }

    #[test]
    fn keeps_windows_line_endings() {
        let crlf = RULES.replace('\n', "\r\n");
        let result = add_rule(&crlf, "Work", &Target::Firefox, "a.com").unwrap();
        assert!(!result.replace("\r\n", "").contains('\n'));
    }
}
