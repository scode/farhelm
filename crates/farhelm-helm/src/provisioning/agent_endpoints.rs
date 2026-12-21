//! Compose private launch credentials and merge the small set of settings Farhelm manages.
//!
//! These functions return bytes only. The backend writes them through stdin,
//! never argv. Parse errors report the kind and location only (R-JS8RW).
//! The parser's message can quote a token even when we omit the source line.

use crate::environment::recipes::ResolvedEndpoint;
use farhelm_common::recipe_credentials::{
    CODEX_ENDPOINT_TOKEN_ENV, CodexEndpoint, RecipeCredentials,
};
use serde_json::{Map, Value};

/// Claude Code asks for sign-in with an empty token, even against a local server. The
/// placeholder is public and the server has to ignore it (R-ZCNA5, R-K9KZ9).
pub const CLAUDE_TOKENLESS_AUTH_TOKEN: &str = "farhelm-tokenless";

/// Compose Claude's part of a new snapshot: the API endpoint's keys, or nothing for None. The snapshot is complete,
/// so a host whose earlier snapshot carried other Claude keys (such as a `CLAUDE_CODE_OAUTH_TOKEN` from the removed
/// subscription mode) loses them with the next delivery.
pub(super) fn claude_environment(endpoint: Option<ResolvedEndpoint>) -> RecipeCredentials {
    let env = if let Some(endpoint) = endpoint {
        [
            ("ANTHROPIC_BASE_URL".into(), endpoint.base_url),
            (
                "ANTHROPIC_AUTH_TOKEN".into(),
                endpoint
                    .token
                    .unwrap_or_else(|| CLAUDE_TOKENLESS_AUTH_TOKEN.into()),
            ),
        ]
        .into()
    } else {
        Default::default()
    };
    RecipeCredentials {
        env,
        ..RecipeCredentials::default()
    }
}

/// Add Codex to the shared snapshot. Tokenless endpoints only need the descriptor, which is the part allowed in
/// launch arguments.
pub(super) fn add_codex_endpoint(
    credentials: &mut RecipeCredentials,
    endpoint: Option<ResolvedEndpoint>,
) {
    let Some(endpoint) = endpoint else {
        return;
    };
    credentials.codex_endpoint = Some(CodexEndpoint {
        base_url: endpoint.base_url,
        has_token: endpoint.token.is_some(),
    });
    if let Some(token) = endpoint.token {
        credentials
            .env
            .insert(CODEX_ENDPOINT_TOKEN_ENV.into(), token);
    }
}

/// Skip Claude's first-run walkthrough on recipe hosts. Home trust is seeded
/// only for a disposable host, where its scope includes child checkouts.
/// Image settings and user decisions take precedence, including explicit false values.
pub(super) fn seed_claude_onboarding(
    bytes: Option<&[u8]>,
    trusted_home: Option<&str>,
) -> Result<Option<Vec<u8>>, String> {
    let mut config: Map<String, Value> = match bytes {
        Some(bytes) => claude_document(bytes, "~/.claude.json")?,
        None => Map::new(),
    };
    let mut changed = false;
    if !config.contains_key("hasCompletedOnboarding") {
        config.insert("hasCompletedOnboarding".into(), Value::Bool(true));
        changed = true;
    }
    if let Some(home) = trusted_home {
        let projects = config
            .entry("projects")
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or("the projects in ~/.claude.json must be an object")?;
        let project = projects
            .entry(home)
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or("the home project in ~/.claude.json must be an object")?;
        if !project.contains_key("hasTrustDialogAccepted") {
            project.insert("hasTrustDialogAccepted".into(), Value::Bool(true));
            changed = true;
        }
    }
    changed
        .then(|| {
            serde_json::to_vec_pretty(&config).map_err(|_| "could not encode ~/.claude.json".into())
        })
        .transpose()
}

