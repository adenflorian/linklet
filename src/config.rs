//! Reads the rules file.
//!
//! Format (see config/rules.txt for a full example):
//!
//! ```text
//! chrome   = C:\Program Files\Google\Chrome\Application\chrome.exe
//! firefox  = C:\Program Files\Firefox Developer Edition\firefox.exe
//! fallback = firefox
//!
//! [Work -> chrome: Default]
//! dev.azure.com/contoso
//! *contoso*
//! ```

use std::fmt;
use std::path::{Path, PathBuf};

use crate::url_match::{self, Pattern};

const DEFAULT_CHROME_PATH: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
const DEFAULT_FIREFOX_PATH: &str = r"C:\Program Files\Mozilla Firefox\firefox.exe";
const FALLBACK_LABEL_SUFFIX: &str = " (fallback)";

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Chrome { profile_directory: String },
    Firefox,
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Target::Chrome { profile_directory } => write!(f, "chrome: {profile_directory}"),
            Target::Firefox => write!(f, "firefox"),
        }
    }
}

#[derive(Debug)]
pub struct Section {
    pub label: String,
    pub target: Target,
    pub patterns: Vec<Pattern>,
}

#[derive(Debug)]
pub struct Config {
    pub chrome_path: PathBuf,
    pub firefox_path: PathBuf,
    pub fallback: Target,
    pub sections: Vec<Section>,
}

pub struct Decision {
    pub target: Target,
    pub label: String,
    pub matched_pattern: Option<String>,
    /// Matching rules that lost to a more specific one, for the debug window.
    pub outranked_matches: Vec<RuleMatch>,
}

/// A rule that matched a link, kept so the debug window can explain why one rule won.
#[derive(Debug, PartialEq)]
pub struct RuleMatch {
    pub section_label: String,
    pub pattern: String,
}

/// A place the tray menu can send a link: every section, plus the fallback.
pub struct Destination {
    pub label: String,
    pub target: Target,
}

pub fn load(path: &Path) -> Result<Config, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("can't read the file: {error}"))?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Config, String> {
    let mut config = Config::defaults();

    for (index, raw_line) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        let with_line = |message: String| format!("line {line_number}: {message}");

        if let Some(header) = line.strip_prefix('[') {
            let inner = header.strip_suffix(']').ok_or_else(|| with_line("section header is missing `]`".into()))?;
            config.sections.push(parse_section_header(inner).map_err(with_line)?);
        } else if let Some((key, value)) = line.split_once('=') {
            apply_setting(&mut config, key.trim(), value.trim()).map_err(with_line)?;
        } else {
            let section = config
                .sections
                .last_mut()
                .ok_or_else(|| with_line(format!("pattern `{line}` needs a [section] above it")))?;
            section.patterns.push(Pattern::parse(line).map_err(with_line)?);
        }
    }

    Ok(config)
}

impl Config {
    pub fn defaults() -> Config {
        Config {
            chrome_path: PathBuf::from(DEFAULT_CHROME_PATH),
            firefox_path: PathBuf::from(DEFAULT_FIREFOX_PATH),
            fallback: Target::Firefox,
            sections: Vec::new(),
        }
    }

    /// Picks the most specific matching pattern; ties go to whichever appears first.
    pub fn decide(&self, url: &str) -> Decision {
        let matching: Vec<(&Section, &Pattern)> = match url_match::parse_url(url) {
            Some(parts) => self
                .sections
                .iter()
                .flat_map(|section| section.patterns.iter().map(move |pattern| (section, pattern)))
                .filter(|(_, pattern)| pattern.matches(&parts))
                .collect(),
            None => Vec::new(),
        };

        let best_index = matching
            .iter()
            .enumerate()
            .fold(None, |best: Option<usize>, (index, candidate)| match best {
                Some(current) if matching[current].1.specificity() >= candidate.1.specificity() => Some(current),
                _ => Some(index),
            });

        let Some(best_index) = best_index else {
            return Decision {
                target: self.fallback.clone(),
                label: self.fallback_label(),
                matched_pattern: None,
                outranked_matches: Vec::new(),
            };
        };

        let (section, pattern) = matching[best_index];
        let outranked_matches = matching
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != best_index)
            .map(|(_, (section, pattern))| RuleMatch {
                section_label: section.label.clone(),
                pattern: pattern.text().to_string(),
            })
            .collect();
        Decision {
            target: section.target.clone(),
            label: section.label.clone(),
            matched_pattern: Some(pattern.text().to_string()),
            outranked_matches,
        }
    }

    pub fn destinations(&self) -> Vec<Destination> {
        let mut destinations: Vec<Destination> = self
            .sections
            .iter()
            .map(|section| Destination {
                label: section.label.clone(),
                target: section.target.clone(),
            })
            .collect();

        let fallback_has_section = self.sections.iter().any(|section| section.target == self.fallback);
        if !fallback_has_section {
            destinations.push(Destination {
                label: self.fallback_label(),
                target: self.fallback.clone(),
            });
        }
        destinations
    }

    fn fallback_label(&self) -> String {
        let browser_name = match &self.fallback {
            Target::Firefox => "Firefox".to_string(),
            Target::Chrome { profile_directory } => format!("Chrome {profile_directory}"),
        };
        format!("{browser_name}{FALLBACK_LABEL_SUFFIX}")
    }
}

