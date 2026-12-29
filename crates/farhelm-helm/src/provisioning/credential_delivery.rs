//! Per-host credential convergence for every host whose credentials Farhelm
//! manages.
//!
//! Two kinds of host take part, and [`CredentialSource`] (decided per host
//! kind by [`crate::store::HostKind::credential_source`]) says which one a
//! row is. An environment host's selections come from its recipe and are
//! installed over the ordinary provisioning transport, together with Claude's
//! first-run seed, retirement of legacy vendor settings and gh's git helper.
//! An ordinary SSH host's selections are its own (`hosts.credentials_json`)
//! and reach it as Farhelm's two private state files over its already-open
//! supervisor connection ([`ControlMsg::SyncCredentialFile`]), which needs no
//! second SSH session; nothing outside the supervisor's state directory is
//! touched there. Both go through one pipeline ([`CredentialDelivery::apply`])
//! with the same per-host serialization, counted leases, durable stamps
//! (`hosts.tensorlake_credential_delivery`) and warnings; only the
//! [`DeliveryTransport`] a pass resolves differs.
//!
//! A connection registers before reading credentials and keeps its lease until
//! it ends. Replacement therefore includes a hook that has read an old value
//! but has not published Connected yet. Only nonsecret bindings are retained;
//! pending recipe edits wait for the next setup or connection. An ordinary SSH
//! host's own choices are different: a save makes them the connection's
//! snapshot before it releases the host write lock
//! ([`CredentialDelivery::record_saved_choices`]) and then delivers them at
//! once ([`CredentialDelivery::push_host`]), so a replacement selects such a
//! host by the choices it holds now; its push still re-reads them under the
//! host's lock before delivering ([`CredentialDelivery::push_one`]).
//!
//! The stamps are this helm's record of what it put in the supervisor's
//! state directory, and only hold while this helm is the one writing there.
//! So before a connection asks to take the supervisor over from another helm,
//! both slots are durably made unknown
//! ([`CredentialDelivery::prepare_take_over`], R-VFXDK).
//!
//! Over a supervisor connection the supervisor takes none of these files
//! from a connection once a helm connection it admitted later has sent one
//! (R-4FXJF), so a request the helm gave up on, left on an older
//! connection, can never undo a newer one. A pass answered Replaced leaves
//! delivery to a newer live lease without publishing a warning. If there
//! is none, it reports failure (R-0FYHC). Every request also carries this helm's
//! order for the host's slot ([`DeliveryOrders`]), and the supervisor tells
//! a helm whose orders are behind (a new owner's) where to resume.
//!
//! [`ControlMsg::SyncCredentialFile`]: farhelm_proto::ControlMsg::SyncCredentialFile

use super::backend::{COMMAND_TIMEOUT, ExpectedSettings, ProvisioningBackend};
use super::plan::{DirectorySpec, ProvisioningTarget};
use crate::client::{CredentialFileSync, SupervisorClient};
use crate::environment::recipes::{Recipe as StoredRecipe, ResolvedEndpoint, StoredEndpoint};
use crate::feed::FleetEvents;
use crate::store::{CredentialSource, HelmStore, HostId, HostRow};
use farhelm_common::recipe_credentials::{self, RecipeCredentials};
use farhelm_proto::credentials::DeliveryFailure;
use farhelm_proto::ui_channel::HostCredentialDelivery;
use farhelm_proto::{CredentialFileSlot, SecretText};
use futures_util::{StreamExt, stream};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{OwnedMutexGuard, watch};
use tokio::time::{Instant, timeout_at};
use tracing::warn;

/// Bound concurrent SSH work without restarting the save's shared deadline for
/// hosts waiting for a slot. Provisioning uses the same four-host work budget.
const PUSH_CONCURRENCY: usize = 4;
const STORAGE: &str = "could not read or record the host's credential delivery state";
const LAUNCH_STORAGE: &str = "could not save Farhelm's local record for the agent API credentials";
const GITHUB_STORAGE: &str = "could not read or save Farhelm's local record for the GitHub token";
const TIMED_OUT: &str = "credential delivery did not finish within the SSH timeout";
const LAUNCH_TIMEOUT: &str = "updating the agent API credentials timed out";
const GITHUB_TIMEOUT: &str = "updating the GitHub token timed out";

/// Each blocking write holds its own reference so cancellation cannot release the
/// host early. The pass keeps another so even a failed write leaves it locked.
type DeliveryGuard = Arc<OwnedMutexGuard<()>>;

/// A slot can exhaust its share while SQLite runs. Tokio polls even a future
/// whose timeout has expired, so check before starting another remote step.
async fn remote_step<T, E: From<&'static str>>(
    deadline: Instant,
    timeout: &'static str,
    step: impl Future<Output = Result<T, E>>,
) -> Result<T, E> {
    if Instant::now() >= deadline {
        return Err(timeout.into());
    }
    timeout_at(deadline, step)
        .await
        .unwrap_or_else(|_| Err(timeout.into()))
}

/// The reason a replacement's or host save's reply gives a host still being
/// delivered to when the reply was due (see [`CredentialDelivery::push_with_manager`] and
/// [`CredentialDelivery::push_host`]). It says where the late outcome shows,
/// as the other bounded routes' timeout replies do.
fn still_delivering() -> String {
    format!(
        "the host did not answer within {} seconds; delivery is still being carried out, and \
         the host's details will show a warning if it fails",
        crate::sessions::HOST_REPLY_BOUND.as_secs()
    )
}

/// Delivery's own per-source answers. The enum lives with the host kinds
/// that decide it ([`crate::store::CredentialSource`]); what each source
/// means for SQL guards and failure wording is delivery's business, so it
/// stays here, next to [`DeliveryTransport`].
impl CredentialSource {
    /// The condition every statement here adds to its `id` and `entry_uuid`
    /// guard, so a record or selection is read and written only while the row
    /// is still the kind of host this delivery was started for. A row that
    /// changed kind (it cannot today) or was replaced reads as gone.
    fn row_guard(self) -> &'static str {
        match self {
            Self::Recipe => "tensorlake_sandbox IS NOT NULL",
            Self::Host => crate::store::ORDINARY_SSH_ROW_SQL,
        }
    }

    /// Whose selection a catalog lookup failure names: an environment's
    /// recipe, or the ordinary host's own choices.
    fn owner(self) -> &'static str {
        match self {
            Self::Recipe => "the recipe's",
            Self::Host => "the host's",
        }
    }

    /// The source of `row`, or the fixed refusal for a host Farhelm manages no
    /// credentials for (the local host, which no caller delivers to).
    fn of(row: &HostRow) -> Result<Self, String> {
        row.kind
            .credential_source()
            .ok_or_else(|| "this host has no managed credentials".to_owned())
    }
}

/// How one delivery pass reaches its host. Resolved under the host lock at the
/// start of each pass, so a pass always uses the route or connection current
/// at that moment rather than one captured earlier.
enum DeliveryTransport {
    /// Commands over the same route supervisor dialing resolves
    /// ([`crate::access`]): environment hosts, which also need the steps that
    /// read or edit vendor-owned files.
    Provisioning(ProvisioningTarget),
    /// The client of the ordinary SSH host's live connection, carried by its
    /// lease. Only Farhelm's two state files are written, by the supervisor
    /// itself, into its own state directory.
    Supervisor {
        /// The carrying lease's key in [`Live::supervisors`]: what tells
        /// whether a newer lease has arrived since this pass resolved its
        /// route ([`Entry::has_newer_route`]).
        lease: u64,
        client: Arc<SupervisorClient>,
    },
}

/// Why one step of a delivery pass stopped, as the steps hand it up to
/// [`CredentialDelivery::apply`].
#[derive(Debug)]
enum StepError {
    /// No row matched the guarded update. Neither slot may send again.
    Gone,
    /// The row may still exist. Report the storage failure for this file
    /// and let the other slot try its own guarded update.
    Storage,
    /// The pass can report this message directly, including on a save.
    Failed(String),
    /// The supervisor answered [`CredentialFileSync::Replaced`]: a helm
    /// connection it admitted after the one this pass delivers on has sent it
    /// a credential file since, so it takes none from this one (R-4FXJF).
    /// `failed` is the slot's fixed failure wording. Whether the pass reports
    /// it depends on whether a newer lease is live (R-0FYHC), which only
    /// [`CredentialDelivery::apply`] can tell.
    Replaced { failed: String },
}

impl From<String> for StepError {
    fn from(reason: String) -> Self {
        Self::Failed(reason)
    }
}

impl From<&str> for StepError {
    fn from(reason: &str) -> Self {
        Self::Failed(reason.to_owned())
    }
}

impl DeliveryTransport {
    /// The provisioning target, for the steps that only environment hosts
    /// take: Claude's first-run seed, legacy settings retirement and gh's git
    /// helper. `None` over the supervisor connection, where Farhelm never
    /// touches `~/.claude*`, `~/.codex` or `~/.gitconfig` (they belong to the
    /// user of an ordinary host).
    fn provisioning(&self) -> Option<&ProvisioningTarget> {
        match self {
            Self::Provisioning(target) => Some(target),
            Self::Supervisor { .. } => None,
        }
    }
}

/// Keep the affected file identifiable even when an upload's diagnostics
/// have to be withheld because stdin contained the credential.
struct FileWording {
    /// Prefix of the provisioning transport's temporary file, beside the file.
    temporary: &'static str,
    prepare: &'static str,
    install: &'static str,
    leftover: &'static str,
    remove: &'static str,
    timeout: &'static str,
}

impl FileWording {
    fn of(slot: CredentialFileSlot) -> Self {
        match slot {
            CredentialFileSlot::AgentCredentials => Self {
                temporary: ".agent-credentials.farhelm-tmp-",
                prepare: "could not prepare the folder for launch credentials",
                install: "could not install the managed launch credentials",
                leftover: "the new agent API credentials are in place, but Farhelm could not confirm that old temporary copies are gone",
                remove: "could not remove the managed launch credentials",
                timeout: LAUNCH_TIMEOUT,
            },
            CredentialFileSlot::GithubToken => Self {
                temporary: ".github-token.farhelm-tmp-",
                prepare: "could not prepare the folder for the GitHub token",
                install: "could not install the GitHub token",
                leftover: "the new GitHub token is in place, but Farhelm could not confirm that old temporary copies are gone",
                remove: "could not remove the managed GitHub token",
                timeout: GITHUB_TIMEOUT,
            },
        }
    }
}

/// An active connection's choices, rather than a copy of the whole recipe.
///
/// `Deserialize` is for a recipe's `spec_json`, which this decodes directly,
/// keeping only the selection fields. An ordinary SSH host's
/// `hosts.credentials_json` is decoded by its own schema,
/// [`crate::credentials::StoredHostCredentials`], and converted (`From`), so
/// that column has one owner. A host that selects nothing is the all-`None`
/// default.
#[derive(Clone, Default, Deserialize, PartialEq, Eq)]
pub(crate) struct Bindings {
    claude: Option<StoredEndpoint>,
    codex: Option<StoredEndpoint>,
    github_token_credential: Option<String>,
}

#[cfg(test)]
#[path = "credential_delivery_tests.rs"]
mod tests;

impl From<crate::credentials::StoredHostCredentials> for Bindings {
    fn from(stored: crate::credentials::StoredHostCredentials) -> Self {
        let crate::credentials::StoredHostCredentials {
            claude,
            codex,
            github_token_credential,
        } = stored;
        Self {
            claude,
            codex,
            github_token_credential,
        }
    }
}

impl Bindings {
    /// Setup's confirmed recipe stays frozen, while its named values stay live.
    pub(super) fn from_recipe(recipe: &StoredRecipe) -> Self {
        Self {
            claude: recipe.claude.clone(),
            codex: recipe.codex.clone(),
            github_token_credential: recipe.github_token_credential.clone(),
        }
    }

    /// A replacement must not activate another recipe's pending selection edit.
    fn uses(&self, name: &str) -> bool {
        self.uses_github(name) || self.uses_claude(name) || self.uses_codex_endpoint(name)
    }

    /// A Codex endpoint cleanup warning belongs to its endpoint token.
    fn uses_codex_endpoint(&self, name: &str) -> bool {
        self.codex
            .as_ref()
            .and_then(|endpoint| endpoint.token_credential.as_deref())
            == Some(name)
    }

    /// A GitHub replacement must reach the token and helper step, which runs last.
    fn uses_github(&self, name: &str) -> bool {
        self.github_token_credential.as_deref() == Some(name)
    }

    /// Pending Claude cleanup affects a push only if Claude needs that value.
    fn uses_claude(&self, name: &str) -> bool {
        self.claude
            .as_ref()
            .and_then(|endpoint| endpoint.token_credential.as_deref())
            == Some(name)
    }
}

/// Explicit modes distinguish completed cleanup from older no-work records.
/// A stamp identifies the credential revision without retaining its value.
///
/// Serialized with serde's default external tagging (`"Absent"`,
/// `{"Endpoint":{...}}`), which the schema 107 migration matches in SQL. That
/// migration rewrote every stamp of the removed `Subscription` variant, so a
/// record holding one would no longer decode. `Absent` appears only in legacy
/// stamps (an older Farhelm's, or one schema 107 rewrote); current delivery
/// never writes it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum EndpointStamp {
    Absent,
    Cleared,
    Endpoint {
        base_url: String,
        credential: Option<(String, u64, String)>,
    },
}

