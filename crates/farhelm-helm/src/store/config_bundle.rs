//! Configuration bundles: moving one helm's configuration to another machine.
//!
//! A bundle is a `.tar.gz` holding exactly two regular files: `manifest.json`
//! ([`ConfigBundleManifest`]) and `helm.db`, a standalone, scrubbed and
//! `VACUUM`-compacted copy of this helm's database. Reusing the database file
//! (rather than a parallel settings schema) means an import reads the bundle
//! with the same schema and the same forward migration ladder as the live
//! store, and an older bundle is migrated by [`apply_schema`] on a temporary
//! copy only.
//!
//! The module has three phases, each its own section below:
//!
//! - **Export** ([`HelmStore::export_config_bundle`]): `VACUUM INTO` a private
//!   temporary directory beside `helm.db`, then scrub that copy in one
//!   transaction under `secure_delete` and `VACUUM` it again, so nothing the
//!   scrub deleted survives in a free page. What leaves is decided table by
//!   table and column by column in [`TABLES`], and type by type through
//!   exhaustive destructuring (no `..`), so a new table, column or field
//!   cannot travel (or be dropped) without someone deciding it should. The
//!   scrubbed copy then goes through the load phase's own decode, so an export
//!   never produces a file the same version refuses to import (R-YDKKK).
//! - **Load** ([`HelmStore::load_config_bundle`], shared by inspection and
//!   import so their validation can never drift): the bundle is untrusted input
//!   from another machine. It is unpacked under fixed caps, its database opened
//!   defensively in a private temporary directory, migrated there if older,
//!   its schema compared with a fresh one so no constraint the decode relies
//!   on is missing, and decoded into typed records with the same validators
//!   the live write paths use. What the configuration would push to the app is
//!   measured and capped ([`pushed_bytes`]), so an import cannot leave a helm
//!   the app can no longer connect to. A manifest saying the bundle holds no
//!   credentials is checked against what the database holds. Refusals are
//!   fixed, secret-free sentences (R-TD045): no decoder or SQLite diagnostic,
//!   and no stored value, ever reaches one.
//! - **Apply** ([`HelmStore::apply_config_bundle`]): one `BEGIN IMMEDIATE`
//!   transaction at FULL/EXTRA sync (R-7D4YH) replaces the portable
//!   configuration while keeping this installation's identity, its own host's
//!   identity and sessions, its notices and announcements, and its per-install
//!   preferences.
//!
//! # Hand-off to the helm's routes
//!
//! This module owns only what the database can decide. The caller (the helm's
//! `/api/config/*` routes) owns everything live:
//!
//! - It caps the request body at [`MAX_BUNDLE_BYTES`] before calling in.
//! - It calls [`HelmStore::load_config_bundle`] with the digest the user
//!   confirmed before taking any lock; a different bundle is refused there
//!   (R-MSEN9).
//! - It takes its locks, then passes everything only the running helm knows
//!   (active recipe builds or deletions, busy provisioning, in-flight launches
//!   or registry changes, this machine's own host having an unresolved
//!   identity conflict) as `extra_blockers` to
//!   [`HelmStore::apply_config_bundle`]; the database blockers (environment
//!   hosts, recipes with recorded artifacts, no recorded identity for this
//!   machine) are re-checked inside the apply transaction.
//! - It also passes the IDs of the ordinary SSH hosts it locked as
//!   `expected_removed`. The transaction compares them with the rows it is
//!   about to delete and refuses as busy if they differ, so a host added or
//!   removed after the locks were taken is never deleted unlocked.
//! - After a successful apply it reconciles the running helm from
//!   [`ConfigImportApplied`]: tear down the removed SSH hosts (reported by
//!   the IDs the transaction read before deleting them, since the rows are
//!   gone; anything else it needs from them it read under its locks), close
//!   tunnels (tunnel consent is reset), cancel automatic sign-ins when automatic
//!   updates are now off, sync the registry so imported hosts get actors, and
//!   refresh when waiting alerts are on. The store already updated its own
//!   waiting-alert cache (R-9HCZM).
//!
//! The scratch directories live beside `helm.db` in the private state
//! directory. R-JVDBW says when they are removed.

use std::collections::{BTreeSet, HashMap};
use std::io::{Read as _, Write as _};
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::Context as _;
use farhelm_proto::LaunchTarget;
use farhelm_proto::credentials::CredentialKind;
use farhelm_proto::gui_api::config_bundle::{
    ConfigBundleCounts, ConfigBundleInspection, ConfigBundleManifest, ConfigImportBlocker,
    ConfigImportResult, ExportConfigRequest, FORMAT, FORMAT_VERSION, MAX_VERSION_LEN,
};
use farhelm_proto::launcher::{
    LaunchTemplate, TEMPLATE_NAME_CAP, TemplateFields, check_stored_template_fields,
    check_template_shape,
};
use farhelm_proto::recipes::{EndpointSave, RecipeSave, Tunnel, decode_tunnels};
use farhelm_proto::ui_channel::{
    ConnectionStage, HostStateView, HostView, Preferences, SaveHostCredentials,
};
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior, params};

use super::{
    HelmStore, HostId, HostKind, HostStoreError, SCHEMA_VERSION, apply_schema, parse_sort_key,
    read_preferences, require_storable_remote_paths, require_usable_destination, session_groups,
    validate_alias,
};
use crate::credentials::StoredHostCredentials;
use crate::environment::recipes::{
    ExamplePlace, Recipe, RecipeState, StoredEndpoint, example_place, unbuilt_tensorlake_details,
};

// ---- Bundle layout and caps ------------------------------------------------

/// The manifest's member name inside the archive.
const MANIFEST_MEMBER: &str = "manifest.json";
/// The database's member name inside the archive, and its name in a scratch
/// directory.
const DATABASE_MEMBER: &str = "helm.db";

/// The largest bundle the helm accepts, as uploaded (compressed). The routes
/// cap the request body at this; loading checks it again so no caller can
/// hand an unbounded buffer to the unpacker.
pub(crate) const MAX_BUNDLE_BYTES: usize = 64 * 1024 * 1024;
/// The largest `manifest.json` an import reads. A real manifest is a few
/// hundred bytes plus template names.
const MAX_MANIFEST_BYTES: u64 = 256 * 1024;
/// The largest decompressed `helm.db` an import writes to disk. Configuration
/// is small once session state and history are scrubbed.
/// [`MAX_UNPACKED_BYTES`] bounds what the whole bundle can expand to.
const MAX_DATABASE_BYTES: u64 = 128 * 1024 * 1024;
/// The most a bundle may decompress to in total, members and tar framing
/// together. An export with both members at their caps stays under it: its
/// headers, padding and end marker come to at most about 3 KiB of the 16 KiB
/// allowed for them.
const MAX_UNPACKED_BYTES: u64 = MAX_MANIFEST_BYTES + MAX_DATABASE_BYTES + 16 * 1024;

/// The most a configuration's part of the app's state may come to, as
/// [`pushed_bytes`] measures it.
///
/// The app refuses a UI channel message over 64 MiB, and the helm sends every
/// collection in one message when the app connects. A larger configuration
/// would lock the user out of the app on every start until someone edited
/// `helm.db` by hand (R-5CAC5). Half of the app's limit is left for what this
/// measurement leaves out: sessions, notices, and the text a running helm adds
/// to hosts and recipes.
const MAX_PUSHED_BYTES: u64 = 32 * 1024 * 1024;

/// What an exported template bound to an environment host's identity is bound
/// to instead. Environment hosts never travel (their identities are this
/// installation's), so the binding is replaced by a value no supervisor
/// reports: the template keeps a host binding, matches nothing, and stays
/// unavailable until edited, the same way a container place on a host that
/// did not travel parks on host 0.
const HOST_NOT_EXPORTED: &str = "host-not-exported";

/// The longest host identity an import accepts. Supervisors report UUIDs; the
/// bound keeps a crafted bundle from storing an unbounded value.
const MAX_HOST_IDENTITY_LEN: usize = 256;

/// The build an import records as the creator of a database it migrates. Only
/// [`apply_schema`]'s fresh-create path reads it, and a bundle at schema 0 is
/// refused before migration, so it is never stored; it names the caller.
const MIGRATION_BUILD: &str = "config-bundle-import";

// ---- Classification --------------------------------------------------------

/// What export does with one table of `helm.db`, and so what an import
/// replaces. Every table a fresh database holds is listed in [`TABLES`]; export
/// refuses a database holding a table that is not, and the
/// `every_table_and_column_is_classified` test pins the list against a fresh
/// schema, so a new table cannot leave this machine unclassified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Table {
    /// Configuration the user set up: exported with each column treated as
    /// its [`Column`] says, and replaced wholesale on import.
    Portable(&'static [(&'static str, Column)]),
    /// This installation's identity, runtime, session, history, notice or
    /// announcement state: emptied in the export, never touched by an import.
    Installation,
    /// SQLite's own bookkeeping. Emptied in the export: `sqlite_stat4` samples
    /// index keys, which would carry scrubbed values along, and the sequence
    /// table only records this installation's row counts.
    Bookkeeping,
}

/// What export does with one column of a [`Table::Portable`] table.
///
/// The import side of `Carried` is pinned by the
/// `every_carried_column_is_written_by_an_import` test, which looks for each
/// carried column in the import's own SQL statements; the import's column
/// lists are written by hand, so that test is what keeps a newly carried
/// column from being exported and then silently dropped. For SSH hosts, the
/// checkout settings, the preferences and a recipe's times,
/// `every_setting_arrives_in_its_own_column` also checks that the value
/// written is the column's own and not its neighbor's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Column {
    /// Portable as stored; the import validates it and writes the bundle's
    /// value.
    Carried,
    /// Belongs to this installation: the export overwrites it with this SQL
    /// literal, and the import never writes the bundle's value. It keeps the
    /// destination's own value, or, on a row it inserts, writes the column
    /// default or a value it mints itself (a fresh timestamp, revision 1).
    Reset(&'static str),
    /// Portable, but needs dedicated handling because it holds a secret, an
    /// identity, an opt-in tunnel list, a reference to another row's ID, or
    /// a host permission grant (which travels only on SSH rows). The code
    /// that handles each is named next to the entry.
    Special,
}

use Column::{Carried, Reset, Special};

/// Every table of `helm.db`, classified. See [`Table`] and [`Column`].
const TABLES: &[(&str, Table)] = &[
    ("hosts", Table::Portable(HOST_COLUMNS)),
    ("preferences", Table::Portable(PREFERENCE_COLUMNS)),
    (
        "checkout_config",
        Table::Portable(&[
            ("singleton", Carried),
            ("root", Carried),
            ("post_clone", Carried),
            // An import bumps the destination's own revision instead, so an
            // open Settings form notices the replacement (R-EJJ1R).
            ("revision", Reset("0")),
            ("claude_trust", Carried),
            ("codex_trust", Carried),
            ("muse_trust", Carried),
            ("pi_trust", Carried),
            ("keep_spare", Carried),
            ("antigravity_trust", Carried),
            ("grok_hook_setup", Carried),
            ("antigravity_hook_setup", Carried),
            ("grok_trust", Carried),
        ]),
    ),
    (
        "checkout_config_host",
        Table::Portable(&[
            // Remapped to the destination's host IDs ([`apply_contents`]).
            ("host_id", Special),
            ("root", Carried),
            ("post_clone", Carried),
        ]),
    ),
    (
        "launch_templates",
        Table::Portable(&[
            ("name", Carried),
            // The local host binding and container places are rewritten on
            // both sides ([`scrub_templates`], [`imported_template`]).
            ("fields_json", Special),
            // The import stamps the time it wrote the template.
            ("updated_at", Reset("0")),
        ]),
    ),
    (
        "ntfy_alerts",
        // The token and topic are credentials ([`scrub_secrets`]).
        Table::Portable(&[("singleton", Carried), ("config", Special)]),
    ),
    (
        "tensorlake_account",
        // The API key is a credential ([`scrub_secrets`]).
        Table::Portable(&[("singleton", Carried), ("config", Special)]),
    ),
    (
        "tensorlake_recipes",
        Table::Portable(&[
            ("name", Carried),
            // Named token references are cleared without credentials
            // ([`scrub_secrets`]).
            ("spec_json", Special),
            // Built artifacts belong to this installation's provider accounts
            // and hosts ([`exported_recipe_state`]).
            ("state_json", Special),
            ("created_at", Carried),
            ("updated_at", Carried),
        ]),
    ),
    (
        "credentials",
        Table::Portable(&[
            ("name", Carried),
            // Replaced by placeholders, or the row deleted without credentials
            // ([`scrub_credential_identities`], [`scrub_secrets`]); an import
            // mints fresh incarnations.
            ("incarnation", Special),
            ("kind", Carried),
            ("secret", Special),
            ("created_at", Reset("0")),
            ("updated_at", Reset("0")),
            ("revision", Reset("1")),
        ]),
    ),
    (
        "custom_agents",
        Table::Portable(&[
            // Renumbered on import: launches are fenced on the destination's
            // own registration numbers.
            ("registration_seq", Special),
            ("id", Carried),
            ("spec_json", Carried),
            ("created_at", Reset("0")),
            ("updated_at", Reset("0")),
            ("remembered_wrapper_prefix", Carried),
        ]),
    ),
    (
        "github_repository_history",
        Table::Portable(&[
            // Exported as stored because it is the history's order; the
            // import reads it only to sort and re-records the repositories
            // oldest first under the destination's own numbering
            // ([`decode_repositories`]).
            ("use_order", Special),
            ("github_repo", Carried),
        ]),
    ),
    ("registry_namespace", Table::Installation),
    ("helm_creation_build", Table::Installation),
    ("podman_place_claims", Table::Installation),
    ("web_token", Table::Installation),
    ("device_sessions", Table::Installation),
    ("session_cache", Table::Installation),
    ("session_seen", Table::Installation),
    ("session_pins", Table::Installation),
    ("session_mutes", Table::Installation),
    ("session_blocked", Table::Installation),
    ("session_groups", Table::Installation),
    ("session_group_members", Table::Installation),
    ("session_notification_marks", Table::Installation),
    ("launch_history", Table::Installation),
    ("create_history_sessions", Table::Installation),
    ("create_history_cutoffs", Table::Installation),
    ("folder_history", Table::Installation),
    ("create_history_partitions", Table::Installation),
    ("environment_launch_history", Table::Installation),
    (
        "github_repository_replacement_admissions",
        Table::Installation,
    ),
    ("announcements", Table::Installation),
    ("notices", Table::Installation),
    ("sqlite_sequence", Table::Bookkeeping),
    ("sqlite_stat1", Table::Bookkeeping),
    ("sqlite_stat4", Table::Bookkeeping),
];

/// The registry's columns. Only this machine's own row and ordinary SSH rows
/// travel ([`HostKind::config_bundle_role`]); every provider column is
/// reset on them, which is a no-op on the rows that legitimately reach the
/// bundle and a guarantee for the rest.
const HOST_COLUMNS: &[(&str, Column)] = &[
    // Remapped: an import inserts fresh rows and maps the bundle's IDs onto
    // them ([`apply_contents`]).
    ("id", Special),
    ("kind", Carried),
    ("destination", Carried),
    ("remote_farhelm", Carried),
    ("remote_state_dir", Carried),
    // Cleared on this machine's own row, kept on SSH rows so the importing
    // helm verifies each remote machine and offers Take over
    // ([`scrub_hosts`]).
    ("host_identity", Special),
    ("cache_truncated", Reset("0")),
    ("alias", Carried),
    // Carried on SSH rows, which keep their identity. On this machine's own row
    // the grants judged the exporting install, so the export resets them
    // ([`scrub_hosts`]) and the import keeps the destination's (R-SFYZQ,
    // R-NQMYN; adoption resets them for the same reason). An import that
    // strips an SSH row's identity clears its grants, credential choices and
    // tunnels and disables its container templates ([`BundleSshHost::collides_with`]).
    ("yolo_without_asking", Special),
    ("commands_without_asking", Special),
    ("links_without_asking", Special),
    ("local_links_without_asking", Special),
    ("icon", Carried),
    ("color", Carried),
    // Replaced by per-row placeholders ([`scrub_hosts`]); an import mints new
    // ones.
    ("entry_uuid", Special),
    ("tensorlake_sandbox", Reset("NULL")),
    ("tensorlake_sandbox_id", Reset("NULL")),
    ("tensorlake_recipe", Reset("NULL")),
    ("tensorlake_resources", Reset("NULL")),
    ("environment_suspended_at", Reset("NULL")),
    ("environment_suspend_cause", Reset("NULL")),
    ("tensorlake_pending_create_at", Reset("NULL")),
    // Tied to the sandbox, and derived from a credential.
    ("tensorlake_key_fingerprint", Reset("NULL")),
    // What this helm last delivered to the host, not a choice.
    ("tensorlake_credential_delivery", Reset("NULL")),
    ("tensorlake_prepared_install_json", Reset("NULL")),
    // Like the other grants above: reset on this machine's own row.
    ("own_sessions_without_asking", Special),
    ("session_owned", Reset("0")),
    ("environment_provider", Reset("NULL")),
    ("place_host", Reset("NULL")),
    ("podman_container_id", Reset("NULL")),
    ("podman_user", Reset("NULL")),
    ("podman_home", Reset("NULL")),
    ("podman_uid", Reset("NULL")),
    ("podman_pending_create_at", Reset("NULL")),
    ("environment_sealed_at", Reset("NULL")),
    ("podman_place_machine_id", Reset("NULL")),
    ("podman_place_uid", Reset("NULL")),
    ("tailscale", Carried),
    ("sign_in_needed", Reset("0")),
    // Named token references are cleared without credentials
    // ([`scrub_secrets`]).
    ("credentials_json", Special),
    // An independent opt-in in [`scrub`]. An SSH host can use a tunnel
    // without having any saved credentials on this helm.
    ("tunnels_json", Special),
    // What this helm learned by connecting. The importing one has connected
    // to none of these hosts.
    ("managed_by", Reset("NULL")),
    // An administrator's command applies only to the original installation.
    ("provisioning_warning_json", Reset("NULL")),
];

/// The shared preference row's columns. The `Reset` ones are per-install or
/// retired: what this machine last selected and visited, its last container
/// host, its pinned microphone, its What's new baseline, its welcome, the
/// retired workspace-trust memory, and tunnel consent, which each machine
/// must give for itself (R-NM54E). [`write_preferences`] destructures
/// [`Preferences`] the same way.
const PREFERENCE_COLUMNS: &[(&str, Column)] = &[
    ("singleton", Carried),
    ("list_sort", Carried),
    ("last_selected", Reset("NULL")),
    ("compact", Carried),
    ("remembered_permissions", Carried),
    ("remembered_workspace_trust", Reset("NULL")),
    ("skip_host_remove_confirmation", Carried),
    ("skip_host_setup_confirmation", Carried),
    ("feedback_contact", Carried),
    ("terminal_link_click", Carried),
    ("skip_session_confirmations", Carried),
    ("quick_launch_template", Carried),
    ("template_shortcuts", Carried),
    ("welcome_seen", Reset("NULL")),
    ("claude_trust_hint_dismissed", Carried),
    ("tunnel_consent", Reset("NULL")),
    ("name_session_on_quick_launch", Carried),
    ("codex_trust_hint_dismissed", Carried),
    ("muse_trust_hint_dismissed", Carried),
    ("pi_trust_hint_dismissed", Carried),
    ("color_terminal_frames", Carried),
    ("remembered_wrapper_prefixes", Carried),
    ("open_extensions", Carried),
    ("visit_history", Reset("'[]'")),
    ("auto_update_remote_hosts", Carried),
    ("last_container_host", Reset("NULL")),
    ("appearance", Carried),
    ("sidebar_width", Carried),
    ("host_rail_open", Carried),
    ("sound_waiting", Carried),
    ("sound_approval", Carried),
    ("sound_turn_finished", Carried),
    ("terminal_text_size", Carried),
    ("sound_ssh_sign_in", Carried),
    ("antigravity_trust_hint_dismissed", Carried),
    ("last_whats_new_release", Reset("NULL")),
    ("show_whats_new", Carried),
    ("grok_hook_hint_dismissed", Carried),
    ("antigravity_hook_hint_dismissed", Carried),
    ("check_announcements", Carried),
    ("idle_auto_suspend_minutes", Carried),
    ("voice_shortcut", Carried),
    ("voice_preamble", Carried),
    ("voice_input_device_uid", Reset("NULL")),
    ("allow_claude_direct", Reset("NULL")),
    ("grok_trust_hint_dismissed", Carried),
];

/// How a configuration bundle treats one registry row.
///
/// Decided per host kind by [`HostKind::config_bundle_role`], one exhaustive
/// match (R-48XTJ), so the export, the decode and the apply each match on the
/// role and never compare host kinds or providers themselves: a new kind gets
/// a role there before any of them compiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BundleHostRole {
    /// The machine running the helm. Its user choices travel and its identity
    /// never does; an import updates the destination's own row in place.
    ThisMachine,
    /// An ordinary remote host the user registered. It travels with its
    /// identity, and an import replaces every one the destination has.
    RemoteHost,
    /// A sandbox or container Farhelm created: a running, possibly billed
    /// resource bound to this helm. Never exported, and a bundle holding one
    /// is refused.
    Excluded,
}

/// The classification of `table`, or `None` for a table this build does not
/// know.
fn classify(table: &str) -> Option<Table> {
    TABLES
        .iter()
        .find(|(name, _)| *name == table)
        .map(|(_, role)| *role)
}

/// A recipe's recorded state as it leaves this machine: always empty.
///
/// Every field names a sandbox, snapshot, image or container in this
/// installation's provider accounts or on its hosts, or a build attempt this
/// helm started. Another helm that read them would believe it owns those
/// resources and could delete them. Destructured without `..`, so a field
/// added to [`RecipeState`] has to be classified here.
fn exported_recipe_state(state: RecipeState) -> &'static str {
    let RecipeState {
        podman: _,
        snapshot: _,
        prepared: _,
        preparer_sandbox_id: _,
        prepare_pending_create_at: _,
        prepare_pending_create_key: _,
        prepare_started_at: _,
        last_prepare_failure: _,
        builder_sandbox_id: _,
        pending_create_at: _,
        pending_create_key: _,
        build_started_at: _,
        last_failure: _,
        retired_snapshots: _,
        tensorlake_keys: _,
        set_aside: _,
    } = state;
    "{}"
}

// ---- Errors and results ----------------------------------------------------

/// Why loading, inspecting or importing a bundle was refused.
///
/// Every message is fixed text (apart from the validated, printable version
/// string a manifest carries, and this helm's own state folder in
/// [`Self::StateDirNotUtf8`]), so neither a stored value nor a decoder or
/// SQLite diagnostic reaches a reply (R-TD045). [`Self::Storage`]'s source is
/// this helm's own I/O or SQLite failure, for the log.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ConfigBundleError {
    /// Not a configuration bundle, or a damaged one.
    #[error("{0}")]
    Malformed(&'static str),
    /// A schema this build cannot read: newer than its own, or zero.
    #[error(
        "this configuration file was exported by Farhelm {exported_version} in a format this Farhelm cannot \
         read; update Farhelm to the exporting version and try again"
    )]
    UnsupportedSchema { exported_version: String },
    /// The bundle came from another Farhelm version and the user has not
    /// accepted the mismatch.
    #[error(
        "this configuration file was exported by Farhelm {exported_version}; importing it into another \
         version needs your explicit confirmation"
    )]
    VersionMismatchNotAccepted { exported_version: String },
    /// The bundle is not the one the user confirmed (R-MSEN9).
    #[error("this configuration file is not the one you confirmed; open it again to review it")]
    DigestMismatch,
    /// Something on the destination has to be settled first.
    #[error("something on this Farhelm is blocking the import")]
    Blocked(Vec<ConfigImportBlocker>),
    /// The bundle's configuration does not pass this build's validation.
    #[error("{0}")]
    Invalid(&'static str),
    /// A value in the bundle, or everything it would push to the app
    /// together, is over a size limit. Apart from [`Self::Invalid`] because
    /// an export runs the same checks on its own copy, and only this answer
    /// means the user's configuration is too large ([`ExportTooLarge`]).
    #[error("{0}")]
    OverLimit(&'static str),
    /// This helm's state folder is not valid UTF-8, so no scratch copy can
    /// be made beside its database (R-039HR).
    #[error(transparent)]
    StateDirNotUtf8(#[from] StateDirNotUtf8),
    /// This helm's own storage failed. The route logs the storage cause.
    /// Keep conversion explicit so a bare `?` on the supplied database
    /// cannot route its SQLite diagnostics into the log (R-XQSR9).
    #[error("the configuration could not be read or written")]
    Storage(#[source] anyhow::Error),
}

/// The refusal of an export or import on a helm whose state folder is not
/// valid UTF-8 (R-039HR): Farhelm never hands SQLite a converted path, and
/// the scratch copies live in that folder. Names the folder as well as it
/// can, with the bytes it cannot decode replaced, for the user to act on.
#[derive(Debug, thiserror::Error)]
#[error(
    "this Farhelm's state folder {folder} is not a valid UTF-8 path, which Farhelm does not support; \
     move it to a path that is valid UTF-8"
)]
pub(crate) struct StateDirNotUtf8 {
    /// The folder, for display only: the bytes it cannot decode are replaced.
    folder: String,
}

/// The refusal of an export whose bundle another helm would refuse to load:
/// over any of the import caps, whether for the file, for one value or for
/// everything the app is sent (R-XQSR9). Carries a fixed sentence naming the
/// limit, which the export route shows as is so that the user knows what to
/// shorten (R-0GZCQ). The app puts "Not exported: " in front of it, so it does
/// not say again that there is no file.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct ExportTooLarge(&'static str);

/// The refusal of an export that no import would accept for another reason
/// than its size, such as two hosts under one name. Carries the import's own
/// fixed sentence, which names no stored value (R-TD045), so the route can
/// show the user what to fix (R-0GZCQ). The sentence follows "because" here,
/// so every reason [`decode`] gives has to read as a clause.
///
/// Every export failure except this one, [`ExportTooLarge`] and
/// [`StateDirNotUtf8`] is shown generically.
#[derive(Debug, thiserror::Error)]
#[error("Farhelm could not import the resulting file because {0}")]
pub(crate) struct ExportNotImportable(&'static str);

/// A finished export, ready to send to the client.
///
/// No `Debug`: with credentials included the bytes hold every saved secret.
pub(crate) struct ExportedConfigBundle {
    /// The `.tar.gz` file's bytes.
    pub(crate) bytes: Vec<u8>,
    /// Lowercase hex SHA-256 of `bytes`.
    pub(crate) sha256: String,
}

/// A bundle that passed every check that does not depend on the destination:
/// unpacked, migrated if older, and decoded into validated records. Holds no
/// files; the scratch copy is gone by the time this exists.
///
/// No `Debug`: it may hold the bundle's credentials.
pub(crate) struct LoadedConfigBundle {
    sha256: String,
    manifest: ConfigBundleManifest,
    contents: BundleContents,
}

impl LoadedConfigBundle {
    /// Lowercase hex SHA-256 of the bundle as uploaded.
    pub(crate) fn sha256(&self) -> &str {
        &self.sha256
    }

    /// What [`pushed_bytes`] counts for this bundle, for the test that
    /// compares it with what a running helm really sends.
    #[cfg(test)]
    pub(crate) fn pushed_bytes_for_tests(&self) -> PushedBytes {
        pushed_bytes(&self.contents)
    }

    /// The validated manifest.
    pub(crate) fn manifest(&self) -> &ConfigBundleManifest {
        &self.manifest
    }

    /// What importing this bundle installs on the machine whose own identity
    /// is `local_identity`. Inspection and apply both count the validated
    /// rows, because the manifest doesn't say whether any SSH host can reach
    /// services on this machine. A host the import strips of its trust still
    /// arrives, so it counts as a host, but its tunnels don't count.
    pub(crate) fn counts(&self, local_identity: Option<&str>) -> ConfigBundleCounts {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let hosts = &self.contents.ssh_hosts;
        let installed_tunnels = || {
            hosts
                .iter()
                .filter(|host| !host.collides_with(local_identity))
                .map(|host| host.tunnels.len())
        };
        ConfigBundleCounts {
            ssh_hosts: count(hosts.len()),
            ssh_host_tunnels: count(installed_tunnels().sum()),
            ssh_hosts_with_tunnels: count(installed_tunnels().filter(|n| *n > 0).count()),
            launch_templates: count(self.contents.templates.len()),
            recipes: count(self.contents.recipes.len()),
            custom_agents: count(self.contents.custom_agents.len()),
            credentials: count(self.contents.credentials.len()),
        }
    }
}

/// What a committed import changed, for the caller's live reconciliation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfigImportApplied {
    /// The reply body.
    pub(crate) result: ConfigImportResult,
    /// The IDs of the ordinary SSH hosts the import deleted, read inside the
    /// import's transaction. Their rows are gone by the time the caller sees
    /// this, so the caller's teardown works from these IDs alone: it stops
    /// their actors and forgets what it kept per host by ID (R-74XK6).
    /// Anything the teardown needs from the rows themselves (a Tailscale
    /// route to retire) the caller read under its locks before the import.
    pub(crate) removed_ssh_hosts: Vec<HostId>,
    /// Whether automatic remote updates are now explicitly off, so pending
    /// automatic sign-ins must be cancelled.
    pub(crate) auto_update_remote_hosts_disabled: bool,
    /// Whether waiting alerts now go out (the store's cache already says so).
    pub(crate) ntfy_waiting: bool,
}

/// The `what` of the [`ConfigImportBlocker::Busy`] an import reports when the
/// destination's remote hosts are not the ones the caller locked. The caller
/// reports the same race with the same words when it sees it first.
pub(crate) const REMOTE_HOSTS_CHANGED: &str = "a change to this Farhelm's remote hosts";

// ---- Store entry points ----------------------------------------------------

impl HelmStore {
    /// Export this helm's configuration as a bundle. Saved credentials and
    /// ordinary SSH hosts' outbound tunnels each require their own opt-in.
    ///
    /// The live connection is held only for `VACUUM INTO`, which copies a
    /// consistent snapshot including committed WAL content (R-RW091, R-KH4NV:
    /// the copy is a standalone file and leaves without sidecars). Scrubbing,
    /// compaction and packing run on the copy afterwards.
    pub(crate) async fn export_config_bundle(
        &self,
        request: ExportConfigRequest,
    ) -> anyhow::Result<ExportedConfigBundle> {
        self.export_config_bundle_as(request, farhelm_proto::BUILD_VERSION)
            .await
    }

    /// [`Self::export_config_bundle`] stamped with `build`, so tests can export
    /// from a different version.
    async fn export_config_bundle_as(
        &self,
        request: ExportConfigRequest,
        build: &'static str,
    ) -> anyhow::Result<ExportedConfigBundle> {
        let parent = state_dir(self)?;
        let dir = self
            .conn()
            .call("config export snapshot task panicked", move |conn| {
                let dir = scratch_dir(&parent)?;
                let copy = dir.path.join(DATABASE_MEMBER);
                // R-039HR: never hand SQLite a converted path.
                let copy_text = copy
                    .to_str()
                    .context("the helm's state directory path is not valid UTF-8")?;
                conn.execute("VACUUM INTO ?1", [copy_text])
                    .context("copying helm.db for export")?;
                Ok(dir)
            })
            .await?;
        tokio::task::spawn_blocking(move || build_bundle(&dir, request, build))
            .await
            .context("config export task panicked")?
    }

    /// Verify, unpack, migrate and decode a bundle without looking at the
    /// destination's configuration.
    ///
    /// With `expected_sha256` (an import), a bundle whose digest differs is
    /// refused before anything is unpacked: the user confirmed one exact file
    /// (R-MSEN9). Call this before taking the import's locks.
    pub(crate) async fn load_config_bundle(
        &self,
        bytes: Vec<u8>,
        expected_sha256: Option<String>,
    ) -> Result<LoadedConfigBundle, ConfigBundleError> {
        if bytes.len() > MAX_BUNDLE_BYTES {
            return Err(ConfigBundleError::Malformed(
                "this configuration file is larger than any configuration Farhelm exports",
            ));
        }
        let sha256 = sha256_hex(&bytes);
        if let Some(expected) = expected_sha256
            && !expected.eq_ignore_ascii_case(&sha256)
        {
            return Err(ConfigBundleError::DigestMismatch);
        }
        let parent = state_dir(self)?;
        tokio::task::spawn_blocking(move || load_bundle(&bytes, sha256, &parent))
            .await
            .map_err(|error| ConfigBundleError::Storage(error.into()))?
    }

    /// Load a bundle and say what importing it would do, for the confirmation
    /// dialog. The blockers come from the database only; the caller appends
    /// what the running helm knows. Nothing is written.
    pub(crate) async fn inspect_config_bundle(
        &self,
        bytes: Vec<u8>,
    ) -> Result<ConfigBundleInspection, ConfigBundleError> {
        let loaded = self.load_config_bundle(bytes, None).await?;
        let (blockers, local_identity) = self
            .conn()
            .call("config bundle inspection read task panicked", |conn| {
                let (_, local_identity) = local_host(conn)?;
                Ok((destination_blockers(conn)?, local_identity))
            })
            .await
            .map_err(ConfigBundleError::Storage)?;
        Ok(ConfigBundleInspection {
            bundle_sha256: loaded.sha256.clone(),
            exported_version: loaded.manifest.farhelm_version.clone(),
            current_version: farhelm_proto::BUILD_VERSION.to_string(),
            schema_version: loaded.manifest.schema_version,
            includes_credentials: loaded.manifest.includes_credentials,
            counts: loaded.counts(local_identity.as_deref()),
            blockers,
        })
    }

    /// What on this machine would refuse an import right now, as the database
    /// shows it (its own identity not recorded, environment hosts, recipes
    /// with artifacts), read without a write transaction or a sync.
    ///
    /// For an import the caller already refuses for its own reasons (a busy
    /// host) and wants to name everything at once: such a refusal must not
    /// open a `BEGIN IMMEDIATE` at FULL sync just to say no. A point-in-time
    /// answer; [`Self::apply_config_bundle`] checks again inside its
    /// transaction.
    pub(crate) async fn config_import_database_blockers(
        &self,
    ) -> anyhow::Result<Vec<ConfigImportBlocker>> {
        self.conn()
            .call("config bundle blocker read task panicked", |conn| {
                destination_blockers(conn)
            })
            .await
    }

    /// Replace this helm's portable configuration with `loaded`'s, in one
    /// transaction at FULL/EXTRA sync (R-7D4YH).
    ///
    /// Refused when the bundle came from another version and
    /// `allow_version_mismatch` is false, when `extra_blockers` (the running
    /// helm's own facts) is not empty, and when the database holds environment
    /// hosts, recipes with recorded artifacts, or no identity for this
    /// machine, re-checked inside the transaction. The caller must hold its
    /// import locks across this call and reconcile the running helm from the
    /// result.
    ///
    /// `expected_removed` is the set of ordinary SSH host IDs the caller
    /// locked and will tear down. The transaction deletes whatever ordinary
    /// SSH rows exist when it runs, so if that set differs (a host was added
    /// or removed after the caller took its locks), the import is refused as
    /// busy rather than deleting a host the caller holds no lock for and will
    /// not tear down.
    pub(crate) async fn apply_config_bundle(
        &self,
        loaded: LoadedConfigBundle,
        allow_version_mismatch: bool,
        expected_removed: BTreeSet<HostId>,
        extra_blockers: Vec<ConfigImportBlocker>,
    ) -> Result<ConfigImportApplied, ConfigBundleError> {
        self.apply_config_bundle_as(
            loaded,
            allow_version_mismatch,
            expected_removed,
            extra_blockers,
            farhelm_proto::BUILD_VERSION,
        )
        .await
    }

    /// [`Self::apply_config_bundle`] as build `build`, so tests can import
    /// across versions.
    async fn apply_config_bundle_as(
        &self,
        loaded: LoadedConfigBundle,
        allow_version_mismatch: bool,
        expected_removed: BTreeSet<HostId>,
        extra_blockers: Vec<ConfigImportBlocker>,
        build: &'static str,
    ) -> Result<ConfigImportApplied, ConfigBundleError> {
        if loaded.manifest.farhelm_version != build && !allow_version_mismatch {
            return Err(ConfigBundleError::VersionMismatchNotAccepted {
                exported_version: loaded.manifest.farhelm_version.clone(),
            });
        }
        let waiting = self.ntfy_waiting_cache();
        self.conn()
            .call_full_sync_if(true, "config import task panicked", move |conn| {
                let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let replaced = replaced_ssh_hosts(&tx)?;
                let mut blockers = extra_blockers;
                blockers.extend(destination_blockers(&tx)?);
                if replaced.iter().copied().collect::<BTreeSet<_>>() != expected_removed {
                    blockers.push(ConfigImportBlocker::Busy {
                        what: REMOTE_HOSTS_CHANGED.to_string(),
                    });
                }
                if !blockers.is_empty() {
                    return Ok(Err(ConfigBundleError::Blocked(blockers)));
                }
                let applied = match apply_contents(&tx, &loaded, replaced) {
                    Ok(applied) => applied,
                    Err(ApplyError::Refused(reason)) => {
                        return Ok(Err(ConfigBundleError::Invalid(reason)));
                    }
                    Err(ApplyError::Storage(error)) => return Err(error),
                };
                tx.commit().context("committing the configuration import")?;
                // Inside the database call, like an ntfy save, so a racing save
                // and this import leave the cache agreeing with the row the
                // database kept (R-9HCZM).
                waiting.store(applied.ntfy_waiting, std::sync::atomic::Ordering::Relaxed);
                Ok(Ok(applied))
            })
            .await
            .map_err(ConfigBundleError::Storage)?
    }
}

/// The directory holding the live `helm.db`, where scratch directories go:
/// private (mode 0700) like the state directory itself, and on the same
/// filesystem, so a bundle's secrets never touch a shared temporary directory.
///
/// Read from the path the store was opened with, not from SQLite: SQLite
/// reports no filename for a path that is not valid UTF-8, which would turn
/// the refusal R-039HR asks for into a misleading storage failure.
fn state_dir(store: &HelmStore) -> Result<PathBuf, StateDirNotUtf8> {
    let parent = match store.database_path().parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        // A bare file name: the database sits in the working directory.
        _ => Path::new("."),
    };
    if parent.to_str().is_none() {
        return Err(StateDirNotUtf8 {
            folder: parent.display().to_string(),
        });
    }
    Ok(parent.to_path_buf())
}

