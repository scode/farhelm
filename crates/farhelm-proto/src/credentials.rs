//! Named, write-only credentials owned by the helm.
//!
//! Requests may contain secrets; snapshots contain only identity, timestamps
//! and recipe references. Keeping the wire shapes separate prevents an ordinary
//! list or save response from accidentally serializing a stored credential.

use serde::{Deserialize, Serialize};

/// The consumer fixes a credential's interpretation for its entire lifetime.
/// Names are globally unique, so a recipe cannot silently start using another
/// kind when someone replaces a value under the same name.
///
/// There is deliberately no kind for a vendor OAuth token or consumer
/// subscription login (the former `claude_login` and `codex_login`; R-RCF9H),
/// and decoding either name fails rather than mapping to some other kind
/// (R-T1DS6).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CredentialKind {
    GithubToken,
    EndpointToken,
}

/// Saved metadata safe to return to any authenticated Settings client.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Credential {
    pub name: String,
    pub kind: CredentialKind,
    pub created_at: i64,
    pub updated_at: i64,
    /// Replacements advance this independently of timestamp resolution.
    pub revision: u64,
    /// Recipe names, rather than secret values or host configuration.
    pub used_by: Vec<String>,
    /// Display names (alias, else destination) of the ordinary SSH hosts whose
    /// own credential choices name this entry. Environment hosts never appear
    /// here: they use credentials through their recipe, which `used_by` names.
    ///
    /// Host names are untrusted text a client must render as such. Defaults
    /// to empty so the shape stays readable from a helm that predates host
    /// credentials; the GUI and helm ship together, so nothing older sends it.
    #[serde(default)]
    pub used_by_hosts: Vec<String>,
}

/// Create one fixed identity. No Debug implementation: the request is secret.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCredential {
    pub name: String,
    pub kind: CredentialKind,
    pub secret: String,
}

/// Replace only the value; absent or blank text keeps the saved credential.
/// Neither its name nor its consumer can be changed by a stale editor.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SaveCredential {
    pub secret: Option<String>,
}

/// A committed save may leave a host's previous value in place. Reasons carry
/// no submitted bytes or transport captures, and identify the affected host.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DeliveryFailure {
    pub host: String,
    pub reason: String,
}

/// Delivery failure does not undo the saved credential. Callers acknowledge
/// storage and display these failures separately instead of offering a retry
/// that would unnecessarily replace the value again.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SavedCredential {
    pub credential: Credential,
    pub delivery_failures: Vec<DeliveryFailure>,
}

/// Validate a replacement without returning any part of its contents in errors.
/// Surrounding whitespace is a copy/paste artifact and is removed before use.
///
/// Both kinds are single-line tokens today and share one check, but the match
/// stays exhaustive so a future kind with its own format has to decide here
/// rather than inheriting the token rules silently.
pub fn check_secret(kind: CredentialKind, secret: &str) -> Result<(), &'static str> {
    let secret = secret.trim();
    if secret.is_empty() {
        return Err("a credential value is required");
    }
    match kind {
        CredentialKind::GithubToken | CredentialKind::EndpointToken => {
            crate::tensorlake::recipes::check_token(secret)
        }
    }
}

/// Refuse a credential selection the helm will not store, whoever makes it.
///
/// One check for every consumer that selects named credentials (a recipe's
/// definition and an ordinary SSH host's own choices), so the two cannot
/// drift apart: each agent's API endpoint needs a well-formed base URL and, if
/// it names a token, a well-formed catalog name; a GitHub token selection
/// needs a well-formed catalog name. Whether the named entries exist and have
/// the right kind is the helm's transactional check, not this one.
///
/// Messages are fixed apart from the agent's name, so a refusal never echoes
/// a submitted URL or name. The order (Claude Code, Codex, GitHub) is the one
/// `check_recipe` used before this check was shared, so a recipe save still
/// reports the first problem in that order.
pub fn check_credential_selections(
    claude: Option<&crate::recipes::EndpointSave>,
    codex: Option<&crate::recipes::EndpointSave>,
    github_token_credential: Option<&str>,
) -> Result<(), String> {
    for (agent, endpoint) in [("Claude Code", claude), ("Codex", codex)] {
        let Some(endpoint) = endpoint else { continue };
        crate::recipes::check_base_url(&endpoint.base_url)
            .map_err(|reason| format!("{agent}: {reason}"))?;
        if let Some(name) = endpoint.token_credential.as_deref() {
            crate::recipes::check_recipe_name(name)
                .map_err(|_| format!("{agent}: select a valid endpoint credential name"))?;
        }
    }
    if let Some(name) = github_token_credential {
        crate::recipes::check_recipe_name(name)
            .map_err(|_| "select a valid GitHub credential name".to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Removed subscription-login kinds must not decode.
    ///
    /// Why it matters: a stale client or script that still sends one of the
    /// old kinds must get a clean refusal, not have the login stored under some
    /// other kind (which would put an OAuth token back in the catalog).
    /// Specified: decoding `"claude_login"` or `"codex_login"` as a
    /// [`CredentialKind`], alone or inside a [`CreateCredential`], is an error,
    /// while the two remaining kinds still decode.
    #[test]
    fn removed_login_kinds_do_not_decode() {
        assert!(
            serde_json::from_value::<CreateCredential>(
                serde_json::json!({"name": "work", "kind": "endpoint_token", "secret": "s"})
            )
            .is_ok(),
            "premise: the same create request decodes with a kept kind"
        );
        for kind in ["claude_login", "codex_login"] {
            assert!(
                serde_json::from_value::<CredentialKind>(serde_json::json!(kind)).is_err(),
                "{kind} decoded as a credential kind"
            );
            let create = serde_json::json!({"name": "work", "kind": kind, "secret": "s"});
            assert!(
                serde_json::from_value::<CreateCredential>(create).is_err(),
                "a {kind} create request decoded"
            );
        }
        assert_eq!(
            serde_json::from_value::<CredentialKind>(serde_json::json!("github_token")).unwrap(),
            CredentialKind::GithubToken
        );
        assert_eq!(
            serde_json::from_value::<CredentialKind>(serde_json::json!("endpoint_token")).unwrap(),
            CredentialKind::EndpointToken
        );
    }
}
