//! Secret scanner: pattern rules + high-entropy detection.
//!
//! Findings never carry the full secret. Only a masked preview leaves this
//! module, so a secret is never echoed back to the terminal or to Claude.

use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Stable rule id, e.g. `aws-access-key-id`.
    pub rule: &'static str,
    /// Masked preview, e.g. `AKIA…(20)`.
    pub preview: String,
    /// Byte offset of the match in the scanned text.
    pub start: usize,
    pub end: usize,
}

struct Rule {
    id: &'static str,
    re: Regex,
    /// Capture group holding the secret (0 = whole match).
    group: usize,
}

fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let r = |id: &'static str, pat: &str, group: usize| Rule {
            id,
            re: Regex::new(pat).expect("built-in rule must compile"),
            group,
        };
        // Order matters: more specific rules first. Overlapping matches from
        // later rules are dropped.
        vec![
            r(
                "private-key",
                r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----",
                0,
            ),
            r(
                "aws-access-key-id",
                r"\b(?:AKIA|ASIA|ABIA|ACCA)[0-9A-Z]{16}\b",
                0,
            ),
            r(
                "github-token",
                r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{36,}\b",
                0,
            ),
            r(
                "github-fine-grained-pat",
                r"\bgithub_pat_[A-Za-z0-9_]{60,}\b",
                0,
            ),
            r("gitlab-token", r"\bglpat-[A-Za-z0-9_\-]{20,}\b", 0),
            r("anthropic-api-key", r"\bsk-ant-[A-Za-z0-9_\-]{20,}", 0),
            r(
                "openai-api-key",
                r"\bsk-(?:proj-|svcacct-|admin-)?[A-Za-z0-9_\-]{20,}",
                0,
            ),
            r(
                "stripe-key",
                r"\b(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{16,}\b",
                0,
            ),
            r("slack-token", r"\bxox[abposr]-[A-Za-z0-9\-]{10,}", 0),
            r(
                "slack-webhook",
                r"https://hooks\.slack\.com/services/[A-Za-z0-9/_\-]{20,}",
                0,
            ),
            r("google-api-key", r"\bAIza[0-9A-Za-z_\-]{35}\b", 0),
            r("npm-token", r"\bnpm_[A-Za-z0-9]{36}\b", 0),
            r(
                "sendgrid-api-key",
                r"\bSG\.[A-Za-z0-9_\-]{22}\.[A-Za-z0-9_\-]{43}\b",
                0,
            ),
            r(
                "jwt",
                r"\beyJ[A-Za-z0-9_\-]{10,}\.eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}",
                0,
            ),
            r(
                "connection-string-password",
                r"\b[a-z][a-z0-9+.\-]*://[^\s:/@]+:([^\s@/]{6,})@[^\s]+",
                1,
            ),
        ]
    })
}

fn token_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[A-Za-z0-9+/=_\-]{32,}").unwrap())
}

fn uuid_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$")
            .unwrap()
    })
}

/// Shannon entropy in bits per character.
pub fn entropy(s: &str) -> f64 {
    let mut counts = [0usize; 256];
    let bytes = s.as_bytes();
    for &b in bytes {
        counts[b as usize] += 1;
    }
    let len = bytes.len() as f64;
    counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / len;
            -p * p.log2()
        })
        .sum()
}

/// High-entropy tokens that are known to be harmless (hashes, UUIDs, paths).
fn is_known_safe(token: &str, preceding: &str) -> bool {
    if preceding.ends_with("base64,") {
        return true; // data: URIs (inline images, fonts)
    }
    if ["sha256-", "sha384-", "sha512-"]
        .iter()
        .any(|p| token.starts_with(p))
    {
        return true; // Subresource Integrity hashes
    }
    if token.chars().all(|c| c.is_ascii_hexdigit()) {
        return true; // git SHAs, checksums
    }
    if uuid_re().is_match(token) {
        return true;
    }
    if token.contains('/')
        && token.split('/').all(|p| {
            p.chars()
                .all(|c| c.is_ascii_lowercase() || c == '-' || c == '_' || c == '.')
        })
    {
        return true; // path-like
    }
    false
}

fn looks_random(token: &str) -> bool {
    let has_upper = token.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = token.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = token.chars().any(|c| c.is_ascii_digit());
    has_upper && has_lower && has_digit && entropy(token) >= 4.3
}

pub fn mask(secret: &str) -> String {
    let prefix: String = secret.chars().take(4).collect();
    format!("{prefix}…({})", secret.chars().count())
}

fn overlaps(findings: &[Finding], start: usize, end: usize) -> bool {
    findings.iter().any(|f| start < f.end && f.start < end)
}