/// Remove the three keys an earlier Farhelm could write. Callers establish
/// that Farhelm previously managed this file. A clean file keeps its exact
/// bytes, and malformed input stays untouched.
///
/// `CLAUDE_CODE_OAUTH_TOKEN` stays on the list although Farhelm no longer
/// delivers subscription logins: a host stamped by an older Farhelm can still
/// hold one in `~/.claude/settings.json`, and this one-time legacy cleanup
/// (R-3TB7V) is what removes it.
pub(super) fn clear_claude(bytes: Option<&[u8]>) -> Result<Option<Vec<u8>>, String> {
    let Some(bytes) = bytes else { return Ok(None) };
    let mut value = claude_document(bytes, "~/.claude/settings.json")?;
    let Some(env) = value.get_mut("env") else {
        return Ok(None);
    };
    let env = env
        .as_object_mut()
        .ok_or_else(|| "the env in ~/.claude/settings.json must be an object".to_string())?;
    let mut changed = false;
    for key in [
        "ANTHROPIC_BASE_URL",
        "ANTHROPIC_AUTH_TOKEN",
        "CLAUDE_CODE_OAUTH_TOKEN",
    ] {
        changed |= env.remove(key).is_some();
    }
    changed
        .then(|| {
            serde_json::to_vec_pretty(&value)
                .map_err(|_| "could not encode Claude Code's settings".into())
        })
        .transpose()
}

/// Both Claude files require an object. Deserialize that shape directly so
/// even a wrong top-level type gets a location without displaying its value.
fn claude_document(bytes: &[u8], path: &str) -> Result<Map<String, Value>, String> {
    use serde_json::error::Category;
    serde_json::from_slice(bytes).map_err(|error| {
        let kind = match error.classify() {
            Category::Syntax => "JSON syntax error",
            Category::Data => "expected a JSON object",
            Category::Eof => "unexpected end of JSON",
            Category::Io => "JSON read error",
        };
        format!(
            "{path}: {kind} at line {}, column {}",
            error.line(),
            error.column().max(1)
        )
    })
}

/// Retire the bearer and provider selection from a Farhelm-stamped file before the first launch-time override.
/// The provider table and other settings remain user-owned.
/// Already clean or absent files require no write, preserving their exact bytes.
pub(super) fn clear_codex(bytes: Option<&[u8]>) -> Result<Option<Vec<u8>>, String> {
    let mut doc = codex_document(bytes)?;
    let mut changed = false;
    let mut comments = String::new();
    if doc.get("model_provider").and_then(toml_edit::Item::as_str) == Some("farhelm") {
        changed |= remove_codex_key(doc.as_table_mut(), "model_provider", &mut comments);
    }
    if let Some(providers) = doc.get_mut("model_providers") {
        let providers = providers
            .as_table_like_mut()
            .ok_or("model_providers in ~/.codex/config.toml must be a table")?;
        if let Some(provider) = providers.get_mut("farhelm") {
            let provider = provider
                .as_table_like_mut()
                .ok_or("the farhelm provider in ~/.codex/config.toml must be a table")?;
            changed |= remove_codex_key(provider, "experimental_bearer_token", &mut comments);
        }
    }
    if !comments.is_empty() {
        // Removed entries own their comments in toml_edit. Retain them at the
        // document's end, including when no neighbouring key survives cleanup.
        comments.push_str(doc.trailing().as_str().unwrap_or_default());
        doc.set_trailing(comments);
    }
    Ok(changed.then(|| doc.to_string().into_bytes()))
}

/// Extract comment decoration before removing an owned setting. Its value is
/// never rendered or copied; inline and leading comments survive independently.
fn remove_codex_key(
    table: &mut dyn toml_edit::TableLike,
    key: &str,
    comments: &mut String,
) -> bool {
    if let Some(prefix) = table
        .key(key)
        .and_then(|key| key.leaf_decor().prefix())
        .and_then(|raw| raw.as_str())
    {
        comments.push_str(prefix);
        if !prefix.is_empty() && !prefix.ends_with('\n') {
            comments.push('\n');
        }
    }
    if let Some(suffix) = table
        .get(key)
        .and_then(toml_edit::Item::as_value)
        .and_then(|value| value.decor().suffix())
        .and_then(|raw| raw.as_str())
        && suffix.trim_start().starts_with('#')
    {
        comments.push_str(suffix);
        comments.push('\n');
    }
    table.remove(key).is_some()
}

