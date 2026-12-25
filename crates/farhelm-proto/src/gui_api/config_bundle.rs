//! The non-secret shapes of configuration export and import: the bundle's
//! manifest, and the JSON the helm answers an inspection and an import with.
//!
//! A configuration bundle is a `.tar.gz` holding exactly `manifest.json` and a
//! scrubbed copy of `helm.db`; the helm's store writes and reads it
//! (`farhelm-helm`'s `store::config_bundle`). Only the manifest's shape and the
//! API bodies live here, because they are what the helm and the desktop app must
//! agree on. Nothing in this module ever carries a credential: the bundle's
//! secrets stay inside its database file, and a reply only counts what a bundle
//! holds (R-8AK1X: no per-host post-clone commands reach the GUI either).
//!
//! Everything a bundle says about itself is untrusted input from another
//! machine. A receiver validates the manifest before using any field, and a
//! client escapes `exported_version` and template names before showing them
//! (R-07RYQ).

use serde::{Deserialize, Serialize};

/// The `format` marker every bundle's manifest carries, so a `.tar.gz` that is
/// not a Farhelm configuration bundle is refused by name rather than misread.
pub const FORMAT: &str = "farhelm-config-bundle";

/// The bundle layout this build writes and reads. A layout change that an
/// older reader would misread bumps it; the database inside follows its own
/// schema version instead.
pub const FORMAT_VERSION: u32 = 1;

/// The largest bundle file, compressed, that the helm writes or reads: the
/// body cap on the helm's inspect and import routes, and the most of an
/// export answer the desktop app reads. Configuration is small once session
/// state is scrubbed; the cap bounds what one request can make either side
/// hold in memory.
pub const MAX_BUNDLE_BYTES: usize = 64 * 1024 * 1024;

/// The longest `farhelm_version` a manifest may carry. Release and development
/// version strings are far shorter; the cap bounds what an inspection reply
/// echoes back into the confirmation dialog.
pub const MAX_VERSION_LEN: usize = 64;

/// `manifest.json`: what the exporting helm says about the database beside it.
///
/// Strictly decoded, so a newer layout's extra field is refused rather than
/// ignored; a layout change bumps `format_version`, which a reader refuses
/// unless it equals its own (R-X423Y).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigBundleManifest {
    /// Always [`FORMAT`].
    pub format: String,
    /// Always [`FORMAT_VERSION`] for bundles this build writes.
    pub format_version: u32,
    /// The exporting Farhelm's `BUILD_VERSION`. Importing is guaranteed only
    /// when it equals the importing build's; anything else is a version
    /// mismatch the user must accept explicitly.
    pub farhelm_version: String,
    /// The exporting helm's `helm.db` schema version, which must equal the
    /// bundled database's own `user_version`.
    pub schema_version: i64,
    /// Whether the bundled database still holds the saved credentials (the
    /// named catalog, the Tensorlake API key, and the ntfy token and topic).
    pub includes_credentials: bool,
    /// Names of the launch templates that ran on the exporting machine's own
    /// host. The exporting machine's install identity is not exported, so
    /// these templates travel without a host and an import points them at the
    /// importing machine's own host instead.
    pub local_host_templates: Vec<String>,
}

/// Each choice grants separate permission to include sensitive configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportConfigRequest {
    /// Keep saved credentials in the bundle, unencrypted. Off unless the user
    /// opts in behind the not-encrypted warning.
    pub include_credentials: bool,
    /// Carry ordinary SSH hosts' outbound tunnels in the bundle. Once
    /// connected, those hosts can reach the configured services on the
    /// importing machine. Older requests leave the tunnels out.
    #[serde(default)]
    pub include_ssh_host_tunnels: bool,
}