/// Keep ownership through removal. A weak reference could already be dead
/// when Quit looks, while the last owner's destructor has yet to remove
/// the copy. The lock covers creation and ordinary removal, never SQLite
/// work. Keep this separate from `NativeStaging` in `downloads.rs`, whose
/// lock is held while publishing a save to the user's drive.
#[derive(Debug)]
struct ConfigBundleStaging(Mutex<Option<Vec<tempfile::TempDir>>>);

static BUNDLE_STAGING: ConfigBundleStaging = ConfigBundleStaging(Mutex::new(Some(Vec::new())));

/// The transfer holds this until it has finished with the copy, even when
/// the snapshot and the scrub run on different threads.
#[derive(Debug)]
struct BundleScratch<'a> {
    path: PathBuf,
    staging: &'a ConfigBundleStaging,
}

impl Drop for BundleScratch<'_> {
    fn drop(&mut self) {
        // While open, finish removal before Quit can see the shorter list.
        // Once closed, Quit owns removal. Trying again here could race it
        // or hit a reused name.
        let mut staging = self.staging.lock();
        if let Some(active) = staging.as_mut()
            && let Some(index) = active.iter().position(|dir| dir.path() == self.path)
        {
            drop(active.swap_remove(index));
        }
    }
}

impl ConfigBundleStaging {
    /// The list is still usable after a panic. Poison must never make the
    /// desktop's quit callback panic too.
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Vec<tempfile::TempDir>>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Quit must see the directory as soon as it exists, or prevent its creation.
    fn create(&self, parent: &Path) -> anyhow::Result<BundleScratch<'_>> {
        let mut staging = self.lock();
        // Use an I/O error so `warn_storage` logs the reason while the
        // client gets the fixed storage failure (R-TD045).
        let active = staging
            .as_mut()
            .ok_or_else(|| std::io::Error::other("Farhelm is quitting"))?;
        let dir = tempfile::Builder::new()
            .prefix(".config-bundle-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in(parent)
            .context("creating a configuration bundle scratch directory")?;
        let path = dir.path().to_owned();
        active.push(dir);
        Ok(BundleScratch {
            path,
            staging: self,
        })
    }

    /// Close admission permanently and remove the copies without waiting
    /// for any transfer to finish.
    fn cleanup(&self) {
        use std::io::ErrorKind;
        let active = self.lock().take().unwrap_or_default();
        for dir in active {
            let path = dir.keep();
            // The one worker can still create the database or a journal
            // after the listing. It makes only a finite number of files
            // and never recreates the directory, so these races end on a
            // healthy filesystem (R-DCCV6). A fixed retry count could leave
            // credentials behind. NotFound could refer to a sidecar, so
            // check that the directory itself is gone.
            while let Err(error) = std::fs::remove_dir_all(&path) {
                let cause = match error.kind() {
                    ErrorKind::DirectoryNotEmpty => continue,
                    ErrorKind::NotFound => match path.try_exists() {
                        Ok(true) => continue,
                        Ok(false) => break,
                        Err(error) => error,
                    },
                    _ => error,
                };
                tracing::warn!(%cause, "could not remove configuration scratch directory on quit");
                break;
            }
        }
    }
}

/// A private directory removed on drop, or by [`cleanup_config_bundle_scratch`] on Quit.
fn scratch_dir(parent: &Path) -> anyhow::Result<BundleScratch<'static>> {
    BUNDLE_STAGING.create(parent)
}

/// Call on the desktop's quit path before a hard exit can skip destructors.
/// Removes active export, inspection and import copies and refuses new ones
/// for the rest of this process. Repeated calls do nothing (R-TV26A).
pub fn cleanup_config_bundle_scratch() {
    BUNDLE_STAGING.cleanup();
}

/// Lowercase hex SHA-256.
fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    let digest = sha2::Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest.iter() {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

// ---- Export ----------------------------------------------------------------

/// Open the exported copy at `copy` for the scrub and the compaction, set up
/// so that what they remove is left neither in the file nor anywhere else.
fn open_export_copy(copy: &Path) -> anyhow::Result<Connection> {
    let conn = Connection::open_with_flags(
        copy,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .context("opening the exported database copy")?;
    // Before any other work: the compaction, and a statement journal during
    // the scrub, otherwise go to a file in the machine's shared temporary
    // directory once they grow (past the page cache, about 2 MB, for the
    // compaction, and past 64 KiB for a statement journal), and may hold what
    // the scrub is removing (R-JVDBW). A configuration is small enough for
    // memory.
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    // A rollback journal, so the bundle's file is complete on its own and
    // the scrub leaves no `-wal` beside it.
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))?;
    anyhow::ensure!(
        mode.eq_ignore_ascii_case("delete"),
        "the exported database copy kept journal mode {mode}"
    );
    // Zero what the scrub deletes, then rebuild the file in `build_bundle`, so
    // no free page keeps a deleted secret or identity.
    conn.pragma_update(None, "secure_delete", true)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    Ok(conn)
}

/// Scrub, compact and pack the `VACUUM INTO` copy in `dir`.
fn build_bundle(
    dir: &BundleScratch<'_>,
    request: ExportConfigRequest,
    build: &str,
) -> anyhow::Result<ExportedConfigBundle> {
    let copy = dir.path.join(DATABASE_MEMBER);
    std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o600))
        .context("restricting the exported database copy")?;
    let manifest = {
        let mut conn = open_export_copy(&copy)?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        anyhow::ensure!(
            version == SCHEMA_VERSION,
            "the exported database copy is at schema {version}, not {SCHEMA_VERSION}"
        );
        let local_host_templates = scrub(&mut conn, request)?;
        conn.execute_batch("VACUUM")
            .context("compacting the exported database copy")?;
        let manifest = ConfigBundleManifest {
            format: FORMAT.to_string(),
            format_version: FORMAT_VERSION,
            farhelm_version: build.to_string(),
            schema_version: SCHEMA_VERSION,
            includes_credentials: request.include_credentials,
            local_host_templates,
        };
        check_export_loads(&conn, &manifest)?;
        manifest
    };
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut sidecar = copy.clone().into_os_string();
        sidecar.push(suffix);
        anyhow::ensure!(
            !Path::new(&sidecar).exists(),
            "the exported database copy left a {suffix} file"
        );
    }
    let database = std::fs::read(&copy).context("reading the exported database copy")?;
    let bytes = pack(&manifest, &database)?;
    check_export_fits(
        serde_json::to_vec_pretty(&manifest)?.len(),
        database.len(),
        bytes.len(),
    )?;
    Ok(ExportedConfigBundle {
        sha256: sha256_hex(&bytes),
        bytes,
    })
}

/// Refuse an export whose contents the import side would refuse, by running
/// the import's own decode over the scrubbed copy. [`check_export_fits`] covers
/// the size of the file itself.
///
/// A value over a limit can sit in a live `helm.db` that stored it before the
/// limit existed, and that gets the answer that says so. Any other refusal
/// means this helm holds a configuration no import accepts. The export fails
/// with the import's reason, because the alternative is a file the user finds
/// out about only on the machine they moved to.
fn check_export_loads(conn: &Connection, manifest: &ConfigBundleManifest) -> anyhow::Result<()> {
    match decode(conn, manifest) {
        Ok(_) => Ok(()),
        Err(ConfigBundleError::OverLimit(limit)) => Err(ExportTooLarge(limit).into()),
        Err(ConfigBundleError::Invalid(reason) | ConfigBundleError::Malformed(reason)) => {
            Err(ExportNotImportable(reason).into())
        }
        Err(ConfigBundleError::Storage(cause)) => Err(cause),
        Err(refusal) => Err(anyhow::anyhow!(
            "an import would refuse this configuration: {refusal}"
        )),
    }
}

/// Refuse an export that the import side's caps would refuse: a file the user
/// saves as their configuration must be one Farhelm can read back, so the
/// mismatch surfaces when they export, not on the machine they moved to.
fn check_export_fits(manifest: usize, database: usize, bundle: usize) -> anyhow::Result<()> {
    if manifest as u64 <= MAX_MANIFEST_BYTES
        && database as u64 <= MAX_DATABASE_BYTES
        && bundle <= MAX_BUNDLE_BYTES
    {
        Ok(())
    } else {
        Err(ExportTooLarge("the file would be larger than Farhelm can import").into())
    }
}

/// Write the archive: the two members as regular files, mode 0600, owned by
/// nobody in particular and dated at the epoch, so nothing about the exporting
/// account or the time of export rides along in the headers.
fn pack(manifest: &ConfigBundleManifest, database: &[u8]) -> anyhow::Result<Vec<u8>> {
    let manifest = serde_json::to_vec_pretty(manifest).context("encoding the manifest")?;
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut archive = tar::Builder::new(encoder);
    for (name, data) in [
        (MANIFEST_MEMBER, manifest.as_slice()),
        (DATABASE_MEMBER, database),
    ] {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(tar::EntryType::Regular);
        header.set_mode(0o600);
        header.set_uid(0);
        header.set_gid(0);
        header.set_mtime(0);
        header.set_size(data.len() as u64);
        header.set_path(name)?;
        header.set_cksum();
        archive.append(&header, data)?;
    }
    let encoder = archive.into_inner().context("finishing the archive")?;
    encoder.finish().context("compressing the archive")
}

/// The one scrub transaction over the export copy. Returns the names of the
/// templates that ran on this machine's own host, for the manifest.
fn scrub(conn: &mut Connection, request: ExportConfigRequest) -> anyhow::Result<Vec<String>> {
    let tx = conn.transaction()?;
    let present = table_names(&tx)?;
    if let Some(unknown) = present.iter().find(|table| classify(table).is_none()) {
        anyhow::bail!(
            "helm.db holds table {unknown}, which this build does not classify for export"
        );
    }
    let hosts = scrub_hosts(&tx)?;
    if !request.include_ssh_host_tunnels {
        tx.execute("UPDATE hosts SET tunnels_json = NULL", [])?;
    }
    let local_host_templates = scrub_templates(&tx, &hosts)?;
    let mut states = tx.prepare("SELECT name, state_json FROM tensorlake_recipes")?;
    let rows = states
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(states);
    for (name, json) in rows {
        // Whatever the state says (even if it no longer decodes), none of it
        // leaves.
        let state = serde_json::from_str(&json).unwrap_or_default();
        tx.execute(
            "UPDATE tensorlake_recipes SET state_json = ?2 WHERE name = ?1",
            params![name, exported_recipe_state(state)],
        )?;
    }
    if request.include_credentials {
        scrub_credential_identities(&tx)?;
    } else {
        scrub_secrets(&tx)?;
    }
    for (table, role) in TABLES {
        if !present.contains(*table) {
            continue;
        }
        match role {
            Table::Installation | Table::Bookkeeping => {
                tx.execute(&format!("DELETE FROM {table}"), [])?;
            }
            Table::Portable(columns) => {
                for (column, treatment) in *columns {
                    match treatment {
                        Reset(value) => {
                            tx.execute(&format!("UPDATE {table} SET {column} = {value}"), [])?;
                        }
                        Carried | Special => {}
                    }
                }
            }
        }
    }
    // A later release can reserve a shortcut that used to be available.
    // Export the choices this build actually uses so it can import its own
    // file. Read the scrubbed copy, where per-install values are already gone.
    let mut preferences = read_preferences(&tx)?;
    super::unset_invalid_voice_preferences(&mut preferences);
    tx.execute(
        "UPDATE preferences SET voice_shortcut = ?1, voice_preamble = ?2 WHERE singleton = 1",
        params![preferences.voice_shortcut, preferences.voice_preamble],
    )?;
    tx.commit()?;
    Ok(local_host_templates)
}

/// Every table in a database's schema, by name.
fn table_names(conn: &Connection) -> rusqlite::Result<BTreeSet<String>> {
    let mut statement = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
    statement
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<BTreeSet<String>>>()
}

/// What the host scrub learned that the template scrub needs.
struct ScrubbedHosts {
    /// This machine's own install identity before it was cleared.
    local_identity: Option<String>,
    /// The rows that stay in the bundle.
    kept: BTreeSet<HostId>,
    /// The install identities of the environment hosts the scrub dropped,
    /// which a template binding must not carry out either.
    dropped_identities: BTreeSet<String>,
}

/// Drop every environment host row, clear this machine's own identity, and
/// replace every kept row's entry UUID with a placeholder.
fn scrub_hosts(tx: &Transaction<'_>) -> anyhow::Result<ScrubbedHosts> {
    let mut statement = tx.prepare(
        "SELECT id, kind, tensorlake_sandbox, environment_provider, host_identity FROM hosts ORDER BY id",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, HostId>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(statement);
    let mut local_identity = None;
    let mut kept = BTreeSet::new();
    let mut dropped_identities = BTreeSet::new();
    for (id, kind, environment, provider, identity) in rows {
        let kind = HostKind::from_columns(&kind, environment.as_deref(), provider.as_deref())?;
        match kind.config_bundle_role() {
            BundleHostRole::Excluded => {
                dropped_identities.extend(identity);
                tx.execute("DELETE FROM hosts WHERE id = ?1", [id])?;
                continue;
            }
            BundleHostRole::ThisMachine => {
                local_identity = identity;
                tx.execute(
                    "UPDATE hosts SET host_identity = NULL, yolo_without_asking = 0, \
                     commands_without_asking = 0, links_without_asking = 0, \
                     local_links_without_asking = 0, own_sessions_without_asking = 0 WHERE id = ?1",
                    [id],
                )?;
            }
            BundleHostRole::RemoteHost => {}
        }
        // Not UUIDs, so nothing could take one for a real registry entry.
        tx.execute(
            "UPDATE hosts SET entry_uuid = 'exported-host-' || id WHERE id = ?1",
            [id],
        )?;
        kept.insert(id);
    }
    Ok(ScrubbedHosts {
        local_identity,
        kept,
        dropped_identities,
    })
}

/// Unbind templates from this machine's own host (listing them for the
/// manifest, so an import binds them to the importing machine's host), rebind
/// templates bound to a dropped environment host to [`HOST_NOT_EXPORTED`], and
/// park container places on hosts that did not travel on host 0.
fn scrub_templates(tx: &Transaction<'_>, hosts: &ScrubbedHosts) -> anyhow::Result<Vec<String>> {
    let mut statement =
        tx.prepare("SELECT name, fields_json FROM launch_templates ORDER BY name")?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(statement);
    let mut local = Vec::new();
    for (name, json) in rows {
        let mut fields: TemplateFields = serde_json::from_str(&json)
            .map_err(|_| anyhow::anyhow!("a launch template could not be read for export"))?;
        if fields.host.is_some() && fields.host == hosts.local_identity {
            fields.host = None;
            local.push(name.clone());
        } else if fields
            .host
            .as_ref()
            .is_some_and(|host| hosts.dropped_identities.contains(host))
        {
            fields.host = Some(HOST_NOT_EXPORTED.to_string());
        }
        fields.target = fields
            .target
            .map(|target| remap_target(target, |host| hosts.kept.contains(&host).then_some(host)));
        tx.execute(
            "UPDATE launch_templates SET fields_json = ?2 WHERE name = ?1",
            params![name, serde_json::to_string(&fields)?],
        )?;
    }
    Ok(local)
}

/// A stored launch target with its place moved through `map`; see
/// [`farhelm_proto::Place::remap_host_id`] for what an unmapped host becomes.
pub(super) fn remap_target(
    target: LaunchTarget,
    map: impl FnOnce(HostId) -> Option<HostId>,
) -> LaunchTarget {
    match target {
        LaunchTarget::Environment { recipe, place } => LaunchTarget::Environment {
            recipe,
            place: place.remap_host_id(map),
        },
    }
}

/// With credentials included: keep every secret, but replace what identifies
/// this installation's copy of each (the incarnation an SSH host's delivery
/// stamps compare against) with placeholders, which an import replaces.
fn scrub_credential_identities(tx: &Transaction<'_>) -> anyhow::Result<()> {
    tx.execute(
        "UPDATE credentials SET incarnation = 'exported-credential-' || rowid",
        [],
    )?;
    Ok(())
}

/// Without credentials: delete the named catalog, clear every reference to it
/// (keeping API endpoint base URLs), strip the ntfy token and topic (turning
/// alerts off, R-7YYNM) and the Tensorlake API key.
fn scrub_secrets(tx: &Transaction<'_>) -> anyhow::Result<()> {
    tx.execute("DELETE FROM credentials", [])?;

    let mut statement = tx.prepare("SELECT name, spec_json FROM tensorlake_recipes")?;
    let recipes = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(statement);
    for (name, json) in recipes {
        let recipe: Recipe = serde_json::from_str(&json)
            .map_err(|_| anyhow::anyhow!("a recipe could not be read for export"))?;
        tx.execute(
            "UPDATE tensorlake_recipes SET spec_json = ?2 WHERE name = ?1",
            params![
                name,
                serde_json::to_string(&recipe_without_token_names(recipe))?
            ],
        )?;
    }

    let mut statement =
        tx.prepare("SELECT id, credentials_json FROM hosts WHERE credentials_json IS NOT NULL")?;
    let hosts = statement
        .query_map([], |row| {
            Ok((row.get::<_, HostId>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(statement);
    for (id, json) in hosts {
        // A value that does not decode selects nothing for delivery either;
        // dropping it loses nothing a reader could use.
        let choices = serde_json::from_str::<StoredHostCredentials>(&json)
            .map(host_credentials_without_token_names)
            .ok()
            .filter(|choices| !choices.is_empty())
            .map(|choices| serde_json::to_string(&choices))
            .transpose()?;
        tx.execute(
            "UPDATE hosts SET credentials_json = ?2 WHERE id = ?1",
            params![id, choices],
        )?;
    }

    let json: String = tx.query_row(
        "SELECT config FROM ntfy_alerts WHERE singleton = 1",
        [],
        |row| row.get(0),
    )?;
    let config: crate::ntfy::Config = serde_json::from_str(&json)
        .map_err(|_| anyhow::anyhow!("the ntfy settings could not be read for export"))?;
    tx.execute(
        "UPDATE ntfy_alerts SET config = ?1 WHERE singleton = 1",
        [serde_json::to_string(&ntfy_without_credentials(config))?],
    )?;

    let json: String = tx.query_row(
        "SELECT config FROM tensorlake_account WHERE singleton = 1",
        [],
        |row| row.get(0),
    )?;
    let crate::tensorlake::config::Config {
        api_key: _,
        create_without_asking,
    } = serde_json::from_str(&json)
        .map_err(|_| anyhow::anyhow!("the Tensorlake settings could not be read for export"))?;
    tx.execute(
        "UPDATE tensorlake_account SET config = ?1 WHERE singleton = 1",
        [serde_json::to_string(&crate::tensorlake::config::Config {
            api_key: None,
            create_without_asking,
        })?],
    )?;
    Ok(())
}

/// A recipe without its named token references; API endpoint base URLs stay.
fn recipe_without_token_names(recipe: Recipe) -> Recipe {
    let Recipe {
        label,
        size,
        base,
        packages,
        claude,
        codex,
        github_token_credential: _,
        tunnels,
    } = recipe;
    Recipe {
        label,
        size,
        base,
        packages,
        claude: claude.map(endpoint_without_token_name),
        codex: codex.map(endpoint_without_token_name),
        github_token_credential: None,
        tunnels,
    }
}

/// An ordinary SSH host's choices without named token references.
fn host_credentials_without_token_names(choices: StoredHostCredentials) -> StoredHostCredentials {
    let StoredHostCredentials {
        claude,
        codex,
        github_token_credential: _,
    } = choices;
    StoredHostCredentials {
        claude: claude.map(endpoint_without_token_name),
        codex: codex.map(endpoint_without_token_name),
        github_token_credential: None,
    }
}

/// An endpoint choice that keeps its base URL and names no token.
fn endpoint_without_token_name(endpoint: StoredEndpoint) -> StoredEndpoint {
    let StoredEndpoint {
        base_url,
        token_credential: _,
    } = endpoint;
    StoredEndpoint {
        base_url,
        token_credential: None,
    }
}

/// ntfy settings without the access token or topic, which together let anyone
/// read or post this user's alerts. Alerts are off without a topic (R-7YYNM).
///
/// The blocked-agent instruction is independent of ntfy, but a setting saved
/// before it had its own switch means "ask while alerts and the blocked switch
/// are on" (R-8FHWR, R-8X42V). Turning alerts off would silently change that
/// answer, so the current answer is written down first.
fn ntfy_without_credentials(config: crate::ntfy::Config) -> crate::ntfy::Config {
    let crate::ntfy::Config { settings, token: _ } = config;
    let ask_agents_when_blocked = Some(settings.asks_agents_when_blocked());
    let farhelm_proto::ntfy::Settings {
        enabled: _,
        server_url,
        topic: _,
        priority,
        token_set: _,
        notify_waiting,
        notify_blocked,
        custom_blocked_criteria,
        ask_agents_when_blocked: _,
        grace_period_secs,
        quiet_hours,
    } = settings;
    crate::ntfy::Config {
        settings: farhelm_proto::ntfy::Settings {
            enabled: false,
            server_url,
            topic: String::new(),
            priority,
            token_set: false,
            notify_waiting,
            notify_blocked,
            custom_blocked_criteria,
            ask_agents_when_blocked,
            grace_period_secs,
            quiet_hours,
        },
        token: None,
    }
}

// ---- Load ------------------------------------------------------------------

/// Everything an import writes, decoded and validated. No `Debug`: it may hold
/// credentials.
struct BundleContents {
    local: BundleLocalHost,
    ssh_hosts: Vec<BundleSshHost>,
    preferences: Preferences,
    checkout: CheckoutSettings,
    checkout_hosts: Vec<CheckoutHostOverride>,
    templates: Vec<(String, TemplateFields)>,
    custom_agents: Vec<BundleCustomAgent>,
    credentials: Vec<BundleCredential>,
    recipes: Vec<BundleRecipe>,
    ntfy: crate::ntfy::Config,
    tensorlake: crate::tensorlake::config::Config,
    /// Oldest first, as they are re-recorded.
    repositories: Vec<String>,
}

/// The per-host permission switches, which travel with every kept row. The
/// default grants nothing.
#[derive(Clone, Copy, Default)]
struct HostPermissions {
    yolo: bool,
    commands: bool,
    links: bool,
    local_links: bool,
    own_sessions: bool,
}

/// The exporting machine's own row: only its name and appearance. Its
/// identity and its permission grants never travel; the importing machine
/// keeps its own, since a grant judged the install that made it (R-SFYZQ).
struct BundleLocalHost {
    source_id: HostId,
    alias: Option<String>,
    icon: Option<String>,
    color: Option<String>,
}

/// An ordinary SSH host as the bundle describes it.
struct BundleSshHost {
    source_id: HostId,
    destination: String,
    remote_farhelm: Option<String>,
    remote_state_dir: Option<String>,
    host_identity: Option<String>,
    alias: Option<String>,
    icon: Option<String>,
    color: Option<String>,
    permissions: HostPermissions,
    tailscale: bool,
    credentials: Option<StoredHostCredentials>,
    tunnels: Vec<Tunnel>,
}

impl BundleSshHost {
    /// Whether this remote row names the importing machine itself, whose own
    /// identity is `local_identity`. The import then strips the row's
    /// identity, so nothing pins it to an installation any more, and with it
    /// everything that trusted that installation (R-YQD2C).
    ///
    /// The counts shown before and after an import and the rows it writes all
    /// ask this one question, so the confirmation can't promise tunnels the
    /// import then drops. A machine without an identity yet collides with
    /// nothing. Only an inspection can ask for one, since
    /// [`destination_blockers`] keeps an import from running there.
    fn collides_with(&self, local_identity: Option<&str>) -> bool {
        self.host_identity.is_some() && self.host_identity.as_deref() == local_identity
    }
}

/// The shared checkout settings row.
struct CheckoutSettings {
    root: Option<String>,
    post_clone: Option<String>,
    claude_trust: bool,
    codex_trust: bool,
    muse_trust: bool,
    pi_trust: bool,
    keep_spare: bool,
    antigravity_trust: bool,
    grok_hook_setup: bool,
    antigravity_hook_setup: bool,
    grok_trust: bool,
}

/// One host's checkout override, by the bundle's host ID.
struct CheckoutHostOverride {
    source_host: HostId,
    root: Option<String>,
    post_clone: Option<String>,
}

/// One custom agent registration.
struct BundleCustomAgent {
    id: String,
    spec_json: String,
    remembered_wrapper_prefix: Option<String>,
}

/// One named credential, secret included.
struct BundleCredential {
    name: String,
    kind: String,
    secret: String,
}

/// One recipe, normalized through the save path.
struct BundleRecipe {
    name: String,
    spec: Recipe,
    created_at: i64,
    updated_at: i64,
}

/// Unpack, open defensively, migrate if older, and decode.
fn load_bundle(
    bytes: &[u8],
    sha256: String,
    scratch_parent: &Path,
) -> Result<LoadedConfigBundle, ConfigBundleError> {
    let (manifest, database) = unpack(bytes)?;
    let manifest = parse_manifest(&manifest)?;
    if !database.starts_with(b"SQLite format 3\0") {
        return Err(ConfigBundleError::Malformed(
            "this configuration file's database is not a database",
        ));
    }
    let dir = scratch_dir(scratch_parent).map_err(ConfigBundleError::Storage)?;
    let path = dir.path.join(DATABASE_MEMBER);
    // R-039HR: never hand SQLite a converted path, as the export does.
    let path_text = path
        .to_str()
        .context("the helm's state directory path is not valid UTF-8")
        .map_err(ConfigBundleError::Storage)?;
    {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .context("creating the bundle's scratch database")
            .map_err(ConfigBundleError::Storage)?;
        file.write_all(&database)
            .context("writing the bundle's scratch database")
            .map_err(ConfigBundleError::Storage)?;
    }
    drop(database);
    let mut conn = open_untrusted(path_text)?;
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|_| {
            ConfigBundleError::Malformed("this configuration file's database is damaged")
        })?;
    if version <= 0 || version > SCHEMA_VERSION {
        return Err(ConfigBundleError::UnsupportedSchema {
            exported_version: manifest.farhelm_version,
        });
    }
    if version != manifest.schema_version {
        return Err(ConfigBundleError::Malformed(
            "this configuration file's manifest does not describe its database",
        ));
    }
    if version < SCHEMA_VERSION {
        apply_schema(&mut conn, MIGRATION_BUILD).map_err(|_| {
            ConfigBundleError::Malformed(
                "this configuration file's database could not be brought up to this Farhelm's format",
            )
        })?;
    }
    check_schema(&conn)?;
    let contents = decode(&conn, &manifest)?;
    drop(conn);
    drop(dir);
    Ok(LoadedConfigBundle {
        sha256,
        manifest,
        contents,
    })
}

/// A reader that fails once more than `left` bytes have come out of `inner`, so
/// a small compressed bundle cannot expand without bound whatever the tar reader
/// does with the bytes. It fails instead of ending the stream there, as
/// [`std::io::Read::take`] would, because the tar reader can take an early end
/// for the archive's own.
struct Bounded<R> {
    inner: R,
    left: u64,
}

impl<R: std::io::Read> std::io::Read for Bounded<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buf)?;
        let Some(left) = self.left.checked_sub(read as u64) else {
            // The bytes just read are lost to the caller, so a retry must not
            // carry on after them.
            self.left = 0;
            return Err(std::io::ErrorKind::InvalidData.into());
        };
        self.left = left;
        Ok(read)
    }
}

/// The two members' bytes, refusing anything but exactly two regular files
/// with exactly the expected names, each within its cap.
///
/// The archive is read raw, so a PAX or GNU long-name or long-link header
/// arrives as an entry of its own and is refused as not a plain file. Outside
/// raw mode the tar reader takes those headers in itself, reading their whole
/// content into memory before yielding anything this function could check. An
/// export never has them, but a bundle repacked with an ordinary archive tool
/// may, and is refused too.
fn unpack(bytes: &[u8]) -> Result<(Vec<u8>, Vec<u8>), ConfigBundleError> {
    const NOT_A_BUNDLE: ConfigBundleError =
        ConfigBundleError::Malformed("this is not a Farhelm configuration file");
    let mut archive = tar::Archive::new(Bounded {
        inner: flate2::read::GzDecoder::new(bytes),
        left: MAX_UNPACKED_BYTES,
    });
    let mut manifest = None;
    let mut database = None;
    let entries = archive.entries().map_err(|_| NOT_A_BUNDLE)?.raw(true);
    for entry in entries {
        let entry = entry.map_err(|_| NOT_A_BUNDLE)?;
        if entry.header().entry_type() != tar::EntryType::Regular {
            return Err(ConfigBundleError::Malformed(
                "this configuration file holds something other than plain files",
            ));
        }
        let (slot, cap) = match &*entry.path_bytes() {
            b"manifest.json" => (&mut manifest, MAX_MANIFEST_BYTES),
            b"helm.db" => (&mut database, MAX_DATABASE_BYTES),
            _ => {
                return Err(ConfigBundleError::Malformed(
                    "this configuration file holds files Farhelm does not export",
                ));
            }
        };
        if slot.is_some() {
            return Err(ConfigBundleError::Malformed(
                "this configuration file holds a file twice",
            ));
        }
        let declared = entry.header().size().map_err(|_| NOT_A_BUNDLE)?;
        if declared > cap {
            return Err(ConfigBundleError::Malformed(
                "this configuration file holds a file larger than Farhelm exports",
            ));
        }
        let mut data = Vec::new();
        entry
            .take(cap + 1)
            .read_to_end(&mut data)
            .map_err(|_| NOT_A_BUNDLE)?;
        if data.len() as u64 > cap {
            return Err(ConfigBundleError::Malformed(
                "this configuration file holds a file larger than Farhelm exports",
            ));
        }
        *slot = Some(data);
    }
    match (manifest, database) {
        (Some(manifest), Some(database)) => Ok((manifest, database)),
        _ => Err(ConfigBundleError::Malformed(
            "this configuration file is missing part of the configuration",
        )),
    }
}

/// The manifest, strictly decoded and checked.
fn parse_manifest(bytes: &[u8]) -> Result<ConfigBundleManifest, ConfigBundleError> {
    let manifest: ConfigBundleManifest = serde_json::from_slice(bytes).map_err(|_| {
        ConfigBundleError::Malformed("this configuration file's manifest could not be read")
    })?;
    if manifest.format != FORMAT {
        return Err(ConfigBundleError::Malformed(
            "this is not a Farhelm configuration file",
        ));
    }
    if manifest.format_version != FORMAT_VERSION {
        return Err(ConfigBundleError::Malformed(
            "this configuration file uses a layout this Farhelm cannot read",
        ));
    }
    // Shown back to the user in the confirmation dialog: short printable
    // ASCII only, so it cannot carry control sequences or hide text (R-XQSR9).
    let version = &manifest.farhelm_version;
    if version.is_empty()
        || version.len() > MAX_VERSION_LEN
        || !version.bytes().all(|byte| (0x20..=0x7e).contains(&byte))
    {
        return Err(ConfigBundleError::Malformed(
            "this configuration file names its Farhelm version in an unexpected form",
        ));
    }
    let mut seen = BTreeSet::new();
    if !manifest
        .local_host_templates
        .iter()
        .all(|name| template_name_is_valid(name) && seen.insert(name))
    {
        return Err(ConfigBundleError::Malformed(
            "this configuration file's manifest lists a template name that is not valid",
        ));
    }
    Ok(manifest)
}

/// Open the scratch copy with SQLite's protections for an untrusted file: no
/// create, no URI interpretation, defensive mode (no writes to the schema
/// itself), no functions with side effects from schema objects, and page
/// checks while reading. A file that fails an integrity check, or holds a
/// trigger or view (this schema has neither, and either would run during the
/// migration or the decode), is refused.
fn open_untrusted(path: &str) -> Result<Connection, ConfigBundleError> {
    const DAMAGED: ConfigBundleError =
        ConfigBundleError::Malformed("this configuration file's database is damaged");
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|_| DAMAGED)?;
    // From open onward SQLite is reading the supplied file. Even setup
    // failures here must not reach the local storage logger (R-XQSR9).
    conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)
        .map_err(|_| DAMAGED)?;
    conn.set_db_config(
        rusqlite::config::DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA,
        false,
    )
    .map_err(|_| DAMAGED)?;
    conn.pragma_update(None, "trusted_schema", false)
        .map_err(|_| DAMAGED)?;
    conn.pragma_update(None, "cell_size_check", true)
        .map_err(|_| DAMAGED)?;
    conn.pragma_update(None, "foreign_keys", true)
        .map_err(|_| DAMAGED)?;
    let check: String = conn
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|_| DAMAGED)?;
    if check != "ok" {
        return Err(DAMAGED);
    }
    let executable: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type IN ('trigger', 'view')",
            [],
            |row| row.get(0),
        )
        .map_err(|_| DAMAGED)?;
    if executable != 0 {
        return Err(ConfigBundleError::Malformed(
            "this configuration file's database holds objects Farhelm never exports",
        ));
    }
    Ok(conn)
}

