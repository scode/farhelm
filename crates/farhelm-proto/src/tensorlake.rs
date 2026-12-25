//! The helm's Tensorlake account settings as the UI reads and writes them.
//!
//! Tensorlake sandboxes are hosts Farhelm creates and manages through
//! Tensorlake's REST API, with an API key the user pastes into Settings. The
//! key follows the ntfy token's write-only rule: the read shape carries only
//! whether one is saved, so a client can replace or clear the key without
//! ever reading it back.
//!
//! The same reply also carries the two per-helm facts the section shows: the
//! helm tag that prefixes the names of sandboxes this helm creates, and the
//! ssh key Farhelm generated for reaching them, with the one-time `tl`
//! command that registers it. An API key cannot register ssh keys, so Farhelm
//! cannot do that step itself, and cannot check that it was done.

/// Recipes: the named descriptions Farhelm creates sandboxes from (see the
/// module's own docs).
pub mod recipes;

use serde::{Deserialize, Serialize};

/// The non-secret snapshot returned after loading or saving the settings.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Settings {
    /// Whether an API key is saved. The key itself never leaves the helm.
    pub api_key_set: bool,
    /// Whether adding a Tensorlake host skips its billing confirmation. Off by
    /// default, and separate from the general "set up new hosts without
    /// asking" preference, which never covers creating a sandbox.
    pub create_without_asking: bool,
    /// A short lowercase alphanumeric tag, stable for this helm, that the
    /// names of the sandboxes it creates carry. It tells this helm's
    /// sandboxes apart from another helm's on the same Tensorlake account.
    pub helm_tag: String,
    /// Farhelm's own ssh key for Tensorlake sandboxes.
    pub ssh_key: SshKeyStatus,
}

/// Farhelm's Tensorlake ssh key, or why the helm has none to show.
///
/// Reading the settings never creates the key; the user asks for it with a
/// separate request (`POST /api/tensorlake/ssh-key`). A key that exists but
/// cannot be read is a state the section shows, never a failed read of the
/// rest of the settings.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SshKeyStatus {
    /// The key exists in the helm's state directory.
    Ready {
        /// The public key line, as `ssh-keygen` wrote it.
        public_key: String,
        /// The public key file's absolute path on the helm's machine.
        public_key_path: String,
        /// The name the registration command gives the key in Tensorlake.
        name: String,
        /// The one-time command that registers the key with the user's
        /// Tensorlake account: `tl sbx ssh keys add --name <name> '<key>'`. It
        /// carries the public key's text, so it runs anywhere `tl` is signed
        /// in, not only on the helm's machine.
        register_command: String,
    },
    /// This helm has no key yet. Creating one is an explicit action.
    NotCreated,
    /// The helm could not create or read the key; the reason is for display.
    Unavailable { reason: String },
}

impl Default for SshKeyStatus {
    fn default() -> Self {
        Self::Unavailable {
            reason: String::new(),
        }
    }
}

/// One explicit save. Every field is optional, so a control sends only what
/// it owns and a stale form cannot overwrite a value it did not edit.
///
/// An absent or blank `api_key` keeps the saved key; anything else replaces
/// it. `clear_api_key` removes it, and asking for both is refused. An absent
/// `create_without_asking` keeps the saved choice. Debug is deliberately
/// absent: this type can carry the key. Unknown fields are refused, because
/// with every field optional a misspelled one would otherwise save nothing
/// and still succeed.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SaveSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub clear_api_key: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_without_asking: Option<bool>,
}

/// A successful Test: the saved key listed the account's sandboxes.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct TestResult {
    /// How many sandboxes (of any kind, not only Farhelm's) the key can see.
    pub sandboxes: u64,
}

/// Something this helm recorded at Tensorlake, named so that the user can find
/// it in their account: a sandbox by its exact name, a snapshot by its ID.
///
/// The question before a key is saved and the ones that offer to forget
/// something show these, and the consent to forget a recipe's entries sends
/// them back. So two entries are equal only if they are the same record. That
/// is why a create without an answer carries the time it was sent: a consent
/// for one create must not cover a later one of the same name.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecordedEntry {
    /// The sandbox behind a host.
    HostSandbox { name: String },
    /// A build or preparation machine of a recipe.
    Machine {
        recipe: String,
        role: MachineRole,
        name: String,
        record: MachineRecord,
    },
    /// A snapshot Farhelm built for a recipe.
    Snapshot { recipe: String, id: String },
}

/// What a recipe's machine is for. Each role has its own fixed sandbox name.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MachineRole {
    /// Builds the recipe's software snapshot.
    Build,
    /// Installs Farhelm on a copy of that snapshot.
    Preparation,
}