/// TOML spans count bytes. Count characters on the affected line so a
/// non-ASCII key before the error does not shift the displayed column.
fn codex_error(kind: &str, prefix: &str) -> String {
    let line = prefix.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .chars()
        .count()
        + 1;
    format!("~/.codex/config.toml: {kind} at line {line}, column {column}")
}

/// Only take the location from toml_edit. Even the short message can
/// include keys or values from the file.
fn codex_document(bytes: Option<&[u8]>) -> Result<toml_edit::DocumentMut, String> {
    let bytes = bytes.unwrap_or_default();
    let text = std::str::from_utf8(bytes).map_err(|error| {
        codex_error(
            "invalid UTF-8",
            std::str::from_utf8(&bytes[..error.valid_up_to()]).expect("valid UTF-8 prefix"),
        )
    })?;
    text.parse()
        .map_err(|error: toml_edit::TomlError| match error.span() {
            Some(span) => codex_error(
                "TOML syntax error",
                &text[..text.floor_char_boundary(span.start)],
            ),
            None => "~/.codex/config.toml: TOML syntax error".into(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A location lets the user fix the document without exposing even
    /// the offending line, which may contain an old credential.
    #[test]
    fn malformed_settings_report_only_the_kind_and_location() {
        let json = b"{\n\"private-token\":!}";
        for message in [
            clear_claude(Some(json)).unwrap_err(),
            seed_claude_onboarding(Some(json), None).unwrap_err(),
        ] {
            assert!(
                message.ends_with("JSON syntax error at line 2, column 17"),
                "{message}"
            );
            assert!(!message.contains("private-token"));
        }
        assert_eq!(
            clear_codex(Some(b"# comment\nkey = !private-token")).unwrap_err(),
            "~/.codex/config.toml: TOML syntax error at line 2, column 7"
        );
        assert_eq!(
            clear_codex(Some(b"# comment\n# \xc3\xa9\xffprivate-token")).unwrap_err(),
            "~/.codex/config.toml: invalid UTF-8 at line 2, column 4"
        );
    }

    /// A stamped cleanup removes precisely the old recipe keys. Preserve
    /// unrelated configuration and avoid creating a file for absent settings.
    #[test]
    fn claude_cleanup_preserves_unrelated_and_absent_settings() {
        let original = br#"{"apiKeyHelper":"image-helper","permissions":{"allow":["Read"]},"theme":"dark","env":{"KEEP":"yes","ANTHROPIC_BASE_URL":"https://old.test","ANTHROPIC_AUTH_TOKEN":"fictional-old","CLAUDE_CODE_OAUTH_TOKEN":"fictional-login","ANTHROPIC_CUSTOM_HEADERS":"image-header","ANTHROPIC_API_KEY":"image-key"}}"#;
        let cleared = clear_claude(Some(original)).unwrap().unwrap();
        let value: serde_json::Value = serde_json::from_slice(&cleared).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "apiKeyHelper":"image-helper",
                "permissions":{"allow":["Read"]},
                "theme":"dark",
                "env":{"KEEP":"yes","ANTHROPIC_CUSTOM_HEADERS":"image-header","ANTHROPIC_API_KEY":"image-key"}
            })
        );
        assert!(clear_claude(Some(&cleared)).unwrap().is_none());
        assert!(clear_claude(None).unwrap().is_none());
        assert!(
            clear_claude(Some(br#"{"theme":"dark"}"#))
                .unwrap()
                .is_none()
        );
        for invalid in [
            b"[]".as_slice(),
            br#"{"env":[]}"#,
            b"fictional-private invalid",
        ] {
            assert!(
                !clear_claude(Some(invalid))
                    .unwrap_err()
                    .contains("fictional-private")
            );
        }
    }

    /// Each mode writes a complete snapshot, so a new launch cannot inherit
    /// variables from an earlier delivery mode through the managed file.
    /// Specified: API endpoint mode yields exactly the base URL and auth token
    /// keys (the public placeholder when no token is selected), and None yields no keys.
    #[test]
    fn claude_environment_carries_only_the_selected_mode() {
        for token in [Some("fictional-new"), None] {
            let endpoint = ResolvedEndpoint {
                base_url: "https://new.test".into(),
                token: token.map(str::to_owned),
                revision: None,
                incarnation: None,
            };
            let env = claude_environment(Some(endpoint));
            assert_eq!(
                env.env,
                [
                    ("ANTHROPIC_BASE_URL".into(), "https://new.test".into()),
                    (
                        "ANTHROPIC_AUTH_TOKEN".into(),
                        token.unwrap_or("farhelm-tokenless").into()
                    ),
                ]
                .into()
            );
        }
        assert!(claude_environment(None).env.is_empty());
    }

    /// Cleanup removes only the owned selection and bearer token. It must not
    /// delete a provider table a user has extended or rewrite clean files.
    #[test]
    fn codex_cleanup_keeps_provider_tables_and_unrelated_settings() {
        let text = b"# keep\nmodel_provider = 'farhelm'\nmodel = 'personal'\n[model_providers.farhelm]\nexperimental_bearer_token = 'fictional-private'\nbase_url = 'https://endpoint.test'\ncustom = true\n";
        let cleared = clear_codex(Some(text)).unwrap().unwrap();
        let text = String::from_utf8(cleared).unwrap();
        assert!(text.contains("# keep") && !text.contains("fictional-private"));
        let doc: toml_edit::DocumentMut = text.parse().unwrap();
        assert!(!doc.contains_key("model_provider"));
        assert_eq!(doc["model"].as_str(), Some("personal"));
        assert_eq!(
            doc["model_providers"]["farhelm"]["custom"].as_bool(),
            Some(true)
        );
        assert_eq!(
            doc["model_providers"]["farhelm"]["base_url"].as_str(),
            Some("https://endpoint.test")
        );
        assert!(clear_codex(Some(text.as_bytes())).unwrap().is_none());
        assert!(clear_codex(None).unwrap().is_none());
        assert!(
            clear_codex(Some(b"model_provider = 'personal'\n# untouched\n"))
                .unwrap()
                .is_none()
        );
    }

    /// A tokenless Codex endpoint still has a descriptor and can coexist with Claude's own settings.
    #[test]
    fn codex_endpoint_coexists_with_claude_in_a_single_snapshot() {
        for token in [None, Some("fictional-codex")] {
            let mut credentials = claude_environment(Some(ResolvedEndpoint {
                base_url: "https://claude.test".into(),
                token: Some("fictional-claude".into()),
                revision: None,
                incarnation: None,
            }));
            add_codex_endpoint(
                &mut credentials,
                Some(ResolvedEndpoint {
                    base_url: "https://new.test/v1".into(),
                    token: token.map(str::to_owned),
                    revision: None,
                    incarnation: None,
                }),
            );
            let descriptor = credentials.codex_endpoint.unwrap();
            assert_eq!(descriptor.base_url, "https://new.test/v1");
            assert_eq!(descriptor.has_token, token.is_some());
            assert_eq!(credentials.env["ANTHROPIC_AUTH_TOKEN"], "fictional-claude");
            assert_eq!(
                credentials
                    .env
                    .get(CODEX_ENDPOINT_TOKEN_ENV)
                    .map(String::as_str),
                token
            );
        }
    }

    /// Malformed or incompatible user files stay untouched, and refusal text
    /// must not repeat the token a parser may have encountered.
    #[test]
    fn incompatible_codex_documents_fail_without_echoing_contents() {
        for bytes in [b"model_providers = false".as_slice(), b"secret invalid"] {
            assert!(!clear_codex(Some(bytes)).unwrap_err().contains("secret"));
        }
        assert!(
            clear_codex(Some(b"[model_providers]\nfarhelm = 'secret'\n"))
                .unwrap_err()
                .contains("must be a table")
        );
    }
}