/// Refuse a database whose schema is not exactly the one this build creates.
///
/// Runs after any migration, so the bundle is compared with a fresh
/// current-schema database made in memory by the same [`apply_schema`]. The
/// typed decode trusts the schema's constraints (one row for this machine, one
/// row per destination and per identity, the primary keys), and a crafted file
/// could drop them, add an index or table, or swap a table for a virtual one;
/// any of those would otherwise reach the import's inserts and fail there as a
/// storage error instead of a refusal.
fn check_schema(conn: &Connection) -> Result<(), ConfigBundleError> {
    const DIFFERENT: ConfigBundleError = ConfigBundleError::Malformed(
        "this configuration file's database is not laid out the way Farhelm exports it",
    );
    let mut expected =
        Connection::open_in_memory().map_err(|error| ConfigBundleError::Storage(error.into()))?;
    apply_schema(&mut expected, MIGRATION_BUILD).map_err(ConfigBundleError::Storage)?;
    let expected =
        schema_objects(&expected).map_err(|error| ConfigBundleError::Storage(error.into()))?;
    let actual = schema_objects(conn).map_err(|_| DIFFERENT)?;
    if actual != expected {
        return Err(DIFFERENT);
    }
    Ok(())
}

/// Every schema object outside SQLite's own (`sqlite_` names: statistics, the
/// sequence table and the automatic indexes a table's text already implies),
/// as `(type, name, table, normalized SQL)`.
///
/// The SQL is normalized because the migration ladder and the fresh-create
/// path agree on the schema but not on its text: `ALTER TABLE ADD COLUMN`
/// keeps the statement's own spacing, and the fresh path's DDL carries `--`
/// comments. The store's `a_migrated_database_matches_a_freshly_created_one`
/// test pins that the two agree after exactly this normalization (strip `--`
/// comments, collapse whitespace, drop a space before `,` or `)`), which is
/// safe for this schema because none of its string literals contain `--` or
/// whitespace.
///
/// A crafted file cannot use the normalization to hide a difference. Outside
/// string literals, a comment it strips is a comment to SQLite too, and the
/// whitespace it collapses is whitespace to SQLite too. That is why it splits on
/// ASCII whitespace only: SQLite reads any other space, such as U+00A0, as
/// part of a name. SQLite also stops reading at a NUL, even inside a comment,
/// so a text with one is left as it is and matches nothing: normalized, what
/// follows the NUL would count here and not for SQLite. Inside a literal it can
/// fold repeated whitespace, but this schema has no literal where that would
/// matter.
fn schema_objects(conn: &Connection) -> rusqlite::Result<Vec<[String; 4]>> {
    fn normalize(sql: &str) -> String {
        if sql.contains('\0') {
            return sql.to_owned();
        }
        sql.lines()
            .map(|line| line.split("--").next().unwrap_or_default())
            .flat_map(str::split_ascii_whitespace)
            .collect::<Vec<_>>()
            .join(" ")
            .replace(" ,", ",")
            .replace(" )", ")")
    }
    let mut statement = conn.prepare(
        "SELECT type, name, tbl_name, COALESCE(sql, '') FROM sqlite_master \
         WHERE substr(name, 1, 7) != 'sqlite_' ORDER BY type, name",
    )?;
    statement
        .query_map([], |row| {
            Ok([
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                normalize(&row.get::<_, String>(3)?),
            ])
        })?
        .collect()
}

/// Whether `name` is a template name a save would accept: the name rules of
/// `check_template_shape`, applied to a template with no fields (as the
/// preference route checks number-key bindings), so the decode shares the
/// save path's rules without applying its field checks to stored templates.
fn template_name_is_valid(name: &str) -> bool {
    check_template_shape(&LaunchTemplate {
        name: name.to_owned(),
        fields: TemplateFields::default(),
    })
    .is_ok()
}

/// Turn a decode failure into a fixed, table-level refusal. Neither the
/// decoder's message nor the value reaches it.
fn refuse<T, E>(result: Result<T, E>, reason: &'static str) -> Result<T, ConfigBundleError> {
    result.map_err(|_| ConfigBundleError::Invalid(reason))
}

/// Turn a refused host value into this module's fixed refusals: over the
/// length limit, or otherwise not valid (`reason`). The store's own refusal
/// repeats the value in the second case, so it is dropped (R-TD045).
fn refuse_host_value(
    result: Result<(), HostStoreError>,
    reason: &'static str,
) -> Result<(), ConfigBundleError> {
    result.map_err(|refusal| match refusal {
        HostStoreError::HostValueTooLong(_) => ConfigBundleError::OverLimit(
            "a remote host's SSH destination, Farhelm path or state folder is longer than 4096 bytes",
        ),
        _ => ConfigBundleError::Invalid(reason),
    })
}

/// Check a wrapper prefix the way a live save does, telling a malformed one
/// apart from one over the size limits.
fn check_bundle_wrapper(words: &[String]) -> Result<(), ConfigBundleError> {
    refuse(
        farhelm_proto::check_wrapper_prefix_shape(Some(words)),
        "a wrapper prefix in the bundle is not valid",
    )?;
    farhelm_proto::check_wrapper_prefix(Some(words)).map_err(|_| {
        ConfigBundleError::OverLimit(
            "a wrapper prefix is longer than 16 KiB or has more than 256 words",
        )
    })
}

/// Decode and validate every record an import writes, and cap what they would
/// push to the app. An export runs this on its own scrubbed copy too
/// ([`check_export_loads`]).
fn decode(
    conn: &Connection,
    manifest: &ConfigBundleManifest,
) -> Result<BundleContents, ConfigBundleError> {
    let (local, ssh_hosts) = decode_hosts(conn)?;
    let preferences = decode_preferences(conn)?;
    let (checkout, checkout_hosts) = decode_checkout(conn, &local, &ssh_hosts)?;
    let templates = decode_templates(conn, manifest)?;
    let custom_agents = decode_custom_agents(conn)?;
    let credentials = decode_credentials(conn)?;
    let recipes = decode_recipes(conn)?;
    for host in &ssh_hosts {
        if let Some(choices) = &host.credentials
            && refuse(
                choices.check_references(conn),
                "the bundle's hosts could not be read",
            )?
            .is_some()
        {
            return Err(ConfigBundleError::Invalid(
                "a remote host in the bundle uses a credential the bundle does not hold",
            ));
        }
    }
    let ntfy = decode_ntfy(conn)?;
    let tensorlake = decode_tensorlake(conn)?;
    let repositories = decode_repositories(conn)?;
    let contents = BundleContents {
        local,
        ssh_hosts,
        preferences,
        checkout,
        checkout_hosts,
        templates,
        custom_agents,
        credentials,
        recipes,
        ntfy,
        tensorlake,
        repositories,
    };
    // The confirmation dialog tells the user whether the bundle carries
    // credentials from the manifest, so a manifest that says it does not must
    // be telling the truth: otherwise an import would install secrets (or a
    // topic that publishes the user's alerts) the user was told were absent.
    if !manifest.includes_credentials && carries_credentials(&contents) {
        return Err(ConfigBundleError::Malformed(
            "this configuration file says it holds no credentials but its database holds some",
        ));
    }
    if pushed_bytes(&contents).total() > MAX_PUSHED_BYTES {
        return Err(ConfigBundleError::OverLimit(
            "the configuration exceeds Farhelm's 32 MiB limit for hosts, launch templates, recipes, and other \
             settings",
        ));
    }
    Ok(contents)
}

// The measurement behind MAX_PUSHED_BYTES.

/// JSON punctuation around one entry (`{"key":,"value":},` and the order
/// list's comma), rounded up.
const ENTRY_FRAMING_BYTES: u64 = 32;
/// A collection's metadata and its share of the message's framing, rounded
/// up.
const COLLECTION_FRAMING_BYTES: u64 = 1024;
/// Room per host for what the helm adds that its configuration does not
/// decide: the connection state, the container check and the counters.
const HOST_ALLOWANCE_BYTES: u64 = 1024;
/// Room for the preferences each machine keeps to itself, which an export
/// scrubs and the destination adds back: the visit history (32 sessions), the
/// last selected session, the last container host and the microphone.
const PREFERENCES_ALLOWANCE_BYTES: u64 = 16 * 1024;
/// Room per pair of recipe and place for the reason the place cannot be used
/// now, which the entry and its creation proposal both carry.
///
/// Usually that is a short fixed sentence, but it can quote about 2,000
/// characters of a failed container check, twice. That is over this room. It
/// is still kept large, because unlike other text a running helm adds, this
/// is repeated for every recipe at the host: with 2 KiB here, a
/// configuration at the cap stays under the app's limit even if every place
/// has such a reason in plain text.
const RECIPE_PLACE_ALLOWANCE_BYTES: u64 = 2 * 1024;

/// What [`pushed_bytes`] counted, by collection, so that a test can compare
/// each one with what a helm sends. In a single total, one collection's
/// allowances would hide a field forgotten in another.
pub(crate) struct PushedBytes {
    pub(crate) hosts: u64,
    pub(crate) preferences: u64,
    pub(crate) templates: u64,
    pub(crate) custom_agents: u64,
    pub(crate) recipes: u64,
    pub(crate) recipe_places: u64,
}

impl PushedBytes {
    /// All collections together, which is what [`MAX_PUSHED_BYTES`] caps.
    fn total(&self) -> u64 {
        let Self {
            hosts,
            preferences,
            templates,
            custom_agents,
            recipes,
            recipe_places,
        } = *self;
        [
            hosts,
            preferences,
            templates,
            custom_agents,
            recipes,
            recipe_places,
        ]
        .into_iter()
        .fold(0, u64::saturating_add)
    }
}

/// An upper bound on the JSON a helm holding `contents` sends the app for
/// them when it connects.
///
/// It counts JSON rather than stored text because the app's 64 MiB limit
/// applies to the JSON (R-5CAC5). The two can differ widely: a control
/// character, which old templates may hold (R-GAE06), takes one byte stored
/// and six sent. It counts the entries the helm would build, not the rows,
/// because the helm adds to them. A host's destination is repeated as its
/// name. Each recipe gets an entry at every place that can run it (R-ZE775),
/// and for a container recipe that is every SSH host, so a small file with
/// many of both can push far more than it stores.
///
/// Values the destination decides (host IDs, its own machine's identity) are
/// counted at their longest. Text a running helm adds later, such as
/// connection failures, build output and the state of open tunnels, is not
/// counted: the other half of the app's limit is for that. Import and export
/// share this measurement, so neither accepts what the other refuses
/// (R-YDKKK). Adds up lengths only and never builds the recipe places
/// product, since the input may be crafted to make it enormous.
fn pushed_bytes(contents: &BundleContents) -> PushedBytes {
    let BundleContents {
        local,
        ssh_hosts,
        preferences,
        templates,
        custom_agents,
        recipes,
        // Served on request, never pushed.
        checkout: _,
        checkout_hosts: _,
        credentials: _,
        ntfy: _,
        tensorlake: _,
        repositories: _,
    } = contents;
    let hosts = ssh_hosts
        .iter()
        .map(ssh_host_view)
        .chain([local_host_view(local)])
        .map(|view| {
            entry_bytes(&view.id.to_string(), json_bytes(&view))
                .saturating_add(HOST_ALLOWANCE_BYTES)
        });
    let templates = templates.iter().map(|(name, fields)| {
        let template = LaunchTemplate {
            name: name.clone(),
            fields: imported_template(
                fields.clone(),
                // Every template without a place of its own is counted as if
                // it ran on the exporting machine, and so gets the longest
                // identity as its host. That overcounts the ones that did not.
                fields.host.is_none() && fields.launch_target().is_none(),
                &longest_identity(),
                |_| Some(HostId::MAX),
            ),
        };
        entry_bytes(name, json_bytes(&template))
    });
    let custom_agents = custom_agents
        .iter()
        .map(|agent| entry_bytes(&agent.id, agent.spec_json.len() as u64));
    let podman_places = (ssh_hosts.len() as u64).saturating_add(1);
    let recipe_places = recipes
        .iter()
        .map(|recipe| recipe_places_bytes(recipe, podman_places));
    let recipes = recipes.iter().map(|recipe| {
        let view = recipe
            .spec
            .view(&recipe.name, unbuilt_tensorlake_details(), false);
        entry_bytes(&recipe.name, json_bytes(&view))
    });
    PushedBytes {
        hosts: collection_bytes(hosts),
        preferences: collection_bytes(
            [json_bytes(preferences), PREFERENCES_ALLOWANCE_BYTES].into_iter(),
        ),
        templates: collection_bytes(templates),
        custom_agents: collection_bytes(custom_agents),
        recipes: collection_bytes(recipes),
        recipe_places: collection_bytes(recipe_places),
    }
}

/// One collection holding entries of these sizes.
fn collection_bytes(entries: impl Iterator<Item = u64>) -> u64 {
    entries.fold(COLLECTION_FRAMING_BYTES, u64::saturating_add)
}

/// One collection entry whose value is `value` bytes of JSON: the keyed entry
/// itself and its key's second appearance in the collection's order list.
fn entry_bytes(key: &str, value: u64) -> u64 {
    json_bytes(key)
        .saturating_mul(2)
        .saturating_add(value)
        .saturating_add(ENTRY_FRAMING_BYTES)
}

/// The length of `value` as JSON, counted without keeping the text.
fn json_bytes<T: serde::Serialize + ?Sized>(value: &T) -> u64 {
    struct Count(u64);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self.0.saturating_add(bytes.len() as u64);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    // A value that cannot be serialized could not be pushed either; counting
    // it as over any limit refuses it.
    serde_json::to_writer(&mut count, value).map_or(u64::MAX, |()| count.0)
}

/// A host identity as long as any this module accepts, for counting a binding
/// or an own host whose real identity only the destination knows.
fn longest_identity() -> String {
    "x".repeat(MAX_HOST_IDENTITY_LEN)
}

/// An ordinary SSH host as the app would be sent it before it connects.
fn ssh_host_view(host: &BundleSshHost) -> HostView {
    let kind = HostKind::Ssh;
    HostView {
        destination: Some(host.destination.clone()),
        name: crate::aggregate::host_display_name(
            kind,
            Some(&host.destination),
            host.alias.as_deref(),
            None,
        ),
        kind: "ssh".to_string(),
        tailscale: host.tailscale,
        identity: Some(host.host_identity.clone().unwrap_or_else(longest_identity)),
        remote_farhelm: host.remote_farhelm.clone(),
        remote_state_dir: host.remote_state_dir.clone(),
        outbound_tunnels: Some(host.tunnels.clone()),
        credentials: Some(
            host.credentials
                .as_ref()
                .map(StoredHostCredentials::view)
                .unwrap_or_default(),
        ),
        ..host_view_frame(
            host.alias.as_deref(),
            host.icon.as_deref(),
            host.color.as_deref(),
        )
    }
}

/// The machine's own host as the app would be sent it.
fn local_host_view(local: &BundleLocalHost) -> HostView {
    host_view_frame(
        local.alias.as_deref(),
        local.icon.as_deref(),
        local.color.as_deref(),
    )
}

/// The fields every host shares, filled in for the machine's own host.
///
/// Written out field by field, without a default, so that a field added to
/// [`HostView`] does not compile until someone decides whether it comes from
/// the configuration and has to be counted. The permission switches are
/// `false` because that is the longer word.
fn host_view_frame(alias: Option<&str>, icon: Option<&str>, color: Option<&str>) -> HostView {
    HostView {
        id: HostId::MAX,
        // Never sent.
        entry_uuid: String::new(),
        kind: "local".to_string(),
        tailscale: false,
        is_session_owned: false,
        environment: None,
        container_check: None,
        destination: None,
        alias: alias.map(str::to_owned),
        name: crate::aggregate::host_display_name(HostKind::Local, None, alias, None),
        identity: Some(longest_identity()),
        remote_farhelm: None,
        remote_state_dir: None,
        yolo_without_asking: false,
        commands_without_asking: false,
        own_sessions_without_asking: false,
        links_without_asking: false,
        local_links_without_asking: false,
        icon: icon.and_then(|word| word.parse().ok()).unwrap_or_default(),
        color: color.and_then(|word| word.parse().ok()).unwrap_or_default(),
        // What the running helm adds is in HOST_ALLOWANCE_BYTES.
        state: HostStateView::Connecting {
            attempt: u32::MAX,
            stage: ConnectionStage::ConnectingToSupervisor,
            last_error: None,
        },
        connection_failure: None,
        retry_probe: None,
        incarnation: u64::MAX,
        trash_epoch: u64::MAX,
        wake_outcome: None,
        removal_outcome: None,
        credentials: None,
        credential_warning: None,
        provisioning_warning: None,
        outbound_tunnels: None,
        tunnels: None,
    }
}

/// Everything the recipe places collection holds for one recipe, on a machine
/// with `podman_places` hosts that can run containers.
///
/// Measures one entry per provider the recipe supports and multiplies.
/// [`example_place`] chooses that entry's place and says how many there are.
fn recipe_places_bytes(recipe: &BundleRecipe, podman_places: u64) -> u64 {
    use farhelm_proto::{ProviderKind, RecipePlaceView};
    ProviderKind::ALL
        .iter()
        .copied()
        .filter(|provider| recipe.spec.base.supports(*provider))
        .map(|provider| {
            let ExamplePlace {
                place,
                details,
                count,
            } = example_place(provider, podman_places);
            let view = RecipePlaceView {
                recipe: recipe.name.clone(),
                place,
                creation: place_proposals(recipe, place),
                details,
                ready: false,
                building: false,
                reason: None,
                unavailable_reason: None,
                duplicate_identity: None,
                built_at: None,
                prepared_at: None,
                step: None,
                cleanup_pending: false,
            };
            entry_bytes(
                &RecipePlaceView::key(&recipe.name, place),
                json_bytes(&view),
            )
            .saturating_add(RECIPE_PLACE_ALLOWANCE_BYTES)
            .saturating_mul(count)
        })
        .fold(0, u64::saturating_add)
}

/// The creation proposals a recipe's entry carries at `place`. Counts one per
/// kind of ownership, although a container host offers only session
/// containers, so this stays an upper bound without repeating that rule.
fn place_proposals(
    recipe: &BundleRecipe,
    place: farhelm_proto::Place,
) -> Vec<farhelm_proto::environment::CreationProposal> {
    use farhelm_proto::environment::{CreationOwnership, CreationProposal, CreationScope};
    [CreationOwnership::Session, CreationOwnership::Standalone]
        .into_iter()
        .map(|ownership| CreationProposal {
            scope: CreationScope::new(&recipe.name, place, ownership, recipe.spec.size),
            skip_authorized: false,
            needs_build: false,
            needs_prepare: false,
            unavailable_reason: None,
            duplicate_identity: None,
        })
        .collect()
}

/// Whether decoded contents hold anything an export without credentials
/// removes: a named credential, a reference to one, the ntfy token or topic,
/// or the Tensorlake API key.
fn carries_credentials(contents: &BundleContents) -> bool {
    let names_token = |endpoint: Option<&StoredEndpoint>| {
        endpoint.is_some_and(|endpoint| endpoint.token_credential.is_some())
    };
    !contents.credentials.is_empty()
        || contents.ntfy.token.is_some()
        || !contents.ntfy.settings.topic.is_empty()
        || contents.tensorlake.api_key.is_some()
        || contents.recipes.iter().any(|recipe| {
            names_token(recipe.spec.claude.as_ref())
                || names_token(recipe.spec.codex.as_ref())
                || recipe.spec.github_token_credential.is_some()
        })
        || contents.ssh_hosts.iter().any(|host| {
            host.credentials.as_ref().is_some_and(|choices| {
                names_token(choices.claude.as_ref())
                    || names_token(choices.codex.as_ref())
                    || choices.github_token_credential.is_some()
            })
        })
}

/// The registry: exactly one row for the exporting machine (R-FMHRZ), and
/// ordinary SSH hosts with valid, distinct destinations, names and identities.
/// Only an ordinary SSH host may carry outbound tunnels. Its list must pass
/// the same checks as a save before it can contribute to the confirmation.
/// An environment host is refused, never imported: its sandbox or container
/// belongs to the exporting helm (R-CFBYM).
fn decode_hosts(
    conn: &Connection,
) -> Result<(BundleLocalHost, Vec<BundleSshHost>), ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's hosts could not be read";
    let mut statement = refuse(
        conn.prepare(
            "SELECT id, kind, tensorlake_sandbox, environment_provider, destination, remote_farhelm, \
             remote_state_dir, host_identity, alias, icon, color, yolo_without_asking, commands_without_asking, \
             links_without_asking, local_links_without_asking, own_sessions_without_asking, tailscale, \
             credentials_json, tunnels_json FROM hosts ORDER BY id",
        ),
        UNREADABLE,
    )?;
    let mut rows = refuse(statement.query([]), UNREADABLE)?;
    let mut local = None;
    let mut ssh_hosts = Vec::new();
    while let Some(row) = refuse(rows.next(), UNREADABLE)? {
        let read = || -> rusqlite::Result<_> {
            Ok((
                row.get::<_, HostId>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, Option<String>>(8)?,
                row.get::<_, Option<String>>(9)?,
                row.get::<_, Option<String>>(10)?,
                HostPermissions {
                    yolo: row.get(11)?,
                    commands: row.get(12)?,
                    links: row.get(13)?,
                    local_links: row.get(14)?,
                    own_sessions: row.get(15)?,
                },
                row.get::<_, bool>(16)?,
                row.get::<_, Option<String>>(17)?,
                row.get::<_, Option<String>>(18)?,
            ))
        };
        let (
            id,
            kind,
            environment,
            provider,
            destination,
            remote_farhelm,
            remote_state_dir,
            identity,
            alias,
            icon,
            color,
            permissions,
            tailscale,
            credentials,
            tunnels,
        ) = refuse(read(), UNREADABLE)?;
        // Host 0 stands for a place whose host did not travel (R-YQD2C), so a
        // row with that ID would be handed every such place.
        if id < 1 {
            return Err(ConfigBundleError::Invalid(
                "the bundle holds a host with an ID Farhelm never assigns",
            ));
        }
        let kind = refuse(
            HostKind::from_columns(&kind, environment.as_deref(), provider.as_deref()),
            UNREADABLE,
        )?;
        let role = kind.config_bundle_role();
        if !matches!(role, BundleHostRole::RemoteHost) && tunnels.is_some() {
            return Err(ConfigBundleError::Invalid(
                "only SSH hosts can have outbound tunnels in a configuration file",
            ));
        }
        let this_machine = match role {
            BundleHostRole::Excluded => {
                return Err(ConfigBundleError::Invalid(
                    "the bundle holds a sandbox or container host, which a configuration file never carries",
                ));
            }
            BundleHostRole::ThisMachine => true,
            BundleHostRole::RemoteHost => false,
        };
        let alias = refuse(
            validate_alias(alias.as_deref()),
            "a host alias in the bundle is not valid",
        )?;
        check_appearance(icon.as_deref(), color.as_deref())?;
        if this_machine {
            if local.is_some() {
                return Err(ConfigBundleError::Invalid(
                    "the bundle holds this machine's own host twice",
                ));
            }
            local = Some(BundleLocalHost {
                source_id: id,
                alias,
                icon,
                color,
            });
            continue;
        }
        let destination = destination.unwrap_or_default();
        const UNUSABLE_DESTINATION: &str =
            "a remote host in the bundle has a destination Farhelm cannot connect to";
        refuse_host_value(
            require_usable_destination(&destination),
            UNUSABLE_DESTINATION,
        )?;
        if tailscale {
            refuse(
                crate::ssh::tailscale::destination_host(&destination),
                UNUSABLE_DESTINATION,
            )?;
        }
        refuse_host_value(
            require_storable_remote_paths(remote_farhelm.as_deref(), remote_state_dir.as_deref()),
            "a remote host in the bundle has a Farhelm location that is not valid",
        )?;
        if let Some(identity) = &identity
            && (identity.is_empty()
                || identity.len() > MAX_HOST_IDENTITY_LEN
                || identity.chars().any(char::is_control))
        {
            return Err(ConfigBundleError::Invalid(
                "a remote host in the bundle has an identity that is not valid",
            ));
        }
        let credentials = credentials
            .map(|json| {
                let StoredHostCredentials {
                    claude,
                    codex,
                    github_token_credential,
                } = refuse(
                    serde_json::from_str::<StoredHostCredentials>(&json),
                    "a remote host's credential choices in the bundle could not be read",
                )?;
                refuse(
                    StoredHostCredentials::saved(SaveHostCredentials {
                        expected_identity: None,
                        claude: claude.map(endpoint_save),
                        codex: codex.map(endpoint_save),
                        github_token_credential,
                    }),
                    "a remote host's credential choices in the bundle are not valid",
                )
            })
            .transpose()?
            .filter(|choices| !choices.is_empty());
        // A damaged list must refuse the whole import. Treating it as empty
        // would tell the user the file will clear their tunnels.
        let tunnels = refuse(
            tunnels.as_deref().map(decode_tunnels).transpose(),
            "an SSH host's outbound tunnels in the bundle are not valid",
        )?
        .unwrap_or_default();
        ssh_hosts.push(BundleSshHost {
            source_id: id,
            destination,
            remote_farhelm,
            remote_state_dir,
            host_identity: identity,
            alias,
            icon,
            color,
            permissions,
            tailscale,
            credentials,
            tunnels,
        });
    }
    let local = local.ok_or(ConfigBundleError::Invalid(
        "the bundle does not hold this machine's own host",
    ))?;
    // Every host shows under one name (R-S6C8B, R-SD8RV), a destination is
    // registered once (R-0JSSM), and an identity is claimed once.
    let mut names = BTreeSet::new();
    names.insert(crate::aggregate::host_display_name(
        HostKind::Local,
        None,
        local.alias.as_deref(),
        None,
    ));
    let mut destinations = BTreeSet::new();
    let mut identities = BTreeSet::new();
    for host in &ssh_hosts {
        if !names.insert(crate::aggregate::host_display_name(
            HostKind::Ssh,
            Some(&host.destination),
            host.alias.as_deref(),
            None,
        )) {
            return Err(ConfigBundleError::Invalid(
                "two hosts in the bundle show under the same name",
            ));
        }
        if !destinations.insert(host.destination.as_str()) {
            return Err(ConfigBundleError::Invalid(
                "the bundle holds the same remote destination twice",
            ));
        }
        if let Some(identity) = &host.host_identity
            && !identities.insert(identity.as_str())
        {
            return Err(ConfigBundleError::Invalid(
                "two remote hosts in the bundle claim the same machine",
            ));
        }
    }
    Ok((local, ssh_hosts))
}

/// A stored host icon and color must be words this build shows (R-2W26P,
/// R-G6P48).
fn check_appearance(icon: Option<&str>, color: Option<&str>) -> Result<(), ConfigBundleError> {
    if icon.is_some_and(|word| {
        word.parse::<farhelm_proto::host_appearance::HostIcon>()
            .is_err()
    }) || color.is_some_and(|word| {
        word.parse::<farhelm_proto::host_appearance::HostColor>()
            .is_err()
    }) {
        return Err(ConfigBundleError::Invalid(
            "a host's icon or color in the bundle is not one this Farhelm offers",
        ));
    }
    Ok(())
}

/// An endpoint selection in the shape the save paths validate.
fn endpoint_save(endpoint: StoredEndpoint) -> EndpointSave {
    let StoredEndpoint {
        base_url,
        token_credential,
    } = endpoint;
    EndpointSave {
        base_url,
        token_credential,
    }
}

/// The preference row, read as the live store reads it and checked with the
/// preference route's validators (R-E25N5, R-BTDV3, R-0D2WF, R-B0G9T, R-XNSEJ).
fn decode_preferences(conn: &Connection) -> Result<Preferences, ConfigBundleError> {
    // The live read deliberately treats an invalid timeout as unset. A
    // bundle must not silently replace a saved policy with the default.
    let timeout = refuse(
        conn.query_row(
            "SELECT (SELECT idle_auto_suspend_minutes FROM preferences WHERE singleton = 1)",
            [],
            |row| row.get::<_, Option<i64>>(0),
        ),
        "the bundle's preferences could not be read",
    )?;
    if timeout.is_some_and(|n| super::idle_auto_suspend_minutes(n).is_none()) {
        return Err(ConfigBundleError::Invalid(
            "the bundle's idle auto-suspend timeout is not valid",
        ));
    }
    let mut preferences = refuse(
        read_preferences(conn),
        "the bundle's preferences could not be read",
    )?;
    if let Some(sort) = &preferences.list_sort
        && parse_sort_key(sort).is_none()
    {
        return Err(ConfigBundleError::Invalid(
            "the bundle's session list order is not one this Farhelm offers",
        ));
    }
    if let Some(raw) = &preferences.open_extensions {
        let list = refuse(
            farhelm_proto::open_extensions::OpenExtensions::parse(raw),
            "the bundle's file extensions to open are not valid",
        )?;
        preferences.open_extensions = Some(list.normalized());
    }
    // Validate the stored strings before the live reader's fallback to
    // defaults can hide an invalid binding or preamble. A microphone UID
    // belongs to one installation and a scrubbed bundle never carries one.
    if let Some(raw) = &preferences.voice_shortcut {
        refuse(
            farhelm_proto::voice::VoiceShortcut::parse(raw),
            "the bundle's voice dictation shortcut is not valid",
        )?;
    }
    if let Some(raw) = &preferences.voice_preamble {
        refuse(
            farhelm_proto::voice::VoicePreamble::parse(raw),
            "the bundle's voice dictation preamble is not valid",
        )?;
    }
    if preferences.voice_input_device_uid.is_some() {
        return Err(ConfigBundleError::Invalid(
            "the bundle contains a pinned microphone",
        ));
    }
    let mut names = BTreeSet::new();
    if !preferences.template_shortcuts.iter().all(|(key, name)| {
        key.len() == 1
            && key.as_bytes()[0].is_ascii_digit()
            && names.insert(name)
            && template_name_is_valid(name)
    }) {
        return Err(ConfigBundleError::Invalid(
            "the bundle's template number keys are not valid",
        ));
    }
    if preferences
        .quick_launch_template
        .as_ref()
        .is_some_and(|name| name.len() > TEMPLATE_NAME_CAP)
    {
        return Err(ConfigBundleError::Invalid(
            "the bundle's quick launch template name is too long",
        ));
    }
    // R-B0G9T: never echoed, only bounded.
    if preferences
        .feedback_contact
        .as_ref()
        .is_some_and(|contact| {
            contact.chars().count() > farhelm_proto::feedback::FEEDBACK_CONTACT_MAX_CHARS
        })
    {
        return Err(ConfigBundleError::Invalid(
            "the bundle's feedback contact is too long",
        ));
    }
    for prefix in preferences.remembered_wrapper_prefixes.values() {
        check_bundle_wrapper(prefix)?;
    }
    Ok(preferences)
}