/// What the GitHub token slot last delivered. On an environment host a token
/// stamp also attests that gh's git helper was configured, or that the host had
/// no gh to configure (R-3241S). A failed setup leaves the stamp unknown, so
/// the next delivery sends or removes the file again, while until then the
/// already-installed token remains available to new children. On an ordinary
/// SSH host a token stamp means only that the token file was installed: its
/// Git configuration is the user's, and no helper step runs there.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum GithubStamp {
    Absent,
    Token {
        name: String,
        revision: u64,
        incarnation: String,
    },
}

/// Only successful slots are durable. Outer None is unknown, so a partial
/// failure retries unfinished work without forgetting another slot's success.
/// A changed slot is made unknown before its request goes out
/// ([`CredentialDelivery::forget_before_send`]), so the record never calls a
/// file delivered after an abandoned attempt to replace it. For the shared
/// launch credentials file, one unknown stamp of the two is enough for that.
///
/// Decoding ignores unknown fields, so a record that still carries the
/// `codex_auth` stamp of a removed Codex login reads fine; schema 107 drops
/// that field anyway.
#[derive(Clone, Default, Deserialize, Serialize)]
struct Record {
    home: Option<PathBuf>,
    /// Last legacy settings stamp. A cleared stamp settles migration for
    /// this host, including hosts with no Farhelm-authored settings to clean.
    claude: Option<EndpointStamp>,
    /// The installed launch environment's own stamp. A failed upload can
    /// retry without reopening settled legacy settings.
    claude_environment: Option<EndpointStamp>,
    /// Successful first-run setup belongs to the host, independently of its
    /// changing credential choices. Reconnects must leave later user edits alone.
    #[serde(default)]
    claude_onboarding_seeded: bool,
    /// Legacy settings ownership remains separate from successful endpoint file delivery.
    codex: Option<EndpointStamp>,
    /// Known also means that a connection has settled the combined file, or
    /// was about to send it, which Setup reads to leave the file alone
    /// (R-WPGZ2). On its own it does not say what the file holds now: while
    /// `claude_environment` is unknown, neither stamp does.
    codex_environment: Option<EndpointStamp>,
    github: Option<GithubStamp>,
}

/// The local host's use of the same column. Farhelm delivers nothing there
/// (R-Q6YPE), so its record only remembers that another helm's files may
/// still have to go. An unset mark is stored as NULL.
///
/// [`crate::store::FORGET_STATE_FILE_STAMPS_SQL`] removes named keys and none
/// of them is this one, so adopting a new identity keeps the mark.
#[derive(Default, Deserialize, Serialize)]
struct LocalRecord {
    #[serde(default)]
    take_over_cleanup_due: bool,
}

impl Record {
    /// Make what `slot`'s file holds unknown, returning whether the record
    /// changed. Both agents share the launch credentials file, and one unknown
    /// stamp already makes a connection send it again, so only Claude's is
    /// cleared: Setup still needs Codex's to leave an installed combined file
    /// alone (R-WPGZ2). The legacy settings stamps, the home and
    /// the seed flag describe the login's home, not the file, and stay.
    fn forget_slot(&mut self, slot: CredentialFileSlot) -> bool {
        match slot {
            CredentialFileSlot::AgentCredentials => self.claude_environment.take().is_some(),
            CredentialFileSlot::GithubToken => self.github.take().is_some(),
        }
    }
}

/// Each file can fail independently (R-0FYHC). Host details keep both
/// failures and the warnings that preceded them (R-RACCN).
#[derive(Debug, Default)]
struct DeliveryReport {
    /// At least one file was synchronized (including a removal) in this pass.
    /// A save needs this and a clean result across both files to say "sent".
    synced: bool,
    /// The host can still receive credentials when Claude's first-run settings could not be seeded.
    claude_onboarding: Option<String>,
    /// A launch lookup failed, so the pass left the combined file, both launch stamps and both legacy settings
    /// files as they were.
    lookup_aborted: bool,
    /// Claude's reason: its failed launch lookup when `lookup_aborted`, otherwise its pending legacy cleanup.
    claude: Option<String>,
    /// Codex's reason, read the same way as `claude`.
    codex: Option<String>,
    /// A failure sending or recording the combined file affects both agents.
    /// Lookup and cleanup reasons stay with the agent above.
    launch: Option<String>,
    /// A failure resolving, sending or recording the token, including gh setup.
    github: Option<String>,
}

/// The pass ended before both slots could run (R-0FYHC). Even a GitHub
/// save reports a refusal that prevented it from running (R-T15QW).
/// Host details retain earlier warnings as well (R-RACCN).
#[derive(Debug)]
struct DeliveryError {
    reason: String,
    warnings: Box<DeliveryReport>,
}

impl From<String> for DeliveryError {
    fn from(reason: String) -> Self {
        Self {
            reason,
            warnings: Box::default(),
        }
    }
}

impl DeliveryError {
    /// Host details show all known warnings and the failure that stopped the pass.
    fn message(&self) -> String {
        self.with_warning(self.warnings.message())
    }

    /// Join the hard failure with the earlier warnings relevant to the reader.
    fn with_warning(&self, earlier: Option<String>) -> String {
        match earlier {
            Some(earlier) => format!("{earlier}. {}", self.reason),
            None => self.reason.clone(),
        }
    }
}

impl DeliveryReport {
    /// Host details and setup errors can report all affected slots from one pass.
    fn message(&self) -> Option<String> {
        match (&self.claude_onboarding, self.push_failure(true, true, true)) {
            (Some(onboarding), Some(credentials)) => Some(format!("{onboarding}. {credentials}")),
            (Some(onboarding), None) => Some(onboarding.clone()),
            (None, credentials) => credentials,
        }
    }

    /// A failed lookup withholds both agents' entries. Legacy cleanup only
    /// withholds its own, and neither prevents delivery to GitHub (R-T15QW).
    fn push_failure(&self, claude: bool, codex: bool, github: bool) -> Option<String> {
        let shared_blocked = self.lookup_aborted && (claude || codex);
        let mut reasons = [
            self.claude.as_deref().filter(|_| claude || shared_blocked),
            self.codex.as_deref().filter(|_| codex || shared_blocked),
            self.launch.as_deref().filter(|_| claude || codex),
            self.github.as_deref().filter(|_| github),
        ]
        .into_iter()
        .flatten();
        let mut message = reasons.next()?.to_owned();
        for reason in reasons {
            message.push_str(". ");
            message.push_str(reason);
        }
        Some(message)
    }
}

/// A tokenless Codex endpoint still needs its descriptor. Only a snapshot with neither agent has no file.
fn encode_agent_environment(credentials: &RecipeCredentials) -> Result<Option<Vec<u8>>, String> {
    if credentials.env.is_empty() && credentials.codex_endpoint.is_none() {
        return Ok(None);
    }
    let bytes = serde_json::to_vec(credentials)
        .map_err(|_| "could not encode the managed launch credentials")?;
    if bytes.len() > recipe_credentials::MAX_FILE_BYTES {
        return Err("the managed launch credentials are too large".into());
    }
    Ok(Some(bytes))
}

/// Setup can install the old file shape before the supervisor answers. A
/// connection's own pass and any later push on it have a compatible hello.
#[derive(Clone, Copy)]
enum DeliveryPhase {
    Setup,
    Connected,
}

/// The settings path and ownership stamp have to agree before cleanup touches a user file.
#[derive(Clone, Copy)]
enum LegacySettings {
    Claude,
    Codex,
}

/// Keep a failed legacy cleanup attributable to the binding that needs it.
fn cleanup_pending(agent: &str, reason: &str) -> String {
    format!("{agent} recipe credential cleanup is pending ({reason})")
}

impl LegacySettings {
    fn stamp(self, record: &mut Record) -> &mut Option<EndpointStamp> {
        match self {
            Self::Claude => &mut record.claude,
            Self::Codex => &mut record.codex,
        }
    }
}

/// Secret-bearing values exist only while a serialized operation uses them.
struct Slot {
    endpoint: Option<ResolvedEndpoint>,
    stamp: EndpointStamp,
}

/// As with endpoints, raw token bytes exist only inside one guarded delivery.
struct GithubSlot {
    token: Option<String>,
    stamp: GithubStamp,
}

/// Runtime selections and warnings belong to one registered host identity.
/// Secret bytes and delivery successes live elsewhere, so reconnecting cannot
/// accidentally reuse a cached value or mistake a warning for durable state.
#[derive(Default)]
struct Live {
    /// The selection snapshot a replacement selects hosts by (R-VWMFB), with
    /// the row it was read for. `None` until the current lifetime's first
    /// pass has read its selections.
    binding: Option<(HostRow, Bindings)>,
    /// How many host credential saves have set `binding`
    /// ([`CredentialDelivery::record_saved_choices`]). A pass notes it before
    /// reading the store and caches what it read only if it is unchanged
    /// afterwards ([`CredentialDelivery::read_and_cache`]): otherwise a save
    /// committed while the read was in flight has already cached choices at
    /// least as new, and the read may predate its commit.
    saves: u64,
    warning: Option<String>,
    /// A timed-out older operation cannot replace a newer attempt's warning.
    attempt: u64,
    /// An ordinary SSH host's live supervisor connections, keyed by the
    /// sequence number of the lease that carries each: the row as it was
    /// dialed and the connection's client. The newest entry
    /// ([`Self::supervisor`]) is the host's only delivery route.
    ///
    /// Kept per lease rather than as one slot because old and new leases
    /// overlap during a reconnect, and either can end first. With one slot,
    /// a newer connection that ended while an older one was still live left
    /// its dead client as the route until the older lease ended too. Each
    /// lease removes its own entry in the same critical section that ends it,
    /// and forgetting the host removes them all, so no delivery can pick up a
    /// client whose connection is over. Always empty for an environment host,
    /// whose route is resolved per pass instead.
    supervisors: BTreeMap<u64, (HostRow, Arc<SupervisorClient>)>,
    /// The sequence number the next lease takes. Per entry, so it only has to
    /// order the leases of one host identity.
    next_lease: u64,
}

impl Live {
    /// The delivery route of an ordinary SSH host: the client of its newest
    /// live lease that carries one, or `None` when no connection is live.
    fn supervisor(&self) -> Option<&(HostRow, Arc<SupervisorClient>)> {
        self.supervisors.last_key_value().map(|(_, route)| route)
    }

    /// Whether the cached selection snapshot uses credential `name`: what
    /// decides whether a replacement of `name` looks at this host (R-VWMFB).
    fn binding_uses(&self, name: &str) -> bool {
        self.binding
            .as_ref()
            .is_some_and(|(_, binding)| binding.uses(name))
    }
}

/// One serialization boundary shared by every connection incarnation. Counted
/// leases allow an older incarnation to retire without cancelling its successor.
struct Entry {
    entry_uuid: String,
    serial: Arc<tokio::sync::Mutex<()>>,
    active: watch::Sender<LeaseState>,
    live: Mutex<Live>,
}

/// A connected lifetime runs from its first lease to its last. The generation
/// distinguishes lifetimes even if the receiver misses the zero count.
#[derive(Clone, Copy, Default)]
struct LeaseState {
    count: usize,
    generation: u64,
}

impl LeaseState {
    /// Overlapping leases share one lifetime. A new lifetime cannot
    /// authorize work that belonged to the previous one.
    fn is_current(self, generation: u64) -> bool {
        self.count != 0 && self.generation == generation
    }
}

impl Entry {
    /// Identity changes allocate another entry; an old lease cannot end it.
    fn new(row: &HostRow) -> Self {
        Self {
            entry_uuid: row.entry_uuid.clone(),
            serial: Arc::default(),
            active: watch::channel(LeaseState::default()).0,
            live: Mutex::default(),
        }
    }

    /// Whether a lease newer than `lease` is live and carries a supervisor
    /// client: the route a later pass takes, and one whose own pass will
    /// deliver the host's slots whose stamps are unknown.
    fn has_newer_route(&self, lease: u64) -> bool {
        self.live
            .lock()
            .unwrap()
            .supervisors
            .last_key_value()
            .is_some_and(|(&newest, _)| newest > lease)
    }

    /// Warning ordering is local to attempts, independent of durable records.
    fn begin(&self) -> u64 {
        let mut live = self.live.lock().unwrap();
        Self::next_attempt(&mut live)
    }

    /// Check a queued candidate again before superseding any warning. A new
    /// connection may have cleared its selections while this host waited for a
    /// push slot; only that connection can report its still-unknown delivery.
    ///
    /// The attempt is taken here, before the pass waits for the host's lock,
    /// so attempts keep the lock's first-come order (as every other pass
    /// takes them). Taking one stops every older pass from publishing its
    /// warning ([`Self::warning`]), which is why only a host whose snapshot
    /// uses `name` takes one: a replacement unrelated to the host must not
    /// silence a connect or save pass still running there (R-MWEF5).
    fn begin_push(&self, name: &str, generation: u64) -> Option<u64> {
        let mut live = self.live.lock().unwrap();
        if !self.active.borrow().is_current(generation) || !live.binding_uses(name) {
            return None;
        }
        Some(Self::next_attempt(&mut live))
    }

    /// Allocate under the same mutex as the selection check. Clearing a
    /// binding for a new connection must happen before its newer attempt starts.
    fn next_attempt(live: &mut Live) -> u64 {
        live.attempt = live
            .attempt
            .checked_add(1)
            .expect("delivery attempt exhausted");
        live.attempt
    }

    /// Publish only the newest attempt's result and invalidate the host feed
    /// when its visible warning actually changes.
    fn warning(&self, attempt: u64, reason: Option<String>, events: &FleetEvents) {
        let mut live = self.live.lock().unwrap();
        if live.attempt == attempt && live.warning != reason {
            live.warning = reason;
            events.bump();
        }
    }
}

