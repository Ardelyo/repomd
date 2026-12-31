//! The output is meant to be pasted into a chat, so credentials must not travel with it.

use crate::discover::{extension, file_name};
use regex::Regex;
use std::sync::OnceLock;

/// Files whose whole purpose is to hold credentials.
pub fn is_sensitive_file(path: &str) -> bool {
    let name = file_name(path).to_lowercase();
    if ["example", "sample", "template", "dist"].iter().any(|w| name.ends_with(w)) {
        return false;
    }
    name == ".env"
        || name.starts_with(".env.")
        || matches!(
            name.as_str(),
            ".npmrc"
                | ".pypirc"
                | ".netrc"
                | ".htpasswd"
                | "credentials.json"
                | "secrets.json"
                | "secrets.yml"
                | "secrets.yaml"
                | "secrets.toml"
                | "id_rsa"
                | "id_dsa"
                | "id_ecdsa"
                | "id_ed25519"
        )
        || name.starts_with("service-account") && name.ends_with(".json")
        || matches!(extension(path).as_str(), "pem" | "key" | "p12" | "pfx" | "jks" | "keystore")
}

fn pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r"(?s)-----BEGIN [A-Z ]*PRIVATE KEY-----.*?-----END [A-Z ]*PRIVATE KEY-----",
            r"|\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
            r"|\bgh[pousr]_[A-Za-z0-9]{36,}",
            r"|\bgithub_pat_[A-Za-z0-9_]{60,}",
            r"|\bsk-[A-Za-z0-9_-]{32,}",
            r"|\b[sr]k_live_[A-Za-z0-9]{20,}",
            r"|\bxox[abprs]-[A-Za-z0-9-]{20,}",
            r"|\bAIza[A-Za-z0-9_-]{35}",
        ))
        .unwrap()
    })
}

/// Replaces well-known key formats and returns how many were found.
pub fn redact(content: String) -> (String, usize) {
    let found = pattern().find_iter(&content).count();
    if found == 0 {
        return (content, 0);
    }
    (pattern().replace_all(&content, "[secret removed by repomd]").into_owned(), found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_files_are_sensitive_but_their_templates_are_not() {
        assert!(is_sensitive_file(".env"));
        assert!(is_sensitive_file("web/.env.local"));
        assert!(is_sensitive_file("certs/server.pem"));
        assert!(!is_sensitive_file(".env.example"));
        assert!(!is_sensitive_file("src/environment.ts"));
    }

    #[test]
    fn known_key_formats_are_removed() {
        // Assembled at run time so this file never contains something that looks like a key.
        let key = format!("ghp_{}", "a1B2".repeat(9));
        let (text, n) = redact(format!("token = \"{key}\"\nname = \"ok\""));
        assert_eq!(n, 1);
        assert!(!text.contains(&key));
        assert!(text.contains("name = \"ok\""));
    }

    #[test]
    fn ordinary_code_is_untouched() {
        let code = "let sk_live = task-list; // sk-short".to_string();
        assert_eq!(redact(code.clone()), (code, 0));
    }
}
