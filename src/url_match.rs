//! Splits links into host and path, and matches them against rule patterns.

/// The parts of a link that rules look at, lowercased.
#[derive(Debug, PartialEq)]
pub struct UrlParts {
    pub host: String,
    /// Everything after the host: path, query and fragment.
    pub rest: String,
}

/// A rule line such as `*.example.com` or `dev.azure.com/my-org`.
#[derive(Debug, Clone)]
pub struct Pattern {
    text: String,
    host_glob: String,
    path_prefix: String,
}

/// Returns None for anything that isn't an http(s) link.
pub fn parse_url(url: &str) -> Option<UrlParts> {
    let url = url.trim();
    let after_scheme = strip_prefix_ignore_case(url, "https://").or_else(|| strip_prefix_ignore_case(url, "http://"))?;

    // Browsers treat `\` like `/` in http links, so it also ends the host.
    let authority_end = after_scheme.find(['/', '\\', '?', '#']).unwrap_or(after_scheme.len());
    let (authority, rest) = after_scheme.split_at(authority_end);

    let host = host_from_authority(authority);
    if host.is_empty() {
        return None;
    }
    Some(UrlParts { host, rest: rest.replace('\\', "/").to_ascii_lowercase() })
}

/// Drops `user:pass@` and `:port`, so `https://contoso.com@evil.com` reads as evil.com.
fn host_from_authority(authority: &str) -> String {
    let without_userinfo = authority.rsplit('@').next().unwrap_or("");
    let without_port = if without_userinfo.starts_with('[') {
        without_userinfo.split(']').next().map(|h| format!("{h}]")).unwrap_or_default()
    } else {
        without_userinfo.split(':').next().unwrap_or("").to_string()
    };
    without_port.trim_end_matches('.').to_ascii_lowercase()
}

impl Pattern {
    pub fn parse(text: &str) -> Result<Pattern, String> {
        let normalized = normalize_pattern_text(text);
        let (host_glob, path_prefix) = match normalized.find('/') {
            Some(slash) => (normalized[..slash].to_string(), normalized[slash..].to_string()),
            None => (normalized.clone(), String::new()),
        };

        let has_valid_host = !host_glob.is_empty() && host_glob.chars().all(is_host_glob_char);
        if !has_valid_host {
            return Err(format!("`{text}` isn't a valid pattern; use a host like example.com or *.example.com"));
        }
        Ok(Pattern { text: normalized, host_glob, path_prefix })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Longer literal patterns are more specific, so `docs.example.com` beats `*example*`.
    pub fn specificity(&self) -> usize {
        self.text.chars().filter(|&c| c != '*').count()
    }

    pub fn matches(&self, url: &UrlParts) -> bool {
        self.host_matches(&url.host) && self.path_matches(&url.rest)
    }

    fn host_matches(&self, host: &str) -> bool {
        // `*.example.com` should also cover example.com itself.
        let is_apex_of_subdomain_glob = self.host_glob.strip_prefix("*.") == Some(host);
        is_apex_of_subdomain_glob || glob_match(&self.host_glob, host)
    }

    fn path_matches(&self, rest: &str) -> bool {
        if self.path_prefix.is_empty() {
            return true;
        }
        let Some(after_prefix) = rest.strip_prefix(self.path_prefix.as_str()) else {
            return false;
        };

        // `/org` must not match `/organization`.
        let prefix_ends_segment = self.path_prefix.ends_with('/');
        let next_char_ends_segment = after_prefix.is_empty() || after_prefix.starts_with(['/', '?', '#']);
        prefix_ends_segment || next_char_ends_segment
    }
}

/// Accepts patterns pasted as full links, e.g. `https://Portal.Azure.com/`.
fn normalize_pattern_text(text: &str) -> String {
    let text = text.trim();
    let without_scheme = strip_prefix_ignore_case(text, "https://")
        .or_else(|| strip_prefix_ignore_case(text, "http://"))
        .unwrap_or(text);
    without_scheme.trim_end_matches('/').to_ascii_lowercase()
}

fn is_host_glob_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '*' | '_' | '[' | ']' | ':')
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix).then(|| &text[prefix.len()..])
}