/// The floor under a host slot's delivery orders besides the issued ones:
/// the wall clock, in microseconds since the Unix epoch. A function so that
/// tests can stand in a clock that is behind or stuck; production always
/// uses [`wall_clock_micros`].
type OrderClock = Arc<dyn Fn() -> u64 + Send + Sync>;

/// The wall clock in microseconds since the Unix epoch, 0 before it and
/// `u64::MAX` past what a u64 holds (neither happens on a sane clock; both
/// only make the counter in [`DeliveryOrders`] carry the order).
fn wall_clock_micros() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_micros()).unwrap_or(u64::MAX)
        })
}

/// The order this helm gives each credential file delivery it sends over a
/// supervisor connection (`SyncCredentialFile::order`), per host and slot.
///
/// The supervisor takes none of these files from a connection once a helm
/// connection admitted after it has sent one, and applies the rest only when
/// their order is above the last one tried on that slot (R-4FXJF). The first
/// rule is what keeps a request this helm gave up on, left on an older
/// connection, from undoing a newer one after a reconnect, a restart of this
/// helm, a removed and re-added host or a take-over. The orders order this
/// helm's requests on one connection, so they must grow in the order it sends
/// them: every delivery takes its order and is sent under the host's delivery
/// lock ([`Entry::serial`], R-MPQRS). A local host's two take-over removals
/// ([`CredentialDelivery::clean_up_local_host`]) are for different slots, so
/// they can share one hold of it.
///
/// Each order is the greater of the last one issued plus one and the clock
/// ([`OrderClock`]), and the issued orders live in memory only. The supervisor
/// keeps its slots' tried orders across connections, so whoever delivers on a
/// new connection can start below them: a new owner after a take-over, or this
/// helm after a restart whose clock stepped back. The supervisor then answers
/// Behind with its order, which [`Self::raise`] records so the resend goes out
/// above it ([`CredentialDelivery::sync_over_connection`]); seeding from the
/// clock makes that resend rare.
///
/// Orders never wrap. When the next order would pass `u64::MAX`, or a Behind
/// names `u64::MAX`, there is no order left above the supervisor's: the
/// delivery fails the way a refused one does and nothing is raised. A
/// supervisor can still use up its own host's orders for a slot: a Behind
/// naming `u64::MAX - 1` is accepted, the supervisor tries the resend at
/// `u64::MAX`, and every later delivery to that host's slot fails, reported,
/// until both sides reset: the supervisor keeps that slot's tried order at
/// `u64::MAX` until it restarts, and this helm's orders reset only when it
/// restarts or [`Self::forget`] drops the host's orders (R-0FYHC). Resetting
/// this helm alone is not enough: the supervisor still answers Behind with
/// `u64::MAX`.
/// Orders are per host, so no other host's deliveries are affected
/// (R-KT45S).
///
/// A host's entry goes when the host is removed or adopts another identity
/// ([`Self::forget`], R-GNCXH). That is safe because a pass begun under the
/// replaced [`Entry`] can only be sending on a connection that ended or that a
/// newer one replaces before anything is delivered again: the next delivery
/// goes out on a connection admitted later, whose first request fences the
/// old one out, and a stale request that lands before it is overwritten by
/// it (resent above the slot's order if answered Behind).
struct DeliveryOrders {
    clock: OrderClock,
    issued: Mutex<HashMap<HostId, SlotOrders>>,
}

/// The last order issued for each of one host's two slots; 0 before any.
#[derive(Default)]
struct SlotOrders {
    agent_credentials: u64,
    github_token: u64,
}

impl SlotOrders {
    fn slot(&mut self, slot: CredentialFileSlot) -> &mut u64 {
        match slot {
            CredentialFileSlot::AgentCredentials => &mut self.agent_credentials,
            CredentialFileSlot::GithubToken => &mut self.github_token,
        }
    }
}

impl DeliveryOrders {
    fn new(clock: OrderClock) -> Self {
        Self {
            clock,
            issued: Mutex::default(),
        }
    }

    /// The order for the next delivery to `host`'s `slot`: above every order
    /// issued there before, and at least the clock. Never 0, which the
    /// supervisor refuses. `None`, with nothing issued, when the last order
    /// was `u64::MAX`.
    fn next(&self, host: HostId, slot: CredentialFileSlot) -> Option<u64> {
        // Read before the lock: the clock is not this map's to wait on.
        let now = (self.clock)();
        let mut issued = self.issued.lock().unwrap();
        let last = issued.entry(host).or_default().slot(slot);
        *last = last.checked_add(1)?.max(now);
        Some(*last)
    }

    /// Record that the supervisor's last tried order on `host`'s `slot` is
    /// `tried` (a Behind answer's), so the next order issued there is above
    /// it. `false`, with nothing recorded, when `tried` is `u64::MAX`: no
    /// order is above it.
    fn raise(&self, host: HostId, slot: CredentialFileSlot, tried: u64) -> bool {
        if tried == u64::MAX {
            return false;
        }
        let mut issued = self.issued.lock().unwrap();
        let last = issued.entry(host).or_default().slot(slot);
        *last = (*last).max(tried);
        true
    }

    /// Drop `host`'s orders, so its next delivery starts from the clock again.
    fn forget(&self, host: HostId) {
        self.issued.lock().unwrap().remove(&host);
    }
}

/// Owned by the actor through acquisition, Connected publication and serving.
/// Dropping it synchronously cancels pushes before their next backend poll
/// when it is the last one. Dropping it also withdraws the supervisor client
/// it carried, if any, so an ordinary SSH host's deliveries fall back to the
/// newest connection still live, or have no route until the next one.
pub(crate) struct ConnectionLease {
    entry: Arc<Entry>,
    /// This lease's key in [`Live::supervisors`].
    sequence: u64,
}

impl Drop for ConnectionLease {
    fn drop(&mut self) {
        // Live before the lease state, the order `register` takes them in, so
        // a pass reading the route under the live lock sees this lease's
        // client and count go together. A poisoned lock is taken anyway:
        // panicking again inside Drop would abort the process.
        let mut live = self
            .entry
            .live
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        live.supervisors.remove(&self.sequence);
        self.entry.active.send_modify(|state| {
            state.count = state.count.saturating_sub(1);
        });
    }
}

/// Shared by setup, the environment providers' connect hooks and the
/// connection manager's hook for ordinary SSH hosts, with no manager
/// dependency. A helm has exactly one: the manager, the providers and the
/// routes all hold the instance [`super::ProductionProvisioning`] built, since
/// a lease registered in one instance is invisible to a push through another.
/// Detached settings-only test services deliberately have no remote backend.
pub(crate) struct CredentialDelivery {
    store: HelmStore,
    places: Arc<crate::environment::podman_probe::PodmanPlaces>,
    backend: Option<Arc<dyn ProvisioningBackend>>,
    entries: Mutex<HashMap<HostId, Arc<Entry>>>,
    budget: Duration,
    /// The order of each delivery sent over a supervisor connection.
    orders: DeliveryOrders,
}

impl CredentialDelivery {
    /// Bind delivery to the same already-selected backend as host setup. The
    /// manager must receive this object before its first actor can connect.
    #[cfg(any(test, feature = "test-seams"))]
    pub(super) fn new(store: HelmStore, backend: Arc<dyn ProvisioningBackend>) -> Arc<Self> {
        Self::with_places(
            store,
            backend,
            crate::environment::podman_probe::PodmanPlaces::new(Path::new("")),
        )
    }

    /// Production supplies the single cache before actors or setup can use
    /// it; delivery must resolve the same executable observation as dialing.
    pub(super) fn with_places(
        store: HelmStore,
        backend: Arc<dyn ProvisioningBackend>,
        places: Arc<crate::environment::podman_probe::PodmanPlaces>,
    ) -> Arc<Self> {
        Arc::new(Self {
            store,
            places,
            backend: Some(backend),
            entries: Mutex::default(),
            budget: COMMAND_TIMEOUT,
            orders: DeliveryOrders::new(Arc::new(wall_clock_micros)),
        })
    }

    /// No environment selection or production fallback belongs in a test seam.
    #[cfg(test)]
    pub(crate) fn detached(store: HelmStore) -> Arc<Self> {
        Arc::new(Self {
            store,
            places: crate::environment::podman_probe::PodmanPlaces::new(Path::new("")),
            backend: None,
            entries: Mutex::default(),
            budget: COMMAND_TIMEOUT,
            orders: DeliveryOrders::new(Arc::new(wall_clock_micros)),
        })
    }

    /// Settings, actor transport and installation share this exact cache.
    pub(crate) fn places(&self) -> Arc<crate::environment::podman_probe::PodmanPlaces> {
        Arc::clone(&self.places)
    }

    /// Provider readiness uses the transport selected for this same delivery
    /// service. Detached settings-only fixtures deliberately have none.
    pub(crate) fn backend(&self) -> Option<Arc<dyn ProvisioningBackend>> {
        self.backend.clone()
    }

    /// Numeric IDs alone cannot authorize work after a host entry is replaced.
    /// A new identity gets a separate lease/lock entry; guarded writes still
    /// check the persisted identity before accepting any success record.
    fn entry(&self, row: &HostRow) -> Arc<Entry> {
        let mut entries = self.entries.lock().unwrap();
        let entry = entries
            .entry(row.id)
            .or_insert_with(|| Arc::new(Entry::new(row)));
        if entry.entry_uuid != row.entry_uuid {
            *entry = Arc::new(Entry::new(row));
        }
        Arc::clone(entry)
    }

    /// Registration precedes every await in the connect hook. Clearing a prior
    /// connection's binding here prevents it authorizing a new connection's push.
    pub(crate) fn enter(&self, row: &HostRow) -> ConnectionLease {
        self.register(row, None)
    }

    /// [`Self::enter`], also recording an ordinary SSH host's connection as
    /// its delivery route when `supervisor` is given. The client is added in
    /// the same critical section as the count, so a push that sees this lease
    /// also sees its client; being the newest lease, it is the route until it
    /// ends or a newer connection registers.
    fn register(
        &self,
        row: &HostRow,
        supervisor: Option<Arc<SupervisorClient>>,
    ) -> ConnectionLease {
        let entry = self.entry(row);
        let sequence = {
            let mut live = entry.live.lock().unwrap();
            entry.active.send_modify(|state| {
                if state.count == 0 {
                    live.binding = None;
                    state.generation = state
                        .generation
                        .checked_add(1)
                        .expect("lease generation exhausted");
                }
                state.count += 1;
            });
            let sequence = live.next_lease;
            live.next_lease = sequence.checked_add(1).expect("lease sequence exhausted");
            if let Some(client) = supervisor {
                live.supervisors.insert(sequence, (row.clone(), client));
            }
            sequence
        };
        ConnectionLease { entry, sequence }
    }

    /// The connected hook for an ordinary SSH host: register the connection,
    /// with its client as the host's delivery route, then converge the host's
    /// files over it. Returns the lease for the actor to hold through serving,
    /// or `None` for a host this hook does not serve (the local host has no
    /// managed credentials; environment hosts are served by their provider's
    /// own hook, which uses [`Self::enter`] and [`Self::connect`]).
    ///
    /// Every connected ordinary SSH host holds a lease, even one with nothing
    /// to deliver, so a later save or catalog replacement reaches it at once.
    /// Registration comes first, which closes the race with a concurrent
    /// save: a save committed before the pass reads the choices is seen by
    /// it, and one committed after finds this lease and pushes
    /// ([`Self::push_host`]).
    ///
    /// The pass runs on every connect, including for a host that selects
    /// nothing and has no delivery record. A NULL record means only that this
    /// helm has never reconciled the host, not that its supervisor holds no
    /// files: the state directory may still hold `agent-credentials` and
    /// `github-token` from an earlier entry for the same machine (removing a
    /// host leaves its supervisor untouched, R-NJ35R, so a re-added host
    /// starts with a fresh row) or from another helm. The first pass with
    /// nothing selected removes both and stamps them, so later connects of
    /// an unconfigured host compare stamps and send nothing.
    pub(crate) async fn connect_supervisor(
        &self,
        row: &HostRow,
        client: Arc<SupervisorClient>,
        events: &FleetEvents,
    ) -> Option<ConnectionLease> {
        match row.kind.credential_source()? {
            CredentialSource::Host => {}
            CredentialSource::Recipe => return None,
        }
        let lease = self.register(row, Some(client));
        self.connect(row, events).await;
        Some(lease)
    }

    /// Record durably that `row`'s credential files need cleaning up. Must
    /// succeed before the supervisor connection for a take-over opens
    /// (R-VFXDK). A failure leaves the approval in place for Retry.
    ///
    /// The supervisor commits the new owner before it answers. Anything
    /// recorded only after the hello could therefore be lost to a quit,
    /// a crash or a lost reply, and this helm would then
    /// trust stamps the other helm had made untrue. Recording it for a
    /// take-over that never happens costs one repeated delivery, or two
    /// needless removals on the local host.
    ///
    /// Waits for the host's delivery lock, so a pass that is already running
    /// cannot write its older stamps back afterwards. It has no deadline of
    /// its own: the connection attempt's budget covers it (R-D77PC).
    pub(crate) async fn prepare_take_over(&self, row: &HostRow) -> Result<(), String> {
        let guard = Arc::clone(&self.entry(row).serial).lock_owned().await;
        // Exhaustive on purpose: whether a host's files are resent or removed
        // follows from whether Farhelm manages its credentials, and a new
        // answer there needs its own decision here.
        match row.kind.credential_source() {
            Some(CredentialSource::Host | CredentialSource::Recipe) => {
                self.forget_delivered_files(row, guard).await
            }
            None => self.write_local_cleanup_due(row, true, guard).await,
        }
        // An earlier attempt may have reached the supervisor and lost its
        // reply. Only this attempt is known to have stopped before the dial.
        .map_err(|_| {
            "Farhelm couldn't record locally that credentials need cleanup, so this take-over \
             attempt stopped before contacting this host's supervisor. Retry or the next connection \
             attempt will continue the take-over without asking you again unless Farhelm restarts \
             or this host's connection settings change."
                .to_owned()
        })
    }