/// How many of each kind of configuration importing a bundle installs, for the
/// import confirmation and the import's reply. Counts only: no names,
/// destinations or secrets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigBundleCounts {
    /// Ordinary remote SSH hosts (the importing machine's own host is not
    /// counted: it is always kept).
    pub ssh_hosts: u32,
    /// Outbound mappings on ordinary SSH hosts that the import installs,
    /// counted from the bundled database. A host whose identity matches the
    /// importing machine's arrives without its tunnels, so they count toward
    /// neither number (R-1Z8ZE). Recipe tunnels don't either.
    #[serde(default)]
    pub ssh_host_tunnels: u32,
    /// How many of those hosts have at least one mapping.
    #[serde(default)]
    pub ssh_hosts_with_tunnels: u32,
    pub launch_templates: u32,
    pub recipes: u32,
    pub custom_agents: u32,
    /// Named credentials in Settings → Credentials. Zero when the bundle was
    /// exported without credentials.
    pub credentials: u32,
}

/// Something on the importing machine that has to be settled before an import
/// may replace its configuration. The helm names each one so the user knows
/// what to delete, wait for or do in Hosts; names are untrusted display text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConfigImportBlocker {
    /// A sandbox or container host Farhelm created: importing would forget the
    /// resource while it keeps running (and billing).
    EnvironmentHost { name: String },
    /// A recipe that still records built or prepared artifacts, or unfinished
    /// work, that only its Delete cleans up.
    RecipeArtifacts { recipe: String },
    /// Work the running helm is doing that an import must not race: a recipe
    /// build or deletion, a host being set up, or a launch or host change in
    /// flight. `what` is the helm's own wording.
    Busy { what: String },
    /// The helm does not know which installation this machine is: its own host
    /// has never connected to this helm, or is known to report another
    /// identity than the recorded one. An SSH host in the bundle that is this
    /// same machine would then keep the trust it had on the exporting one
    /// (R-CC2S1).
    LocalHostUnidentified,
}

/// The answer to inspecting a bundle before the confirmation dialog.
///
/// `bundle_sha256` binds the user's confirmation: the import request repeats
/// it, and the helm refuses a bundle whose digest differs from the one the
/// dialog showed (R-MSEN9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigBundleInspection {
    /// Lowercase hex SHA-256 of the whole bundle file as uploaded.
    pub bundle_sha256: String,
    /// The manifest's `farhelm_version`, validated as short printable ASCII
    /// but otherwise untrusted.
    pub exported_version: String,
    /// The inspecting helm's own build version.
    pub current_version: String,
    /// The bundle's schema version, at or below the inspecting helm's.
    pub schema_version: i64,
    pub includes_credentials: bool,
    pub counts: ConfigBundleCounts,
    /// Everything that currently refuses the import, empty when it may go
    /// ahead. An import re-checks these under the helm's locks; an empty list
    /// here does not promise the import will not be refused.
    pub blockers: Vec<ConfigImportBlocker>,
}

impl ConfigBundleInspection {
    /// Whether the bundle came from exactly this Farhelm version, the only case
    /// an import is guaranteed to work for. Anything else needs the user's
    /// explicit "Try to import it anyway".
    pub fn version_matches(&self) -> bool {
        self.exported_version == self.current_version
    }
}

/// The answer to a completed import: what was replaced, in counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigImportResult {
    /// What the imported configuration holds now.
    pub imported: ConfigBundleCounts,
    /// Remote SSH hosts this machine had before the import that it no longer
    /// has.
    pub removed_ssh_hosts: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opting into credentials alone must never grant remote access to local
    /// services. Older inspection replies describe no SSH host mappings.
    #[test]
    fn omitted_tunnel_fields_grant_no_access() {
        let request: ExportConfigRequest =
            serde_json::from_str(r#"{"include_credentials":true}"#).unwrap();
        assert!(request.include_credentials);
        assert!(!request.include_ssh_host_tunnels);
        let counts: ConfigBundleCounts = serde_json::from_value(serde_json::json!({
            "ssh_hosts": 1, "launch_templates": 0, "recipes": 1, "custom_agents": 0, "credentials": 1
        })).unwrap();
        assert_eq!(
            (counts.ssh_host_tunnels, counts.ssh_hosts_with_tunnels),
            (0, 0)
        );
    }
}