/// The shared checkout settings and the per-host overrides, which must name a
/// host the bundle holds.
fn decode_checkout(
    conn: &Connection,
    local: &BundleLocalHost,
    ssh_hosts: &[BundleSshHost],
) -> Result<(CheckoutSettings, Vec<CheckoutHostOverride>), ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's checkout settings could not be read";
    const INVALID: &str = "the bundle's checkout settings are not valid";
    let checkout = refuse(
        conn.query_row(
            "SELECT root, post_clone, claude_trust, codex_trust, muse_trust, pi_trust, keep_spare, \
             antigravity_trust, grok_hook_setup, antigravity_hook_setup, grok_trust FROM checkout_config WHERE singleton = 1",
            [],
            |row| {
                Ok(CheckoutSettings {
                    root: row.get(0)?,
                    post_clone: row.get(1)?,
                    claude_trust: row.get(2)?,
                    codex_trust: row.get(3)?,
                    muse_trust: row.get(4)?,
                    pi_trust: row.get(5)?,
                    keep_spare: row.get(6)?,
                    antigravity_trust: row.get(7)?,
                    grok_hook_setup: row.get(8)?,
                    antigravity_hook_setup: row.get(9)?,
                    grok_trust: row.get(10)?,
                })
            },
        ),
        UNREADABLE,
    )?;
    check_checkout_values(
        checkout.root.as_deref(),
        checkout.post_clone.as_deref(),
        INVALID,
    )?;
    let known: BTreeSet<HostId> = std::iter::once(local.source_id)
        .chain(ssh_hosts.iter().map(|host| host.source_id))
        .collect();
    let mut statement = refuse(
        conn.prepare("SELECT host_id, root, post_clone FROM checkout_config_host ORDER BY host_id"),
        UNREADABLE,
    )?;
    let overrides = refuse(
        statement
            .query_map([], |row| {
                Ok(CheckoutHostOverride {
                    source_host: row.get(0)?,
                    root: row.get(1)?,
                    post_clone: row.get(2)?,
                })
            })
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>),
        UNREADABLE,
    )?;
    for host in &overrides {
        if !known.contains(&host.source_host) {
            return Err(ConfigBundleError::Invalid(INVALID));
        }
        check_checkout_values(host.root.as_deref(), host.post_clone.as_deref(), INVALID)?;
    }
    Ok((checkout, overrides))
}

/// A checkout root and post-clone command a Settings save would accept.
fn check_checkout_values(
    root: Option<&str>,
    post_clone: Option<&str>,
    reason: &'static str,
) -> Result<(), ConfigBundleError> {
    if let Some(root) = root {
        refuse(crate::checkout_config::validate_root(root), reason)?;
    }
    if let Some(command) = post_clone {
        refuse(crate::checkout_config::validate_post_clone(command), reason)?;
    }
    Ok(())
}

/// Templates are checked the way stored ones load, not the way a new save is:
/// a strict decode of the fields, a valid name, and the rules every release
/// has saved templates under ([`check_stored_template_fields`]). A save's full
/// shape check also refuses choices that older templates still hold, such as
/// retired agent types (R-WQSFF, R-SN1KA, R-7K330) and legacy characters
/// (R-GAE06), so applying it here would refuse to move a configuration the
/// live helm still loads.
///
/// The bundle is untrusted, so what no writer ever stores is refused or
/// normalized. A session name kind without a session name is refused, and an
/// explicit base kind is dropped, as every template write does (R-E1FN4). A
/// template the manifest says ran on the exporting machine is bound to this
/// machine's host by the import, so one that already names a host or a recipe
/// is refused: it would end up with two places to run.
fn decode_templates(
    conn: &Connection,
    manifest: &ConfigBundleManifest,
) -> Result<Vec<(String, TemplateFields)>, ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's launch templates could not be read";
    let mut statement = refuse(
        conn.prepare("SELECT name, fields_json FROM launch_templates ORDER BY name"),
        UNREADABLE,
    )?;
    let rows = refuse(
        statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>),
        UNREADABLE,
    )?;
    let mut templates = Vec::with_capacity(rows.len());
    for (name, json) in rows {
        if !template_name_is_valid(&name) {
            return Err(ConfigBundleError::Invalid(
                "a launch template in the bundle has a name that is not valid",
            ));
        }
        let mut fields: TemplateFields = refuse(serde_json::from_str(&json), UNREADABLE)?;
        if fields.name_kind.is_some() && fields.name.is_none() {
            return Err(ConfigBundleError::Invalid(
                "a launch template in the bundle has a session name kind without a session name",
            ));
        }
        if let Some(Some(prefix)) = &fields.wrapper_prefix {
            check_bundle_wrapper(prefix)?;
        }
        refuse(
            check_stored_template_fields(&fields),
            "a launch template in the bundle is not valid",
        )?;
        fields.name_kind = fields
            .name_kind
            .filter(|kind| *kind == farhelm_proto::launcher::TemplateNameKind::Fixed);
        templates.push((name, fields));
    }
    let by_name: HashMap<&str, &TemplateFields> = templates
        .iter()
        .map(|(name, fields)| (name.as_str(), fields))
        .collect();
    for name in &manifest.local_host_templates {
        let Some(fields) = by_name.get(name.as_str()) else {
            return Err(ConfigBundleError::Malformed(
                "this configuration file's manifest lists a template its database does not hold",
            ));
        };
        if fields.host.is_some() || fields.launch_target().is_some() {
            return Err(ConfigBundleError::Malformed(
                "this configuration file's manifest lists a template that already names where it runs",
            ));
        }
    }
    Ok(templates)
}

/// Custom agent registrations, checked as stored registrations are: a
/// registration made before a release reserved its ID keeps loading
/// (R-7K330), so the reservation is not applied.
fn decode_custom_agents(conn: &Connection) -> Result<Vec<BundleCustomAgent>, ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's custom agents could not be read";
    let mut statement = refuse(
        conn.prepare(
            "SELECT id, spec_json, remembered_wrapper_prefix FROM custom_agents ORDER BY registration_seq",
        ),
        UNREADABLE,
    )?;
    let rows = refuse(
        statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>),
        UNREADABLE,
    )?;
    let mut agents = Vec::with_capacity(rows.len());
    for (id, json, remembered) in rows {
        let agent: farhelm_proto::custom_agents::CustomAgent =
            refuse(serde_json::from_str(&json), UNREADABLE)?;
        if agent.id != id || agent.validate_saved().is_err() {
            return Err(ConfigBundleError::Invalid(
                "a custom agent in the bundle is not valid",
            ));
        }
        let remembered = remembered
            .map(|json| {
                let words: Vec<String> = refuse(serde_json::from_str(&json), UNREADABLE)?;
                check_bundle_wrapper(&words)?;
                serde_json::to_string(&words)
                    .map_err(|error| ConfigBundleError::Storage(error.into()))
            })
            .transpose()?;
        agents.push(BundleCustomAgent {
            id,
            spec_json: serde_json::to_string(&agent)
                .map_err(|error| ConfigBundleError::Storage(error.into()))?,
            remembered_wrapper_prefix: remembered,
        });
    }
    Ok(agents)
}

/// The named credential catalog. A kind this build no longer has (the removed
/// login kinds, R-RCF9H) is refused, not dropped: a recipe or host could name
/// it.
fn decode_credentials(conn: &Connection) -> Result<Vec<BundleCredential>, ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's credentials could not be read";
    let mut statement = refuse(
        conn.prepare("SELECT name, kind, secret FROM credentials ORDER BY name"),
        UNREADABLE,
    )?;
    let rows = refuse(
        statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>),
        UNREADABLE,
    )?;
    let mut credentials = Vec::with_capacity(rows.len());
    for (name, kind, secret) in rows {
        refuse(
            farhelm_proto::tensorlake::recipes::check_recipe_name(&name),
            "a credential in the bundle has a name that is not valid",
        )?;
        let kind: CredentialKind = refuse(
            serde_json::from_str(&kind),
            "a credential in the bundle is of a kind this Farhelm does not support",
        )?;
        refuse(
            farhelm_proto::credentials::check_secret(kind, &secret),
            "a credential in the bundle has a value that is not valid",
        )?;
        credentials.push(BundleCredential {
            name,
            kind: serde_json::to_string(&kind)
                .map_err(|error| ConfigBundleError::Storage(error.into()))?,
            secret: secret.trim().to_owned(),
        });
    }
    Ok(credentials)
}

/// Recipes, normalized through the save path, with every named credential
/// present in the bundle's own catalog (R-3W8WF).
fn decode_recipes(conn: &Connection) -> Result<Vec<BundleRecipe>, ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's recipes could not be read";
    let mut statement = refuse(
        conn.prepare(
            "SELECT name, spec_json, created_at, updated_at FROM tensorlake_recipes ORDER BY name",
        ),
        UNREADABLE,
    )?;
    let rows = refuse(
        statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>),
        UNREADABLE,
    )?;
    let mut recipes = Vec::with_capacity(rows.len());
    for (name, json, created_at, updated_at) in rows {
        refuse(
            farhelm_proto::tensorlake::recipes::check_recipe_name(&name),
            "a recipe in the bundle has a name that is not valid",
        )?;
        let Recipe {
            label,
            size,
            base,
            packages,
            claude,
            codex,
            github_token_credential,
            tunnels,
        } = refuse(serde_json::from_str(&json), UNREADABLE)?;
        let spec = refuse(
            Recipe::saved(RecipeSave {
                label,
                size,
                base,
                packages,
                claude: claude.map(endpoint_save),
                codex: codex.map(endpoint_save),
                github_token_credential,
                tunnels,
            }),
            "a recipe in the bundle is not valid in this Farhelm version",
        )?;
        if refuse(
            crate::credentials::check_references(
                conn,
                spec.claude.as_ref(),
                spec.codex.as_ref(),
                spec.github_token_credential.as_deref(),
            ),
            UNREADABLE,
        )?
        .is_some()
        {
            return Err(ConfigBundleError::Invalid(
                "a recipe in the bundle uses a credential the bundle does not hold",
            ));
        }
        recipes.push(BundleRecipe {
            name,
            spec,
            created_at,
            updated_at,
        });
    }
    Ok(recipes)
}

/// The ntfy settings, re-run through the save path (R-7YYNM, R-DGH04, R-4HTJ2),
/// which also recomputes whether a token is saved.
fn decode_ntfy(conn: &Connection) -> Result<crate::ntfy::Config, ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's ntfy settings could not be read";
    let json: String = refuse(
        conn.query_row(
            "SELECT config FROM ntfy_alerts WHERE singleton = 1",
            [],
            |row| row.get(0),
        ),
        UNREADABLE,
    )?;
    let crate::ntfy::Config { settings, token } = refuse(serde_json::from_str(&json), UNREADABLE)?;
    let farhelm_proto::ntfy::Settings {
        enabled,
        server_url,
        topic,
        priority,
        // Recomputed from the token by the save.
        token_set: _,
        notify_waiting,
        notify_blocked,
        custom_blocked_criteria,
        ask_agents_when_blocked,
        grace_period_secs,
        quiet_hours,
    } = settings;
    let save = farhelm_proto::ntfy::SaveSettings {
        enabled,
        server_url,
        topic,
        priority,
        // An empty replacement clears; the previous configuration is the
        // default, so nothing else could be kept.
        token: Some(token.unwrap_or_default()),
        notify_waiting: Some(notify_waiting),
        notify_blocked: Some(notify_blocked),
        custom_blocked_criteria,
        ask_agents_when_blocked,
        grace_period_secs: Some(grace_period_secs),
        quiet_hours: Some(quiet_hours),
    };
    refuse(
        crate::ntfy::Config::saved(crate::ntfy::Config::default(), save),
        "the bundle's ntfy settings are not valid",
    )
}

/// The Tensorlake account settings, re-run through the save path (R-RKQ1M).
fn decode_tensorlake(
    conn: &Connection,
) -> Result<crate::tensorlake::config::Config, ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's Tensorlake settings could not be read";
    let json: String = refuse(
        conn.query_row(
            "SELECT config FROM tensorlake_account WHERE singleton = 1",
            [],
            |row| row.get(0),
        ),
        UNREADABLE,
    )?;
    let crate::tensorlake::config::Config {
        api_key,
        create_without_asking,
    } = refuse(serde_json::from_str(&json), UNREADABLE)?;
    refuse(
        crate::tensorlake::config::Config::saved(
            crate::tensorlake::config::Config::default(),
            farhelm_proto::tensorlake::SaveSettings {
                api_key,
                clear_api_key: false,
                create_without_asking: Some(create_without_asking),
            },
        ),
        "the bundle's Tensorlake settings are not valid",
    )
}

/// The recent GitHub repositories, oldest first, at most as many as the live
/// history keeps.
fn decode_repositories(conn: &Connection) -> Result<Vec<String>, ConfigBundleError> {
    const UNREADABLE: &str = "the bundle's recent repositories could not be read";
    let mut statement = refuse(
        conn.prepare(
            "SELECT github_repo FROM github_repository_history ORDER BY use_order DESC LIMIT ?1",
        ),
        UNREADABLE,
    )?;
    let mut newest_first = refuse(
        statement
            .query_map([super::MAX_LAUNCH_HISTORY], |row| row.get::<_, String>(0))
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>),
        UNREADABLE,
    )?;
    if newest_first
        .iter()
        .any(|repo| farhelm_proto::parse_github_repo(repo).is_err())
    {
        return Err(ConfigBundleError::Invalid(
            "a recent repository in the bundle is not a GitHub repository",
        ));
    }
    newest_first.reverse();
    Ok(newest_first)
}

// ---- Apply -----------------------------------------------------------------

/// What can stop the apply transaction partway: a refusal (rolled back, the
/// user is told) or a storage failure.
enum ApplyError {
    Refused(&'static str),
    Storage(anyhow::Error),
}

impl From<rusqlite::Error> for ApplyError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Storage(error.into())
    }
}

impl From<anyhow::Error> for ApplyError {
    fn from(error: anyhow::Error) -> Self {
        Self::Storage(error)
    }
}

impl From<serde_json::Error> for ApplyError {
    fn from(error: serde_json::Error) -> Self {
        Self::Storage(error.into())
    }
}