    /// Remove both credential files from the local host if a take-over left
    /// that due ([`Self::prepare_take_over`]), and clear the mark once the
    /// supervisor confirmed both (R-VFXDK). Without a mark nothing is sent,
    /// and for a host with managed credentials this does nothing: its next
    /// ordinary pass writes or removes the files.
    ///
    /// Runs on each connection before the host shows connected, so the whole
    /// step shares one command timeout. It is best effort: a failure goes
    /// only to the log, leaves the mark for the next connection, and never
    /// fails this one. The host has no credential choices a warning could
    /// describe (R-QXX9C).
    pub(crate) async fn clean_up_local_host(&self, row: &HostRow, client: &SupervisorClient) {
        match row.kind.credential_source() {
            Some(CredentialSource::Host | CredentialSource::Recipe) => return,
            None => {}
        }
        let deadline = Instant::now() + self.budget;
        let entry = self.entry(row);
        let prepared = timeout_at(deadline, async {
            let guard = Arc::clone(&entry.serial).lock_owned().await;
            let due = self.local_cleanup_due(row).await?;
            Ok::<_, String>((guard, due))
        })
        .await;
        let guard = match prepared {
            Ok(Ok((_, false))) => return,
            Ok(Ok((guard, true))) => guard,
            failed => {
                warn!(
                    host = row.id,
                    timed_out = failed.is_err(),
                    "could not check whether credential files from before a take-over are still due for removal"
                );
                return;
            }
        };
        // Side by side rather than one after the other: the files are
        // independent, and a supervisor that never answers the first removal
        // must not use up the time the second needed to be tried at all.
        let remove = |slot| async move {
            let failed = FileWording::of(slot).remove;
            let sent = self.sync_over_connection(row.id, client, slot, None, failed);
            (slot, timeout_at(deadline, sent).await)
        };
        let (agent, github) = tokio::join!(
            remove(CredentialFileSlot::AgentCredentials),
            remove(CredentialFileSlot::GithubToken),
        );
        let mut complete = true;
        for (slot, removed) in [agent, github] {
            if !matches!(removed, Ok(Ok(()))) {
                complete = false;
                warn!(
                    host = row.id,
                    ?slot,
                    timed_out = removed.is_err(),
                    "could not remove a credential file another helm may have \
                     delivered before this helm took the host over"
                );
            }
        }
        if !complete {
            return;
        }
        let cleared = timeout_at(deadline, self.write_local_cleanup_due(row, false, guard)).await;
        if !matches!(cleared, Ok(Ok(()))) {
            warn!(
                host = row.id,
                timed_out = cleared.is_err(),
                "could not record that credential files from before a take-over were removed"
            );
        }
    }

    /// Whether the local host's take-over cleanup is still due. A record that
    /// does not decode counts as no mark: only [`Self::write_local_cleanup_due`]
    /// writes one there, and the next take-over replaces it.
    async fn local_cleanup_due(&self, row: &HostRow) -> Result<bool, String> {
        let (id, identity) = (row.id, row.entry_uuid.clone());
        self.store
            .conn()
            .call("read local credential cleanup state", move |conn| {
                let json: Option<String> = conn.query_row(
                    &format!(
                        "SELECT tensorlake_credential_delivery FROM hosts \
                         WHERE id = ?1 AND entry_uuid = ?2 AND {}",
                        crate::store::LOCAL_ROW_SQL
                    ),
                    params![id, identity],
                    |row| row.get(0),
                )?;
                Ok(json
                    .and_then(|json| serde_json::from_str::<LocalRecord>(&json).ok())
                    .unwrap_or_default()
                    .take_over_cleanup_due)
            })
            .await
            .map_err(|_| STORAGE.into())
    }

    /// Set or clear the local host's cleanup mark, replacing whatever the
    /// record held, so a malformed one can never block a take-over. The guard
    /// is held until the write lands, as in [`Self::write_record`]: a clear
    /// whose caller was cancelled cannot overtake a later take-over's mark.
    async fn write_local_cleanup_due(
        &self,
        row: &HostRow,
        due: bool,
        guard: OwnedMutexGuard<()>,
    ) -> Result<(), String> {
        let (id, identity) = (row.id, row.entry_uuid.clone());
        let json = due
            .then(|| {
                serde_json::to_string(&LocalRecord {
                    take_over_cleanup_due: true,
                })
            })
            .transpose()
            .map_err(|_| STORAGE.to_owned())?;
        self.store
            .conn()
            .call("record local credential cleanup state", move |conn| {
                let _guard = guard;
                anyhow::ensure!(
                    conn.execute(
                        &format!(
                            "UPDATE hosts SET tensorlake_credential_delivery = ?3 \
                             WHERE id = ?1 AND entry_uuid = ?2 AND {}",
                            crate::store::LOCAL_ROW_SQL
                        ),
                        params![id, identity, json],
                    )? == 1,
                    "host no longer exists"
                );
                Ok(())
            })
            .await
            .map_err(|_| STORAGE.into())
    }

    /// Forget what this helm recorded as delivered into `row`'s supervisor
    /// state directory, so the next pass sends both files again whatever its
    /// stamps said. The take-over step for a host with managed credentials
    /// ([`Self::prepare_take_over`]): another helm may have written or removed
    /// the files meanwhile, so this helm's record no longer describes them.
    ///
    /// Makes both slots unknown by clearing Claude's launch stamp and GitHub's.
    /// Codex's stays, because Setup reads it (R-VFXDK, R-WPGZ2).
    /// Malformed JSON becomes NULL so an unreadable record cannot block
    /// take-over. The next connection treats it as never reconciled.
    ///
    /// Runs under the host's serialization lock, held until the
    /// write finishes as [`Self::write_record`] holds it, so a pass already
    /// running cannot write its older stamps back over the cleared ones.
    /// A missing or replaced row and any other store failure return
    /// [`STORAGE`] and leave the stamps as they were.
    async fn forget_delivered_files(
        &self,
        row: &HostRow,
        guard: OwnedMutexGuard<()>,
    ) -> Result<(), String> {
        let source = CredentialSource::of(row)?;
        let (id, identity) = (row.id, row.entry_uuid.clone());
        let sql = format!(
            "UPDATE hosts SET tensorlake_credential_delivery = \
                CASE WHEN json_valid(tensorlake_credential_delivery) \
                     THEN json_remove(tensorlake_credential_delivery, '$.claude_environment', '$.github') \
                     ELSE NULL END \
             WHERE id = ?1 AND entry_uuid = ?2 AND {}",
            source.row_guard()
        );
        self.store
            .conn()
            .call("forget delivered credential files", move |conn| {
                let _guard = guard;
                anyhow::ensure!(
                    conn.execute(&sql, params![id, identity])? == 1,
                    "host no longer exists"
                );
                Ok(())
            })
            .await
            .map_err(|_| STORAGE.into())
    }

    /// Host presentation is independent of routability: a usable supervisor
    /// can still have a failed credential delivery that the user needs to see.
    pub(crate) fn warning(&self, host: HostId) -> Option<String> {
        self.entries
            .lock()
            .unwrap()
            .get(&host)
            .and_then(|entry| entry.live.lock().unwrap().warning.clone())
    }

    /// Host removal bounds retained warning/lock state and cancels any push
    /// still holding the removed entry. Its later lease Drop is harmless.
    ///
    /// Identity adoption calls this too (before it publishes the adoption):
    /// the adopted install must not show a warning about deliveries to the
    /// superseded one, nor receive the rest of a push begun for it. The
    /// removed entry also drops its supervisor client, so nothing can reach
    /// the old connection through it; the next connection starts a new entry.
    /// Its selection snapshot goes with it, which keeps an ordinary SSH
    /// host's snapshot equal to its stored choices across adoption's reset
    /// of them to none: no replacement selects the host until the next
    /// connection's pass reads the reset choices. Its delivery orders go too
    /// ([`DeliveryOrders`] says why that is safe).
    pub(crate) fn forget(&self, host: HostId) {
        let removed = self.entries.lock().unwrap().remove(&host);
        if let Some(entry) = removed {
            let mut live = entry.live.lock().unwrap();
            entry.active.send_modify(|state| state.count = 0);
            live.supervisors.clear();
        }
        self.orders.forget(host);
    }

    /// Make an ordinary SSH host's just-committed credential choices the
    /// selection snapshot of its live connection, which is what a later
    /// replacement selects hosts by (R-VWMFB). Return that connection's
    /// lifetime for the save's own delivery, if there is one.
    ///
    /// The host credentials route calls this right after its commit, while
    /// it still holds the host write lock, so between concurrent saves the
    /// snapshot follows commit order; a delivery pass whose store read was in
    /// flight meanwhile leaves the snapshot alone ([`Live::saves`]). Without
    /// this the snapshot would change only when the save's own delivery pass
    /// re-reads the choices, and that pass can give up first (its deadline
    /// can pass while it waits for the host's lock): a later replacement
    /// would then reinstall a token the host stopped selecting, or miss one
    /// it newly selects. (A pass cancelled because the connection ended
    /// leaves no stale snapshot behind: the next connection starts without
    /// one.)
    ///
    /// A host with no live connection has nothing to update: its next
    /// connection's pass reads the stored choices. Identity adoption, the
    /// other writer of these choices, forgets the entry instead
    /// ([`Self::forget`]).
    fn record_saved_choices(&self, host: HostId, choices: Bindings) -> Option<(Arc<Entry>, u64)> {
        let entry = self.entries.lock().unwrap().get(&host).cloned()?;
        let mut live = entry.live.lock().unwrap();
        let lease = *entry.active.borrow();
        if lease.count == 0 {
            return None;
        }
        // The row the newest connection was dialed as, as its own pass
        // caches it; every ordinary SSH host's lease carries one.
        let (row, _) = live.supervisor().cloned()?;
        live.saves = live.saves.wrapping_add(1);
        live.binding = Some((row, choices));
        drop(live);
        Some((entry, lease.generation))
    }

    /// Whether `host`'s selection snapshot uses credential `name`, for tests
    /// outside this module that check what a replacement would select.
    #[cfg(test)]
    pub(crate) fn snapshot_uses(&self, host: HostId, name: &str) -> bool {
        self.entries
            .lock()
            .unwrap()
            .get(&host)
            .is_some_and(|entry| entry.live.lock().unwrap().binding_uses(name))
    }

    /// Hold `host`'s delivery serialization lock, for tests outside this
    /// module that need a delivery pass to wait; `None` when the host has no
    /// delivery entry.
    #[cfg(test)]
    pub(crate) async fn hold_delivery_lock(&self, host: HostId) -> Option<OwnedMutexGuard<()>> {
        let entry = self.entries.lock().unwrap().get(&host).cloned()?;
        Some(Arc::clone(&entry.serial).lock_owned().await)
    }

    /// Persist preparation's home without rerunning user-manager setup later.
    pub(super) async fn remember_home(&self, row: &HostRow, home: PathBuf) -> Result<(), String> {
        let entry = self.entry(row);
        let guard = Arc::clone(&entry.serial).lock_owned().await;
        let mut record = self.read_record(row).await?;
        record.home = Some(home);
        self.write_record(row, &record, guard.into())
            .await
            .map_err(|_| STORAGE.to_owned())?;
        Ok(())
    }

    /// Delivery failures remain warnings; they never refuse a usable connection.
    /// A pass that finds no route (an ordinary SSH host whose connection ended
    /// before the pass resolved it) leaves the host's warning as it was.
    pub(crate) async fn connect(&self, row: &HostRow, events: &FleetEvents) {
        let entry = self.entry(row);
        let attempt = entry.begin();
        let deadline = Instant::now() + self.budget;
        let result = timeout_at(deadline, async {
            let guard = Arc::clone(&entry.serial).lock_owned().await;
            let bindings = self.read_and_cache(row, &entry).await;
            self.apply(
                row,
                &entry,
                bindings,
                None,
                DeliveryPhase::Connected,
                deadline,
                guard,
            )
            .await
        })
        .await;
        let warning = match result {
            Ok(Ok(Some(warnings))) => warnings.message(),
            Ok(Ok(None)) => return,
            Ok(Err(error)) => Some(error.message()),
            Err(_) => Some(TIMED_OUT.into()),
        };
        entry.warning(attempt, warning, events);
    }

