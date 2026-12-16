//! Explains where a link went and why, as plain text for the debug window and `--test`.

use crate::config::Decision;
use crate::url_match;

/// The browser on the first line, then one line per reason.
pub fn explain(url: &str, decision: &Decision) -> Vec<String> {
    let Some(pattern) = &decision.matched_pattern else {
        let reason = if url_match::parse_url(url).is_none() {
            "not an http(s) link, so it uses the fallback"
        } else {
            "no rule matched, so it uses the fallback"
        };
        return vec![format!("-> {}", decision.label), reason.to_string()];
    };

    let matching_rule_count = decision.outranked_matches.len() + 1;
    let winning_rule = format!("rule `{pattern}` in [{}]", decision.label);
    let reason = if matching_rule_count == 1 {
        format!("matched {winning_rule}")
    } else {
        format!("matched {winning_rule}, the most specific of {matching_rule_count} matching rules")
    };

    let mut lines = vec![format!("-> {} ({})", decision.label, decision.target), reason];
    for other in &decision.outranked_matches {
        lines.push(format!("also matched `{}` in [{}]", other.pattern, other.section_label));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    const RULES: &str = "fallback = firefox\n[Work -> chrome: Default]\n*contoso*\n[Personal -> firefox]\ndocs.contoso.com\n";

    fn explain_url(url: &str) -> Vec<String> {
        explain(url, &config::parse(RULES).unwrap().decide(url))
    }

    #[test]
    fn names_the_winning_rule_and_the_ones_it_beat() {
        assert_eq!(
            explain_url("https://docs.contoso.com/x"),
            [
                "-> Personal (firefox)",
                "matched rule `docs.contoso.com` in [Personal], the most specific of 2 matching rules",
                "also matched `*contoso*` in [Work]",
            ]
        );
    }

    #[test]
    fn single_match() {
        assert_eq!(explain_url("https://contoso.com")[1], "matched rule `*contoso*` in [Work]");
    }

    #[test]
    fn explains_the_fallback() {
        assert_eq!(explain_url("https://example.com"), ["-> Firefox (fallback)", "no rule matched, so it uses the fallback"]);
        assert_eq!(explain_url("mailto:a@b.com")[1], "not an http(s) link, so it uses the fallback");
    }
}