/// Turns a fallback menu label like "Firefox (fallback)" back into a section label.
pub fn section_label_for(destination: &Destination) -> String {
    destination
        .label
        .strip_suffix(FALLBACK_LABEL_SUFFIX)
        .unwrap_or(&destination.label)
        .to_string()
}

fn parse_section_header(inner: &str) -> Result<Section, String> {
    let (label, target_text) = match inner.split_once("->") {
        Some((label, target)) => (label.trim().to_string(), target.trim()),
        None => (inner.trim().to_string(), inner.trim()),
    };
    if label.is_empty() {
        return Err("section needs a label, like [Work -> chrome: Default]".into());
    }
    Ok(Section { label, target: parse_target(target_text)?, patterns: Vec::new() })
}

pub fn parse_target(text: &str) -> Result<Target, String> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("firefox") {
        return Ok(Target::Firefox);
    }

    let chrome_profile = text
        .split_once(':')
        .filter(|(browser, _)| browser.trim().eq_ignore_ascii_case("chrome"))
        .map(|(_, profile)| profile.trim());
    match chrome_profile {
        Some(profile) if !profile.is_empty() => Ok(Target::Chrome { profile_directory: profile.to_string() }),
        _ => Err(format!("unknown browser `{text}`; use `firefox` or `chrome: <profile folder>`")),
    }
}

fn apply_setting(config: &mut Config, key: &str, value: &str) -> Result<(), String> {
    match key.to_ascii_lowercase().as_str() {
        "chrome" => config.chrome_path = PathBuf::from(value),
        "firefox" => config.firefox_path = PathBuf::from(value),
        "fallback" => config.fallback = parse_target(value)?,
        _ => return Err(format!("unknown setting `{key}`; expected chrome, firefox or fallback")),
    }
    Ok(())
}

/// `#` starts a comment at the start of a line or after whitespace.
pub fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    for (index, &byte) in bytes.iter().enumerate() {
        let starts_comment = byte == b'#' && (index == 0 || bytes[index - 1].is_ascii_whitespace());
        if starts_comment {
            return &line[..index];
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r"
chrome = C:\chrome.exe
firefox = C:\ff dev\firefox.exe   # dev edition
fallback = firefox

[Work -> chrome: Default]
dev.azure.com/contoso
*contoso*
*.fabrikam.com

[Client -> chrome: Profile 3]
dev.azure.com/fabrikamstudio
";

    fn decide(url: &str) -> (String, Option<String>) {
        let decision = parse(SAMPLE).unwrap().decide(url);
        (decision.label, decision.matched_pattern)
    }

    #[test]
    fn reads_settings_and_sections() {
        let config = parse(SAMPLE).unwrap();
        assert_eq!(config.firefox_path, PathBuf::from(r"C:\ff dev\firefox.exe"));
        assert_eq!(config.sections.len(), 2);
        assert_eq!(config.sections[1].target, Target::Chrome { profile_directory: "Profile 3".into() });
    }

    #[test]
    fn routes_each_ado_org_to_its_profile() {
        assert_eq!(decide("https://dev.azure.com/contoso/Proj/_git/x").0, "Work");
        assert_eq!(decide("https://dev.azure.com/FabrikamStudio/proj").0, "Client");
        assert_eq!(decide("https://dev.azure.com/someoneelse").0, "Firefox (fallback)");
    }

    #[test]
    fn host_wildcards() {
        assert_eq!(decide("https://handbook.contoso.com/x").0, "Work");
        assert_eq!(decide("https://contoso.sharepoint.com/").0, "Work");
        assert_eq!(decide("https://fabrikam.com").0, "Work");
        assert_eq!(decide("https://docs.fabrikam.com/html/").0, "Work");
        assert_eq!(decide("https://notfabrikam.com").0, "Firefox (fallback)");
    }

    #[test]
    fn most_specific_rule_wins_over_earlier_broad_rule() {
        let text = format!("{SAMPLE}\n[Firefox -> firefox]\ndocs.contoso.com\n");
        let decision = parse(&text).unwrap().decide("https://docs.contoso.com/page");
        assert_eq!(decision.label, "Firefox");
        assert_eq!(
            decision.outranked_matches,
            [RuleMatch { section_label: "Work".into(), pattern: "*contoso*".into() }]
        );
    }

    #[test]
    fn non_http_links_use_fallback() {
        assert_eq!(decide("mailto:a@contoso.com").0, "Firefox (fallback)");
    }

    #[test]
    fn reports_line_numbers_for_mistakes() {
        let error = parse("dev.azure.com").unwrap_err();
        assert!(error.starts_with("line 1:"), "{error}");
        let error = parse("[Work -> edge]").unwrap_err();
        assert!(error.contains("unknown browser"), "{error}");
    }

    #[test]
    fn fallback_destination_offered_when_it_has_no_section() {
        let destinations = parse(SAMPLE).unwrap().destinations();
        let labels: Vec<_> = destinations.iter().map(|d| d.label.as_str()).collect();
        assert_eq!(labels, ["Work", "Client", "Firefox (fallback)"]);
    }
}