/// This machine's own row: its ID, and its identity once it has one.
/// Inspection and apply both read it here, so they judge an imported host
/// against the same row (see [`BundleSshHost::collides_with`]).
fn local_host(conn: &Connection) -> rusqlite::Result<(HostId, Option<String>)> {
    conn.query_row(
        concat!(
            "SELECT id, host_identity FROM hosts WHERE kind = '",
            host_kind_sql!(local),
            "'"
        ),
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

/// What on the destination refuses an import, as its database shows it.
///
/// Two of the reasons are what the import would orphan: environment hosts
/// (their sandbox or container keeps running and billing) and recipes that
/// still record artifacts or unfinished work only their Delete cleans up.
/// Unused Podman probe claims do not count (R-96VWX): they cascade with their
/// host.
///
/// The third is that this machine's own row has no identity yet. An SSH host
/// in the bundle that is this same machine could then not be told apart from
/// the others ([`BundleSshHost::collides_with`]) and would keep its trust
/// (R-YQD2C). A recorded identity that the running helm knows to be out of
/// date is the caller's to report, since the database cannot show it.
fn destination_blockers(conn: &Connection) -> anyhow::Result<Vec<ConfigImportBlocker>> {
    let mut blockers = Vec::new();
    let (_, local_identity) = local_host(conn)?;
    if local_identity.is_none() {
        blockers.push(ConfigImportBlocker::LocalHostUnidentified);
    }
    let mut statement = conn.prepare(
        "SELECT kind, tensorlake_sandbox, environment_provider, destination, alias FROM hosts ORDER BY id",
    )?;
    let hosts = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (kind, environment, provider, destination, alias) in hosts {
        let kind = HostKind::from_columns(&kind, environment.as_deref(), provider.as_deref())?;
        if kind.removal_deletes_machine() {
            blockers.push(ConfigImportBlocker::EnvironmentHost {
                name: crate::aggregate::host_display_name(
                    kind,
                    destination.as_deref(),
                    alias.as_deref(),
                    environment.as_deref(),
                ),
            });
        }
    }
    let mut statement =
        conn.prepare("SELECT name, state_json FROM tensorlake_recipes ORDER BY name")?;
    let recipes = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (recipe, json) in recipes {
        // A state this build cannot read might record anything; only its
        // Delete can say.
        let needs_cleanup =
            serde_json::from_str::<RecipeState>(&json).map_or(true, |state| state.needs_cleanup());
        if needs_cleanup {
            blockers.push(ConfigImportBlocker::RecipeArtifacts { recipe });
        }
    }
    Ok(blockers)
}

/// The IDs of the destination's ordinary SSH hosts, which an import
/// replaces, in ascending order.
fn replaced_ssh_hosts(conn: &Connection) -> anyhow::Result<Vec<HostId>> {
    let mut statement = conn.prepare(
        "SELECT id, kind, tensorlake_sandbox, environment_provider FROM hosts ORDER BY id",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, HostId>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut hosts = Vec::new();
    for (id, kind, environment, provider) in rows {
        let kind = HostKind::from_columns(&kind, environment.as_deref(), provider.as_deref())?;
        match kind.config_bundle_role() {
            BundleHostRole::RemoteHost => hosts.push(id),
            // This machine's row is updated in place; environment hosts block
            // the import before anything is deleted.
            BundleHostRole::ThisMachine | BundleHostRole::Excluded => {}
        }
    }
    Ok(hosts)
}

// The import's writes, one constant per statement, so the
// `every_carried_column_is_written_by_an_import` test can check every
// `Carried` column against the SQL that actually runs.

/// This machine's own row takes the bundle's name and appearance.
const LOCAL_HOST_UPDATE: &str = "UPDATE hosts SET alias = ?2, icon = ?3, color = ?4 WHERE id = ?1";
/// One imported ordinary SSH host, with a fresh entry UUID.
///
/// Leaves `managed_by` out, so it starts NULL whatever the bundle's own copy
/// says: an older bundle passes through the schema step that fills that
/// column on its temporary database, and this helm hasn't reached the host
/// yet (R-F3K7T). Likewise, a warning about an installation belongs to the
/// helm that set it up, even if a crafted bundle supplies one (R-3Y1Y9).
const SSH_HOST_INSERT: &str = concat!(
    "INSERT INTO hosts (kind, destination, remote_farhelm, remote_state_dir, host_identity, alias, \
     icon, color, yolo_without_asking, commands_without_asking, links_without_asking, \
     local_links_without_asking, own_sessions_without_asking, tailscale, credentials_json, tunnels_json, entry_uuid) \
     VALUES ('",
    host_kind_sql!(ssh),
    "', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)"
);
/// The shared checkout settings, moving the revision past the destination's.
const CHECKOUT_UPDATE: &str = "UPDATE checkout_config SET root = ?1, post_clone = ?2, claude_trust = ?3, \
     codex_trust = ?4, muse_trust = ?5, pi_trust = ?6, keep_spare = ?7, antigravity_trust = ?8, \
     grok_hook_setup = ?9, antigravity_hook_setup = ?10, grok_trust = ?11, revision = revision + 1 WHERE singleton = 1";
/// One per-host checkout override, on the destination's host ID.
const CHECKOUT_HOST_INSERT: &str =
    "INSERT INTO checkout_config_host (host_id, root, post_clone) VALUES (?1, ?2, ?3)";
/// One named credential with a fresh incarnation at revision 1.
const CREDENTIAL_INSERT: &str = "INSERT INTO credentials (name, kind, secret, created_at, updated_at, \
     revision, incarnation) VALUES (?1, ?2, ?3, ?4, ?4, 1, ?5)";
/// One recipe, its recorded state empty.
const RECIPE_INSERT: &str = "INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, \
     updated_at) VALUES (?1, ?2, '{}', ?3, ?4)";
/// One custom agent registration under a new registration number.
const CUSTOM_AGENT_INSERT: &str = "INSERT INTO custom_agents (id, spec_json, created_at, updated_at, \
     remembered_wrapper_prefix) VALUES (?1, ?2, ?3, ?3, ?4)";
/// One launch template, stamped with the import's time.
const TEMPLATE_INSERT: &str =
    "INSERT INTO launch_templates (name, fields_json, updated_at) VALUES (?1, ?2, ?3)";
/// The ntfy settings row.
const NTFY_UPDATE: &str = "UPDATE ntfy_alerts SET config = ?1 WHERE singleton = 1";
/// The Tensorlake account settings row.
const TENSORLAKE_UPDATE: &str = "UPDATE tensorlake_account SET config = ?1 WHERE singleton = 1";
/// One recent repository, re-recorded oldest first.
const REPOSITORY_INSERT: &str = "INSERT INTO github_repository_history (github_repo) VALUES (?1)";
/// The preference row, created if the destination has none.
const PREFERENCES_ROW_INSERT: &str =
    "INSERT INTO preferences (singleton) VALUES (1) ON CONFLICT (singleton) DO NOTHING";
/// The portable preferences, with tunnel consent reset. An automatic remote
/// update choice the file leaves unset keeps this machine's saved one, so
/// importing a file from a machine that never chose does not undo a
/// devbuild's saved "off" (R-6V7AK); a choice the file carries replaces it.
const PREFERENCES_UPDATE: &str = "UPDATE preferences SET tunnel_consent = NULL, \
     auto_update_remote_hosts = COALESCE(?1, auto_update_remote_hosts), \
     claude_trust_hint_dismissed = ?2, codex_trust_hint_dismissed = ?3, muse_trust_hint_dismissed = ?4, \
     pi_trust_hint_dismissed = ?5, antigravity_trust_hint_dismissed = ?6, grok_hook_hint_dismissed = ?7, \
     antigravity_hook_hint_dismissed = ?8, show_whats_new = ?9, check_announcements = ?10, list_sort = ?11, \
     compact = ?12, remembered_permissions = ?13, remembered_wrapper_prefixes = ?14, \
     skip_host_remove_confirmation = ?15, skip_host_setup_confirmation = ?16, \
     skip_session_confirmations = ?17, name_session_on_quick_launch = ?18, color_terminal_frames = ?19, \
     open_extensions = ?20, quick_launch_template = ?21, template_shortcuts = ?22, feedback_contact = ?23, \
     terminal_link_click = ?24, appearance = ?25, sidebar_width = ?26, host_rail_open = ?27, \
     sound_waiting = ?28, sound_approval = ?29, sound_turn_finished = ?30, terminal_text_size = ?31, \
     sound_ssh_sign_in = ?32, idle_auto_suspend_minutes = ?33, voice_shortcut = ?34, voice_preamble = ?35, \
     grok_trust_hint_dismissed = ?36 WHERE singleton = 1";

/// Replace the destination's portable configuration with `loaded`'s inside
/// `tx`. The caller has checked the blockers in the same transaction and
/// passes `replaced`, the ordinary SSH hosts it read there, which this
/// deletes.
fn apply_contents(
    tx: &Transaction<'_>,
    loaded: &LoadedConfigBundle,
    replaced: Vec<HostId>,
) -> Result<ConfigImportApplied, ApplyError> {
    let contents = &loaded.contents;
    let now = crate::environment::recipes::now_secs();

    // Hosts: this machine's own row keeps its ID, identity and everything
    // filed under it; only its user choices change. Every ordinary SSH row is
    // replaced, and their dependants cascade.
    let (local_id, local_identity) = local_host(tx)?;
    let Some(local_identity) = local_identity else {
        // The caller refused this in the same transaction ([`destination_blockers`]).
        return Err(anyhow::anyhow!("this machine's own host has no recorded identity").into());
    };
    let BundleLocalHost {
        source_id: local_source,
        alias,
        icon,
        color,
    } = &contents.local;
    tx.execute(LOCAL_HOST_UPDATE, params![local_id, alias, icon, color])?;
    for host in &replaced {
        tx.execute("DELETE FROM hosts WHERE id = ?1", [host])?;
    }
    let mut host_map: HashMap<HostId, HostId> = HashMap::from([(*local_source, local_id)]);
    let mut stripped = BTreeSet::new();
    for host in &contents.ssh_hosts {
        let BundleSshHost {
            source_id,
            destination,
            remote_farhelm,
            remote_state_dir,
            host_identity,
            alias,
            icon,
            color,
            permissions,
            tailscale,
            credentials,
            tunnels,
        } = host;
        // A remote row claiming this machine's own install identity would
        // break the identity claim index; cleared, the host reports
        // Duplicate on first contact instead (R-JWFRY, R-K156Q).
        // Without its identity the row would accept whichever installation
        // answers first, so what the user granted the stripped one goes too:
        // the permissions, the credential choices and the tunnels (R-YQD2C).
        let collides = host.collides_with(Some(&local_identity));
        if collides {
            // Checkout overrides still belong to the imported entry. Only
            // container templates must lose the route to that entry.
            stripped.insert(*source_id);
        }
        let host_identity = host_identity.as_ref().filter(|_| !collides);
        let permissions = if collides {
            HostPermissions::default()
        } else {
            *permissions
        };
        let credentials = credentials
            .as_ref()
            .filter(|_| !collides)
            .map(serde_json::to_string)
            .transpose()?;
        let tunnels = (!collides && !tunnels.is_empty())
            .then(|| serde_json::to_string(tunnels))
            .transpose()?;
        tx.execute(
            SSH_HOST_INSERT,
            params![
                destination,
                remote_farhelm,
                remote_state_dir,
                host_identity,
                alias,
                icon,
                color,
                permissions.yolo,
                permissions.commands,
                permissions.links,
                permissions.local_links,
                permissions.own_sessions,
                tailscale,
                credentials,
                tunnels,
                uuid::Uuid::new_v4().to_string(),
            ],
        )?;
        let id = tx.last_insert_rowid();
        host_map.insert(*source_id, id);
    }
    let map_host = |source: HostId| host_map.get(&source).copied();

    // Preferences: portable columns replaced, per-install ones kept, tunnel
    // consent reset.
    write_preferences(tx, contents.preferences.clone())?;

    // Checkout settings, with the destination's revision moved past what an
    // open Settings form last read.
    let CheckoutSettings {
        root,
        post_clone,
        claude_trust,
        codex_trust,
        muse_trust,
        pi_trust,
        keep_spare,
        antigravity_trust,
        grok_hook_setup,
        antigravity_hook_setup,
        grok_trust,
    } = &contents.checkout;
    tx.execute(
        CHECKOUT_UPDATE,
        params![
            root,
            post_clone,
            claude_trust,
            codex_trust,
            muse_trust,
            pi_trust,
            keep_spare,
            antigravity_trust,
            grok_hook_setup,
            antigravity_hook_setup,
            grok_trust,
        ],
    )?;
    tx.execute("DELETE FROM checkout_config_host", [])?;
    for host in &contents.checkout_hosts {
        let CheckoutHostOverride {
            source_host,
            root,
            post_clone,
        } = host;
        let Some(host) = map_host(*source_host) else {
            return Err(ApplyError::Refused(
                "the bundle's checkout settings name a host it does not hold",
            ));
        };
        tx.execute(CHECKOUT_HOST_INSERT, params![host, root, post_clone])?;
    }

    // The credential catalog before anything that references it. Fresh
    // incarnations: a host that received a secret from the old installation
    // must not take this copy for the one it already holds.
    tx.execute("DELETE FROM credentials", [])?;
    for credential in &contents.credentials {
        let BundleCredential { name, kind, secret } = credential;
        tx.execute(
            CREDENTIAL_INSERT,
            params![name, kind, secret, now, uuid::Uuid::new_v4().to_string()],
        )?;
    }

    tx.execute("DELETE FROM tensorlake_recipes", [])?;
    for recipe in &contents.recipes {
        let BundleRecipe {
            name,
            spec,
            created_at,
            updated_at,
        } = recipe;
        if crate::credentials::check_references(
            tx,
            spec.claude.as_ref(),
            spec.codex.as_ref(),
            spec.github_token_credential.as_deref(),
        )?
        .is_some()
        {
            return Err(ApplyError::Refused(
                "a recipe in the bundle uses a credential the bundle does not hold",
            ));
        }
        tx.execute(
            RECIPE_INSERT,
            params![name, serde_json::to_string(spec)?, created_at, updated_at],
        )?;
    }
    for host in &contents.ssh_hosts {
        if let Some(choices) = &host.credentials
            && choices.check_references(tx)?.is_some()
        {
            return Err(ApplyError::Refused(
                "a remote host in the bundle uses a credential the bundle does not hold",
            ));
        }
    }

    // Registrations get new numbers, so a launch compiled from a replaced
    // registration cannot write its memory onto the imported one.
    tx.execute("DELETE FROM custom_agents", [])?;
    for agent in &contents.custom_agents {
        let BundleCustomAgent {
            id,
            spec_json,
            remembered_wrapper_prefix,
        } = agent;
        tx.execute(
            CUSTOM_AGENT_INSERT,
            params![id, spec_json, now, remembered_wrapper_prefix],
        )?;
    }

    let local_templates: BTreeSet<&str> = loaded
        .manifest
        .local_host_templates
        .iter()
        .map(String::as_str)
        .collect();
    tx.execute("DELETE FROM launch_templates", [])?;
    for (name, fields) in &contents.templates {
        let fields = imported_template(
            fields.clone(),
            local_templates.contains(name.as_str()),
            &local_identity,
            |source| map_host(source).filter(|_| !stripped.contains(&source)),
        );
        tx.execute(
            TEMPLATE_INSERT,
            params![name, serde_json::to_string(&fields)?, now],
        )?;
    }

    tx.execute(NTFY_UPDATE, [serde_json::to_string(&contents.ntfy)?])?;
    tx.execute(
        TENSORLAKE_UPDATE,
        [serde_json::to_string(&contents.tensorlake)?],
    )?;

    tx.execute("DELETE FROM github_repository_history", [])?;
    for repo in &contents.repositories {
        tx.execute(REPOSITORY_INSERT, [repo])?;
    }

    // Deleted hosts took their group memberships with them (R-C17C9).
    session_groups::prune_empty(tx)?;

    Ok(ConfigImportApplied {
        result: ConfigImportResult {
            imported: loaded.counts(Some(&local_identity)),
            removed_ssh_hosts: u32::try_from(replaced.len()).unwrap_or(u32::MAX),
        },
        removed_ssh_hosts: replaced,
        auto_update_remote_hosts_disabled: contents.preferences.auto_update_remote_hosts
            == Some(false),
        ntfy_waiting: contents.ntfy.settings.sends_waiting_alerts(),
    })
}

/// One template as it lands on the destination.
///
/// A template that ran on the exporting machine's own host runs on this
/// machine's own host, bound by its identity. A container place follows its
/// host to the destination's ID unless that host did not travel or lost
/// its identity for matching this machine's. In either case host 0 keeps
/// the place unavailable until the user chooses a host (R-RHA5A, R-43XN2,
/// R-82KPV).
fn imported_template(
    mut fields: TemplateFields,
    ran_locally: bool,
    local_identity: &str,
    map: impl FnOnce(HostId) -> Option<HostId>,
) -> TemplateFields {
    if ran_locally {
        fields.host = Some(local_identity.to_string());
    }
    fields.target = fields.target.map(|target| remap_target(target, map));
    fields
}

/// Write the portable preferences into the destination's row, creating it if
/// it has none.
///
/// Destructured without `..`: a field added to [`Preferences`] does not
/// compile until it is classified here (and in [`PREFERENCE_COLUMNS`]).
fn write_preferences(tx: &Transaction<'_>, preferences: Preferences) -> Result<(), ApplyError> {
    let Preferences {
        // Only the live reply carries the running helm's history reset.
        environment_history_reset: _,
        // Per install: this machine keeps its own.
        last_places: _,
        last_selected: _,
        visit_history: _,
        welcome_seen: _,
        last_whats_new_release: _,
        voice_input_device_uid: _,
        // Retired: never written by any patch.
        remembered_workspace_trust: _,
        // Each machine consents for itself (R-NM54E); reset below.
        tunnel_consent: _,
        allow_claude_direct: _,
        // Lives on the custom agent rows, imported with them.
        remembered_custom_wrapper_prefixes: _,
        // Portable.
        auto_update_remote_hosts,
        claude_trust_hint_dismissed,
        codex_trust_hint_dismissed,
        muse_trust_hint_dismissed,
        pi_trust_hint_dismissed,
        antigravity_trust_hint_dismissed,
        grok_hook_hint_dismissed,
        antigravity_hook_hint_dismissed,
        show_whats_new,
        check_announcements,
        list_sort,
        compact,
        remembered_permissions,
        remembered_wrapper_prefixes,
        skip_host_remove_confirmation,
        skip_host_setup_confirmation,
        skip_session_confirmations,
        name_session_on_quick_launch,
        color_terminal_frames,
        open_extensions,
        quick_launch_template,
        template_shortcuts,
        feedback_contact,
        terminal_link_click,
        appearance,
        sidebar_width,
        host_rail_open,
        sound_waiting,
        sound_approval,
        sound_turn_finished,
        terminal_text_size,
        sound_ssh_sign_in,
        idle_auto_suspend_minutes,
        voice_shortcut,
        voice_preamble,
        grok_trust_hint_dismissed,
    } = preferences;
    tx.execute(PREFERENCES_ROW_INSERT, [])?;
    tx.execute(
        PREFERENCES_UPDATE,
        params![
            auto_update_remote_hosts,
            claude_trust_hint_dismissed,
            codex_trust_hint_dismissed,
            muse_trust_hint_dismissed,
            pi_trust_hint_dismissed,
            antigravity_trust_hint_dismissed,
            grok_hook_hint_dismissed,
            antigravity_hook_hint_dismissed,
            show_whats_new,
            check_announcements,
            list_sort,
            compact,
            remembered_permissions,
            serde_json::to_string(&remembered_wrapper_prefixes)?,
            skip_host_remove_confirmation,
            skip_host_setup_confirmation,
            skip_session_confirmations,
            name_session_on_quick_launch,
            color_terminal_frames,
            open_extensions,
            quick_launch_template,
            serde_json::to_string(&template_shortcuts)?,
            feedback_contact,
            terminal_link_click,
            appearance,
            sidebar_width,
            host_rail_open,
            sound_waiting,
            sound_approval,
            sound_turn_finished,
            terminal_text_size,
            sound_ssh_sign_in,
            idle_auto_suspend_minutes,
            voice_shortcut,
            voice_preamble,
            grok_trust_hint_dismissed,
        ],
    )?;
    Ok(())
}

// ---- Tests -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    //! The bundle's promises, end to end through the store: what an export
    //! must never carry, what an import must replace and what it must keep,
    //! and how untrusted bundles are refused.
    //!
    //! Fixture values follow one naming rule the byte-level tests rely on:
    //! anything that identifies an installation or records its runtime state
    //! contains `SENTINEL`, and every saved secret contains `SECRET`. Portable
    //! configuration contains neither.

    use super::*;
    use farhelm_proto::Place;

    // ---- Fixtures ----------------------------------------------------------

    /// A helm store in its own private directory, at the current schema.
    async fn store() -> (tempfile::TempDir, HelmStore) {
        let dir = tempfile::tempdir().expect("scratch directory");
        let store = HelmStore::open_fixture(&dir.path().join("helm.db"))
            .await
            .expect("fixture store");
        (dir, store)
    }

    /// Run raw SQL against a store, for fixture rows no public write path
    /// makes cheaply (environment hosts, session state, recorded artifacts).
    fn exec(store: &HelmStore, sql: &str) {
        store.conn().lock().execute_batch(sql).expect("fixture SQL");
    }

    /// One value from a store.
    fn one<T: rusqlite::types::FromSql>(store: &HelmStore, sql: &str) -> T {
        store
            .conn()
            .lock()
            .query_row(sql, [], |row| row.get(0))
            .expect("fixture query")
    }

    /// This machine's own row's ID.
    fn local_id(store: &HelmStore) -> HostId {
        one(store, "SELECT id FROM hosts WHERE kind = 'local'")
    }

    /// The ordinary SSH hosts an import on `store` would replace, as the
    /// caller passes them after locking them.
    fn ssh_host_ids(store: &HelmStore) -> BTreeSet<HostId> {
        replaced_ssh_hosts(&store.conn().lock())
            .expect("ssh hosts")
            .into_iter()
            .collect()
    }

    /// The one ordinary SSH host on `store`, for a test whose import brought
    /// exactly one: after an import every ordinary SSH host is an imported one.
    fn imported_ssh_host(store: &HelmStore) -> HostId {
        let ids = ssh_host_ids(store);
        let [id] = ids.iter().copied().collect::<Vec<_>>()[..] else {
            panic!("expected exactly one imported SSH host, got {ids:?}");
        };
        id
    }

    /// The fixture's remote host ID on the exporting machine, which tests
    /// follow through an import's ID remapping.
    struct SourceIds {
        ssh: HostId,
    }

    /// Fill a store with one of every kind of configuration and of every kind
    /// of installation state, following the module's naming rule.
    fn populate_source(store: &HelmStore) -> SourceIds {
        let local = local_id(store);
        exec(
            store,
            &format!(
                "UPDATE hosts SET host_identity = 'local-identity-SENTINEL', alias = 'My laptop', \
                     yolo_without_asking = 1, icon = 'laptop', color = 'teal' WHERE id = {local};
                 INSERT INTO hosts (kind, destination, entry_uuid, host_identity, alias, commands_without_asking, \
                     icon, color, credentials_json, tensorlake_credential_delivery, cache_truncated, sign_in_needed, \
                     managed_by)
                 VALUES ('ssh', 'dev@build.example', '{}', 'remote-identity-1', 'Builder', 1, 'rocket', 'copper',
                     '{{\"claude\":{{\"base_url\":\"https://proxy.example/v1\",\"token_credential\":\"endpoint-token\"}},\
                       \"github_token_credential\":\"gh-token\"}}',
                     '{{\"delivered\":\"delivery-SENTINEL\"}}', 1, 1, 'this-farhelm');
                 INSERT INTO hosts (kind, destination, entry_uuid, host_identity, tensorlake_sandbox, tensorlake_sandbox_id,
                     tensorlake_key_fingerprint)
                 VALUES ('ssh', 'box-SENTINEL@box-SENTINEL.sandbox.tensorlake.ai', '{}', 'env-identity-SENTINEL',
                     'box-SENTINEL', 'sandbox-id-SENTINEL', 'host-key-SENTINEL');",
                uuid::Uuid::new_v4(),
                uuid::Uuid::new_v4(),
            ),
        );
        let ssh: HostId = one(
            store,
            "SELECT id FROM hosts WHERE destination = 'dev@build.example'",
        );
        let environment: HostId = one(
            store,
            "SELECT id FROM hosts WHERE tensorlake_sandbox IS NOT NULL",
        );
        exec(
            store,
            &format!(
                "INSERT INTO credentials (name, kind, secret, created_at, updated_at, revision, incarnation) VALUES
                     ('gh-token', '\"github_token\"', 'ghp-SECRET-1', 11, 12, 4, '{}'),
                     ('endpoint-token', '\"endpoint_token\"', 'endpoint-SECRET-2', 11, 12, 2, '{}');
                 INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at) VALUES ('web',
                     '{{\"size\":{{\"cpus\":2,\"memory_gb\":4,\"disk_gb\":20}},\"base\":{{\"kind\":\"tensorlake_ubuntu\"}},\
                       \"packages\":[\"git\"],\"claude\":{{\"base_url\":\"https://proxy.example/v1\",\
                       \"token_credential\":\"endpoint-token\"}},\"codex\":null,\"github_token_credential\":\"gh-token\",\
                       \"tunnels\":[]}}',
                     '{{\"builder_sandbox_id\":\"builder-SENTINEL\",\
                       \"tensorlake_keys\":{{\"builder-SENTINEL\":\"recipe-key-SENTINEL\"}}}}', 5, 6);
                 UPDATE ntfy_alerts SET config = '{{\"settings\":{{\"enabled\":true,\"server_url\":\"https://ntfy.example\",\
                     \"topic\":\"topicSECRET3\",\"priority\":\"default\",\"token_set\":true,\"notify_waiting\":true,\
                     \"notify_blocked\":true}},\"token\":\"tk-SECRET-4\"}}' WHERE singleton = 1;
                 UPDATE tensorlake_account SET config = '{{\"api_key\":\"tl-SECRET-5\",\"create_without_asking\":true}}'
                     WHERE singleton = 1;
                 INSERT OR IGNORE INTO preferences (singleton) VALUES (1);
                 UPDATE preferences SET list_sort = 'title', compact = 1, auto_update_remote_hosts = 0,
                     idle_auto_suspend_minutes = 43,
                     feedback_contact = 'me@example.com', template_shortcuts = '{{\"1\":\"local-run\"}}',
                     quick_launch_template = 'local-run', last_selected = 'selected-SENTINEL',
                     voice_shortcut = 'f8', voice_preamble = 'Listen carefully:', voice_input_device_uid = 'mic-SENTINEL',
                     visit_history = '[\"visit-SENTINEL\"]', tunnel_consent = 1, welcome_seen = 1,
                     last_whats_new_release = 'release-SENTINEL', last_container_host = {environment},
                     remembered_workspace_trust = 1 WHERE singleton = 1;
                 INSERT INTO launch_templates (name, fields_json, updated_at) VALUES
                     ('local-run', '{{\"command\":\"make test\",\"host\":\"local-identity-SENTINEL\"}}', 1),
                     ('remote-run', '{{\"prompt\":\"hello\",\"host\":\"remote-identity-1\"}}', 1),
                     ('container', '{{\"target\":{{\"kind\":\"environment\",\"recipe\":\"web\",\
                         \"place\":{{\"kind\":\"podman_host\",\"host\":{ssh}}}}}}}', 1),
                     ('gone-container', '{{\"target\":{{\"kind\":\"environment\",\"recipe\":\"web\",\
                         \"place\":{{\"kind\":\"podman_host\",\"host\":{environment}}}}}}}', 1),
                     ('account', '{{\"target\":{{\"kind\":\"environment\",\"recipe\":\"web\",\
                         \"place\":{{\"kind\":\"tensorlake_account\"}}}}}}', 1),
                     ('retired', '{{\"agent\":\"cursor\"}}', 1),
                     ('sandbox-run', '{{\"command\":\"make\",\"host\":\"env-identity-SENTINEL\"}}', 1);
                 INSERT OR REPLACE INTO helm_creation_build (singleton, build) VALUES (1, 'build-SENTINEL');
                 UPDATE checkout_config SET root = '~/src', post_clone = 'make setup', claude_trust = 1, revision = 3;
                 INSERT INTO checkout_config_host (host_id, root, post_clone) VALUES
                     ({local}, '/srv/local', NULL), ({ssh}, '~/remote', 'make remote'), ({environment}, '/env-SENTINEL', NULL);
                 INSERT INTO custom_agents (id, spec_json, created_at, updated_at, remembered_wrapper_prefix) VALUES
                     ('antigravity-acp', '{{\"id\":\"antigravity-acp\",\"display_name\":\"Old agent\",\"command\":\"old-agent\",\
                       \"supports_resumption\":false,\"supports_reporting\":false}}', 7, 7, '[\"nice\"]');
                 INSERT INTO github_repository_history (github_repo) VALUES ('acme/one'), ('acme/two');
                 INSERT OR REPLACE INTO web_token (singleton, token, created_at) VALUES (1, 'web-token-SENTINEL', 1);
                 INSERT INTO session_cache (host_id, session_id, created_at, info_json)
                     VALUES ({local}, 'session-SENTINEL', 1, '{{\"cache\":\"cache-SENTINEL\"}}');
                 INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                     VALUES (NULL, 'fleet_session_limit', 'notice-SENTINEL', 1, 0, 0, 'notice-content-SENTINEL');
                 INSERT INTO announcements (id, title, body) VALUES ('announcement-SENTINEL', 'title', 'body');
                 INSERT INTO session_groups (name, folded_name, position, collapsed)
                     VALUES ('group-SENTINEL', 'group-sentinel', 0, 0);
                 INSERT INTO podman_place_claims (host_id, machine_id, uid) VALUES ({ssh}, 'machine-SENTINEL', 1000);
                 INSERT INTO environment_launch_history (admission_order, origin_entry_uuid, origin_host_id,
                     origin_host_identity, session_id, target_json, admitted_at)
                     VALUES (1, 'origin-SENTINEL', {local}, 'origin-identity-SENTINEL', 'launch-SENTINEL', '{{}}', 1);
                 ANALYZE;",
                uuid::Uuid::new_v4(),
                uuid::Uuid::new_v4(),
            ),
        );
        assert_eq!(
            one::<String>(store, "SELECT voice_input_device_uid FROM preferences"),
            "mic-SENTINEL"
        );
        SourceIds { ssh }
    }

    /// The values that identify the source installation and are not fixture
    /// text (so they carry no `SENTINEL`): every host's entry UUID, every
    /// credential's incarnation and the registry namespace.
    fn installation_identities(store: &HelmStore) -> Vec<String> {
        let conn = store.conn();
        let conn = conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT entry_uuid FROM hosts UNION ALL SELECT incarnation FROM credentials \
                 UNION ALL SELECT namespace FROM registry_namespace",
            )
            .expect("identities");
        statement
            .query_map([], |row| row.get(0))
            .expect("identities")
            .collect::<Result<_, _>>()
            .expect("identities")
    }

    /// The decompressed archive: every byte the bundle carries, manifest and
    /// database pages alike, as a reader with the file would see them.
    fn tarball(bundle: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(bundle)
            .read_to_end(&mut bytes)
            .expect("the bundle is gzip");
        bytes
    }

    /// Whether `needle` occurs anywhere in `haystack`.
    fn contains(haystack: &[u8], needle: &[u8]) -> bool {
        haystack
            .windows(needle.len())
            .any(|window| window == needle)
    }

    /// The bundle's manifest and an open copy of its database.
    fn open_bundle(bundle: &[u8]) -> (tempfile::TempDir, Connection, ConfigBundleManifest) {
        let (manifest, database) = unpack(bundle).expect("a well-formed bundle");
        let dir = tempfile::tempdir().expect("scratch directory");
        let path = dir.path().join("helm.db");
        std::fs::write(&path, database).expect("write the bundle's database");
        let conn = Connection::open(&path).expect("open the bundle's database");
        (
            dir,
            conn,
            serde_json::from_slice(&manifest).expect("manifest"),
        )
    }

    /// The bundle after `edit` changed its database or manifest, repacked the
    /// way an export packs it. For crafting bundles an export never writes.
    fn rewrite(
        bundle: &[u8],
        edit: impl FnOnce(&Connection, &mut ConfigBundleManifest),
    ) -> Vec<u8> {
        let (dir, conn, mut manifest) = open_bundle(bundle);
        edit(&conn, &mut manifest);
        drop(conn);
        let database = std::fs::read(dir.path().join("helm.db")).expect("read back");
        pack(&manifest, &database).expect("repack")
    }

    /// Load `bundle` on `store` as an import does, digest bound.
    async fn load(
        store: &HelmStore,
        bundle: &[u8],
    ) -> Result<LoadedConfigBundle, ConfigBundleError> {
        store
            .load_config_bundle(bundle.to_vec(), Some(sha256_hex(bundle)))
            .await
    }

    /// Load and apply `bundle` on `store` with no live blockers.
    async fn import(store: &HelmStore, bundle: &[u8]) -> ConfigImportApplied {
        let loaded = match load(store, bundle).await {
            Ok(loaded) => loaded,
            Err(error) => panic!("load refused: {error}"),
        };
        // The accessors PR 2's routes read must describe the bundle that was
        // loaded, not whatever the store holds.
        assert_eq!(loaded.sha256(), sha256_hex(bundle));
        assert_eq!(loaded.manifest().format, FORMAT);
        match store
            .apply_config_bundle(loaded, false, ssh_host_ids(store), Vec::new())
            .await
        {
            Ok(applied) => applied,
            Err(error) => panic!("import refused: {error}"),
        }
    }

    /// The refusal a load or import returned, for tests that expect one.
    fn refusal<T>(result: Result<T, ConfigBundleError>) -> ConfigBundleError {
        match result {
            Ok(_) => panic!("expected a refusal"),
            Err(error) => error,
        }
    }

    /// Give this machine's own row the identity an import needs it to have
    /// (R-YQD2C), for a destination that is a bare [`store`].
    fn identify(store: &HelmStore) {
        exec(
            store,
            "UPDATE hosts SET host_identity = 'dest-identity' WHERE kind = 'local'",
        );
    }

    /// A destination with configuration and state of its own, so an import's
    /// replacement and preservation are both observable.
    struct Destination {
        /// Holds the destination's state directory open for the test's
        /// lifetime; dropping it would delete `helm.db` under the store.
        _dir: tempfile::TempDir,
        store: HelmStore,
        local: HostId,
        local_entry_uuid: String,
        old_ssh: HostId,
        namespace: String,
    }

    async fn destination(local_identity: Option<&str>) -> Destination {
        let (dir, store) = store().await;
        let local = local_id(&store);
        let identity =
            local_identity.map_or("NULL".to_string(), |identity| format!("'{identity}'"));
        exec(
            &store,
            &format!(
                "UPDATE hosts SET host_identity = {identity}, links_without_asking = 1 WHERE id = {local};
                 INSERT INTO hosts (kind, destination, entry_uuid, host_identity, tailscale)
                     VALUES ('ssh', 'old@gone.example', '{}', 'old-remote', 1);
                 INSERT INTO credentials (name, kind, secret, created_at, updated_at, revision, incarnation)
                     VALUES ('dest-token', '\"github_token\"', 'dest-secret', 1, 1, 1, '{}');
                 INSERT OR IGNORE INTO preferences (singleton) VALUES (1);
                 UPDATE preferences SET list_sort = 'created', last_selected = 'dest-selected',
                     voice_input_device_uid = 'dest-mic',
                     visit_history = '[\"dest-visit\"]', tunnel_consent = 1, welcome_seen = 1,
                     last_whats_new_release = '1.2.3', last_container_host = 99, remembered_workspace_trust = 0
                     WHERE singleton = 1;
                 UPDATE checkout_config SET root = '/dest/root', revision = 5;
                 INSERT INTO launch_templates (name, fields_json, updated_at) VALUES ('dest-only', '{{}}', 1);
                 INSERT INTO github_repository_history (github_repo) VALUES ('acme/old');
                 INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                     VALUES (NULL, 'fleet_session_limit', 'dest-app', 1, 0, 0, 'kept');
                 INSERT INTO announcements (id, title, body) VALUES ('dest-announcement', 'title', 'body');",
                uuid::Uuid::new_v4(),
                uuid::Uuid::new_v4(),
            ),
        );
        let old_ssh = one(
            &store,
            "SELECT id FROM hosts WHERE destination = 'old@gone.example'",
        );
        exec(
            &store,
            &format!(
                "INSERT INTO session_cache (host_id, session_id, created_at, info_json)
                     VALUES ({old_ssh}, 'old-session', 1, '{{}}');
                 INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                     VALUES ({old_ssh}, 'host_session_limit', 'old', 1, 0, 0, 'gone');"
            ),
        );
        let local_entry_uuid = one(
            &store,
            &format!("SELECT entry_uuid FROM hosts WHERE id = {local}"),
        );
        let namespace = one(&store, "SELECT namespace FROM registry_namespace");
        Destination {
            _dir: dir,
            store,
            local,
            local_entry_uuid,
            old_ssh,
            namespace,
        }
    }

    /// A configuration moved from a populated source onto a destination.
    struct Moved {
        _source_dir: tempfile::TempDir,
        source: HelmStore,
        source_ids: SourceIds,
        destination: Destination,
        applied: ConfigImportApplied,
    }

    async fn moved(include_credentials: bool, destination_identity: Option<&str>) -> Moved {
        let (source_dir, source) = store().await;
        let source_ids = populate_source(&source);
        let bundle = source
            .export_config_bundle(ExportConfigRequest {
                include_credentials,
                ..Default::default()
            })
            .await
            .expect("export");
        let destination = destination(destination_identity).await;
        let applied = import(&destination.store, &bundle.bytes).await;
        Moved {
            _source_dir: source_dir,
            source,
            source_ids,
            destination,
            applied,
        }
    }

    /// The template `name` on `store`.
    fn template(store: &HelmStore, name: &str) -> TemplateFields {
        let json: String = store
            .conn()
            .lock()
            .query_row(
                "SELECT fields_json FROM launch_templates WHERE name = ?1",
                [name],
                |row| row.get(0),
            )
            .expect("template");
        serde_json::from_str(&json).expect("template fields")
    }

    /// Add `count` launch templates to a database, each holding the same
    /// `fields` JSON.
    fn plant_templates(conn: &Connection, count: u32, fields: &str) {
        conn.execute(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?1)
             INSERT INTO launch_templates (name, fields_json, updated_at)
                 SELECT 'planted-' || i, ?2, 1 FROM n",
            params![count, fields],
        )
        .expect("plant templates");
    }

    /// Fields just under the per-template cap that are almost all control
    /// characters, as an old release could store them (R-GAE06): about 60 KiB
    /// as JSON and a sixth of that as text.
    fn control_character_fields() -> String {
        let fields = TemplateFields {
            name: Some("\u{1}".repeat(3_000)),
            command: Some("\u{1}".repeat(3_500)),
            resume_command: Some(Some("\u{1}".repeat(3_500))),
            ..TemplateFields::default()
        };
        serde_json::to_string(&fields).expect("fields")
    }

    /// Add `count` container-only recipes and `count` SSH hosts, all tiny.
    /// Every recipe can run on every one of the hosts.
    fn plant_recipes_and_hosts(conn: &Connection, count: u32) {
        conn.execute(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?1)
             INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at)
                 SELECT 'r' || i, '{\"base\":{\"kind\":\"container_image\",\"reference\":\"docker.io/library/debian:12\",\"user\":\"dev\"},\"packages\":[],\"claude\":null,\"codex\":null,\"github_token_credential\":null,\"tunnels\":[]}', '{}', 1, 1 FROM n",
            [count],
        )
        .expect("plant recipes");
        conn.execute(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?1)
             INSERT INTO hosts (kind, destination, entry_uuid)
                 SELECT 'ssh', 'h' || i, 'exported-host-planted-' || i FROM n",
            [count],
        )
        .expect("plant hosts");
    }

    /// The export's error, for tests that expect one.
    async fn export_refusal(store: &HelmStore) -> anyhow::Error {
        match store
            .export_config_bundle(ExportConfigRequest::default())
            .await
        {
            Ok(_) => panic!("expected the export to be refused"),
            Err(error) => error,
        }
    }

    /// The container place a template targets.
    fn place(fields: &TemplateFields) -> Place {
        fields.target.as_ref().expect("a target").place()
    }

    // ---- Classification ----------------------------------------------------

    /// Why: the classification is what keeps a new table or column from
    /// leaving this machine (or being dropped) without anyone deciding;
    /// compile-time destructuring covers the Rust types, this covers the
    /// schema. Specifies: every table of a fresh current-schema database is
    /// classified, every classified table except SQLite's optional statistics
    /// exists, and a portable table's classified columns are exactly its
    /// columns.
    #[farhelm_testtrace::test]
    async fn every_table_and_column_is_classified() {
        let (_dir, store) = store().await;
        let conn = store.conn();
        let conn = conn.lock();
        let tables = table_names(&conn).expect("tables");
        for table in &tables {
            assert!(
                classify(table).is_some(),
                "table {table} is not classified for configuration export"
            );
        }
        for (table, role) in TABLES {
            if *role != Table::Bookkeeping {
                assert!(
                    tables.contains(*table),
                    "classified table {table} does not exist"
                );
            }
            let Table::Portable(columns) = role else {
                continue;
            };
            let mut statement = conn
                .prepare("SELECT name FROM pragma_table_info(?1)")
                .expect("table info");
            let actual: BTreeSet<String> = statement
                .query_map([table], |row| row.get(0))
                .expect("columns")
                .collect::<Result<_, _>>()
                .expect("columns");
            let classified: BTreeSet<String> = columns
                .iter()
                .map(|(column, _)| column.to_string())
                .collect();
            assert_eq!(
                actual, classified,
                "the classified columns of {table} differ from its schema"
            );
        }
    }

    /// Why: the import's column lists are written by hand, so a column added
    /// to a portable table and classified `Carried` would be exported and then
    /// silently dropped on import unless something compares the two; R-3F6RH
    /// promises that cannot happen.
    /// Specifies: every portable table has import statements listed here, and
    /// every `Carried` column of it is named, as a whole word, in at least one
    /// of the statements the import runs for that table.
    #[farhelm_testtrace::test]
    async fn every_carried_column_is_written_by_an_import() {
        const IMPORT_STATEMENTS: &[(&str, &[&str])] = &[
            ("hosts", &[LOCAL_HOST_UPDATE, SSH_HOST_INSERT]),
            ("preferences", &[PREFERENCES_ROW_INSERT, PREFERENCES_UPDATE]),
            ("checkout_config", &[CHECKOUT_UPDATE]),
            ("checkout_config_host", &[CHECKOUT_HOST_INSERT]),
            ("launch_templates", &[TEMPLATE_INSERT]),
            ("ntfy_alerts", &[NTFY_UPDATE]),
            ("tensorlake_account", &[TENSORLAKE_UPDATE]),
            ("tensorlake_recipes", &[RECIPE_INSERT]),
            ("credentials", &[CREDENTIAL_INSERT]),
            ("custom_agents", &[CUSTOM_AGENT_INSERT]),
            ("github_repository_history", &[REPOSITORY_INSERT]),
        ];
        let names = |sql: &str| -> BTreeSet<String> {
            sql.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect()
        };
        for (table, role) in TABLES {
            let Table::Portable(columns) = role else {
                continue;
            };
            let Some((_, statements)) = IMPORT_STATEMENTS.iter().find(|(name, _)| name == table)
            else {
                panic!("portable table {table} lists no import statements");
            };
            let written: BTreeSet<String> = statements.iter().flat_map(|sql| names(sql)).collect();
            for (column, treatment) in *columns {
                if *treatment == Carried {
                    assert!(
                        written.contains(*column),
                        "{table}.{column} is carried in the bundle but no import statement writes it"
                    );
                }
            }
        }
    }

    /// Why: an import binds its values by position, against column lists
    /// written by hand. Two of them swapped would hand one setting's value to
    /// another, a permission grant's included, and
    /// `every_carried_column_is_written_by_an_import` cannot see that, because
    /// both columns are still named. R-YQD2C promises a replaced
    /// configuration, not a shuffled one.
    /// Specifies: every setting of an SSH host, the checkout settings, the
    /// preferences and a recipe's two times arrives in the column of its own
    /// name after an export and an import. A host's credential choices and
    /// tunnels are left to the tests of their own.
    ///
    /// A field that holds a value gets one no other field of its row has. A
    /// switch holds only 0 or 1, so one import tells no more than two switches
    /// apart. Each switch therefore gets a number within its row, counted from
    /// 1, and import N plants digit N of every number: two different numbers
    /// differ in some digit. The switches come from [`TABLES`], so a newly
    /// carried one is numbered here by itself, and a new column that cannot
    /// hold 0 and 1 fails the test until it gets a value.
    #[farhelm_testtrace::test]
    async fn every_setting_arrives_in_its_own_column() {
        /// One row the import writes: how to find it on either side, its
        /// fields with their values as SQL literals, and its switches.
        struct Row {
            table: &'static str,
            find: &'static str,
            values: &'static [(&'static str, &'static str)],
            switches: Vec<&'static str>,
        }
        /// What an import writes to `table`, apart from the columns that find
        /// the row and those that have a value listed.
        fn switches(table: &str, values: &[(&str, &str)]) -> Vec<&'static str> {
            let Some(Table::Portable(columns)) = classify(table) else {
                panic!("{table} is portable");
            };
            columns
                .iter()
                .filter(|(column, treatment)| {
                    // Grants are `Special`, since they travel only on SSH hosts.
                    (*treatment == Carried || column.ends_with("_without_asking"))
                        && !["singleton", "kind", "destination", "name"].contains(column)
                        && !values.iter().any(|(valued, _)| valued == column)
                })
                .map(|(column, _)| *column)
                .collect()
        }
        // Values as the import writes them: it normalizes the JSON fields and
        // the list of file extensions.
        const HOST: &[(&str, &str)] = &[
            ("remote_farhelm", "'/opt/dev/bin/farhelm'"),
            ("remote_state_dir", "'/srv/dev/farhelm'"),
            ("host_identity", "'remote-identity-1'"),
            ("alias", "'Builder'"),
            ("icon", "'rocket'"),
            ("color", "'copper'"),
        ];
        const RECIPE: &[(&str, &str)] = &[("created_at", "5"), ("updated_at", "6")];
        const CHECKOUT: &[(&str, &str)] = &[("root", "'~/src'"), ("post_clone", "'make setup'")];
        const PREFERENCES: &[(&str, &str)] = &[
            ("list_sort", "'title'"),
            ("remembered_permissions", "'approve'"),
            (
                "remembered_wrapper_prefixes",
                r#"'{"codex":["nice","-n"]}'"#,
            ),
            ("open_extensions", "'json, md'"),
            ("quick_launch_template", "'local-run'"),
            ("template_shortcuts", r#"'{"1":"remote-run"}'"#),
            ("feedback_contact", "'me@example.com'"),
            ("terminal_link_click", "'both'"),
            ("appearance", "'dark'"),
            ("sidebar_width", "401"),
            ("terminal_text_size", "17"),
            ("idle_auto_suspend_minutes", "43"),
            ("voice_shortcut", "'f8'"),
            ("voice_preamble", "'Listen carefully:'"),
        ];
        let rows = [
            Row {
                table: "hosts",
                find: "destination = 'dev@build.example'",
                values: HOST,
                switches: switches("hosts", HOST),
            },
            Row {
                table: "checkout_config",
                find: "singleton = 1",
                values: CHECKOUT,
                switches: switches("checkout_config", CHECKOUT),
            },
            Row {
                table: "preferences",
                find: "singleton = 1",
                values: PREFERENCES,
                switches: switches("preferences", PREFERENCES),
            },
            Row {
                table: "tensorlake_recipes",
                find: "name = 'web'",
                values: RECIPE,
                switches: switches("tensorlake_recipes", RECIPE),
            },
        ];
        // The digits of the largest number, and so the imports it takes.
        let largest = rows.iter().map(|row| row.switches.len()).max().unwrap_or(0);
        let digits = usize::BITS - largest.leading_zeros();

        let (_source_dir, source) = store().await;
        populate_source(&source);
        // An identity of its own, because an import takes the grants off a
        // host that is this machine.
        let destination = destination(Some("dest-identity")).await;
        for digit in 0..digits {
            let planted = |row: &Row| -> Vec<(&'static str, String)> {
                let values = row
                    .values
                    .iter()
                    .map(|(name, sql)| (*name, sql.to_string()));
                let switches = (1usize..).zip(&row.switches);
                values
                    .chain(
                        switches.map(|(number, name)| (*name, ((number >> digit) & 1).to_string())),
                    )
                    .collect()
            };
            for row in &rows {
                let assignments: Vec<String> = planted(row)
                    .iter()
                    .map(|(name, sql)| format!("{name} = {sql}"))
                    .collect();
                exec(
                    &source,
                    &format!(
                        "UPDATE {} SET {} WHERE {}",
                        row.table,
                        assignments.join(", "),
                        row.find
                    ),
                );
            }
            let bundle = source
                .export_config_bundle(ExportConfigRequest::default())
                .await
                .expect("export");
            import(&destination.store, &bundle.bytes).await;
            for row in &rows {
                for (name, sql) in planted(row) {
                    let arrived: String = one(
                        &destination.store,
                        &format!("SELECT quote({name}) FROM {} WHERE {}", row.table, row.find),
                    );
                    assert_eq!(arrived, sql, "{}.{name}, import {digit}", row.table);
                }
            }
        }
    }

    // ---- Export ------------------------------------------------------------

    /// Why: a compaction that outgrows SQLite's cache writes a copy of the
    /// configuration to a temporary file, which by default sits in the
    /// machine's shared temporary directory (R-JVDBW).
    /// Specifies: the connection an export is scrubbed and compacted on keeps
    /// temporary data in memory (SQLite's setting 2). It asks the connection,
    /// because seeing the file itself would need a different `TMPDIR` for this
    /// process.
    #[farhelm_testtrace::test]
    fn the_exported_copys_connection_keeps_temporary_data_in_memory() {
        let dir = tempfile::tempdir().expect("scratch directory");
        let copy = dir.path().join(DATABASE_MEMBER);
        std::fs::write(&copy, b"").expect("an empty database");
        let conn = open_export_copy(&copy).expect("open");
        let store: i64 = conn
            .pragma_query_value(None, "temp_store", |row| row.get(0))
            .expect("temp_store");
        assert_eq!(store, 2);
    }

    /// Quit can skip destructors. Both an export and a load (inspection or
    /// import) must lose their copies while the operations still hold them.
    /// Ordinary drop removes just its own directory. A second cleanup
    /// must leave admission closed and unrelated files alone.
    #[farhelm_testtrace::test]
    fn quit_removes_active_bundle_directories_and_refuses_new_ones() {
        let parent = tempfile::tempdir().unwrap();
        let staging = ConfigBundleStaging(Mutex::new(Some(Vec::new())));
        let export = staging.create(parent.path()).unwrap();
        let load = staging.create(parent.path()).unwrap();
        assert_ne!(export.path, load.path);
        for dir in [&export, &load] {
            assert_eq!(
                dir.path.metadata().unwrap().permissions().mode() & 0o777,
                0o700
            );
            std::fs::write(dir.path.join(DATABASE_MEMBER), b"private").unwrap();
        }
        let live = parent.path().join(DATABASE_MEMBER);
        std::fs::write(&live, b"live").unwrap();

        let finished = staging.create(parent.path()).unwrap();
        let path = finished.path.clone();
        assert!(path.is_dir());
        drop(finished);
        assert!(!path.try_exists().unwrap());
        assert!(export.path.join(DATABASE_MEMBER).is_file());
        assert!(load.path.join(DATABASE_MEMBER).is_file());

        staging.cleanup();
        assert!(!export.path.try_exists().unwrap());
        assert!(!load.path.try_exists().unwrap());
        staging.cleanup();
        let error = staging
            .create(parent.path())
            .expect_err("admission stays closed");
        assert_eq!(error.to_string(), "Farhelm is quitting");
        assert_eq!(std::fs::read(&live).unwrap(), b"live");
        assert_eq!(std::fs::read_dir(parent.path()).unwrap().count(), 1);
    }

    /// Why: the bundle's layout is the format another Farhelm reads, and a
    /// stray sidecar or extra member could carry what the scrub removed.
    /// Specifies: exactly `manifest.json` then `helm.db`, both regular files
    /// at mode 0600 dated at the epoch; the manifest's fields; a rollback-mode
    /// database at the current schema holding only this machine's row (without
    /// its identity) and the SSH host, both with placeholder entry UUIDs; and no
    /// scratch directory left beside `helm.db`.
    #[farhelm_testtrace::test]
    async fn an_export_holds_exactly_a_manifest_and_a_scrubbed_database() {
        let (dir, store) = store().await;
        populate_source(&store);
        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        assert_eq!(bundle.sha256, sha256_hex(&bundle.bytes));

        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bundle.bytes.as_slice()));
        let members: Vec<(Vec<u8>, tar::EntryType, u32, u64)> = archive
            .entries()
            .expect("entries")
            .map(|entry| {
                let entry = entry.expect("entry");
                let header = entry.header();
                (
                    entry.path_bytes().into_owned(),
                    header.entry_type(),
                    header.mode().expect("mode"),
                    header.mtime().expect("mtime"),
                )
            })
            .collect();
        assert_eq!(
            members,
            vec![
                (b"manifest.json".to_vec(), tar::EntryType::Regular, 0o600, 0),
                (b"helm.db".to_vec(), tar::EntryType::Regular, 0o600, 0),
            ]
        );

        let (_bundle_dir, conn, manifest) = open_bundle(&bundle.bytes);
        assert_eq!(
            manifest,
            ConfigBundleManifest {
                format: FORMAT.to_string(),
                format_version: FORMAT_VERSION,
                farhelm_version: farhelm_proto::BUILD_VERSION.to_string(),
                schema_version: SCHEMA_VERSION,
                includes_credentials: false,
                local_host_templates: vec!["local-run".to_string()],
            }
        );
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("version");
        assert_eq!(version, SCHEMA_VERSION);
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .expect("journal mode");
        assert_eq!(
            mode, "delete",
            "the bundled database must not need a WAL file"
        );
        let mut statement = conn
            .prepare("SELECT kind, host_identity, entry_uuid FROM hosts ORDER BY id")
            .expect("hosts");
        let hosts: Vec<(String, Option<String>, String)> = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("hosts")
            .collect::<Result<_, _>>()
            .expect("hosts");
        assert_eq!(hosts.len(), 2, "only this machine and the SSH host travel");
        assert_eq!(hosts[0].0, "local");
        assert_eq!(hosts[0].1, None, "this machine's identity never travels");
        assert_eq!(hosts[1].1.as_deref(), Some("remote-identity-1"));
        assert!(
            hosts
                .iter()
                .all(|(_, _, uuid)| uuid.starts_with("exported-host-"))
        );

        let leftovers: Vec<_> = std::fs::read_dir(dir.path())
            .expect("state directory")
            .map(|entry| entry.expect("entry").file_name())
            .filter(|name| name.to_string_lossy().starts_with(".config-bundle-"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "scratch directories left: {leftovers:?}"
        );
    }

    /// A warning may contain an account name and a command. Export must
    /// discard it, and import must ignore one planted in a bundle.
    #[farhelm_testtrace::test]
    async fn provisioning_warnings_never_travel() {
        let (_dir, source) = store().await;
        let ids = populate_source(&source);
        let query =
            "SELECT provisioning_warning_json FROM hosts WHERE destination = 'dev@build.example'";
        source
            .save_provisioning_warning(
                ids.ssh,
                farhelm_proto::provisioning::ProvisioningOperation::Add,
                vec!["private command".into()],
            )
            .await
            .unwrap();
        let original = one::<String>(&source, query);
        assert!(original.contains("private command"));
        let bundle = source
            .export_config_bundle(ExportConfigRequest {
                include_credentials: true,
                include_ssh_host_tunnels: true,
            })
            .await
            .unwrap();
        let (_scratch, conn, _) = open_bundle(&bundle.bytes);
        assert_eq!(
            conn.query_row(query, [], |row| row.get::<_, Option<String>>(0))
                .unwrap(),
            None
        );
        drop(conn);
        let bytes = rewrite(&bundle.bytes, |conn, _| {
            assert_eq!(
                conn.execute(
                    "UPDATE hosts SET provisioning_warning_json = ?1 WHERE kind = 'ssh'",
                    [original]
                )
                .unwrap(),
                1
            );
        });
        let (_dest_dir, dest) = store().await;
        identify(&dest);
        import(&dest, &bytes).await;
        assert_eq!(one::<Option<String>>(&dest, query), None);
    }

    /// Moving a credential doesn't authorize access to local services.
    /// Only the separate tunnel opt-in carries the mappings, and the counts
    /// shown before replacement must describe exactly what arrives.
    #[farhelm_testtrace::test]
    async fn ssh_host_tunnels_travel_only_on_their_own_opt_in() {
        let (_dir, source) = store().await;
        let ids = populate_source(&source);
        let mappings = concat!(
            r#"[{"sandbox_port":8080,"host":"private.example","port":80},"#,
            r#"{"sandbox_port":8081,"host":"localhost","port":443}]"#,
        );
        exec(
            &source,
            &format!(
                "UPDATE hosts SET tunnels_json = '{mappings}' WHERE id = {};
                 INSERT INTO hosts (kind, destination, entry_uuid, tunnels_json)
                 VALUES ('ssh', 'empty.example', '{}', '[]');",
                ids.ssh,
                uuid::Uuid::new_v4()
            ),
        );
        let query = "SELECT tunnels_json FROM hosts WHERE destination = 'dev@build.example'";
        assert_eq!(one::<String>(&source, query), mappings);
        let (_dest_dir, dest) = store().await;
        identify(&dest);
        // Import each scrubbed file after a file carrying tunnels so a
        // failure to clear the previous mappings is observable.
        for (credentials, tunnels) in [(false, true), (false, false), (true, true), (true, false)] {
            let bundle = source
                .export_config_bundle(ExportConfigRequest {
                    include_credentials: credentials,
                    include_ssh_host_tunnels: tunnels,
                })
                .await
                .expect("export");
            assert_eq!(
                contains(&tarball(&bundle.bytes), b"private.example"),
                tunnels
            );
            let (_scratch, conn, _) = open_bundle(&bundle.bytes);
            let exported: Option<String> = conn
                .query_row(query, [], |row| row.get(0))
                .expect("exported mappings");
            assert_eq!(exported.as_deref(), tunnels.then_some(mappings));
            drop(conn);
            let inspection = dest
                .inspect_config_bundle(bundle.bytes.clone())
                .await
                .expect("inspect");
            assert_eq!(inspection.includes_credentials, credentials);
            assert_eq!(inspection.counts.ssh_hosts, 2);
            assert_eq!(
                inspection.counts.ssh_host_tunnels,
                if tunnels { 2 } else { 0 }
            );
            assert_eq!(inspection.counts.ssh_hosts_with_tunnels, u32::from(tunnels));
            let applied = import(&dest, &bundle.bytes).await;
            assert_eq!(applied.result.imported, inspection.counts);
            assert_eq!(
                one::<Option<String>>(&dest, query).as_deref(),
                tunnels.then_some(mappings)
            );
        }
        assert_eq!(one::<String>(&source, query), mappings);
    }

    /// The bundle can bypass the host editor and even its own SQLite
    /// constraints. Reject malformed or unauthorized lists without quoting
    /// a single byte of the submitted destinations or decoder diagnostics.
    #[farhelm_testtrace::test]
    async fn invalid_ssh_host_tunnels_refuse_the_bundle_without_echoing_values() {
        let (_dir, source) = store().await;
        populate_source(&source);
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let mapping =
            |port| serde_json::json!({"sandbox_port":port, "host":"private.example", "port":80});
        let too_many = (8000..8033).map(mapping).collect::<Vec<_>>();
        for bad in [
            serde_json::json!([mapping(22)]),
            serde_json::json!(too_many),
            serde_json::json!([mapping(8000), mapping(8000)]),
            serde_json::json!([{"sandbox_port":8000,"host":"private.example","port":80,"SECRET":1}]),
        ] {
            let bytes = rewrite(&bundle.bytes, |conn, _| {
                assert_eq!(
                    conn.execute(
                        "UPDATE hosts SET tunnels_json = ?1 WHERE kind = 'ssh'",
                        [bad.to_string()]
                    )
                    .expect("plant"),
                    1
                );
            });
            assert_eq!(
                refusal(load(&source, &bytes).await).to_string(),
                "an SSH host's outbound tunnels in the bundle are not valid"
            );
        }

        // quick_check normally catches these before decode_hosts. Exercise
        // the decoder directly too, so dropping either check is detectable.
        for (kind, value, reason) in [
            (
                "ssh",
                "SECRET",
                "an SSH host's outbound tunnels in the bundle are not valid",
            ),
            (
                "local",
                "[]",
                "only SSH hosts can have outbound tunnels in a configuration file",
            ),
        ] {
            let bytes = rewrite(&bundle.bytes, |conn, _| {
                conn.pragma_update(None, "ignore_check_constraints", true)
                    .expect("allow invalid rows");
                assert_eq!(
                    conn.execute(
                        "UPDATE hosts SET tunnels_json = ?1 WHERE kind = ?2",
                        [value, kind]
                    )
                    .expect("plant"),
                    1
                );
                assert_eq!(refusal(decode_hosts(conn)).to_string(), reason);
            });
            assert_eq!(
                refusal(load(&source, &bytes).await).to_string(),
                "this configuration file's database is damaged"
            );
        }
    }

    /// Why: the acceptance bar for an export without credentials is that no
    /// secret or installation identity survives anywhere in the file, not only
    /// in the rows a reader would query: deleted rows linger in free pages and
    /// index statistics unless the scrub zeroes and compacts them.
    /// Specifies: the decompressed bundle contains no `SECRET` or `SENTINEL`
    /// fixture byte and none of the source's entry UUIDs, registry namespace or
    /// credential incarnations, while it does contain portable configuration.
    #[farhelm_testtrace::test]
    async fn a_bundle_without_credentials_carries_no_secret_or_identity_bytes() {
        let (_dir, store) = store().await;
        populate_source(&store);
        let statistics: i64 = one(&store, "SELECT count(*) FROM sqlite_stat4");
        assert!(
            statistics > 0,
            "premise: index statistics sample stored keys"
        );
        let identities = installation_identities(&store);
        assert_eq!(
            identities.len(),
            6,
            "premise: three hosts, two credentials, one namespace"
        );

        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let bytes = tarball(&bundle.bytes);
        assert!(
            contains(&bytes, b"dev@build.example") && contains(&bytes, b"proxy.example"),
            "premise: the search sees the bundle's database text"
        );
        assert!(!contains(&bytes, b"SECRET"), "a secret survived the export");
        assert!(
            !contains(&bytes, b"SENTINEL"),
            "installation state survived the export"
        );
        for identity in identities {
            assert!(
                !contains(&bytes, identity.as_bytes()),
                "an installation identity survived the export"
            );
        }
    }

    /// Why: an export with credentials carries secrets by the user's choice,
    /// but still no installation identity: a secret copied to another machine
    /// must not let a host take it for the copy it already received.
    /// Specifies: the decompressed bundle contains every `SECRET` value, no
    /// `SENTINEL` value and none of the source's entry UUIDs, credential
    /// incarnations or registry namespace; the bundled incarnations are
    /// placeholders; and the manifest says credentials are included.
    #[farhelm_testtrace::test]
    async fn a_bundle_with_credentials_carries_secrets_but_no_identity() {
        let (_dir, store) = store().await;
        populate_source(&store);
        let identities = installation_identities(&store);
        let bundle = store
            .export_config_bundle(ExportConfigRequest {
                include_credentials: true,
                ..Default::default()
            })
            .await
            .expect("export");
        let bytes = tarball(&bundle.bytes);
        for identity in identities {
            assert!(
                !contains(&bytes, identity.as_bytes()),
                "an installation identity survived the export"
            );
        }
        for secret in [
            "ghp-SECRET-1",
            "endpoint-SECRET-2",
            "topicSECRET3",
            "tk-SECRET-4",
            "tl-SECRET-5",
        ] {
            assert!(contains(&bytes, secret.as_bytes()), "{secret} is missing");
        }
        assert!(
            !contains(&bytes, b"SENTINEL"),
            "installation state survived the export"
        );
        let (_bundle_dir, conn, manifest) = open_bundle(&bundle.bytes);
        assert!(manifest.includes_credentials);
        let incarnations: Vec<(String, i64, i64)> = conn
            .prepare("SELECT incarnation, created_at, revision FROM credentials ORDER BY name")
            .expect("credentials")
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("credentials")
            .collect::<Result<_, _>>()
            .expect("credentials");
        assert_eq!(incarnations.len(), 2);
        assert!(incarnations.iter().all(|(incarnation, created, revision)| {
            incarnation.starts_with("exported-credential-") && *created == 0 && *revision == 1
        }));
    }

    /// Why: R-8FHWR and R-8X42V keep a configuration saved before the
    /// blocked-agent switch existed asking agents exactly while ntfy alerts and
    /// their blocked switch are on. An export without credentials turns alerts
    /// off, which would silently stop the asking unless the answer is written
    /// down first.
    /// Specifies: a legacy configuration (no stored choice) that asks exports
    /// with an explicit "ask", one that does not ask exports with an explicit
    /// "do not ask", and both export with alerts off and no topic or token.
    #[farhelm_testtrace::test]
    async fn exporting_without_credentials_keeps_the_legacy_blocked_instruction() {
        for (notify_blocked, asks) in [(true, true), (false, false)] {
            let (_dir, store) = store().await;
            exec(
                &store,
                &format!(
                    "UPDATE ntfy_alerts SET config = '{{\"settings\":{{\"enabled\":true,\
                     \"server_url\":\"https://ntfy.sh\",\"topic\":\"alerts\",\"priority\":\"default\",\
                     \"token_set\":true,\"notify_blocked\":{notify_blocked}}},\"token\":\"secret-token\"}}'"
                ),
            );
            let before = store.ntfy_config().await.expect("ntfy settings");
            assert_eq!(
                (
                    before.settings.ask_agents_when_blocked,
                    before.settings.asks_agents_when_blocked()
                ),
                (None, asks),
                "premise: a legacy configuration"
            );
            let bundle = store
                .export_config_bundle(ExportConfigRequest::default())
                .await
                .expect("export");
            let (_bundle_dir, conn, _) = open_bundle(&bundle.bytes);
            let json: String = conn
                .query_row("SELECT config FROM ntfy_alerts", [], |row| row.get(0))
                .expect("ntfy settings");
            let exported: crate::ntfy::Config = serde_json::from_str(&json).expect("decode");
            assert_eq!(exported.settings.ask_agents_when_blocked, Some(asks));
            assert!(!exported.settings.enabled);
            assert!(exported.settings.topic.is_empty());
            assert!(!exported.settings.token_set);
            assert!(exported.token.is_none());
        }
    }

    /// Why: a file the user saves as their configuration must be one Farhelm
    /// can import again; a configuration over the import caps has to fail
    /// when it is exported, not on the machine the user moved to.
    /// Specifies: sizes at each import cap pass, and one byte over any of the
    /// manifest, database or bundle cap is refused. So is a configuration
    /// holding one value over its own limit, stored before the limit existed,
    /// and one whose recipe places or templates push over 32 MiB to the app.
    /// A stored shape every import refuses fails the export too, but not as a
    /// size problem.
    #[farhelm_testtrace::test]
    async fn an_export_the_import_would_refuse_is_refused() {
        let manifest = MAX_MANIFEST_BYTES as usize;
        let database = MAX_DATABASE_BYTES as usize;
        let bundle = MAX_BUNDLE_BYTES;
        assert!(check_export_fits(manifest, database, bundle).is_ok());
        let refusal = check_export_fits(manifest + 1, database, bundle).unwrap_err();
        assert!(
            refusal.downcast_ref::<ExportTooLarge>().is_some(),
            "an over-cap export is refused with the typed sentence the route shows: {refusal:#}"
        );
        assert!(check_export_fits(manifest, database + 1, bundle).is_err());
        assert!(check_export_fits(manifest, database, bundle + 1).is_err());

        let wrapper = format!("[\"{}\"]", "x".repeat(16 * 1024 + 1));
        let long = "x".repeat(4097);
        type Plant<'a> = Box<dyn Fn(&Connection) + 'a>;
        let sql = |sql: String| -> Plant<'_> {
            Box::new(move |conn: &Connection| {
                assert!(conn.execute(&sql, []).expect("plant") > 0, "{sql:.80}");
            })
        };
        const WRAPPER: &str = "a wrapper prefix is longer than";
        const HOST: &str =
            "a remote host's SSH destination, Farhelm path or state folder is longer than";
        const TOTAL: &str = "the configuration exceeds Farhelm's 32 MiB limit";
        let cases: Vec<(&str, &str, Plant<'_>)> = vec![
            (
                "remembered wrapper",
                WRAPPER,
                sql(format!(
                    "UPDATE preferences SET remembered_wrapper_prefixes = '{{\"claude\":{wrapper}}}'"
                )),
            ),
            (
                "template wrapper",
                WRAPPER,
                sql(format!(
                    "UPDATE launch_templates SET fields_json = '{{\"wrapper_prefix\":{wrapper}}}' \
                     WHERE name = 'remote-run'"
                )),
            ),
            (
                "custom agent wrapper",
                WRAPPER,
                sql(format!(
                    "UPDATE custom_agents SET remembered_wrapper_prefix = '{wrapper}'"
                )),
            ),
            (
                "host destination",
                HOST,
                sql(format!(
                    "UPDATE hosts SET destination = '{long}' WHERE destination = 'dev@build.example'"
                )),
            ),
            (
                "remote state directory",
                HOST,
                sql(format!(
                    "UPDATE hosts SET remote_state_dir = '/{long}' WHERE destination = 'dev@build.example'"
                )),
            ),
            (
                "many large templates",
                TOTAL,
                Box::new(|conn: &Connection| {
                    plant_templates(conn, 600, &control_character_fields());
                }),
            ),
            (
                "many recipe places",
                TOTAL,
                Box::new(|conn: &Connection| plant_recipes_and_hosts(conn, 300)),
            ),
        ];
        for (case, limit, plant) in cases {
            let (_dir, store) = store().await;
            populate_source(&store);
            plant(&store.conn().lock());
            let error = export_refusal(&store).await;
            let ExportTooLarge(shown) = error
                .downcast_ref()
                .unwrap_or_else(|| panic!("{case}: {error:#}"));
            assert!(
                shown.contains(limit),
                "{case}: the user is told which limit: {shown}"
            );
        }

        let (_dir, store) = store().await;
        populate_source(&store);
        exec(
            &store,
            "UPDATE launch_templates SET fields_json = '{\"name_kind\":\"fixed\"}' WHERE name = 'remote-run'",
        );
        let error = export_refusal(&store).await;
        assert!(
            error.downcast_ref::<ExportNotImportable>().is_some(),
            "{error:#}"
        );
        assert_eq!(
            error.to_string(),
            "Farhelm could not import the resulting file because a launch template in the bundle has a \
             session name kind without a session name",
            "the user is told what is wrong"
        );
    }

    // ---- Import: replacement and preservation ------------------------------

    /// Why: a devbuild saves automatic remote-host updates as off at startup so
    /// it never updates hosts it shares with a release (R-6V7AK); importing a
    /// file from a machine that never made the choice must not turn them back
    /// on until the next restart. Specifies: a bundle whose choice is unset
    /// leaves the destination's saved choice as it was, and reports no newly
    /// disabled updates.
    #[farhelm_testtrace::test]
    async fn an_unset_remote_update_choice_keeps_the_destinations_saved_one() {
        let (_source_dir, source) = store().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        exec(
            &destination.store,
            "UPDATE preferences SET auto_update_remote_hosts = 0 WHERE singleton = 1",
        );
        let applied = import(&destination.store, &bundle.bytes).await;
        assert!(!applied.auto_update_remote_hosts_disabled);
        let saved = destination
            .store
            .preferences()
            .await
            .expect("preferences")
            .auto_update_remote_hosts;
        assert_eq!(saved, Some(false));
    }

    /// Why: a laptop move must keep the new machine's own identity and
    /// everything filed under its own host while replacing the remote hosts
    /// with the old machine's, so the new machine verifies each remote and
    /// offers Take over.
    /// Specifies: this machine's row keeps its ID, entry UUID, identity and
    /// permission grants (the source's "always allow" does not arrive, the
    /// destination's own grant stays) and takes the bundle's alias and
    /// appearance; every previous
    /// SSH host is deleted with its cache and notices and reported by its
    /// ID; the bundle's SSH host is inserted with a fresh entry UUID and its remote
    /// identity; the registry namespace, app-wide notices and announcements are
    /// untouched; environment hosts never arrive.
    #[farhelm_testtrace::test]
    async fn import_keeps_this_machine_and_replaces_its_remote_hosts() {
        let moved = moved(false, Some("dest-identity")).await;
        let store = &moved.destination.store;
        let local = moved.destination.local;
        assert_eq!(local_id(store), local);
        let row: (String, Option<String>, Option<String>, bool, bool, Option<String>) = store
            .conn()
            .lock()
            .query_row(
                "SELECT entry_uuid, host_identity, alias, yolo_without_asking, links_without_asking, icon \
                 FROM hosts WHERE id = ?1",
                [local],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .expect("local row");
        assert_eq!(
            row,
            (
                moved.destination.local_entry_uuid.clone(),
                Some("dest-identity".to_string()),
                Some("My laptop".to_string()),
                false,
                true,
                Some("laptop".to_string()),
            )
        );

        assert_eq!(
            moved.applied.removed_ssh_hosts,
            vec![moved.destination.old_ssh]
        );
        assert_eq!(moved.applied.result.removed_ssh_hosts, 1);
        let old_rows: i64 = one(
            store,
            &format!(
                "SELECT (SELECT count(*) FROM hosts WHERE id = {old}) + \
                 (SELECT count(*) FROM session_cache WHERE host_id = {old}) + \
                 (SELECT count(*) FROM notices WHERE host_id = {old})",
                old = moved.destination.old_ssh
            ),
        );
        assert_eq!(
            old_rows, 0,
            "the replaced host and what was filed under it are gone"
        );

        let imported = imported_ssh_host(store);
        let row: (String, String, Option<String>, Option<String>, bool) = store
            .conn()
            .lock()
            .query_row(
                "SELECT destination, entry_uuid, host_identity, alias, commands_without_asking FROM hosts WHERE id = ?1",
                [imported],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
            )
            .expect("imported row");
        assert_eq!(row.0, "dev@build.example");
        assert!(
            uuid::Uuid::parse_str(&row.1).is_ok(),
            "a fresh registry entry UUID"
        );
        let source_uuid: String = one(
            &moved.source,
            &format!(
                "SELECT entry_uuid FROM hosts WHERE id = {}",
                moved.source_ids.ssh
            ),
        );
        assert_ne!(row.1, source_uuid);
        assert_eq!(row.2.as_deref(), Some("remote-identity-1"));
        assert_eq!(row.3.as_deref(), Some("Builder"));
        assert!(row.4);
        let hosts: i64 = one(store, "SELECT count(*) FROM hosts");
        assert_eq!(hosts, 2, "no environment host arrives");

        let namespace: String = one(store, "SELECT namespace FROM registry_namespace");
        assert_eq!(namespace, moved.destination.namespace);
        let kept: (i64, i64) = store
            .conn()
            .lock()
            .query_row(
                "SELECT (SELECT count(*) FROM notices WHERE condition_key = 'dest-app'), \
                        (SELECT count(*) FROM announcements WHERE id = 'dest-announcement')",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("kept rows");
        assert_eq!(kept, (1, 1));
    }

    /// A shortcut may have become reserved since the user saved it.
    /// The live helm falls back to defaults for rejected settings. Its
    /// own export must still import with those defaults, leaving the
    /// original row intact.
    #[farhelm_testtrace::test]
    async fn export_carries_effective_voice_preferences() {
        check_voice_export("cmd-n", "bad\n", None).await;
        // A newly reserved shortcut must leave a valid preamble alone.
        for chord in ["cmd-b", "ctrl-shift-b", "cmd-,"] {
            check_voice_export(chord, "Listen.", Some("Listen.")).await;
        }
    }

    /// Compare what the live helm and a fresh import see. Putting the
    /// original shortcut back into the file simulates an older export
    /// made while that chord was still available.
    async fn check_voice_export(chord: &str, preamble: &str, expected_preamble: Option<&str>) {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        source
            .conn()
            .lock()
            .execute(
                "UPDATE preferences SET voice_shortcut = ?1, voice_preamble = ?2",
                [chord, preamble],
            )
            .expect("seed stored voice preferences");
        let raw = || read_preferences(&source.conn().lock()).expect("stored preferences");
        let stored = raw();
        assert_eq!(stored.voice_shortcut.as_deref(), Some(chord));
        assert_eq!(stored.voice_preamble.as_deref(), Some(preamble));
        let live = source.preferences().await.expect("live preferences");
        assert_eq!(live.voice_shortcut, None);
        assert_eq!(live.voice_preamble.as_deref(), expected_preamble);

        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let (_dest_dir, destination) = store().await;
        identify(&destination);
        import(&destination, &bundle.bytes).await;
        let imported = destination
            .preferences()
            .await
            .expect("imported preferences");
        assert_eq!(imported.voice_shortcut, live.voice_shortcut);
        assert_eq!(imported.voice_preamble, live.voice_preamble);
        let after = raw();
        assert_eq!(after.voice_shortcut, stored.voice_shortcut);
        assert_eq!(after.voice_preamble, stored.voice_preamble);

        let old = rewrite(&bundle.bytes, |conn, _| {
            assert_eq!(
                conn.execute("UPDATE preferences SET voice_shortcut = ?1", [chord])
                    .unwrap(),
                1
            );
        });
        assert_eq!(
            refusal(load(&destination, &old).await).to_string(),
            "the bundle's voice dictation shortcut is not valid",
            "{chord}"
        );
    }

    /// The dictation shortcut and preamble travel with other portable
    /// preferences, including a custom idle timeout. The microphone UID identifies local hardware, so the
    /// destination keeps its own pin along with its last selection, visits,
    /// last container host, What's new baseline, welcome and retired trust
    /// memory. Tunnel consent resets (R-NM54E) and the caller learns that
    /// automatic updates are off.
    #[farhelm_testtrace::test]
    async fn import_keeps_per_install_preferences_and_resets_tunnel_consent() {
        let moved = moved(false, Some("dest-identity")).await;
        let store = &moved.destination.store;
        let preferences = store.preferences().await.expect("preferences");
        assert_eq!(preferences.list_sort.as_deref(), Some("title"));
        assert_eq!(preferences.compact, Some(true));
        assert_eq!(preferences.idle_auto_suspend_minutes, Some(43));
        assert_eq!(preferences.voice_shortcut.as_deref(), Some("f8"));
        assert_eq!(
            preferences.voice_preamble.as_deref(),
            Some("Listen carefully:")
        );
        assert_eq!(
            preferences.voice_input_device_uid.as_deref(),
            Some("dest-mic")
        );
        assert_eq!(
            preferences.feedback_contact.as_deref(),
            Some("me@example.com")
        );
        assert_eq!(
            preferences.quick_launch_template.as_deref(),
            Some("local-run")
        );
        assert_eq!(preferences.auto_update_remote_hosts, Some(false));
        assert!(moved.applied.auto_update_remote_hosts_disabled);
        assert_eq!(preferences.last_selected.as_deref(), Some("dest-selected"));
        assert_eq!(preferences.visit_history, vec!["dest-visit".to_string()]);
        assert_eq!(preferences.last_places, [Place::PodmanHost(99)]);
        assert_eq!(preferences.last_whats_new_release.as_deref(), Some("1.2.3"));
        assert_eq!(preferences.welcome_seen, Some(true));
        assert_eq!(preferences.tunnel_consent, None);
        let retired: Option<bool> =
            one(store, "SELECT remembered_workspace_trust FROM preferences");
        assert_eq!(
            retired,
            Some(false),
            "the retired column keeps the destination's value"
        );
    }

    /// Consent belongs to the destination even if someone edits the
    /// exported database to put the source's choice back in.
    #[farhelm_testtrace::test]
    async fn claude_direct_consent_never_travels() {
        let (_dir, source) = store().await;
        populate_source(&source);
        for enabled in [true, false] {
            assert_eq!(
                source
                    .conn
                    .lock()
                    .execute("UPDATE preferences SET allow_claude_direct = ?1", [enabled])
                    .unwrap(),
                1
            );
            let bundle = source
                .export_config_bundle(ExportConfigRequest::default())
                .await
                .unwrap();
            let edited = rewrite(&bundle.bytes, |conn, _| {
                let exported: Option<bool> = conn
                    .query_row("SELECT allow_claude_direct FROM preferences", [], |row| {
                        row.get(0)
                    })
                    .unwrap();
                assert_eq!(exported, None);
                assert_eq!(
                    conn.execute("UPDATE preferences SET allow_claude_direct = ?1", [enabled])
                        .unwrap(),
                    1
                );
            });
            let dest = destination(Some("dest-identity")).await;
            assert_eq!(
                dest.store
                    .conn
                    .lock()
                    .execute(
                        "UPDATE preferences SET allow_claude_direct = ?1",
                        [!enabled]
                    )
                    .unwrap(),
                1
            );
            import(&dest.store, &edited).await;
            assert_eq!(
                dest.store.preferences().await.unwrap().allow_claude_direct,
                Some(!enabled)
            );
        }
    }

    /// Why: host references are row IDs, which differ on every machine; a
    /// reference left on the source's number could point at an unrelated
    /// destination host.
    /// Specifies: checkout overrides follow this machine's row and the SSH host
    /// to their destination IDs (the environment host's override is gone); the
    /// template that ran on the source machine's own host is bound to this
    /// machine's identity; a template bound to a remote identity keeps it; one
    /// bound to an environment host's identity is bound to the unmatchable
    /// `host-not-exported` instead; a container place follows its host, a
    /// place on a host that did not travel parks on host 0, and an account
    /// place is unchanged; the checkout revision moves past the destination's.
    #[farhelm_testtrace::test]
    async fn import_moves_host_references_onto_the_destination() {
        let moved = moved(false, Some("dest-identity")).await;
        let store = &moved.destination.store;
        let imported = imported_ssh_host(store);
        let overrides: Vec<(HostId, Option<String>)> = store
            .conn()
            .lock()
            .prepare("SELECT host_id, root FROM checkout_config_host ORDER BY host_id")
            .expect("overrides")
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("overrides")
            .collect::<Result<_, _>>()
            .expect("overrides");
        assert_eq!(
            overrides,
            vec![
                (moved.destination.local, Some("/srv/local".to_string())),
                (imported, Some("~/remote".to_string())),
            ]
        );
        let checkout: (Option<String>, i64) = store
            .conn()
            .lock()
            .query_row("SELECT root, revision FROM checkout_config", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .expect("checkout");
        assert_eq!(checkout, (Some("~/src".to_string()), 6));

        assert_eq!(
            template(store, "local-run").host.as_deref(),
            Some("dest-identity")
        );
        assert_eq!(
            template(store, "remote-run").host.as_deref(),
            Some("remote-identity-1")
        );
        assert_eq!(
            template(store, "sandbox-run").host.as_deref(),
            Some(HOST_NOT_EXPORTED)
        );
        assert_eq!(
            place(&template(store, "container")),
            Place::PodmanHost(imported)
        );
        assert_eq!(
            place(&template(store, "gone-container")),
            Place::PodmanHost(0)
        );
        assert_eq!(place(&template(store, "account")), Place::TensorlakeAccount);
        let replaced: i64 = one(
            store,
            "SELECT count(*) FROM launch_templates WHERE name = 'dest-only'",
        );
        assert_eq!(replaced, 0, "the destination's own templates are replaced");
    }

    /// Why: an import recognizes an SSH host that is in fact this machine by
    /// comparing identities. Before this machine has one the comparison finds
    /// nothing, and that host would keep the permission grants, credential
    /// choices and tunnels it had on the exporting machine (R-YQD2C).
    /// Specifies: with no identity on this machine's row, inspection names that
    /// as the only blocker, and the import refuses with it and replaces
    /// nothing. Once the identity is recorded, the same bundle imports, and the
    /// host with that identity arrives without its grants or its identity.
    #[farhelm_testtrace::test]
    async fn an_import_waits_until_this_machine_has_an_identity() {
        let (_dir, source) = store().await;
        populate_source(&source);
        exec(
            &source,
            "UPDATE hosts SET yolo_without_asking = 1 WHERE destination = 'dev@build.example'",
        );
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(None).await;
        let store = &destination.store;
        let expected = vec![ConfigImportBlocker::LocalHostUnidentified];
        let inspection = store
            .inspect_config_bundle(bundle.bytes.clone())
            .await
            .expect("inspection");
        assert_eq!(inspection.blockers, expected);
        let loaded = load(store, &bundle.bytes).await.expect("load");
        match refusal(
            store
                .apply_config_bundle(loaded, false, ssh_host_ids(store), Vec::new())
                .await,
        ) {
            ConfigBundleError::Blocked(blockers) => assert_eq!(blockers, expected),
            other => panic!("expected the identity blocker, got {other:?}"),
        }
        assert_eq!(
            ssh_host_ids(store),
            BTreeSet::from([destination.old_ssh]),
            "a refused import replaces nothing"
        );

        exec(
            store,
            "UPDATE hosts SET host_identity = 'remote-identity-1' WHERE kind = 'local'",
        );
        import(store, &bundle.bytes).await;
        let arrived: (Option<String>, bool) = store
            .conn()
            .lock()
            .query_row(
                "SELECT host_identity, yolo_without_asking FROM hosts WHERE destination = 'dev@build.example'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("the imported host");
        assert_eq!(arrived, (None, false));
    }

    /// Why: the identity claim index allows one row per machine. An imported
    /// remote host that is in fact this machine (the old laptop's registry
    /// pointed at the new one) must not fail the import; cleared, the host
    /// reports Duplicate on first contact instead (R-JWFRY, R-K156Q).
    /// Specifies: an imported SSH host whose identity equals this machine's
    /// arrives without an identity, and this machine keeps its own.
    #[farhelm_testtrace::test]
    async fn an_imported_host_claiming_this_machine_arrives_without_its_identity() {
        let moved = moved(false, Some("remote-identity-1")).await;
        let store = &moved.destination.store;
        let imported = imported_ssh_host(store);
        let identity: Option<String> = one(
            store,
            &format!("SELECT host_identity FROM hosts WHERE id = {imported}"),
        );
        assert_eq!(identity, None);
        let local: Option<String> = one(
            store,
            "SELECT host_identity FROM hosts WHERE kind = 'local'",
        );
        assert_eq!(local.as_deref(), Some("remote-identity-1"));
    }

    /// Why: permission grants, credential choices and outbound tunnels were
    /// given to one installation, and the identity is what holds them to it.
    /// Left on a row whose identity the import strips, they would go to
    /// whichever machine answers that destination first. The confirmation
    /// also must not announce tunnels the import drops.
    /// Specifies: an imported SSH host claiming this machine's identity
    /// arrives without all five grants, its credential choices and its
    /// tunnels, the last two as SQL NULL; another host in the same bundle
    /// keeps all of them. Inspection and import count both hosts but only the
    /// tunnels installed, which is none when the claiming host has the
    /// bundle's only ones.
    #[farhelm_testtrace::test]
    async fn an_imported_host_claiming_this_machine_arrives_without_its_trust() {
        const TUNNELS: &str = r#"[{"sandbox_port":8080,"host":"private.example","port":80}]"#;
        /// The five grants together, whether the credential choices are other
        /// than SQL NULL (an import re-encodes their text), and the tunnels.
        type Trust = (i64, bool, Option<String>);
        let trust = |store: &HelmStore, destination: &str| -> Trust {
            store
                .conn()
                .lock()
                .query_row(
                    "SELECT yolo_without_asking + commands_without_asking + links_without_asking \
                         + local_links_without_asking + own_sessions_without_asking, \
                         credentials_json IS NOT NULL, tunnels_json FROM hosts WHERE destination = ?1",
                    [destination],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .expect("the host's row")
        };
        let (_dir, source) = store().await;
        populate_source(&source);
        exec(
            &source,
            &format!(
                "UPDATE hosts SET yolo_without_asking = 1, commands_without_asking = 1, links_without_asking = 1,
                     local_links_without_asking = 1, own_sessions_without_asking = 1, tunnels_json = '{TUNNELS}'
                     WHERE destination = 'dev@build.example';
                 INSERT INTO hosts (kind, destination, entry_uuid, host_identity, yolo_without_asking,
                     commands_without_asking, links_without_asking, local_links_without_asking,
                     own_sessions_without_asking, credentials_json, tunnels_json)
                 SELECT kind, 'other.example', '{}', 'remote-identity-2', 1, 1, 1, 1, 1, credentials_json, tunnels_json
                     FROM hosts WHERE destination = 'dev@build.example';",
                uuid::Uuid::new_v4()
            ),
        );
        let granted = trust(&source, "dev@build.example");
        assert!(
            matches!(&granted, (5, true, Some(_))),
            "premise: the host holds everything the import must clear: {granted:?}"
        );
        assert_eq!(trust(&source, "other.example"), granted);

        for other_has_tunnels in [true, false] {
            if !other_has_tunnels {
                exec(
                    &source,
                    "UPDATE hosts SET tunnels_json = NULL WHERE destination = 'other.example'",
                );
            }
            let bundle = source
                .export_config_bundle(ExportConfigRequest {
                    include_credentials: true,
                    include_ssh_host_tunnels: true,
                })
                .await
                .expect("export");
            let destination = destination(Some("remote-identity-1")).await;
            let inspection = destination
                .store
                .inspect_config_bundle(bundle.bytes.clone())
                .await
                .expect("inspect");
            assert_eq!(inspection.counts.ssh_hosts, 2);
            assert_eq!(
                inspection.counts.ssh_host_tunnels,
                u32::from(other_has_tunnels)
            );
            assert_eq!(
                inspection.counts.ssh_hosts_with_tunnels,
                u32::from(other_has_tunnels)
            );
            let applied = import(&destination.store, &bundle.bytes).await;
            assert_eq!(applied.result.imported, inspection.counts);
            assert_eq!(
                trust(&destination.store, "dev@build.example"),
                (0, false, None)
            );
            assert_eq!(
                trust(&destination.store, "other.example"),
                (5, true, other_has_tunnels.then(|| TUNNELS.to_string()))
            );
        }
    }

    /// Only an SSH host stripped of its identity loses its container
    /// templates on import. A never-connected host also arrives unpinned,
    /// but its templates must follow it. The stripped host still keeps
    /// its checkout override.
    #[farhelm_testtrace::test]
    async fn import_parks_only_the_colliding_hosts_container_templates() {
        let (_dir, source) = store().await;
        let ids = populate_source(&source);
        assert_eq!(
            place(&template(&source, "container")),
            Place::PodmanHost(ids.ssh)
        );
        for (name, identity) in [("known", Some("other-install")), ("unknown", None)] {
            let host = source
                .add_ssh_host(&format!("{name}.example"), None, None)
                .await
                .unwrap();
            let db = source.conn();
            let conn = db.lock();
            conn.execute(
                "UPDATE hosts SET host_identity = ?1 WHERE id = ?2",
                params![identity, host],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO launch_templates (name, fields_json, updated_at)
                 SELECT ?1, json_set(fields_json, '$.target.place.host', ?2), 1
                 FROM launch_templates WHERE name = 'container'",
                params![name, host],
            )
            .unwrap();
            drop(conn);
            assert_eq!(place(&template(&source, name)), Place::PodmanHost(host));
        }
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .unwrap();
        let destination = destination(Some("remote-identity-1")).await;
        let store = &destination.store;
        import(store, &bundle.bytes).await;
        assert_eq!(place(&template(store, "container")), Place::PodmanHost(0));
        assert_eq!(
            one::<String>(
                store,
                "SELECT root FROM checkout_config_host JOIN hosts ON hosts.id = host_id
                 WHERE destination = 'dev@build.example'"
            ),
            "~/remote"
        );
        let rows = store.list_hosts().await.unwrap();
        for name in ["known", "unknown"] {
            let address = format!("{name}.example");
            let row = rows
                .iter()
                .find(|row| row.destination.as_deref() == Some(address.as_str()))
                .unwrap();
            assert_eq!(place(&template(store, name)), Place::PodmanHost(row.id));
        }
    }

    /// Scrubbing rebuilds the recipe to remove credential names. It must
    /// neither invent a size nor drop one a later base switch can restore.
    /// A bundle cannot use that optionality to bypass live save validation.
    #[farhelm_testtrace::test]
    async fn scrubbed_bundles_keep_optional_recipe_sizes() {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        exec(
            &source,
            r#"
            UPDATE tensorlake_recipes SET spec_json = json_set(spec_json, '$.base',
                json('{"kind":"container_image","reference":"example.test/team/dev","user":"dev"}'));
            INSERT INTO tensorlake_recipes (name, spec_json, created_at, updated_at)
                SELECT 'small', json_remove(spec_json, '$.size'), created_at, updated_at
                FROM tensorlake_recipes WHERE name = 'web';
        "#,
        );
        let before = source.tensorlake_recipes().await.unwrap();
        assert_eq!(before.len(), 2);
        assert!(
            before
                .iter()
                .all(|(_, recipe)| recipe.github_token_credential.is_some())
        );
        assert_eq!(before[0].1.size, None);
        let dormant = before[1].1.size.unwrap();
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .unwrap();
        let (_dir, target) = store().await;
        identify(&target);
        import(&target, &bundle.bytes).await;
        let after = target.tensorlake_recipes().await.unwrap();
        assert_eq!(after.len(), 2);
        assert_eq!(after[0].1.size, None);
        assert_eq!(after[1].1.size, Some(dormant));
        assert!(
            after
                .iter()
                .all(|(_, recipe)| recipe.github_token_credential.is_none())
        );
        for edit in [
            r#"UPDATE tensorlake_recipes SET spec_json = json_set(spec_json, '$.base', json('{"kind":"tensorlake_ubuntu"}')) WHERE name = 'small'"#,
            "UPDATE tensorlake_recipes SET spec_json = json_set(spec_json, '$.size.cpus', 0) WHERE name = 'web'",
        ] {
            let invalid = rewrite(&bundle.bytes, |conn, _| {
                assert_eq!(conn.execute(edit, []).unwrap(), 1);
            });
            let error = refusal(load(&target, &invalid).await);
            assert!(
                error
                    .to_string()
                    .contains("a recipe in the bundle is not valid"),
                "{error}"
            );
        }
    }

    /// Specifies: a recipe's label survives an export and import with and
    /// without credentials, a recipe without one arrives without one, and a
    /// bundle whose label breaks the live rules is refused whole.
    /// Why: scrubbing and import each rebuild the recipe field by field, and
    /// a dropped label would only show as a description the user has to type
    /// again on the new machine. Bundles written before labels existed carry
    /// no such field.
    #[farhelm_testtrace::test]
    async fn bundles_carry_recipe_labels() {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        exec(
            &source,
            "INSERT INTO tensorlake_recipes (name, spec_json, created_at, updated_at)
                 SELECT 'old', spec_json, created_at, updated_at FROM tensorlake_recipes WHERE name = 'web';
             UPDATE tensorlake_recipes SET spec_json = json_set(spec_json, '$.label', 'Web tools') WHERE name = 'web';",
        );
        for include_credentials in [false, true] {
            let bundle = source
                .export_config_bundle(ExportConfigRequest {
                    include_credentials,
                    include_ssh_host_tunnels: false,
                })
                .await
                .unwrap();
            let (_dir, target) = store().await;
            identify(&target);
            import(&target, &bundle.bytes).await;
            let labels: Vec<_> = target
                .tensorlake_recipes()
                .await
                .unwrap()
                .into_iter()
                .map(|(name, recipe)| (name, recipe.label))
                .collect();
            assert_eq!(
                labels,
                [
                    ("old".to_owned(), None),
                    ("web".to_owned(), Some("Web tools".to_owned()))
                ],
                "with credentials: {include_credentials}"
            );
            let invalid = rewrite(&bundle.bytes, |conn, _| {
                let changed = conn
                    .execute(
                        "UPDATE tensorlake_recipes SET spec_json = json_set(spec_json, '$.label', 'two' || char(10) || 'lines') \
                         WHERE name = 'web'",
                        [],
                    )
                    .unwrap();
                assert_eq!(changed, 1);
            });
            let error = refusal(load(&target, &invalid).await);
            assert!(
                error
                    .to_string()
                    .contains("a recipe in the bundle is not valid"),
                "{error}"
            );
        }
    }

    /// Why: without credentials the bundle still replaces the whole
    /// configuration, so the destination's own secrets go too (the
    /// confirmation says so), and nothing may keep naming a credential that
    /// no longer exists (R-3W8WF).
    /// Specifies: the destination's catalog is empty; recipe and host endpoint
    /// choices keep their base URLs without token names; recipe state is empty;
    /// ntfy alerts are off and waiting alerts no longer go out (the store's
    /// cache agrees, R-9HCZM); the Tensorlake key is gone with its other
    /// choice kept; recent repositories are the bundle's, in order.
    #[farhelm_testtrace::test]
    async fn an_import_without_credentials_clears_them_on_the_destination() {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        let store = &destination.store;
        exec(
            store,
            "UPDATE ntfy_alerts SET config = '{\"settings\":{\"enabled\":true,\"server_url\":\"https://ntfy.sh\",\
             \"topic\":\"mine\",\"priority\":\"default\",\"token_set\":false}}'",
        );
        store
            .ntfy_waiting_cache()
            .store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(
            store.waiting_alerts_enabled(),
            "premise: waiting alerts were on"
        );
        let applied = import(store, &bundle.bytes).await;

        let credentials: i64 = one(store, "SELECT count(*) FROM credentials");
        assert_eq!(credentials, 0);
        assert_eq!(applied.result.imported.credentials, 0);
        let recipe: String = one(
            store,
            "SELECT spec_json FROM tensorlake_recipes WHERE name = 'web'",
        );
        let recipe: Recipe = serde_json::from_str(&recipe).expect("recipe");
        let claude = recipe.claude.expect("endpoint kept");
        assert_eq!(claude.base_url, "https://proxy.example/v1");
        assert_eq!(claude.token_credential, None);
        assert_eq!(recipe.github_token_credential, None);
        let state: String = one(
            store,
            "SELECT state_json FROM tensorlake_recipes WHERE name = 'web'",
        );
        assert_eq!(state, "{}");
        let host: String = one(
            store,
            &format!(
                "SELECT credentials_json FROM hosts WHERE id = {}",
                imported_ssh_host(store)
            ),
        );
        let host: StoredHostCredentials = serde_json::from_str(&host).expect("host choices");
        assert_eq!(host.claude.expect("endpoint kept").token_credential, None);
        assert_eq!(host.github_token_credential, None);

        let ntfy = store.ntfy_config().await.expect("ntfy");
        assert!(!ntfy.settings.enabled && ntfy.token.is_none() && ntfy.settings.topic.is_empty());
        assert_eq!(ntfy.settings.ask_agents_when_blocked, Some(true));
        assert!(!applied.ntfy_waiting);
        assert!(!store.waiting_alerts_enabled());
        let tensorlake: String = one(store, "SELECT config FROM tensorlake_account");
        let tensorlake: crate::tensorlake::config::Config =
            serde_json::from_str(&tensorlake).expect("tensorlake");
        assert_eq!(tensorlake.api_key, None);
        assert!(tensorlake.create_without_asking);

        let repositories: Vec<String> = store
            .conn()
            .lock()
            .prepare("SELECT github_repo FROM github_repository_history ORDER BY use_order")
            .expect("history")
            .query_map([], |row| row.get(0))
            .expect("history")
            .collect::<Result<_, _>>()
            .expect("history");
        assert_eq!(
            repositories,
            vec!["acme/one".to_string(), "acme/two".to_string()]
        );
    }

    /// Why: with credentials the user moves their secrets on purpose; each
    /// must arrive as a new catalog entry, because a remote host compares the
    /// incarnation to decide whether it already holds a value.
    /// Specifies: secrets and references arrive; each credential has a fresh
    /// UUID incarnation different from the source's and revision 1; ntfy and
    /// Tensorlake secrets arrive; waiting alerts are on and the cache says so.
    #[farhelm_testtrace::test]
    async fn an_import_with_credentials_mints_fresh_incarnations() {
        let moved = moved(true, Some("dest-identity")).await;
        let store = &moved.destination.store;
        let rows: Vec<(String, String, String, i64)> = store
            .conn()
            .lock()
            .prepare("SELECT name, secret, incarnation, revision FROM credentials ORDER BY name")
            .expect("credentials")
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .expect("credentials")
            .collect::<Result<_, _>>()
            .expect("credentials");
        let source: Vec<String> = moved
            .source
            .conn()
            .lock()
            .prepare("SELECT incarnation FROM credentials")
            .expect("source credentials")
            .query_map([], |row| row.get(0))
            .expect("source credentials")
            .collect::<Result<_, _>>()
            .expect("source credentials");
        assert_eq!(rows.len(), 2);
        assert_eq!(moved.applied.result.imported.credentials, 2);
        for (name, secret, incarnation, revision) in &rows {
            let expected = if name == "gh-token" {
                "ghp-SECRET-1"
            } else {
                "endpoint-SECRET-2"
            };
            assert_eq!(secret, expected);
            assert!(uuid::Uuid::parse_str(incarnation).is_ok());
            assert!(!source.contains(incarnation));
            assert_eq!(*revision, 1);
        }
        let recipe: String = one(store, "SELECT spec_json FROM tensorlake_recipes");
        let recipe: Recipe = serde_json::from_str(&recipe).expect("recipe");
        assert_eq!(recipe.github_token_credential.as_deref(), Some("gh-token"));
        let ntfy = store.ntfy_config().await.expect("ntfy");
        assert_eq!(ntfy.token.as_deref(), Some("tk-SECRET-4"));
        assert_eq!(ntfy.settings.topic, "topicSECRET3");
        assert!(ntfy.settings.token_set);
        assert!(moved.applied.ntfy_waiting);
        assert!(store.waiting_alerts_enabled());
        let tensorlake: String = one(store, "SELECT config FROM tensorlake_account");
        assert!(tensorlake.contains("tl-SECRET-5"));
    }

    /// Why: a template saved for an agent Farhelm has since retired, and a
    /// custom agent registered before its ID became reserved, still load on the
    /// live helm (R-WQSFF, R-SN1KA, R-7K330); an import that applied the stricter
    /// new-save checks would refuse to move a configuration that works.
    /// Specifies: both arrive unchanged, the custom agent with its remembered
    /// wrapper.
    #[farhelm_testtrace::test]
    async fn grandfathered_templates_and_custom_agents_survive_a_move() {
        let moved = moved(false, Some("dest-identity")).await;
        let store = &moved.destination.store;
        assert_eq!(
            template(store, "retired").agent,
            Some(farhelm_proto::LaunchHarness::Cursor)
        );
        let agent: (String, Option<String>) = store
            .conn()
            .lock()
            .query_row(
                "SELECT spec_json, remembered_wrapper_prefix FROM custom_agents WHERE id = 'antigravity-acp'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("custom agent");
        let spec: farhelm_proto::custom_agents::CustomAgent =
            serde_json::from_str(&agent.0).expect("agent");
        assert_eq!(spec.display_name, "Old agent");
        assert_eq!(agent.1.as_deref(), Some("[\"nice\"]"));
    }

    /// Why: replacing hosts cascades their group memberships, and R-C17C9
    /// retires a group in the transaction that empties it.
    /// Specifies: a group whose only member was on a replaced host is gone; a
    /// group with a member on this machine's own host stays with its member.
    #[farhelm_testtrace::test]
    async fn import_prunes_groups_emptied_by_replaced_hosts() {
        let (_source_dir, source) = store().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        let store = &destination.store;
        exec(
            store,
            &format!(
                "INSERT INTO session_groups (id, name, folded_name, position, collapsed) VALUES
                     (1, 'Remote', 'remote', 0, 0), (2, 'Local', 'local', 1, 0);
                 INSERT INTO session_group_members (host_id, session_id, group_id) VALUES
                     ({}, 'remote-session', 1), ({}, 'local-session', 2);",
                destination.old_ssh, destination.local
            ),
        );
        import(store, &bundle.bytes).await;
        let groups: Vec<String> = store
            .conn()
            .lock()
            .prepare("SELECT name FROM session_groups ORDER BY id")
            .expect("groups")
            .query_map([], |row| row.get(0))
            .expect("groups")
            .collect::<Result<_, _>>()
            .expect("groups");
        assert_eq!(groups, vec!["Local".to_string()]);
        let members: i64 = one(store, "SELECT count(*) FROM session_group_members");
        assert_eq!(members, 1);
    }

    /// Export and import preserve templates an older release could save,
    /// even when saving them today would refuse or trim a field. One such
    /// template must never block a move or get silently rewritten.
    #[farhelm_testtrace::test]
    async fn every_grandfathered_template_shape_survives_a_move() {
        // A fixed Sol ID would stop testing the wrong-agent case once its successor ships (R-XB084).
        let catalog = crate::launches::launcher_catalog();
        let sol = catalog
            .iter()
            .find(|model| model.latest && model.family == "sol")
            .expect("current Sol");
        let wrong_agent = serde_json::json!({"agent": "claude", "model": sol.id}).to_string();
        let fields = serde_json::from_str(&wrong_agent).expect("fields");
        assert!(
            !farhelm_proto::launcher::check_template_save_values(&fields, Some(&catalog))
                .is_empty(),
            "expected Claude to refuse {wrong_agent}"
        );
        let shapes = [
            // A move keeps even the spaces Save would trim from a model ID.
            wrong_agent.as_str(),
            r#"{"model":"two words"}"#,
            r#"{"model":"   "}"#,
            r#"{"model":" example "}"#,
            r#"{"destination":{"folder":"."}}"#,
            r#"{"destination":{"folder":"~user/work"}}"#,
            r#"{"destination":{"folder":""}}"#,
            r#"{"agent":"bash","model":"example"}"#,
            r#"{"agent":"bash","effort":"high"}"#,
            r#"{"agent":"bash","permissions":"guarded"}"#,
            r#"{"agent":"bash","prompt":"hello"}"#,
            r#"{"agent":"bash","model":null,"effort":null,"permissions":null}"#,
            r#"{"agent":"pi","permissions":"yolo"}"#,
            // Retired agent types (R-WQSFF, R-SN1KA).
            r#"{"agent":"cursor"}"#,
            r#"{"agent":"grok"}"#,
            // An agent type no command may declare, and a quoted placeholder (R-MDN9D).
            r#"{"kind":"command","agent":"bash","command":"make"}"#,
            r#"{"command":"run '{cwd}'"}"#,
            // Control characters the editor now refuses (R-GAE06).
            r#"{"name":"a\u0001b","command":"make\u0007","resume_command":"make\u0001"}"#,
            // An explicit YOLO No for a custom agent (R-ZKT83).
            r#"{"kind":"command","agent":"custom","command":"acme","yolo":false}"#,
            // A model outside the custom agent grammar (R-HBESS, R-JGKYE).
            r#"{"agent":"custom","custom_agent":"acme-code","model":"BAD MODEL"}"#,
            // An ID a later release reserved (R-7K330).
            r#"{"agent":"custom","custom_agent":"antigravity-acp"}"#,
        ];
        let (_source_dir, source) = store().await;
        for (index, json) in shapes.iter().enumerate() {
            source
                .conn()
                .lock()
                .execute(
                    "INSERT INTO launch_templates (name, fields_json, updated_at) VALUES (?1, ?2, 1)",
                    params![format!("old-{index}"), json],
                )
                .expect("plant");
        }
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        import(&destination.store, &bundle.bytes).await;
        for (index, json) in shapes.iter().enumerate() {
            let expected: TemplateFields = serde_json::from_str(json).expect("fields");
            assert_eq!(
                template(&destination.store, &format!("old-{index}")),
                expected,
                "{json}"
            );
        }
    }

    // ---- Import: blockers and consent --------------------------------------

    /// Why: an import forgets every environment host and recipe record, and
    /// either would leave a running sandbox, container or built artifact that
    /// nothing in Farhelm points at any more. A Podman probe's claim records
    /// nothing billable and cascades with its host (R-96VWX).
    /// Specifies: inspection and import name the environment host and the
    /// recipe with recorded artifacts and change nothing; with those gone, a
    /// live blocker from the caller still refuses; with none, the import
    /// succeeds, keeps this machine's claim and drops the replaced host's.
    #[farhelm_testtrace::test]
    async fn environment_hosts_and_recipe_artifacts_block_an_import_but_probe_claims_do_not() {
        let (_source_dir, source) = store().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        let store = &destination.store;
        exec(
            store,
            &format!(
                "INSERT INTO hosts (kind, destination, entry_uuid, tensorlake_sandbox)
                     VALUES ('ssh', 'box@box.sandbox.tensorlake.ai', '{}', 'box');
                 INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at)
                     VALUES ('built', '{{}}', '{{\"builder_sandbox_id\":\"sbx\"}}', 1, 1),
                            ('clean', '{{}}', '{{}}', 1, 1);
                 INSERT INTO podman_place_claims (host_id, machine_id, uid) VALUES
                     ({}, 'local-machine', 1000), ({}, 'remote-machine', 1000);",
                uuid::Uuid::new_v4(),
                destination.local,
                destination.old_ssh,
            ),
        );
        let expected = vec![
            ConfigImportBlocker::EnvironmentHost {
                name: "box".to_string(),
            },
            ConfigImportBlocker::RecipeArtifacts {
                recipe: "built".to_string(),
            },
        ];
        let inspection = store
            .inspect_config_bundle(bundle.bytes.clone())
            .await
            .expect("inspection");
        assert_eq!(inspection.blockers, expected);
        let loaded = load(store, &bundle.bytes).await.expect("load");
        match refusal(
            store
                .apply_config_bundle(loaded, false, ssh_host_ids(store), Vec::new())
                .await,
        ) {
            ConfigBundleError::Blocked(blockers) => assert_eq!(blockers, expected),
            other => panic!("expected blockers, got {other:?}"),
        }
        let unchanged: i64 = one(
            store,
            "SELECT count(*) FROM hosts WHERE destination = 'old@gone.example'",
        );
        assert_eq!(unchanged, 1, "a blocked import changes nothing");

        exec(
            store,
            "DELETE FROM hosts WHERE tensorlake_sandbox IS NOT NULL; DELETE FROM tensorlake_recipes WHERE name = 'built';",
        );
        let busy = ConfigImportBlocker::Busy {
            what: "a recipe build".to_string(),
        };
        let loaded = load(store, &bundle.bytes).await.expect("load");
        match refusal(
            store
                .apply_config_bundle(loaded, false, ssh_host_ids(store), vec![busy.clone()])
                .await,
        ) {
            ConfigBundleError::Blocked(blockers) => assert_eq!(blockers, vec![busy]),
            other => panic!("expected the live blocker, got {other:?}"),
        }

        import(store, &bundle.bytes).await;
        let claims: Vec<HostId> = store
            .conn()
            .lock()
            .prepare("SELECT host_id FROM podman_place_claims")
            .expect("claims")
            .query_map([], |row| row.get(0))
            .expect("claims")
            .collect::<Result<_, _>>()
            .expect("claims");
        assert_eq!(claims, vec![destination.local]);
    }

    /// Why: the import deletes whatever ordinary SSH rows exist when its
    /// transaction runs, while the caller locks, and later tears down, the
    /// hosts it saw before. A host added or removed in between would be
    /// deleted without its lock and left running, or torn down twice.
    /// Specifies: an import whose expected set lacks a host added after it was
    /// read, or names a host that is no longer there, is refused as busy with
    /// the remote-hosts wording and changes nothing. Each case's set is wrong
    /// in that one way only, so neither can be refused for the other's reason.
    #[farhelm_testtrace::test]
    async fn an_import_refuses_when_the_remote_hosts_changed_since_they_were_locked() {
        let (_source_dir, source) = store().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        let store = &destination.store;
        let busy = vec![ConfigImportBlocker::Busy {
            what: REMOTE_HOSTS_CHANGED.to_string(),
        }];

        let locked = ssh_host_ids(store);
        exec(
            store,
            &format!(
                "INSERT INTO hosts (kind, destination, entry_uuid) VALUES ('ssh', 'new@added.example', '{}');",
                uuid::Uuid::new_v4()
            ),
        );
        let mut stale = ssh_host_ids(store);
        assert!(stale.insert(9999), "premise: no host has this ID");
        for (case, expected) in [("added", locked), ("removed", stale)] {
            let loaded = load(store, &bundle.bytes).await.expect("load");
            match refusal(
                store
                    .apply_config_bundle(loaded, false, expected, Vec::new())
                    .await,
            ) {
                ConfigBundleError::Blocked(blockers) => assert_eq!(blockers, busy, "{case}"),
                other => panic!("{case}: expected the busy blocker, got {other:?}"),
            }
        }
        let hosts: i64 = one(store, "SELECT count(*) FROM hosts WHERE kind = 'ssh'");
        assert_eq!(hosts, 2, "a refused import deletes nothing");
    }

    /// Why: the user confirms one exact file (R-MSEN9); a different file
    /// behind the same name must not be imported on that confirmation.
    /// Specifies: inspection reports the bundle's digest; loading with another
    /// digest is refused even for a valid bundle, and before anything is
    /// unpacked: bytes that cannot be unpacked get the same refusal.
    #[farhelm_testtrace::test]
    async fn an_import_refuses_a_bundle_other_than_the_confirmed_one() {
        let (_dir, store) = store().await;
        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let inspection = store
            .inspect_config_bundle(bundle.bytes.clone())
            .await
            .expect("inspection");
        assert_eq!(inspection.bundle_sha256, bundle.sha256);
        assert!(inspection.version_matches());
        let garbage = b"not an archive".to_vec();
        assert!(
            matches!(
                refusal(load(&store, &garbage).await),
                ConfigBundleError::Malformed(_)
            ),
            "premise: unpacking these bytes fails"
        );
        let other = "0".repeat(64);
        for (file, bytes) in [
            ("a good bundle", bundle.bytes),
            ("no archive at all", garbage),
        ] {
            assert!(
                matches!(
                    refusal(store.load_config_bundle(bytes, Some(other.clone())).await),
                    ConfigBundleError::DigestMismatch
                ),
                "{file}"
            );
        }
    }

    /// Why: only an import into the exporting version is guaranteed; another
    /// version may misread the configuration, so it needs the user's explicit
    /// "Try to import it anyway".
    /// Specifies: inspection reports the mismatch; an import without the
    /// opt-in is refused and changes nothing; with it, the import succeeds.
    #[farhelm_testtrace::test]
    async fn a_version_mismatch_needs_explicit_acceptance() {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        let bundle = source
            .export_config_bundle_as(ExportConfigRequest::default(), "0.0.1-older")
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        let store = &destination.store;
        let inspection = store
            .inspect_config_bundle(bundle.bytes.clone())
            .await
            .expect("inspection");
        assert_eq!(inspection.exported_version, "0.0.1-older");
        assert!(!inspection.version_matches());
        let loaded = load(store, &bundle.bytes).await.expect("load");
        assert!(matches!(
            refusal(
                store
                    .apply_config_bundle(loaded, false, ssh_host_ids(store), Vec::new())
                    .await
            ),
            ConfigBundleError::VersionMismatchNotAccepted { .. }
        ));
        let sort: Option<String> = one(store, "SELECT list_sort FROM preferences");
        assert_eq!(
            sort.as_deref(),
            Some("created"),
            "a refused import changes nothing"
        );
        let loaded = load(store, &bundle.bytes).await.expect("load");
        store
            .apply_config_bundle(loaded, true, ssh_host_ids(store), Vec::new())
            .await
            .expect("accepted import");
        let sort: Option<String> = one(store, "SELECT list_sort FROM preferences");
        assert_eq!(sort.as_deref(), Some("title"));
    }

    // ---- Load: schema versions ---------------------------------------------

    /// A malformed portable timeout would otherwise look like a request
    /// to use the default. Refuse it during load, before any import writes.
    #[farhelm_testtrace::test]
    async fn invalid_idle_timeout_refuses_the_bundle() {
        let (_dir, source) = store().await;
        populate_source(&source);
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let bytes = rewrite(&bundle.bytes, |conn, _| {
            assert_eq!(
                conn.execute(
                    "UPDATE preferences SET idle_auto_suspend_minutes = 1441",
                    []
                )
                .unwrap(),
                1
            );
            assert_eq!(
                read_preferences(conn).unwrap().idle_auto_suspend_minutes,
                None
            );
        });
        assert_eq!(
            refusal(load(&source, &bytes).await).to_string(),
            "the bundle's idle auto-suspend timeout is not valid"
        );
    }

    /// Why: an older Farhelm's bundle is read through the same migration
    /// ladder as an older `helm.db`, on the temporary copy only.
    /// Specifies: a bundle rewound to schema 107 (before SSH hosts had their
    /// own credential choices) loads, imports its hosts and preferences, and
    /// the imported host has no credential choices or outbound tunnels.
    /// The ladder marks the bundle's own copy of the host as this Farhelm's,
    /// since its schema is from before imports existed; the imported host
    /// still has no record of who manages it, because this helm has never
    /// connected to it (R-F3K7T).
    /// A bundle predating idle auto-suspend leaves its timeout unset.
    /// The missing voice settings restore defaults and leave the local mic pinned.
    #[farhelm_testtrace::test]
    async fn an_older_bundle_is_migrated_on_a_temporary_copy() {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let older = rewrite(&bundle.bytes, |conn, manifest| {
            conn.execute_batch(
                "ALTER TABLE preferences DROP COLUMN voice_input_device_uid;
                 ALTER TABLE preferences DROP COLUMN allow_claude_direct;
                 ALTER TABLE preferences DROP COLUMN grok_trust_hint_dismissed;
                 ALTER TABLE checkout_config DROP COLUMN grok_trust;
                 ALTER TABLE preferences DROP COLUMN voice_preamble;
                 ALTER TABLE preferences DROP COLUMN voice_shortcut;
                 ALTER TABLE preferences DROP COLUMN idle_auto_suspend_minutes;
                 ALTER TABLE hosts RENAME COLUMN environment_suspended_at TO tensorlake_suspended_at;
                 ALTER TABLE hosts DROP COLUMN provisioning_warning_json;
                 ALTER TABLE hosts DROP COLUMN tensorlake_key_fingerprint;
                 ALTER TABLE hosts DROP COLUMN managed_by;
                 ALTER TABLE hosts DROP COLUMN environment_suspend_cause;
                 ALTER TABLE hosts DROP COLUMN tunnels_json;
                 ALTER TABLE hosts DROP COLUMN credentials_json; PRAGMA user_version = 107;",
            )
            .expect("rewind");
            manifest.schema_version = 107;
        });
        let (_dir, conn, _) = open_bundle(&older);
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("version");
        assert_eq!(version, 107, "premise: an older schema");
        drop(conn);

        let destination = destination(Some("dest-identity")).await;
        exec(
            &destination.store,
            "UPDATE preferences SET voice_shortcut = 'f8', voice_preamble = 'Old prompt:'",
        );
        let before = destination.store.preferences().await.expect("preferences");
        assert_eq!(before.voice_shortcut.as_deref(), Some("f8"));
        assert_eq!(before.voice_preamble.as_deref(), Some("Old prompt:"));
        assert_eq!(before.voice_input_device_uid.as_deref(), Some("dest-mic"));
        import(&destination.store, &older).await;
        let store = &destination.store;
        let after = store.preferences().await.expect("preferences");
        assert_eq!(after.voice_shortcut, None);
        assert_eq!(after.voice_preamble, None);
        assert_eq!(after.voice_input_device_uid, before.voice_input_device_uid);
        // Read before the query below: it holds the connection's lock.
        assert_eq!(
            store.preferences().await.unwrap().idle_auto_suspend_minutes,
            None
        );
        let imported = imported_ssh_host(store);
        let host: (String, Option<String>, Option<String>) = store
            .conn()
            .lock()
            .query_row(
                "SELECT destination, credentials_json, tunnels_json FROM hosts WHERE id = ?1",
                [imported],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("host");
        assert_eq!(host, ("dev@build.example".to_string(), None, None));
        let (identity, managed_by): (Option<String>, Option<String>) = store
            .conn()
            .lock()
            .query_row(
                "SELECT host_identity, managed_by FROM hosts WHERE id = ?1",
                [imported],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("host");
        assert!(
            identity.is_some(),
            "premise: the ladder marks a host with an identity"
        );
        assert_eq!(managed_by, None);
        let sort: Option<String> = one(store, "SELECT list_sort FROM preferences");
        assert_eq!(sort.as_deref(), Some("title"));
    }

    /// Why: a newer schema could hold anything this build would misread, and
    /// schema 0 is not a Farhelm database at all; both must be refused before
    /// the confirmation, without touching the live database.
    /// Specifies: inspection and import of either are refused as unsupported
    /// and the destination's preferences are unchanged.
    #[farhelm_testtrace::test]
    async fn newer_and_zero_schemas_are_refused_before_confirmation() {
        let (_source_dir, source) = store().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        let store = &destination.store;
        for version in [SCHEMA_VERSION + 1, 0] {
            let rewritten = rewrite(&bundle.bytes, |conn, manifest| {
                conn.execute_batch(&format!("PRAGMA user_version = {version};"))
                    .expect("restamp");
                manifest.schema_version = version;
            });
            assert!(matches!(
                refusal(store.inspect_config_bundle(rewritten.clone()).await),
                ConfigBundleError::UnsupportedSchema { .. }
            ));
            assert!(matches!(
                refusal(load(store, &rewritten).await),
                ConfigBundleError::UnsupportedSchema { .. }
            ));
        }
        let sort: Option<String> = one(store, "SELECT list_sort FROM preferences");
        assert_eq!(sort.as_deref(), Some("created"));
    }

    // ---- Load: hardening ---------------------------------------------------

    /// One archive member for the hardening fixtures: its type, raw name bytes
    /// (written straight into the header, so the tar writer's own path checks
    /// do not stop a hostile name) and data.
    struct Member<'a> {
        kind: tar::EntryType,
        name: &'a [u8],
        data: &'a [u8],
    }

    /// A `.tar.gz` with exactly `members`, built without the safeguards an
    /// honest writer applies.
    fn archive(members: &[Member<'_>]) -> Vec<u8> {
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::fast(),
        ));
        for member in members {
            let mut header = tar::Header::new_gnu();
            header.as_old_mut().name[..member.name.len()].copy_from_slice(member.name);
            header.set_entry_type(member.kind);
            header.set_mode(0o600);
            header.set_size(member.data.len() as u64);
            header.set_cksum();
            builder.append(&header, member.data).expect("append");
        }
        builder
            .into_inner()
            .expect("archive")
            .finish()
            .expect("compress")
    }

    /// Why: the bundle comes from another machine, and an unpacker that
    /// followed a link, wrote outside its directory, or read without bound
    /// would hand that machine the importing one's files or disk; a database
    /// whose schema lost a constraint would let duplicates reach the import's
    /// inserts. Each case asserts its exact refusal so it cannot pass for an
    /// unrelated reason (a link refused for its size, say).
    /// Specifies: symbolic and hard links, device members and small GNU
    /// long-name and PAX headers (before otherwise valid members) are refused
    /// as not plain files; traversing, absolute and unknown names as files
    /// Farhelm does not export; a duplicate and a missing member; a member
    /// over its cap even when its content is otherwise valid; data that is not
    /// a gzip archive; a database without SQLite's header; a truncated
    /// database as damaged; a trigger or view as objects Farhelm never
    /// exports; and a dropped unique index (with the duplicate it admits), an
    /// extra table, an extra index, a foreign key to a name that ends in a
    /// no-break space, or a table whose `STRICT` follows a NUL in a comment, as
    /// a layout Farhelm does not export.
    #[farhelm_testtrace::test]
    async fn hostile_archives_and_databases_are_refused() {
        const NOT_PLAIN: &str = "this configuration file holds something other than plain files";
        const UNKNOWN: &str = "this configuration file holds files Farhelm does not export";
        const LAYOUT: &str =
            "this configuration file's database is not laid out the way Farhelm exports it";
        const NEVER_EXPORTED: &str =
            "this configuration file's database holds objects Farhelm never exports";
        let (_dir, store) = store().await;
        populate_source(&store);
        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let (manifest, database) = unpack(&bundle.bytes).expect("unpack");
        let regular = tar::EntryType::Regular;
        fn member<'a>(kind: tar::EntryType, name: &'a [u8], data: &'a [u8]) -> Member<'a> {
            Member { kind, name, data }
        }
        let pair = |manifest: &[u8], database: &[u8]| {
            archive(&[
                member(regular, b"manifest.json", manifest),
                member(regular, b"helm.db", database),
            ])
        };
        // Valid JSON (trailing whitespace is allowed), so only the cap can
        // refuse it.
        let mut oversized = manifest.clone();
        oversized.resize(MAX_MANIFEST_BYTES as usize + 1, b' ');
        assert!(
            serde_json::from_slice::<ConfigBundleManifest>(&oversized).is_ok(),
            "premise: the oversized manifest is otherwise valid"
        );
        let truncated = &database[..database.len() / 2];
        let edited = |sql: &str| {
            rewrite(&bundle.bytes, |conn, _| {
                conn.execute_batch(sql).expect("plant");
            })
        };
        let cases: Vec<(&str, Vec<u8>, &str)> = vec![
            (
                "symbolic link",
                archive(&[
                    member(regular, b"manifest.json", &manifest),
                    member(tar::EntryType::Symlink, b"helm.db", b""),
                ]),
                NOT_PLAIN,
            ),
            (
                "hard link",
                archive(&[
                    member(regular, b"manifest.json", &manifest),
                    member(tar::EntryType::Link, b"helm.db", b""),
                ]),
                NOT_PLAIN,
            ),
            (
                "device",
                archive(&[
                    member(regular, b"manifest.json", &manifest),
                    member(tar::EntryType::Char, b"helm.db", b""),
                ]),
                NOT_PLAIN,
            ),
            // Small, so that only the header check can refuse them and not a
            // size limit. Each describes the member after it the way its
            // format does, so a reader that honored it would accept the file.
            (
                "GNU long name",
                archive(&[
                    member(tar::EntryType::GNULongName, b"long", b"manifest.json\0"),
                    member(regular, b"manifest.json", &manifest),
                    member(regular, b"helm.db", &database),
                ]),
                NOT_PLAIN,
            ),
            (
                "PAX header",
                archive(&[
                    member(tar::EntryType::XHeader, b"pax", b"22 path=manifest.json\n"),
                    member(regular, b"manifest.json", &manifest),
                    member(regular, b"helm.db", &database),
                ]),
                NOT_PLAIN,
            ),
            (
                "traversal",
                archive(&[
                    member(regular, b"manifest.json", &manifest),
                    member(regular, b"../helm.db", &database),
                ]),
                UNKNOWN,
            ),
            (
                "absolute",
                archive(&[
                    member(regular, b"manifest.json", &manifest),
                    member(regular, b"/helm.db", &database),
                ]),
                UNKNOWN,
            ),
            (
                "unknown",
                archive(&[
                    member(regular, b"manifest.json", &manifest),
                    member(regular, b"helm.db", &database),
                    member(regular, b"notes.txt", b"hi"),
                ]),
                UNKNOWN,
            ),
            (
                "duplicate",
                archive(&[
                    member(regular, b"manifest.json", &manifest),
                    member(regular, b"manifest.json", &manifest),
                    member(regular, b"helm.db", &database),
                ]),
                "this configuration file holds a file twice",
            ),
            (
                "missing",
                archive(&[member(regular, b"manifest.json", &manifest)]),
                "this configuration file is missing part of the configuration",
            ),
            (
                "oversized",
                pair(&oversized, &database),
                "this configuration file holds a file larger than Farhelm exports",
            ),
            (
                "not gzip",
                b"this is not an archive".to_vec(),
                "this is not a Farhelm configuration file",
            ),
            (
                "not sqlite",
                pair(&manifest, b"definitely not a database"),
                "this configuration file's database is not a database",
            ),
            (
                "truncated",
                pair(&manifest, truncated),
                "this configuration file's database is damaged",
            ),
            (
                "trigger",
                edited("CREATE TRIGGER planted AFTER UPDATE ON preferences BEGIN SELECT 1; END;"),
                NEVER_EXPORTED,
            ),
            (
                "view",
                edited("CREATE VIEW planted AS SELECT * FROM hosts;"),
                NEVER_EXPORTED,
            ),
            (
                "duplicate destination",
                edited(
                    "DROP INDEX hosts_ssh_destination;
                     INSERT INTO hosts (kind, destination, entry_uuid)
                         VALUES ('ssh', 'dev@build.example', 'exported-host-planted');",
                ),
                LAYOUT,
            ),
            (
                "second local row",
                edited(
                    "DROP INDEX hosts_one_local_row;
                     INSERT INTO hosts (kind, entry_uuid) VALUES ('local', 'exported-host-planted');",
                ),
                LAYOUT,
            ),
            (
                "duplicate identity",
                edited(
                    "DROP INDEX hosts_identity_claim;
                     INSERT INTO hosts (kind, destination, entry_uuid, host_identity)
                         VALUES ('ssh', 'other@build.example', 'exported-host-planted', 'remote-identity-1');",
                ),
                LAYOUT,
            ),
            ("extra table", edited("CREATE TABLE planted (x);"), LAYOUT),
            (
                "extra index",
                edited("CREATE INDEX planted ON hosts (alias);"),
                LAYOUT,
            ),
            // SQLite accepts it and reads the space as part of the name, so
            // the override's key points at no table.
            (
                "no-break space in a foreign key",
                rewrite(&bundle.bytes, |conn, _| {
                    conn.pragma_update(None, "writable_schema", true)
                        .expect("allow the edit");
                    let changed = conn
                        .execute(
                            "UPDATE sqlite_master
                             SET sql = replace(sql, 'REFERENCES hosts (id)', 'REFERENCES hosts' || char(160) || '(id)')
                             WHERE name = 'checkout_config_host' AND instr(sql, 'REFERENCES hosts (id)') > 0",
                            [],
                        )
                        .expect("plant");
                    assert_eq!(changed, 1, "premise: the key is spelled that way");
                }),
                LAYOUT,
            ),
            // SQLite reads the text up to the NUL, so the table loses STRICT
            // although the word is still in its text.
            (
                "STRICT hidden behind a NUL in a comment",
                rewrite(&bundle.bytes, |conn, _| {
                    conn.pragma_update(None, "writable_schema", true)
                        .expect("allow the edit");
                    let changed = conn
                        .execute(
                            "UPDATE sqlite_master
                             SET sql = substr(sql, 1, length(sql) - length('STRICT'))
                                 || '--' || char(0) || char(10) || 'STRICT'
                             WHERE name = 'checkout_config_host' AND sql LIKE '%) STRICT'",
                            [],
                        )
                        .expect("plant");
                    assert_eq!(changed, 1, "premise: the text ends in STRICT");
                }),
                LAYOUT,
            ),
        ];
        for (case, bytes, expected) in cases {
            match store.inspect_config_bundle(bytes).await {
                Err(ConfigBundleError::Malformed(message)) => {
                    assert_eq!(message, expected, "{case}: refused for another reason");
                }
                Err(other) => panic!("{case}: expected a malformed-bundle refusal, got {other:?}"),
                Ok(_) => panic!("{case}: accepted"),
            }
        }
    }

    /// Why: the tar reader reads the content of a GNU long-name, long-link or
    /// PAX header into memory without a limit of its own, so a small compressed
    /// file could exhaust the helm's memory while it was only being inspected
    /// (R-GTD84).
    /// Specifies: such a header holding more than a whole bundle may decompress
    /// to is refused as not a plain file. That sentence is what shows the
    /// content was never read: reading it runs into the decompression limit,
    /// which refuses the file as not a configuration file at all.
    #[farhelm_testtrace::test]
    async fn an_oversized_extended_header_is_refused_unread() {
        let content = vec![0; MAX_UNPACKED_BYTES as usize + 1];
        for kind in [
            tar::EntryType::GNULongName,
            tar::EntryType::GNULongLink,
            tar::EntryType::XHeader,
        ] {
            let bomb = archive(&[Member {
                kind,
                name: b"header",
                data: &content,
            }]);
            assert!(
                bomb.len() < MAX_BUNDLE_BYTES,
                "premise: the compressed file is small enough to reach the unpacker"
            );
            match unpack(&bomb) {
                Err(ConfigBundleError::Malformed(message)) => assert_eq!(
                    message, "this configuration file holds something other than plain files",
                    "{kind:?}"
                ),
                other => panic!("{kind:?}: expected a malformed-bundle refusal, got {other:?}"),
            }
        }
    }

    /// Why: the header check refuses the known decompression bombs before the
    /// total limit applies, so no bundle fixture can reach the limit. This
    /// covers the reader alone; no test fails if `unpack` stops using it. A
    /// limit that quietly ended the stream could pass a cut-off archive for a
    /// whole one.
    /// Specifies: input of exactly the limit reads through to its end, and one
    /// byte more fails with `InvalidData`.
    #[farhelm_testtrace::test]
    async fn the_unpacking_limit_fails_the_read_past_it() {
        let read = |input: &[u8]| {
            let mut out = Vec::new();
            Bounded {
                inner: input,
                left: 4,
            }
            .read_to_end(&mut out)
            .map(|_| out)
        };
        assert_eq!(read(b"1234").expect("input at the limit"), b"1234");
        let refused = read(b"12345").expect_err("input over the limit");
        assert_eq!(refused.kind(), std::io::ErrorKind::InvalidData);
    }

    /// Why: the decode trusts nothing about how the exporting helm filled its
    /// rows. An environment host would make the importing helm believe it owns
    /// a sandbox or container; a bundle without this machine's row, or with
    /// two hosts under one name, would break the registry's invariants
    /// (R-FMHRZ, R-S6C8B); a host with ID 0 would be handed every template
    /// place whose host did not travel (R-YQD2C); an override for a host the bundle does not hold
    /// would land on whatever the destination numbers that way.
    /// Specifies: each of those is refused as invalid with its own fixed
    /// sentence, before anything is written.
    #[farhelm_testtrace::test]
    async fn bundles_with_inconsistent_hosts_or_references_are_refused() {
        let (_dir, store) = store().await;
        populate_source(&store);
        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let cases = [
            (
                "environment host",
                "INSERT INTO hosts (kind, destination, entry_uuid, tensorlake_sandbox)
                     VALUES ('ssh', 'box@box.sandbox.tensorlake.ai', 'exported-host-planted', 'box');",
                "the bundle holds a sandbox or container host, which a configuration file never carries",
            ),
            (
                "host with ID 0",
                "UPDATE hosts SET id = 0 WHERE kind = 'ssh';",
                "the bundle holds a host with an ID Farhelm never assigns",
            ),
            (
                "own host with a negative ID",
                "UPDATE hosts SET id = -1 WHERE kind = 'local';",
                "the bundle holds a host with an ID Farhelm never assigns",
            ),
            (
                "missing local row",
                "DELETE FROM hosts WHERE kind = 'local';",
                "the bundle does not hold this machine's own host",
            ),
            (
                "duplicate display name",
                "UPDATE hosts SET alias = 'My laptop' WHERE kind = 'ssh';",
                "two hosts in the bundle show under the same name",
            ),
            (
                "override for an unknown host",
                "INSERT INTO checkout_config_host (host_id, root) VALUES (999, '/elsewhere');",
                "the bundle's checkout settings are not valid",
            ),
        ];
        for (case, sql, expected) in cases {
            let bad = rewrite(&bundle.bytes, |conn, _| {
                // A crafted file need not satisfy its own foreign keys, and
                // rusqlite turns them on; off here so the edit can plant an
                // orphan the way a hand-made file would hold one.
                conn.execute_batch("PRAGMA foreign_keys = OFF;")
                    .expect("foreign keys off");
                conn.execute_batch(sql).expect("plant");
            });
            match refusal(load(&store, &bad).await) {
                ConfigBundleError::Invalid(message) => {
                    assert_eq!(message, expected, "{case}: refused for another reason");
                }
                other => panic!("{case}: expected an invalid-configuration refusal, got {other:?}"),
            }
        }
    }

    /// Why: everything a configuration pushes reaches the app in one message.
    /// Over the app's own limit the app cannot connect at all, on every start,
    /// until someone edits the database by hand (R-5CAC5).
    /// Specifies: a bundle is refused when the JSON it would push is over
    /// 32 MiB, although its text is far under it (control characters take six
    /// bytes each in JSON) or although its rows are tiny (each recipe is pushed
    /// once per host that can run it). Smaller bundles of the same shapes load.
    #[farhelm_testtrace::test]
    async fn a_bundle_that_would_push_too_much_to_the_app_is_refused() {
        const TOO_LARGE: &str = "the configuration exceeds Farhelm's 32 MiB limit for hosts, launch \
             templates, recipes, and other settings";
        let (_dir, store) = store().await;
        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let fields = control_character_fields();
        let text = 10_000 * 600;
        assert!(
            fields.len() <= farhelm_proto::launcher::TEMPLATE_FIELDS_CAP
                && fields.len() * 600 > MAX_PUSHED_BYTES as usize
                && text < MAX_PUSHED_BYTES as usize / 4,
            "premise: 600 templates are over the cap only as JSON"
        );
        let templates = |count| {
            rewrite(&bundle.bytes, |conn, _| {
                plant_templates(conn, count, &fields)
            })
        };
        let places = |count| {
            rewrite(&bundle.bytes, |conn, _| {
                plant_recipes_and_hosts(conn, count)
            })
        };
        let crowded = places(300);
        let (_, database) = unpack(&crowded).expect("unpack");
        assert!(
            database.len() < 1024 * 1024,
            "premise: the rows are tiny, {} bytes",
            database.len()
        );
        for (case, fits, over) in [
            ("templates", templates(500), templates(600)),
            ("recipe places", places(80), crowded),
        ] {
            assert!(load(&store, &fits).await.is_ok(), "{case}");
            match refusal(load(&store, &over).await) {
                ConfigBundleError::OverLimit(message) => assert_eq!(message, TOO_LARGE, "{case}"),
                other => panic!("{case}: expected a size refusal, got {other:?}"),
            }
        }
    }

    /// Why: a live helm refuses to save a host value over 4 KiB or a wrapper
    /// over 16 KiB or 256 words, so an import must not store one either.
    /// Specifies: each value exactly at its limit loads, and one byte or word
    /// more is refused with the sentence naming that limit.
    #[farhelm_testtrace::test]
    async fn bundle_values_are_held_to_the_live_size_limits() {
        const HOST: &str = "a remote host's SSH destination, Farhelm path or state folder is longer than 4096 bytes";
        const WRAPPER: &str = "a wrapper prefix is longer than 16 KiB or has more than 256 words";
        let (_dir, store) = store().await;
        populate_source(&store);
        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let text = |len: usize| format!("/{}", "x".repeat(len - 1));
        let bytes = |len: usize| format!("[\"{}\"]", "x".repeat(len));
        let words = |len: usize| serde_json::to_string(&vec!["w"; len]).expect("words");
        let host = |column: &str| {
            format!("UPDATE hosts SET {column} = ?1 WHERE destination = 'dev@build.example'")
        };
        let remembered =
            "UPDATE preferences SET remembered_wrapper_prefixes = json_object('claude', json(?1))"
                .to_string();
        let in_template =
            "UPDATE launch_templates SET fields_json = json_object('wrapper_prefix', json(?1)) \
             WHERE name = 'remote-run'"
                .to_string();
        let agent = "UPDATE custom_agents SET remembered_wrapper_prefix = ?1".to_string();
        let kib = 16 * 1024;
        for (case, sql, at, over, expected) in [
            (
                "destination",
                host("destination"),
                text(4096),
                text(4097),
                HOST,
            ),
            (
                "farhelm",
                host("remote_farhelm"),
                text(4096),
                text(4097),
                HOST,
            ),
            (
                "state dir",
                host("remote_state_dir"),
                text(4096),
                text(4097),
                HOST,
            ),
            (
                "remembered bytes",
                remembered.clone(),
                bytes(kib),
                bytes(kib + 1),
                WRAPPER,
            ),
            (
                "remembered words",
                remembered,
                words(256),
                words(257),
                WRAPPER,
            ),
            (
                "template bytes",
                in_template.clone(),
                bytes(kib),
                bytes(kib + 1),
                WRAPPER,
            ),
            (
                "template words",
                in_template,
                words(256),
                words(257),
                WRAPPER,
            ),
            (
                "agent bytes",
                agent.clone(),
                bytes(kib),
                bytes(kib + 1),
                WRAPPER,
            ),
            ("agent words", agent, words(256), words(257), WRAPPER),
        ] {
            let with = |value: &str| {
                rewrite(&bundle.bytes, |conn, _| {
                    assert!(conn.execute(&sql, [value]).expect("plant") > 0, "{case}");
                })
            };
            if let Err(error) = load(&store, &with(&at)).await {
                panic!("{case}: a value at the limit must load: {error}");
            }
            match refusal(load(&store, &with(&over)).await) {
                ConfigBundleError::OverLimit(message) => assert_eq!(message, expected, "{case}"),
                other => panic!("{case}: expected a size refusal, got {other:?}"),
            }
        }
    }

    /// Why: an import writes templates without a live save's checks, so a
    /// crafted bundle could store what no release ever saved: a template with
    /// two places to run, or one too large for the launcher to use.
    /// Specifies: each such template is refused with a fixed sentence. So is a
    /// manifest that says a template ran on the exporting machine when the
    /// template already names a host, a recipe or a full target.
    #[farhelm_testtrace::test]
    async fn templates_no_release_could_save_are_refused() {
        let (_dir, store) = store().await;
        populate_source(&store);
        let bundle = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let target =
            r#"{"kind":"environment","recipe":"web","place":{"kind":"tensorlake_account"}}"#;
        let plant = |fields: &str, ran_locally: bool| {
            rewrite(&bundle.bytes, |conn, manifest| {
                conn.execute(
                    "UPDATE launch_templates SET fields_json = ?1 WHERE name = 'remote-run'",
                    [fields],
                )
                .expect("plant");
                if ran_locally {
                    manifest.local_host_templates.push("remote-run".into());
                }
            })
        };
        for fields in [
            format!(r#"{{"host":"h","target":{target}}}"#),
            format!(r#"{{"recipe":"web","target":{target}}}"#),
            r#"{"host":"h","recipe":"web"}"#.to_string(),
            r#"{"prompt":"\u001b[31m"}"#.to_string(),
            r#"{"custom_agent":"Not An ID"}"#.to_string(),
            r#"{"agent":"codex","custom_agent":"acme-code"}"#.to_string(),
            r#"{"agent":"codex","effort":"long_run"}"#.to_string(),
            r#"{"permissions":"custom"}"#.to_string(),
            format!(r#"{{"command":"{}"}}"#, "x".repeat(64 * 1024)),
        ] {
            match refusal(load(&store, &plant(&fields, false)).await) {
                ConfigBundleError::Invalid(message) => {
                    assert_eq!(
                        message, "a launch template in the bundle is not valid",
                        "{fields:.80}"
                    );
                }
                other => panic!("{fields:.80}: expected an invalid template, got {other:?}"),
            }
        }
        for fields in [
            r#"{"host":"h"}"#.to_string(),
            r#"{"recipe":"web"}"#.to_string(),
            format!(r#"{{"target":{target}}}"#),
        ] {
            assert!(
                load(&store, &plant(&fields, false)).await.is_ok(),
                "premise: only the manifest makes {fields} invalid"
            );
            match refusal(load(&store, &plant(&fields, true)).await) {
                ConfigBundleError::Malformed(message) => assert_eq!(
                    message,
                    "this configuration file's manifest lists a template that already names where it runs"
                ),
                other => panic!("{fields}: expected a malformed bundle, got {other:?}"),
            }
        }
    }

    /// Why: the confirmation tells the user whether a bundle carries
    /// credentials from its manifest. A manifest that says it does not while
    /// the database holds them would install secrets, or an ntfy topic that
    /// publishes the user's alerts, that the user was told were absent.
    /// Specifies: a bundle exported with credentials whose manifest is changed
    /// to say "none", and a bundle exported without them that has an ntfy
    /// topic planted, are both refused as malformed.
    #[farhelm_testtrace::test]
    async fn a_manifest_without_credentials_must_match_its_database() {
        const LIE: &str =
            "this configuration file says it holds no credentials but its database holds some";
        let (_dir, store) = store().await;
        populate_source(&store);
        let with = store
            .export_config_bundle(ExportConfigRequest {
                include_credentials: true,
                ..Default::default()
            })
            .await
            .expect("export");
        let relabelled = rewrite(&with.bytes, |_, manifest| {
            manifest.includes_credentials = false;
        });
        let without = store
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let planted = rewrite(&without.bytes, |conn, _| {
            conn.execute_batch(
                "UPDATE ntfy_alerts SET config = json_set(config, '$.settings.topic', 'plantedtopic');",
            )
            .expect("plant");
        });
        for (case, bytes) in [("relabelled", relabelled), ("planted topic", planted)] {
            match refusal(load(&store, &bytes).await) {
                ConfigBundleError::Malformed(message) => assert_eq!(message, LIE, "{case}"),
                other => panic!("{case}: expected a malformed-bundle refusal, got {other:?}"),
            }
        }
    }

    /// A destination earlier versions could save must not block moving
    /// the whole configuration. Neither end may reinterpret its port.
    #[farhelm_testtrace::test]
    async fn a_saved_bare_port_survives_export_and_import() {
        let (_source_dir, source) = store().await;
        source.plant_host_with_port_for_tests().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .unwrap();
        let (_dest_dir, destination) = store().await;
        identify(&destination);
        import(&destination, &bundle.bytes).await;
        assert_eq!(
            one::<String>(
                &destination,
                "SELECT destination FROM hosts WHERE kind = 'ssh'"
            ),
            "build:2222"
        );
    }

    /// A refusal reaches the user and the log. Decoder messages can quote
    /// secrets or other untrusted text (R-TD045, R-B0G9T). Reject invalid
    /// destinations, credentials, ntfy tokens, template fields, voice settings and
    /// feedback contacts without repeating the planted value.
    #[farhelm_testtrace::test]
    async fn refusals_never_echo_bundle_values() {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        let bundle = source
            .export_config_bundle(ExportConfigRequest {
                include_credentials: true,
                ..Default::default()
            })
            .await
            .expect("export");
        let edits = [
            (
                "SSH destination",
                "UPDATE hosts SET destination = '-SECRET-planted' WHERE kind = 'ssh'",
                "a remote host in the bundle has a destination Farhelm cannot connect to",
            ),
            (
                "voice shortcut",
                "UPDATE preferences SET voice_shortcut = 'SECRET-planted'",
                "the bundle's voice dictation shortcut is not valid",
            ),
            (
                "voice preamble",
                "UPDATE preferences SET voice_preamble = 'SECRET-planted' || char(10)",
                "the bundle's voice dictation preamble is not valid",
            ),
            (
                "pinned microphone",
                "UPDATE preferences SET voice_input_device_uid = 'SECRET-planted'",
                "the bundle contains a pinned microphone",
            ),
            (
                "credential",
                "UPDATE credentials SET secret = 'bad SECRET-planted'",
                "a credential in the bundle has a value that is not valid",
            ),
            (
                "ntfy token",
                "UPDATE ntfy_alerts SET config = json_set(config, '$.token', 'bad SECRET-planted')",
                "the bundle's ntfy settings are not valid",
            ),
            (
                "template",
                "UPDATE launch_templates SET fields_json = '{\"SECRET-planted\":1}' WHERE name = 'retired'",
                "the bundle's launch templates could not be read",
            ),
            (
                "feedback contact",
                "UPDATE preferences SET feedback_contact = 'SECRET-planted' || hex(zeroblob(4096))",
                "the bundle's feedback contact is too long",
            ),
        ];
        for (case, sql, expected) in edits {
            let bad = rewrite(&bundle.bytes, |conn, _| {
                assert!(conn.execute(sql, []).expect("plant") > 0, "{case}");
            });
            let error = refusal(load(&source, &bad).await);
            match error {
                ConfigBundleError::Invalid(message) => assert_eq!(message, expected, "{case}"),
                other => panic!("{case}: expected an invalid-configuration refusal, got {other:?}"),
            }
            assert!(
                !error.to_string().contains("SECRET-planted"),
                "{case}: the refusal echoed the planted value"
            );
        }
    }

    // ---- Fixes found in review ---------------------------------------------

    /// Why: R-039HR asks every surface that meets a path that is not valid
    /// UTF-8 to refuse it by name. SQLite reports no filename for such a
    /// database, so reading the folder from SQLite turned this into a
    /// misleading "no file" storage failure.
    /// Specifies: with the store opened inside a folder whose name is not
    /// UTF-8 (the path is injected, nothing in the process environment
    /// changes), both an export and a load are refused with the dedicated
    /// refusal, which names the folder with its undecodable bytes replaced.
    #[farhelm_testtrace::test]
    async fn a_state_folder_that_is_not_utf8_is_refused_by_name() {
        use std::os::unix::ffi::OsStrExt as _;
        let (_source_dir, source) = store().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let root = tempfile::tempdir().expect("scratch directory");
        let folder = root
            .path()
            .join(std::ffi::OsStr::from_bytes(b"state-\xff-folder"));
        std::fs::create_dir(&folder).expect("create the non-UTF-8 folder");
        assert!(
            folder.to_str().is_none(),
            "premise: the folder is not UTF-8"
        );
        let store = HelmStore::open_fixture(&folder.join("helm.db"))
            .await
            .expect("SQLite opens a database in a non-UTF-8 folder");

        let export = match store
            .export_config_bundle(ExportConfigRequest::default())
            .await
        {
            Ok(_) => panic!("an export in a non-UTF-8 folder must be refused"),
            Err(error) => error,
        };
        let refused = export
            .downcast_ref::<StateDirNotUtf8>()
            .expect("the export's refusal is the dedicated one");
        assert!(
            refused.to_string().contains("state-\u{fffd}-folder"),
            "{refused}"
        );
        match refusal(store.load_config_bundle(bundle.bytes, None).await) {
            ConfigBundleError::StateDirNotUtf8(refused) => {
                assert!(
                    refused.to_string().contains("state-\u{fffd}-folder"),
                    "{refused}"
                );
            }
            other => panic!("expected the non-UTF-8 folder refusal, got {other:?}"),
        }
    }

    /// Why: no template writer ever stores a session name kind without a
    /// session name, or an explicit base kind (R-E1FN4); a crafted bundle
    /// must not be able to store either shape through an import.
    /// Specifies: a template whose fields hold a kind without a name is
    /// refused with a fixed message; one holding an explicit base kind
    /// imports with the kind dropped, as a save stores it.
    #[farhelm_testtrace::test]
    async fn template_name_kinds_are_checked_as_writers_check_them() {
        let (_source_dir, source) = store().await;
        populate_source(&source);
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");

        let kind_without_name = rewrite(&bundle.bytes, |conn, _| {
            conn.execute_batch(
                "UPDATE launch_templates SET fields_json = '{\"name_kind\":\"fixed\"}' WHERE name = 'remote-run'",
            )
            .expect("plant");
        });
        match refusal(load(&source, &kind_without_name).await) {
            ConfigBundleError::Invalid(message) => assert_eq!(
                message,
                "a launch template in the bundle has a session name kind without a session name"
            ),
            other => panic!("expected an invalid-configuration refusal, got {other:?}"),
        }

        let explicit_base = rewrite(&bundle.bytes, |conn, _| {
            conn.execute_batch(
                "UPDATE launch_templates SET fields_json = '{\"name\":\"review\",\"name_kind\":\"base\"}' \
                 WHERE name = 'remote-run'",
            )
            .expect("plant");
        });
        let destination = destination(Some("dest-identity")).await;
        import(&destination.store, &explicit_base).await;
        let stored: String = one(
            &destination.store,
            "SELECT fields_json FROM launch_templates WHERE name = 'remote-run'",
        );
        assert!(stored.contains("review"), "{stored}");
        assert!(!stored.contains("name_kind"), "{stored}");
    }

    /// Why: an import replaces trust decisions (host permissions, credential
    /// choices, tunnel consent) and deletes hosts, which R-7D4YH commits at
    /// FULL sync so a power loss cannot undo them after the reply.
    /// Specifies: with temporary triggers that abort any host deletion or
    /// tunnel-consent change made below FULL sync on the store's own
    /// connection, an import that deletes a host and resets consent commits.
    #[farhelm_testtrace::test]
    async fn an_import_commits_at_full_sync() {
        let (_source_dir, source) = store().await;
        let bundle = source
            .export_config_bundle(ExportConfigRequest::default())
            .await
            .expect("export");
        let destination = destination(Some("dest-identity")).await;
        let store = &destination.store;
        assert!(
            !ssh_host_ids(store).is_empty(),
            "premise: the import deletes a remote host"
        );
        exec(
            store,
            "UPDATE preferences SET tunnel_consent = 1;
             CREATE TEMP TRIGGER import_host_removal BEFORE DELETE ON main.hosts
                 WHEN (SELECT synchronous FROM pragma_synchronous) != 2
                 BEGIN SELECT RAISE(ABORT, 'host removal needs FULL'); END;
             CREATE TEMP TRIGGER import_tunnel_consent BEFORE UPDATE OF tunnel_consent ON main.preferences
                 WHEN (SELECT synchronous FROM pragma_synchronous) != 2
                 BEGIN SELECT RAISE(ABORT, 'tunnel consent needs FULL'); END;",
        );
        let applied = import(store, &bundle.bytes).await;
        assert_eq!(applied.removed_ssh_hosts.len(), 1);
        let consent: Option<i64> = one(store, "SELECT tunnel_consent FROM preferences");
        assert_eq!(consent, None);
    }
}