/// Scan text and return findings sorted by position.
pub fn scan(text: &str) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();

    for rule in rules() {
        for caps in rule.re.captures_iter(text) {
            let Some(m) = caps.get(rule.group) else {
                continue;
            };
            if overlaps(&findings, m.start(), m.end()) {
                continue;
            }
            findings.push(Finding {
                rule: rule.id,
                preview: mask(m.as_str()),
                start: m.start(),
                end: m.end(),
            });
        }
    }

    for m in token_re().find_iter(text) {
        let token = m.as_str();
        let mut from = m.start().saturating_sub(16);
        while !text.is_char_boundary(from) {
            from -= 1; // never slice inside a multi-byte character (e.g. Turkish ş, ğ)
        }
        let preceding = &text[from..m.start()];
        if overlaps(&findings, m.start(), m.end()) || is_known_safe(token, preceding) {
            continue;
        }
        if looks_random(token) {
            findings.push(Finding {
                rule: "high-entropy-string",
                preview: mask(token),
                start: m.start(),
                end: m.end(),
            });
        }
    }

    findings.sort_by_key(|f| f.start);
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test secrets are assembled at runtime so that this source file does not
    // itself contain anything that looks like a real credential (GitHub push
    // protection and other scanners would flag it).
    fn j(parts: &[&str]) -> String {
        parts.concat()
    }

    fn rules_of(text: &str) -> Vec<&'static str> {
        scan(text).into_iter().map(|f| f.rule).collect()
    }

    #[test]
    fn detects_aws_key() {
        let t = format!("key is {}", j(&["AKIA", "IOSFODNN7", "EXAMPLE"]));
        assert_eq!(rules_of(&t), vec!["aws-access-key-id"]);
    }

    #[test]
    fn detects_github_token() {
        let t = j(&["ghp_", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8"]);
        assert_eq!(rules_of(&t), vec!["github-token"]);
    }

    #[test]
    fn anthropic_wins_over_openai() {
        let t = j(&["sk-", "ant-", "api03-abcdefghijKLMNOPQRST1234567890"]);
        assert_eq!(rules_of(&t), vec!["anthropic-api-key"]);
    }

    #[test]
    fn detects_stripe_key() {
        let t = j(&["sk_", "live_", "4eC39HqLyjWDarjtT1zdp7dc"]);
        assert_eq!(rules_of(&t), vec!["stripe-key"]);
    }

    #[test]
    fn detects_private_key_header() {
        let t = j(&["-----BEGIN ", "RSA PRIVATE", " KEY-----\nMIIE..."]);
        assert_eq!(rules_of(&t), vec!["private-key"]);
    }

    #[test]
    fn detects_jwt() {
        let t = j(&[
            "eyJ",
            "hbGciOiJIUzI1NiJ9.eyJ",
            "zdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
        ]);
        assert_eq!(rules_of(&t), vec!["jwt"]);
    }

    #[test]
    fn detects_password_in_connection_string() {
        let t = j(&["postgres://app:", "Sup3rS3cretPw", "@db.internal:5432/app"]);
        assert_eq!(rules_of(&t), vec!["connection-string-password"]);
    }

    #[test]
    fn detects_unknown_high_entropy_token() {
        let t = j(&["token: ", "Zk8qL2mX9vR4tB7nW1pY6sD3hJ0cF5gA"]);
        assert_eq!(rules_of(&t), vec!["high-entropy-string"]);
    }

    #[test]
    fn ignores_hashes_uuids_and_prose() {
        let t = "commit 3f786850e387550fdab836ed7e6dc881de23001b \
                 id 123e4567-e89b-12d3-a456-426614174000 \
                 please refactor the authentication middleware";
        assert!(scan(t).is_empty());
    }

    #[test]
    fn ignores_data_uris_and_sri_hashes() {
        let t = "<img src=\"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk\"> \
                 integrity=\"sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU=\"";
        assert!(scan(t).is_empty());
    }

    #[test]
    fn multibyte_text_before_token_does_not_panic() {
        let t = j(&["şifreğüşçöıİşğ: ", "Zk8qL2mX9vR4tB7nW1pY6sD3hJ0cF5gA"]);
        assert_eq!(rules_of(&t), vec!["high-entropy-string"]);
    }

    #[test]
    fn preview_never_contains_full_secret() {
        let secret = j(&["AKIA", "IOSFODNN7", "EXAMPLE"]);
        let f = &scan(&secret)[0];
        assert!(!f.preview.contains(&secret));
        assert_eq!(f.preview, "AKIA…(20)");
    }
}