/// `*` matches any run of characters, including dots.
fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern = pattern.as_bytes();
    let text = text.as_bytes();
    let (mut p, mut t) = (0, 0);
    let mut last_star: Option<(usize, usize)> = None;

    while t < text.len() {
        if p < pattern.len() && pattern[p] == b'*' {
            last_star = Some((p, t));
            p += 1;
        } else if p < pattern.len() && pattern[p] == text[t] {
            p += 1;
            t += 1;
        } else if let Some((star_p, star_t)) = last_star {
            // Let the last `*` swallow one more character and retry.
            p = star_p + 1;
            t = star_t + 1;
            last_star = Some((star_p, star_t + 1));
        } else {
            return false;
        }
    }

    pattern[p..].iter().all(|&c| c == b'*')
}

/// The patterns the tray offers for a link: host plus first path segment, then host alone.
pub fn suggested_patterns(url: &str) -> Vec<String> {
    let Some(parts) = parse_url(url) else {
        return Vec::new();
    };

    let first_segment = parts
        .rest
        .trim_start_matches('/')
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");

    let mut suggestions = Vec::new();
    if !first_segment.is_empty() {
        suggestions.push(format!("{}/{first_segment}", parts.host));
    }
    suggestions.push(parts.host);
    suggestions
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches(pattern: &str, url: &str) -> bool {
        Pattern::parse(pattern).unwrap().matches(&parse_url(url).unwrap())
    }

    #[test]
    fn parses_host_and_rest() {
        let parts = parse_url("HTTPS://User:pw@Dev.Azure.com:443/Org/x?q=1#f").unwrap();
        assert_eq!(parts, UrlParts { host: "dev.azure.com".into(), rest: "/org/x?q=1#f".into() });
        assert_eq!(parse_url("https://example.com.").unwrap().host, "example.com");
        assert_eq!(parse_url("ftp://example.com"), None);
        assert_eq!(parse_url("https://"), None);
    }

    #[test]
    fn userinfo_and_backslash_tricks_use_real_host() {
        assert!(!matches("*contoso*", "https://contoso.com@evil.com/"));
        assert!(!matches("*contoso*", r"https://evil.com\@contoso.com/"));
    }

    #[test]
    fn exact_host() {
        assert!(matches("portal.azure.com", "https://portal.azure.com/#home"));
        assert!(!matches("portal.azure.com", "https://x.portal.azure.com/"));
    }

    #[test]
    fn subdomain_glob_includes_apex() {
        assert!(matches("*.fabrikam.com", "https://fabrikam.com/"));
        assert!(matches("*.fabrikam.com", "https://docs.fabrikam.com/"));
        assert!(!matches("*.fabrikam.com", "https://evilfabrikam.com/"));
    }

    #[test]
    fn contains_glob() {
        assert!(matches("*contoso*", "https://docs.contoso.com/"));
        assert!(matches("*contoso*", "https://contoso.sharepoint.com/sites/x"));
        assert!(!matches("*contoso*", "https://con-toso.com/"));
    }

    #[test]
    fn path_prefix_respects_segment_boundary() {
        assert!(matches("dev.azure.com/contoso", "https://dev.azure.com/contoso"));
        assert!(matches("dev.azure.com/contoso", "https://dev.azure.com/Contoso/P/_git"));
        assert!(matches("dev.azure.com/contoso", "https://dev.azure.com/contoso?x=1"));
        assert!(!matches("dev.azure.com/contoso", "https://dev.azure.com/contosox"));
    }

    #[test]
    fn pasted_links_work_as_patterns() {
        assert!(matches("https://Loop.Cloud.Microsoft/", "https://loop.cloud.microsoft/p/x"));
    }

    #[test]
    fn rejects_bad_patterns() {
        assert!(Pattern::parse("").is_err());
        assert!(Pattern::parse("exa mple.com").is_err());
    }

    #[test]
    fn suggests_org_then_host() {
        assert_eq!(
            suggested_patterns("https://dev.azure.com/FabrikamStudio/proj/_workitems"),
            ["dev.azure.com/fabrikamstudio", "dev.azure.com"]
        );
        assert_eq!(suggested_patterns("https://example.com/"), ["example.com"]);
        assert_eq!(suggested_patterns("https://example.com?q=1"), ["example.com"]);
    }

    #[test]
    fn glob_backtracking() {
        assert!(glob_match("*a*b*", "xxaxxbxx"));
        assert!(glob_match("a*", "a"));
        assert!(!glob_match("*a*b", "xxaxxbxc"));
    }
}