    /// Use the confirmed setup choices, after install coordinates are admitted.
    /// The next connection independently refreshes the recipe selection.
    pub(super) async fn setup(
        &self,
        row: &HostRow,
        recipe: &StoredRecipe,
        home: &Path,
        events: &FleetEvents,
    ) -> Result<(), String> {
        let entry = self.entry(row);
        let attempt = entry.begin();
        let deadline = Instant::now() + self.budget;
        let result = timeout_at(deadline, async {
            let guard = Arc::clone(&entry.serial).lock_owned().await;
            self.apply(
                row,
                &entry,
                Ok(Bindings::from_recipe(recipe)),
                Some(home.to_path_buf()),
                DeliveryPhase::Setup,
                deadline,
                guard,
            )
            .await
        })
        .await;
        let warning = match result {
            Ok(Ok(Some(warnings))) => warnings.message(),
            // Not reached: an environment host's route is resolved per pass,
            // and failing to resolve it is an error. Only an ordinary SSH
            // host, which setup never serves, can be without one.
            Ok(Ok(None)) => return Ok(()),
            Ok(Err(error)) => Some(error.message()),
            Err(_) => Some(TIMED_OUT.into()),
        };
        entry.warning(attempt, warning.clone(), events);
        warning.map_or(Ok(()), Err)
    }