/// How a recipe's machine is known to the helm.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum MachineRecord {
    /// Tensorlake answered with this sandbox ID.
    Id { id: String },
    /// A create was sent at this time (Unix seconds) and its outcome is
    /// unknown.
    Create { sent_at: i64 },
}

/// The body of `POST /api/tensorlake/check-key`: a key the user is about to
/// save. Debug is deliberately absent, as on [`SaveSettings`].
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CheckKey {
    pub api_key: String,
}

/// What the checked key was not confirmed to reach, whether Tensorlake said
/// "not found", refused or did not answer. Empty means nothing to ask about.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct KeyCheck {
    pub unconfirmed: Vec<RecordedEntry>,
}

/// The body of a recipe Delete's 409 that carries
/// [`crate::http::TENSORLAKE_FORGET_HEADER`]: no saved key can confirm the
/// deletion of `entries`, for `reason`. The app may ask the user whether to
/// forget exactly these.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct UnconfirmedCleanup {
    pub reason: String,
    pub entries: Vec<RecordedEntry>,
}

/// The optional body of a recipe Delete: the entries the user agreed to
/// forget after a question that named them. It covers nothing else, so an
/// entry missing here is refused again instead of forgotten.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ForgetEntries {
    pub forget: Vec<RecordedEntry>,
}

/// A reserved-name sandbox no host or recipe on this helm owns. IDs keep
/// deletion retries possible after termination releases the name.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct OrphanSandbox {
    pub id: String,
    pub name: String,
    pub created_at: Option<i64>,
    pub state: String,
    pub from_another_helm: bool,
    /// Explicit cleanup survives closing Settings, including after the
    /// sandbox has terminated and disappeared from the vendor's listing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleanup: Option<OrphanCleanup>,
}

/// The provider's discovery result and the helm's current cleanup snapshot are independent.
/// An empty snapshot retires old cleanup rows even when discovery could not refresh the sandbox list.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct OrphanSandboxList {
    pub discovery: OrphanDiscovery,
    pub cleanups: Vec<OrphanSandbox>,
}

/// Only a successful provider listing can replace previously discovered sandboxes.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum OrphanDiscovery {
    Ok { sandboxes: Vec<OrphanSandbox> },
    Failed { reason: String },
}

/// Helm-owned, in-memory progress for an explicitly requested deletion.
/// It is retained until the snapshot sweep succeeds; nothing retries it
/// automatically and a helm restart discards it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "phase", rename_all = "snake_case")]
pub enum OrphanCleanup {
    Running,
    Failed { reason: String },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The app returns the entries it was shown as the consent to forget them, and the helm compares them with its
    /// records. Each kind therefore has to survive the round trip, and two creates of one name must stay different.
    #[test]
    fn a_consent_names_exactly_the_records_that_were_shown() {
        let machine = |record| RecordedEntry::Machine {
            recipe: "dev".into(),
            role: MachineRole::Build,
            name: "farhelm-build-ab12-dev".into(),
            record,
        };
        let shown = ForgetEntries {
            forget: vec![
                RecordedEntry::HostSandbox {
                    name: "farhelm-host-ab12-x".into(),
                },
                machine(MachineRecord::Id { id: "sbx-1".into() }),
                machine(MachineRecord::Create { sent_at: 42 }),
                RecordedEntry::Snapshot {
                    recipe: "dev".into(),
                    id: "snap-1".into(),
                },
            ],
        };
        let json = serde_json::to_value(&shown).unwrap();
        assert_eq!(
            json["forget"][2],
            json!({
                "kind": "machine",
                "recipe": "dev",
                "role": "build",
                "name": "farhelm-build-ab12-dev",
                "record": { "by": "create", "sent_at": 42 },
            })
        );
        assert_eq!(
            serde_json::from_value::<ForgetEntries>(json).unwrap(),
            shown
        );
        assert_ne!(
            shown.forget[2],
            machine(MachineRecord::Create { sent_at: 43 })
        );
    }

    /// An empty cleanup snapshot authorizes the app to retire old cleanup rows even during an outage.
    /// A reply that omits the snapshot provides no such evidence.
    #[test]
    fn orphan_discovery_failure_requires_an_explicit_cleanup_snapshot() {
        let failure = OrphanSandboxList {
            discovery: OrphanDiscovery::Failed {
                reason: "provider unavailable".into(),
            },
            cleanups: Vec::new(),
        };
        let json = serde_json::to_value(&failure).unwrap();
        assert_eq!(
            json,
            json!({
                "discovery": { "status": "failed", "reason": "provider unavailable" },
                "cleanups": [],
            })
        );
        assert_eq!(
            serde_json::from_value::<OrphanSandboxList>(json).unwrap(),
            failure
        );
        assert!(
            serde_json::from_value::<OrphanSandboxList>(json!({
                "discovery": { "status": "failed", "reason": "provider unavailable" },
            }))
            .is_err()
        );
    }
}