    /// Deliver a committed replacement to every active connection using it,
    /// and report by `reply_by` the hosts it has not reached.
    ///
    /// One deadline, the SSH command timeout from now, covers all candidates,
    /// lock waits and transport operations. A hook that has not read any
    /// credential yet can safely be skipped: it will read the committed
    /// replacement or publish its own failure warning.
    ///
    /// The replacement route passes the helm's host reply bound counted from
    /// its own start (decided by the GPUI migration's orchestrator on
    /// 2026-11-15), which ends before that deadline: the UI channel admits one
    /// command at a time, so a save must not hold every later command for the
    /// whole SSH budget (R-FECK4). A host whose delivery
    /// has not finished by `reply_by` is reported as not delivered, with a
    /// reason saying it did not answer in time. That is not a refusal, since
    /// the value is already saved, and the delivery is not cancelled either:
    /// like the other bounded routes' work, it keeps running on its own task
    /// until it finishes or meets its own deadline, and its outcome lands in the
    /// host's warning, which a later success clears. So a host named in the
    /// returned list may still receive the value.
    ///
    /// The candidates are the hosts whose selection snapshot uses `name`
    /// (R-VWMFB), and the returned list names only hosts whose choices still
    /// use it when their push runs (R-MBG7X reports those). An ordinary SSH
    /// host's snapshot is its stored choices ([`Self::record_saved_choices`]),
    /// re-read by its push before it delivers ([`Self::push_one`]).
    ///
    /// `manager` is the helm's connection manager, which a failure takes its
    /// host's name from ([`Self::reported_host`]). The delivery's own tests
    /// run without one, through a test-only `push` wrapper.
    pub(crate) async fn push_with_manager(
        self: &Arc<Self>,
        name: &str,
        reply_by: Instant,
        events: &Arc<FleetEvents>,
        manager: Option<Arc<crate::manager::ConnectionManager>>,
    ) -> Vec<DeliveryFailure> {
        let deadline = Instant::now() + self.budget;
        let candidates = self
            .entries
            .lock()
            .unwrap()
            .values()
            .filter_map(|entry| {
                let lease = *entry.active.borrow();
                (lease.count != 0 && entry.live.lock().unwrap().binding_uses(name))
                    .then(|| (Arc::clone(entry), lease.generation))
            })
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Vec::new();
        }
        // The deliveries run on a task of their own, so that answering at
        // `reply_by` abandons only this wait. Each sends its candidate's index
        // with its outcome, which is how the hosts still running are found.
        let (sender, mut outcomes) = tokio::sync::mpsc::unbounded_channel();
        let work = {
            let (this, name, events) = (Arc::clone(self), name.to_owned(), Arc::clone(events));
            let (candidates, manager) = (candidates.clone(), manager.clone());
            tokio::spawn(async move {
                let (this, name, events) = (&this, name.as_str(), &*events);
                let manager = manager.as_deref();
                stream::iter(candidates.into_iter().enumerate())
                    .map(|(index, (entry, generation))| async move {
                        (
                            index,
                            this.push_one(&entry, generation, name, deadline, events, manager)
                                .await,
                        )
                    })
                    .buffer_unordered(PUSH_CONCURRENCY)
                    .for_each(|outcome| {
                        // The reply may already have gone; the outcome then
                        // shows only in the host's warning.
                        let _ = sender.send(outcome);
                        std::future::ready(())
                    })
                    .await;
            })
        };
        let mut finished = vec![false; candidates.len()];
        let mut failures = Vec::new();
        loop {
            match timeout_at(reply_by, outcomes.recv()).await {
                Ok(Some((index, failure))) => {
                    finished[index] = true;
                    failures.extend(failure);
                }
                // Every candidate reported, or the task ended early, which
                // only a panic or the runtime's shutdown does. A panic is
                // re-raised as it would have been inline; at shutdown the
                // failures known so far are returned.
                Ok(None) => {
                    if let Err(join) = work.await
                        && join.is_panic()
                    {
                        std::panic::resume_unwind(join.into_panic());
                    }
                    return failures;
                }
                Err(_) => break,
            }
        }
        // A host whose last lease ended has had its push cancelled, and one
        // whose new connection no longer uses this name reports nothing; both
        // are left out here as they would be had they finished.
        failures.extend(
            candidates
                .iter()
                .zip(finished)
                .filter(|(_, done)| !done)
                .filter_map(|((entry, generation), _)| {
                    Some(DeliveryFailure {
                        host: Self::reported_host(entry, name, *generation, manager.as_deref())?,
                        reason: still_delivering(),
                    })
                }),
        );
        failures
    }

    /// [`Self::push_with_manager`] without a connection manager, for the delivery's
    /// own tests: a failure names its host from the row the connection
    /// registered with.
    #[cfg(test)]
    pub(crate) async fn push(
        self: &Arc<Self>,
        name: &str,
        reply_by: Instant,
        events: &Arc<FleetEvents>,
    ) -> Vec<DeliveryFailure> {
        self.push_with_manager(name, reply_by, events, None).await
    }

    /// One host's share of [`Self::push_with_manager`], under the push's shared deadline:
    /// the failure to report, or `None` when it was delivered or has nothing
    /// to report.
    ///
    /// The host's snapshot used `name` when the push selected it
    /// ([`Entry::begin_push`]). An environment host delivers that snapshot
    /// (its recipe edits wait for the next connection, R-VWMFB). An ordinary
    /// SSH host re-reads its stored choices under its lock and refreshes the
    /// snapshot first: a save committed while this push waited for the lock
    /// changed them, and that save's own pass, queued behind this one,
    /// delivers them. So when they no longer use `name`, this push sends
    /// nothing and leaves the host's warning to that pass.
    ///
    /// Only a pass whose host's choices still use `name` publishes its outcome
    /// and is reported ([`Self::reported_host`]). A pass that ends touching
    /// nothing (its lease ended, or it had no route) publishes nothing either,
    /// so the host's warning stays the last one a pass that reached it
    /// published.
    async fn push_one(
        &self,
        entry: &Entry,
        generation: u64,
        name: &str,
        deadline: Instant,
        events: &FleetEvents,
        manager: Option<&crate::manager::ConnectionManager>,
    ) -> Option<DeliveryFailure> {
        let attempt = entry.begin_push(name, generation)?;
        let mut active = entry.active.subscribe();
        // `None` when the pass touched nothing; otherwise the warning to
        // publish and the failure to report.
        let result = tokio::select! {
            biased;
            _ = active.wait_for(|state| !state.is_current(generation)) => return None,
            result = timeout_at(deadline, async {
                let guard = Arc::clone(&entry.serial).lock_owned().await;
                let (route, cached) = {
                    let live = entry.live.lock().unwrap();
                    (live.supervisor().map(|(row, _)| row.clone()), live.binding.clone())
                };
                let (row, bindings) = match route {
                    // An ordinary SSH host with a live connection: the row
                    // it was dialed as, and its stored choices read now.
                    Some(row) => match self.read_and_cache(&row, entry).await {
                        Ok(fresh) => (row, fresh),
                        Err(reason) => return Some((Some(reason.clone()), Some(reason))),
                    },
                    None => cached?,
                };
                if !bindings.uses(name) {
                    return None;
                }
                let uses_claude = bindings.uses_claude(name);
                let uses_codex = bindings.uses_codex_endpoint(name);
                let uses_github = bindings.uses_github(name);
                match self
                    .apply(&row, entry, Ok(bindings), None, DeliveryPhase::Connected, deadline, guard)
                    .await
                {
                    // No route: nothing was delivered, so neither a warning
                    // nor a failure is this pass's to report.
                    Ok(None) => None,
                    Ok(Some(warnings)) => Some((
                        warnings.message(),
                        warnings.push_failure(uses_claude, uses_codex, uses_github),
                    )),
                    Err(error) => {
                        let earlier = error.warnings.push_failure(uses_claude, uses_codex, uses_github);
                        Some((Some(error.message()), Some(error.with_warning(earlier))))
                    }
                }
            }) => result.unwrap_or_else(|_| Some((Some(TIMED_OUT.into()), Some(TIMED_OUT.into())))),
        };
        let (warning, failure) = result?;
        // A pass speaks only for a lifetime whose choices still use `name`;
        // another reports its own delivery (R-MWEF5).
        let host = Self::reported_host(entry, name, generation, manager)?;
        entry.warning(attempt, warning, events);
        failure.map(|reason| DeliveryFailure { host, reason })
    }

    /// Publish the saved choices under the host write lock. Await the returned
    /// future outside it to deliver them and report the result (R-M6FBY).
    /// The entry changes on adoption and the generation changes after the
    /// last lease ends. Capturing both here keeps a later connection from
    /// answering for this save. An offline host converges on its next
    /// connection ([`Self::connect_supervisor`]).
    ///
    /// The pass re-reads `hosts.credentials_json` under the host's
    /// serialization lock rather than taking the choices from its caller. So
    /// whatever order concurrent saves and a racing connection take the lock
    /// in, the last pass to run reads the newest committed choices, and an
    /// older selection is never installed last. Only a pass for `expected`
    /// can confirm this save.
    ///
    /// Like [`Self::push_with_manager`], delivery keeps its SSH command budget even
    /// after `reply_by`. The reply then says delivery is still in progress
    /// and any late failure shows in the host's warning. The end of the
    /// connection's last lease still cancels delivery.
    pub(crate) fn push_host(
        self: &Arc<Self>,
        host: HostId,
        expected: Bindings,
        reply_by: Instant,
        events: &Arc<FleetEvents>,
    ) -> impl Future<Output = HostCredentialDelivery> + Send + 'static {
        let target = self.record_saved_choices(host, expected.clone());
        let (this, events) = (Arc::clone(self), Arc::clone(events));
        async move {
            let Some((entry, generation)) = target else {
                // No live supervisor route when we published the save, so there was
                // no attempt to confirm. The next connection reads the stored choices
                // itself (R-HK5RP). Losing a route after this snapshot is different.
                return HostCredentialDelivery::Offline;
            };
            let deadline = Instant::now() + this.budget;
            let mut work = {
                let entry = Arc::clone(&entry);
                tokio::spawn(async move {
                    this.push_host_one(&entry, generation, expected, deadline, &events)
                        .await
                })
            };
            match timeout_at(reply_by, &mut work).await {
                Ok(Ok(delivery)) => delivery,
                // Only a panic or the runtime's shutdown ends the task early.
                Ok(Err(join)) if join.is_panic() => std::panic::resume_unwind(join.into_panic()),
                Err(_) if entry.active.borrow().is_current(generation) => {
                    HostCredentialDelivery::Failed(still_delivering())
                }
                Ok(Err(_)) | Err(_) => HostCredentialDelivery::Unconfirmed,
            }
        }
    }

    /// A pass that picked up a later save owns the host warning but cannot
    /// speak for the earlier save. Losing the connection leaves the warning
    /// alone so a reconnect's own pass can report its result.
    async fn push_host_one(
        &self,
        entry: &Entry,
        generation: u64,
        expected: Bindings,
        deadline: Instant,
        events: &FleetEvents,
    ) -> HostCredentialDelivery {
        let attempt = {
            let mut live = entry.live.lock().unwrap();
            if !entry.active.borrow().is_current(generation) {
                return HostCredentialDelivery::Unconfirmed;
            }
            Entry::next_attempt(&mut live)
        };
        let mut active = entry.active.subscribe();
        let mut superseded = false;
        let result = tokio::select! {
            biased;
            _ = active.wait_for(|state| !state.is_current(generation)) => {
                return HostCredentialDelivery::Unconfirmed;
            },
            result = timeout_at(deadline, async {
                let guard = Arc::clone(&entry.serial).lock_owned().await;
                // The row the connection was dialed as; the lease that
                // carried it may have ended while this waited for the lock.
                let Some((row, _)) = entry.live.lock().unwrap().supervisor().cloned() else {
                    return Ok(None);
                };
                let bindings = self.read_and_cache(&row, entry).await;
                // A later commit can be visible here even before its save
                // publishes the snapshot. Compare what we will actually send.
                superseded = bindings.as_ref().is_ok_and(|current| current != &expected);
                self.apply(&row, entry, bindings, None, DeliveryPhase::Connected, deadline, guard)
                    .await
            }) => result,
        };
        let (warning, synced) = match result {
            Ok(Ok(Some(report))) => (report.message(), report.synced),
            Ok(Ok(None)) => return HostCredentialDelivery::Unconfirmed,
            Ok(Err(error)) => (Some(error.message()), false),
            Err(_) => (Some(TIMED_OUT.into()), false),
        };
        if !entry.active.borrow().is_current(generation) {
            return HostCredentialDelivery::Unconfirmed;
        }
        entry.warning(attempt, warning.clone(), events);
        if superseded {
            return HostCredentialDelivery::Unconfirmed;
        }
        match warning {
            Some(reason) => HostCredentialDelivery::Failed(reason),
            None if synced => HostCredentialDelivery::Confirmed,
            None => HostCredentialDelivery::Unconfirmed,
        }
    }

    /// The name a delivery failure gives its host. Only the selected lifetime
    /// reports this push. A successor or a connection with another selection
    /// reports its own delivery.
    ///
    /// The name is the one every other surface shows for the host now
    /// (R-SD8RV, R-FP9RZ), read from `manager`, the connection manager. The
    /// row this connection registered with is a copy taken when it
    /// connected, and an alias edit renames a connected host without
    /// reconnecting it, so that copy can name the host as it was. The copy
    /// is used (its alias, else its environment's name, else its
    /// destination) only without a manager, or when the manager no longer
    /// holds the same registry entry (the host was removed).
    ///
    /// The manager is asked only after this entry's lock is released, so the
    /// manager's actor-map lock is never taken under it.
    fn reported_host(
        entry: &Entry,
        name: &str,
        generation: u64,
        manager: Option<&crate::manager::ConnectionManager>,
    ) -> Option<String> {
        let (host, entry_uuid, registered) = {
            let live = entry.live.lock().unwrap();
            if !entry.active.borrow().is_current(generation) {
                return None;
            }
            let (row, _) = live
                .binding
                .as_ref()
                .filter(|(_, binding)| binding.uses(name))?;
            let registered = row
                .alias
                .clone()
                .or_else(|| {
                    row.environment_binding()
                        .map(|binding| binding.handle.name().to_owned())
                })
                .or_else(|| row.destination.clone())
                .unwrap_or_else(|| "host".into());
            (row.id, row.entry_uuid.clone(), registered)
        };
        Some(
            manager
                .and_then(|manager| manager.host_display_name(host, &entry_uuid))
                .unwrap_or(registered),
        )
    }

    /// Resolve revisions under the host lock and record each successful file
    /// before attempting the next. Settled steps avoid further remote work.
    /// Keep the same lock through both files even if the first fails (R-0FYHC).
    /// Report each file's result alongside any earlier warnings (R-RACCN).
    ///
    /// The one pipeline for both [`CredentialSource`]s: only the resolved
    /// [`DeliveryTransport`] differs, and the steps that edit vendor-owned
    /// files run only over provisioning. An ordinary SSH host whose lease no
    /// longer carries a client is not connected; the pass then does nothing
    /// and reports nothing (`Ok(None)`), and its next connection converges it.
    /// A pass the supervisor answers Replaced ([`StepError::Replaced`])
    /// stops there. It reports nothing the same way when a newer lease is
    /// live, even after an earlier slot was delivered and recorded: that
    /// lease's pass delivers what is left (its stamp is unknown) and speaks
    /// for the host. Otherwise this is the host's newest connection, which a
    /// connection that is gone now (or another helm's, after a take-over)
    /// has fenced out, and nothing else will deliver: the pass fails with the
    /// slot's wording like any refused delivery (R-0FYHC).
    ///
    /// Callers publish no warning for `Ok(None)`: the host's warning still
    /// describes the last pass that reached it. Publishing `None` there would
    /// clear an earlier delivery failure although nothing was delivered. Such
    /// a pass has still taken an attempt number, so an older pass finishing
    /// after it cannot publish either ([`Entry::warning`]); the warning then
    /// waits for the next pass that reaches the host.
    #[allow(clippy::too_many_arguments)]
    async fn apply(
        &self,
        row: &HostRow,
        entry: &Entry,
        bindings: Result<Bindings, String>,
        home: Option<PathBuf>,
        phase: DeliveryPhase,
        deadline: Instant,
        guard: OwnedMutexGuard<()>,
    ) -> Result<Option<DeliveryReport>, DeliveryError> {
        let guard = Arc::new(guard);
        let mut record = self.read_record(row).await?;
        if let Some(home) = home
            && record.home.as_ref() != Some(&home)
        {
            record.home = Some(home);
            self.write_record(row, &record, guard.clone())
                .await
                .map_err(|_| STORAGE.to_owned())?;
        }
        let Some(transport) = self.transport(row, entry).await? else {
            return Ok(None);
        };
        // The first-run configuration is independent of recipe credential
        // lookup. Reserve the bulk of the delivery budget for credentials so a
        // slow settings read cannot consume the entire pass. Which hosts are
        // seeded is R-BEPWX's (hosts made from a recipe); here only a
        // provisioning target is seeded, and an ordinary SSH host's flag
        // stays unset because nothing was done.
        let mut claude_onboarding = None;
        if !record.claude_onboarding_seeded
            && let Some(target) = transport.provisioning()
        {
            let seed_deadline = deadline - (self.budget - self.budget / 3);
            let seed = if Instant::now() < seed_deadline {
                timeout_at(
                    seed_deadline,
                    self.seed_claude_onboarding(row, target, &record),
                )
                .await
                .unwrap_or_else(|_| Err("the settings update timed out".into()))
            } else {
                Err("the settings update timed out".into())
            };
            match seed {
                Ok(()) => {
                    record.claude_onboarding_seeded = true;
                    self.write_record(row, &record, guard.clone())
                        .await
                        .map_err(|_| STORAGE.to_owned())?;
                }
                Err(reason) => {
                    claude_onboarding =
                        Some(format!("Claude Code first-run setup is pending ({reason})"));
                }
            }
        }
        let delivery_failure = |reason: String| DeliveryError {
            warnings: Box::new(DeliveryReport {
                claude_onboarding: claude_onboarding.clone(),
                ..DeliveryReport::default()
            }),
            reason,
        };
        let bindings = bindings.map_err(delivery_failure)?;
        // Endpoint values are resolved inside the same lease and lock as the snapshot they replace.
        let owner = CredentialSource::of(row).map_err(delivery_failure)?.owner();
        let claude = self
            .resolve_endpoint(bindings.claude, "Claude", owner)
            .await;
        let codex = match phase {
            DeliveryPhase::Setup => None,
            DeliveryPhase::Connected => {
                Some(self.resolve_endpoint(bindings.codex, "Codex", owner).await)
            }
        };
        let mut warnings = DeliveryReport {
            claude_onboarding,
            ..DeliveryReport::default()
        };
        // Leave 5% of the original budget to return the report before the
        // outer timeout. Even a token with the same name might have changed
        // revision. Only known absence lets launch use all the time.
        let github_deadline = deadline - self.budget / 20;
        let now = Instant::now();
        let launch_deadline = if bindings.github_token_credential.is_none()
            && record.github == Some(GithubStamp::Absent)
        {
            github_deadline
        } else {
            now + github_deadline.saturating_duration_since(now) / 2
        };
        match self
            .apply_agent_environment(
                row,
                &transport,
                &mut record,
                claude,
                codex,
                &mut warnings,
                launch_deadline,
                &guard,
            )
            .await
        {
            Ok(()) => (),
            Err(StepError::Storage) => warnings.launch = Some(LAUNCH_STORAGE.into()),
            Err(StepError::Failed(reason)) => warnings.launch = Some(reason),
            Err(error) => {
                let Some(reason) = Self::stopped(entry, &transport, error) else {
                    return Ok(None);
                };
                return Err(DeliveryError {
                    reason,
                    warnings: Box::new(warnings),
                });
            }
        }
        match self
            .apply_github_token(
                row,
                &transport,
                &mut record,
                bindings.github_token_credential,
                github_deadline,
                guard,
            )
            .await
        {
            Ok(github_synced) => warnings.synced |= github_synced,
            Err(StepError::Storage) => warnings.github = Some(GITHUB_STORAGE.into()),
            Err(error) => {
                // Even a Replaced answer here can't have prevented the
                // earlier launch delivery. Keep its result for saves (R-T15QW).
                let Some(reason) = Self::stopped(entry, &transport, error) else {
                    return Ok(None);
                };
                warnings.github = Some(reason);
            }
        }
        Ok(Some(warnings))
    }

    /// What a pass that stopped at `error` reports: its reason, or `None`
    /// when it reports nothing because a lease newer than the one it
    /// delivered on is live and will deliver for the host
    /// ([`Self::apply`]). Only a Replaced answer can be left to that lease.
    fn stopped(entry: &Entry, transport: &DeliveryTransport, error: StepError) -> Option<String> {
        let reason = match (error, transport) {
            (StepError::Gone | StepError::Storage, _) => STORAGE.to_owned(),
            (StepError::Replaced { .. }, DeliveryTransport::Supervisor { lease, .. })
                if entry.has_newer_route(*lease) =>
            {
                return None;
            }
            (StepError::Replaced { failed }, _) | (StepError::Failed(failed), _) => failed,
        };
        Some(reason)
    }

    /// Resolve how this pass reaches `row`, or `None` when an ordinary SSH
    /// host has no live connection to deliver over.
    ///
    /// An environment host's route is resolved afresh, the way supervisor
    /// dialing resolves it: a container's place destination can change after
    /// its lease began. An ordinary SSH host's is the client its current
    /// lease carries.
    async fn transport(
        &self,
        row: &HostRow,
        entry: &Entry,
    ) -> Result<Option<DeliveryTransport>, String> {
        match CredentialSource::of(row)? {
            CredentialSource::Recipe => {
                match crate::access::resolve_host_access(&self.store, row.id, &self.places)
                    .await
                    .map_err(|error| error.to_string())?
                {
                    crate::access::HostAccess::Remote(route) => Ok(Some(
                        DeliveryTransport::Provisioning(ProvisioningTarget::remote(route)),
                    )),
                    crate::access::HostAccess::Local => {
                        Err("environment credentials require a remote route".to_owned())
                    }
                }
            }
            CredentialSource::Host => {
                Ok(entry.live.lock().unwrap().supervisors.last_key_value().map(
                    |(&lease, (_, client))| DeliveryTransport::Supervisor {
                        lease,
                        client: Arc::clone(client),
                    },
                ))
            }
        }
    }

    /// Replace (`Some`) or remove (`None`) one of Farhelm's private state files
    /// on the host, atomically and with mode 0600 either way. `Ok` means the
    /// file holds this content, or that it and every copy an interrupted
    /// delivery left are gone; over the supervisor connection
    /// that may have taken a resend above another helm's order
    /// ([`Self::sync_over_connection`]).
    ///
    /// Over provisioning the helm installs the file itself in the recorded
    /// supervisor state directory; over the supervisor connection the
    /// supervisor writes into its own state directory, so no directory needs
    /// to be known here. Only the upload sends secrets to the provisioning
    /// backend. Directory creation and removal retain stderr (R-JP9V3).
    /// The install and the subsequent copy check share one deadline. Once
    /// the install succeeds, even a timeout must say the file is in place
    /// (R-GS2BM). Removal shares one deadline across both unlinks and the
    /// intervening copy check. All three must succeed to record absence.
    /// A Replaced answer comes back as [`StepError::Replaced`] for the pass to judge.
    async fn sync_file(
        &self,
        row: &HostRow,
        transport: &DeliveryTransport,
        slot: CredentialFileSlot,
        content: Option<&[u8]>,
        deadline: Instant,
    ) -> Result<(), StepError> {
        let wording = FileWording::of(slot);
        match transport {
            DeliveryTransport::Provisioning(target) => {
                let state_dir = row
                    .remote_state_dir
                    .as_deref()
                    .map(Path::new)
                    .filter(|path| path.is_absolute())
                    .ok_or("the host has no absolute supervisor state directory")?;
                let path = match slot {
                    CredentialFileSlot::AgentCredentials => {
                        recipe_credentials::host_file(state_dir)
                    }
                    CredentialFileSlot::GithubToken => {
                        farhelm_common::github_token::host_file(state_dir)
                    }
                };
                let backend = self
                    .backend
                    .as_ref()
                    .ok_or("credential delivery is unavailable")?;
                if let Some(bytes) = content {
                    remote_step(deadline, wording.timeout, async {
                        backend
                            .ensure_directories(
                                target,
                                &[DirectorySpec {
                                    path: state_dir.to_path_buf(),
                                    mode: 0o700,
                                    shared: true,
                                }],
                            )
                            .await
                            .map_err(|error| {
                                format!("{} — {}", wording.prepare, error.rendered())
                            })?;
                        let temporary = path.with_file_name(format!(
                            "{}{}",
                            wording.temporary,
                            uuid::Uuid::new_v4()
                        ));
                        backend
                            .install_bytes(target, bytes, &path, &temporary, 0o600)
                            .await
                            .map_err(|error| error.redacted_reason(wording.install))
                    })
                    .await?;
                    // The install's own sweep only logs failures. Check again
                    // before recording delivery or configuring gh (R-42X20).
                    // Add the confirmed install outside the timeout so it
                    // survives a stalled sweep as well as a returned error.
                    remote_step(deadline, "the cleanup timed out", async {
                        backend
                            .remove_temporary_copies(target, state_dir, wording.temporary)
                            .await
                            .map_err(|error| error.rendered())
                    })
                    .await
                    .map_err(|reason| format!("{} — {reason}", wording.leftover))?;
                } else {
                    // Withdraw what sessions read before a sweep can stall.
                    // Interrupted installs leave secrets in temporary copies
                    // (R-42X20). A late upload can rename its copy into place
                    // during the sweep. Try both unlinks even on returned
                    // errors, retaining the first failure (R-0FYHC).
                    remote_step(deadline, wording.timeout, async {
                        let first = backend.remove_owned_file(target, &path).await;
                        let swept = backend
                            .remove_temporary_copies(target, state_dir, wording.temporary)
                            .await;
                        let removed = backend.remove_owned_file(target, &path).await;
                        first
                            .and(swept)
                            .and(removed)
                            .map_err(|error| format!("{} — {}", wording.remove, error.rendered()))
                    })
                    .await?;
                }
                Ok(())
            }
            DeliveryTransport::Supervisor { client, .. } => {
                let failed = if content.is_some() {
                    wording.install
                } else {
                    wording.remove
                };
                // The supervisor refuses oversized or non-text content too;
                // checking here keeps such content off the wire entirely.
                let content = content
                    .map(|bytes| {
                        if bytes.len() > slot.max_bytes() {
                            return Err(StepError::from(failed));
                        }
                        String::from_utf8(bytes.to_vec())
                            .map(SecretText)
                            .map_err(|_| StepError::from(failed))
                    })
                    .transpose()?;
                remote_step(
                    deadline,
                    wording.timeout,
                    self.sync_over_connection(row.id, client, slot, content, failed),
                )
                .await
            }
        }
    }

    /// Send one state file over `host`'s supervisor connection, ordered after
    /// every earlier delivery this helm process sent to that slot since the
    /// host was last removed or adopted another identity (R-0FYHC; the
    /// supervisor's side is R-4FXJF): `Ok` once the supervisor holds this
    /// content, or no file for a removal.
    ///
    /// A `CredentialFileBehind` answer means the supervisor's last tried
    /// order on the slot is at least the one sent: another helm took the
    /// supervisor over and delivered there, or this helm's previous process
    /// did with a clock that has since stepped back. Neither is a failure the
    /// user needs to see, so the order is raised above the supervisor's and
    /// the same content is sent once more. A second Behind, which only a
    /// delivery from elsewhere landing in between can cause, is an error like
    /// any other refusal, reported the way a failed push is (R-0FYHC); so is a
    /// Behind naming `u64::MAX`, or an order that would pass it
    /// ([`DeliveryOrders`]).
    ///
    /// Errors carry `failed`: [`StepError::Replaced`] when the supervisor
    /// answers Replaced, with nothing resent, and [`StepError::Failed`] for
    /// everything else. Only a correlated supervisor refusal can add
    /// bounded detail. A caller delivering a stamped slot has already made
    /// the stamp unknown ([`Self::forget_before_send`]), and the resend leaves
    /// it so until that caller records the outcome. A local host's take-over
    /// removals have no stamp to forget.
    async fn sync_over_connection(
        &self,
        host: HostId,
        client: &SupervisorClient,
        slot: CredentialFileSlot,
        content: Option<SecretText>,
        failed: &str,
    ) -> Result<(), StepError> {
        // Two tries: the send, and after a Behind one resend above the
        // supervisor's order. A Behind on the resend is the failure.
        for _ in 0..2 {
            let order = self.orders.next(host, slot).ok_or(failed)?;
            match client
                .sync_credential_file(slot, order, content.clone())
                .await
                .map_err(|error| {
                    let Some(reply) = error
                        .downcast_ref::<crate::client::SupervisorError>()
                        .filter(|reply| {
                            reply.origin() == crate::client::ErrorOrigin::SupervisorReply
                        })
                    else {
                        return failed.to_owned();
                    };
                    // R-4FXJF keeps the supervisor's messages content-free,
                    // but the peer is untrusted. Check for an echoed payload
                    // or individual token before cutting the message. Only
                    // decode the snapshot this helm just composed locally.
                    let message = reply.message();
                    if let Some(SecretText(sent)) = &content {
                        if message.contains(sent) {
                            return failed.to_owned();
                        }
                        if slot == CredentialFileSlot::AgentCredentials {
                            let Ok(snapshot) = serde_json::from_str::<RecipeCredentials>(sent)
                            else {
                                return failed.to_owned();
                            };
                            if snapshot.env.iter().any(|(name, value)| {
                                name != "ANTHROPIC_BASE_URL"
                                    && !value.is_empty()
                                    && message.contains(value)
                            }) {
                                return failed.to_owned();
                            }
                        }
                    }
                    format!("{failed}: {}", crate::manager::peer_text(message))
                })? {
                CredentialFileSync::Synced => return Ok(()),
                CredentialFileSync::Replaced => {
                    return Err(StepError::Replaced {
                        failed: failed.to_owned(),
                    });
                }
                CredentialFileSync::Behind { tried } => {
                    if !self.orders.raise(host, slot, tried) {
                        break;
                    }
                }
            }
        }
        Err(failed.into())
    }

    /// Durably make `slot` unknown before its request is sent.
    ///
    /// On every transport a request can take effect on the host without the
    /// helm hearing of it: the connection drops before the reply, the pass
    /// gives up at its deadline, or gh's setup fails after the token file
    /// arrived. Had the slot kept its earlier stamp, a later save back to that
    /// value would compare equal and send nothing, leaving the abandoned
    /// content (a withdrawn token, say) on the host. This way the record says
    /// "delivered" only between a request's `Ok` and the next change to that
    /// slot, and anything else is sent again whatever its value (R-0FYHC).
    ///
    /// The write goes through [`Self::write_record`] with the host's lock, so
    /// it lands before the request can, even if this pass is cancelled in
    /// between. A slot already unknown costs no write.
    async fn forget_before_send(
        &self,
        row: &HostRow,
        record: &mut Record,
        slot: CredentialFileSlot,
        guard: &DeliveryGuard,
    ) -> Result<(), StepError> {
        if record.forget_slot(slot) {
            self.write_record(row, record, guard.clone()).await?;
        }
        Ok(())
    }

    /// Use the login's physical home for the disposable host's inherited trust key.
    /// Claude compares the canonical project path and inherits home trust below it.
    async fn seed_claude_onboarding(
        &self,
        row: &HostRow,
        target: &ProvisioningTarget,
        record: &Record,
    ) -> Result<(), String> {
        let owned = row.is_session_owned();
        let home = match (owned, &record.home) {
            (false, Some(home)) => home.clone(),
            _ => self.settings_home(target).await?,
        };
        let trust_home = if owned {
            if home.parent().is_none() {
                return Err("the disposable host's home cannot be the filesystem root".into());
            }
            Some(
                home.to_str()
                    .ok_or("the disposable host's home is not UTF-8")?,
            )
        } else {
            None
        };
        self.merge_settings(target, &home, ".claude.json", true, |bytes| {
            super::agent_endpoints::seed_claude_onboarding(bytes, trust_home)
        })
        .await
    }

    /// Resolve GitHub last so a stale selection here cannot withhold earlier slot deliveries or their stamps.
    ///
    /// Which hosts get gh's Git helper configured (`gh auth setup-git`) and
    /// which get the token file alone is R-2DMB9's. Here only a provisioning
    /// target runs the gh step, after the token file is synced; one without gh
    /// completes it like any other (R-3241S), and a failed one leaves the
    /// slot unknown, so the next delivery sends the token again and reruns the
    /// step, or removes the file if no token is chosen by then (R-GEKT5).
    ///
    /// Return true only when this pass synced the file. A matching stamp
    /// avoids the work and gives the save no new receipt.
    async fn apply_github_token(
        &self,
        row: &HostRow,
        transport: &DeliveryTransport,
        record: &mut Record,
        credential: Option<String>,
        deadline: Instant,
        guard: DeliveryGuard,
    ) -> Result<bool, StepError> {
        let github = self
            .resolve_github(credential, CredentialSource::of(row)?.owner())
            .await?;
        if record.github.as_ref() != Some(&github.stamp) {
            // A pass can acquire the lock during the reserve for reporting.
            // Forgetting a token then would force gh setup on a later
            // rotation even though we already know we won't send (R-210AQ).
            if Instant::now() >= deadline {
                return Err(GITHUB_TIMEOUT.into());
            }
            // Read before the send forgets it: only a known token stamp says
            // the helper is already set up (R-210AQ).
            let helper_done = matches!(record.github, Some(GithubStamp::Token { .. }));
            if record.github.is_none() {
                // A failed launch send may have spent its entire share of
                // the deadline without another guarded write. Check that
                // the host still exists even when there's no stamp to clear.
                self.read_record(row)
                    .await
                    .map_err(|_| StepError::Storage)?;
            } else {
                self.forget_before_send(row, record, CredentialFileSlot::GithubToken, &guard)
                    .await?;
            }
            self.sync_file(
                row,
                transport,
                CredentialFileSlot::GithubToken,
                github.token.as_deref().map(str::as_bytes),
                deadline,
            )
            .await?;
            if github.token.is_some()
                && !helper_done
                && let Some(target) = transport.provisioning()
            {
                let backend = self
                    .backend
                    .as_ref()
                    .ok_or("credential delivery is unavailable")?;
                remote_step(deadline, GITHUB_TIMEOUT, async {
                    backend
                        .setup_github_git(target)
                        .await
                        .map_err(|error| error.rendered())
                })
                .await?;
            }
            record.github = Some(github.stamp);
            self.write_record(row, record, guard).await?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Publish both agents' entries atomically after their catalog lookups succeed. The previous
    /// file and stamps are the last known good snapshot if a lookup fails. Once both values are
    /// known, legacy settings retire independently, and a failed cleanup withholds its own entry.
    ///
    /// A slot with no recorded stamp is written even when withheld: the file may still hold a retired login or another
    /// helm's credentials (R-VRQS8, R-VFXDK). It stays unknown (R-0FYHC), so each connection or push repeats the
    /// write until the cleanup succeeds.
    ///
    /// The caller owns `warnings`, so a cleanup that failed before the step did is still known when this returns an
    /// error.
    #[allow(clippy::too_many_arguments)]
    async fn apply_agent_environment(
        &self,
        row: &HostRow,
        transport: &DeliveryTransport,
        record: &mut Record,
        claude: Result<Slot, String>,
        codex: Option<Result<Slot, String>>,
        warnings: &mut DeliveryReport,
        deadline: Instant,
        guard: &DeliveryGuard,
    ) -> Result<(), StepError> {
        let (claude, codex) = match (claude, codex.transpose()) {
            (Ok(claude), Ok(codex)) => (claude, codex),
            (claude, codex) => {
                warnings.lookup_aborted = true;
                warnings.claude = claude.err();
                warnings.codex = codex.err();
                return Ok(());
            }
        };
        if codex.is_none() && record.codex_environment.is_some() {
            // A reconnect owns the next write to a previously installed combined snapshot. Setup has neither
            // verified the supervisor's protocol nor resolved the Codex entry to carry forward.
            return Ok(());
        }
        let mut credentials = super::agent_endpoints::claude_environment(claude.endpoint);
        let mut claude_stamp = Some(claude.stamp);
        // `None` in the record means unknown file content, but in a new stamp it means withheld (R-5QXB1), so comparing
        // them cannot detect an unknown slot. Setup resolves no Codex entry and says nothing about its slot (R-WPGZ2).
        let unknown = record.claude_environment.is_none()
            || (codex.is_some() && record.codex_environment.is_none());
        let mut codex_stamp = codex.map(|slot| {
            super::agent_endpoints::add_codex_endpoint(&mut credentials, slot.endpoint);
            slot.stamp
        });
        // Check the largest candidate before clearing legacy keys, even if a cleanup later omits an entry.
        let mut bytes = encode_agent_environment(&credentials)?;
        let mut withheld = false;
        let warning = self
            .retire_legacy_settings(
                row,
                transport,
                record,
                LegacySettings::Claude,
                deadline,
                guard,
            )
            .await?;
        if let Some(reason) = warning {
            warnings.claude = Some(reason);
            claude_stamp = None;
            credentials
                .env
                .retain(|name, _| name == recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV);
            withheld = true;
        }
        if codex_stamp.is_some() {
            let warning = self
                .retire_legacy_settings(
                    row,
                    transport,
                    record,
                    LegacySettings::Codex,
                    deadline,
                    guard,
                )
                .await?;
            if let Some(reason) = warning {
                warnings.codex = Some(reason);
                codex_stamp = None;
                credentials.codex_endpoint = None;
                credentials
                    .env
                    .remove(recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV);
                withheld = true;
            }
        }
        if unknown
            || record.claude_environment != claude_stamp
            || record.codex_environment != codex_stamp
        {
            if withheld {
                bytes = encode_agent_environment(&credentials)?;
            }
            if Instant::now() >= deadline {
                return Err(LAUNCH_TIMEOUT.into());
            }
            if record.codex_environment.is_none() && codex_stamp.is_some() {
                // Codex's stamp is unknown: no connection has sent this file yet, or the stamp was forgotten or
                // withheld since. If this send's reply is lost, Setup may run before the next connection, and only a
                // known Codex stamp tells it that the file is no longer its own to write (R-WPGZ2).
                // Clearing Claude's stamp in the same write keeps the slot unknown until confirmation.
                self.update_launch_record(row, record, guard, |next| {
                    next.claude_environment = None;
                    next.codex_environment.clone_from(&codex_stamp);
                })
                .await?;
            }
            self.forget_before_send(row, record, CredentialFileSlot::AgentCredentials, guard)
                .await?;
            self.sync_file(
                row,
                transport,
                CredentialFileSlot::AgentCredentials,
                bytes.as_deref(),
                deadline,
            )
            .await?;
            self.update_launch_record(row, record, guard, |next| {
                next.claude_environment = claude_stamp;
                next.codex_environment = codex_stamp;
            })
            .await?;
            warnings.synced = true;
        }

        Ok(())
    }

    /// Clear only a settings file for which a prior Farhelm left a stamp. Record each success before attempting the
    /// other file so cancellation or a refusal cannot send a finished migration back through a user's settings.
    ///
    /// Over the supervisor connection (an ordinary SSH host) nothing is read or written: only environment delivery
    /// ever wrote vendor settings, so such a host has none of Farhelm's to retire and its stamp settles at once.
    async fn retire_legacy_settings(
        &self,
        row: &HostRow,
        transport: &DeliveryTransport,
        record: &mut Record,
        agent: LegacySettings,
        deadline: Instant,
        guard: &DeliveryGuard,
    ) -> Result<Option<String>, StepError> {
        let stamp = agent.stamp(record);
        if *stamp == Some(EndpointStamp::Cleared) {
            return Ok(None);
        }
        // Only unreleased builds between #3081 and #3086 wrote a Codex Absent stamp without clearing anything; no
        // release did. Released Farhelm records a managed Codex settings write only as Endpoint, so settings found under
        // Absent are the user's own and stay as they are.
        let needs_cleanup = match agent {
            LegacySettings::Claude => stamp.is_some(),
            LegacySettings::Codex => matches!(stamp, Some(EndpointStamp::Endpoint { .. })),
        };
        if needs_cleanup && let Some(target) = transport.provisioning() {
            let (name, subdir, file) = match agent {
                LegacySettings::Claude => ("Claude", ".claude", "settings.json"),
                LegacySettings::Codex => ("Codex", ".codex", "config.toml"),
            };
            if record.home.is_none() {
                match remote_step(
                    deadline,
                    "finding the home folder timed out",
                    self.settings_home(target),
                )
                .await
                {
                    Ok(home) => {
                        self.update_launch_record(row, record, guard, |next| {
                            next.home = Some(home)
                        })
                        .await?;
                    }
                    Err(reason) => {
                        return Ok(Some(cleanup_pending(name, &reason)));
                    }
                }
            }
            let directory = record.home.as_ref().expect("settings home").join(subdir);
            let merge = match agent {
                LegacySettings::Claude => super::agent_endpoints::clear_claude,
                LegacySettings::Codex => super::agent_endpoints::clear_codex,
            };
            if let Err(reason) = remote_step(
                deadline,
                "clearing old settings timed out",
                self.merge_settings(target, &directory, file, false, merge),
            )
            .await
            {
                return Ok(Some(cleanup_pending(name, &reason)));
            }
        }
        self.update_launch_record(row, record, guard, |next| {
            *agent.stamp(next) = Some(EndpointStamp::Cleared);
        })
        .await?;
        Ok(None)
    }

    /// Recover the login home for vendor-owned settings.
    async fn settings_home(&self, target: &ProvisioningTarget) -> Result<PathBuf, String> {
        let backend = self
            .backend
            .as_ref()
            .ok_or("credential delivery is unavailable")?;
        backend
            .host_home(target)
            .await
            .map_err(|error| error.rendered())
    }

    /// Retry a concurrent settings save once with the editor's latest bytes.
    /// The caller records its stamp only after the checked install succeeds
    /// or the merged settings already satisfy the request.
    async fn merge_settings(
        &self,
        target: &ProvisioningTarget,
        directory: &Path,
        file: &str,
        regular_only: bool,
        merge: impl Fn(Option<&[u8]>) -> Result<Option<Vec<u8>>, String>,
    ) -> Result<(), String> {
        let backend = self
            .backend
            .as_ref()
            .ok_or("credential delivery is unavailable")?;
        let path = directory.join(file);
        for attempt in 0..2 {
            let previous = backend
                .read_small_file(target, &path)
                .await
                .map_err(|error| error.rendered())?;
            let Some(bytes) = merge(previous.as_deref())? else {
                return Ok(());
            };
            let expected = previous.as_deref().map(super::backend::hex_sha256);
            backend
                .ensure_directories(
                    target,
                    &[DirectorySpec {
                        path: directory.to_path_buf(),
                        mode: 0o700,
                        shared: true,
                    }],
                )
                .await
                .map_err(|error| {
                    format!(
                        "could not prepare the agent settings folder — {}",
                        error.rendered()
                    )
                })?;
            let temporary =
                path.with_file_name(format!(".{file}.farhelm-tmp-{}", uuid::Uuid::new_v4()));
            match backend
                .install_bytes_checked(
                    target,
                    &bytes,
                    &path,
                    &temporary,
                    0o600,
                    Some(ExpectedSettings {
                        hash: expected.as_deref(),
                        regular_only,
                    }),
                )
                .await
            {
                Err(error)
                    if error.install_refused(super::backend::DESTINATION_CHANGED)
                        && attempt == 0 =>
                {
                    continue;
                }
                // A linked document can already satisfy the seed. Only a
                // required write hits this guard (R-VH8QE). Keep the upload's
                // stderr private even when its exit identifies the cause.
                Err(error)
                    if regular_only && error.install_refused(super::backend::NOT_REGULAR) =>
                {
                    return Err(format!("~/{file} is a symlink or not a regular file"));
                }
                result => {
                    return result.map(|_| ()).map_err(|error| {
                        error.redacted_reason("could not install the agent settings")
                    });
                }
            }
        }
        unreachable!("the second attempt always settles the settings merge")
    }

    /// [`Self::read_bindings`] for a pass that holds `entry`'s serialization
    /// lock, caching what it read as the selection snapshot a replacement
    /// selects hosts by (R-VWMFB).
    ///
    /// The cache is left alone when a host credentials save updated it while
    /// the read was in flight ([`Live::saves`]): the read may predate that
    /// save's commit, and caching it would undo the save's update, which
    /// does not wait for this lock. The pass still delivers what it read; the
    /// save's own pass, queued behind it, then delivers the newer choices.
    /// A failed read caches nothing either.
    async fn read_and_cache(&self, row: &HostRow, entry: &Entry) -> Result<Bindings, String> {
        let saves = entry.live.lock().unwrap().saves;
        let bindings = self.read_bindings(row).await;
        if let Ok(bindings) = &bindings {
            let mut live = entry.live.lock().unwrap();
            if live.saves == saves {
                live.binding = Some((row.clone(), bindings.clone()));
            }
        }
        bindings
    }

    /// Launch admission needs the saved selection even before a connection
    /// exists. It must never resolve a token or start a delivery pass.
    pub(crate) async fn codex_endpoint_configured(&self, row: &HostRow) -> Result<bool, String> {
        if row.kind.credential_source().is_none() {
            return Ok(false);
        }
        Ok(self.read_bindings(row).await?.codex.is_some())
    }

    /// Load only credential selections, without build state or vendor auth:
    /// an environment host's from its recipe, an ordinary SSH host's from its
    /// own `hosts.credentials_json` (NULL selects nothing). The host read
    /// carries the row's identity guard, so a replaced host reads as gone.
    async fn read_bindings(&self, row: &HostRow) -> Result<Bindings, String> {
        match CredentialSource::of(row)? {
            CredentialSource::Recipe => {
                let name = row
                    .environment_binding()
                    .ok_or("the host is not an environment")?
                    .handle
                    .recipe()
                    .to_owned();
                self.store
                    .conn()
                    .call("credential recipe selection", move |conn| {
                        let json: String = conn.query_row(
                            "SELECT spec_json FROM tensorlake_recipes WHERE name = ?1",
                            [name],
                            |row| row.get(0),
                        )?;
                        Ok(serde_json::from_str(&json)?)
                    })
                    .await
                    .map_err(|_| "could not read the host's recipe credential selections".into())
            }
            CredentialSource::Host => {
                let (id, identity) = (row.id, row.entry_uuid.clone());
                let sql = format!(
                    "SELECT credentials_json FROM hosts WHERE id = ?1 AND entry_uuid = ?2 AND {}",
                    CredentialSource::Host.row_guard()
                );
                self.store
                    .conn()
                    .call("host credential selection", move |conn| {
                        let json: Option<Option<String>> = conn
                            .query_row(&sql, params![id, identity], |row| row.get(0))
                            .optional()?;
                        match json {
                            None => anyhow::bail!("host no longer exists"),
                            Some(None) => Ok(Bindings::default()),
                            // Through the column's own schema; a value that
                            // does not decode is an error here (R-KYHFQ).
                            Some(Some(json)) => Ok(serde_json::from_str::<
                                crate::credentials::StoredHostCredentials,
                            >(&json)?
                            .into()),
                        }
                    })
                    .await
                    .map_err(|_| "could not read the host's credential selections".into())
            }
        }
    }

    /// Each catalog read binds a value to its revision. The shared resolver
    /// already keeps secrets transient; warnings discard storage diagnostics.
    /// `owner` names whose selection failed ([`CredentialSource::owner`]).
    async fn resolve_endpoint(
        &self,
        endpoint: Option<StoredEndpoint>,
        agent: &str,
        owner: &str,
    ) -> Result<Slot, String> {
        let Some(endpoint) = endpoint else {
            return Ok(Slot {
                endpoint: None,
                stamp: EndpointStamp::Cleared,
            });
        };
        let name = endpoint.token_credential.clone();
        let resolved = self
            .store
            .resolve_endpoint(endpoint)
            .await
            .map_err(|_| format!("could not resolve {owner} {agent} endpoint credential"))?;
        let credential = name
            .zip(resolved.revision)
            .zip(resolved.incarnation.clone())
            .map(|((name, revision), incarnation)| (name, revision, incarnation));
        Ok(Slot {
            stamp: EndpointStamp::Endpoint {
                base_url: resolved.base_url.clone(),
                credential,
            },
            endpoint: Some(resolved),
        })
    }

    /// Resolve the later GitHub slot only after earlier successful endpoint
    /// writes. Missing retained names remain a warning without undoing them.
    async fn resolve_github(
        &self,
        name: Option<String>,
        owner: &str,
    ) -> Result<GithubSlot, String> {
        Ok(if let Some(name) = name {
            let lookup = name.clone();
            let (token, revision, incarnation) = self
                .store
                .conn()
                .call("resolve GitHub credential", move |conn| {
                    crate::credentials::secret(
                        conn,
                        &lookup,
                        farhelm_proto::credentials::CredentialKind::GithubToken,
                    )?
                    .ok_or_else(|| anyhow::anyhow!("GitHub credential no longer exists"))
                })
                .await
                .map_err(|_| format!("could not resolve {owner} GitHub credential"))?;
            GithubSlot {
                token: Some(token),
                stamp: GithubStamp::Token {
                    name,
                    revision,
                    incarnation,
                },
            }
        } else {
            GithubSlot {
                token: None,
                stamp: GithubStamp::Absent,
            }
        })
    }

    /// Missing state is unknown, not successful absence. Refuse corrupt state
    /// and stale host identities with fixed text rather than leaking JSON or
    /// accepting a relative home for subsequent remote file operations.
    ///
    /// Both kinds of host keep their record in the same column, each guarded
    /// by its own kind's row condition ([`CredentialSource::row_guard`]).
    async fn read_record(&self, row: &HostRow) -> Result<Record, String> {
        let (id, identity) = (row.id, row.entry_uuid.clone());
        let sql = format!(
            "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1 AND entry_uuid = ?2 AND {}",
            CredentialSource::of(row)?.row_guard()
        );
        self.store
            .conn()
            .call("read credential delivery state", move |conn| {
                let json: Option<Option<String>> = conn
                    .query_row(&sql, params![id, identity], |row| row.get(0))
                    .optional()?;
                match json {
                    None => anyhow::bail!("host no longer exists"),
                    Some(None) => Ok(Record::default()),
                    Some(Some(json)) => {
                        let record: Record = serde_json::from_str(&json)?;
                        anyhow::ensure!(
                            record.home.as_ref().is_none_or(|home| home.is_absolute()),
                            "host home is not absolute"
                        );
                        Ok(record)
                    }
                }
            })
            .await
            .map_err(|_| STORAGE.into())
    }

    /// GitHub writes the whole record too. On a failed launch write keep only
    /// committed state and mark the file unknown (R-0FYHC). In particular, a
    /// failed pre-send write must not leave Setup trusting a new Codex stamp.
    async fn update_launch_record(
        &self,
        row: &HostRow,
        record: &mut Record,
        guard: &DeliveryGuard,
        change: impl FnOnce(&mut Record),
    ) -> Result<(), StepError> {
        let mut next = record.clone();
        change(&mut next);
        self.write_record(row, &next, guard.clone())
            .await
            .inspect_err(|_| {
                record.claude_environment = None;
            })?;
        *record = next;
        Ok(())
    }

    /// The blocking closure survives cancellation, so it owns a reference to
    /// the guard until SQLite returns (R-MPQRS). A failed statement leaves
    /// the other slot free to try. A missing row ends the pass even when the
    /// next slot is unknown and would send without another guarded update.
    async fn write_record(
        &self,
        row: &HostRow,
        record: &Record,
        guard: DeliveryGuard,
    ) -> Result<(), StepError> {
        let (id, identity) = (row.id, row.entry_uuid.clone());
        let json = serde_json::to_string(record).map_err(|_| StepError::Storage)?;
        let sql = format!(
            "UPDATE hosts SET tensorlake_credential_delivery = ?3 WHERE id = ?1 AND entry_uuid = ?2 AND {}",
            CredentialSource::of(row)?.row_guard()
        );
        let updated = self
            .store
            .conn()
            .call("record credential delivery", move |conn| {
                let _guard = guard;
                Ok(conn.execute(&sql, params![id, identity, json])?)
            })
            .await
            .map_err(|_| StepError::Storage)?;
        if updated == 1 {
            Ok(())
        } else {
            Err(StepError::Gone)
        }
    }
}
