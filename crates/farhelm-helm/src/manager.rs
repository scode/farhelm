//! The helm connection manager: one connection actor per registry host
//! (PLAN_M6.md item 4).
//!
//! M1's helm held exactly one `SupervisorClient`, chosen by argv, with no
//! reconnection and no notion of a host beyond "the one we dialed". The
//! transport implementations now live in `transport.rs`; this module
//! generalizes their ownership: every row in the registry — the reserved
//! local row included — gets an independent actor owning its own
//! transport connection, its own reconnect state machine, and its own slice
//! of the session cache. Everything a host's CONNECTION can be is one of
//! the six [`HostState`] variants PLAN_M6.md item 4 fixes (plus
//! [`HostState::Retired`], which describes this side rather than the host),
//! and every transition between them is logged, because R-8E8QE requires
//! per-host connection state to be *always visible* and its reconnection
//! trail to be *available* (R-X0VQ2).
//!
//! ## Why `manager.rs` and not `hosts.rs`
//!
//! [`crate::store`] already owns the vocabulary of a *host* — `HostRow`,
//! `HostId`, `HostKind`, the registry table itself. A second module named
//! for the same noun would leave a reader guessing which of the two owns,
//! say, "what is this host's identity" (the store: it is the durable
//! record) versus "what is this host doing right now" (here: it is
//! runtime). PLAN_M6.md item 4 names the thing being built — the helm
//! *connection manager* — and naming the module after the mechanism rather
//! than the noun keeps that split legible from the file list alone.
//!
//! ## Who consumes this
//!
//! The serving path, entirely (PLAN_M6.md item 5). `AppState` holds one of
//! these beside the store and answers every request through it, so the
//! public surface here IS the helm's own vocabulary for a fleet:
//! [`ConnectionManager::snapshots`] is what `/api/hosts` renders and what
//! the merged session list tags its rows from,
//! [`ConnectionManager::status`] is how a session operation finds its
//! host's live connection (or learns why there is none),
//! [`ConnectionManager::sync_registry`] is what every host add, edit, and
//! remove calls to make its change take, and
//! [`ConnectionManager::adopt`]/[`ConnectionManager::retry_now`] are the
//! two user decisions REST exposes as verbs.
//!
//! ## The shape of an actor
//!
//! One task per host, looping forever over the same three questions:
//! should this entry connect at all (duplicate/mismatch freezes say no),
//! can it connect (the backoff-then-re-probe ladder), and — once connected
//! — keeping its cache fresh until the connection dies. An actor is the
//! only thing that OPENS or drives that host's connection, and the only
//! thing that writes its cache in the ordinary course of events, which is
//! what makes a flapping host's behavior a local property rather than
//! something that has to be reasoned about against every other host at
//! once. Two user decisions reach in from outside and are worth naming
//! rather than leaving as exceptions to an over-broad claim:
//! [`ConnectionManager::adopt`] purges a host's cache rows through the
//! store, and [`ConnectionManager::sync_registry`] retires an actor's
//! published connection when the row it was dialing is edited. Both are
//! transactional or lock-held at the point they happen, and both hand the
//! actor back the work of reconnecting.
//!
//! Actors are cancel-driven: [`ConnectionManager::shutdown`] and a host's
//! removal both abort the task outright. That is safe because every piece
//! of state an actor mutates outside its own memory is a single
//! transactional [`HelmStore`] call — an abort can lose the fact that a
//! refresh was in flight, never leave one half-applied.

pub use crate::feed::FleetEvents;
use crate::ssh::startup_banner::StartupBannerError;
pub use crate::transport::{
    HostTransport, LocalSupervisorNotRunning, SystemTransport, TransportConnection, TransportPair,
};
use crate::transport::{ProcessRoute, SshDiagnostics, SshExit, SshObservation, SshSnapshot};
pub use crate::ui_channel::UiSeat;

pub(crate) mod activity;

use crate::client::{SessionListing, SupervisorClient, SupervisorError, SupervisorTransportError};
use crate::diagnostic::{CommandFailure, display_line, display_lines};
use crate::environment::{
    AskAgain, ConnectedResources, EnvironmentBinding, EnvironmentStatus, ProviderHandle, Providers,
    StatusUnanswered,
};
use crate::session_cache::{creation_order, eviction_victim, merge_cached_session};
use crate::store::{
    DialedAs, FirstContactOutcome, HelmStore, HostId, HostKind, HostRow, HostStoreError,
    KnownManager, SessionKey,
};
use anyhow::Context as _;
use farhelm_proto::io::VersionSkew;
use farhelm_proto::ui_channel::{ConnectionFailure, RetryProbe};
use farhelm_proto::{ErrorKind, SESSIONS_CHANGED_MIN_GAP, SessionInfo, WhenStatusUnanswered};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;
use tracing::{Instrument, debug, info, info_span, warn};

// ---- Cadences -------------------------------------------------------
//
// The user's settled answer for M6 was "snappy" (PLAN_M6.md item 4, user
// decision 2026-08-04), and every number below is a consequence of one
// requirement: a host that comes back must be noticed within about a
// minute of returning, without a healthy fleet paying for that in constant
// polling. These are implementation choices rather than product promises —
// R-HJNNB owns the CONTRACT (bounded retries, then
// periodic re-probing, phase visible) and says nothing about the values —
// so they are recorded in R-542A7 (`crates/farhelm-helm/src/manager/INTERNALS.md`) alongside
// the rest of the helm's settled internals.

/// The active-retry ladder: how long to wait BEFORE each retry, after the
/// immediate first attempt.
///
/// Six delays summing to sixty seconds, so the active window is `1 + 6`
/// attempts spread over about a minute (t = 0, 1, 3, 7, 15, 30, 60
/// seconds). The early entries are what make a momentary blip — an ssh
/// ControlMaster expiring, a supervisor restarted by hand — recover in
/// about a second rather than at the re-probe cadence; the doubling is
/// what keeps a host that is genuinely gone from being hammered for the
/// whole minute.
///
/// Deliberately a list rather than a base-and-multiplier: the tail is
/// hand-capped (15, 30 — not 16, 32) so the ladder lands on a round minute,
/// and a reader comparing this against PLAN_M6.md's prose should see the
/// same six numbers, not have to evaluate a formula to check.
pub const CONNECT_BACKOFF: [Duration; 6] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(15),
    Duration::from_secs(30),
];

/// How often an unreachable, version-skewed, or duplicate host is
/// re-probed once its active-retry window is spent — forever, never
/// escalating to a give-up.
///
/// Forty-five seconds is the "within about a minute" promise made
/// affordable: worst case a returning host waits one full period, which
/// stacked on the active window's tail still lands inside the minute a
/// user was told to expect, while a fleet of down hosts costs a little over
/// one connection attempt per host per minute.
///
/// The same cadence also re-probes a version-skewed host, because the fix
/// is a binary upgrade on the host, which the helm cannot observe any other
/// way — so an upgraded host resurfaces by itself, alone, with no user
/// action (PLAN_M6.md item 4). Duplicate entries do not ride it: like an
/// identity mismatch, a duplicate waits for the user (see
/// [`HostState::Duplicate`]).
pub const REPROBE_INTERVAL: Duration = Duration::from_secs(45);

/// How often a CONNECTED host's session list is drained into the cache when
/// nothing asked for it sooner: the BACKSTOP poll.
///
/// On receipt of `ControlMsg::SessionsChanged` (R-7P9NS),
/// `HostActor::serve` refreshes that host at once, at most once per
/// `SESSIONS_CHANGED_MIN_GAP`. The poll catches missing or delayed hints
/// (R-9HWHF). Thirty seconds is the maintainer's choice for that role (2026-11-26):
/// each poll re-reads and re-decodes the host's whole session list, which at
/// fleet scale was a large share of an idle helm's CPU
/// (`lore/2026-11-26-desktop-idle-cpu.md`).
///
/// It was three seconds, matched to the old Dioxus GUI's own poll, while a
/// dropped hint was only caught by it. Three things that rode on that
/// cadence keep their own schedule now: a waiting session's ntfy alert,
/// whose confirming reading after its settling time gets a refresh of its
/// own ([`crate::ntfy::Policy::next_deadline_after`]); a failed refresh that
/// left a hint unanswered, retried after [`FAILED_HINT_RETRY`]; and the
/// waiting baseline taken by the first listing after waiting alerts are
/// switched on, taken at once by [`ConnectionManager::refresh_all_now`]. One
/// accepted consequence: a connected supervisor that stops answering is caught by
/// [`REFRESH_TIMEOUT`] only when a refresh runs, so on a quiet host that
/// takes up to about a minute instead of about half of one.
pub const REFRESH_INTERVAL: Duration = Duration::from_secs(30);

/// How soon a refresh that FAILED while a hint was waiting for it is tried
/// again, instead of at the next backstop poll.
///
/// The old three-second poll cadence, kept for exactly this case: a hint
/// says the window may be stale, and a transient failure (a slow reply, a
/// hiccup on the link) should not leave it stale for a whole
/// [`REFRESH_INTERVAL`]. The same pace retries a refresh that failed at a
/// waiting session's ntfy alert deadline. A host that keeps failing is retried
/// no faster than this, or than fresh hints arrive, which is what keeps it
/// from spinning. A host whose refreshes keep failing stays on this pace for
/// as long as a hint or a waiting spell is pending (a failed refresh observes
/// nothing, so it cannot end the spell, and the policy drops its spells
/// only once a refresh has observed waiting alerts off); a host that reports
/// a seal, for one, fails every refresh, so once it has hinted it
/// stays here. That costs no more than the old poll.
pub const FAILED_HINT_RETRY: Duration = Duration::from_secs(3);

/// How long ONE connection attempt may take, including transport, hello,
/// identity recording and the browser-link acknowledgement, before it fails.
///
/// Without a bound here the whole ladder can be parked by a transport that
/// accepts a connection and then says nothing: ssh to a host whose network
/// blackholes after the TCP handshake, a wedged remote proxy, a supervisor
/// stuck before its own hello. The retry ladder's timing promise (a host
/// that comes back is noticed within about a minute) is not a promise the
/// code can keep if a single attempt can outlive the entire window.
///
/// Twenty seconds is chosen against the slowest LEGITIMATE attempt: a cold
/// ssh connection doing full key exchange and authentication over a bad
/// link, plus the remote proxy dialing its own supervisor socket. Anything
/// slower than that is indistinguishable from stuck, and treating it as a
/// failed attempt costs only a retry — expiry is an ordinary failure, so
/// the ladder and the re-probe cadence carry on exactly as they would for a
/// refused connection.
pub const CONNECT_ATTEMPT_TIMEOUT: Duration = Duration::from_secs(20);

/// How long one cache refresh may take before the CONNECTION is torn down.
///
/// A connected host that stops answering `ListSessions` — without closing
/// the connection, so nothing EOFs — would otherwise park `serve` forever:
/// no refresh completes, no loss is detected, and the host reads as
/// healthily connected while it answers nothing. Expiry drops the
/// connection so the actor re-enters its normal loss handling, where a
/// genuinely wedged peer at least surfaces as unreachable.
///
/// Independent of [`REFRESH_INTERVAL`] (refreshes run one after another) and
/// larger than [`CONNECT_ATTEMPT_TIMEOUT`]: a refresh's one request has the
/// supervisor build its whole session list before it can answer (see
/// [`drain_sessions`]). Thirty seconds is well past any plausible honest
/// reply while still bounded by something a user would notice.
pub const REFRESH_TIMEOUT: Duration = Duration::from_secs(30);

/// The cadences an actor runs on and the deadlines it holds a peer to,
/// injectable so tests do not have to wait out production timescales.
///
/// Two kinds of number, and the distinction matters when picking values
/// for a test: the CADENCES say how often this side acts, and shortening
/// one only makes a test faster; the DEADLINES
/// ([`Self::attempt_timeout`], [`Self::refresh_timeout`]) say how long a
/// peer may say nothing before it is treated as broken, and shortening one
/// can turn a merely slow host into a failing one. Tests against real
/// processes therefore shorten the cadences and leave the deadlines alone.
///
/// The repo's established discipline for time in tests is tokio's virtual
/// clock (`#[tokio::test(start_paused = true)]` plus `tokio::time::advance`
/// — see `farhelm-supervisor`'s connection and terminal tests), and the
/// state-machine tests below use exactly that AGAINST THE PRODUCTION
/// VALUES: a paused clock makes asserting "the fourth retry happens at
/// t=7s, not t=6s" free and exact, so the real ladder is what gets pinned
/// rather than a test-only stand-in for it.
///
/// This struct exists for the OTHER kind of test — the ones driving real
/// ssh and real unix sockets, where a real supervisor process and a real
/// scheduler are in the loop and the virtual clock is therefore
/// unavailable. Those need a short re-probe so that a legitimately slow
/// startup does not read as a hang, and they say so explicitly here rather
/// than sleeping through a production forty-five seconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cadence {
    /// Waits before each active retry; see [`CONNECT_BACKOFF`]. An empty
    /// ladder is legal and means "one attempt, then straight to
    /// re-probing".
    pub connect_backoff: Vec<Duration>,
    /// See [`REPROBE_INTERVAL`].
    pub reprobe: Duration,
    /// See [`REFRESH_INTERVAL`].
    pub refresh: Duration,
    /// See [`CONNECT_ATTEMPT_TIMEOUT`].
    pub attempt_timeout: Duration,
    /// See [`REFRESH_TIMEOUT`].
    pub refresh_timeout: Duration,
}

impl Default for Cadence {
    fn default() -> Self {
        Cadence {
            connect_backoff: CONNECT_BACKOFF.to_vec(),
            reprobe: REPROBE_INTERVAL,
            refresh: REFRESH_INTERVAL,
            attempt_timeout: CONNECT_ATTEMPT_TIMEOUT,
            refresh_timeout: REFRESH_TIMEOUT,
        }
    }
}

// ---- The connection-state taxonomy ----------------------------------

/// Why a host is unreachable, to the extent this side can tell.
///
/// Distinguish the failures with specific remedies. For everything else
/// the user has the transport's own error text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnreachableCause {
    /// The reserved local row's supervisor is not running: nothing is
    /// listening on the unix socket in the helm's own state directory.
    ///
    /// Keep the local remedy (R-8E43S) distinct from remote recovery.
    LocalSupervisorNotRunning,
    /// Direct SSH reached the host but found Farhelm stopped, missing or
    /// not executable. Only entries Update accepts get this cause, so a
    /// caller can recommend it without guessing from the error text.
    RemoteSupervisorStopped,
    /// Anything else: ssh refused, the host is down, the remote proxy
    /// exited, DNS failed. Undifferentiated on purpose — the error string
    /// beside it is more informative than any classification this side
    /// could invent, and ssh's own stderr reaches the operator directly.
    TransportFailure,
}

/// What one refresh means for the CONNECTION, as distinct from what it
/// means for the cache.
///
/// The two are usually independent — a failed refresh is emphatically not a
/// lost connection, which is why [`RefreshHealth`] lives inside
/// [`HostState::Connected`] — but two failures are also verdicts on the
/// connection itself: a peer that stopped answering at all, and a write
/// refused because this connection's identity is no longer the row's.
/// Continuing to serve on either would mean a host that reads as connected
/// while every refresh it makes is doomed identically.
struct RefreshStep {
    /// How this refresh itself went, which also paces retries. `serve` does
    /// not publish an `Ok` when `discarded` is set.
    health: RefreshHealth,
    /// Fresh raw readings from an accepted list, never durable retained status.
    /// None means this refresh added no evidence for the alert policy.
    alert_observations: Option<Vec<crate::ntfy::Observation>>,
    /// `Some(reason)` tears the connection down and re-enters the connect
    /// path; the reason is log text, not a state (the state the user sees
    /// is whatever the reconnection produces).
    end_connection: Option<&'static str>,
    /// What this refresh means for an identity-less host's in-memory list
    /// (see [`LiveSessions`]). Always [`LiveSessions::Clear`] for a host
    /// that has an identity: its sessions live in helm.db, and a second
    /// in-memory copy would be a second answer to the same question.
    live: LiveSessions,
    /// Whether the supervisor's reply hit its cap, or `None` for a refresh
    /// that produced no reply to say. See [`ActorStatus::list_truncated`].
    truncated: Option<bool>,
    /// Whether this refresh's committed cache write actually CHANGED a row
    /// — the invalidation feed's changed-only rule, carried out of the
    /// store's own transaction rather than guessed at here.
    ///
    /// False for every refresh that failed, was skipped, or wrote a row set
    /// identical to what was already there, which in a settled fleet is
    /// nearly all of them: a bump per refresh would make the UI channel
    /// re-run every pushed read on every refresh of every host. The in-memory
    /// (identity-less) path publishes through
    /// [`HostActor::publish_refresh`]'s value comparison instead — its
    /// "cache" IS the published status — so this stays false there.
    cache_changed: bool,
    /// Whether this refresh's drain was thrown away because a seeded write
    /// (a create, rename, delete, or another seed; see
    /// [`ActorHandle::seed_epoch`]) landed while it was in flight. Such a
    /// refresh answers nothing: a pending change hint it was meant to serve
    /// is still pending, and `serve` refreshes again as soon as the hint
    /// pacing allows rather than leaving it to the backstop poll.
    discarded: bool,
}

/// What a refresh does to the in-memory session list a connected host
/// serves from when it has no identity to bind a cache write to.
///
/// The three cases mirror the cache's own rules exactly, which is the
/// point: an identity-less host must behave like every other connected host
/// from the outside, differing only in where its rows are kept.
enum LiveSessions {
    /// Leave whatever is published alone — a FAILED refresh keeps the
    /// previous list, for the same reason a failed refresh keeps the
    /// previous cache: "what did this host have, last we knew" is the
    /// question, and clearing it on failure destroys the answer exactly
    /// when it becomes the only one available.
    Retain,
    /// This host has no identity and just drained cleanly; serve this.
    Set(Vec<crate::store::CachedRow>),
    /// This host's sessions are in helm.db (or it is not connected at all),
    /// so nothing is retained here.
    Clear,
}

/// How a connected host's most recent cache refresh went.
///
/// Lives inside [`HostState::Connected`] rather than beside it because a
/// failed refresh does NOT disconnect the host: the connection is fine,
/// one list walk was not. Collapsing the two would make a host that is
/// answering perfectly well look unreachable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefreshHealth {
    /// Connected, but the helm has not kept any refresh of this connection yet.
    Pending,
    /// The last refresh the helm kept drained cleanly. One it discarded
    /// (see [`RefreshStep::discarded`]) says nothing here, since the list it
    /// brought was not recorded (R-7TRZ7).
    ///
    /// "Drained", not "cached": a host with no identity to bind a cache
    /// write to reaches this variant too, having listed its sessions live
    /// and written nothing (see [`HostState::Connected`]'s `identity`).
    /// The count below is real either way — it is what the walk returned —
    /// but it is not a claim that this host's cache slice now holds that
    /// many rows.
    Ok {
        /// How many sessions the walk returned in total, across pages.
        sessions: usize,
    },
    /// A refresh failed, and the helm has kept none since; the PREVIOUS cache
    /// is still in place. See [`HostActor::refresh_once`] for why nothing is
    /// wiped on failure.
    Failed { error: String },
}

pub use farhelm_proto::ui_channel::ConnectionStage;

/// Name the evidence available when an attempt stops, without guessing what SSH did.
///
/// Spawning SSH does not establish a login or a remote socket connection. Older
/// remotes cannot report that boundary, so that stage deliberately remains hedged.
/// A free function because [`ConnectionStage`] is a wire type now defined in
/// `farhelm_proto`, and this wording is the manager's, not the wire's.
fn stage_failure_context(stage: ConnectionStage) -> &'static str {
    match stage {
        ConnectionStage::WaitingToConnect => "waiting to start a connection attempt",
        ConnectionStage::ConnectingToHost => {
            "connecting or logging in to the host, or Farhelm there is too old to report its progress"
        }
        ConnectionStage::WaitingForSignIn => "waiting for your SSH sign-in answer",
        ConnectionStage::ConnectingToSupervisor => "connecting to the local supervisor",
        ConnectionStage::WaitingForHello => {
            "the supervisor accepted the connection but did not finish answering the hello"
        }
        ConnectionStage::SettingUp => {
            "the supervisor answered, but the connection did not finish setting up (recording its identity or setting up browser links)"
        }
    }
}

/// Everything a registry entry's connection can be, and nothing else —
/// the taxonomy PLAN_M6.md item 4 fixes — plus one variant that is about
/// this side instead ([`Self::Retired`], whose own docs say why it is here
/// rather than absent).
///
/// The six connection variants are not a status enum bolted onto a
/// connection; they
/// ARE the connection's state machine, and three of them (`VersionSkew`,
/// `IdentityMismatch`, `Duplicate`) exist specifically because collapsing
/// them into "unreachable" would destroy the only information that makes
/// the situation fixable. R-0GZCQ's rule that errors be *actionable*, not
/// merely diagnostic, is what forces each of those three to carry its own
/// evidence rather than a shared error string.
///
/// Each variant's own docs give the transition rules INTO and OUT OF it;
/// [`HostActor::run`] is the one place that performs them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostState {
    /// SSH asked a question and the attempt ended. Only a retry or a registry change (such as an edit of the
    /// host's connection settings) dials again (R-MX1T3). Helm startup does not: the freeze is persisted on the
    /// host's row ([`HostRow::sign_in_needed`]), so a restarted helm starts the host here without dialing rather
    /// than asking again at every launch.
    SignInNeeded,
    /// Inside the active-retry window: attempts are being made right now,
    /// on the [`Cadence::connect_backoff`] ladder.
    ///
    /// Entered at startup, after any connection loss, and whenever a
    /// freeze is resolved. Left for `Connected` after hello and setup succeed, for
    /// one of the three refusal states when the hello is answered but
    /// refused, or for `Unreachable` once the ladder is spent.
    Connecting {
        /// 0 for the immediate first attempt, then 1.. for each ladder
        /// step — the number the diagnostic trail reports and the UI's
        /// "retrying" phase can render progress from.
        attempt: u32,
        /// Current attempt evidence, or an explicit wait between attempts. This never
        /// carries the finished attempt's stage forward into a retry's backoff.
        stage: ConnectionStage,
        /// Why the previous attempt failed; `None` before the first one
        /// has been made.
        last_error: Option<String>,
    },
    /// The active window is spent and background re-probing has taken
    /// over, at [`Cadence::reprobe`], forever.
    ///
    /// R-HJNNB's "a host that comes back overnight reappears without user
    /// action" is this state: there is no terminal give-up, and no user
    /// action is required to leave it.
    Unreachable {
        cause: UnreachableCause,
        /// The last connection failure verbatim, including the ssh or
        /// socket-level context that names the actual problem.
        last_error: String,
    },
    /// A hello succeeded and its identity question was settled. The host's
    /// sessions refresh on [`Cadence::refresh`] until the connection dies.
    Connected {
        /// The identity this host reported, as now recorded. `None` only
        /// for a supervisor that reported none at all (see
        /// [`crate::client::PeerHello`]) — a host in that state serves
        /// live but writes NO cache, because the cache's identity binding
        /// has nothing to bind to.
        identity: Option<String>,
        /// The supervisor's build version from its hello — the value that
        /// makes "which side is old" answerable in a support conversation.
        build_version: String,
        last_refresh: RefreshHealth,
    },
    /// The hello was answered and REFUSED: the peer speaks a protocol
    /// version this helm cannot talk to.
    ///
    /// A state of its own, never folded into `Unreachable`, because the
    /// two call for opposite responses — waiting does not fix skew, and
    /// upgrading a binary does not fix an unplugged network cable. Carries
    /// both versions (so the user can see WHICH side is behind) and the
    /// remediation text (so R-7H7DZ's actionable-error rule is satisfied
    /// by the state itself rather than by whatever prose a renderer
    /// improvises). Re-probed on [`Cadence::reprobe`], so an upgraded host
    /// resurfaces on its own with no user action here.
    VersionSkew {
        peer_protocol: u32,
        peer_build: String,
        our_protocol: u32,
        our_build: String,
        /// What the user should actually do. Held as data rather than
        /// derived at render time so every surface — REST body, log line,
        /// UI chip — says the same thing.
        remediation: String,
        /// Who this helm knows to manage the host: the owner this refusal
        /// reported, or else what the host's row remembers (R-F3K7T).
        ///
        /// Part of the state, like the flag below, so that a retarget or an
        /// adoption, which replaces the state, takes it away too, and so
        /// that an automatic update judges one published answer rather than
        /// this one beside a row read later (R-39HEM).
        known_manager: Option<KnownManager>,
        /// The host reported an identity other than the recorded one, or one
        /// where none is recorded. Nothing confirms it across protocol
        /// versions, so it only keeps automatic updates away (R-NEN0F).
        identity_unexpected: bool,
    },
    /// FROZEN: the destination answered with an identity that is not the
    /// one on record for this entry.
    ///
    /// Nothing is connected and nothing is written (the store's
    /// first-contact API refuses the write itself — see
    /// [`HelmStore::record_first_contact`]), because R-NEN0F forbids
    /// silently merging two installs. The ONLY exits are user decisions:
    /// [`ConnectionManager::adopt`] (accept the new identity, purging the
    /// old one's cache) or fixing the destination and calling
    /// [`ConnectionManager::retry_now`]. Deliberately NOT re-probed: a
    /// timer cannot resolve a question only a human can answer, and
    /// re-probing would churn the log with a decision nobody made.
    IdentityMismatch {
        /// The identity this registry row already holds.
        recorded: String,
        /// The identity the destination just reported.
        reported: String,
    },
    /// The supervisor recognizes this installation but is managed by a
    /// different Farhelm. Only explicit Take over can change its owner.
    OwnedElsewhere {
        host_identity: String,
        owner: farhelm_proto::HelmOwnerRefusal,
        /// When Retry first found the environment suspending (Unix ms).
        /// Keep the observation beside the refusal for R-QPEP8 and R-Y79SG.
        /// This helm waits for another user action before checking again.
        suspending_observed_at: Option<i64>,
    },
    /// FROZEN: the destination answered without an identity at all, while
    /// this entry has one on record.
    ///
    /// Distinct from [`Self::IdentityMismatch`] because the remedy is
    /// different, and offering the wrong one would be worse than offering
    /// none: there is nothing to ADOPT here, since no new identity was
    /// presented. Something is answering that will not say who it is, and
    /// this helm has a cache written under a name it can no longer confirm
    /// belongs to whatever is there — connecting anyway would merge two
    /// installs through an unverified peer, which is the silent merge
    /// R-NEN0F forbids arriving by the one door the mismatch check cannot
    /// see through.
    ///
    /// Nothing is connected and nothing is written. The recorded identity's
    /// cache stays and serves STALE like any other non-connected host's,
    /// which is the honest reading: it is still the last thing this helm
    /// actually verified.
    ///
    /// Re-probed on [`Cadence::reprobe`], unlike `IdentityMismatch`. The
    /// difference is not arbitrary: a mismatch asks a question only a human
    /// can answer, so a timer would churn the log over a decision nobody
    /// made — whereas here there is no decision available at all, so waiting
    /// for the host to start reporting its identity again is the ONLY
    /// remedy this side has, and re-probing is how it is noticed. The
    /// user's alternatives — retarget the entry, or remove it — take effect
    /// through their own paths.
    IdentityUnverified {
        /// The identity this registry row holds, which the peer would not
        /// confirm.
        recorded: String,
    },
    /// This entry reaches an identity that ANOTHER registry entry already
    /// holds — two rows, one machine.
    ///
    /// Connects nothing (R-JWFRY: Farhelm never connects two entries to one
    /// machine and never resolves this on its own), so the machine is
    /// reached only through `twin`, while this entry stays visible with a
    /// message that names `twin` and a way out where there is a safe one.
    ///
    /// Entered on the STORE's answer, not on a check this side made first:
    /// the identity claim is resolved inside the same transaction that
    /// would have recorded it (see [`HelmStore::record_first_contact`]), so
    /// two entries racing one host cannot both believe they won.
    ///
    /// Frozen with NO timer, like [`Self::IdentityMismatch`]: nothing
    /// re-checks the registry on its own. A Retry, an edit of this entry
    /// (see [`ConnectionManager::sync_registry`]), or a helm restart starts
    /// a fresh attempt, which the store answers again; once the twin is
    /// removed or retargeted, that attempt connects. An earlier version
    /// re-read the registry every [`Cadence::reprobe`] to resolve the
    /// collision unaided, which cost its own race handling for a rare case
    /// whose remedy is a deliberate user action anyway.
    ///
    /// "Connects nothing" is precise about one boundary worth stating: an
    /// identity is only knowable from a hello, so discovering the
    /// collision costs exactly one connection, which is then dropped
    /// immediately and never reopened while this state holds. The same is
    /// true of [`Self::IdentityMismatch`]. There is no way to learn who is
    /// at the other end without asking.
    Duplicate {
        /// The registry row that already owns this identity.
        twin: HostId,
        /// The shared identity, so a renderer can name the collision
        /// without a second lookup.
        identity: String,
    },
    /// Exactly one timestamp (Unix ms) is present (R-43KJ4). A Farhelm request holds
    /// the actor and sets `requested_at`. An actor that finds a suspension
    /// underway sets `observed_at` on first sight and keeps checking.
    /// Neither time says when compute stopped or who started an observed pause.
    /// `starting` distinguishes starting a stopped container from resuming
    /// paused processes.
    EnvironmentChanging {
        direction: farhelm_proto::LifecycleDirection,
        requested_at: Option<i64>,
        observed_at: Option<i64>,
        starting: bool,
    },
    /// The provider reports a stopped resource, distinct from suspended live
    /// processes. Where provider policy allows one automatic start, it runs
    /// at once, or at a later status check while another operation holds the
    /// host. Unanswered reads never re-arm a failed attempt.
    Stopped { start_failed: Option<String> },
    /// The provider reports suspended processes or a failed resume. Nothing
    /// is dialed: a paused container blocks exec, and a suspended Tensorlake
    /// sandbox refuses a new gateway channel or hangs an old one.
    ///
    /// Entered from any attempt whose status check before the dial gets that
    /// answer (see [`crate::environment::EnvironmentProvider`]), whoever suspended the sandbox:
    /// the user, Tensorlake's idle timeout, or the `tl` CLI. Entering it also
    /// closes the host's shared ssh connections. Re-probed on
    /// [`Cadence::reprobe`], one status call each time and no dial, so a
    /// sandbox resumed outside Farhelm comes back on its own; Farhelm never
    /// resumes one by itself.
    /// The lifecycle path publishes this under its hold once the provider
    /// confirms suspension and the host row records any attribution.
    Suspended {
        /// Observation time (Unix ms) for the "noticed" wording. Re-probes
        /// reuse it while the actor still shows Suspended and has seen no
        /// newer Running evidence. A probe that rediscovers the same pause
        /// after an unreachable state can give it a new time.
        observed_at: i64,
        /// The host list uses the actor's pair so a stale registry read cannot
        /// put a retired cause back on a later suspension. None means the
        /// actor only observed the suspension.
        suspension: Option<crate::store::EnvironmentSuspension>,
        /// Tensorlake's diagnosis when the sandbox's status is
        /// `resume_failed`; `None` for an ordinary suspension.
        resume_failed: Option<String>,
    },
    /// This entry has no actor any more: the task that owned its
    /// connection finished, and nothing here will attempt anything until
    /// the next [`ConnectionManager::sync_registry`] gives it a new one.
    ///
    /// Not a connection state like the six above — it describes THIS SIDE,
    /// not the host — and it exists because the alternative is a lie that
    /// never expires. An actor's last published status stays registered
    /// after the actor is gone, so a task that panicked mid-connection
    /// would leave the entry reading `Connected`, with a live-looking
    /// client, forever: every session operation routed there would fail in
    /// a way the hosts list flatly contradicts. Publishing this instead
    /// costs the same operation an honest refusal.
    ///
    /// Reached two ways, and `reason` is what tells them apart: an actor
    /// that RETIRED itself (its registry row was removed out from under it)
    /// and one that PANICKED. Neither is re-probed — an actor is not
    /// something a timer can restart — but both are visible, which is the
    /// whole point.
    Retired { reason: String },
    /// The host's disposable machine (a sandbox or container) is being
    /// destroyed, or its destruction failed (`failure`, the provider's
    /// reason). Published through [`ConnectionManager::hold_connection`] by
    /// every removal that deletes a machine, so nothing is routed to the host
    /// and no dial runs while it lasts.
    ///
    /// A failed destruction releases the hold like any other, and the actor
    /// reconnects. For most machine-deleting removals that replaces this
    /// state. When the machine's supervisor is sealed (R-9WKD8), the failure stays shown anyway:
    /// the actor reconnects to the sealed supervisor and keeps listing it,
    /// but the manager's in-memory seal record (`ConnectionManager::sealed`)
    /// makes `status` and `snapshots` report this state, with the failure
    /// and no client, until a later removal (Retry, or Delete in Hosts)
    /// destroys the machine.
    Deleting { failure: Option<String> },
}

impl HostState {
    /// A short, stable label for this state's PHASE — what the diagnostic
    /// trail logs on a transition and what agent host listings report.
    ///
    /// Stable across changes to a variant's payload on purpose: a refresh
    /// failure or a further retry within the same phase must not read as a
    /// phase change, in the log or anywhere else. [`HostActor::set_state`]
    /// is what relies on that to keep the transition trail meaningful
    /// rather than one line per refresh tick.
    pub fn phase(&self) -> &'static str {
        match self {
            HostState::Connecting { .. } => "connecting",
            HostState::SignInNeeded => "sign-in-needed",
            HostState::Unreachable { .. } => "unreachable-reprobing",
            HostState::Connected { .. } => "connected",
            HostState::VersionSkew { .. } => "version-skew",
            HostState::IdentityMismatch { .. } => "identity-mismatch",
            HostState::OwnedElsewhere { .. } => "owned-elsewhere",
            HostState::IdentityUnverified { .. } => "identity-unverified",
            HostState::Duplicate { .. } => "duplicate",
            HostState::EnvironmentChanging { .. } => "environment-changing",
            HostState::Stopped { .. } => "stopped",
            HostState::Suspended { .. } => "suspended",
            HostState::Retired { .. } => "retired",
            HostState::Deleting { .. } => "deleting",
        }
    }

    /// Whether a session operation may be routed to this host right now.
    ///
    /// `crate::route_session` refuses operations against any non-connected
    /// host with the host's state named in the error (PLAN_M6.md item 5):
    /// unreachable is not special, it is just the common case. Expressed
    /// here, once, so that adding a seventh state cannot silently become
    /// "routable by default" at some call site that forgot about it — and so
    /// the merged list's `stale` flag and the routing decision cannot drift
    /// apart, since both are this one predicate.
    pub fn is_connected(&self) -> bool {
        matches!(self, HostState::Connected { .. })
    }
}

/// One host's registry facts plus its live state, as
/// [`ConnectionManager::snapshots`] hands them out.
///
/// The registry fields are copied into the snapshot rather than left for a
/// caller to re-read from the store, because the pair has to be coherent:
/// a hosts list that showed a freshly-edited destination beside the state
/// of the connection to the OLD one would be worse than either alone.
///
/// That coherence is upheld at the one place it could be broken, and only
/// because it is upheld there: [`ConnectionManager::sync_registry`] swaps
/// the row and publishes the row's new, non-connected state inside a single
/// hold of the actor map's lock — the same lock every snapshot is taken
/// under — and the actor whose connection is being retired publishes
/// nothing further about it (see [`HostActor::serve`]). Without both
/// halves, the window between "the edit landed" and "the actor noticed" is
/// exactly a window in which this type lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostSnapshot {
    pub id: HostId,
    /// The latest pre-dial check or confirmed lifecycle hold. An unanswered
    /// check replaces any earlier answer with `None`, even during a dial
    /// that still shows the previous connection phase.
    pub(crate) environment_status: Option<EnvironmentStatus>,
    /// The exact saved machine the latest check found missing. The hosts
    /// listing reads the registry separately and must match the two before
    /// offering advice (R-ER9V6).
    pub(crate) missing_resource: Option<Arc<ProviderHandle>>,
    /// Stable entry identity from the same registry row as this snapshot's state.
    /// It survives connection replacement and never comes from the supervisor.
    pub entry_uuid: String,
    /// The latest SSH Remove or confirmed Forget, once its reply deadline passed.
    pub(crate) removal_outcome: Option<farhelm_proto::ui_channel::RemovalOutcome>,
    pub kind: HostKind,
    /// The captured registry row's resource-lifecycle owner. Owned sandboxes
    /// remain ordinary hosts for connection, update and diagnostic handling.
    pub is_session_owned: bool,
    /// `None` for the reserved local row, always `Some` for an ssh row.
    pub destination: Option<String>,
    /// The registry alias paired with this connection state, so every
    /// snapshot-based display derives the same host name.
    pub alias: Option<String>,
    /// The exact resource name for an environment, retained even while
    /// the user has given it an alias.
    pub environment_name: Option<String>,
    pub state: HostState,
    /// The last completed failure survives retry progress. Only the local
    /// GUI may see this detail. Session refusals and logs use the state
    /// (R-FNM4N, R-H3RQE).
    pub connection_failure: Option<ConnectionFailure>,
    /// Captured with the phase so an old attempt can't appear beside
    /// a new connection.
    pub retry_probe: Option<RetryProbe>,
    /// The sessions this host is serving from MEMORY rather than from
    /// helm.db — non-empty only for a connected host that reports no
    /// identity, which therefore caches nothing.
    ///
    /// Carried in the snapshot rather than fetched separately because the
    /// merged list needs it in the same coherent read as the state it is
    /// paired with: taken apart, a caller could see a host still `Connected`
    /// beside a list its actor had already dropped, and serve sessions from
    /// a connection that is gone. `None` is the ordinary case for every
    /// host with an identity.
    pub live_sessions: Option<Arc<Vec<SessionInfo>>>,
    /// Whether this host's last successful drain hit the wire's cap — see
    /// [`ActorStatus::list_truncated`].
    pub list_truncated: bool,
    /// Which CONNECTION this snapshot describes — see
    /// [`ActorStatus::incarnation`], and read from the same borrow as the
    /// state beside it.
    ///
    /// Published (`hosts::HostView::incarnation`) so a CLIENT can tell one
    /// connection to a host from the next without interpreting the state
    /// beside it; the UI's provisioning panel binds a displayed plan to it.
    ///
    /// A protocol refusal can carry a token even without a usable client.
    /// Zero is the initial value before the actor publishes an incarnation.
    pub incarnation: u64,
}

/// Longest error text this side will log or keep in a [`HostState`].
///
/// Every string that reaches a state or a log line from OUTSIDE has passed
/// through the peer at least partly: a supervisor's `Error.message` is
/// wholly its own text, and a transport failure's chain can carry remote
/// prose too. The wire's frame cap is measured in megabytes, and a
/// connected host is refreshed over and over — so an unbounded copy of
/// the peer's message is both a log flood and a per-host retention leak
/// that lasts as long as the state does.
///
/// A kilobyte is far past any real diagnostic (the supervisor's own
/// refusals are one sentence) and far below anything that matters as
/// retention.
const PEER_TEXT_CAP: usize = 1024;

/// Bound and escape a string that came from, or through, a peer before it
/// is logged or retained in a [`HostState`].
///
/// Two separate jobs, both mandatory. The BOUND is about memory and log
/// volume (see [`PEER_TEXT_CAP`]). The ESCAPING is about where this text
/// ends up: an operator's terminal, via a log line, and a UI, via a state —
/// and a peer that embeds control bytes can otherwise repaint a console or
/// hide the very line describing what it did. `Debug`'s escaping is the
/// defense: it renders control bytes as inert, legible escapes.
///
/// Truncation is marked rather than silent: "the host said this" and "the
/// host said this and kept going" are different diagnostics.
pub fn peer_text(text: &str) -> String {
    peer_text_capped(text, PEER_TEXT_CAP)
}

/// [`peer_text`] with a caller-chosen byte cap, for peers whose diagnostics
/// have a different natural size than a supervisor's one-sentence refusals.
/// The cap applies before escaping. Leave room for quotes, escapes and the
/// truncation marker when combining several excerpts in one diagnostic.
pub fn peer_text_capped(text: &str, cap: usize) -> String {
    let truncated = text.len() > cap;
    // Split on a char boundary — `text` is a Rust `String`, so a byte
    // index in the middle of a multi-byte char would panic.
    let end = (0..=cap.min(text.len()))
        .rev()
        .find(|end| text.is_char_boundary(*end))
        .unwrap_or(0);
    let escaped = format!("{:?}", &text[..end]);
    if truncated {
        format!("{escaped} (truncated)")
    } else {
        escaped
    }
}

// ---- Session refresh -------------------------------------------------

/// One host's list as a refresh drained it: the rows, and whether the
/// Read a supervisor's whole session list in one reply and check it at
/// ingress, returning the validated [`SessionListing`] — rows plus the
/// supervisor's own `truncated` flag, which every consumer carries through
/// so a capped host's list is never presented as the whole one.
///
/// One request, one reply: the wire has no pages (`PROTOCOL_VERSION` 14),
/// so a drain is a single `ListSessions` whose reply carries every
/// session the host has up to `farhelm_proto::LIST_SESSIONS_CAP`, built
/// whole on every request, and decoded and compared whole here; a host's
/// refresh cost grows with its session count. (The supervisor's
/// conversation capture no longer rides this handler: it runs on the
/// supervisor's own ticker, and replies never run a capture sweep.)
///
/// What is checked is what this side goes on to BUILD ON, and every
/// refusal is an ordinary failed refresh that keeps the previous cache
/// (see [`HostActor::refresh_once`]): a session id that breaks
/// [`crate::session_cache::session_reference_problem`]'s rule (empty, past
/// [`crate::session_cache::MAX_SESSION_ID_BYTES`], carrying a control
/// character, or a dot segment: nothing could address it safely), including
/// checkout-origin IDs that the helm must qualify in client replies; an id
/// listed twice (a list that contradicts itself has no single truth to
/// cache), and a reply longer than the cap the protocol fixes (a peer
/// ignoring the one bound on what this side retains). Order is NOT checked: the
/// helm sorts every host's rows itself, in memory, for whichever order a
/// client asks, so nothing here depends on the sequence the host chose.
pub async fn drain_sessions(
    client: &SupervisorClient,
    host: HostId,
) -> anyhow::Result<SessionListing<crate::store::CachedRow>> {
    let listing = client
        .list_sessions()
        .await
        .context("listing the host's sessions")?;
    if listing.sessions.len() > farhelm_proto::LIST_SESSIONS_CAP {
        anyhow::bail!(
            "the host listed {} sessions, past the protocol's cap of {}; refusing a list this \
             side would not retain whole",
            listing.sessions.len(),
            farhelm_proto::LIST_SESSIONS_CAP
        );
    }
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut checked = Vec::with_capacity(listing.sessions.len());
    for entry in listing.sessions {
        // Checked at ingress, where the value first enters this process,
        // rather than at each of the places it is later embedded, and by the
        // same rule a create's reply gets. One bad row refuses the whole
        // list: dropping just that row would make the cache read the
        // session as ended.
        let id_len = entry.id.len();
        let entry = crate::store::CachedRow::new(host, entry).map_err(|problem| anyhow::anyhow!(
            "the host reported an unusable session id ({problem}, {id_len} bytes); refusing a list this side could not address"
        ))?;
        // Uniqueness is checked HERE, before either publication branch,
        // rather than at the cache write. The durable path has always
        // refused a duplicate, but the in-memory path an identity-less
        // host publishes through never touched the store, so the same
        // malformed reply used to be accepted there. One check on the
        // drain covers both.
        if !seen.insert(entry.info().id.clone()) {
            anyhow::bail!(
                "the host listed session id {:?} more than once; refusing a list that \
                 contradicts itself",
                entry.info().id
            );
        }
        checked.push(entry);
    }
    Ok(SessionListing {
        sessions: checked,
        truncated: listing.truncated,
        sealed: listing.sealed,
    })
}

// ---- The manager -----------------------------------------------------

/// Where a sealed host stands (`ConnectionManager::sealed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SealedHost {
    /// Its environment is to be destroyed.
    Pending,
    /// The last destruction failed, for this reason; the host shows it and
    /// waits for Retry.
    Failed(String),
}

/// The per-host provisioning locks, keyed by host id; see
/// `ConnectionManager::provision_locks`.
type ProvisionLocks = HashMap<HostId, Arc<tokio::sync::Mutex<()>>>;

/// The cache-write locks shared by every actor incarnation for a host.
///
/// Unlike provisioning locks, these entries are created only for registered
/// hosts with actors and are removed when the host leaves the registry. The
/// map keeps a worker replacement from handing out a fresh mutex while a
/// handler still holds the previous lock across a host edit or cache write.
type CacheLocks = HashMap<HostId, HostLocks>;

/// A route can be read during provisioning planning without monopolizing
/// the cache writer or blocking admission of an independent confirmed run.
#[derive(Default)]
struct HostLocks {
    write: Arc<tokio::sync::Mutex<()>>,
    ssh_route: Arc<tokio::sync::RwLock<()>>,
}

/// A held per-host provisioning lock (`ConnectionManager::host_provision_lock`).
///
/// Releasing it also drops the host's map entry when nothing else holds or
/// waits on that lock, so the map holds only locks in use. "Nothing else" is
/// read from the mutex's reference count: the map's own reference plus this
/// guard's makes two, and a waiter or another holder makes it more.
///
/// New references are only taken under the map's mutex
/// (`ConnectionManager::provision_lock_entry_in`), so the count cannot grow
/// while this check holds that mutex, and dropping the entry while this
/// guard still holds the lock is safe: nobody else can reach that mutex, and
/// the next caller for the host gets a fresh one. References are NOT always
/// dropped under the mutex, though: a waiter cancelled after this check saw
/// it leaves an entry nobody holds. The check can therefore over-count and
/// keep an entry, never drop one in use, and the next acquisition's sweep
/// removes any such leftover. A refused `try` cannot cause this, because it
/// runs entirely under the mutex.
pub struct ProvisionLockGuard {
    host: HostId,
    /// The timer's own recheck takes the same lock without announcing
    /// activity. Every other holder starts a new interval on release.
    activity: Option<activity::MutationGuard>,
    locks: Arc<Mutex<ProvisionLocks>>,
    /// Always `Some` until `drop`, which releases it only after deciding
    /// about the map entry under the map's mutex.
    guard: Option<tokio::sync::OwnedMutexGuard<()>>,
}

impl Drop for ProvisionLockGuard {
    fn drop(&mut self) {
        // A poisoned map still has to release the lock; the map's contents
        // are plain data, so its last state is safe to keep using.
        let mut locks = self
            .locks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(guard) = &self.guard
            && let Some(entry) = locks.get(&self.host)
            && Arc::ptr_eq(entry, tokio::sync::OwnedMutexGuard::mutex(guard))
            && Arc::strong_count(entry) == 2
        {
            locks.remove(&self.host);
        }
        self.guard = None;
    }
}

/// What one actor publishes about itself, and the only channel through
/// which anything outside the actor observes it.
///
/// State and client travel TOGETHER in one `watch` rather than in two
/// places, because the pair has an invariant: the client is `Some` exactly
/// while the state is `Connected`. Split across two cells, an observer
/// could catch the moment after a connection died but before the state
/// caught up and route an operation onto a corpse — precisely the failure
/// PLAN_M6.md item 5 refuses by naming the host's state in the error.
#[derive(Clone)]
struct ActorStatus {
    state: HostState,
    /// The recorded identity a mismatch or duplicate called into question.
    /// Retry replaces the displayed state even when the host can't answer,
    /// so imports need this evidence separately until connection or adoption
    /// resolves it. A new helm starts without it (R-CC2S1).
    unresolved_identity_conflict: Option<String>,
    /// What the provider last said about compute. Unlike `running_seen_at`,
    /// this evidence must expire on an unanswered read or lifecycle change.
    environment_status: Option<EnvironmentStatus>,
    /// Present only for a conclusive absence. The actor reloads the row
    /// before each attempt, so its handle in the manager can still have
    /// different coordinates when the answer arrives.
    missing_resource: Option<Arc<ProviderHandle>>,
    /// A tunnel save must also reach an accepted SSH connection still
    /// acquiring its leases. Keep it unroutable until Connected, and weak
    /// so cancellation of the hook can't keep its transport alive.
    setting_up_tunnels: std::sync::Weak<SupervisorClient>,
    /// Published under the same withdrawal guard as the attempt's state.
    connection_failure: Option<ConnectionFailure>,
    /// Belongs to this actor's dial. A replacement starts without it,
    /// even if it inherits a removal hold and its presentation.
    retry_probe: Option<RetryProbe>,
    client: Option<Arc<SupervisorClient>>,
    /// The Tailscale peer that the latest opened transport reached, whatever
    /// the supervisor there then answered. A refusal leaves no client to ask,
    /// yet a setup or Update has to know whether the refusing supervisor is on
    /// the machine it checked (R-HG9BC). `None` on every other route.
    dialed_peer: Option<Box<crate::ssh::tailscale::TailscaleSshAccess>>,
    /// Latest evidence the environment ran, in unix milliseconds. A Farhelm
    /// suspend time older than this belongs to an episode that ended.
    /// Connection incarnations and actor replacements leave this evidence intact.
    running_seen_at: Option<i64>,
    /// Consent belongs to this actor and disappears on removal or restart.
    takeover: Option<Takeover>,
    /// The last successful drain of a host that reports NO identity, kept
    /// here because there is nowhere durable to keep it.
    ///
    /// A supervisor with no identity connects and serves but writes no
    /// cache — the cache's identity binding has nothing to bind to — and
    /// for a while that meant its sessions existed nowhere the serving path
    /// looked: they were absent from the merged list and unroutable for
    /// operations, so the host read as connected and empty. Retaining the
    /// drain HERE, in the same published status as the state and the
    /// client, is what makes such a host serve like any other while it is
    /// connected.
    ///
    /// `None` for every host that has an identity (its rows are in helm.db)
    /// and for every host that is not connected — which is the whole
    /// stale-service story for this case, and it is deliberate: with no
    /// durable copy there is nothing honest to show once the connection is
    /// gone, so these sessions vanish from the list rather than lingering
    /// as knowledge nothing can vouch for.
    ///
    /// `Arc` because every list read clones the published status, and a
    /// hosts-list poll must not copy a fleet's worth of `SessionInfo`.
    live_sessions: Option<Arc<Vec<SessionInfo>>>,
    /// Whether this host's most recent successful drain was cut at the
    /// wire's cap (`farhelm_proto::LIST_SESSIONS_CAP`) — the per-host half
    /// of the cut-list notice (R-39S32), which the merged list raises when
    /// any contributing host says so.
    ///
    /// Refresh state: the last successful drain's own
    /// word, kept across a failed refresh (which produced no word). For a
    /// host that serves from its CACHE this is a copy of what the drain
    /// also wrote to helm.db (`HostRow::cache_truncated`), and the merged
    /// list reads that persisted copy — it is what makes the notice
    /// outlive the connection and a helm restart. This in-memory word is
    /// what the merge reads for the one host that has no cache: an
    /// identity-less supervisor, whose whole list lives here and vanishes
    /// with the connection, flag included.
    list_truncated: bool,
    /// The connection ([`Self::incarnation`]) whose latest accepted list was
    /// complete, or `None` if the latest accepted one was cut or there was none
    /// yet. It proves that a session missing from the recorded list is gone, only
    /// while it equals the current incarnation: see [`HostStatus::list_complete`].
    ///
    /// Neither of the obvious signs would do. A host without an identity
    /// publishes an empty list as soon as it connects, before it was asked, and
    /// `RefreshHealth::Ok` can outlive a refresh that was thrown away. Kept as a
    /// token rather than a flag so that everything that withdraws or replaces a
    /// connection also withdraws the proof, without having to know about it.
    ///
    /// Its change needs no wake of its own for the tunnel watcher. A connection's
    /// first complete list also turns its health from `Pending` or `Failed` to `Ok`,
    /// or clears [`Self::list_truncated`], and either one wakes the feed.
    complete_list_of: Option<u64>,
    /// Which CONNECTION this status describes, as a token drawn from a
    /// MANAGER-WIDE counter that is never reused.
    ///
    /// A mutation captures this alongside the client it is about to use,
    /// and the write that follows presents it back: a reconnect, a
    /// retarget, or an adoption in between changes the token, so the write
    /// is dropped instead of filing one install's session under another's
    /// identity. Comparing the client pointer would not do — a host can
    /// reconnect to a different install, and the fact that both are
    /// `Arc<SupervisorClient>` says nothing about which.
    ///
    /// MANAGER-WIDE rather than per-actor, which is the whole point and was
    /// a real hole while it was per-actor: every respawn built a fresh
    /// counter starting at zero, so a claim captured on a retired actor's
    /// second connection validated perfectly against its replacement's
    /// second connection — a delayed reply filed against a host that had
    /// since been retired, edited, and respawned, which is precisely the
    /// case the check exists to catch. A token that is never reused makes
    /// "the same connection" mean the same thing across the manager's whole
    /// life rather than within one actor's.
    ///
    /// Protocol skew refuses a usable client but still establishes a connection for automatic updates.
    /// Entering skew or explicitly retrying it opens a new update opportunity. An unchanged background
    /// probe must keep the token so it cannot reopen an automatic update that already failed.
    incarnation: u64,
    /// The manager-wide number of the dial whose answer the current state
    /// is, when the state is a refusal (`VersionSkew`, `IdentityMismatch`,
    /// `IdentityUnverified`, `Duplicate`). Meaningless beside any other
    /// state, and only ever read beside a refusal.
    ///
    /// It lets provisioning's attach step tell a refusal that answers its
    /// own reconnect from one the host held before it, often the very
    /// protocol skew an update is fixing: see
    /// [`ConnectionManager::retry_now_with_fresh_window`] for the ticket it
    /// is compared against, and [`HostActor::connect_phase`] for where the
    /// number is drawn. Every publication the actor makes writes it (zero
    /// for a non-refusal), in the same `send_modify` as the state, so a
    /// reader can never pair a refusal with another publication's number.
    /// The manager's own status writes (a retarget, an adoption, a
    /// retirement) leave it alone; none of them writes a refusal state, so
    /// whatever number they leave behind sits beside a state nobody reads
    /// it with. Deliberately not inside
    /// [`HostState`]: there it would reach REST and the UI, and a skewed
    /// host's every re-probe would wake the window for a number nobody
    /// shows.
    refusal_attempt: u64,
    /// Last prompted dial on this route. An ordinary redial must leave the original
    /// completion time available even if Attach missed the entire question.
    prompted_sign_in: Option<(u64, PromptedSignIn)>,
    /// The hold in force on this host, by its number, or `None`. Set and
    /// cleared only by the manager ([`ConnectionManager::hold_connection`],
    /// [`ConnectionManager::release_hold`]). While set, the actor dials
    /// nothing and none of its publications land: the check is inside the
    /// same `send_modify` every publication takes, so an attempt that was
    /// already in flight cannot put a client back after the hold. Replacing
    /// the actor carries this token and its presentation into the new handle
    /// before starting it; the hold belongs to the host, not one task.
    hold: Option<u64>,
    /// The hold the actor last parked for: written by the actor when it
    /// stops at its loop's top under a hold, which is how
    /// [`ConnectionManager::hold_connection`] knows no attempt of its is
    /// still running.
    parked: Option<u64>,
}

/// Scope consent to the observed supervisor and the registry settings
/// used to reach it. The next dial may resolve an SSH alias differently.
#[derive(Clone, PartialEq, Eq)]
struct Takeover {
    host_identity: String,
    owner_revision: String,
    dialed: DialedAs,
}

impl ActorStatus {
    /// A manager withdrawal also ends an SSH connection whose tunnels
    /// can already be listening before the host is available for routing.
    /// The actor's own publication takes only the public client, since
    /// publishing Connected promotes the very connection being set up.
    fn withdraw_connection(&mut self) -> Option<Arc<SupervisorClient>> {
        self.retry_probe = None;
        self.prompted_sign_in = None;
        self.take_supervisor_client()
    }

    /// A tunnel edit can replace just the client on the same SSH route. In particular
    /// it leaves a sign-in in flight and Attach's clock alone (R-4QT1V, R-SWJ9D).
    fn take_supervisor_client(&mut self) -> Option<Arc<SupervisorClient>> {
        let pending = std::mem::take(&mut self.setting_up_tunnels);
        self.client.take().or_else(|| pending.upgrade())
    }
}

/// Internal callers can ask for the same single dial as the Retry button
/// without reporting it as the user's attempt.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Retry {
    User,
    Internal,
    FreshWindow,
}

/// An out-of-band request from the manager to one actor: stop whatever you
/// are waiting on (or doing), and start again from the row-reload
/// boundary.
///
/// One mechanism for what used to be two half-mechanisms. A `retry_now`
/// that only shortened a sleep left the actor dialing the `HostRow` it had
/// captured when the phase began, so a whole retry ladder could burn
/// against a destination the user had already edited away; and a
/// connected actor's retry did nothing at all beyond skipping one refresh
/// tick. Returning to the boundary — reload the row, re-evaluate the
/// freezes, dial what the registry says NOW — is the only interpretation
/// that is correct for every state at once.
///
/// `revision` exists so a request is never lost between waits (a `watch`
/// receiver that was not waiting still sees the change on its next check),
/// and so two requests that arrive together collapse into one restart
/// rather than two.
#[derive(Clone, Debug, Default)]
struct Nudge {
    /// Monotonic; only its CHANGES are meaningful.
    revision: u64,
    /// Whether this request earns a fresh active-retry window on top of
    /// the restart.
    ///
    /// A plain retry against an unreachable host must stay a single probe
    /// — the user asking "try now" is not evidence the host is back, and
    /// unfolding a whole ladder per click is exactly the hammering the
    /// two-regime design avoids. A registry EDIT is different: it changes
    /// what is being dialed, which is the same kind of event as a freeze
    /// being resolved, and it gets the ladder for the same reason. So is
    /// provisioning's attach, which runs seconds after starting or
    /// restarting the supervisor's own unit: the host is coming back by
    /// our own action, and a single probe would race that start latency.
    fresh_window: bool,
    /// A watch can coalesce publications. Preserve an unseen user retry or retarget even if the latest
    /// publication is from provisioning.
    last_interrupt: u64,
    interrupt_fresh_window: bool,
    /// If the actor keeps its asking dial, record its number for the requester to recognize its refusal.
    preserved_attempt: Option<Arc<AtomicU64>>,
    /// Attach owns the fresh window and waits on this receipt. A background discovery can request a plain
    /// retry at the same time, but it has no waiter and must not erase Attach's pending receipt.
    last_attach: Option<(u64, Arc<AtomicU64>)>,
}

impl Nudge {
    fn send(
        channel: &watch::Sender<Self>,
        fresh_window: bool,
        preserved_attempt: Option<Arc<AtomicU64>>,
    ) {
        channel.send_modify(|nudge| {
            nudge.revision += 1;
            nudge.fresh_window = fresh_window;
            if preserved_attempt.is_none() {
                nudge.last_interrupt = nudge.revision;
                nudge.interrupt_fresh_window = fresh_window;
            } else if fresh_window {
                nudge.last_attach = preserved_attempt
                    .as_ref()
                    .map(|receipt| (nudge.revision, Arc::clone(receipt)));
            }
            nudge.preserved_attempt = preserved_attempt;
        });
    }

    fn preserves_sign_in(&self) -> bool {
        self.preserved_attempt.is_some()
    }

    /// Attach can join while SSH is asking, while its failure settles or after the
    /// actor has parked. In all three cases it needs the dial number, since an
    /// ownership refusal can hide the sign-in stop from the public host state.
    fn acknowledge_sign_in(&self, attempt: u64) -> bool {
        let Some(receipt) = &self.preserved_attempt else {
            return false;
        };
        receipt.store(attempt, Ordering::Release);
        true
    }
}

/// The receiver remembers the last request it read so a coalesced update cannot mask a pending interruption.
struct NudgeReceiver {
    channel: watch::Receiver<Nudge>,
    seen: u64,
    /// Last consumed interrupt, kept across provisioning nudges and across a dial interrupted by Retry.
    interrupt_seen: u64,
}

impl NudgeReceiver {
    fn new(channel: watch::Receiver<Nudge>) -> Self {
        Self {
            channel,
            seen: 0,
            interrupt_seen: 0,
        }
    }

    /// Merge everything published since the last read into one request. An unread interrupt (a user retry, a
    /// retarget) always ends the asking dial, and an unread Attach always gets its fresh retry window, whichever of
    /// them was published last: Attach waits on that window to see the new supervisor, and a user retry landing in
    /// the same instant must not shrink it to a single reprobe.
    fn read(&mut self) -> Nudge {
        let mut request = self.channel.borrow_and_update().clone();
        let unread_attach = request
            .last_attach
            .as_ref()
            .filter(|(revision, _)| *revision > self.seen)
            .map(|(_, receipt)| Arc::clone(receipt));
        if request.last_interrupt > self.seen {
            self.interrupt_seen = request.last_interrupt;
            request.preserved_attempt = None;
            request.fresh_window |= request.interrupt_fresh_window;
        } else if let Some(receipt) = &unread_attach {
            request.preserved_attempt = Some(Arc::clone(receipt));
        }
        request.fresh_window |= unread_attach.is_some();
        self.seen = request.revision;
        request
    }
}

/// Private timing for Attach (R-SWJ9D). The visible stage tracks only the question,
/// which can close long before authentication finishes or be hidden by a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PromptedSignIn {
    Authenticating,
    /// SSH succeeded or an explicit Retry superseded the prompt. Either way,
    /// Attach now needs a bounded wait for a usable supervisor connection.
    Finished(tokio::time::Instant),
    Failed,
}

/// The numbering fence for a provisioning dial, including a dial that was already asking when Attach requested it.
pub(crate) struct ProvisioningRetry {
    after: u64,
    preserved: Arc<AtomicU64>,
}

impl ProvisioningRetry {
    /// A completed sign-in from before this request says nothing about the new supervisor.
    pub(crate) fn sign_in(&self, status: &HostStatus) -> Option<PromptedSignIn> {
        let (attempt, sign_in) = status.prompted_sign_in?;
        self.includes(attempt).then_some(sign_in)
    }

    /// Refusals and SSH progress have to belong to the same set of dials.
    pub(crate) fn includes(&self, attempt: u64) -> bool {
        attempt > self.after || (attempt != 0 && attempt == self.preserved.load(Ordering::Acquire))
    }
}

/// The manager's handle on one running actor.
struct ActorHandle {
    /// Registry facts as of the last [`ConnectionManager::sync_registry`],
    /// so a snapshot needs no store round trip.
    row: HostRow,
    /// The SENDER, shared with the actor rather than merely subscribed to:
    /// a reconfiguring [`ConnectionManager::sync_registry`] must be able to
    /// publish the row's new, non-connected state in the same lock hold
    /// that swaps `row`, or a snapshot taken in between would pair a
    /// freshly edited destination with the old connection's `Connected`
    /// state — precisely the incoherence [`HostSnapshot`] promises callers
    /// they will never see.
    status: Arc<watch::Sender<ActorStatus>>,
    /// Interrupts whatever the actor is waiting on or doing — a backoff
    /// sleep, a re-probe wait, a freeze, or a live connection — so a user
    /// decision takes effect at once instead of at the next tick. See
    /// [`Nudge`].
    nudge: watch::Sender<Nudge>,
    /// Cuts short the wait BETWEEN refreshes, and nothing else.
    ///
    /// Deliberately not a [`Nudge`]: a nudge returns the actor to its
    /// row-reload boundary and drops the connection on the way, which is
    /// right for a user decision and far too much for "please look again
    /// now". This is the narrow primitive the nudge contract replaced when
    /// it was widened, resurrected under its own name so the two cannot be
    /// confused: the connection, the identity and the retry regime are all
    /// untouched, and the only effect is that the next `ListSessions`
    /// happens now rather than at the end of the interval.
    ///
    /// A counter rather than a unit signal so a wake arriving while a
    /// refresh is already running is RETAINED — `watch` keeps the value, so
    /// the actor sees it on its next check instead of losing it — and so
    /// several wakes arriving together collapse into one extra pass.
    refresh: watch::Sender<u64>,
    task: tokio::task::JoinHandle<()>,
    /// Cancel the actor as soon as its registry handle is removed. The
    /// supervising task also owns a guard, but aborting that task only
    /// drops its guard when the runtime next polls it. Without this guard,
    /// a retired connection can wake its actor first and let it dial again
    /// during shutdown or removal, before supervision propagates cancellation.
    _abort_actor: AbortOnDrop,
    /// Released once this handle is INSTALLED in the actor map; the actor
    /// does nothing until then (see [`ConnectionManager::spawn_actor`]).
    ///
    /// `Option` because releasing consumes the sender: `None` means started.
    /// A handle dropped without releasing never runs its actor at all,
    /// which is what makes losing a slot arbitration free of side effects.
    start: Option<tokio::sync::oneshot::Sender<()>>,
    /// Serializes this host's cache WRITES — the actor's wholesale refresh
    /// against a create's single-row seed. This is the same Arc as the host's
    /// entry in [`ConnectionManager::cache_locks`], so handle replacement
    /// preserves exclusion with writers that already acquired the lock.
    ///
    /// The two are otherwise a lost-update race with a wide window: a
    /// refresh drains a host's whole list (a network round trip, possibly
    /// several pages), and a create landing during that drain is committed
    /// by the seed and then erased by the replacement, which was built from
    /// a snapshot taken before the session existed. Holding this across
    /// each write makes the two orderable at all; [`Self::seed_epoch`] is
    /// what tells the refresh it lost.
    cache_lock: Arc<tokio::sync::Mutex<()>>,
    /// Bumped by every seed. The actor samples it BEFORE draining and
    /// compares under [`Self::cache_lock`] before committing: a
    /// replacement built from a snapshot older than the newest seed is
    /// skipped rather than allowed to overwrite it.
    seed_epoch: Arc<std::sync::atomic::AtomicU64>,
}

impl ActorHandle {
    /// Return whether the hosts feed needs a bump (after dropping the map
    /// lock). Send under the same status lock that settles a failed dial,
    /// so an older dial sees either the old report or a pending nudge.
    fn retry(&self, retry: Retry, preserved_attempt: Option<Arc<AtomicU64>>) -> bool {
        self.status.send_if_modified(|status| {
            let previous = status.retry_probe;
            if retry == Retry::User
                && status.hold.is_none()
                && matches!(status.state, HostState::Unreachable { .. })
            {
                // Two commands can arrive before the first push gets back.
                // Don't interrupt the dial the user is waiting for.
                if previous == Some(RetryProbe::Running) {
                    return false;
                }
                status.retry_probe = Some(RetryProbe::Running);
            } else if previous == Some(RetryProbe::Running) {
                status.retry_probe = None;
            }
            self.nudge(retry == Retry::FreshWindow, preserved_attempt);
            status.retry_probe != previous
        })
    }

    /// Carry consent and wake this actor under its existing status and
    /// retry controls. A later retry can observe consent left by a dial
    /// that did not reach the supervisor. Report whether the takeover
    /// superseded a Retry so the caller can wake the hosts feed.
    fn arm_takeover(
        &self,
        expected_identity: &str,
        owner_revision: &str,
        approved: impl FnOnce(&ActorStatus) -> bool,
    ) -> Result<bool, ManagerError> {
        let mut superseded = false;
        let armed = self.status.send_if_modified(|status| {
            if status.hold.is_some() || self.nudge.is_closed() || !approved(status) {
                return false;
            }
            superseded = status.retry_probe.take().is_some();
            status.takeover = Some(Takeover {
                host_identity: expected_identity.to_string(),
                owner_revision: owner_revision.to_string(),
                dialed: DialedAs::of(&self.row),
            });
            true
        });
        if !armed {
            return Err(ManagerError::TakeoverSuperseded(self.row.id));
        }
        self.nudge(true, None);
        Ok(superseded)
    }

    /// Wake the actor with an explicit retry policy. The newest request's policy wins, except that an
    /// interrupt or an Attach the actor has not read yet keeps what it asked for ([`NudgeReceiver::read`]).
    fn nudge(&self, fresh_window: bool, preserved_attempt: Option<Arc<AtomicU64>>) {
        Nudge::send(&self.nudge, fresh_window, preserved_attempt);
    }
}

/// What the gated actor task did before its supervisor observed completion.
///
/// A dropped start gate is not an actor lifecycle event: slot arbitration
/// discarded the replacement before it could publish. The supervisor needs a
/// distinct result so an actor that genuinely ran and ended still retires its
/// published state, while that dormant replacement stays silent.
enum ActorCompletion {
    NeverStarted,
    Ran,
}

/// One connection actor per registry host, plus the entry points a user
/// decision arrives through.
///
/// Shared by `Arc`. Activity and the actor map have separate short-held
/// locks so the terminal input path never needs the actor map.
pub struct ConnectionManager {
    activity: activity::HostActivity,
    /// Actors hold only Weak so shutdown can still drop the manager/actor map.
    self_ref: std::sync::Weak<ConnectionManager>,
    /// One bounded ntfy sender for the whole fleet, shared with configuration routes.
    pub(crate) ntfy: crate::ntfy::Alerts,
    /// Shared with both session read paths. Cleanup follows the host's
    /// registry entry, including the identity change at adoption.
    pub(crate) late_successes: crate::aggregate::LateSuccesses,
    /// Source of [`ActorStatus::incarnation`] tokens: monotonic, never
    /// reset, never reused, shared by every actor this manager ever spawns.
    /// Starts at a random value from [`initial_incarnation`], never zero, so
    /// a zero can only ever be an uninitialized value, not a real
    /// connection, and two helm processes do not hand out the same numbers.
    incarnations: Arc<std::sync::atomic::AtomicU64>,
    /// Source of connection-attempt numbers, shared by every actor: each
    /// dial draws the next one (see [`HostActor::connect_phase`]), and a
    /// refusal is published with the number of the dial it answers
    /// ([`ActorStatus::refusal_attempt`]).
    ///
    /// One counter for the whole manager rather than one per actor, so an
    /// actor revived by a retry continues the same sequence and the ticket
    /// [`Self::retry_now_with_fresh_window`] hands out needs no special
    /// case for it. Starts at zero, so a stamp of zero never names a dial.
    attempts: Arc<std::sync::atomic::AtomicU64>,
    store: HelmStore,
    transport: Arc<dyn HostTransport>,
    /// Provider I/O is installed before actors begin checking resource status.
    providers: Providers,
    /// The helm's one credential delivery service, for ordinary SSH hosts'
    /// connections ([`HostActor::connected_resources`]) and for adoption,
    /// which must drop the superseded install's delivery state.
    ///
    /// Installed at construction, before the first actor can connect, so no
    /// connection goes unregistered. It must be the very instance the
    /// environment providers and the routes use: leases live in the instance
    /// they were registered with, so a save pushed through another would
    /// find no connected host. `AppState` asserts that when it is assembled.
    /// `None` only for managers built without provisioning (most tests).
    credential_delivery: Option<Arc<crate::provisioning::credential_delivery::CredentialDelivery>>,
    /// Ordinary SSH hosts own their mappings independently of any recipes
    /// for containers they happen to run.
    host_tunnels: Arc<crate::tensorlake::tunnels::Tunnels>,
    /// The place checks published by AppState. Adoption withdraws their
    /// evidence at the same boundary as it withdraws the old connection.
    podman_places:
        std::sync::OnceLock<std::sync::Weak<crate::environment::podman_probe::PodmanPlaces>>,
    cadence: Cadence,
    /// The test gate every actor of this manager checks before publishing
    /// a duplicate result; see [`DuplicateGateSlot`].
    #[cfg(test)]
    duplicate_gate: DuplicateGateSlot,
    /// The test gate every actor of this manager checks before publishing a
    /// refresh's result; see [`HostActor::before_refresh_publication`].
    #[cfg(test)]
    refresh_gate: DuplicateGateSlot,
    /// The test gate every actor of this manager checks before a new
    /// connection's first publish; see [`HostActor::before_connect_publication`].
    #[cfg(test)]
    connect_gate: DuplicateGateSlot,
    /// The test gate every actor of this manager checks before publishing a
    /// refusal; see [`HostActor::before_refusal_publication`].
    #[cfg(test)]
    refusal_gate: DuplicateGateSlot,
    /// The fleet's "something changed" counter, shared with every actor
    /// this manager spawns and with the REST edge (see [`FleetEvents`]).
    ///
    /// Held here rather than beside the manager in `AppState` because the
    /// chokepoints that publish are mostly IN here — a state transition, a
    /// committed cache change, a registry reconcile — and a counter the
    /// actors could not reach would need a second path back out to whoever
    /// held it.
    events: Arc<FleetEvents>,
    /// Which GUI holds this helm, if any (see [`UiSeat`]). Agent approvals
    /// ask the seat whether a window is open, never the feed: the helm's own
    /// tasks subscribe to the feed too, so a subscription is not a window.
    ui_seat: UiSeat,
    /// Per-host lock serializing a provisioning run against edits of that
    /// host's registry row (retarget, alias, removal); see
    /// [`Self::host_provision_lock`].
    ///
    /// Kept here, keyed by host id, rather than on the host's actor handle:
    /// an actor is replaced when it is revived or reconciled, including by a
    /// provisioning run's own re-registration, and a lock that lived on the
    /// handle would be replaced with it, letting an edit through while the
    /// run still holds the old one.
    ///
    /// An entry lives only while some caller holds or waits on its lock:
    /// [`ProvisionLockGuard`] removes it on release when nothing else does.
    /// Callers take the lock before the store has said whether the host
    /// exists, so a map that kept every requested id would grow with
    /// whatever ids an authenticated client chose to ask about.
    provision_locks: Arc<Mutex<ProvisionLocks>>,
    /// One turn at a time per host for the user's environment session
    /// Deletes ([`Self::environment_delete_turn`]), kept like
    /// `provision_locks`.
    environment_delete_turns: Arc<Mutex<ProvisionLocks>>,
    /// Hosts whose supervisor said it is sealed and whose environment is not
    /// destroyed yet, with the last destruction's failure (which then waits
    /// for Retry). Filled by the actors from their drains and by the
    /// environment Delete, emptied by a successful removal (R-9WKD8,
    /// R-5PPA5). Startup restores the seals whose
    /// destruction was attempted. A previous failure's reason lives only here.
    ///
    /// Also what such a host SHOWS: [`Self::status`] and [`Self::snapshots`]
    /// report every host in it as `HostState::Deleting` with no client,
    /// whatever its connection actor last published. Holding, releasing,
    /// retiring or retargeting the connection therefore cannot lose a failed
    /// deletion's reason and Retry, and nothing is routed to a supervisor
    /// that takes no new sessions.
    sealed: Mutex<HashMap<HostId, SealedHost>>,
    /// Woken when a seal is noted, so the finisher need not poll.
    sealed_wake: tokio::sync::Notify,
    /// The latest tagged Resume's terminal outcome per host, which the hosts
    /// list overlays onto each host's entry (`HostView::wake_outcome`;
    /// [`Self::record_wake_outcome`]).
    ///
    /// Latest per host and memory only, because its one reader is the client
    /// that sent that Resume and is still waiting for it, within the same helm
    /// process: an older outcome, or one from before a restart, answers no
    /// question anybody is still asking. Removing a registered host drops its
    /// entry ([`Self::forget_wake_outcome`]).
    wake_outcomes: Mutex<HashMap<HostId, farhelm_proto::ui_channel::WakeOutcome>>,
    /// Per-host cache-write locks shared by every actor incarnation. Keeping
    /// these outside the actor handles preserves write serialization while a
    /// dead connection worker is replaced. Spawning takes the actor-map mutex
    /// before this map's mutex; never acquire them in the opposite order.
    cache_locks: Mutex<CacheLocks>,
    /// Serializes [`Self::sync_registry`] end to end — the registry READ
    /// included, which is why it cannot be the actor-map mutex (that one is
    /// std, and is deliberately never held across an await).
    ///
    /// Reconciling against a stale read is not a cosmetic race: two
    /// concurrent syncs can interleave so that the one holding the OLDER
    /// row set writes last, resurrecting an actor for a host that has been
    /// removed — an actor nothing will ever stop, dialing a host that is
    /// gone. Serializing the read with the reconcile makes that
    /// unconstructible rather than unlikely.
    reconcile: tokio::sync::Mutex<()>,
    actors: Mutex<ActorMap>,
    /// The handler every connection this manager opens uses to answer an
    /// agent's questions, filled once by startup (see
    /// [`Self::set_agent_requests`]) and shared with each
    /// [`SupervisorClient`] as a slot rather than a value.
    ///
    /// Empty in a manager nobody wired one into — the REST and manager test
    /// harnesses, which have no fleet-wide state to describe. Such a
    /// connection still answers an upcall, with a refusal.
    agent_requests: crate::agent_requests::AgentRequestSlot,
}

/// The running actors, plus the one bit that can retire the whole set.
///
/// The flag lives INSIDE the guarded value rather than beside it as an
/// atomic, because its correctness is entirely about being read and written
/// under the same lock as the map: [`ConnectionManager::shutdown`] drains
/// and sets it in one hold, and [`ConnectionManager::sync_registry`] checks
/// it in the hold it does its insertions in. Split apart, the two can
/// interleave so that a reconcile which read the registry BEFORE the
/// shutdown repopulates the map after it — leaving actors nothing will ever
/// stop, running against a manager that is already gone.
#[derive(Default)]
struct ActorMap {
    /// Keyed by [`HostId`], which is never recycled (see that type's docs)
    /// — so a removed-then-re-added destination gets a genuinely new actor
    /// rather than inheriting the old one's state.
    actors: HashMap<HostId, ActorHandle>,
    /// Registration and removal of the entry must exclude each other. Keep
    /// the attempt here so replacing a dead actor leaves it alone, while
    /// stopping a removed entry (including on import) retires it for good.
    removals: HashMap<HostId, Removal>,
    /// Set once, by [`ConnectionManager::shutdown`]; never cleared. A
    /// manager is shut down for good — the alternative, a manager that can
    /// be revived, would need an answer for every actor that was mid-dial
    /// when it stopped, and nothing wants one.
    shut_down: bool,
}

/// One slot shared by Remove and confirmed Forget. The request text is the
/// GUI's correlation key. The allocation itself identifies this invocation
/// in the helm, even if a caller were to send the same text twice.
struct Removal {
    action: farhelm_proto::ui_channel::RemovalAction,
    entry_uuid: String,
    request: Arc<str>,
    outcome: Option<farhelm_proto::ui_channel::RemovalOutcome>,
}

/// What a session operation captured about the connection it is about to
/// use, so the record that follows can prove it is still talking about the
/// same one.
///
/// Taken from the SAME status read that produced the client, which is the
/// whole point: a reconnect, a retarget, or an adoption between the
/// operation and its record changes the generation, and an identity-bound
/// write presented against a superseded generation would file one install's
/// session under another install's name — the silent merge again, arriving
/// through the create path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionClaim {
    pub host: HostId,
    /// The entry's fixed disposable status from the same capture as the
    /// connection. A launch's trust decision must follow that destination.
    pub(crate) is_session_owned: bool,
    /// Captured before dispatch so a successful reply can retain its entry prefix
    /// even if removal makes a later registry lookup impossible.
    pub entry_uuid: String,
    /// Which connection this claim was made on — a manager-wide token that
    /// is never reused (see [`ActorStatus::incarnation`]).
    pub incarnation: u64,
    /// The identity that connection reported, or `None` for a host that
    /// caches nothing and serves from memory instead.
    pub identity: Option<String>,
}

/// The handles that a write to one host's recorded sessions goes through,
/// cloned out of the registry's entry so that nothing awaits while holding the
/// actor map's lock.
///
/// Holding them says nothing about the claim. The write takes `cache_lock` and
/// checks its claim under it before touching anything
/// ([`ConnectionManager::check_recording`]).
struct Recording {
    status: Arc<watch::Sender<ActorStatus>>,
    cache_lock: Arc<tokio::sync::Mutex<()>>,
    /// See [`ActorHandle::seed_epoch`].
    seed_epoch: Arc<std::sync::atomic::AtomicU64>,
}

/// One host's live state and its live connection, read TOGETHER.
///
/// The pair has an invariant — the client is `Some` exactly while the state
/// is [`HostState::Connected`] — and that invariant is only observable if
/// both are read from one borrow of the actor's published status. Two
/// separate reads can straddle a transition and hand a caller a fresh
/// `Connected` state beside the `None` client from the moment after the
/// connection died (or the reverse), which is exactly the pairing session
/// routing must never see: it would report a host as connected and then
/// refuse the operation, or route onto a corpse.
#[derive(Clone)]
pub struct HostStatus {
    /// The entry behind this exact state/client capture, independent of installation.
    pub entry_uuid: String,
    /// Ownership from the same registry capture as this state and client,
    /// available even while disconnected. It is not supervisor policy.
    pub is_session_owned: bool,
    /// Refusals need the name and available remedies at the time of the
    /// routing decision. A second registry read could name a new destination
    /// for the old one's failure.
    pub name: String,
    /// Also determines the provider for idle suspension and refusal wording.
    pub kind: HostKind,
    pub state: HostState,
    /// `None` in every state except [`HostState::Connected`]. Not an error
    /// case to paper over: it is the "refuse with the host's state named"
    /// path PLAN_M6.md item 5 specifies, and `state` beside it is what says
    /// WHICH non-connected state it was.
    pub client: Option<Arc<SupervisorClient>>,
    /// See [`ActorStatus::dialed_peer`]: where the answer behind `state` came
    /// from, also when it was a refusal and there is no `client`.
    pub(crate) dialed_peer: Option<Box<crate::ssh::tailscale::TailscaleSshAccess>>,
    /// This host's in-memory session list, non-empty only while a connected
    /// identity-less host has one — see [`HostSnapshot::live_sessions`],
    /// whose docs carry the whole reasoning. Read from the same borrow as
    /// the two fields above so a routing decision cannot straddle a
    /// transition.
    pub live_sessions: Option<Arc<Vec<SessionInfo>>>,
    /// Whether this host's last successful drain hit the wire's cap — see
    /// [`ActorStatus::list_truncated`].
    pub list_truncated: bool,
    /// Whether the latest session list that the helm accepted from the current
    /// connection was complete. While it is not, a session missing from
    /// [`Self::live_sessions`] or from the cache may still exist on the host. A
    /// later failed or discarded refresh takes nothing back, and a cut list does.
    ///
    /// Not enough by itself to call a missing session gone. A create past the cap
    /// pushes the oldest session out of the recorded list without a new list from
    /// the host, so check [`Self::list_truncated`], or the cache's own word, too.
    pub(crate) list_complete: bool,
    /// Which CONNECTION this status describes — see
    /// [`ActorStatus::incarnation`]. Read from the same borrow as everything
    /// above, so a mutation can capture it alongside the client it is about
    /// to use and present it back when it records the reply.
    pub incarnation: u64,
    /// See [`ActorStatus::refusal_attempt`]: which dial a refusal `state`
    /// answers, from the same borrow as `state`.
    pub refusal_attempt: u64,
    prompted_sign_in: Option<(u64, PromptedSignIn)>,
}

/// A manager operation refused for a reason a caller must act on rather
/// than merely report.
///
/// Typed for the same reason [`HostStoreError`] is, and stated here because
/// the alternative was live for a while and was wrong: these refusals used
/// to be `anyhow::bail!` prose, which is accurate and completely opaque to
/// the REST edge — every one of them reached the browser as a 500, so "you
/// asked to adopt a host that is not asking" was indistinguishable from
/// "the helm broke". The status a client sees is part of the contract.
#[derive(Debug, thiserror::Error)]
pub enum ManagerError {
    /// No actor is running for this id — the entry does not exist (or no
    /// longer does). A 404.
    #[error("host {0} is not registered")]
    NoSuchHost(HostId),
    /// Adoption asked of a host that is not awaiting an identity decision.
    /// Carries the phase it IS in, which is what tells a client what to
    /// offer instead.
    #[error("host {host} is {phase}, not awaiting an identity decision; there is nothing to adopt")]
    NotAwaitingAdoption { host: HostId, phase: &'static str },
    /// The host is reporting a DIFFERENT identity than the one the user
    /// approved — a re-probe landed between the decision being displayed
    /// and this call arriving. Nothing was adopted; the caller re-renders
    /// and asks again about the identity now on offer.
    #[error(
        "host {host} now reports identity {reported}, not the {approved} that was approved; \
         nothing was adopted"
    )]
    AdoptionSuperseded {
        host: HostId,
        approved: String,
        reported: String,
    },
    /// The row changed between showing ownership and answering Take over.
    #[error("host {0} is no longer awaiting this takeover; check its current state")]
    TakeoverSuperseded(HostId),
}

/// Aborts a task when dropped — the piece that makes one spawned task's
/// cancellation propagate to another it supervises.
///
/// A `JoinHandle` does NOT abort its task when dropped, so a supervisor
/// task that is itself aborted would otherwise leave the task it was
/// watching running with nobody watching it — the exact leak the
/// supervision exists to prevent, reintroduced one level up.
struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// An identity-less host has no durable cache to merge a fresh list into.
/// Apply the same rule (R-PR742) against its last in-memory list so that a
/// provisional `Unknown` loses neither the status nor its restart flag.
fn retain_unknown_list_status(previous: &[SessionInfo], incoming: &mut [crate::store::CachedRow]) {
    let sessions: HashMap<_, _> = previous
        .iter()
        .map(|session| (session.id.as_str(), session))
        .collect();
    for entry in incoming {
        if let Some(session) = sessions.get(entry.info().id.as_str()) {
            entry.retain_status(session);
        }
    }
}

/// Whether two published clients are the SAME live connection.
///
/// Pointer identity, not equality: two `Arc<SupervisorClient>`s are the same
/// connection exactly when they are the same allocation, and nothing about
/// a client's contents would distinguish one install from another anyway.
/// `None` on both sides is "still no connection", which is not a change
/// either.
/// End the connection a publish has just stopped publishing.
///
/// Every site that removes or replaces a row's `client` calls this with
/// what it took out, because withdrawing a client and tearing its
/// connection down have to be ONE event. Dropping the last `Arc` was the
/// shape this replaces and it does not close the connection reliably: an
/// agent answer still being assembled owns a clone of the connection's
/// writer channel, which keeps the writer task parked and the transport
/// (an ssh child, a socket) open — and when that listing finishes it
/// writes a fleet answer onto a connection whose registry row may already
/// be serving a different machine. See [`SupervisorClient::retire`].
///
/// Takes the value rather than a reference so a caller cannot keep using
/// what it just retired, and does nothing for a row that had no client —
/// the ordinary case for every publish of a non-connected state.
fn retire_withdrawn(client: Option<Arc<SupervisorClient>>) {
    if let Some(client) = client {
        client.retire();
    }
}

fn same_connection(
    before: Option<&Arc<SupervisorClient>>,
    after: Option<&Arc<SupervisorClient>>,
) -> bool {
    match (before, after) {
        (Some(before), Some(after)) => Arc::ptr_eq(before, after),
        (None, None) => true,
        _ => false,
    }
}

/// Whether an edit changed how this host is REACHED, as opposed to
/// anything else a row carries.
///
/// The four fields below are exactly the transport's inputs (see
/// [`HostTransport::connect`]), so a change to any of them means the live
/// connection — if there is one — is to the wrong place, or reaches the
/// right place a different way. Identity is deliberately not among them: a
/// row's learned identity changing is an adoption, which has its own path.
fn reconfigured(before: &HostRow, after: &HostRow) -> bool {
    before.destination != after.destination
        || before.remote_farhelm != after.remote_farhelm
        || before.remote_state_dir != after.remote_state_dir
        || before.tailscale != after.tailscale
}

/// Identity evidence can follow a registry entry across actor replacements
/// only on the same route. Apply the same check when reading that evidence.
fn same_entry(before: &HostRow, after: &HostRow) -> bool {
    before.entry_uuid == after.entry_uuid
        && before.kind == after.kind
        && !reconfigured(before, after)
}

impl ConnectionManager {
    /// Build a manager over `store` and start an actor for every host
    /// already registered.
    ///
    /// Returns as soon as the actors are SPAWNED, not once they have
    /// connected: a down host must not delay the helm's startup. Every host
    /// has an observable state from the moment this returns, and each was
    /// PUBLISHED as `Connecting` initially — but an actor runs concurrently
    /// with this call returning, so a fast host may already have moved on
    /// by the time a caller looks. Callers wanting a particular state must
    /// wait for it ([`Self::wait_for_state`]) rather than assume the
    /// initial one is still current. That is the same ordering `run()`
    /// already relies on for the listener — nothing user-visible waits on a
    /// host being up.
    pub async fn start(
        store: HelmStore,
        transport: Arc<dyn HostTransport>,
        cadence: Cadence,
    ) -> anyhow::Result<Arc<ConnectionManager>> {
        let manager = Self::unstarted(store, transport, cadence);
        manager.start_registry().await?;
        Ok(manager)
    }

    /// Install provider services and the credential delivery service before
    /// the first actor can read status or acquire connected resources. Plain
    /// `start` serves ordinary-host managers that deliver no credentials.
    pub(crate) async fn start_with_providers(
        store: HelmStore,
        transport: Arc<dyn HostTransport>,
        cadence: Cadence,
        providers: Providers,
        credential_delivery: Option<
            Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
        >,
    ) -> anyhow::Result<Arc<ConnectionManager>> {
        let ntfy = crate::ntfy::Alerts::new(store.clone());
        let manager = Self::unstarted_with(
            store,
            transport,
            cadence,
            providers,
            credential_delivery,
            ntfy,
        );
        manager.start_registry().await?;
        Ok(manager)
    }

    /// Harness assembly selects every immutable seam before actor startup.
    #[cfg(test)]
    pub(crate) async fn start_with_ntfy_and_providers(
        store: HelmStore,
        transport: Arc<dyn HostTransport>,
        cadence: Cadence,
        client: reqwest::Client,
        providers: Providers,
        credential_delivery: Option<
            Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
        >,
    ) -> anyhow::Result<Arc<ConnectionManager>> {
        let ntfy = crate::ntfy::Alerts::with_client(store.clone(), Some(client));
        let manager = Self::unstarted_with(
            store,
            transport,
            cadence,
            providers,
            credential_delivery,
            ntfy,
        );
        manager.start_registry().await?;
        Ok(manager)
    }

    /// Restore seals before the first actor can publish. Even a suspended environment's initial status must show
    /// its pending deletion. Subscribe to notices after registering the actors, including unreachable hosts.
    async fn start_registry(self: &Arc<Self>) -> anyhow::Result<()> {
        let remembered = self.store.remembered_environment_seals().await?;
        self.sealed
            .lock()
            .expect("sealed host map mutex poisoned")
            .extend(
                remembered
                    .into_iter()
                    .map(|host| (host, SealedHost::Pending)),
            );
        self.sync_registry_with_startup(true).await?;
        crate::notices::watch_fleet_session_limit(self, &self.store);
        Ok(())
    }

    /// The manager [`Self::start`] builds, before any actor is spawned.
    ///
    /// Separate so a test can install something every actor will see
    /// before the first one runs.
    fn unstarted(
        store: HelmStore,
        transport: Arc<dyn HostTransport>,
        cadence: Cadence,
    ) -> Arc<ConnectionManager> {
        let ntfy = crate::ntfy::Alerts::new(store.clone());
        Self::unstarted_with(store, transport, cadence, Providers::default(), None, ntfy)
    }

    /// Immutable service selection precedes Weak actor ownership: get_mut
    /// cannot patch an Arc after its Weak references have been constructed.
    fn unstarted_with(
        store: HelmStore,
        transport: Arc<dyn HostTransport>,
        cadence: Cadence,
        providers: Providers,
        credential_delivery: Option<
            Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
        >,
        ntfy: crate::ntfy::Alerts,
    ) -> Arc<ConnectionManager> {
        Arc::new_cyclic(|weak| ConnectionManager {
            self_ref: weak.clone(),
            ntfy,
            late_successes: Default::default(),
            incarnations: Arc::new(std::sync::atomic::AtomicU64::new(initial_incarnation())),
            attempts: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            store,
            transport,
            providers,
            credential_delivery,
            host_tunnels: Default::default(),
            podman_places: Default::default(),
            cadence,
            #[cfg(test)]
            duplicate_gate: DuplicateGateSlot::default(),
            #[cfg(test)]
            refresh_gate: DuplicateGateSlot::default(),
            #[cfg(test)]
            connect_gate: DuplicateGateSlot::default(),
            #[cfg(test)]
            refusal_gate: DuplicateGateSlot::default(),
            events: Arc::new(FleetEvents::new()),
            ui_seat: UiSeat::default(),
            reconcile: tokio::sync::Mutex::new(()),
            actors: Mutex::new(ActorMap::default()),
            activity: activity::HostActivity::default(),
            provision_locks: Arc::new(Mutex::new(HashMap::new())),
            environment_delete_turns: Arc::new(Mutex::new(HashMap::new())),
            sealed: Mutex::new(HashMap::new()),
            sealed_wake: tokio::sync::Notify::new(),
            wake_outcomes: Mutex::new(HashMap::new()),
            cache_locks: Mutex::new(HashMap::new()),
            agent_requests: Arc::new(std::sync::OnceLock::new()),
        })
    }

    /// Publish the handler that answers agent upcalls on every connection
    /// this manager holds, now and later.
    ///
    /// Separate from construction because of an ordering the helm cannot
    /// avoid: this manager is started BEFORE `AppState` exists (it is one
    /// of `AppState`'s own fields), while the handler needs `AppState` to
    /// answer anything. A slot filled afterwards is what lets both be true
    /// without a cycle — see [`crate::agent_requests::AgentRequestSlot`]
    /// for why the slot is read per request rather than captured per
    /// connection.
    ///
    /// Idempotent by the cell's own rule: a second call is ignored rather
    /// than swapping a live fleet's handler mid-flight.
    pub(crate) fn set_agent_requests(
        &self,
        handler: Arc<dyn crate::agent_requests::AgentRequestHandler>,
    ) {
        let _ = self.agent_requests.set(handler);
    }

    /// Share the cache that feeds this fleet's host views without extending
    /// its lifetime beyond their AppState.
    pub(crate) fn set_podman_places(
        &self,
        places: std::sync::Weak<crate::environment::podman_probe::PodmanPlaces>,
    ) {
        let _ = self.podman_places.set(places);
    }

    /// Stop `host`'s connection and keep it stopped until
    /// [`Self::release_hold`]: publish `shown` with no client (so nothing is
    /// routed to the host from this moment), interrupt whatever the actor
    /// is doing, and wait until it has parked, so no dial of it is still
    /// running when this returns. Returns whether the host had an actor.
    ///
    /// For work that must not race the host's own connection: deleting or
    /// suspending a Tensorlake host's sandbox. Closing a
    /// sandbox's shared ssh connections only sticks once their owner cannot
    /// open new ones, which is why callers hold first and release the
    /// masters second. Publishing in the actor-map lock keeps snapshots
    /// coherent, and minting a new incarnation invalidates every claim made
    /// on the old connection. A reconnect or a retry while held only wakes
    /// the parked actor, which parks again. If that actor dies, registry
    /// reconciliation and Retry transfer the hold before its replacement
    /// starts; release and removal always address the current map entry.
    ///
    /// The wait for the actor is bounded ([`HOLD_PARK_TIMEOUT`]): the
    /// only step it cannot interrupt is a bounded `ssh -O exit`, and a
    /// caller is better served by going on (the hold already blocks every
    /// new dial and every publication) than by waiting on a wedged process.
    pub(crate) async fn hold_connection(&self, host: HostId, shown: HostState) -> bool {
        let (mut status, hold, running, withdrawn) = {
            let map = self.actors.lock().expect("actor map mutex poisoned");
            let Some(handle) = map.actors.get(&host) else {
                return false;
            };
            let mut withdrawn = None;
            let mut hold = 0;
            handle.status.send_modify(|status| {
                status.state = shown;
                // A hold can change the resource without a pre-dial check.
                // Keep only what the holder has already confirmed.
                status.missing_resource = None;
                status.environment_status = match &status.state {
                    HostState::Suspended { resume_failed, .. } => {
                        Some(EnvironmentStatus::Suspended {
                            resume_failed: resume_failed.clone(),
                        })
                    }
                    HostState::Stopped { .. } => Some(EnvironmentStatus::Stopped),
                    _ => None,
                };
                status.connection_failure = None;
                withdrawn = status.withdraw_connection();
                status.live_sessions = None;
                status.incarnation = self
                    .incarnations
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                hold = status.incarnation;
                status.hold = Some(hold);
            });
            handle.nudge(false, None);
            let running = !handle.task.is_finished() && !handle.nudge.is_closed();
            (handle.status.subscribe(), hold, running, withdrawn)
        };
        retire_withdrawn(withdrawn);
        self.events.bump();
        if running
            && tokio::time::timeout(
                HOLD_PARK_TIMEOUT,
                status.wait_for(|status| status.parked == Some(hold)),
            )
            .await
            .is_err()
        {
            warn!(
                host,
                "the connection actor did not stop within {HOLD_PARK_TIMEOUT:?}; holding it anyway"
            );
        }
        true
    }

    /// End a hold [`Self::hold_connection`] placed and let the actor dial
    /// again, with the full retry ladder when `fresh_window` (the host
    /// should be back now) or one probe otherwise. The held state stays
    /// published until the actor's next publication replaces it.
    pub(crate) fn release_hold(&self, host: HostId, fresh_window: bool) {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        if let Some(handle) = map.actors.get(&host) {
            handle.status.send_modify(|status| {
                status.hold = None;
                status.parked = None;
            });
            handle.nudge(fresh_window, None);
        }
    }

    /// The transport every actor dials through, for work on a host's
    /// connections outside an actor: closing a Tensorlake host's shared ssh
    /// connections before its sandbox is deleted.
    pub(crate) fn transport(&self) -> &Arc<dyn HostTransport> {
        &self.transport
    }

    /// Lifecycle and provider assembly use the manager's original services.
    /// A second registry would split runtime probes from Settings refreshes.
    pub(crate) fn providers(&self) -> &Providers {
        &self.providers
    }

    /// The credential delivery service this manager registers ordinary SSH
    /// hosts' connections with, if it was given one; for `AppState`'s check
    /// that it is the helm's one instance.
    pub(crate) fn credential_delivery(
        &self,
    ) -> Option<&Arc<crate::provisioning::credential_delivery::CredentialDelivery>> {
        self.credential_delivery.as_ref()
    }

    /// The SSH host's own live lease. Its containers have separate leases
    /// in their provider, even when they share the SSH transport.
    pub(crate) fn host_tunnel_view(&self, host: HostId) -> Option<farhelm_proto::TunnelView> {
        self.host_tunnels.view(host)
    }

    /// Observe the synchronous wake request even if the actor hasn't yet
    /// been scheduled to dial. A dial count alone misses that ordering.
    #[cfg(test)]
    pub(crate) fn nudge_revision(&self, host: HostId) -> u64 {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        map.actors[&host].nudge.borrow().revision
    }

    /// Withdraw only an already accepted connection after a changed save.
    /// The route holds the host write lock and bumps the feed for the save.
    /// An attempt still dialing will read the new list itself. Going through
    /// Retry here would also lift sign-in freezes and wake parked hosts.
    pub(crate) fn host_tunnels_changed(&self, host: HostId) {
        let withdrawn = {
            let map = self.actors.lock().expect("actor map mutex poisoned");
            let Some(handle) = map.actors.get(&host) else {
                return;
            };
            let mut withdrawn = None;
            handle.status.send_if_modified(|status| {
                if status.hold.is_some() || handle.nudge.is_closed() {
                    return false;
                }
                withdrawn = status.take_supervisor_client();
                if withdrawn.is_none() {
                    return false;
                }
                // The same token guards the initial Connected publication.
                // Changing it here closes the gap between loading and serving.
                // The actor will already see Connecting when it next logs.
                if status.state.phase() != "connecting" {
                    info!(
                        host,
                        kind = ?handle.row.kind,
                        destination = display_destination(&handle.row),
                        from = status.state.phase(),
                        to = "connecting",
                        "outbound tunnels changed, reconnecting the host"
                    );
                }
                status.incarnation = self
                    .incarnations
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                status.live_sessions = None;
                status.connection_failure = None;
                status.retry_probe = None;
                status.state = HostState::Connecting {
                    attempt: 0,
                    stage: ConnectionStage::WaitingToConnect,
                    last_error: None,
                };
                handle.nudge(true, None);
                true
            });
            withdrawn
        };
        // Closing this channel leaves the shared SSH master available.
        retire_withdrawn(withdrawn);
    }

    /// Re-read ownership under the ordinary provisioning lock before I/O.
    pub(crate) fn store(&self) -> &HelmStore {
        &self.store
    }

    /// The fleet's revision counter — what the invalidation socket
    /// subscribes to, and what the REST edge's own publishers (host edits,
    /// launch-history writes, provisioning progress) bump.
    ///
    /// Handed out as the `Arc` rather than as a borrow because a subscriber
    /// outlives the request that created it: the socket task holds this for
    /// as long as a client stays connected.
    pub fn events(&self) -> &Arc<FleetEvents> {
        &self.events
    }

    /// Activity survives actor replacement but starts fresh with the helm.
    pub(crate) fn activity(&self) -> &activity::HostActivity {
        &self.activity
    }

    /// The seat a GUI's UI channel holds; see [`UiSeat`].
    pub fn ui_seat(&self) -> &UiSeat {
        &self.ui_seat
    }

    /// Reconcile the running actors against the registry: start one for
    /// every row that has none, stop the ones whose row is gone, and
    /// refresh the registry facts snapshots are rendered from.
    ///
    /// Called at startup and after every host add, edit, and remove that
    /// `/api/hosts` performs. Idempotent, so a caller that is unsure whether
    /// anything changed can simply call it.
    ///
    /// An EDITED row keeps its actor but NOT its connection: a change to
    /// any of the fields that decide how the host is reached
    /// ([`reconfigured`]) tears the current connection down, publishes a
    /// non-connected state alongside the new row, and hands the actor a
    /// fresh active-retry window. All three parts are load-bearing. Keeping
    /// the old connection — the behavior this replaced — means an edit
    /// silently does nothing until the connection happens to drop, so a
    /// user fixing a wrong destination sees their fix not take; publishing
    /// the state here rather than leaving it to the actor is what keeps
    /// [`HostSnapshot`]'s new-row/old-state pairing impossible; and the
    /// fresh window is the same rule freeze resolution already follows,
    /// generalized — an explicit user action deserves the ladder rather
    /// than a re-probe wait.
    ///
    /// Serialized against itself end to end (see [`Self::reconcile`]), so
    /// no two callers can reconcile from different reads of the registry.
    ///
    /// Removed rows retire their published transport even if a caller still
    /// holds a client clone. This withdraws access; it does not stop the
    /// remote supervisor or its sessions.
    pub async fn sync_registry(&self) -> anyhow::Result<()> {
        self.sync_registry_with_startup(false).await
    }

    /// Only initial registry population confers startup focus eligibility. Hosts added or revived later may have
    /// their own explicit UI action, even when they have never connected before.
    async fn sync_registry_with_startup(&self, startup: bool) -> anyhow::Result<()> {
        let _reconcile = self.reconcile.lock().await;
        let rows = self.store.list_hosts().await?;
        let mut map = self.actors.lock().expect("actor map mutex poisoned");
        // Checked in the same hold the insertions below happen in, which is
        // what makes "a reconcile cannot outlive a shutdown" true by
        // construction rather than by timing: this call may well have read
        // the registry BEFORE the shutdown drained the map.
        if map.shut_down {
            info!("the connection manager is shut down; skipping registry reconciliation");
            return Ok(());
        }
        // Whether this reconcile changed the fleet's SHAPE — a host gained
        // or lost an actor, or one was retargeted. Accumulated rather than
        // published per decision so a reconcile that touches five rows is
        // one invalidation, and so a reconcile that changes NOTHING (the
        // idempotent call every host mutation makes afterwards, including
        // the ones that failed) wakes no client at all.
        let mut shape_changed = false;
        let live: std::collections::HashSet<HostId> = rows.iter().map(|row| row.id).collect();
        map.removals.retain(|id, _| live.contains(id));
        let mut withdrawn = Vec::new();
        map.actors.retain(|id, handle| {
            if live.contains(id) {
                return true;
            }
            shape_changed = true;
            // The row is gone. Aborting is safe mid-anything: see the
            // module docs on why an actor has no state that can be left
            // half-applied. Its cache rows are already gone too, cascaded
            // by the store's own delete.
            info!(
                host = *id,
                "stopping the connection actor for a removed host"
            );
            // A task abort does not close client clones retained by a caller.
            // Withdraw first, then retire after releasing the map lock.
            handle.status.send_modify(|status| {
                if let Some(client) = status.withdraw_connection() {
                    withdrawn.push(client);
                }
            });
            handle.task.abort();
            // The aborted actor never reaches its own withdrawal at the end
            // of `serve`, and the removed rows cascade past
            // `attention::cleared_marks`, so withdraw the host's held alerts here.
            self.ntfy.cancel_host(*id);
            self.late_successes.forget_host(*id);
            false
        });
        // Handles released as this reconcile installs them; the actors
        // stay dormant until every map decision is made (see
        // `ActorHandle::start`).
        let mut started: Vec<tokio::sync::oneshot::Sender<()>> = Vec::new();
        for row in rows {
            match map.actors.entry(row.id) {
                std::collections::hash_map::Entry::Occupied(mut existing) => {
                    let handle = existing.get_mut();
                    let dead = matches!(handle.status.borrow().state, HostState::Retired { .. })
                        || handle.task.is_finished()
                        || handle.nudge.is_closed();
                    if dead {
                        // An entry whose actor is GONE cannot be edited,
                        // nudged, or reconfigured — there is nothing there
                        // to receive any of it. The shape this replaces
                        // overwrote the retired state with `connecting` and
                        // nudged a dropped receiver, so an edit to a
                        // retired host left it stuck in a phase that would
                        // never advance and never retry: visibly
                        // "connecting", permanently, with a control that
                        // did nothing. Respawning is the only coherent
                        // answer, and it applies whether or not the row
                        // changed — a reconcile that noticed a dead actor
                        // and left it dead would be no better.
                        info!(
                            host = row.id,
                            kind = ?row.kind,
                            destination = display_destination(&row),
                            "the host's connection actor is gone; respawning it"
                        );
                        let mut replacement = self.spawn_actor(row, false);
                        Self::carry_host_status(handle, &replacement);
                        if let Some(start) = replacement.start.take() {
                            started.push(start);
                        }
                        let previous = existing.insert(replacement);
                        // "Dead" includes an actor that already dropped its
                        // nudge receiver while its supervisor task has not
                        // yet run the retirement that would withdraw and
                        // retire the published client. Aborting that task
                        // skips it, and a client clone a caller still holds
                        // would keep the old transport answering. So the
                        // client is withdrawn here and retired with the
                        // others once the map lock is released.
                        previous.status.send_modify(|status| {
                            if let Some(client) = status.withdraw_connection() {
                                withdrawn.push(client);
                            }
                        });
                        previous.task.abort();
                        shape_changed = true;
                        continue;
                    }
                    if reconfigured(&handle.row, &row) {
                        // Carries `from`/`to` because this line IS the
                        // phase transition for an edited host: the actor's
                        // own transition log would see the phase already
                        // set to `connecting` by the publish below and say
                        // nothing, so without these fields the reconnection
                        // trail would show a host moving from connected to
                        // connected with no account of what happened in
                        // between.
                        info!(
                            host = row.id,
                            kind = ?row.kind,
                            destination = display_destination(&row),
                            from = handle.status.borrow().state.phase(),
                            to = "connecting",
                            "the host's connection settings changed; reconnecting to the edited \
                             configuration"
                        );
                        handle.row = row;
                        // The published client goes with the old row. It
                        // must not remain routable for even the interval
                        // before the nudge lands, since a session operation
                        // sent onto it would reach the host the user just
                        // stopped pointing at — and it is retired below
                        // rather than merely dropped, because an answer
                        // still being assembled on it would otherwise keep
                        // the connection alive and deliver a fleet reply
                        // attributed to a row that now points somewhere
                        // else.
                        let mut withdrawn = None;
                        handle.status.send_modify(|status| {
                            status.takeover = None;
                            status.connection_failure = None;
                            status.missing_resource = None;
                            status.state = HostState::Connecting {
                                attempt: 0,
                                stage: ConnectionStage::WaitingToConnect,
                                last_error: None,
                            };
                            withdrawn = status.withdraw_connection();
                            // Retargeting drops an identity-less host's
                            // in-memory list with its connection: those
                            // sessions belonged to the address the user
                            // just stopped pointing at.
                            status.live_sessions = None;
                            // A retarget invalidates every outstanding
                            // claim by definition: the client is gone and
                            // what answers next may be a different machine
                            // entirely.
                            status.incarnation = self
                                .incarnations
                                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        });
                        retire_withdrawn(withdrawn);
                        handle.nudge(true, None);
                        shape_changed = true;
                    } else {
                        // An alias edit needs no reconnection, but every open
                        // client displays the alias, so it is announced
                        // HERE, by whichever reconcile first applies it.
                        // Leaving that to the editing handler lost the
                        // announcement whenever an unrelated reconcile
                        // applied the edit first: the handler then saw
                        // nothing change. Only the alias is compared: the
                        // row's other non-dialing fields (the learned
                        // identity, the cache's truncation flag) are written
                        // by the actor and store themselves, which announce
                        // them, so comparing them here would make the first
                        // reconcile after a connection a spurious wakeup and
                        // break the idempotent reconcile's silence.
                        if handle.row.alias != row.alias {
                            shape_changed = true;
                        }
                        handle.row = row;
                    }
                }
                std::collections::hash_map::Entry::Vacant(slot) => {
                    let mut fresh = self.spawn_actor(row, startup);
                    if let Some(start) = fresh.start.take() {
                        started.push(start);
                    }
                    slot.insert(fresh);
                    shape_changed = true;
                }
            }
        }
        // Released only once every map decision is made and the lock is
        // gone: an actor that started mid-reconcile could publish over a
        // handle this pass is about to replace.
        drop(map);
        // Published after the lock is released and before the actors run:
        // a client that re-reads on this revision sees the new host list
        // (the registry write is already committed, and snapshots come off
        // the map this pass has finished editing), and whatever the fresh
        // actors go on to discover arrives as their own transitions.
        for client in withdrawn {
            retire_withdrawn(Some(client));
        }
        if shape_changed {
            self.events.bump();
        }
        for start in started {
            let _ = start.send(());
        }
        Ok(())
    }

    /// Preserve host-level exclusion, Running evidence and any unresolved
    /// identity conflict when replacing an actor.
    ///
    /// Compare the conflict with the replacement's recorded identity.
    /// First contact updates the database and can leave the previous
    /// handle's row with no identity even after a later dial found a conflict.
    ///
    /// Call under the actor-map lock, with the replacement's start gate still
    /// closed. Reading the current entry here includes holds acquired while
    /// a revival was awaiting the registry. Parking is task-local: the new
    /// actor must acknowledge the inherited hold itself.
    fn carry_host_status(previous: &ActorHandle, replacement: &ActorHandle) {
        let same_entry = same_entry(&previous.row, &replacement.row);
        let previous = previous.status.borrow();
        replacement.status.send_modify(|status| {
            if same_entry && previous.unresolved_identity_conflict == replacement.row.host_identity
            {
                status.unresolved_identity_conflict = previous.unresolved_identity_conflict.clone();
            }
            status.running_seen_at = previous.running_seen_at;
            status.environment_status = previous.environment_status.clone();
            if same_entry {
                status.missing_resource = previous.missing_resource.clone();
            }
            if let Some(hold) = previous.hold {
                status.hold = Some(hold);
                status.state = previous.state.clone();
                status.parked = None;
            }
        });
    }

    /// Start one dormant actor and hand back the manager's handle on it.
    /// The caller installs it and transfers host status (see [`Self::carry_host_status`])
    /// before releasing its start gate.
    fn spawn_actor(&self, row: HostRow, startup: bool) -> ActorHandle {
        let status = Arc::new(watch::Sender::new(ActorStatus {
            unresolved_identity_conflict: None,
            environment_status: None,
            missing_resource: None,
            setting_up_tunnels: Default::default(),
            connection_failure: None,
            retry_probe: None,
            state: HostState::Connecting {
                attempt: 0,
                stage: ConnectionStage::WaitingToConnect,
                last_error: None,
            },
            client: None,
            dialed_peer: None,
            running_seen_at: None,
            takeover: None,
            live_sessions: None,
            // Zero means no incarnation has been published. No claim can ever carry it,
            // because a claim is only made against a published client.
            incarnation: 0,
            refusal_attempt: 0,
            prompted_sign_in: None,
            list_truncated: false,
            complete_list_of: None,
            hold: None,
            parked: None,
        }));
        let (nudge_tx, nudge_rx) = watch::channel(Nudge::default());
        let (refresh_tx, refresh_rx) = watch::channel(0u64);
        // The actor waits on this before doing ANYTHING. Spawning happens
        // outside the actor-map lock (spawning under a std mutex would mean
        // holding it across a task start), so without a gate a freshly
        // spawned actor could dial, connect, and publish before the caller
        // has decided whether to keep it — and the loser of a slot
        // arbitration would then be a second live connection to the same
        // host, publishing over the winner. Dormant until inserted is what
        // makes "reserve the slot, then release" a real ordering rather
        // than a hopeful one.
        let (gate_tx, gate_rx) = tokio::sync::oneshot::channel::<()>();
        let cache_lock = self.cache_lock_entry(row.id);
        let seed_epoch = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let actor = HostActor {
            manager: self.self_ref.clone(),
            ntfy: self.ntfy.clone(),
            id: row.id,
            store: self.store.clone(),
            transport: Arc::clone(&self.transport),
            providers: self.providers.clone(),
            credential_delivery: self.credential_delivery.clone(),
            host_tunnels: Arc::clone(&self.host_tunnels),
            cadence: self.cadence.clone(),
            status: Arc::clone(&status),
            #[cfg(test)]
            duplicate_gate: Arc::clone(&self.duplicate_gate),
            #[cfg(test)]
            refresh_gate: Arc::clone(&self.refresh_gate),
            #[cfg(test)]
            connect_gate: Arc::clone(&self.connect_gate),
            #[cfg(test)]
            refusal_gate: Arc::clone(&self.refusal_gate),
            destination: Mutex::new(display_destination(&row)),
            ssh_capability: Mutex::new(None),
            cache_lock: Arc::clone(&cache_lock),
            seed_epoch: Arc::clone(&seed_epoch),
            incarnations: Arc::clone(&self.incarnations),
            attempts: Arc::clone(&self.attempts),
            events: Arc::clone(&self.events),
            agent_requests: Arc::clone(&self.agent_requests),
            foreign_seal: std::sync::atomic::AtomicBool::new(false),
        };
        // One span per actor, entered for the task's whole life: R-X0VQ2
        // wants a reconnection trail whose every line names the host, and
        // a span is how that becomes a property of the code's structure
        // rather than a field every call site must remember to attach.
        //
        // The DESTINATION is deliberately not in the span even though it
        // reads like span-shaped context: a span's fields are fixed when it
        // is created, so a destination recorded here would keep naming the
        // host's original address for the actor's whole life — including in
        // the very lines describing the reconnection to its NEW one. The
        // actor attaches it per event instead (see
        // [`HostActor::destination`]).
        let span = info_span!("host", host = row.id, kind = ?row.kind);
        let host = row.id;
        let kind = row.kind;
        let destination = display_destination(&row);
        let gated = {
            let row = row.clone();
            async move {
                // A dropped gate means the manager decided not to keep this
                // actor: it never runs at all, and its task ends here.
                if gate_rx.await.is_err() {
                    return ActorCompletion::NeverStarted;
                }
                actor
                    .run(row, NudgeReceiver::new(nudge_rx), refresh_rx, startup)
                    .await;
                ActorCompletion::Ran
            }
        };
        let actor_task = tokio::spawn(gated.instrument(span));
        // The handle the manager holds is a SUPERVISOR of the actor, not
        // the actor itself. Nothing else watches a spawned task, so an
        // actor that ends — by panicking, or by retiring itself when its
        // row disappears — would otherwise leave its last published status
        // registered forever, complete with a client nobody is serving.
        //
        // Aborting the supervisor aborts the actor with it: the guard below
        // is dropped when this task's future is, which is exactly what
        // cancellation does.
        let supervised = Arc::clone(&status);
        let incarnations = Arc::clone(&self.incarnations);
        let events = Arc::clone(&self.events);
        // Capture the guard before spawn: cancellation can drop this future
        // before its first poll, and a bare JoinHandle would detach the actor.
        let actor_abort = actor_task.abort_handle();
        let abort_actor = AbortOnDrop(actor_abort.clone());
        let task = tokio::spawn(async move {
            let _abort_actor = abort_actor;
            let reason = match actor_task.await {
                // A replacement that lost slot arbitration never entered
                // the actor. It published nothing, so it has no state to
                // retire and must not invalidate the fleet.
                Ok(ActorCompletion::NeverStarted) => return,
                Ok(ActorCompletion::Ran) => {
                    "the connection actor stopped because its registry row is gone"
                }
                // A cancelled actor is this manager stopping it on purpose
                // (shutdown, or the row's removal), and the handle goes
                // with it — there is nobody left to publish to.
                Err(error) if error.is_cancelled() => return,
                Err(_) => "the connection actor panicked; this entry is not being attempted",
            };
            warn!(
                host,
                kind = ?kind,
                destination = destination.as_str(),
                reason,
                "a host connection actor finished; retiring the entry"
            );
            // The client goes with the state, in one publish: an entry with
            // no actor must not stay routable for even the moment it would
            // take to clear them separately. Retired rather than merely
            // dropped, for the reason `retire_withdrawn` gives — and it
            // matters most here, since a panicked actor is exactly the case
            // where nobody else is left to tear its connection down.
            let mut withdrawn = None;
            supervised.send_modify(|status| {
                status.connection_failure = None;
                status.state = HostState::Retired {
                    reason: reason.to_string(),
                };
                withdrawn = status.withdraw_connection();
                status.live_sessions = None;
                status.incarnation =
                    incarnations.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
            retire_withdrawn(withdrawn);
            // A retirement is a state transition like any other, and one
            // the hosts panel must not have to poll for: the entry stops
            // being routable at this instant, and the window is showing it as
            // connected until told otherwise.
            events.bump();
        });
        ActorHandle {
            row,
            status,
            nudge: nudge_tx,
            refresh: refresh_tx,
            task,
            _abort_actor: AbortOnDrop(actor_abort),
            start: Some(gate_tx),
            cache_lock,
            seed_epoch,
        }
    }

    /// The current registry name for `host`, including any alias.
    ///
    /// Read from the row this manager holds, which [`Self::sync_registry`]
    /// keeps current, an alias edit included, without reconnecting the
    /// host. That is what a holder of an older copy of the row (a credential
    /// delivery's connection record) asks to name the host as it is now.
    /// `None` when the manager holds no entry for `host`, or holds a
    /// different registry entry under it than `entry_uuid` names.
    pub(crate) fn host_display_name(&self, host: HostId, entry_uuid: &str) -> Option<String> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let row = &map.actors.get(&host)?.row;
        (row.entry_uuid == entry_uuid).then(|| row.display_name())
    }

    /// Every host's registry facts plus its live connection state, ordered
    /// by [`HostId`] — the local row first, then ssh rows in registration
    /// order, matching [`HelmStore::list_hosts`].
    ///
    /// A point-in-time copy, never a live view: a caller rendering a hosts
    /// list wants one coherent picture, not a set of cells that can change
    /// underneath it mid-render.
    pub fn snapshots(&self) -> Vec<HostSnapshot> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let mut out: Vec<HostSnapshot> = map
            .actors
            .values()
            .map(|handle| {
                // ONE borrow for both, for the reason `live_sessions`
                // documents: a state and the list it implies must never be
                // read either side of a transition.
                let published = handle.status.borrow();
                let sealed = self.sealed_state(handle.row.id);
                HostSnapshot {
                    id: handle.row.id,
                    removal_outcome: map
                        .removals
                        .get(&handle.row.id)
                        .filter(|removal| removal.entry_uuid == handle.row.entry_uuid)
                        .and_then(|removal| removal.outcome.clone()),
                    environment_status: published.environment_status.clone(),
                    missing_resource: published.missing_resource.clone(),
                    entry_uuid: handle.row.entry_uuid.clone(),
                    kind: handle.row.kind,
                    is_session_owned: handle.row.is_session_owned(),
                    destination: handle.row.destination.clone(),
                    alias: handle.row.alias.clone(),
                    environment_name: handle.row.environment_name(),
                    // A sealed host shows its deletion, whatever its
                    // connection last published (see `sealed`).
                    connection_failure: if sealed.is_some() {
                        None
                    } else {
                        published.connection_failure.clone()
                    },
                    retry_probe: if sealed.is_some() {
                        None
                    } else {
                        published.retry_probe
                    },
                    state: sealed.unwrap_or_else(|| published.state.clone()),
                    live_sessions: published.live_sessions.clone(),
                    list_truncated: published.list_truncated,
                    incarnation: published.incarnation,
                }
            })
            .collect();
        out.sort_by_key(|snapshot| snapshot.id);
        out
    }

    /// Capture both sources for the unfiltered ceiling count from the same
    /// published moment. Every status borrow stays live until we have the
    /// whole scope, so concurrent live-only changes cannot mix old and new
    /// counts. The caller holds the cache transaction open during this read.
    /// Actors release status locks before any store write.
    pub(crate) fn session_limit_scope(&self) -> Option<(Vec<HostId>, usize)> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        if map.shut_down {
            return None;
        }
        let sources: Vec<_> = map
            .actors
            .iter()
            .map(|(&id, handle)| (id, handle.status.borrow()))
            .collect();
        let mut cached = Vec::new();
        let mut live_count = 0;
        for (id, status) in &sources {
            match &status.live_sessions {
                Some(sessions) => live_count += sessions.len(),
                None => cached.push(*id),
            }
        }
        Some((cached, live_count))
    }

    /// One host's live state AND its live connection, from a single read.
    ///
    /// The accessor a session operation uses (PLAN_M6.md item 5): route to
    /// `client` if it is `Some`, otherwise refuse naming `state`. Doing
    /// that from two separate reads is the bug this exists to make
    /// unavailable — the two would be read either side of a transition, so
    /// a caller could see `Connected` beside `None` (refusing an operation
    /// against a host that is up) or a stale client beside a non-connected
    /// state (routing onto a connection that is already gone). See
    /// [`HostStatus`].
    ///
    /// `None` means no actor is running for that id.
    pub fn status(&self, host: HostId) -> Option<HostStatus> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let handle = map.actors.get(&host)?;
        let published = handle.status.borrow();
        // A sealed host shows its deletion and routes nothing, whatever its
        // connection last published (see `sealed`).
        let sealed = self.sealed_state(host);
        Some(HostStatus {
            entry_uuid: handle.row.entry_uuid.clone(),
            is_session_owned: handle.row.is_session_owned(),
            name: handle.row.display_name(),
            kind: handle.row.kind,
            client: match sealed {
                Some(_) => None,
                None => published.client.clone(),
            },
            state: sealed.unwrap_or_else(|| published.state.clone()),
            dialed_peer: published.dialed_peer.clone(),
            live_sessions: published.live_sessions.clone(),
            list_truncated: published.list_truncated,
            list_complete: published.complete_list_of == Some(published.incarnation),
            incarnation: published.incarnation,
            refusal_attempt: published.refusal_attempt,
            prompted_sign_in: published.prompted_sign_in,
        })
    }

    /// The latest evidence the sandbox ran. Suspend reads it after the
    /// connection hold so a reply received while parking counts too.
    pub(crate) fn running_seen_at(&self, host: HostId) -> Option<i64> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let status = map.actors.get(&host)?.status.borrow();
        status.running_seen_at
    }

    /// One host's live state, or `None` if no actor is running for that id.
    ///
    /// For callers that want the state ALONE — a hosts list, a log line, a
    /// test assertion. Anything that also needs the connection must use
    /// [`Self::status`] instead of pairing this with a second read.
    pub fn state(&self, host: HostId) -> Option<HostState> {
        self.status(host).map(|status| status.state)
    }

    /// Use an actor's identity evidence only for the registry entry and
    /// connection coordinates it still serves. A destination edit can
    /// commit before the manager is told to retire the previous connection.
    fn actor_for_registry_row<'a>(map: &'a ActorMap, row: &HostRow) -> Option<&'a ActorHandle> {
        let handle = map.actors.get(&row.id)?;
        same_entry(&handle.row, row).then_some(handle)
    }

    /// Has this helm run seen this host contradict the identity recorded
    /// in `row`, with no connection or adoption since (R-CC2S1)? False for
    /// a row without a recorded identity, which the store blocks itself.
    pub(crate) fn has_unresolved_identity_conflict_for_row(&self, row: &HostRow) -> bool {
        let Some(recorded) = &row.host_identity else {
            return false;
        };
        let map = self.actors.lock().expect("actor map mutex poisoned");
        Self::actor_for_registry_row(&map, row).is_some_and(|handle| {
            handle.status.borrow().unresolved_identity_conflict.as_ref() == Some(recorded)
        })
    }

    /// Return the current state only if its identity evidence still applies
    /// to the registry row the caller is checking.
    pub(crate) fn state_for_registry_row(&self, row: &HostRow) -> Option<HostState> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let handle = Self::actor_for_registry_row(&map, row)?;
        let state = self
            .sealed_state(row.id)
            .unwrap_or_else(|| handle.status.borrow().state.clone());
        // A Retry started before Adopt can still publish a refusal about
        // the superseded installation on the same route.
        match &state {
            HostState::IdentityMismatch { recorded, .. }
            | HostState::IdentityUnverified { recorded }
                if row.host_identity.as_ref() != Some(recorded) =>
            {
                None
            }
            _ => Some(state),
        }
    }

    /// Wait until `host`'s state satisfies `predicate`, and return it.
    ///
    /// Exists because the interesting properties of this module are
    /// TRANSITIONS, and polling for them is how a test becomes either slow
    /// or flaky. Public rather than test-only because M6.75's event-stream
    /// work needs exactly this shape, because the `farhelm` crate's
    /// real-transport tests are written against it, and because an
    /// `adopt`-then-observe caller should not have to invent it.
    ///
    /// `None` means no actor is running for `host`, or its actor died —
    /// never a timeout, which is the caller's to impose.
    pub async fn wait_for_state(
        &self,
        host: HostId,
        mut predicate: impl FnMut(&HostState) -> bool,
    ) -> Option<HostState> {
        let mut status = {
            let map = self.actors.lock().expect("actor map mutex poisoned");
            map.actors.get(&host)?.status.subscribe()
        };
        let matched = status
            .wait_for(|status| predicate(&status.state))
            .await
            .ok()?;
        Some(matched.state.clone())
    }

    /// Record what a host just told us about ONE session, where the serving
    /// path will find it — against the connection the operation used.
    ///
    /// Every mutation whose reply carries a fresh `SessionInfo` goes
    /// through here ([`Self::edit_session`] serves the ones whose reply
    /// carries less): a create (so its session is routable at once) and a
    /// restart or rename (so the LIST reflects a completed mutation
    /// immediately rather than at the owning host's next refresh tick). The
    /// second case is not cosmetic — a restart that left the row reading
    /// `exited` for a poll interval is a user watching their own successful
    /// action appear to have failed.
    ///
    /// The two storage shapes are not a caller's concern and deliberately
    /// not a caller's choice: a host with an identity gets a durable
    /// single-row cache write, one without gets its in-memory list updated,
    /// and which of those applies is decided by the claim rather than by
    /// whoever is calling. That is what keeps the promise true for BOTH —
    /// before this, the identity-less case recorded nothing at all and every
    /// operation on a just-created session 404'd.
    ///
    /// Refuses — without writing — when the claim is stale: the host has no
    /// actor, or its published generation has moved on. The alternative is
    /// worse than a missed write, which merely costs one refresh interval.
    ///
    /// Accepts only payloads whose own and checkout-origin IDs were
    /// admitted by [`crate::store::CachedRow`]. The caller retains its existing
    /// best-effort reporting when constructing that payload fails; a cache seed
    /// cannot revise a remote mutation's successful result.
    ///
    /// Takes this host's cache lock and bumps its seed epoch, which is how
    /// a refresh whose drain predates this write learns not to overwrite it
    /// (see [`ActorHandle::seed_epoch`]).
    pub async fn remember_session(
        &self,
        claim: &SessionClaim,
        session: &crate::store::CachedRow,
    ) -> anyhow::Result<()> {
        let recording = self.recording(claim)?;
        let _writing = recording.cache_lock.lock().await;
        self.check_recording(claim, &recording)?;
        self.record_row(claim, &recording, session).await
    }

    /// Edit what the helm has recorded about ONE session, for a mutation whose
    /// reply proves a change but carries no `SessionInfo`: a Stop, or a tab
    /// opened or closed (R-86HKJ).
    ///
    /// `edit` gets the recorded row and may change only what the reply proves.
    /// Everything else waits for the host's next listing. The edit is written
    /// the way [`Self::remember_session`] writes a reply's row, under the same
    /// claim check and cache lock and with the same seed epoch, so a listing
    /// that started before the mutation is discarded instead of undoing the
    /// edit. The lock covers reading the row as well as writing it, so no other
    /// write to this host's rows falls in between.
    ///
    /// Without a recorded row this does nothing: the reply doesn't describe the
    /// session well enough to make one up, and the next listing brings it.
    pub async fn edit_session(
        &self,
        claim: &SessionClaim,
        session_id: &str,
        edit: impl FnOnce(&mut SessionInfo),
    ) -> anyhow::Result<()> {
        let recording = self.recording(claim)?;
        let _writing = recording.cache_lock.lock().await;
        self.check_recording(claim, &recording)?;
        let recorded = match &claim.identity {
            Some(_) => self.store.cached_session(claim.host, session_id).await?,
            None => recording
                .status
                .borrow()
                .live_sessions
                .as_ref()
                .and_then(|live| live.iter().find(|row| row.id == session_id).cloned()),
        };
        let Some(mut row) = recorded else {
            return Ok(());
        };
        edit(&mut row);
        let row = crate::store::CachedRow::new(claim.host, row)
            .map_err(|problem| anyhow::anyhow!("{problem}"))?;
        self.record_row(claim, &recording, &row).await
    }

    /// The handles a write to `claim`'s host records through, or an error when
    /// the registry no longer has an actor for it.
    fn recording(&self, claim: &SessionClaim) -> anyhow::Result<Recording> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let Some(handle) = map.actors.get(&claim.host) else {
            return Err(anyhow::Error::new(ManagerError::NoSuchHost(claim.host)));
        };
        Ok(Recording {
            status: Arc::clone(&handle.status),
            cache_lock: Arc::clone(&handle.cache_lock),
            seed_epoch: Arc::clone(&handle.seed_epoch),
        })
    }

    /// Refuse a write whose claim is stale. Called with the host's cache lock
    /// held.
    fn check_recording(&self, claim: &SessionClaim, recording: &Recording) -> anyhow::Result<()> {
        // Re-read the CURRENT map entry, not the handle captured above: a
        // detached handle's status sender stays perfectly usable after its
        // entry has been replaced, so a write validated against the clone
        // would land on a host whose actor has since been retired, edited,
        // and respawned. The incarnation token is never reused, so this
        // second look also rules out a replacement that happens to have
        // reached the same point in its own life.
        if !self.claim_is_current(claim, &recording.status) {
            anyhow::bail!(
                "host {}'s connection changed between the operation and its cache write; the \
                 next refresh will catch up",
                claim.host
            );
        }
        Ok(())
    }

    /// Write one row where the serving path finds it, advance the seed epoch
    /// and raise the change event: the common half of
    /// [`Self::remember_session`] and [`Self::edit_session`].
    ///
    /// The caller holds the host's cache lock and has checked the claim under
    /// it ([`Self::check_recording`]).
    async fn record_row(
        &self,
        claim: &SessionClaim,
        recording: &Recording,
        session: &crate::store::CachedRow,
    ) -> anyhow::Result<()> {
        // Whether this write left the serving path saying something
        // different than it did a moment ago — the invalidation feed's
        // changed-only rule applied to a single-row write. A retried create
        // that re-records a byte-identical row is the case this exists for:
        // it is a successful mutation that changed nothing anyone could
        // observe, and making the UI channel re-run every pushed read for it
        // would be noise.
        let mut changed = false;
        match &claim.identity {
            Some(identity) => {
                // The durable path's second line of defense is the store's
                // own identity binding, which refuses a write whose
                // identity is no longer the row's — so a connection that
                // drops between this check and the commit cannot file a
                // session under an install that has since been adopted
                // away. The check above narrows the window; the binding is
                // what closes it.
                changed = self
                    .store
                    .remember_session(claim.host, identity, session)
                    .await?;
            }
            None => {
                // The in-memory path has no such binding, so the check and
                // the insert happen INSIDE one status mutation. Split apart
                // they were a race with teeth: a disconnect between them
                // republished sessions onto a host that was no longer
                // connected, where nothing would ever clear them except
                // another connection.
                let mut refused = None;
                recording.status.send_modify(|status| {
                    if status.incarnation != claim.incarnation {
                        refused = Some("the host reconnected");
                        return;
                    }
                    if status.client.is_none() {
                        refused = Some("the host is no longer connected");
                        return;
                    }
                    if status.live_sessions.is_none() {
                        refused = Some("the host no longer serves from memory");
                        return;
                    }
                    let mut entries = status
                        .live_sessions
                        .as_ref()
                        .map(|live| live.as_ref().clone())
                        .unwrap_or_default();
                    // Same merge rule as the durable path, applied where
                    // this path's "previous value" lives. A provisional
                    // `Unknown` preserves the prior status (R-PR742), and
                    // `last_activity_at` may not walk backwards. See
                    // `merge_cached_session`. Two call sites, one
                    // predicate, so the two storage shapes cannot come to
                    // disagree about what a mutation's reply is evidence
                    // of.
                    let mut session = session.info().clone();
                    if let Some(previous) =
                        entries.iter().find(|existing| existing.id == session.id)
                    {
                        merge_cached_session(previous, &mut session);
                    }
                    let session = &session;
                    entries.retain(|existing| existing.id != session.id);
                    // Inserted at the position creation order would give
                    // rather than pushed, so a re-record of an unchanged
                    // session lands where it was on a host that lists in
                    // creation order (the common case) and `changed` below
                    // stays a value comparison. Nothing downstream depends
                    // on the order — the merged list re-sorts every host's
                    // rows, and a drain publishes the peer's own sequence
                    // verbatim — so this is a determinism nicety, not a
                    // sorted-list invariant anything may lean on.
                    let at = entries.partition_point(|existing| {
                        creation_order(existing.created_at, &existing.id)
                            < creation_order(session.created_at, &session.id)
                    });
                    entries.insert(at, session.clone());
                    // The same bound a drain obeys, held by eviction rather
                    // than by refusing the new row, with the victim chosen
                    // by the rule the durable path uses too (see
                    // `eviction_victim`). The published flag records that
                    // this list no longer holds everything known — the same
                    // statement a capped drain makes.
                    if entries.len() > farhelm_proto::LIST_SESSIONS_CAP {
                        let victim = eviction_victim(
                            entries
                                .iter()
                                .map(|entry| (entry.created_at, entry.id.as_str())),
                            &session.id,
                        )
                        .map(str::to_owned);
                        if let Some(victim) = victim {
                            entries.retain(|entry| entry.id != victim);
                        }
                        status.list_truncated = true;
                    }
                    changed = status.live_sessions.as_deref() != Some(&entries);
                    status.live_sessions = Some(Arc::new(entries));
                });
                if let Some(refused) = refused {
                    anyhow::bail!(
                        "host {}'s session could not be recorded in memory: {refused}",
                        claim.host
                    );
                }
            }
        }
        // AFTER the write, so a refresh that reads the epoch and then takes
        // the lock cannot see the bump without also seeing the write.
        recording
            .seed_epoch
            .fetch_add(1, std::sync::atomic::Ordering::Release);
        // A create, a restart, or a rename that actually recorded something
        // is exactly what the goal promises arrives in the window without a
        // refresh when an agent or the command line made it — the caller
        // that made the change already has the reply in hand.
        if changed {
            self.events.bump();
        }
        // A provisional `Unknown` in a mutation reply leaves a cached
        // definite status or authoritative `Unknown` intact (R-PR742).
        // Even when we have neither, a fresh listing can settle the
        // question. Ask for it now. Without this the
        // no-degrade rule pays for its own correctness with a visible lag —
        // a restart of an exited session goes on reading `exited` until the
        // next tick, which is a successful action looking like a failed one
        // for as long as the cadence says.
        //
        // Sent AFTER the epoch bump, and that ordering is load-bearing: the
        // woken drain samples the epoch when it starts, so it starts after
        // the bump and therefore COMMITS, where a pre-seed snapshot would
        // correctly decline and leave the lag exactly where it was.
        //
        // An authoritative `Unknown` needs none of this: it was recorded
        // above as the answer, and the next listing would only repeat it.
        if session.info().has_provisional_unknown_status() {
            self.refresh_now(claim.host);
        }
        Ok(())
    }

    /// Drop one session from where the serving path finds it — the
    /// delete's counterpart to [`Self::remember_session`].
    ///
    /// A delete's reply carries no `SessionInfo`, but it carries the one
    /// fact that matters: the session is gone. The merged list is served
    /// from what the helm has recorded, so a delete that recorded nothing
    /// leaves the row listed until the owning host's next refresh — and a
    /// client that deletes and immediately re-creates then sees BOTH, which
    /// is indistinguishable from a duplicate and is exactly how the old browser
    /// suite found this.
    ///
    /// Same claim discipline, same lock, same epoch bump as a seed or an edit
    /// ([`Self::edit_session`]): a delete that took a different path would be
    /// one more place for the refresh-versus-mutation ordering to be got
    /// wrong.
    pub async fn forget_session(
        &self,
        claim: &SessionClaim,
        session_id: &str,
    ) -> anyhow::Result<()> {
        let recording = self.recording(claim)?;
        let _writing = recording.cache_lock.lock().await;
        self.check_recording(claim, &recording)?;
        // Same changed-only rule as a seed: forgetting a row that was not
        // there is a successful delete that changed nothing observable.
        let mut changed = match &claim.identity {
            Some(identity) => {
                self.store
                    .forget_session(claim.host, identity, session_id)
                    .await?
            }
            None => false,
        };
        recording.status.send_modify(|status| {
            // A durable write awaited above may outlive its connection. Keep
            // the in-memory update under one current-incarnation check.
            if status.incarnation != claim.incarnation || status.client.is_none() {
                return;
            }
            if claim.identity.is_none()
                && let Some(live) = status.live_sessions.as_ref()
            {
                let mut entries = live.as_ref().clone();
                entries.retain(|existing| existing.id != session_id);
                changed = entries.len() != live.len();
                status.live_sessions = Some(Arc::new(entries));
            }
        });
        recording
            .seed_epoch
            .fetch_add(1, std::sync::atomic::Ordering::Release);
        if changed {
            self.events.bump();
        }
        Ok(())
    }

    /// Hold this host's cache-write lock — the one every writer of its
    /// durable state already takes ([`Self::remember_session`],
    /// [`Self::edit_session`], [`Self::forget_session`], and the actor's own
    /// refresh commit).
    ///
    /// Exists for the REGISTRY writes that must not interleave with those
    /// writers: a retarget or a removal takes it so the row cannot move under
    /// a cache write in flight. Hold it only briefly; a long holder stalls the
    /// host's session list. Provisioning runs use
    /// [`Self::host_provision_lock`] instead, which registry edits take first.
    ///
    /// `None` until a registered row first needs a lock, or after its removal. A stopped
    /// actor does not discard the lock: a later replacement must still wait
    /// for existing writers. The guard is OWNED so a caller can hold it
    /// across the awaits its own transaction needs.
    ///
    /// Safe to hold across [`Self::sync_registry`]: reconciling takes the
    /// reconcile lock and the actor map, never this one.
    pub async fn host_write_lock(&self, host: HostId) -> Option<tokio::sync::OwnedMutexGuard<()>> {
        let cache_lock = self
            .cache_locks
            .lock()
            .expect("cache lock map mutex poisoned")
            .get(&host)
            .map(|locks| Arc::clone(&locks.write))?;
        Some(cache_lock.lock_owned().await)
    }

    /// Hold a route stable while a probe or detached sign-in can start its
    /// own master. A mode change takes this exclusively before retiring old masters.
    /// Keep it with the cache lock so both survive actor replacement.
    /// Call only with the ID of a registry row, including before its first actor is installed.
    pub(crate) fn ssh_route_lock(&self, host: HostId) -> Arc<tokio::sync::RwLock<()>> {
        self.cache_locks
            .lock()
            .expect("host lock map mutex poisoned")
            .entry(host)
            .or_default()
            .ssh_route
            .clone()
    }

    /// Return the cache-write lock for a host, creating it on the first actor
    /// incarnation and reusing it across every later replacement.
    fn cache_lock_entry(&self, host: HostId) -> Arc<tokio::sync::Mutex<()>> {
        self.cache_locks
            .lock()
            .expect("cache lock map mutex poisoned")
            .entry(host)
            .or_default()
            .write
            .clone()
    }

    /// Forget a removed host's lock after `stop_actor` has serialized with
    /// every possible replacement. Call only after the registry deletion
    /// succeeded; stopping a still-registered actor must retain its lock.
    pub(crate) fn forget_cache_lock(&self, host: HostId) {
        self.cache_locks
            .lock()
            .expect("cache lock map mutex poisoned")
            .remove(&host);
    }

    /// Hold this host's provisioning lock: a confirmed install or update
    /// holds it for its whole run, and retarget, alias and removal take it
    /// (before [`Self::host_write_lock`]) so the registry cannot move out from
    /// under a frozen host plan.
    ///
    /// Separate from the cache-write lock so a long run never stalls the
    /// host's session write-backs and refreshes, which take only that one:
    /// R-F39XV lets registry edits wait for an install or update, and R-1QVQG
    /// never lets the session list wait. Stable across actor replacement; see
    /// [`Self::provision_locks`].
    pub async fn host_provision_lock(&self, host: HostId) -> ProvisionLockGuard {
        let provision_lock = self.provision_lock_entry(host);
        ProvisionLockGuard {
            host,
            activity: Some(self.activity.mutation(host)),
            locks: Arc::clone(&self.provision_locks),
            guard: Some(provision_lock.lock_owned().await),
        }
    }

    /// Record that `host`'s supervisor reported a seal, and wake the
    /// finisher. A host already recorded keeps its state: a failed
    /// destruction stays failed until Retry, however often the seal is
    /// reported again.
    pub(crate) fn note_sealed(&self, host: HostId) {
        let fresh = {
            let mut sealed = self.sealed.lock().expect("sealed host map mutex poisoned");
            let fresh = !sealed.contains_key(&host);
            sealed.entry(host).or_insert(SealedHost::Pending);
            fresh
        };
        if fresh {
            self.sealed_wake.notify_one();
            self.events.bump();
        }
    }

    /// Record that an attempt to destroy `host`'s sealed environment is
    /// starting: shown as deleting, with no failure, until its outcome is
    /// recorded. Unlike [`Self::note_sealed`], this clears an earlier failure,
    /// which only an actual attempt (the user's Delete, Retry, the finisher)
    /// may do; a listing reporting the seal again never retries on its own.
    pub(crate) fn sealed_attempt(&self, host: HostId) {
        self.sealed
            .lock()
            .expect("sealed host map mutex poisoned")
            .insert(host, SealedHost::Pending);
        self.events.bump();
    }

    /// Record how destroying a sealed host's environment went: a failure
    /// (its reason) is shown and waits for Retry; `None`, the host is gone
    /// and forgotten here too.
    pub(crate) fn sealed_outcome(&self, host: HostId, failure: Option<String>) {
        {
            let mut sealed = self.sealed.lock().expect("sealed host map mutex poisoned");
            match failure {
                Some(reason) => {
                    sealed.insert(host, SealedHost::Failed(reason));
                }
                None => {
                    sealed.remove(&host);
                }
            }
        }
        self.events.bump();
    }

    /// Supersede an earlier removal before trying even the provisioning lock.
    /// A busy refusal is itself a newer answer. Untagged callers can also
    /// supersede an attempt, but have no outcome to publish.
    pub(crate) fn begin_removal(
        &self,
        host: HostId,
        request: Option<String>,
        action: farhelm_proto::ui_channel::RemovalAction,
    ) -> Option<Arc<str>> {
        let mut map = self.actors.lock().expect("actor map mutex poisoned");
        let row = &map.actors.get(&host)?.row;
        if row.kind.is_reserved_local() || row.kind.removal_deletes_machine() {
            return None;
        }
        let entry_uuid = row.entry_uuid.clone();
        let old = map.removals.remove(&host);
        let request = request.map(Arc::<str>::from);
        if let Some(request) = &request {
            map.removals.insert(
                host,
                Removal {
                    action,
                    entry_uuid,
                    request: Arc::clone(request),
                    outcome: None,
                },
            );
        }
        drop(map);
        if old.is_some_and(|old| old.outcome.is_some()) {
            self.events.bump();
        }
        request
    }

    /// Only the waiter can establish that a request outlasted its reply.
    /// Publish progress then, followed by the reason if it fails. Neither
    /// publication can create a slot after replacement or teardown.
    pub(crate) fn publish_removal(&self, host: HostId, request: &Arc<str>, reason: Option<String>) {
        let mut map = self.actors.lock().expect("actor map mutex poisoned");
        let Some(removal) = map.removals.get_mut(&host) else {
            return;
        };
        if Arc::ptr_eq(&removal.request, request) {
            removal.outcome = Some(farhelm_proto::ui_channel::RemovalOutcome {
                action: removal.action,
                request: request.to_string(),
                reason,
            });
            drop(map);
            self.events.bump();
        }
    }

    /// Publish how a tagged Resume of `host` ended, replacing whatever an
    /// earlier one left, and bump the fleet feed so the UI channel re-reads
    /// the hosts list and pushes the changed entry.
    ///
    /// The caller decides what counts as terminal; see
    /// `tensorlake::lifecycle::record_wake`, the only caller (from
    /// `bounded`), for why a busy refusal is not recorded.
    ///
    /// Last writer wins, and that is safe although the record lands after the
    /// Resume released the host's provisioning lock: nothing awaits between
    /// that release and this insert, while a second Resume of the host has to
    /// finish a store read and its provider's calls before it can record, so a
    /// later Resume's outcome is never overwritten by an earlier one's.
    pub(crate) fn record_wake_outcome(
        &self,
        host: HostId,
        outcome: farhelm_proto::ui_channel::WakeOutcome,
    ) {
        self.wake_outcomes
            .lock()
            .expect("wake outcome map mutex poisoned")
            .insert(host, outcome);
        self.events.bump();
    }

    /// The latest tagged Resume outcome recorded for `host`, if any (see
    /// [`Self::wake_outcomes`]).
    pub(crate) fn wake_outcome(
        &self,
        host: HostId,
    ) -> Option<farhelm_proto::ui_channel::WakeOutcome> {
        self.wake_outcomes
            .lock()
            .expect("wake outcome map mutex poisoned")
            .get(&host)
            .cloned()
    }

    /// Drop a removed host's recorded Resume outcome; called by the shared
    /// removal of a registered host (`delete_registered_host`).
    ///
    /// Host ids are never reused (`store::HostId`), and the hosts list shows
    /// only registered hosts, so a leftover entry (a registration rolled back
    /// by another path, say) could never reach another host or a list; this
    /// only keeps the map from growing with every removed host. No bump: the
    /// host's entry leaves the hosts list with its removal.
    pub(crate) fn forget_wake_outcome(&self, host: HostId) {
        self.wake_outcomes
            .lock()
            .expect("wake outcome map mutex poisoned")
            .remove(&host);
    }

    /// Whether `host` is sealed and its last destruction failed: the one
    /// state in which the deletion Retry may destroy it without a fresh
    /// confirmation.
    pub(crate) fn sealed_failed(&self, host: HostId) -> bool {
        matches!(
            self.sealed
                .lock()
                .expect("sealed host map mutex poisoned")
                .get(&host),
            Some(SealedHost::Failed(_))
        )
    }

    /// What a host in the seal record shows instead of its connection's own
    /// state (see `sealed`), or `None` for every other host.
    fn sealed_state(&self, host: HostId) -> Option<HostState> {
        self.sealed
            .lock()
            .expect("sealed host map mutex poisoned")
            .get(&host)
            .map(|sealed| HostState::Deleting {
                failure: match sealed {
                    SealedHost::Pending => None,
                    SealedHost::Failed(reason) => Some(reason.clone()),
                },
            })
    }

    /// Whether `host`'s supervisor has reported a seal this helm has not yet
    /// finished acting on: its environment is to be destroyed.
    ///
    /// Host removal uses this to preserve the latest deletion outcome.
    /// Setting a Tensorlake sandbox up again is refused.
    /// A seal outlives the provisioning lock, including after a failed
    /// deletion. It rules out Suspend and Resume (R-GF2WF) and automatic
    /// starts (R-3B3G0), including one scheduled before the seal (R-JXX48).
    pub(crate) fn is_sealed(&self, host: HostId) -> bool {
        self.sealed
            .lock()
            .expect("sealed host map mutex poisoned")
            .contains_key(&host)
    }

    /// Whether a seal reported by `host` is one the helm acts on: the host is
    /// a session-owned environment whose removal deletes its machine. Any
    /// other host's seal is shown as a problem and never acted on.
    fn seal_is_actionable(&self, host: HostId) -> bool {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        map.actors.get(&host).is_some_and(|handle| {
            handle.row.is_session_owned() && handle.row.kind.removal_deletes_machine()
        })
    }

    /// The sealed hosts waiting for their environment's destruction, in no
    /// particular order; failed ones wait for Retry and are not listed.
    pub(crate) fn sealed_pending(&self) -> Vec<HostId> {
        self.sealed
            .lock()
            .expect("sealed host map mutex poisoned")
            .iter()
            .filter(|(_, state)| matches!(state, SealedHost::Pending))
            .map(|(host, _)| *host)
            .collect()
    }

    /// Recheck a finisher's queue entry under the provisioning lock. A Delete or Retry may have acted on this seal
    /// since the finisher took its snapshot of pending work.
    pub(crate) fn seal_is_pending(&self, host: HostId) -> bool {
        matches!(
            self.sealed
                .lock()
                .expect("sealed host map mutex poisoned")
                .get(&host),
            Some(SealedHost::Pending)
        )
    }

    /// Wait until a seal is noted or a sealed host is put back in line.
    pub(crate) async fn sealed_noted(&self) {
        self.sealed_wake.notified().await;
    }

    /// Wait for this host's turn among the user's environment session
    /// Deletes. Two Deletes of sessions of one sandbox or container (the
    /// window's and an agent's, say) then reach its supervisor one after the
    /// other, so each is decided there, where the count is (one "deleted",
    /// then one "sealed" for the last two), instead of the second meeting
    /// the first's provisioning lock and being told to try again. Anything
    /// else that takes the provisioning lock (a setup, an update, Suspend,
    /// Resume, the whole-environment Delete) still refuses an environment
    /// Delete at once.
    pub async fn environment_delete_turn(&self, host: HostId) -> ProvisionLockGuard {
        let turn = {
            let mut turns = self
                .environment_delete_turns
                .lock()
                .expect("environment delete turn map mutex poisoned");
            Self::provision_lock_entry_in(&mut turns, host)
        };
        ProvisionLockGuard {
            host,
            activity: Some(self.activity.mutation(host)),
            locks: Arc::clone(&self.environment_delete_turns),
            guard: Some(turn.lock_owned().await),
        }
    }

    /// Whether anyone holds or waits on `host`'s provisioning lock right now,
    /// answered without taking it.
    ///
    /// For read-only reports (a configuration import's inspection), which
    /// must never make a concurrent [`Self::try_host_provision_lock`] fail:
    /// host removal refuses as busy on a failed try (R-09A25), so a report
    /// that took the lock even for an instant could refuse a removal nobody
    /// raced. The answer reads the entry's reference count under the map's
    /// mutex: every holder and waiter keeps a reference, and new references
    /// are taken only under that mutex ([`ProvisionLockGuard`]), so the count
    /// cannot grow while it is read. A point-in-time answer: it can be stale
    /// the moment it returns, and a waiter being cancelled at that moment can
    /// still be counted.
    pub fn host_provision_lock_in_use(&self, host: HostId) -> bool {
        self.provision_locks
            .lock()
            .expect("provision lock map mutex poisoned")
            .get(&host)
            .is_some_and(|lock| Arc::strong_count(lock) > 1)
    }

    /// [`Self::host_provision_lock`] without waiting: `None` while a
    /// provisioning run (or another registry edit) holds it.
    ///
    /// For removal, which must answer promptly whatever the host is doing
    /// (R-09A25): a run can sit in a
    /// throttled download or a stalled upload for a long time, and the user
    /// asked for removal to refuse while busy rather than abort the run.
    pub fn try_host_provision_lock(&self, host: HostId) -> Option<ProvisionLockGuard> {
        let mut lock = self.try_host_provision_lock_for_idle(host)?;
        debug_assert!(lock.activity.is_none());
        lock.activity = Some(self.activity.mutation(host));
        Some(lock)
    }

    /// Idle expiry must exclude setup and removal without resetting its
    /// own timer. Only the idle task may use the lock without a guard.
    pub(crate) fn try_host_provision_lock_for_idle(
        &self,
        host: HostId,
    ) -> Option<ProvisionLockGuard> {
        // The whole attempt runs under the map's mutex (`try_lock_owned`
        // never waits), so a refused attempt's extra reference is gone before
        // any holder's release can count it; see `ProvisionLockGuard`.
        let mut locks = self
            .provision_locks
            .lock()
            .expect("provision lock map mutex poisoned");
        let guard = Self::provision_lock_entry_in(&mut locks, host)
            .try_lock_owned()
            .ok()?;
        drop(locks);
        Some(ProvisionLockGuard {
            host,
            activity: None,
            locks: Arc::clone(&self.provision_locks),
            guard: Some(guard),
        })
    }

    /// This host's provisioning mutex, created if no caller currently holds
    /// or waits on one.
    fn provision_lock_entry(&self, host: HostId) -> Arc<tokio::sync::Mutex<()>> {
        let mut locks = self
            .provision_locks
            .lock()
            .expect("provision lock map mutex poisoned");
        Self::provision_lock_entry_in(&mut locks, host)
    }

    /// [`Self::provision_lock_entry`] for a caller already holding the map's
    /// mutex: the only place a reference to an entry is taken.
    ///
    /// Also sweeps out entries only the map still references. A release
    /// can over-count and keep an entry it could have dropped (a cancelled
    /// waiter's reference vanishes after the holder's release looked; see
    /// [`ProvisionLockGuard`]), and an entry with no reference but the map's
    /// is one nobody holds or waits on. Removing it under the mutex is
    /// race-free because new references are only taken here. The map holds
    /// a handful of entries, so the sweep is cheap.
    fn provision_lock_entry_in(
        locks: &mut ProvisionLocks,
        host: HostId,
    ) -> Arc<tokio::sync::Mutex<()>> {
        locks.retain(|_, lock| Arc::strong_count(lock) > 1);
        Arc::clone(locks.entry(host).or_default())
    }

    /// Ask `host` to refresh NOW, without disturbing anything else.
    ///
    /// The narrow sibling of [`Self::retry_now`], and the distinction is the
    /// point: a retry drops the connection and returns the actor to its
    /// row-reload boundary, which is right for a user decision and
    /// catastrophically heavy-handed for "look again". This only cuts short
    /// the wait BETWEEN refreshes — the connection, identity and retry regime
    /// carry on as they were, and the next `ListSessions` simply happens now. It is the
    /// primitive the nudge contract used to provide before that contract
    /// was deliberately widened, back under a name that says which of the
    /// two it is.
    ///
    /// A no-op for a host that is not currently serving: an actor waiting
    /// out a backoff has no refresh to hurry, and hurrying the CONNECTION
    /// is `retry_now`'s job. Returns whether a host was found at all, which
    /// is the only thing this can honestly report — a wake is delivered to
    /// a `watch`, never acknowledged.
    pub fn refresh_now(&self, host: HostId) -> bool {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let Some(handle) = map.actors.get(&host) else {
            return false;
        };
        handle.refresh.send_modify(|wake| *wake += 1);
        true
    }

    /// [`Self::refresh_now`] for every host, for a change that every serving
    /// host's next listing must see promptly.
    ///
    /// Its one use: turning ntfy waiting alerts on. The first listing after
    /// that is each host's waiting baseline (`crate::ntfy::Policy`), so a
    /// session that starts waiting before it is taken into the baseline and
    /// never alerts for that wait. With the backstop poll at thirty seconds
    /// that window would otherwise be up to half a minute.
    pub(crate) fn refresh_all_now(&self) {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        for handle in map.actors.values() {
            handle.refresh.send_modify(|wake| *wake += 1);
        }
    }

    /// Whether `claim` still describes the connection the actor map holds
    /// for its host, right now.
    ///
    /// Two things are checked and both are load-bearing: that the map's
    /// entry is the SAME handle the claim was taken through (a detached
    /// handle's status sender stays usable after its entry is replaced), and
    /// that the incarnation matches (the token is never reused, so a
    /// replacement cannot coincide with it).
    fn claim_is_current(
        &self,
        claim: &SessionClaim,
        status: &Arc<watch::Sender<ActorStatus>>,
    ) -> bool {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        map.actors.get(&claim.host).is_some_and(|handle| {
            Arc::ptr_eq(&handle.status, status)
                && handle.status.borrow().incarnation == claim.incarnation
        })
    }

    /// Accept the identity a mismatched host is reporting, purging the old
    /// identity's cached sessions, and reconnect.
    ///
    /// The user decision half of R-NEN0F's never-silently-merge rule: the
    /// helm refuses to merge two installs on its own, and this is the
    /// explicit acknowledgment that performs the merge the user chose.
    ///
    /// Refuses unless the host is currently in
    /// [`HostState::IdentityMismatch`], and passes that state's `recorded`
    /// value as the store's compare-and-swap expectation rather than
    /// re-reading it. Both matter: adopting a host that is not mismatched
    /// is a caller bug, and re-reading would open a window where a
    /// concurrent change is adopted instead of the one the user was
    /// actually shown.
    ///
    /// `approved` is the REPORTED identity the caller was looking at when
    /// the user said yes, and it is checked under the same lock hold that
    /// reads the state. Without it this call means "adopt whatever this host
    /// is reporting NOW", which is a different promise entirely: a re-probe
    /// landing between the decision being displayed and this call arriving
    /// can change the reported identity, so a user shown "adopt install B?"
    /// could adopt install C by pressing the same button. A disagreement is
    /// [`ManagerError::AdoptionSuperseded`] and the caller's correct
    /// response is to re-render and ask again.
    ///
    /// The row's dialed configuration is captured in the same lock hold as
    /// the state, and handed to the store: an adoption is only meaningful
    /// for the configuration the mismatch was observed under, and the store
    /// refuses it otherwise (see [`HelmStore::adopt_identity`]). So is a
    /// rival's claim on the identity being adopted, which is why this can
    /// fail even though the state it was called on was current.
    ///
    /// Every refusal is TYPED ([`ManagerError`]) rather than formatted
    /// prose, so the REST edge can map it to a status a client can act on
    /// instead of turning "you fired the wrong verb" into a 500.
    ///
    /// ## What a client sees, and in what order
    ///
    /// The adoption publishes its own invalidation the moment it commits,
    /// rather than leaving it to the reconnect that follows. The commit
    /// itself is what a client must re-read for — the superseded identity's
    /// cached sessions are GONE from the merged list at that instant — and
    /// the reconnect is a separate, fallible thing: the `retry_now` below is
    /// explicitly allowed to fail without undoing the decision, and the
    /// actor's own next transition can be a re-probe interval away. Relying
    /// on it would mean a durable change that no client hears about for as
    /// long as the reconnect takes, or never.
    ///
    /// But the ORDER matters as much as the fact. The actor's published state
    /// is settled to a coherent post-adoption one BEFORE the bump, never
    /// after: a client woken by the bump re-reads the hosts list immediately,
    /// and the actor cannot be relied on to have noticed anything yet (it is
    /// frozen, waiting for the nudge below). Bumping first hands that client
    /// a row whose top-level identity is the newly adopted one sitting beside
    /// a stale `IdentityMismatch` — which renders as "this host reports an
    /// identity you have not accepted" and offers to adopt what was just
    /// adopted.
    ///
    /// So the mismatch is replaced with `Connecting` here, along with
    /// everything else that described the superseded connection: its client,
    /// its in-memory sessions and its incarnation
    /// token (which must not survive, or a mutation reply from the old
    /// connection could still present a claim that validates). A concurrent
    /// retirement is preserved: only a successful revival below can replace
    /// it with a status backed by a new actor.
    pub async fn adopt(&self, host: HostId, approved: &str) -> anyhow::Result<()> {
        // Take the locks in the same order as a retarget. Keep the host
        // write lock through the bump so a credential save cannot publish
        // the old selection after we forget it, or have its new selection
        // forgotten here (R-M6FBY). Every actor already has this lock.
        let serialized = self
            .host_write_lock(host)
            .await
            .ok_or(ManagerError::NoSuchHost(host))?;
        let places = self.podman_places.get().and_then(std::sync::Weak::upgrade);
        let publication = match &places {
            Some(places) => Some(places.lock_claim_publication().await),
            None => None,
        };
        let (state, row, status) = {
            let map = self.actors.lock().expect("actor map mutex poisoned");
            let Some(handle) = map.actors.get(&host) else {
                return Err(anyhow::Error::new(ManagerError::NoSuchHost(host)));
            };
            (
                handle.status.borrow().state.clone(),
                handle.row.clone(),
                Arc::clone(&handle.status),
            )
        };
        let HostState::IdentityMismatch { recorded, reported } = state else {
            return Err(anyhow::Error::new(ManagerError::NotAwaitingAdoption {
                host,
                phase: state.phase(),
            }));
        };
        if reported != approved {
            return Err(anyhow::Error::new(ManagerError::AdoptionSuperseded {
                host,
                approved: approved.to_string(),
                reported,
            }));
        }
        if let Err(error) = self
            .store
            .adopt_identity(host, &DialedAs::of(&row), &recorded, &reported)
            .await
        {
            drop(publication);
            drop(serialized);
            // Another entry holds the identity this mismatch offered, which
            // no adoption can take (R-JWFRY: never two entries on one
            // machine). That is a duplicate, and the actor would only learn
            // so on its next attempt, which a mismatch never makes on its
            // own; it is typical for a reinstalled host whose new entry was
            // added after the old one had already shown its prompt. So start
            // that attempt now, and the entry turns into the duplicate
            // message that names the holder, instead of keeping a prompt
            // that can only be refused again.
            if matches!(
                error.downcast_ref::<HostStoreError>(),
                Some(HostStoreError::IdentityClaimed { .. })
            ) {
                self.nudge_now(host, Retry::Internal, None).await?;
            }
            return Err(error.context(format!("adopting host {host}'s new identity")));
        }
        self.late_successes.forget_host(host);
        if let Some(places) = &places {
            places.invalidate_check(host);
        }
        // Logged with the actor's own metadata — host, kind, destination —
        // because this decision happens on the MANAGER, outside the actor's
        // span, and an adoption line with no host context would be the one
        // hole in the identity trail R-57E84 claims falls out of the
        // span discipline.
        info!(
            host,
            kind = ?row.kind,
            destination = display_destination(&row),
            superseded = peer_text(&recorded).as_str(),
            adopted = peer_text(&reported).as_str(),
            "adopted a new host identity; the superseded identity's cached sessions were purged"
        );
        // Settled BEFORE the bump — see this method's docs. A client woken by
        // the invalidation re-reads at once, and must not find the adopted
        // identity sitting beside the mismatch it just resolved.
        //
        // The withdrawn connection is retired rather than dropped: an
        // adoption is an install-incarnation boundary, and work still in
        // flight on the old connection must not cross it (see
        // `retire_withdrawn`).
        let mut withdrawn = None;
        status.send_modify(|status| {
            // Adoption has committed even if the actor is already gone.
            status.unresolved_identity_conflict = None;
            // The supervisor may have retired the actor during the commit.
            // A failed revival must not leave it claiming to be connecting.
            if matches!(status.state, HostState::Retired { .. }) {
                return;
            }
            status.connection_failure = None;
            status.state = HostState::Connecting {
                attempt: 0,
                stage: ConnectionStage::WaitingToConnect,
                last_error: None,
            };
            withdrawn = status.withdraw_connection();
            status.live_sessions = None;
            status.incarnation = self
                .incarnations
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        });
        retire_withdrawn(withdrawn);
        drop(publication);
        // The commit reset the host's credential choices and delivery record
        // (R-NQMYN). Its in-memory delivery state goes too, before the bump,
        // so no client re-reading the hosts list sees a warning about the
        // superseded install on the adopted one, and a push still running
        // for the old connection is cancelled rather than finished.
        if let Some(delivery) = &self.credential_delivery {
            delivery.forget(host);
        }
        // Published against the COMMIT, not against whatever the reconnect
        // below manages to do: the purge is already visible in the merged
        // list, and the window is still showing the rows it deleted.
        self.events.bump();
        drop(serialized);
        // The adoption is already durable; reconnecting is how it takes
        // effect. A failure to do so is worth saying out loud but must not
        // undo the decision the user just made. A live actor reconnects on
        // its own cadence; a retired entry still needs a successful revival.
        if let Err(error) = self.retry_now(host).await {
            warn!(
                host,
                error = %error,
                "the adoption was recorded but its reconnect could not be requested; the host \
                 will reconnect on its own cadence"
            );
        }
        Ok(())
    }

    /// Reconnect `host` now: drop whatever connection it has, reload its
    /// row, and attempt it again from scratch.
    ///
    /// A real reconnect, not merely an early wake-up. The wake-only version
    /// of this was a bug in three directions at once — a connected host
    /// skipped one refresh tick and nothing else, a host mid-ladder went on
    /// dialing the row it had captured when the ladder began, and a caller
    /// reading the doc could reasonably expect either — so the contract is
    /// settled here as the strongest of the three: after this call the
    /// actor is back at its row-reload boundary, and everything it does
    /// next is against the registry as it stands now.
    ///
    /// What it does NOT do is grant a fresh active-retry window (see
    /// [`Nudge::fresh_window`]): an unreachable host asked to retry makes
    /// ONE attempt and returns to its re-probe cadence, because a user
    /// clicking retry is not evidence the host is back. A registry edit,
    /// which is such evidence, goes through [`Self::sync_registry`]
    /// instead, and provisioning's attach — same kind of evidence, from a
    /// restarted unit rather than an edited row — goes through
    /// [`Self::retry_now_with_fresh_window`]. Resolving a freeze still
    /// earns the ladder — that decision lives in the actor, where the
    /// freeze does.
    ///
    /// A RETIRED host is the exception, and the important one: its actor is
    /// gone, so there is no wait to interrupt and nothing a nudge could
    /// reach. Retry respawns it from the registry row as it stands now, with
    /// a fresh active-retry window, because retry is exactly how a retired
    /// entry comes back — nothing else in this module ever restarts an actor
    /// on its own (a timer cannot resurrect a task, and
    /// [`Self::sync_registry`] respawns only when it is called). Without
    /// this, an actor that panicked left its host unreachable until something
    /// else synced the registry, with a control that visibly did nothing.
    ///
    /// Returns whether a host was actually found: `false` means no such
    /// registry entry, which the REST edge reports as a 404 rather than
    /// answering 200 to a retry that could not possibly have happened.
    pub async fn retry_now(&self, host: HostId) -> anyhow::Result<bool> {
        Ok(self.nudge_now(host, Retry::Internal, None).await?.is_some())
    }

    /// The Retry route alone reports a user's probe. As with
    /// [`Self::retry_now`], success means the host exists. The actor
    /// owns the dial even if the requesting window goes away.
    pub(crate) async fn user_retry(&self, host: HostId) -> anyhow::Result<bool> {
        Ok(self.nudge_now(host, Retry::User, None).await?.is_some())
    }

    /// Authorize the choice shown on the frozen Hosts row. The actor
    /// consumes the decision at hello, so merely losing a transport dial
    /// does not leave the user facing the same ownership question.
    pub(crate) fn take_over(
        &self,
        host: HostId,
        approved_identity: &str,
        approved_revision: &str,
    ) -> Result<(), ManagerError> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let handle = map
            .actors
            .get(&host)
            .ok_or(ManagerError::NoSuchHost(host))?;
        handle
            .arm_takeover(approved_identity, approved_revision, |status| {
                matches!(&status.state, HostState::OwnedElsewhere { host_identity, owner, .. }
                if host_identity == approved_identity && owner.owner_revision == approved_revision)
            })
            .map(|_| ()) // An ownership refusal has no unreachable probe.
    }

    /// Confirmation in Add host has already verified and recorded the
    /// discovered host's identity. A newly registered actor may still be
    /// dialling when we arm the same one-shot used by the frozen row.
    pub(crate) fn take_over_discovered(
        &self,
        host: HostId,
        expected_identity: &str,
        approved_revision: &str,
    ) -> Result<(), ManagerError> {
        let map = self.actors.lock().expect("actor map mutex poisoned");
        let handle = map
            .actors
            .get(&host)
            .ok_or(ManagerError::NoSuchHost(host))?;
        let superseded = handle.arm_takeover(expected_identity, approved_revision, |_| {
            handle.row.host_identity.as_deref() == Some(expected_identity)
        })?;
        drop(map);
        if superseded {
            self.events.bump();
        }
        Ok(())
    }

    /// Reconnect `host` now with a fresh active-retry window: drop whatever
    /// connection it has, reload its row, and dial through the full ladder.
    ///
    /// The narrow sibling of [`Self::retry_now`] for callers with positive
    /// evidence the host is coming back: provisioning's `AttachSupervisor`
    /// after starting the supervisor's unit, an explicit sandbox Resume, and
    /// the containers of a host that just got a new address.
    /// A plain retry's single probe races that
    /// start latency and, on losing, resets the re-probe clock while
    /// buying only one dial — the next attempt lands a full
    /// [`Cadence::reprobe`] out, past the attach step's own deadline. The
    /// ladder dials through that startup instead: the early steps recover a
    /// supervisor that is back within a second or two, exactly the case
    /// they exist for.
    ///
    /// Returns `None` when no host was found (where [`Self::retry_now`]
    /// returns `false`), and otherwise a TICKET: the highest connection
    /// attempt number drawn before this retry did anything. A refusal whose
    /// [`HostStatus::refusal_attempt`] is greater than the ticket answers a
    /// dial that began after this call, so it is about the supervisor that
    /// is there now; one at or below it may be a stale answer from before,
    /// such as the very protocol skew an update is fixing, and the attach
    /// step keeps waiting through it.
    ///
    /// The one case the ticket cannot help with is a revival someone else
    /// already performed, where this call nudges nothing; it is never a
    /// false early stop, only the attach step's ordinary timeout.
    pub async fn retry_now_with_fresh_window(&self, host: HostId) -> anyhow::Result<Option<u64>> {
        self.nudge_now(host, Retry::FreshWindow, None).await
    }

    /// Registration and post-install attachment need a new dial only when SSH has no question to finish.
    /// Check at the actor, where a question can open between a caller's status read and dispatch.
    pub(crate) async fn retry_for_provisioning(
        &self,
        host: HostId,
        fresh_window: bool,
    ) -> anyhow::Result<Option<ProvisioningRetry>> {
        let preserved = Arc::new(AtomicU64::new(0));
        let retry = if fresh_window {
            Retry::FreshWindow
        } else {
            Retry::Internal
        };
        Ok(self
            .nudge_now(host, retry, Some(Arc::clone(&preserved)))
            .await?
            .map(|after| ProvisioningRetry { after, preserved }))
    }

    /// The shared body of [`Self::user_retry`], [`Self::retry_now`],
    /// [`Self::retry_now_with_fresh_window`] and
    /// [`Self::retry_for_provisioning`]: interrupt the live actor, or revive
    /// a dead entry, exactly as `retry_now` documents. The callers differ in
    /// whether to show Retry progress, the window the nudge carries,
    /// and whether it preserves a sign-in freeze. Every caller except provisioning
    /// lifts the host's persisted freeze before it is sent, as R-K0SBY makes
    /// a retry end the wait. Returns the attempt ticket
    /// [`Self::retry_now_with_fresh_window`] documents, or `None` when there
    /// is no such host.
    async fn nudge_now(
        &self,
        host: HostId,
        retry: Retry,
        preserved_attempt: Option<Arc<AtomicU64>>,
    ) -> anyhow::Result<Option<u64>> {
        // Read FIRST, before deciding between the live and the revive
        // branch and before any nudge is sent. Read after the nudge, a dial
        // the nudge itself started could already have drawn a number at or
        // below the ticket, and its refusal (a frozen mismatch or duplicate
        // publishes only once per nudge) would then never count.
        let ticket = self.attempts.load(std::sync::atomic::Ordering::SeqCst);
        let live = |handle: &ActorHandle| {
            !matches!(handle.status.borrow().state, HostState::Retired { .. })
                && !handle.nudge.is_closed()
                && !handle.task.is_finished()
        };
        // A user's retry ends a "Sign-in needed" wait (R-K0SBY), so lift
        // the persisted freeze here, before the nudge, rather than only in
        // the actor's wait. An actor parked by a hold (a Tailscale toggle,
        // say) swallows the nudge, and the pass after the release restores
        // the freeze from the row: without this, the press would get a 200
        // and the host would come back waiting as if nobody had pressed.
        // The published state cannot tell us whether there is a freeze to
        // lift (a hold publishes its own), so this runs for every
        // non-preserving nudge to a live actor; on an unfrozen row it
        // changes nothing. It must come BEFORE the nudge: a lift after it
        // could erase a freeze the woken actor has just persisted from a
        // fresh sign-in stop. A dead entry's revival lifts the freeze itself
        // (see below), and provisioning's preserving nudge leaves it
        // (R-MX1T3). A failed lift is logged and the retry still answers
        // success: a live actor not under a hold still lifts the freeze when
        // the nudge wakes it, so only a press during a hold is lost then, and
        // the host stays at Sign-in needed where pressing again works.
        let live_now = {
            let map = self.actors.lock().expect("actor map mutex poisoned");
            let Some(handle) = map.actors.get(&host) else {
                return Ok(None);
            };
            live(handle)
        };
        if live_now
            && preserved_attempt.is_none()
            && let Err(error) = self.store.clear_sign_in_needed(host).await
        {
            warn!(host, error = %error, "could not lift the persisted sign-in freeze on retry");
        }
        // A nudge is only meaningful to a LIVE actor. Two things make one
        // meaningless, and both used to be reported as success: a retired
        // entry (its task is gone), and an entry whose nudge receiver has
        // been dropped — which is the same thing observed a moment earlier,
        // while the supervising task is still on its way to publishing
        // `Retired`. Sending into either and answering 200 tells a user
        // their retry happened when nothing will ever act on it. Checked
        // again here, not taken from `live_now`: the actor can die (or the
        // entry go) during the freeze lift's await.
        let needs_revival = {
            let map = self.actors.lock().expect("actor map mutex poisoned");
            let Some(handle) = map.actors.get(&host) else {
                return Ok(None);
            };
            if live(handle) {
                let changed = handle.retry(retry, preserved_attempt);
                drop(map);
                if changed {
                    self.events.bump();
                }
                return Ok(Some(ticket));
            }
            true
        };
        debug_assert!(needs_revival);
        // A user retry or retarget lifts the persisted sign-in freeze, as it
        // lifts a live actor's; provisioning's preserving nudge does not
        // (R-MX1T3). The revived actor would otherwise read the freeze back
        // and wait for the very retry that revived it.
        let retry = preserved_attempt.is_none().then_some(retry);
        Ok(self.revive(host, retry).await?.then_some(ticket))
    }

    /// Replace a dead entry's actor with a fresh one, from the registry row
    /// as it stands now.
    ///
    /// Serialized against [`Self::sync_registry`] through the SAME
    /// reconcile mutex, which is what makes retry-versus-removal safe: a
    /// removal that has already committed and drained the map cannot be
    /// followed by a revival that reads a row it can no longer see, and a
    /// revival in progress finishes before a reconcile can decide the map
    /// is complete. Without that shared discipline the two interleave into
    /// a ghost — an actor dialing a host the registry has forgotten, with
    /// nothing left that would ever stop it.
    ///
    /// The slot is RESERVED under the actor-map lock before the new actor
    /// runs a single step: [`Self::spawn_actor`] hands back a dormant
    /// handle, and only the caller that wins the map entry releases it (see
    /// [`ActorHandle::start`]). Spawning-then-inserting would let two
    /// concurrent revivals both dial the same host and publish over each
    /// other.
    ///
    /// `retry` is present when a non-preserving retry asked for the
    /// revival. It clears the row's persisted "Sign-in needed" freeze first;
    /// a failed clear is logged and the replacement still starts unfrozen,
    /// since the row it is handed is marked unfrozen, and the actor's own
    /// stale-freeze repair retries the store write. If another caller's
    /// actor wins the slot (a registry sync that respawned the dead actor
    /// from the still-frozen row, between the caller's liveness check and
    /// this call), the retry is forwarded to it as a nudge: otherwise the
    /// retry would be dropped, and the winner would sit in a freeze the
    /// store no longer records.
    async fn revive(&self, host: HostId, retry: Option<Retry>) -> anyhow::Result<bool> {
        let _reconcile = self.reconcile.lock().await;
        let row = self
            .store
            .list_hosts()
            .await
            .context("reading the registry to respawn a host's connection actor")?
            .into_iter()
            .find(|row| row.id == host);
        let Some(mut row) = row else {
            // Removed while this call was reading, or never there. Either
            // way the entry genuinely does not exist, which is the same
            // answer a caller would have got a moment earlier.
            return Ok(false);
        };
        if retry.is_some() && row.sign_in_needed {
            if let Err(error) = self.store.clear_sign_in_needed(host).await {
                warn!(host, error = %error, "could not lift the persisted sign-in freeze on retry");
            }
            row.sign_in_needed = false;
        }
        let mut replacement = self.spawn_actor(row, false);
        let mut map = self.actors.lock().expect("actor map mutex poisoned");
        if map.shut_down {
            // Checked in the hold the insertion happens in, for the reason
            // `ActorMap::shut_down` documents: a manager that is already
            // gone must not acquire a new actor nothing will stop. The
            // replacement is dropped without ever being started.
            return Ok(false);
        }
        if let Some(existing) = map.actors.get(&host) {
            let alive = !matches!(existing.status.borrow().state, HostState::Retired { .. })
                && !existing.task.is_finished()
                && !existing.nudge.is_closed();
            if alive {
                // Someone else already revived it (a concurrent retry, a
                // reconcile). Theirs wins; ours is dropped before it can
                // dial anything. An explicit retry still reaches the winner,
                // which may be waiting in a freeze it restored (see above).
                let changed = retry.is_some_and(|retry| existing.retry(retry, None));
                drop(map);
                if changed {
                    self.events.bump();
                }
                return Ok(true);
            }
            Self::carry_host_status(existing, &replacement);
        }
        // Install FIRST, release SECOND: the actor does nothing until the
        // gate opens, so the map is the single arbiter of which actor owns
        // this host.
        let start = replacement.start.take();
        let mut withdrawn = None;
        if let Some(previous) = map.actors.insert(host, replacement) {
            // The previous actor may have died without its supervisor task
            // having retired the published client yet, and aborting that
            // task skips the retirement: withdraw it here, as `stop_actor`
            // does, and retire it once the map lock is released.
            previous.status.send_modify(|status| {
                withdrawn = status.withdraw_connection();
            });
            previous.task.abort();
        }
        drop(map);
        retire_withdrawn(withdrawn);
        if let Some(start) = start {
            let _ = start.send(());
        }
        // A revival changes what the hosts surface says — a retired entry
        // becomes one that is attempting again — and no later publication
        // will say so: the replacement's initial status IS `connecting`, so
        // the actor's own first publish compares equal and bumps nothing.
        self.events.bump();
        info!(host, "respawned a host's connection actor on request");
        Ok(true)
    }

    /// Stop ONE host's actor and drop its connection, without touching the
    /// registry or anything else.
    ///
    /// The infallible half of removing a host. `remove_ssh_host` commits
    /// first and the live actors have to follow, but the general reconcile
    /// that would normally do that reads the registry — so it can FAIL, and
    /// a failure there would leave an actor dialing a host the registry no
    /// longer has, with its cache rows already cascaded away. This takes the
    /// id the caller already committed and needs no read at all, so the
    /// commit-then-converge pair cannot come apart.
    ///
    /// Takes the RECONCILE mutex first, which is what makes this the last
    /// word rather than merely the latest. A revival or a reconcile that
    /// read the registry BEFORE the row was deleted is still holding a row
    /// it intends to install an actor for; without serializing against
    /// them, this removal can drain the map and have one of them put an
    /// actor back a moment later — a ghost dialing a host the registry has
    /// forgotten, with nothing left that would ever stop it. Every path
    /// that installs an actor holds the same mutex, so after this returns
    /// no in-flight one can still land.
    ///
    /// The withdrawn client is retired before return, including when callers
    /// retain clones; task cancellation alone cannot close their transport.
    ///
    /// Returns whether an actor was actually stopped, so a caller can tell
    /// "removed" from "there was nothing there".
    pub async fn stop_actor(&self, host: HostId) -> bool {
        let (stopped, withdrawn) = {
            let _reconcile = self.reconcile.lock().await;
            let mut map = self.actors.lock().expect("actor map mutex poisoned");
            map.removals.remove(&host);
            match map.actors.remove(&host) {
                Some(handle) => {
                    let mut withdrawn = None;
                    handle.status.send_modify(|status| {
                        withdrawn = status.withdraw_connection();
                    });
                    handle.task.abort();
                    (true, withdrawn)
                }
                None => (false, None),
            }
        };
        retire_withdrawn(withdrawn);
        // The aborted actor never reaches its own withdrawal at the end of
        // `serve`, and the removed rows cascade past
        // `attention::cleared_marks`, so withdraw the host's held alerts here,
        // as the reconcile does for the hosts it stops.
        self.ntfy.cancel_host(host);
        self.late_successes.forget_host(host);
        // A removed host disappears from the hosts list and takes its
        // sessions with it — a registry shape change, and the one that
        // arrives by this path rather than through `sync_registry`'s
        // reconcile. An aborted actor publishes nothing on its way out (its
        // supervisor task is cancelled with it), so this is the only chance
        // to say so.
        if stopped {
            self.events.bump();
        }
        stopped
    }

    /// Stop every actor and drop every connection, permanently.
    ///
    /// This synchronous fallback requests cancellation; serving shutdown
    /// uses [`Self::shutdown_and_wait`] to finish actor-owned resource
    /// teardown before returning. Sessions themselves remain on their hosts.
    /// Published clients are withdrawn and retired too, so retained clones
    /// cannot keep their transports alive after actor cancellation.
    /// During panic unwinding, withdrawal and cancellation still happen,
    /// but explicit retirement is skipped: a poisoned client task list
    /// must not turn cleanup into a second panic and abort the process.
    ///
    /// TERMINAL, and that is what makes it safe against a concurrent
    /// [`Self::sync_registry`]. A reconcile that read the registry a moment
    /// before this call would otherwise repopulate the map right after it
    /// was drained, leaving actors nothing will ever stop; the flag set
    /// here is checked in the same lock hold that reconciliation does its
    /// insertions in, so the loser of that race becomes a no-op instead of
    /// a leak.
    ///
    /// A poisoned mutex is stepped over rather than panicked on, unlike
    /// every other lock hold in this module. This is the one method
    /// [`Drop`] calls, and a panic there during an unwind aborts the
    /// process — so "some other thread panicked while holding this lock"
    /// must not be able to turn a manager going out of scope into a crash.
    /// The recovered guard is safe to use for what this does: the map's
    /// entries are handles, not a half-updated invariant.
    pub fn shutdown(&self) {
        for task in self.withdraw_actors() {
            task.abort();
        }
    }

    /// Cancel and join every connection actor before releasing the helm's
    /// serving lifetime. The supervisors await the actor tasks, so joining
    /// them also proves connection-local leases have run their destructors.
    pub(crate) async fn shutdown_and_wait(&self) {
        for task in self.withdraw_actors() {
            let _ = task.await;
        }
    }

    /// Withdraw routing and cancel actors under the terminal registry gate.
    /// Keep supervision alive for callers that need to await actor teardown.
    fn withdraw_actors(&self) -> Vec<tokio::task::JoinHandle<()>> {
        let mut map = match self.actors.lock() {
            Ok(map) => map,
            Err(poisoned) => poisoned.into_inner(),
        };
        map.shut_down = true;
        let mut withdrawn = Vec::new();
        let mut tasks = Vec::new();
        for (_, handle) in map.actors.drain() {
            handle
                .status
                .send_modify(|status| withdrawn.extend(status.withdraw_connection()));
            handle._abort_actor.0.abort();
            tasks.push(handle.task);
        }
        drop(map);
        // Retirement may lock a poisoned client task list. Drop during an
        // unwind must not turn that second panic into a process abort.
        if !std::thread::panicking() {
            for client in withdrawn {
                retire_withdrawn(Some(client));
            }
        }
        tasks
    }
}

impl Drop for ConnectionManager {
    /// Actors are `tokio::spawn`ed, so they outlive this value unless
    /// something aborts them. Without this, dropping a manager — which
    /// every test does, and which the desktop app will do when it tears
    /// the embedded helm down — would leave a task per host running
    /// forever against a store nobody reads.
    fn drop(&mut self) {
        self.shutdown();
    }
}

// ---- The actor -------------------------------------------------------

/// One host's connection actor: the loop that owns its transport
/// connection, its state machine, and its cache slice.
struct HostActor {
    manager: std::sync::Weak<ConnectionManager>,
    /// Refresh only enqueues; outbound network work belongs to the fleet sender.
    ntfy: crate::ntfy::Alerts,
    id: HostId,
    store: HelmStore,
    transport: Arc<dyn HostTransport>,
    /// Asked before each environment attempt and on entry to Connected.
    providers: Providers,
    /// The manager's credential delivery service, for an ordinary SSH host's
    /// connected hook (see [`ConnectionManager`]'s field of the same name).
    credential_delivery: Option<Arc<crate::provisioning::credential_delivery::CredentialDelivery>>,
    host_tunnels: Arc<crate::tensorlake::tunnels::Tunnels>,
    cadence: Cadence,
    status: Arc<watch::Sender<ActorStatus>>,
    /// This actor's manager's test gate; see [`DuplicateGateSlot`].
    #[cfg(test)]
    duplicate_gate: DuplicateGateSlot,
    /// This actor's manager's refresh-publication gate; see
    /// [`HostActor::before_refresh_publication`].
    #[cfg(test)]
    refresh_gate: DuplicateGateSlot,
    /// This actor's manager's connect-publication gate; see
    /// [`HostActor::before_connect_publication`].
    #[cfg(test)]
    connect_gate: DuplicateGateSlot,
    /// This actor's manager's refusal-publication gate; see
    /// [`HostActor::before_refusal_publication`].
    #[cfg(test)]
    refusal_gate: DuplicateGateSlot,
    /// The destination this actor is currently working against, in display
    /// form, refreshed every time the row is reloaded.
    ///
    /// Held here rather than read off the row at each call site because
    /// every diagnostic this actor writes has to name it — R-X0VQ2 wants a
    /// reconnection trail, and a trail that cannot say WHERE the failing
    /// attempts were going is not one — while the row itself is owned by
    /// [`Self::run`]'s stack and the logging happens several frames down.
    destination: Mutex<String>,
    /// Only the current endpoint's marker history survives an attempt. The
    /// observation holds no child or task, so remembering a late marker cannot
    /// keep a failed SSH process alive. Retargeting replaces this one record.
    ssh_capability: Mutex<Option<SshCapability>>,
    /// Shared with the manager: held across every cache write so a refresh
    /// and a create's seed cannot interleave. See
    /// [`ConnectionManager::cache_locks`].
    cache_lock: Arc<tokio::sync::Mutex<()>>,
    /// Shared with the manager: sampled before a drain and re-read under
    /// the lock, so a replacement built from a pre-seed snapshot is skipped
    /// rather than allowed to erase the seed. See
    /// [`ActorHandle::seed_epoch`].
    seed_epoch: Arc<std::sync::atomic::AtomicU64>,
    /// The manager's incarnation source, shared by every actor: a new
    /// connection draws the next token from it (see
    /// [`ActorStatus::incarnation`]).
    incarnations: Arc<std::sync::atomic::AtomicU64>,
    /// The manager's attempt-number source, shared by every actor (see
    /// [`ConnectionManager::attempts`]).
    attempts: Arc<std::sync::atomic::AtomicU64>,
    /// The fleet's revision counter, shared by every actor.
    ///
    /// This actor is the busiest publisher in the helm and the one where
    /// the CHANGED-ONLY rule earns its keep: it republishes its status on
    /// every refresh tick, and almost every one of those ticks finds
    /// nothing new. [`Self::publish_refresh`] is the single place that
    /// decides whether a publication is worth waking clients for.
    events: Arc<FleetEvents>,
    /// The manager's agent-request handler slot, shared by every actor and
    /// handed to each connection this one opens. See
    /// [`ConnectionManager::set_agent_requests`].
    agent_requests: crate::agent_requests::AgentRequestSlot,
    /// Set by a refresh whose listing reported a seal this host cannot have
    /// legitimately (it is not a disposable environment); the serve loop
    /// shows it as a failed refresh. See `ConnectionManager::note_sealed`.
    foreign_seal: std::sync::atomic::AtomicBool,
}

/// An actor episode owns at most one automatic attempt, never a timed retry loop.
/// Dropping a JoinHandle detaches the lifecycle task so its hold still settles.
/// Only Connected/Suspended prove the resource ran again and re-arm a start.
/// A start refused as busy never reached the provider, so it was not the
/// attempt: the next ordinary status check makes it.
#[derive(Default)]
struct StoppedEpisode {
    attempted: bool,
    start: Option<tokio::task::JoinHandle<anyhow::Result<()>>>,
    failed: Option<String>,
    /// Repeated Stopped observations report the same owned start until
    /// this episode ends. Its command text is private to the GUI.
    diagnostic: Option<ConnectionFailure>,
}

impl StoppedEpisode {
    /// The actor must be free to park when the start takes its connection
    /// hold. The task rechecks the seal under the provisioning lock since
    /// deletion can be reported between spawning and running it.
    fn schedule(&mut self, manager: Arc<ConnectionManager>, host: HostId) {
        if self.attempted || manager.is_sealed(host) {
            return;
        }
        self.attempted = true;
        self.start = Some(tokio::spawn(async move {
            crate::environment::lifecycle::change_with_manager(
                &manager,
                host,
                crate::environment::lifecycle::LifecycleOp::Resume,
            )
            .await
        }));
    }

    /// Check the seal at completion since it can arrive while the task
    /// runs. Even a busy refusal must then leave the attempt spent. Only
    /// deletion's own failure and Retry apply from then on.
    /// Return whether the actor has a new start result to publish.
    fn finish(
        &mut self,
        manager: &ConnectionManager,
        host: HostId,
        result: Result<anyhow::Result<()>, tokio::task::JoinError>,
    ) -> bool {
        self.start = None;
        if manager.is_sealed(host) {
            return false;
        }
        if let Ok(Err(error)) = &result
            && error.is::<crate::environment::lifecycle::HostBusy>()
        {
            self.attempted = false;
            return false;
        }
        self.diagnostic = match &result {
            Ok(Err(error)) => error
                .downcast_ref::<CommandFailure>()
                .cloned()
                .map(CommandFailure::into_view),
            _ => None,
        };
        self.failed = match result {
            Ok(Ok(())) => None,
            Ok(Err(error)) => Some(diagnostic_excerpt(&error.to_string(), 2000)),
            Err(_) => Some("the attempt did not finish".into()),
        };
        true
    }
}

/// What [`HostActor::reload_row`] found, distinguishing "removed" from
/// "could not tell" — see that method for why two negatives are not one.
enum RowStatus {
    /// Boxed because a row is several hundred bytes and the other two
    /// variants carry nothing.
    Present(Box<HostRow>),
    /// The registry no longer holds this id: the actor retires.
    Removed,
    /// The registry could not be read at all: the caller keeps the row it
    /// already had until the next successful reload.
    Unknown,
}

/// How a host is named in a log line: its destination, or `<local>` for
/// the reserved local row, which has none by construction.
fn display_destination(row: &HostRow) -> String {
    row.destination.as_deref().unwrap_or("<local>").to_string()
}

/// Wait for the manager's next [`Nudge`].
///
/// A free function rather than a method so it can be selected against
/// futures that borrow the actor — which is most of them.
///
/// A dropped sender parks forever instead of returning: it means this
/// actor's handle is gone, so an abort is already on its way, and the
/// alternative (returning immediately, forever) would spin the loop hot in
/// the window before that abort lands.
async fn next_nudge(nudge: &mut NudgeReceiver) -> Nudge {
    match nudge.channel.changed().await {
        Ok(()) => nudge.read(),
        Err(_) => std::future::pending().await,
    }
}

/// How [`HostActor::wait_out_sign_in_freeze`] ended, which decides whether
/// the freeze is still in force.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
enum FreezeWait {
    /// A retry lifted it, in memory and in the store. (An edit ends the wait
    /// as [`Self::Held`]: its own write has already cleared the store.)
    Lifted,
    /// A manager withdrawal (a hold, a retarget) interrupted the wait. The
    /// freeze stands until the row says otherwise: the caller re-arms the
    /// restore so the pass after the release reads the row again (R-MX1T3),
    /// and marks the row it holds frozen, so a pass whose reload fails
    /// decides from the freeze rather than from a row read before it.
    ///
    /// That mark has one cost: a retarget whose following reload fails
    /// shows Sign-in needed over the edited row and waits, although the
    /// store holds no freeze, until the next retry, nudge or restart. The
    /// alternative, deciding from the pre-dial row, dials the old
    /// destination instead, which is no better.
    Held,
}

/// A stopped SSH attempt needs a user retry or a registry change. Provisioning cannot start it again.
async fn wait_after_sign_in_stopped(nudge: &mut NudgeReceiver, attempt: u64) {
    while next_nudge(nudge).await.acknowledge_sign_in(attempt) {}
}

/// Whether [`HostActor::publish_refresh`] writes unconditionally, or only
/// while no manager withdrawal (a retarget, an adoption) has happened since
/// the actor last checked.
///
/// The actor checks for a pending retarget and then publishes as separate
/// steps, and a publish of a connection after a withdrawal undoes it: the old
/// destination's client becomes routable again, with a fresh connection
/// token, until the actor's next pass notices. The guarded variants decide
/// inside the publish's own `send_modify`, the lock every withdrawal takes,
/// so check and write cannot be split.
#[derive(Clone, Copy)]
enum PublishGuard<'a> {
    /// Publishes that put no connection in place (connecting, unreachable,
    /// frozen states) and so cannot undo a withdrawal.
    Always,
    /// A refresh republishing the connection it ran on: written only while
    /// that connection is still the published one.
    WhileCurrent,
    /// Attempt progress, a refusal a dial (or a restored freeze) answered
    /// with, and the first publish of a connection just dialed: written only
    /// while the connection token is still the one the actor read before it
    /// reloaded its row for this pass. A withdrawal before
    /// that read is visible to the reload (the row commits first); one
    /// after it moves the token. This also keeps an old attempt's stage
    /// from describing a retargeted row. That holds when the reload succeeds;
    /// a failed reload keeps the row the actor already had, a gap older than
    /// this guard.
    WhileIncarnation(u64),
    /// A newer Retry can arrive between `take_settled_outcome` and the
    /// publication without moving the incarnation. Only a failure that
    /// still answers the latest interrupt can settle its probe.
    AfterInterrupt(u64, &'a watch::Receiver<Nudge>),
}

/// Bind the refusal to the dial that produced it. Only an interrupt can renew the incarnation
/// of a host that stayed in version skew throughout the dial. Any dial that enters skew
/// from a different state can establish a new incarnation.
struct RefusalPublication {
    attempt: u64,
    after_interrupt: bool,
    /// Duplicate names only the reported identity. The import check also
    /// needs the identity this row held when the store found the collision.
    recorded_identity: Option<String>,
}

/// Hold the calling actor at `slot`'s gate, if one is installed for
/// `destination`: report arrival, then wait for the test to release it.
#[cfg(test)]
async fn hold_at_gate(slot: &DuplicateGateSlot, destination: &str) {
    let gate = slot
        .lock()
        .expect("publication gate mutex poisoned")
        .clone();
    let Some(gate) = gate.filter(|gate| gate.destination == destination) else {
        return;
    };
    gate.reached.notify_one();
    gate.release.notified().await;
}

/// Take a nudge that has ALREADY arrived, without waiting for one.
///
/// The seam that keeps a state publication from crossing a
/// reconfiguration: work that was in flight when the manager retargeted
/// the row must not publish its result, because the manager has already
/// published the new row's state and the actor's would overwrite it with
/// the old connection's.
fn taken_nudge(nudge: &mut NudgeReceiver) -> Option<Nudge> {
    // An `Err` means the sender is gone — this actor's handle was dropped
    // and its abort is on the way — which is not a pending request, so it
    // reads the same as "nothing arrived".
    nudge
        .channel
        .has_changed()
        .is_ok_and(|changed| changed)
        .then(|| nudge.read())
}

#[cfg(test)]
/// Test-only gate for freezing the actor immediately before one of its
/// publications: a duplicate result, a new connection's first publish, or a
/// refresh's result, each in its own slot on the manager. The production
/// state machine has no reason to pause at these boundaries; the gate makes
/// the retarget races deterministic without adding a runtime channel or
/// lifecycle state.
struct DuplicatePublicationGate {
    destination: String,
    reached: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

/// Where a test installs its [`DuplicatePublicationGate`]: one slot per
/// manager, shared with every actor that manager spawns.
///
/// Per manager rather than a process-wide static, so concurrently running
/// fixtures cannot see each other's gate; the destination filter in
/// [`HostActor::before_duplicate_publication`] then only has to tell one
/// fixture's hosts apart.
#[cfg(test)]
type DuplicateGateSlot = Arc<Mutex<Option<Arc<DuplicatePublicationGate>>>>;

/// How long [`ConnectionManager::hold_connection`] waits for the actor to
/// park. Everything an actor awaits races its nudge except the release of a
/// suspended sandbox's shared connections (two bounded `ssh -O exit`s), so
/// this only has to outlast those.
const HOLD_PARK_TIMEOUT: Duration = Duration::from_secs(15);

/// The actor's provider-neutral decision after a status read.
#[derive(Debug, PartialEq, Eq)]
enum EnvironmentGate {
    /// Dial. `unanswered` holds why the provider could not answer, when it
    /// could not, for the failure text should the dial fail too.
    Dial {
        unanswered: Option<String>,
    },
    /// Keep checking without dialing while the provider suspends the machine.
    Suspending,
    /// Do not dial; the host is suspended.
    Suspended {
        resume_failed: Option<String>,
    },
    Stopped,
    /// Do not dial; the attempt fails with this text and the ladder retries.
    Refuse(String),
}

/// Preserve the distinction between an unknown answer and an unanswered read.
/// Provider implementations supply state and wording. Static provider policy
/// decides whether a failed status channel also prevents the dial.
fn environment_gate(
    observed: Result<EnvironmentStatus, StatusUnanswered>,
    when_unanswered: WhenStatusUnanswered,
) -> EnvironmentGate {
    match observed {
        Ok(EnvironmentStatus::Running) => EnvironmentGate::Dial { unanswered: None },
        Ok(EnvironmentStatus::Stopped) => EnvironmentGate::Stopped,
        Ok(EnvironmentStatus::Suspending) => EnvironmentGate::Suspending,
        Ok(EnvironmentStatus::Suspended { resume_failed }) => {
            EnvironmentGate::Suspended { resume_failed }
        }
        Ok(
            EnvironmentStatus::Changing(reason)
            | EnvironmentStatus::Missing(reason)
            | EnvironmentStatus::NotFound(reason)
            | EnvironmentStatus::Unknown(reason),
        ) => EnvironmentGate::Refuse(reason),
        Err(StatusUnanswered(reason, _, _)) => match when_unanswered {
            WhenStatusUnanswered::DialAnyway => EnvironmentGate::Dial {
                unanswered: Some(reason),
            },
            WhenStatusUnanswered::RetryLater => EnvironmentGate::Refuse(reason),
        },
    }
}

/// The attempt's end on an environment whose setup has not recorded where
/// Farhelm is installed: no dial, and the remedy is to run setup again.
fn setup_refusal(binding: &EnvironmentBinding) -> AttemptOutcome {
    let refusal = binding.handle.initial_setup_refusal();
    AttemptOutcome::Failed {
        diagnostic: Some(CommandFailure::reason("Preparing the host", false, refusal).into_view()),
        cause: UnreachableCause::TransportFailure,
        error: refusal.into(),
    }
}

/// A provider can rule out a dial without telling us whether it ran SSH.
/// Only a failed `command` can supply that evidence. Otherwise Hosts can
/// show the answer's lines while the public refusal still fits on one line.
fn status_refusal(error: String, command: Option<CommandFailure>) -> AttemptOutcome {
    AttemptOutcome::Failed {
        cause: UnreachableCause::TransportFailure,
        diagnostic: Some(command.map_or_else(
            || ConnectionFailure {
                sign_in: None,
                detail: format!("{}\nChecking host status", display_lines(&error)),
                sign_in_outcome: None,
            },
            CommandFailure::into_view,
        )),
        error: display_line(&error),
    }
}

/// Wall-clock now in unix milliseconds, for timestamps the UI shows. A clock
/// before the epoch reads as 0 rather than failing.
pub(crate) fn unix_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

/// How one connection attempt ended — the actor's whole decision surface,
/// named so [`HostActor::run`]'s loop reads as the state machine it is
/// rather than as nested error handling.
enum AttemptOutcome {
    /// Only the freeze survives a restart. The private SSH error belongs
    /// to this dial and an explicit retry may replace it.
    SignInNeeded(ConnectionFailure),
    /// Hello succeeded and the identity question was settled.
    Connected {
        client: Arc<SupervisorClient>,
        identity: Option<String>,
        build_version: String,
    },
    /// The peer answered and refused: protocol skew.
    Skew(VersionSkew),
    /// The same supervisor now answers to a different helm.
    OwnedElsewhere {
        host_identity: String,
        owner: farhelm_proto::HelmOwnerRefusal,
    },
    /// The peer answered with an identity that is not this row's.
    Mismatch {
        recorded: String,
        reported: String,
    },
    /// The peer answered with NO identity, against a row that has one on
    /// record — so there is nothing to compare and nothing to adopt.
    Unverified {
        recorded: String,
    },
    /// The peer's identity belongs to another registry row.
    Duplicate {
        twin: HostId,
        identity: String,
        /// The dial can still have an empty row after an earlier attempt
        /// recorded an identity and failed during browser forwarding setup.
        recorded: Option<String>,
    },
    /// The provider has yet to confirm suspension. A later check can
    /// still find the machine running without an intervening Resume.
    Suspending,
    /// Tensorlake reports the host's sandbox suspended (or failed to
    /// resume); nothing was dialed. Settles at once, like a refusal: retrying
    /// within the ladder would only ask Tensorlake the same question again.
    Suspended {
        resume_failed: Option<String>,
    },
    Stopped,
    /// No usable connection was established, including a hello that succeeded
    /// but whose identity recording or browser-link setup then failed.
    Failed {
        cause: UnreachableCause,
        /// Logged on every failed attempt and used for session refusals.
        error: String,
        /// Command evidence travels separately. The deadline owner fills
        /// in the observed stage when no command supplied a diagnosis.
        diagnostic: Option<ConnectionFailure>,
    },
    /// The manager interrupted this phase (a registry edit, or an explicit
    /// retry): nothing was settled and nothing should be published — the
    /// loop returns to its row-reload boundary instead.
    ///
    /// Produced only by [`HostActor::connect_phase`], never by a single
    /// attempt: an attempt either answers or fails.
    Interrupted {
        fresh_window: bool,
    },
}

/// A first dial whose host refused the input deadline, kept while a second
/// one asks for the version ([`HostActor::dial`]). If that one learns nothing
/// new, the attempt reports this failure together with its own command's
/// evidence.
struct RefusedDial {
    outcome: AttemptOutcome,
    ssh: Option<SshDiagnostics>,
}

/// Attempt evidence that outlives cancellation of the work under its deadline.
///
/// `deadlined_attempt` owns this value and lends it to the attempt. Dropping the
/// timed-out future therefore leaves its last observed boundary available. The
/// incarnation was sampled before the registry reload: a retarget or adoption
/// invalidates every later stage publication from the old configuration.
struct AttemptProgress {
    stage: ConnectionStage,
    active: bool,
    incarnation: u64,
    /// Kept outside the timed future: a failed handshake drops its reader,
    /// but natural exit and late stderr must still be observable until the
    /// shared attempt budget expires. Cancellation drops this owner too.
    ssh: Option<SshDiagnostics>,
    prior_marker_seen: bool,
    /// Malformed hello data outranks any exit observed while we wait for
    /// the command's remaining output, even if the deadline wins that wait.
    protocol_error: Option<anyhow::Error>,
    /// A status check or a take-over can stall before the supervisor dial.
    /// Neither the host's usual route nor an earlier SSH sign-in tells us
    /// whether this step has started a command (R-FNM4N).
    before_dial: Option<BeforeDial>,
    status_command: Option<CommandFailure>,
    /// The first dial ended the way a helper too old for the input deadline
    /// ends it, so [`HostActor::dial`] still owes the dial without it.
    deadline_refused: bool,
}

/// The pending step survives cancellation so a timeout can name it without
/// implying the local database write failed. It may even commit afterwards.
#[derive(Clone, Copy)]
enum BeforeDial {
    CheckingStatus,
    CheckingDuplicate,
    SavingCleanupNote,
}

impl AttemptProgress {
    /// Keep the protocol diagnosis in the deadline owner's hands for the
    /// entire settle allowance. A completed wait returns it to the ordinary
    /// error path, which already owns the process snapshot.
    async fn settle_protocol_error(
        &mut self,
        error: anyhow::Error,
        settle: impl std::future::Future<Output = SshSnapshot>,
    ) -> (anyhow::Error, SshSnapshot) {
        self.protocol_error = Some(error);
        let snapshot = settle.await;
        (
            self.protocol_error
                .take()
                .expect("the pending protocol error"),
            snapshot,
        )
    }

    /// After cancellation only the evidence already in hand counts. A
    /// natural exit can explain silence, but cannot explain away a bad frame.
    fn timeout_detail(
        &self,
        row: &HostRow,
        snapshot: Option<SshSnapshot>,
    ) -> (UnreachableCause, String) {
        if let Some(step) = self.before_dial {
            let detail = match step {
                BeforeDial::CheckingStatus => "checking host status",
                BeforeDial::CheckingDuplicate => "waiting to check for a duplicate host",
                BeforeDial::SavingCleanupNote => {
                    "waiting to record credential cleanup before taking over"
                }
            };
            return (UnreachableCause::TransportFailure, detail.into());
        }
        match snapshot {
            Some(snapshot) => ssh_failure_detail(
                row,
                self.stage,
                self.prior_marker_seen,
                &snapshot,
                self.protocol_error.is_none(),
                self.protocol_error.as_ref(),
            ),
            None => (
                UnreachableCause::TransportFailure,
                stage_failure_context(self.stage).to_string(),
            ),
        }
    }
}

/// A bounded, process-local capability fact for exactly one dial configuration.
///
/// The newest observation may learn its marker after hello. Fold that fact into
/// `seen` before replacing it, rather than treating hello as a stderr barrier.
struct SshCapability {
    dialed: DialedAs,
    seen: bool,
    latest: Option<SshObservation>,
}

impl SshCapability {
    /// Forget proof from any different destination, executable or state directory.
    /// Returning to an earlier endpoint does not restore a hidden endpoint map.
    fn for_dial<'a>(slot: &'a mut Option<Self>, dialed: &DialedAs) -> &'a mut Self {
        if slot.as_ref().is_none_or(|entry| entry.dialed != *dialed) {
            *slot = Some(Self {
                dialed: dialed.clone(),
                seen: false,
                latest: None,
            });
        }
        let entry = slot
            .as_mut()
            .expect("the current dial has a capability record");
        entry.seen |= entry
            .latest
            .as_ref()
            .is_some_and(|observation| observation.snapshot().connected_marker_seen);
        entry
    }
}

/// Keep a settled dial result from crossing a retarget that arrived while it
/// was being returned.
///
/// The manager publishes the edited row before nudging the actor. A settled
/// result can still be waiting at this boundary, so publishing it would put
/// the old connection or old diagnostic back on the new row. Returning
/// `None` drops the complete outcome (including a connected client), while
/// preserving the active-window request for the reload that follows.
fn take_settled_outcome(
    outcome: AttemptOutcome,
    attempt: u64,
    active: &mut bool,
    nudge: &mut NudgeReceiver,
) -> Option<AttemptOutcome> {
    // An interrupted attempt already consumed the nudge that ended it and
    // carries that request's fresh-window decision itself. Leave any newer
    // nudge for the next loop pass; consuming it here could replace a true
    // fresh-window request with a later plain retry.
    if matches!(&outcome, AttemptOutcome::Interrupted { .. }) {
        return Some(outcome);
    }
    let Some(request) = taken_nudge(nudge) else {
        return Some(outcome);
    };
    if matches!(outcome, AttemptOutcome::SignInNeeded(_)) && request.acknowledge_sign_in(attempt) {
        return Some(outcome);
    }
    *active |= request.fresh_window;
    None
}

/// Settle a pass whose refusal publication a manager withdrawal overtook (a
/// retarget, an adoption or a hold; see [`HostActor::set_refusal`]).
///
/// The withdrawal has published the row's new state and nudges the actor
/// right after. Taking that nudge here, as the duplicate arm does, keeps it
/// from cutting short the next pass's first dial, which is the attempt it
/// asked for. On a multi-threaded runtime the nudge can trail by a moment
/// and is not there yet to take; that costs at most one interrupted dial,
/// whose interrupt carries the withdrawal's own window. Returns whether the
/// taken nudge asked for the active window.
fn overtaken_refusal(nudge: &mut NudgeReceiver) -> bool {
    taken_nudge(nudge).is_some_and(|request| request.fresh_window)
}

impl HostActor {
    /// Hold here if this actor's manager has a test gate installed for this
    /// actor's destination: the boundary just before a duplicate result is
    /// published.
    #[cfg(test)]
    async fn before_duplicate_publication(&self) {
        hold_at_gate(&self.duplicate_gate, &self.destination()).await;
    }

    /// Hold here if this actor's manager has a refresh-publication gate
    /// installed for this actor's destination: the boundary after a refresh
    /// has checked for a pending retarget and before it publishes. A
    /// retarget landing in this interval is the race
    /// [`PublishGuard::WhileCurrent`] closes, and a test cannot otherwise
    /// time one into it.
    #[cfg(test)]
    async fn before_refresh_publication(&self) {
        hold_at_gate(&self.refresh_gate, &self.destination()).await;
    }

    /// Hold here if this actor's manager has a connect-publication gate
    /// installed for this actor's destination: the boundary after a dial has
    /// settled and been checked for a pending retarget, before the new
    /// connection's first publish ([`PublishGuard::WhileIncarnation`]).
    #[cfg(test)]
    async fn before_connect_publication(&self) {
        hold_at_gate(&self.connect_gate, &self.destination()).await;
    }

    /// Hold here if this actor's manager has a refusal-publication gate
    /// installed for this actor's destination: the boundary after a refusal
    /// has settled (and survived [`take_settled_outcome`]'s retarget check),
    /// before it is published. A retry landing in this interval is the one
    /// whose ticket the refusal's attempt number must not pass, and a test
    /// cannot otherwise time one into it.
    ///
    /// A starting actor also stops here just before it restores a persisted
    /// sign-in freeze, after it has reloaded its row: the window in which a
    /// retry or a destination edit must keep the freeze from being shown
    /// again.
    #[cfg(test)]
    async fn before_refusal_publication(&self) {
        hold_at_gate(&self.refusal_gate, &self.destination()).await;
    }

    /// Wait out a "Sign-in needed" freeze (R-MX1T3) with the store's copy
    /// in step, so a helm restarted mid-freeze starts the host frozen too.
    ///
    /// `dialed` is the configuration the asking dial used: the freeze is
    /// persisted before the wait, guarded by it (see
    /// [`HelmStore::set_sign_in_needed`]). `None` means the freeze was
    /// restored from the store and is already there. Persisting before the
    /// wait, not concurrently with it, keeps the order "set, then lift" even
    /// when a retry lands at once.
    ///
    /// A retry ends the wait and lifts the in-memory freeze, so the
    /// persisted one is lifted with it. A store failure on either side is
    /// logged and not retried here: the in-memory freeze stays the authority
    /// while this actor runs, a set that failed costs the promise across a
    /// restart and across a hold (both read the row back), and a lift that
    /// failed is repaired by [`Self::lift_stale_sign_in_freeze`].
    ///
    /// A manager withdrawal also ends the wait, since the actor has to
    /// start over for it, but a hold is not a request to sign in: toggling
    /// Tailscale holds the host before it writes the new setting, and that
    /// write can still fail. So a withdrawal during the wait, which moves
    /// the connection token away from `incarnation` (the token the freeze
    /// was published under), leaves both copies of the freeze alone and
    /// returns [`FreezeWait::Held`]. The caller parks if held and, once
    /// released, restores the freeze from the row if it is still there. An
    /// edit that did commit, under a hold or as a retarget, cleared the row
    /// in its own write, which is what lets that pass dial instead (R-K0SBY,
    /// R-SKZ9H).
    ///
    /// Keying on the token rather than on the hold still being set matters
    /// when the hold's park wait times out: its caller may release before
    /// this check runs, and the released hold would then read as a retry.
    /// A retry this wait cannot honor (one sent while the host is held, which
    /// the park takes in, or one that wakes the wait just before a
    /// withdrawal lands and so reads as [`FreezeWait::Held`]) still counts:
    /// the retry route lifts the persisted freeze before it nudges, so the
    /// pass after the release finds the row unfrozen and dials. That fails
    /// only when the retry's lift runs before this actor's own freeze write
    /// above lands and a hold then arrives before the nudge: the release
    /// restores the freeze the write left. A hold landing
    /// between a dial's sign-in stop and its publication, before this wait
    /// is reached, is not covered: the outcome is dropped unpersisted and
    /// the host is tried after the release. That window has no await in it.
    async fn wait_out_sign_in_freeze(
        &self,
        dialed: Option<DialedAs>,
        incarnation: u64,
        nudge: &mut NudgeReceiver,
    ) -> FreezeWait {
        if let Some(dialed) = dialed {
            match self.store.set_sign_in_needed(self.id, &dialed).await {
                Ok(true) => {}
                Ok(false) => debug!(
                    "the host's connection settings changed after the asking dial; not persisting its sign-in freeze"
                ),
                Err(error) => warn!(
                    error = %error,
                    "could not persist the sign-in freeze; a helm restart would try the host again"
                ),
            }
        }
        let attempt = self.status.borrow().refusal_attempt;
        wait_after_sign_in_stopped(nudge, attempt).await;
        // Every withdrawal moves the token before it nudges, and nothing
        // else moves it while the actor waits here (the actor's own
        // publications are the only other movers).
        if self.status.borrow().incarnation != incarnation {
            return FreezeWait::Held;
        }
        if let Err(error) = self.store.clear_sign_in_needed(self.id).await {
            warn!(error = %error, "could not lift the persisted sign-in freeze; the next pass will try again");
        }
        FreezeWait::Lifted
    }

    /// Take in who manages the host, as the dial of `row` just learned it:
    /// into the row at once, and into the store for the next helm.
    ///
    /// A failed write is only logged. The answer still holds for what this
    /// pass publishes, and the next one that reaches the host tries again.
    /// Until then automatic updates go by the older record, which is the
    /// price of not failing a working connection over it.
    async fn learn_manager(&self, row: &mut HostRow, manager: KnownManager) {
        match self
            .store
            .record_host_manager(self.id, &DialedAs::of(row), manager.clone())
            .await
        {
            Ok(true) => {}
            Ok(false) => debug!(
                "the host's connection settings changed after the dial; not recording who manages it"
            ),
            Err(error) => warn!(error = %error, "could not record who manages the host"),
        }
        row.known_manager = Some(manager);
    }

    /// Lift a persisted freeze this actor is not in: a row that still says
    /// "Sign-in needed" on any pass but the first, or the first after a
    /// withdrawal interrupted a freeze ([`FreezeWait::Held`]), describes a
    /// lift that failed to reach the store, and would otherwise freeze the
    /// host at the next helm start although the user already retried.
    async fn lift_stale_sign_in_freeze(&self) {
        if let Err(error) = self.store.clear_sign_in_needed(self.id).await {
            warn!(error = %error, "could not lift a stale persisted sign-in freeze");
        }
    }

    /// Publish a refusal state together with the number of the dial it
    /// answers (see [`ActorStatus::refusal_attempt`]), unless a manager
    /// withdrawal has overtaken this pass. Returns the connection token it
    /// published under, or `None` when it did not publish (see
    /// [`Self::publish_refresh`]).
    ///
    /// `incarnation` is the token the pass read before reloading its row.
    /// A retarget that lands after that read has already published the
    /// edited row as connecting, and a refusal from the old destination
    /// written over it would pair the new row with the old connection's
    /// state (R-H7FQC). That is not only a glimpse: an ownership refusal
    /// is read back at the top of the next pass as standing evidence, so
    /// the new destination would keep it, Retry included. A caller whose
    /// publish was dropped waits for nothing and starts the next pass
    /// ([`overtaken_refusal`]).
    #[must_use]
    fn set_refusal(
        &self,
        state: HostState,
        attempt: u64,
        incarnation: u64,
        diagnostic: Option<ConnectionFailure>,
    ) -> Option<u64> {
        self.publish_refresh(
            state,
            None,
            LiveSessions::Clear,
            None,
            PublishGuard::WhileIncarnation(incarnation),
            Some(RefusalPublication {
                attempt,
                after_interrupt: false,
                recorded_identity: None,
            }),
            diagnostic,
        )
    }

    /// Run this host's connection until the task is aborted, or until this
    /// entry's registry row disappears.
    ///
    /// Two exits, and the second is a backstop rather than the normal path:
    /// removal ordinarily goes through
    /// [`ConnectionManager::sync_registry`], which aborts the task
    /// outright, but an actor that outlived its own row retires itself
    /// instead of dialing a host the registry no longer knows. Its
    /// supervisor publishes [`HostState::Retired`] either way, so an entry
    /// whose actor is gone never keeps claiming the connection it had.
    ///
    /// The outer loop is the state machine's top level and every iteration
    /// answers the same question in the same order: may this entry connect
    /// at all, can it, and — once it has — keep its cache fresh until the
    /// connection dies. Structuring it as a loop rather than as mutually
    /// recursive per-state functions is what keeps every path back to
    /// "start over" identical, including the ones a future state would add.
    ///
    /// `row` is re-read from the store at the top of each pass, BEFORE
    /// anything else including the duplicate freeze, and never cached
    /// across one: a destination edit must take effect on the next
    /// attempt — for a frozen entry as much as for a healthy one, which is
    /// how editing a duplicate's destination can resolve it while its twin
    /// is still there — and a row that has DISAPPEARED ends the actor. That
    /// last case is a backstop rather than the normal path — removal goes
    /// through [`ConnectionManager::sync_registry`], which aborts the task
    /// outright — but it means a removal this actor somehow outlived
    /// cannot leave it dialing a host the registry no longer knows.
    ///
    /// `active` tracks which of the two regimes R-HJNNB
    /// describes this pass belongs to, and getting it wrong is the bug
    /// this comment exists to prevent: without it, every re-probe would
    /// unfold a whole fresh sixty-second retry ladder, so a host that has
    /// been down for an hour would be dialed roughly every seven seconds
    /// forever rather than every forty-five — the exact "hammering a dead
    /// host" behavior the two-regime design exists to avoid. A fresh
    /// active window is granted only where something actually CHANGED:
    /// startup, a connection that was up and was lost, the resolution of a
    /// freeze, and a registry edit (which is the same kind of event, and is
    /// the one that arrives as a [`Nudge`] asking for it). A re-probe that
    /// fails simply re-probes again, and so does a plain user retry.
    ///
    /// `nudge` is the manager's interrupt, and every wait in every phase
    /// races it — including the dial itself. Whatever it interrupts, the
    /// answer is the same: come back HERE, to the top of the loop, and
    /// decide again from the registry as it now stands. That is what makes
    /// "the edit took effect" true for an actor mid-ladder, mid-dial,
    /// mid-refresh, or frozen, without each of those states needing its own
    /// notion of what an edit means.
    async fn run(
        self,
        mut row: HostRow,
        mut nudge: NudgeReceiver,
        mut refresh: watch::Receiver<u64>,
        mut startup: bool,
    ) {
        let mut active = true;
        let mut stopped = StoppedEpisode::default();
        let mut last_settled_interrupt = 0;
        // Taken on the first pass that reaches the dial, so only an actor's
        // start honors the persisted freeze, and re-armed when a
        // withdrawal (a hold, a retarget) interrupts a freeze
        // ([`FreezeWait::Held`]), so the first pass after it honors the row
        // again. See the check below.
        let mut restore_sign_in_freeze = row.sign_in_needed;
        loop {
            // Read BEFORE the reload: see `PublishGuard::WhileIncarnation`.
            let incarnation = self.status.borrow().incarnation;
            match self.reload_row().await {
                RowStatus::Present(fresh) => row = *fresh,
                RowStatus::Removed => {
                    info!("registry row is gone; the connection actor is stopping");
                    return;
                }
                RowStatus::Unknown => {}
            }
            *self.destination.lock().expect("destination mutex poisoned") =
                display_destination(&row);

            // Parked under a hold: say so, then wait for nudges until the
            // manager releases it. Whatever the hold's own nudge interrupted
            // (a dial, a live connection, a wait) has already been dropped
            // on the way here, so from this point the actor reaches nothing.
            let hold = self.status.borrow().hold;
            if let Some(hold) = hold {
                self.status.send_modify(|status| status.parked = Some(hold));
                let request = next_nudge(&mut nudge).await;
                // The release asks for the ladder when the host should be
                // tried in earnest again (a teardown that failed, a resume).
                active |= request.fresh_window;
                continue;
            }

            // R-MX1T3: a freeze the previous helm, or this actor before a
            // withdrawal interrupted it, left on the row holds without
            // dialing, exactly as if this actor's own dial had just asked,
            // until a retry or an edit lifts it. Both halves of the
            // condition matter: the spawn-time row is what an explicit retry
            // that revives the actor clears (`ConnectionManager::nudge_now`),
            // and the reloaded row is what a connection-settings edit
            // clears. Attempt 0 says no dial of this helm is being answered,
            // so no retry's ticket mistakes this for its own refusal. The
            // dial after the lift is no longer the startup dial.
            if std::mem::take(&mut restore_sign_in_freeze) && row.sign_in_needed {
                startup = false;
                #[cfg(test)]
                self.before_refusal_publication().await;
                // A retry or an edit that arrived while the row was being
                // reloaded has already lifted this freeze (R-K0SBY, R-SKZ9H):
                // restoring it would publish Sign-in needed for a moment,
                // over an edit's new row at that (R-H7FQC). Start the next
                // pass instead, so an edit is dialed from its own row and
                // not from the one read before it. Provisioning's nudge
                // preserves the freeze (R-MX1T3), as it does in the wait.
                //
                // A withdrawal after the token read above (a hold placed
                // after the park check, a retarget) takes both of these
                // exits too, its nudge looking like a retry's and its token
                // dropping the publish. A hold is no more a request to sign
                // in here than in the wait ([`FreezeWait::Held`]), so a moved
                // token re-arms the restore and the row decides on the pass
                // after: a retarget has cleared it, a failed held edit has
                // not.
                if let Some(request) = taken_nudge(&mut nudge)
                    && !request.preserves_sign_in()
                {
                    restore_sign_in_freeze = self.status.borrow().incarnation != incarnation;
                    active = true;
                    continue;
                }
                let Some(published) =
                    self.set_refusal(HostState::SignInNeeded, 0, incarnation, None)
                else {
                    restore_sign_in_freeze = true;
                    active |= overtaken_refusal(&mut nudge);
                    continue;
                };
                if self
                    .wait_out_sign_in_freeze(None, published, &mut nudge)
                    .await
                    == FreezeWait::Held
                {
                    restore_sign_in_freeze = true;
                }
                active = true;
                continue;
            }
            if row.sign_in_needed {
                self.lift_stale_sign_in_freeze().await;
            }

            // An empty ladder is one attempt and no retries — exactly what
            // a background re-probe is. See this function's own docs on
            // `active`.
            let ladder: &[Duration] = if active {
                &self.cadence.connect_backoff
            } else {
                &[]
            };
            // A failed row reload may still be using an older registry row.
            // Keep the actor's confirmation until a newer Running observation.
            let suspension = match &self.status.borrow().state {
                HostState::Suspended { suspension, .. } => *suspension,
                _ => None,
            };
            let known_owner_refusal =
                matches!(self.status.borrow().state, HostState::OwnedElsewhere { .. });
            let (outcome, attempt) = self
                .connect_phase(
                    &row,
                    ladder,
                    active && !known_owner_refusal,
                    incarnation,
                    &mut nudge,
                    std::mem::take(&mut startup),
                )
                .await;
            let running_seen_at = self.status.borrow().running_seen_at;
            self.retire_suspend_attribution(&row, running_seen_at);
            let Some(outcome) = take_settled_outcome(outcome, attempt, &mut active, &mut nudge)
            else {
                // The manager already published the retargeted row. Reload
                // it before doing anything with the old dial's answer.
                continue;
            };
            // Retry can interrupt the re-probe's sleep, its dial, or a result about to be published.
            // Spend it on the first settled dial that follows. An interrupted dial has no answer yet.
            let after_interrupt = nudge.interrupt_seen != last_settled_interrupt;
            if !matches!(outcome, AttemptOutcome::Interrupted { .. }) {
                last_settled_interrupt = nudge.interrupt_seen;
            }
            if known_owner_refusal
                && matches!(
                    &outcome,
                    AttemptOutcome::Failed { .. }
                        | AttemptOutcome::SignInNeeded(_)
                        | AttemptOutcome::Stopped
                        | AttemptOutcome::Suspending
                        | AttemptOutcome::Suspended { .. }
                )
            {
                // The attempt did not settle ownership. Retain the refusal
                // as it stands AFTER the check, since record_environment_status
                // may have added or cleared a suspension while Retry ran.
                let refusal = self.status.borrow().state.clone();

                // An ownership refusal waits for an explicit nudge below,
                // so there are no periodic re-probes here. Each Retry can
                // open a new master earlier in its ladder, even if it ends
                // with the same suspension and the same refusal on screen.
                if matches!(
                    outcome,
                    AttemptOutcome::Suspending | AttemptOutcome::Suspended { .. }
                ) {
                    self.transport.release_shared_connections(&row).await;
                }
                let diagnostic = match &outcome {
                    AttemptOutcome::Failed { diagnostic, .. } => diagnostic.clone(),
                    AttemptOutcome::SignInNeeded(detail) => Some(detail.clone()),
                    _ => None,
                };
                let Some(published) = self.set_refusal(refusal, attempt, incarnation, diagnostic)
                else {
                    active |= overtaken_refusal(&mut nudge);
                    continue;
                };
                if matches!(outcome, AttemptOutcome::SignInNeeded(_)) {
                    // Persisted like the plain freeze below: a restarted
                    // helm has no ownership evidence to show, so it shows
                    // Sign-in needed and still dials nothing. A hold ends
                    // the ownership evidence too (it replaces the shown
                    // state), so the pass after its release does the same.
                    if self
                        .wait_out_sign_in_freeze(Some(DialedAs::of(&row)), published, &mut nudge)
                        .await
                        == FreezeWait::Held
                    {
                        row.sign_in_needed = true;
                        restore_sign_in_freeze = true;
                    }
                } else {
                    next_nudge(&mut nudge).await;
                }
                active = true;
                continue;
            }
            #[cfg(test)]
            if matches!(
                outcome,
                AttemptOutcome::Skew(_)
                    | AttemptOutcome::OwnedElsewhere { .. }
                    | AttemptOutcome::Mismatch { .. }
                    | AttemptOutcome::Unverified { .. }
                    | AttemptOutcome::Duplicate { .. }
            ) {
                self.before_refusal_publication().await;
            }
            match outcome {
                AttemptOutcome::Connected {
                    client,
                    identity,
                    build_version,
                } => {
                    stopped = StoppedEpisode::default();
                    if row.kind.has_own_tunnels() {
                        // Register before the first await. An earlier save is
                        // visible to our read, a later one retires this client
                        // even if serve hasn't published it yet.
                        self.status.send_if_modified(|status| {
                            if status.incarnation == incarnation && status.hold.is_none() {
                                status.setting_up_tunnels = Arc::downgrade(&client);
                            }
                            false
                        });
                    }
                    // Drop the forwards before acknowledging a suspend or
                    // removal hold, including cancellation of this task.
                    // Tunnel loading can wait on storage. A hold must cancel
                    // that acquisition too, or a late read could claim ports
                    // after Suspend has already retired the connection.
                    let resources = tokio::select! {
                        biased;
                        request = next_nudge(&mut nudge) => {
                            active |= request.fresh_window;
                            None
                        }
                        resources = async {
                            // Before anything is published: from then on the
                            // host may restart on another protocol version,
                            // and this is what lets it be updated by itself.
                            self.learn_manager(&mut row, KnownManager::ThisFarhelm).await;
                            self.connected_resources(&row, Arc::clone(&client)).await
                        } => resources,
                    };
                    let Some(_connected_resources) = resources else {
                        self.status.send_if_modified(|status| {
                            status.setting_up_tunnels = Default::default();
                            false
                        });
                        client.retire();
                        continue;
                    };
                    self.serve(
                        client,
                        identity,
                        build_version,
                        incarnation,
                        &mut nudge,
                        &mut refresh,
                    )
                    .await;
                    // A connection that WAS up and was lost earns a fresh
                    // active window: a supervisor restarted by hand is
                    // back within a second or two, and that is precisely
                    // the case the early ladder steps exist for. A
                    // connection dropped because the row was retargeted
                    // earns it for the same reason — the new destination
                    // deserves the same first-attempt urgency a returning
                    // host gets.
                    active = true;
                }
                AttemptOutcome::Skew(skew) => {
                    // An owner reported here overrules an earlier connection.
                    // No report proves nothing, since most hosts are too old
                    // to make one, so what the row remembers stays.
                    if let Some(owner) = skew.peer_owner_refusal {
                        self.learn_manager(&mut row, KnownManager::Other(owner.tag))
                            .await;
                    }
                    // The peer's build string enters the STATE verbatim,
                    // deliberately. It is already bounded at the wire
                    // boundary (`MAX_BUILD_VERSION_BYTES`), and the surface
                    // it is rendered on from here is JSON, where serde
                    // escapes control characters correctly and a
                    // Debug-quoted value would just be an ugly one. The
                    // escaping belongs where the hazard is — a terminal —
                    // and that is the log site below.
                    self.publish_refresh(
                        HostState::VersionSkew {
                            peer_protocol: skew.peer_protocol,
                            peer_build: skew.peer_build,
                            our_protocol: skew.our_protocol,
                            our_build: skew.our_build,
                            remediation: skew_remediation(
                                &row,
                                skew.peer_protocol,
                                skew.our_protocol,
                            ),
                            known_manager: row.known_manager.clone(),
                            identity_unexpected: skew.peer_host_identity.is_some()
                                && skew.peer_host_identity != row.host_identity,
                        },
                        None,
                        LiveSessions::Clear,
                        None,
                        PublishGuard::WhileIncarnation(incarnation),
                        Some(RefusalPublication {
                            attempt,
                            after_interrupt,
                            recorded_identity: None,
                        }),
                        None,
                    );
                    active = self.hold(&mut nudge, self.cadence.reprobe).await;
                }
                AttemptOutcome::Mismatch { recorded, reported } => {
                    if self
                        .set_refusal(
                            HostState::IdentityMismatch { recorded, reported },
                            attempt,
                            incarnation,
                            None,
                        )
                        .is_none()
                    {
                        active |= overtaken_refusal(&mut nudge);
                        continue;
                    }
                    // Frozen with NO timer: only a user decision
                    // (adopt, or a fixed destination) can resolve this,
                    // and re-probing would churn the trail with a
                    // question nobody answered. See
                    // `HostState::IdentityMismatch`.
                    next_nudge(&mut nudge).await;
                    // Whatever nudged this is a user decision, so the retry
                    // it asked for happens immediately and with a full
                    // active window behind it — regardless of whether the
                    // nudge itself asked for one.
                    active = true;
                }
                AttemptOutcome::OwnedElsewhere {
                    host_identity,
                    owner,
                } => {
                    self.learn_manager(&mut row, KnownManager::Other(owner.tag.clone()))
                        .await;
                    if self
                        .set_refusal(
                            HostState::OwnedElsewhere {
                                host_identity,
                                owner,
                                suspending_observed_at: None,
                            },
                            attempt,
                            incarnation,
                            None,
                        )
                        .is_none()
                    {
                        active |= overtaken_refusal(&mut nudge);
                        continue;
                    }
                    next_nudge(&mut nudge).await;
                    active = true;
                }
                AttemptOutcome::SignInNeeded(diagnostic) => {
                    let Some(published) = self.set_refusal(
                        HostState::SignInNeeded,
                        attempt,
                        incarnation,
                        Some(diagnostic),
                    ) else {
                        active |= overtaken_refusal(&mut nudge);
                        continue;
                    };
                    if self
                        .wait_out_sign_in_freeze(Some(DialedAs::of(&row)), published, &mut nudge)
                        .await
                        == FreezeWait::Held
                    {
                        // See `FreezeWait::Held`: the row read before this
                        // dial predates the freeze.
                        row.sign_in_needed = true;
                        restore_sign_in_freeze = true;
                    }
                    active = true;
                }
                AttemptOutcome::Unverified { recorded } => {
                    if self
                        .set_refusal(
                            HostState::IdentityUnverified { recorded },
                            attempt,
                            incarnation,
                            None,
                        )
                        .is_none()
                    {
                        active |= overtaken_refusal(&mut nudge);
                        continue;
                    }
                    // Re-probed, unlike a mismatch: there is no decision to
                    // wait for here, only a host that might start reporting
                    // its identity again. See `HostState::IdentityUnverified`.
                    active = self.hold(&mut nudge, self.cadence.reprobe).await;
                }
                AttemptOutcome::Duplicate {
                    twin,
                    identity,
                    recorded,
                } => {
                    #[cfg(test)]
                    self.before_duplicate_publication().await;
                    // A retarget can land after the duplicate answer settles
                    // but before this arm publishes it. Keep the manager's
                    // new Connecting state and retry from the reloaded row;
                    // publishing this old answer would re-freeze the actor
                    // on the destination and identity it no longer uses.
                    if let Some(request) = taken_nudge(&mut nudge) {
                        active |= request.fresh_window;
                        continue;
                    }
                    if self
                        .publish_refresh(
                            HostState::Duplicate { twin, identity },
                            None,
                            LiveSessions::Clear,
                            None,
                            PublishGuard::WhileIncarnation(incarnation),
                            Some(RefusalPublication {
                                attempt,
                                after_interrupt: false,
                                recorded_identity: recorded,
                            }),
                            None,
                        )
                        .is_none()
                    {
                        active |= overtaken_refusal(&mut nudge);
                        continue;
                    }
                    // Frozen with NO timer, like a mismatch: only the user's
                    // Retry or edit (or a restart) asks again. See
                    // `HostState::Duplicate`.
                    next_nudge(&mut nudge).await;
                    active = true;
                }
                AttemptOutcome::Failed {
                    cause,
                    error,
                    diagnostic,
                } => {
                    self.publish_refresh(
                        HostState::Unreachable {
                            cause,
                            last_error: error,
                        },
                        None,
                        LiveSessions::Clear,
                        None,
                        if after_interrupt {
                            PublishGuard::AfterInterrupt(incarnation, &nudge.channel)
                        } else {
                            PublishGuard::WhileIncarnation(incarnation)
                        },
                        None,
                        diagnostic,
                    );
                    active = self.hold(&mut nudge, self.cadence.reprobe).await;
                }
                AttemptOutcome::Suspending => {
                    let previous = match &self.status.borrow().state {
                        HostState::EnvironmentChanging { observed_at, .. } => *observed_at,
                        _ => None,
                    };
                    // Withhold competing actions before waiting on SSH.
                    self.set_state(
                        HostState::EnvironmentChanging {
                            direction: farhelm_proto::LifecycleDirection::Suspending,
                            requested_at: None,
                            observed_at: Some(previous.unwrap_or_else(unix_millis)),
                            starting: false,
                        },
                        incarnation,
                        None,
                    );
                    // A master opened before the pause can hang even if
                    // the next check already finds the machine running.
                    if previous.is_none() {
                        self.transport.release_shared_connections(&row).await;
                    }
                    active = self.hold(&mut nudge, self.cadence.reprobe).await;
                }
                AttemptOutcome::Suspended { resume_failed } => {
                    stopped = StoppedEpisode::default();
                    let previous = match &self.status.borrow().state {
                        HostState::Suspended { observed_at, .. } => Some(*observed_at),
                        _ => None,
                    }
                    .filter(|&at| running_seen_at.is_none_or(|seen| at >= seen));
                    // On the way in only: a master opened before the
                    // suspension would hang the next session on it, and
                    // the re-probes that follow open nothing.
                    if previous.is_none() {
                        self.transport.release_shared_connections(&row).await;
                    }
                    self.set_state(
                        HostState::Suspended {
                            observed_at: previous
                                .unwrap_or_else(|| unix_millis().max(running_seen_at.unwrap_or(0))),
                            suspension: suspension.or(row.environment_suspension).filter(|saved| {
                                running_seen_at.is_none_or(|seen| saved.at >= seen)
                            }),
                            resume_failed,
                        },
                        incarnation,
                        None,
                    );
                    active = self.hold(&mut nudge, self.cadence.reprobe).await;
                }
                AttemptOutcome::Stopped => {
                    if !matches!(self.status.borrow().state, HostState::Stopped { .. }) {
                        self.transport.release_shared_connections(&row).await;
                    }
                    // The answer came over the route the start will use, so
                    // nothing else has to be ready first. In particular, the
                    // place's own supervisor may be down, or belong to another
                    // helm, while its command route works (R-3B3G0).
                    let auto_start = row.environment_binding().is_some_and(|binding| {
                        use farhelm_proto::environment::StoppedStartPolicy;
                        match binding.provider().on_stopped() {
                            StoppedStartPolicy::AutoStartOnce => true,
                            StoppedStartPolicy::ManualResume => false,
                        }
                    });
                    // Publish first. The owned operation may immediately take
                    // a hold, whose intent must not be overwritten afterwards.
                    self.set_state(
                        HostState::Stopped {
                            start_failed: stopped.failed.clone(),
                        },
                        incarnation,
                        stopped.diagnostic.clone(),
                    );
                    if auto_start && let Some(manager) = self.manager.upgrade() {
                        stopped.schedule(manager, row.id);
                    }
                    loop {
                        tokio::select! {
                            request = next_nudge(&mut nudge) => { active = request.fresh_window; break; }
                            _ = tokio::time::sleep(self.cadence.reprobe) => { active = false; break; }
                            result = async {
                                match stopped.start.as_mut() {
                                    Some(task) => task.await,
                                    None => std::future::pending().await,
                                }
                            } => {
                                let Some(manager) = self.manager.upgrade() else { return };
                                if stopped.finish(&manager, row.id, result) {
                                    self.set_state(
                                        HostState::Stopped { start_failed: stopped.failed.clone() },
                                        incarnation, stopped.diagnostic.clone(),
                                    );
                                }
                            }
                        }
                    }
                }
                AttemptOutcome::Interrupted { fresh_window } => {
                    // Nothing was settled and nothing was published: start
                    // the pass again against whatever the registry says
                    // now. The regime is preserved unless the nudge asked
                    // for the ladder, so a user's retry against an
                    // unreachable host stays a single probe.
                    active = active || fresh_window;
                }
            }
        }
    }

    /// One connection window: an immediate attempt, then one per `ladder`
    /// step, stopping at the first attempt that settles the question
    /// either way.
    ///
    /// "Settles" is broader than "succeeds". A transport failure is worth
    /// retrying — the host may be booting — but a REFUSAL is not: skew,
    /// an identity mismatch, and a duplicate are all answers, and retrying
    /// them six more times over a minute would only produce six identical
    /// answers while delaying the state the user needs to see. So those
    /// three return immediately and the ladder is spent only on failures.
    ///
    /// `ladder` rather than [`Cadence::connect_backoff`] directly, because
    /// this function serves both regimes: the active window passes the
    /// real ladder, a background re-probe passes an empty one and thereby
    /// makes exactly one attempt. See [`Self::run`]'s docs.
    ///
    /// `active` also governs whether [`HostState::Connecting`] is
    /// PUBLISHED. A background re-probe deliberately leaves the host's
    /// existing state alone while it dials: an entry that has been
    /// unreachable overnight must read as unreachable, not flicker into
    /// "connecting" and back every forty-five seconds — which would both
    /// mislead the UI and drown the reconnection trail (R-X0VQ2's actual
    /// requirement) in two phase-transition lines per probe per host. The
    /// probe's outcome is what changes the state, if anything does.
    /// Every wait AND every attempt in this phase is racing the manager's
    /// nudge, which is what stops an edit from being ignored for a whole
    /// window: without it a ladder started against the old destination
    /// would keep dialing it for up to a minute after the user retargeted
    /// the row, and a hung dial would ignore the edit for as long as
    /// [`Cadence::attempt_timeout`] allows. Losing that race cancels the
    /// attempt in flight — which, for the ssh transport, kills the child
    /// (see `transport::ProcessChannel`) rather than leaving it behind.
    async fn connect_phase(
        &self,
        row: &HostRow,
        ladder: &[Duration],
        active: bool,
        incarnation: u64,
        nudge: &mut NudgeReceiver,
        startup: bool,
    ) -> (AttemptOutcome, u64) {
        let mut last: Option<AttemptOutcome> = None;
        // The number of the most recent dial. Every path out of the loop
        // below has dialed at least once (the immediate attempt has no wait
        // in front of it), so it is never zero on return.
        let mut number = 0;
        // Even an unattributed pause is confirmed. Keep its observation
        // visible through the first provider check, until we actually dial.
        let confirmed_suspend = matches!(self.status.borrow().state, HostState::Suspended { .. });
        for attempt in 0..=ladder.len() as u32 {
            if active && (!confirmed_suspend || attempt > 0) {
                self.set_state(
                    HostState::Connecting {
                        attempt,
                        stage: ConnectionStage::WaitingToConnect,
                        last_error: match &last {
                            Some(AttemptOutcome::Failed { error, .. }) => Some(error.clone()),
                            _ => None,
                        },
                    },
                    incarnation,
                    match &last {
                        Some(AttemptOutcome::Failed { diagnostic, .. }) => diagnostic.clone(),
                        _ => None,
                    },
                );
            }
            if attempt > 0 {
                let wait = ladder[attempt as usize - 1];
                if let Some(nudge) = self.wait_or_nudge(nudge, wait).await {
                    return (
                        AttemptOutcome::Interrupted {
                            fresh_window: nudge.fresh_window,
                        },
                        number,
                    );
                }
            }
            debug!(
                attempt,
                destination = %self.destination(),
                "opening a connection to the host supervisor"
            );
            // Drawn immediately before the dial races the next nudge, and
            // that placement is the whole contract with
            // `ConnectionManager::retry_now_with_fresh_window`'s ticket: a
            // dial that began before a retry read its ticket holds a number
            // at or below it, so its answer (a refusal from the supervisor
            // that was there BEFORE) can never pass for the retry's own.
            // Drawing the number after the dial, or at settlement, would let
            // a dial that started against the old supervisor carry a
            // post-ticket number.
            number = self
                .attempts
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                + 1;
            let asked = std::sync::atomic::AtomicBool::new(false);
            let dial = self.deadlined_attempt(
                row,
                active,
                incarnation,
                startup && attempt == 0,
                number,
                &asked,
            );
            tokio::pin!(dial);
            let mut fresh_after_question = false;
            let outcome = loop {
                tokio::select! {
                    request = next_nudge(nudge) => {
                        if asked.load(Ordering::Relaxed) && request.acknowledge_sign_in(number)
                        {
                            fresh_after_question |= request.fresh_window;
                        } else {
                            if asked.load(Ordering::Relaxed) {
                                self.record_sign_in(incarnation, number, PromptedSignIn::Finished(tokio::time::Instant::now()));
                            }
                            // Attach may have joined this dial first. A plain Retry then must not cost it the retries it asked for.
                            break AttemptOutcome::Interrupted {
                                fresh_window: fresh_after_question || request.fresh_window,
                            };
                        }
                    }
                    outcome = &mut dial => break outcome,
                }
            };
            match &outcome {
                AttemptOutcome::Failed {
                    error, diagnostic, ..
                } => {
                    warn!(
                        attempt,
                        destination = %self.destination(),
                        error = ?error,
                        "host connection attempt failed"
                    );
                    // Two paths skip the next backoff publication. An
                    // ownership refusal keeps its phase through retries,
                    // and Attach can restart the ladder after a question.
                    // In both cases this completed failure is still new.
                    if fresh_after_question || (!active && (attempt as usize) < ladder.len()) {
                        self.publish_failure(incarnation, diagnostic.clone());
                    }
                    // An answer got SSH through. If the new supervisor was still coming up, Attach's fresh
                    // retry window starts now, even when this was the last dial of the old window.
                    if fresh_after_question {
                        return (AttemptOutcome::Interrupted { fresh_window: true }, number);
                    }
                    last = Some(outcome);
                }
                _ => return (outcome, number),
            }
        }
        (
            last.expect("the loop always runs at least the immediate attempt"),
            number,
        )
    }

    /// A withdrawal can race the last poll of the SSH future. Use the same guard as stage
    /// publication, but keep these timestamps off the fleet feed. Attach polls the snapshot.
    fn record_sign_in(&self, incarnation: u64, number: u64, progress: PromptedSignIn) {
        self.status.send_if_modified(|status| {
            if status.incarnation == incarnation && status.hold.is_none() {
                status.prompted_sign_in = Some((number, progress));
            }
            false
        });
    }

    /// One attempt, bounded by [`Cadence::attempt_timeout`].
    ///
    /// Expiry is an ORDINARY failed attempt, not a state of its own: the
    /// ladder steps, the re-probe cadence, and the unreachable state all
    /// behave exactly as they do for a refused connection, which is the
    /// whole point — a peer that accepts a connection and then says nothing
    /// must cost this actor no more than one that refuses outright. The
    /// last observed boundary survives the cancelled future, so expiry names
    /// the unfinished step without introducing a separate deadline for it.
    async fn deadlined_attempt(
        &self,
        row: &HostRow,
        active: bool,
        incarnation: u64,
        startup: bool,
        number: u64,
        asked: &std::sync::atomic::AtomicBool,
    ) -> AttemptOutcome {
        let prior_marker_seen = {
            let mut capability = self.ssh_capability.lock().expect("SSH capability mutex");
            SshCapability::for_dial(&mut capability, &DialedAs::of(row)).seen
        };
        let mut progress = AttemptProgress {
            stage: ConnectionStage::WaitingToConnect,
            active,
            incarnation,
            ssh: None,
            prior_marker_seen,
            protocol_error: None,
            before_dial: None,
            status_command: None,
            deadline_refused: false,
        };
        // Sign-in has its own bounded dial and a longer deadline while the user answers. The established
        // connection then gets the normal deadline for opening the supervisor stream and completing its hello.
        let mut waiting = |open| {
            if open && !asked.swap(true, Ordering::Relaxed) {
                self.record_sign_in(incarnation, number, PromptedSignIn::Authenticating);
            }
            self.publish_sign_in_stage(incarnation, open);
        };
        let sign_in = self
            .transport
            .sign_in(row, self.cadence.attempt_timeout, startup, &mut waiting)
            .await;
        // Only the interactive preflight is worth keeping. Once it has settled, an Attach can restart an
        // ordinary supervisor dial through the authenticated master, so an old hello cannot decide this run.
        if asked.swap(false, Ordering::Relaxed) {
            let result = if sign_in.is_ok() {
                PromptedSignIn::Finished(tokio::time::Instant::now())
            } else {
                PromptedSignIn::Failed
            };
            self.record_sign_in(incarnation, number, result);
        }
        if let Err(error) = sign_in {
            let command = error.downcast_ref::<CommandFailure>().cloned();
            if error.is::<crate::ssh_sign_in::SignInNeeded>() {
                return AttemptOutcome::SignInNeeded(
                    command
                        .unwrap_or_else(|| {
                            CommandFailure::reason("SSH sign-in", true, "Sign-in did not finish.")
                        })
                        .into_sign_in_view(),
                );
            }
            let preflight = error.downcast_ref::<crate::ssh_sign_in::BeforeQuestion>();
            let started = preflight.is_some();
            let mut outcome = if let Some(preflight) = preflight {
                // This child is opening a master. Even a natural exit 75
                // here says nothing about a remote supervisor.
                let mut detail =
                    "SSH sign-in failed while connecting or logging in to the host".to_owned();
                append_process_detail(&mut detail, &preflight.snapshot, "SSH", false);
                if preflight.timed_out {
                    self.connection_timeout(UnreachableCause::TransportFailure, detail)
                } else {
                    failure(row, anyhow::anyhow!("{detail}"))
                }
            } else {
                failure(row, error)
            };
            if let AttemptOutcome::Failed {
                error, diagnostic, ..
            } = &mut outcome
            {
                *diagnostic = Some(command.map_or_else(
                    || failure_summary("SSH sign-in", started, error),
                    CommandFailure::into_view,
                ));
            }
            return outcome;
        }
        let mut outcome = match tokio::time::timeout(
            self.cadence.attempt_timeout,
            self.attempt(row, &mut progress),
        )
        .await
        {
            Ok(outcome) => outcome,
            Err(_) => {
                // Snapshot now, with no settlement after the deadline. The
                // timeout has already dropped the attempt and its pipes, but
                // this outer owner still holds any natural exit evidence.
                let (cause, context) = progress.timeout_detail(
                    row,
                    progress.ssh.as_ref().map(SshDiagnostics::timeout_snapshot),
                );
                self.connection_timeout(cause, context)
            }
        };
        if let AttemptOutcome::Failed {
            cause,
            error,
            diagnostic,
        } = &mut outcome
        {
            if let Some(step) = progress.before_dial {
                *diagnostic = Some(match step {
                    BeforeDial::CheckingStatus => {
                        self.record_environment_status(incarnation, None);
                        // Only an observed status command can say whether SSH ran.
                        ConnectionFailure {
                            sign_in: None,
                            sign_in_outcome: None,
                            detail: progress.status_command.as_ref().map_or_else(
                                || error.clone(),
                                |command| format!("{error}\n{}", command.detail()),
                            ),
                        }
                    }
                    BeforeDial::CheckingDuplicate => {
                        failure_summary("Checking for a duplicate host", false, error)
                    }
                    BeforeDial::SavingCleanupNote => {
                        failure_summary("Recording credential cleanup", false, error)
                    }
                });
                return outcome;
            }
            // A too-long state path still permits ordinary key authentication. Explain its effect on interactive
            // sign-in only when that batch attempt fails before a supervisor can answer.
            if progress.stage == ConnectionStage::ConnectingToHost
                && let Some(unavailable) = self.transport.sign_in_unavailable(row)
            {
                *error = format!("{unavailable} {error}");
                if let Some(detail) = diagnostic {
                    detail.detail = format!("{unavailable}\n{}", detail.detail);
                }
            }
            if let Some(ssh) = progress.ssh.as_ref()
                && let Some(command) = ssh.command_failure()
            {
                // The helper's stderr can itself suggest starting by hand.
                // Where Update applies, keep it with the private invocation
                // and unexpected stdout in Hosts and Copy. Otherwise the public
                // diagnosis includes the bounded tail and (when exact on a
                // non-updatable entry) the start command.
                let mut evidence = String::new();
                if *cause == UnreachableCause::RemoteSupervisorStopped {
                    append_process_detail(&mut evidence, &ssh.snapshot(), "SSH", true);
                    evidence = display_line(&evidence);
                }
                *diagnostic = Some(ConnectionFailure {
                    sign_in: None,
                    detail: format!(
                        "{error}{evidence}\n{}{}",
                        ssh.stdout_lead(),
                        command.detail()
                    ),
                    sign_in_outcome: None,
                });
            } else if diagnostic.is_none() {
                *diagnostic = Some(failure_summary(
                    "Connecting to the supervisor",
                    false,
                    error,
                ));
            }
        }
        outcome
    }

    /// Both kinds of deadline allow a retry. Only a supervisor dial can
    /// have learned enough before cancellation to suggest Update.
    fn connection_timeout(&self, cause: UnreachableCause, detail: String) -> AttemptOutcome {
        failure_with_cause(
            cause,
            anyhow::anyhow!(
                "the connection attempt did not complete within {:?}: {detail}",
                self.cadence.attempt_timeout,
            ),
        )
    }

    /// A question can make an unreachable host visibly wait for sign-in. A previous ownership refusal still blocks
    /// setup until a new supervisor hello provides ownership evidence. Its prompt only appears in the question list.
    fn publish_sign_in_stage(&self, incarnation: u64, open: bool) {
        let (attempt, last_error) = match &self.status.borrow().state {
            HostState::Connecting {
                attempt,
                last_error,
                ..
            } => (*attempt, last_error.clone()),
            HostState::OwnedElsewhere { .. } => return,
            _ => (0, None),
        };
        self.publish_refresh(
            HostState::Connecting {
                attempt,
                stage: if open {
                    ConnectionStage::WaitingForSignIn
                } else {
                    ConnectionStage::ConnectingToHost
                },
                last_error,
            },
            None,
            LiveSessions::Retain,
            None,
            PublishGuard::WhileIncarnation(incarnation),
            None,
            None,
        );
    }

    /// Publish a genuine stage change only while this attempt still owns the row.
    ///
    /// Re-probes collect the same timeout evidence without changing their persistent
    /// unreachable/refused state. No task or timer can publish after this attempt
    /// ends, and the existing publication guard closes the withdrawal race.
    fn advance_attempt(&self, progress: &mut AttemptProgress, stage: ConnectionStage) {
        if progress.stage == stage
            || (progress.stage == ConnectionStage::SettingUp
                && stage == ConnectionStage::WaitingForHello)
        {
            return;
        }
        progress.stage = stage;
        if !progress.active {
            return;
        }
        let state = self.status.borrow().state.clone();
        let HostState::Connecting {
            attempt,
            last_error,
            ..
        } = state
        else {
            return;
        };
        self.publish_refresh(
            HostState::Connecting {
                attempt,
                stage,
                last_error,
            },
            None,
            LiveSessions::Retain,
            None,
            PublishGuard::WhileIncarnation(progress.incarnation),
            None,
            None,
        );
    }

    /// Apply remote/local placement only after the identity outcome permits connection.
    /// Both recorded and identity-less peers use this acknowledgement boundary. A failed
    /// configuration stays unpublished and follows the ordinary connection retry path.
    async fn accepted_connection(
        &self,
        row: &HostRow,
        client: Arc<SupervisorClient>,
        identity: Option<String>,
        build_version: String,
        progress: &AttemptProgress,
    ) -> AttemptOutcome {
        let enabled = row.kind.is_remote();
        if let Err(error) = client.set_browser_forwarding(enabled).await {
            let snapshot = if let Some(ssh) = progress.ssh.as_ref() {
                // Pending RPCs fail before the background task publishes its
                // closed flag. The typed loss error covers that ordering gap;
                // an ordinary refusal waits only if closure is already known.
                let closed = request_lost_connection(&error)
                    || tokio::select! {
                        biased;
                        () = client.closed() => true,
                        () = std::future::ready(()) => false,
                    };
                Some(if closed {
                    ssh.settle().await
                } else {
                    ssh.snapshot()
                })
            } else {
                None
            };
            return attempt_failure(row, error, progress, false, snapshot);
        }
        AttemptOutcome::Connected {
            client,
            identity,
            build_version,
        }
    }

    /// One connection attempt after sign-in. Status checks and take-over
    /// preparation share the dial's deadline with identity recording and
    /// acknowledged browser-link setup.
    ///
    /// Identity is settled HERE, on the connect path, and not on a later
    /// refresh, because the hello is the only place an identity crosses
    /// the wire: a host whose identity changed is necessarily a different
    /// connection, so there is no window in which a live connection's
    /// identity could drift out from under this decision.
    ///
    /// The row's configuration is captured BEFORE the dial and carried into
    /// the identity write, so a hello that crosses the wire while the user
    /// is retargeting the row cannot commit the old endpoint's identity
    /// under the new one (see [`DialedAs`]).
    async fn attempt(&self, row: &HostRow, progress: &mut AttemptProgress) -> AttemptOutcome {
        self.advance_attempt(
            progress,
            match row.kind {
                HostKind::Local => ConnectionStage::ConnectingToSupervisor,
                HostKind::Ssh | HostKind::Tensorlake | HostKind::Podman => {
                    ConnectionStage::ConnectingToHost
                }
            },
        );
        let Some(binding) = row.environment_binding() else {
            return self.dial(row, progress).await;
        };
        // A reused image can already answer as a copied supervisor. Only
        // initial setup's copied-state check may authorize this row's first
        // dial, by durably recording both install coordinates. The explicit
        // provisioning hold alone cannot survive a manager restart.
        //
        // The status may be asked before that, so that a sandbox suspended in
        // the meantime offers Resume. Without a record of our own create, the
        // name could belong to somebody else's sandbox, so nothing is asked.
        let installed = row.remote_farhelm.is_some() && row.remote_state_dir.is_some();
        if !installed
            && !(binding.provider().checks_status_before_installation()
                && binding.handle.has_created_or_pending_resource())
        {
            return setup_refusal(&binding);
        }
        progress.before_dial = Some(BeforeDial::CheckingStatus);
        let observed = match self.providers.get(binding.provider()) {
            Ok(provider) => {
                crate::environment::observe_status_command(
                    &mut progress.status_command,
                    provider.status(&binding),
                )
                .await
            }
            Err(reason) => Err(reason),
        };
        progress.before_dial = None;
        if !installed {
            return self.unfinished_outcome(progress.incarnation, &binding, observed);
        }
        self.record_environment_status(
            progress.incarnation,
            observed
                .as_ref()
                .ok()
                .map(|answer| (answer, &binding.handle)),
        );
        let command = observed
            .as_ref()
            .err()
            .and_then(|unanswered| unanswered.1.as_deref().cloned());
        let gate = environment_gate(observed, binding.provider().when_status_unanswered());
        if progress.active
            && matches!(gate, EnvironmentGate::Dial { .. })
            && matches!(self.status.borrow().state, HostState::Suspended { .. })
        {
            // The provider check ended the quiet part of this attempt. Give an actual dial its ordinary progress.
            self.publish_refresh(
                HostState::Connecting {
                    attempt: 0,
                    stage: progress.stage,
                    last_error: None,
                },
                None,
                LiveSessions::Clear,
                None,
                PublishGuard::WhileIncarnation(progress.incarnation),
                None,
                None,
            );
        }
        match gate {
            EnvironmentGate::Dial { unanswered: None } => {
                self.record_running();
                self.dial(row, progress).await
            }
            EnvironmentGate::Dial {
                unanswered: Some(reason),
            } => match self.dial(row, progress).await {
                // An unanswered status check helps explain a failed dial
                // (R-3RFY3). A local take-over check or save can fail before
                // that dial starts, regardless of whether the host is up.
                AttemptOutcome::Failed {
                    cause,
                    error,
                    diagnostic,
                } if progress.before_dial.is_none() => AttemptOutcome::Failed {
                    cause,
                    diagnostic,
                    error: format!("{error} ({})", peer_text(&reason)),
                },
                outcome => {
                    if matches!(outcome, AttemptOutcome::Connected { .. }) {
                        self.record_running();
                    }
                    outcome
                }
            },
            EnvironmentGate::Suspending => AttemptOutcome::Suspending,
            EnvironmentGate::Suspended { resume_failed } => AttemptOutcome::Suspended {
                resume_failed: resume_failed.map(|details| peer_text(&details)),
            },
            EnvironmentGate::Stopped => AttemptOutcome::Stopped,
            EnvironmentGate::Refuse(error) => status_refusal(error, command),
        }
    }

    /// What a status answer means before setup recorded where Farhelm is
    /// installed. No answer leads to a dial, because the copied-state check has
    /// not passed (R-W601X). Three things are worth showing: a suspension, so
    /// that Hosts offers Resume, a saved machine that is gone, and a key that is
    /// not known to reach the machine. Setup cannot continue on the last two.
    /// Everything else ends in the advice to run setup again.
    fn unfinished_outcome(
        &self,
        incarnation: u64,
        binding: &EnvironmentBinding,
        observed: Result<EnvironmentStatus, StatusUnanswered>,
    ) -> AttemptOutcome {
        let saved = binding.handle.has_saved_resource();
        // Not finding an outstanding create doesn't settle what became of it
        // (R-689P5). Recording no answer keeps the host counted as possibly
        // billing, and still retires an older one.
        let settled = saved || !matches!(observed, Ok(EnvironmentStatus::NotFound(_)));
        self.record_environment_status(
            incarnation,
            observed
                .as_ref()
                .ok()
                .filter(|_| settled)
                .map(|answer| (answer, &binding.handle)),
        );
        match observed {
            Ok(EnvironmentStatus::Suspending) => AttemptOutcome::Suspending,
            Ok(EnvironmentStatus::Suspended { resume_failed }) => AttemptOutcome::Suspended {
                resume_failed: resume_failed.map(|details| peer_text(&details)),
            },
            Ok(EnvironmentStatus::Missing(reason) | EnvironmentStatus::NotFound(reason))
                if saved =>
            {
                status_refusal(reason, None)
            }
            Ok(EnvironmentStatus::Running) => {
                // An older suspension's time and cause end here too.
                self.record_running();
                setup_refusal(binding)
            }
            Ok(
                EnvironmentStatus::Stopped
                | EnvironmentStatus::Changing(_)
                | EnvironmentStatus::Missing(_)
                | EnvironmentStatus::NotFound(_)
                | EnvironmentStatus::Unknown(_),
            )
            | Err(StatusUnanswered(_, _, AskAgain::Later)) => setup_refusal(binding),
            Err(StatusUnanswered(reason, command, AskAgain::WithAnotherKey)) => {
                status_refusal(reason, command.map(|command| *command))
            }
        }
    }

    /// Record the answer before dialing. The dial can hang or fail with the
    /// same diagnostic as last time even though the provider's answer changed.
    /// A hold or withdrawal that overtook this check invalidates its answer.
    fn record_environment_status(
        &self,
        incarnation: u64,
        observation: Option<(&EnvironmentStatus, &ProviderHandle)>,
    ) {
        // A name alone can refer to an outstanding create or a different
        // machine. Even a terminated namesake can't establish that the
        // machine we asked to create is gone (R-689P5, R-ER9V6).
        let missing = observation.and_then(|(answer, handle)| {
            (matches!(
                answer,
                EnvironmentStatus::Missing(_) | EnvironmentStatus::NotFound(_)
            ) && handle.has_saved_resource())
            .then_some(handle)
        });
        let answer = observation.map(|(answer, _)| answer);
        if self.status.send_if_modified(|status| {
            if status.hold.is_some()
                || status.incarnation != incarnation
                || (status.environment_status.as_ref() == answer
                    && status.missing_resource.as_deref() == missing)
            {
                return false;
            }
            // An ownership refusal stays visible throughout Retry. Publish
            // the suspension alongside it before waiting on SSH teardown.
            // The equality check above preserves the first observation time.
            if let HostState::OwnedElsewhere {
                suspending_observed_at,
                ..
            } = &mut status.state
            {
                *suspending_observed_at =
                    matches!(answer, Some(EnvironmentStatus::Suspending)).then(unix_millis);
            }
            status.environment_status = answer.cloned();
            status.missing_resource = missing.cloned().map(Arc::new);
            true
        }) {
            self.events.bump();
        }
    }

    /// Publish Running evidence even if Retry or Suspend cancels the dial.
    /// A hold can already be set when the answer arrives, so this update
    /// bypasses state publication and happens before the actor can park.
    fn record_running(&self) {
        let observed_at = unix_millis();
        self.status.send_modify(|status| {
            status.running_seen_at = status.running_seen_at.max(Some(observed_at));
        });
    }

    /// Dispatch the best-effort clear after dial or cancellation so its
    /// SQLite write cannot take time from that attempt's own registry reads.
    fn retire_suspend_attribution(&self, row: &HostRow, running_seen_at: Option<i64>) {
        if let Some(seen) = running_seen_at
            && row
                .environment_suspension
                .is_some_and(|saved| saved.at < seen)
        {
            let (store, host) = (self.store.clone(), self.id);
            tokio::spawn(async move {
                if let Err(error) = store.clear_suspend_attribution_before(host, seen).await {
                    warn!(host, %error, "could not retire old suspension attribution");
                }
            });
        }
    }

    /// Acquire connection-scoped leases inside the actor's cancellable hook.
    /// None means the connection is obsolete and needs another dial.
    ///
    /// An ordinary host has no provider, but an ordinary SSH host's
    /// credentials are delivered over this very connection: the delivery
    /// service registers it (with its client) and converges the host's files
    /// before Connected is published, as an environment provider's hook does,
    /// and the returned lease keeps the connection reachable for later saves
    /// until serving ends. The service decides which ordinary hosts take part
    /// (the local host does not).
    ///
    /// The local host takes no part in delivery, but credential files from
    /// before a take-over may still have to be removed there (R-VFXDK). That
    /// is tried first, so sessions started once the host shows connected do
    /// not get another helm's credentials.
    async fn connected_resources(
        &self,
        row: &HostRow,
        client: Arc<SupervisorClient>,
    ) -> Option<ConnectedResources> {
        if let Some(delivery) = &self.credential_delivery {
            delivery.clean_up_local_host(row, &client).await;
        }
        let Some(kind) = row.kind.environment_provider() else {
            let mut resources = ConnectedResources::default();
            // A credential replacement must find this client even if the
            // tunnel read stalls. Tunnel access is independent of delivery.
            if let Some(delivery) = &self.credential_delivery {
                resources._credentials = delivery
                    .connect_supervisor(row, Arc::clone(&client), &self.events)
                    .await;
            }
            if row.kind.has_own_tunnels() {
                // The proxy of every connection that gets here ends by itself
                // once this helm goes silent, so the listeners can't outlive
                // the helm that granted them (R-RXATZ, R-6E396).
                let definitions = self
                    .store
                    .tunnels_for_host(row.id)
                    .await
                    .map_err(|_| "Farhelm could not read this host's outbound tunnels");
                // Serialize starting the worker with a save withdrawing this
                // client. A late read must never reauthorize an old mapping.
                let status = self.status.borrow();
                if status.hold.is_some()
                    || !status.setting_up_tunnels.ptr_eq(&Arc::downgrade(&client))
                {
                    return None;
                }
                resources._tunnels = self.host_tunnels.start_host(
                    row.id,
                    definitions,
                    client,
                    Arc::clone(&self.events),
                );
            }
            return Some(resources);
        };
        Some(match self.providers.get(kind) {
            Ok(provider) => {
                provider
                    .connected(row, client, Arc::clone(&self.events))
                    .await
            }
            Err(_) => ConnectedResources::default(),
        })
    }

    /// Clear precisely the approval this attempt settled without publishing
    /// a change to the row's visible state.
    fn consume_takeover(&self, approved: &Takeover) {
        self.status.send_if_modified(|status| {
            if status.takeover.as_ref() == Some(approved) {
                status.takeover = None;
            }
            false
        });
    }

    /// Dial a host whose status allows it, and once more for its version if
    /// its helper is too old for the input deadline.
    ///
    /// [`Self::attempt`] applies the provider status gate before dialing an
    /// environment. Ordinary hosts go directly to the dial.
    ///
    /// Both dials spend this attempt's one time limit, and the second one's
    /// answer is the attempt's (R-6E396): a version difference, or a failure
    /// of its own such as a supervisor that isn't running. Without it, an
    /// old host would show a failed command instead of its version.
    async fn dial(&self, row: &HostRow, progress: &mut AttemptProgress) -> AttemptOutcome {
        let outcome = self.dial_once(row, progress, None).await;
        if !std::mem::take(&mut progress.deadline_refused) {
            return outcome;
        }
        let refused = RefusedDial {
            outcome,
            ssh: progress.ssh.clone(),
        };
        info!(
            destination = %self.destination(),
            "the host's farhelm may be too old for the input deadline; asking its version without it"
        );
        self.dial_once(row, progress, Some(refused)).await
    }

    /// Prepare any approved take-over before opening the transport. Only a
    /// real dial may change the delivery record or spend the approval.
    ///
    /// `refused` is the failure of a first dial whose input deadline the host
    /// refused. With it, this dial leaves the deadline out and only asks for
    /// the version. Its hello claims nothing on the host, a hello that matches
    /// after all is closed, and `refused` is the answer. So this helm neither
    /// owns nor uses anything through a connection without the deadline.
    async fn dial_once(
        &self,
        row: &HostRow,
        progress: &mut AttemptProgress,
        refused: Option<RefusedDial>,
    ) -> AttemptOutcome {
        // A dial that only asks for the version is an ownership probe
        // (R-SJNQK). The supervisor acts on a full hello before it answers:
        // it records the owner, and a take-over ends the other helm's
        // connections, all for a connection closed right after.
        let claims = refused.is_none();
        let dialed = DialedAs::of(row);
        // A dial that only asks for the version leaves the approval for the
        // next real one.
        let takeover = self
            .status
            .borrow()
            .takeover
            .as_ref()
            .filter(|approval| claims && approval.dialed == dialed)
            .cloned();
        if let Some(approved) = &takeover {
            progress.before_dial = Some(BeforeDial::CheckingDuplicate);
            let (recorded, twin) = match self
                .store
                .identity_for_dial(self.id, &dialed, Some(&approved.host_identity))
                .await
            {
                Ok(current) => current,
                Err(error) => return failure(row, error),
            };
            if let Some(twin) = twin {
                self.consume_takeover(approved);
                return AttemptOutcome::Duplicate {
                    twin,
                    identity: approved.host_identity.clone(),
                    recorded,
                };
            }
            if recorded
                .as_ref()
                .is_some_and(|id| id != &approved.host_identity)
            {
                self.consume_takeover(approved);
                return failure(
                    row,
                    anyhow::anyhow!("The host changed after you approved Take over. Press Retry."),
                );
            }
            progress.before_dial = None;
        }
        // The supervisor commits the new owner before it answers, so the
        // cleanup a take-over calls for is recorded before asking (R-VFXDK).
        // A failure, or this attempt's budget ending first, keeps the approval
        // for the next attempt. Saved before the supervisor connection opens,
        // so a failure here is not shown as an SSH failure (R-FNM4N).
        if takeover.is_some()
            && let Some(delivery) = &self.credential_delivery
        {
            progress.before_dial = Some(BeforeDial::SavingCleanupNote);
            if let Err(reason) = delivery.prepare_take_over(row).await {
                return failure(row, anyhow::Error::msg(reason));
            }
            progress.before_dial = None;
        }
        let connecting = if claims {
            self.transport.connect(row)
        } else {
            self.transport.connect_without_deadline(row)
        };
        let TransportConnection {
            io: (reader, writer),
            ssh,
            tailscale_peer,
            watchdog_enabled,
        } = match connecting.await {
            Ok(connection) => connection,
            Err(error) => {
                return failure(row, error.context(stage_failure_context(progress.stage)));
            }
        };
        // Not a change to show anyone, so it wakes no watcher. The answer to
        // this dial, which follows, does.
        self.status.send_if_modified(|status| {
            status.dialed_peer.clone_from(&tailscale_peer);
            false
        });
        // Install ownership before the client can fail and drop its reader.
        // Historical memory receives only the non-owning observation.
        if let Some(ssh) = ssh.as_ref() {
            let mut capability = self.ssh_capability.lock().expect("SSH capability mutex");
            SshCapability::for_dial(&mut capability, &dialed).latest = Some(ssh.observation());
        }
        progress.ssh = ssh;
        // Every process connection can report a connected marker, including
        // local container exec. Until then, its exit can explain an early
        // failure. An opened socket is already waiting for the hello.
        if progress.ssh.is_none() && row.ssh_access().is_none() {
            self.advance_attempt(progress, ConnectionStage::WaitingForHello);
        }
        // `start_for_host`, not `start`: this connection is the ONE path an
        // agent on this host has to the helm, and it carries the host's own
        // id because the helm cannot otherwise tell which fleet member an
        // upcall came from (see `crate::agent_requests`).
        let identity = match self.store.helm_identity().await {
            Ok(identity) => identity,
            Err(error) => return failure(row, error.context("reading the helm's identity")),
        };
        // The ladder reuses its row even if a previous attempt recorded an
        // identity before setup failed. Read it again for this hello (R-J9RA4).
        let recorded = match self.store.identity_for_dial(self.id, &dialed, None).await {
            Ok((recorded, _)) => recorded,
            Err(error) => return failure(row, error),
        };
        let hello = SupervisorClient::start_for_host_with_heartbeat(
            reader,
            writer,
            Arc::clone(&self.agent_requests),
            self.id,
            farhelm_proto::HelmHello {
                identity,
                answers_agent_requests: claims,
                expected_host_identity: takeover
                    .as_ref()
                    .map(|approval| approval.host_identity.clone())
                    .or_else(|| recorded.clone()),
                take_over: takeover
                    .as_ref()
                    .map(|approval| approval.owner_revision.clone()),
            },
            watchdog_enabled,
            tailscale_peer,
        );
        tokio::pin!(hello);
        let ssh = progress.ssh.clone();
        let hello_result = match ssh.as_ref() {
            Some(ssh) => tokio::select! {
                result = &mut hello => result,
                () = ssh.wait_connected() => {
                    self.advance_attempt(progress, ConnectionStage::WaitingForHello);
                    hello.await
                }
            },
            None => hello.await,
        };
        let skew = hello_result.as_ref().err().and_then(|error| {
            error
                .chain()
                .filter_map(|cause| cause.downcast_ref::<std::io::Error>())
                .find_map(VersionSkew::cause_of)
                .cloned()
        });
        if let Some(approved) = &takeover
            && (hello_result.is_ok()
                || skew.is_some()
                || hello_result
                    .as_ref()
                    .is_err_and(|error| error.is::<crate::client::HelmOwnershipRefused>()))
        {
            // A peer hello proves the attempt reached the supervisor. A
            // failed open or a proxy that never reached the socket leaves
            // the decision for the next dial. The supervisor's revision
            // blocks replay if it committed the change and its reply was lost.
            self.consume_takeover(approved);
        }
        let client = match hello_result {
            Ok(client) => client,
            Err(error) => {
                if let Some(refusal) = error.downcast_ref::<crate::client::HelmOwnershipRefused>() {
                    // A concurrent registration can have learned an identity
                    // since the hello. A refused hello cannot record first
                    // contact, but the same duplicate check comes before
                    // either Adopt or Take over (R-K156Q). Otherwise we'd
                    // offer to adopt an identity the other entry already holds.
                    let (recorded, twin) = match self
                        .store
                        .identity_for_dial(self.id, &dialed, refusal.host_identity.as_deref())
                        .await
                    {
                        Ok(current) => current,
                        Err(error) => return failure(row, error),
                    };
                    if let (Some(twin), Some(identity)) = (twin, &refusal.host_identity) {
                        return AttemptOutcome::Duplicate {
                            twin,
                            identity: identity.clone(),
                            recorded,
                        };
                    }
                    match (&recorded, &refusal.host_identity) {
                        (Some(recorded), Some(reported)) if reported != recorded => {
                            return AttemptOutcome::Mismatch {
                                recorded: recorded.clone(),
                                reported: reported.clone(),
                            };
                        }
                        (Some(recorded), None) => {
                            return AttemptOutcome::Unverified {
                                recorded: recorded.clone(),
                            };
                        }
                        (_, Some(host_identity)) => {
                            return AttemptOutcome::OwnedElsewhere {
                                host_identity: host_identity.clone(),
                                owner: refusal.owner.clone(),
                            };
                        }
                        (None, None) => return failure(row, error),
                    }
                }
                // The skew refusal reaches this side as an io::Error
                // payload on the handshake failure; recovering it as a
                // TYPE rather than by matching prose is what makes both
                // versions available to the state below. See
                // `farhelm_proto::io::VersionSkew`.
                if let Some(skew) = skew {
                    // Every PEER-SUPPLIED string here goes through
                    // `peer_text`. Bounding and escaping both matter: a
                    // build version is arbitrary bytes the
                    // far end chose, rendered straight onto an operator's
                    // terminal, so an escape sequence in it could repaint or
                    // hide what the operator was reading — a length cap
                    // bounds how much, not what.
                    //
                    // The payload's own `Display` still rides along (escaped
                    // like the rest): it is the refusal exactly as the
                    // handshake words it, and
                    // `farhelm_proto::io::VersionSkew`'s docs promise an
                    // operator reads it on the helm's stderr. Recovering the
                    // numbers as a TYPE is what the state machine needs; it
                    // is not a reason to withhold the sentence a human
                    // needs.
                    let peer_build = peer_text(&skew.peer_build);
                    let sentence = peer_text(&skew.to_string());
                    warn!(
                        peer_protocol = skew.peer_protocol,
                        peer_build = peer_build.as_str(),
                        our_protocol = skew.our_protocol,
                        destination = %self.destination(),
                        skew = sentence.as_str(),
                        "the host's supervisor refused the hello: protocol version skew"
                    );
                    return AttemptOutcome::Skew(skew);
                }
                if let Some(ssh) = progress.ssh.as_ref() {
                    let may_classify = handshake_termination(&error);
                    // Pipe closure and process exit are independently scheduled.
                    // Give unexpected command output the same short settle
                    // as early termination. It still cannot authorize exit
                    // classification over the protocol error.
                    let (error, snapshot) = if may_classify {
                        (error, ssh.settle().await)
                    } else if ssh.unexpected_stdout() {
                        let ssh = ssh.clone();
                        progress.settle_protocol_error(error, ssh.settle()).await
                    } else {
                        (error, ssh.snapshot())
                    };
                    progress.deadline_refused =
                        claims && may_classify && refused_input_deadline(row, &snapshot);
                    return attempt_failure(row, error, progress, may_classify, Some(snapshot));
                }
                // Without process evidence, an empty hello cannot distinguish a
                // missing supervisor from a failed transport. Keep the original
                // failure rather than guessing a remote start remedy.
                return failure(row, error.context(stage_failure_context(progress.stage)));
            }
        };

        // Dropping `client` closes the connection. The Hosts detail is built
        // from `progress.ssh`, so it goes back to the dial that failed:
        // naming the command that just worked would mislead (R-6E396).
        if let Some(refused) = refused {
            progress.ssh = refused.ssh;
            return refused.outcome;
        }

        // Identity recording can wait on the database before browser-link setup even
        // starts. Both belong to final setup, rather than a completed hello's stage.
        self.advance_attempt(progress, ConnectionStage::SettingUp);

        // The two fields, not the whole hello: the borrow has to end before
        // `client` can be moved into an outcome below, and cloning one
        // struct to then clone a field out of it again was a copy nobody
        // wanted.
        let (reported_identity, build_version) = {
            let hello = client.peer_hello();
            (hello.host_identity.clone(), hello.build_version.clone())
        };
        if recorded.is_none()
            && let Some(approved) = takeover
            && reported_identity.as_deref() != Some(approved.host_identity.as_str())
        {
            return failure(
                row,
                anyhow::anyhow!("The host changed after you approved Take over. Press Retry."),
            );
        }
        let Some(identity) = reported_identity else {
            // A supervisor with no identity to report. NOT an old
            // supervisor: one predating PLAN_M6.md item 2 speaks an older
            // protocol version and is refused at the hello gate long
            // before this, so what actually lands here is a construction
            // with no standing to mint one (a test peer, an embedded
            // supervisor built without a state directory to claim from).
            //
            // What happens next depends entirely on whether this ROW has an
            // identity on record, and the two answers are opposites.
            if let Some(recorded) = recorded {
                // FAIL CLOSED. This row was contacted before and learned an
                // identity; something is answering at its destination now
                // that will not say who it is. Connecting anyway would put
                // an unverified peer in charge of a host whose cache —
                // written under the recorded identity, and still in scope
                // for the merged list — describes a DIFFERENT install. That
                // is precisely the silent merge R-NEN0F forbids, arriving
                // by the one door the mismatch check cannot see through:
                // there is no reported identity to compare, so the
                // comparison never happens.
                //
                // A distinct state rather than `IdentityMismatch` because
                // the remedy is different and the UI must not offer the
                // wrong one: there is nothing to ADOPT here — no new
                // identity was presented — so the only ways out are fixing
                // the host so it reports its identity again, retargeting the
                // entry, or removing it. The old cache stays and serves
                // stale like any other non-connected host's, which is
                // exactly right: it is still the last thing this helm
                // actually verified.
                warn!(
                    recorded = peer_text(&recorded).as_str(),
                    build_version = peer_text(&build_version).as_str(),
                    destination = %self.destination(),
                    "the destination answered without an identity, but this entry has one on                      record; refusing to connect an unverified peer to a known host"
                );
                return AttemptOutcome::Unverified { recorded };
            }
            // No identity on either side: nothing to merge and nothing to
            // verify against. Connected and usable — sessions still list,
            // terminals still attach — but NOT cacheable, because the
            // cache's identity binding is what protects a stale refresh
            // from landing on the wrong install and there is nothing here
            // to bind to. Its sessions ride the actor's in-memory list
            // instead (see `LiveSessions`). Warned rather than silently
            // degraded: a host that never caches would otherwise show an
            // empty stale list with no explanation.
            warn!(
                build_version = peer_text(&build_version).as_str(),
                destination = %self.destination(),
                "the host's supervisor reported no identity; connecting without a session cache"
            );
            return self
                .accepted_connection(row, client, None, build_version, progress)
                .await;
        };

        // Duplicate detection is the STORE's answer, resolved in the same
        // transaction as the write it would have made. This used to be a
        // separate "does another row hold this identity" query here,
        // followed by a record — a check-then-write whose TOCTOU cost the
        // user the whole host: two actors reaching one new supervisor both
        // saw no twin, both recorded, and at the next helm start each saw
        // the other as its twin and BOTH froze, so a live host appeared
        // nowhere at all.
        //
        // Every non-`Recorded` answer below DROPS `client`, which tears the
        // connection down: that is what "a duplicate entry connects
        // nothing" means in practice, given that an identity can only be
        // learned by saying hello once. The same applies to the mismatch
        // arm.
        match self
            .store
            .record_first_contact_for_dial(self.id, &dialed, &identity)
            .await
        {
            Ok((FirstContactOutcome::Recorded, _)) => {
                info!(
                    identity = peer_text(&identity).as_str(),
                    build_version = peer_text(&build_version).as_str(),
                    destination = %self.destination(),
                    "host identity confirmed at hello"
                );
                self.accepted_connection(row, client, Some(identity), build_version, progress)
                    .await
            }
            Ok((FirstContactOutcome::Mismatch { recorded, reported }, _)) => {
                // Nothing was written — the store's API guarantees that,
                // not this call site's discipline — so freezing here
                // leaves the registry exactly as the user last left it.
                warn!(
                    recorded = peer_text(&recorded).as_str(),
                    reported = peer_text(&reported).as_str(),
                    destination = %self.destination(),
                    "the destination reports a different host identity; freezing until the user \
                     adopts it or fixes the destination"
                );
                AttemptOutcome::Mismatch { recorded, reported }
            }
            Ok((FirstContactOutcome::Collision { owner }, recorded)) => {
                warn!(
                    twin = owner,
                    identity = peer_text(&identity).as_str(),
                    destination = %self.destination(),
                    "this entry reaches a host another entry already owns; connecting nothing"
                );
                AttemptOutcome::Duplicate {
                    twin: owner,
                    identity,
                    recorded,
                }
            }
            Ok((FirstContactOutcome::StaleAttempt { current }, _)) => {
                // The row was retargeted while this handshake was in
                // flight, so the identity in hand describes the endpoint
                // the row USED to name. Treated as a failed attempt: there
                // is nothing wrong with the host, and the very next pass
                // dials what the registry says now.
                warn!(
                    identity = peer_text(&identity).as_str(),
                    dialed = ?dialed.destination,
                    current = ?current.destination,
                    "the host was reconfigured while this handshake was in flight; discarding \
                     what the previous configuration reported"
                );
                AttemptOutcome::Failed {
                    diagnostic: None,
                    cause: UnreachableCause::TransportFailure,
                    error: "the host was reconfigured while this connection attempt was in flight"
                        .to_string(),
                }
            }
            Err(error) => {
                // A storage failure is not a connection failure, but the
                // honest response is the same: this host has no settled
                // identity, so it must not serve or cache under one.
                attempt_failure(
                    row,
                    error.context("recording the host's identity"),
                    progress,
                    false,
                    None,
                )
            }
        }
    }

    /// The connected phase: refresh this host's cache on
    /// [`Cadence::refresh`] until the connection dies, then return so the
    /// caller can start a fresh active-retry window.
    ///
    /// The refresh tick and the connection's death are raced rather than
    /// polled, so an idle host's outage is noticed the moment it happens
    /// instead of at the next tick. That matters for the reconnect clock:
    /// the active-retry window is supposed to start at the LOSS, and a
    /// host that goes down one second after a refresh would otherwise
    /// spend most of a cadence looking healthy.
    /// Four things end this phase, and each is a real event rather than a
    /// timeout on a healthy connection: the peer closing, a refresh that
    /// expired or was refused as identity-stale (see [`RefreshStep`]), and
    /// a nudge from the manager (a registry edit, or an explicit retry).
    /// The nudge case cancels an in-flight refresh and publishes nothing
    /// further about this connection, because by then the manager has
    /// already published the new row's state and anything published here
    /// would describe a connection to the OLD one.
    ///
    /// Returning CONSUMES any nudge that arrived during the connection,
    /// whichever of the four endings actually won the race. Leaving one
    /// pending would interrupt the reconnection this return is about to
    /// start, which is a redundant dial and never a useful one: the return
    /// already delivers everything a nudge asks for.
    async fn serve(
        &self,
        client: Arc<SupervisorClient>,
        identity: Option<String>,
        build_version: String,
        incarnation: u64,
        nudge: &mut NudgeReceiver,
        refresh: &mut watch::Receiver<u64>,
    ) {
        // Anything sent before this connection existed is not about it.
        refresh.mark_unchanged();
        // Connection-local rather than durable: reconnecting must baseline
        // already-waiting sessions even when helm.db remembers a prior run.
        let mut alert_policy = crate::ntfy::Policy::default();
        let connected_at = tokio::time::Instant::now();
        // An identity-less host serves from memory from the moment it is
        // connected, starting with an empty list, not from its first
        // successful refresh. Creates are accepted as soon as the host is
        // `Connected`, and `remember_session` refuses to record into a list
        // that does not exist; publishing `Clear` here left a session created
        // before the first drain finished (or while drains kept failing,
        // each `Retain`ing the absent list) unrecorded, so it answered 404
        // until a refresh succeeded. Empty is also the honest starting
        // answer: nothing is known about this host yet, which is exactly
        // what the persisted scope showed for it before.
        let live = if identity.is_none() {
            LiveSessions::Set(Vec::new())
        } else {
            LiveSessions::Clear
        };
        #[cfg(test)]
        self.before_connect_publication().await;
        // Even a disconnect and reconnect coalesced into one feed wake
        // must start afresh. Wait for this connection's first full list.
        if let Some(manager) = self.manager.upgrade() {
            manager.activity.observe_listing(self.id, true);
        }
        // Guarded by the token read at the top of this pass: a retarget that
        // landed after the dial's own check would otherwise be undone here,
        // with a connection to the old destination that nothing has retired.
        // A dropped publish is harmless: the retarget's nudge ends this
        // connection on the loop's first wait.
        self.publish_refresh(
            HostState::Connected {
                identity: identity.clone(),
                build_version: build_version.clone(),
                last_refresh: RefreshHealth::Pending,
            },
            Some(Arc::clone(&client)),
            live,
            None,
            PublishGuard::WhileIncarnation(incarnation),
            None,
            None,
        );
        let mut ended = "the peer closed the connection";
        // Change hints (`ControlMsg::SessionsChanged`): the supervisor saying
        // something the user can see changed, so poll now. The count is each
        // hint's number; `answered` is the highest one a refresh that STARTED
        // after it has completed, and anything above it is pending. A refresh
        // already in flight when a hint arrives does not answer it: it may
        // have read the host before the change.
        let mut hints = client.hints();
        // Zero, not the current count: the connection's reader runs from the
        // handshake on, so a hint can arrive before this loop's first
        // refresh has started, and that refresh must answer it rather than
        // it counting as answered already. A new connection's count starts
        // at zero, so this is exactly "nothing answered yet".
        let mut answered = 0;
        // Hint pacing. Supervisor messages are untrusted, so the helm does
        // not rely on the supervisor's promise to space its hints
        // (`SESSIONS_CHANGED_MIN_GAP`): the wait's hint arm below does not
        // fire until that gap has passed since the last refresh that started
        // with a hint pending. Hints arriving during the gap need no queue,
        // since the count already collapses them into the one refresh that
        // follows, which answers them all. Only the hint's own wake is
        // paced; the poll, a user's refresh and a nudge race the gap and
        // never wait on it.
        let mut last_hint_refresh: Option<tokio::time::Instant> = None;
        // The health this connection last published. A discarded refresh
        // that succeeded publishes this again instead of its own (R-7TRZ7):
        // the recorded list is still the one this health describes.
        let mut kept_health = RefreshHealth::Pending;
        loop {
            // Marked seen here, so a hint arriving during this refresh shows
            // up as a change afterwards and gets a refresh of its own.
            let hints_at_start = *hints.borrow_and_update();
            let refresh_started = tokio::time::Instant::now();
            if hints_at_start > answered {
                last_hint_refresh = Some(refresh_started);
            }
            let mut step = tokio::select! {
                _ = next_nudge(nudge) => {
                    ended = "the host was reconfigured or an immediate retry was requested";
                    break;
                }
                step = self.refresh_once(&client, identity.as_deref()) => step,
            };
            // A supervisor that says it is sealed refuses every new session
            // for good. On a host that is not a disposable environment the
            // helm destroys nothing, so the host must not read as healthy.
            if self
                .foreign_seal
                .swap(false, std::sync::atomic::Ordering::Relaxed)
            {
                step.health = RefreshHealth::Failed {
                    error: "Farhelm on this host reports that it was closed to new sessions (sealed), \
                            which only happens to a sandbox or container being deleted; it will refuse \
                            every new session, Restart and terminal tab"
                        .to_string(),
                };
            }
            // A nudge that landed while the refresh was finishing means the
            // same thing as one that arrived a moment earlier; publishing
            // this connection's health now would overwrite the state the
            // manager just published for the edited row.
            if taken_nudge(nudge).is_some() {
                // The health is not published, but a cache change this
                // refresh already COMMITTED still has to be announced: the
                // bump below is never reached on this path, and the exit
                // publish usually compares equal (a retarget has already set
                // `Connecting`), so without this the window kept showing
                // the pre-refresh list until some later, unrelated bump.
                if step.cache_changed {
                    self.events.bump();
                }
                ended = "the host was reconfigured or an immediate retry was requested";
                break;
            }
            let end_connection = step.end_connection;
            let alert_observations = step.alert_observations;
            let listing_truncated = step.truncated == Some(true);
            let observed = alert_observations.is_some();
            let cache_changed = step.cache_changed;
            let discarded = step.discarded;
            // This refresh answers every hint it started after, if it
            // completed with a real listing. Answering one ALWAYS raises a
            // feed event, even when the cache compared equal: the hint is
            // the supervisor saying a client may be showing something stale,
            // and a client re-reads only on an event. The poll's own
            // changed-only rule is untouched for refreshes no hint asked for.
            let refresh_ok = matches!(step.health, RefreshHealth::Ok { .. });
            if !refresh_ok && let Some(manager) = self.manager.upgrade() {
                manager.activity.observe_listing(self.id, true);
            }
            let answers_hint = hints_at_start > answered && !discarded && refresh_ok;
            if answers_hint {
                answered = hints_at_start;
            }
            // A failure is news whether or not the refresh was kept.
            if !(discarded && refresh_ok) {
                kept_health = step.health;
            }
            #[cfg(test)]
            self.before_refresh_publication().await;
            // Guarded rather than unconditional: the nudge check above and
            // this publish are separate steps, and a retarget landing between
            // them has already withdrawn this client. Republishing it would
            // make the connection to the old destination routable again, and
            // mint a fresh connection token for it, until the next pass saw
            // the nudge. The guard decides inside the publish's own
            // `send_modify`, the same lock the retarget's withdrawal takes.
            self.publish_refresh(
                HostState::Connected {
                    identity: identity.clone(),
                    build_version: build_version.clone(),
                    last_refresh: kept_health.clone(),
                },
                Some(Arc::clone(&client)),
                step.live,
                step.truncated,
                PublishGuard::WhileCurrent,
                None,
                None,
            );
            // The publication gate may have yielded to a retarget. Hold the
            // same status read lock while consuming evidence and try-enqueueing:
            // a withdrawn connection must not alert for its former host row.
            let still_current = {
                let published = self.status.borrow();
                let current = published
                    .client
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(current, &client));
                if current && let Some(observations) = &alert_observations {
                    for settled in alert_policy.observe(
                        observations,
                        tokio::time::Instant::now(),
                        self.store.waiting_alerts_enabled(),
                    ) {
                        self.ntfy.enqueue(self.id, settled);
                    }
                    // A spell that ended withdraws its alert if it is still in
                    // the grace period: the session no longer waits for the user.
                    for id in alert_policy.take_ended() {
                        self.ntfy.cancel_waiting(&SessionKey::new(self.id, id));
                    }
                }
                current
            };
            // The same evidence ends blocked marks, and the same rule keeps a
            // withdrawn connection's listing from speaking for the row. After
            // the read lock is gone, since clearing a mark awaits the store.
            if still_current && let Some(observations) = &alert_observations {
                self.clear_finished_blocks(observations, listing_truncated)
                    .await;
            }
            // AFTER the publish, so a client that re-reads on this
            // revision sees a hosts list and a session list that already
            // agree: the rows are committed (the store's transaction
            // returned before this step was built) and the state beside
            // them is now published too. The publish above may already have
            // bumped for a state change; two bumps for one tick cost one
            // extra coalesced wake, whereas ordering the cache's bump
            // BEFORE the publish would let a client read the new rows
            // beside the previous refresh's health.
            if cache_changed || answers_hint {
                self.events.bump();
            }
            if let Some(reason) = end_connection {
                ended = reason;
                break;
            }
            // Refresh again as soon as the hint pacing allows, without
            // waiting for a further hint, when a hint is still unanswered and
            // either arrived during this refresh or this refresh was thrown
            // away by a seeded write. A FAILED refresh is left to the wait
            // below, so a failing host cannot spin: it is retried after
            // `FAILED_HINT_RETRY` while a hint is still unanswered or a
            // waiting session's alert is overdue (no faster, unless fresh
            // hints keep arriving), otherwise at the backstop poll.
            let pending = *hints.borrow() > answered;
            let retry_hint = pending && (discarded || hints.has_changed().unwrap_or(false));
            // A waiting session's ntfy alert is decided on a refresh at least
            // its settling time into the spell, and a session that stays waiting
            // sends no further hint, so the deadline gets a refresh of its
            // own rather than waiting for the backstop poll. Only a deadline
            // after this refresh's start wakes the loop directly: one this
            // refresh already passed must not wake it again at once, or a
            // failing host would spin. If this refresh observed nothing (it
            // failed or was discarded), such an overdue deadline is retried
            // at the failed-refresh pace instead of waiting for the poll.
            let overdue_alert = !observed
                && alert_policy
                    .next_deadline()
                    .is_some_and(|deadline| deadline <= refresh_started);
            let poll = if (pending && !refresh_ok) || overdue_alert {
                FAILED_HINT_RETRY.min(self.cadence.refresh)
            } else {
                self.cadence.refresh
            };
            let alert_deadline = alert_policy.next_deadline_after(refresh_started);
            tokio::select! {
                _ = client.closed() => break,
                _ = tokio::time::sleep(poll) => {}
                _ = async {
                    match alert_deadline {
                        Some(deadline) => tokio::time::sleep_until(deadline).await,
                        None => std::future::pending::<()>().await,
                    }
                } => {}
                // A refresh-only wake: loop straight back into another
                // drain WITHOUT leaving this connection. The whole
                // difference from the nudge arm below is that this one does
                // not `break` — see [`ActorHandle::refresh`].
                _ = async {
                    if refresh.changed().await.is_err() {
                        // A closed sender has no future wake to deliver.
                        // Park this branch so it cannot repeatedly win the
                        // select and turn one closure into a drain loop.
                        std::future::pending::<()>().await;
                    }
                } => {}
                nudge = next_nudge(nudge) => {
                    let _ = nudge;
                    ended = "the host was reconfigured or an immediate retry was requested";
                    break;
                }
                // A change hint (or one still owed, above): refresh now
                // instead of at the next poll, once the pacing gap allows.
                _ = async {
                    if !retry_hint && hints.changed().await.is_err() {
                        // The client owns the sender and outlives this loop,
                        // so this cannot happen; parked for the same reason
                        // as the refresh arm above if it ever did.
                        std::future::pending::<()>().await;
                    }
                    if let Some(previous) = last_hint_refresh {
                        tokio::time::sleep_until(previous + SESSIONS_CHANGED_MIN_GAP).await;
                    }
                } => {}
            }
        }
        // Whatever ended this connection, the nudge that may also have
        // arrived has now been ANSWERED, so it must not survive to
        // interrupt the reconnection. Returning from here is precisely what
        // a nudge asks for — [`Self::run`] reloads the row and dials with a
        // fresh active window on the very next pass — and the two are
        // racing on every retarget: the manager withdraws the client (which
        // retires it, signalling `closed`) and then nudges, so both arms of
        // the select above are ready at once and either may win. When
        // `closed` won, a nudge left behind here would cut the new
        // destination's dial short the instant it was made, and the actor
        // would dial the same address a second time to no purpose — an ssh
        // child spawned and killed for nothing on the real transport, and
        // a connection the peer must tear down again.
        let _ = taken_nudge(nudge);
        info!(
            connected_for_secs = connected_at.elapsed().as_secs(),
            destination = %self.destination(),
            reason = ended,
            "dropped the connection to the host supervisor; re-entering active retries"
        );
        // The policy that settled this connection's waiting spells goes with
        // it, so nothing would ever end them: withdraw the waiting alerts
        // still in the grace period. The next connection baselines afresh
        // (R-XZV0T). Blocked alerts stay: their marks outlive
        // the connection, and the next accepted listing clears a mark whose
        // session is over, which withdraws its alert.
        self.ntfy.cancel_host_waiting(self.id);
        // Dropping the last handle is what actually tears the transport
        // down (see `SupervisorClient`'s task-weakness discipline), so the
        // client must leave the published status before the next attempt
        // opens a second connection to the same host.
        self.publish(
            HostState::Connecting {
                attempt: 0,
                stage: ConnectionStage::WaitingToConnect,
                last_error: None,
            },
            None,
        );
    }

    /// Clear the blocked mark of every session on this host that the listing
    /// just read says is over: it ended, or the host no longer lists it
    /// (R-KAMR0). An agent that exited, or a session deleted outside
    /// this helm, is not blocked on anything any more.
    ///
    /// Only an accepted listing's fresh readings count (`observations`), the
    /// evidence the waiting alerts take too. Absence counts only when the
    /// listing was complete: a session past the supervisor's cap is missing
    /// from a `truncated` listing without having gone anywhere.
    ///
    /// Asks the store's in-memory gate first, so the usual host, with no
    /// blocked session, costs a scan of that small set and no database call.
    /// Each clear leaves through `attention::clear`, the one exit for marks.
    async fn clear_finished_blocks(
        &self,
        observations: &[crate::ntfy::Observation],
        truncated: bool,
    ) {
        let blocked = match self.store.may_be_blocked_on(self.id).await {
            Ok(blocked) => blocked,
            Err(error) => {
                warn!(error = %error, "could not tell which sessions are blocked; the next refresh tries again");
                return;
            }
        };
        if blocked.is_empty() {
            return;
        }
        let listed: std::collections::HashMap<&str, &crate::ntfy::Observation> = observations
            .iter()
            .map(|observation| (observation.id.as_str(), observation))
            .collect();
        for session_id in blocked {
            let finished = match listed.get(session_id.as_str()) {
                Some(observation) => observation.has_ended(),
                None => !truncated,
            };
            if !finished {
                continue;
            }
            let key = crate::store::SessionKey::new(self.id, &session_id);
            if let Err(error) =
                crate::attention::clear(&self.store, &self.events, &self.ntfy, &key).await
            {
                warn!(
                    session_id = peer_text(&session_id).as_str(),
                    error = %error,
                    "could not clear a finished session's blocked mark; the next refresh tries again"
                );
            }
        }
    }

    /// Drain this host's session list and replace its cache slice, exactly
    /// once.
    ///
    /// **A failed refresh keeps the previous cache.** Nothing is cleared,
    /// and the store is not even asked to write. The cache's whole job is
    /// to answer "what did this host have, last we knew" while the host is
    /// unavailable, so wiping it on a failed refresh would destroy the
    /// answer at precisely the moment it becomes the only one available —
    /// and would make a transient failure (the `Internal` error a single
    /// over-large record produces, a connection dying mid-refresh)
    /// indistinguishable from "this host genuinely has no sessions". The
    /// failure is recorded in [`RefreshHealth::Failed`] instead, where it
    /// is visible without being destructive.
    ///
    /// A host with no identity writes NO cache at all: see
    /// [`HostState::Connected`]'s `identity` field.
    ///
    /// An identity that has moved on since the connection came up — the
    /// user adopted a new one while this walk was in flight — comes back
    /// from the store as a refused write, which is exactly the delayed
    /// stale refresh the binding exists to catch. That one ENDS the
    /// connection rather than merely recording a failure: this actor is
    /// talking to an install the registry no longer associates with this
    /// row, so every later refresh would be refused identically and the
    /// host would sit there looking connected while caching nothing. Going
    /// back through the connect path is what re-asks the identity question
    /// against the row as it now stands.
    ///
    /// The walk is bounded by [`Cadence::refresh_timeout`], and expiry ends
    /// the connection too — see that field for why a peer that answers
    /// nothing must not be allowed to park this loop. The previous cache
    /// survives both, like any other failed refresh.
    async fn refresh_once(&self, client: &SupervisorClient, identity: Option<&str>) -> RefreshStep {
        // Sampled BEFORE the drain, compared under the cache lock after it.
        // The drain is a network walk of unbounded duration, so a create
        // landing during it is committed by its seed and would then be
        // erased by this replacement — which was built from a snapshot
        // taken before that session existed. The epoch is how a stale
        // snapshot recognizes that it lost.
        let epoch_before = self.seed_epoch.load(std::sync::atomic::Ordering::Acquire);
        let drained = tokio::time::timeout(
            self.cadence.refresh_timeout,
            drain_sessions(client, self.id),
        );
        let SessionListing {
            sessions: mut entries,
            truncated,
            sealed,
        } = match drained.await {
            Err(_) => {
                warn!(
                    timeout_secs = self.cadence.refresh_timeout.as_secs(),
                    destination = %self.destination(),
                    "the host stopped answering its session list; dropping the connection and \
                     keeping the previous cache"
                );
                // Cancelling the walk drops the request future, and the
                // connection is dropped right behind it, so no pending
                // request outlives this: the client's whole state goes when
                // the actor stops holding it.
                return RefreshStep {
                    alert_observations: None,
                    // This side's own words, so nothing to sanitize — but
                    // the same shape as every other retained failure.
                    health: RefreshHealth::Failed {
                        error: format!(
                            "the host did not answer its session list within {:?}",
                            self.cadence.refresh_timeout
                        ),
                    },
                    end_connection: Some("the host stopped answering its session list"),
                    live: LiveSessions::Retain,
                    truncated: None,
                    cache_changed: false,
                    discarded: false,
                };
            }
            Ok(Ok(drained)) => drained,
            Ok(Err(error)) => {
                let internal = error
                    .downcast_ref::<SupervisorError>()
                    .is_some_and(|e| e.kind() == ErrorKind::Internal);
                // The message is the PEER's, in full: a supervisor's
                // `Error.message` is whatever it chose to send, and this
                // one is both logged and retained in the connected state
                // until the next refresh replaces it. Bounded and escaped
                // once, here, so neither copy carries megabytes or control
                // bytes (see `peer_text`).
                let error = peer_text(&format!("{error:#}"));
                warn!(
                    error = error.as_str(),
                    supervisor_internal = internal,
                    destination = %self.destination(),
                    "refreshing the host's session list failed; keeping the previous cache"
                );
                return RefreshStep {
                    alert_observations: None,
                    health: RefreshHealth::Failed { error },
                    end_connection: None,
                    live: LiveSessions::Retain,
                    truncated: None,
                    cache_changed: false,
                    discarded: false,
                };
            }
        };
        // Take this fact from the raw reply. Both cache paths below can
        // replace Unknown with an older, apparently idle status.
        if let Some(manager) = self.manager.upgrade() {
            manager.activity.observe_listing(
                self.id,
                sealed
                    || truncated
                    || crate::environment::auto_suspend::sessions_block_idle(
                        entries.iter().map(crate::store::CachedRow::info),
                    ),
            );
        }
        // A sealed supervisor's environment is to be destroyed. The seal is
        // acted on only by the helm's finisher, and only for a host whose
        // removal deletes a disposable machine (`hosts::
        // finish_sealed_environment` checks); a listing says nothing else.
        if sealed && let Some(manager) = self.manager.upgrade() {
            if manager.seal_is_actionable(self.id) {
                manager.note_sealed(self.id);
            } else {
                warn!(
                    host = self.id,
                    "a host that is not a disposable environment reports a seal; nothing is destroyed"
                );
                self.foreign_seal
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let Some(identity) = identity else {
            // Live-only: the walk succeeded, so the count is real, but
            // there is nothing to bind a cache write to. See this method's
            // own docs. The publication is still ordered against seeds — a
            // create on an identity-less host seeds the in-memory list, and
            // a pre-create drain replacing it wholesale would erase it just
            // as surely as it would a cached one.
            let sessions = entries.len();
            let _committing = self.cache_lock.lock().await;
            if self.seed_epoch.load(std::sync::atomic::Ordering::Acquire) != epoch_before {
                debug!(
                    sessions,
                    "a session was seeded while this walk was in flight; keeping the newer list"
                );
                return RefreshStep {
                    alert_observations: None,
                    health: RefreshHealth::Ok { sessions },
                    end_connection: None,
                    live: LiveSessions::Retain,
                    truncated: None,
                    cache_changed: false,
                    discarded: true,
                };
            }
            // The durable branch performs this inside its cache transaction.
            let observations = entries
                .iter()
                .map(|entry| crate::ntfy::Observation::from(entry.info()))
                .collect();
            // An identity-less host has only the actor's published list,
            // which the lock above protects from concurrent seed writes.
            if let Some(previous) = self.status.borrow().live_sessions.as_ref() {
                retain_unknown_list_status(previous, &mut entries);
            }
            return RefreshStep {
                alert_observations: Some(observations),
                health: RefreshHealth::Ok { sessions },
                end_connection: None,
                live: LiveSessions::Set(entries),
                truncated: Some(truncated),
                cache_changed: false,
                discarded: false,
            };
        };
        let sessions = entries.len();
        // Held across the write, and released when this scope ends. Every
        // writer of this host's cache takes it, so the refresh and a seed
        // are orderable rather than interleaved.
        let _committing = self.cache_lock.lock().await;
        if self.seed_epoch.load(std::sync::atomic::Ordering::Acquire) != epoch_before {
            // A create seeded this host's cache while the walk was in
            // flight, so this replacement is built from a snapshot that
            // predates a session the caller has already been told about.
            // Skipping is the honest resolution: the NEXT refresh, which
            // starts after the seed, is authoritative within one interval.
            // The walk itself succeeded, and `Ok` here says only that: it
            // paces retries, and `serve` does not publish it (R-7TRZ7).
            debug!(
                sessions,
                "a session was seeded while this walk was in flight; keeping the newer cache"
            );
            return RefreshStep {
                alert_observations: None,
                health: RefreshHealth::Ok { sessions },
                end_connection: None,
                live: LiveSessions::Clear,
                truncated: None,
                cache_changed: false,
                discarded: true,
            };
        }
        let observations: Vec<_> = entries
            .iter()
            .map(|entry| crate::ntfy::Observation::from(entry.info()))
            .collect();
        match self
            .store
            .replace_host_sessions(self.id, identity, entries, truncated)
            .await
        {
            Ok(changed) => {
                debug!(sessions, changed, "replaced the host's cached session list");
                RefreshStep {
                    alert_observations: Some(observations),
                    health: RefreshHealth::Ok { sessions },
                    end_connection: None,
                    live: LiveSessions::Clear,
                    truncated: Some(truncated),
                    cache_changed: changed,
                    discarded: false,
                }
            }
            Err(error) => {
                let superseded = error
                    .downcast_ref::<HostStoreError>()
                    .is_some_and(|e| matches!(e, HostStoreError::IdentityMismatch { .. }));
                // A row deleted under a live connection (a path that removes
                // the row without stopping this actor) is refused on every
                // later refresh for the same reason, so it too ends the
                // connection: back in the run loop, the row reload finds it
                // gone and retires this actor, instead of it staying
                // connected, draining, and answering upcalls for a host the
                // registry no longer has. An identity-less host never writes
                // here, so this covers identified hosts only.
                let removed = error
                    .downcast_ref::<HostStoreError>()
                    .is_some_and(|e| matches!(e, HostStoreError::HostNotFound(_)));
                // This one is the STORE's own text rather than a peer's,
                // but it is normalized identically: one shape of retained
                // failure string is easier to reason about than two, and a
                // store error can quote an identity the peer supplied.
                let error = peer_text(&format!("{error:#}"));
                warn!(
                    error = error.as_str(),
                    identity_superseded = superseded,
                    destination = %self.destination(),
                    "caching the host's session list failed; keeping the previous cache"
                );
                RefreshStep {
                    alert_observations: None,
                    health: RefreshHealth::Failed { error },
                    end_connection: if superseded {
                        Some("this connection's identity is no longer the row's")
                    } else if removed {
                        Some("this host's registry row is gone")
                    } else {
                        None
                    },
                    live: LiveSessions::Clear,
                    truncated: None,
                    cache_changed: false,
                    discarded: false,
                }
            }
        }
    }

    /// This actor's registry row as it stands right now.
    ///
    /// Three answers, not two, and the third is the point: "the row is
    /// gone" stops the actor, so a transient database read failure must
    /// never be able to produce it. [`RowStatus::Unknown`] keeps the
    /// caller on the row it already had — at worst one edit stale, and
    /// self-correcting on the next pass — rather than retiring a host
    /// because SQLite hiccupped.
    async fn reload_row(&self) -> RowStatus {
        match self.store.list_hosts().await {
            Ok(rows) => match rows.into_iter().find(|row| row.id == self.id) {
                Some(row) => RowStatus::Present(Box::new(row)),
                None => RowStatus::Removed,
            },
            Err(error) => {
                warn!(error = %error, "could not re-read the registry row; keeping the last one");
                RowStatus::Unknown
            }
        }
    }

    /// A retry can finish without changing the phase. Keep the published
    /// state and refusal ticket intact, even if they changed during the
    /// dial. As with a full publication, withdrawal wins under the lock.
    fn publish_failure(&self, incarnation: u64, diagnostic: Option<ConnectionFailure>) {
        if self.status.send_if_modified(|status| {
            if status.hold.is_some()
                || status.incarnation != incarnation
                || status.connection_failure == diagnostic
            {
                return false;
            }
            status.connection_failure = diagnostic;
            true
        }) {
            self.events.bump();
        }
    }

    /// Publish an attempt's progress or failure only while the dial still
    /// owns this row. A retarget withdraws the state and evidence together.
    fn set_state(&self, state: HostState, incarnation: u64, diagnostic: Option<ConnectionFailure>) {
        self.publish_refresh(
            state,
            None,
            LiveSessions::Clear,
            None,
            PublishGuard::WhileIncarnation(incarnation),
            None,
            diagnostic,
        );
    }

    /// Publish this actor's state and its live client together, logging
    /// the transition when the PHASE changed.
    ///
    /// The phase check is what keeps the trail readable: a connected
    /// host republishes its status on every refresh tick, and logging each
    /// of those as a transition would bury the handful of lines that
    /// describe what actually happened to the host. Per-event detail
    /// (which attempt, which identity, why a refresh failed) is logged at
    /// the point of decision instead, where the evidence is in hand.
    fn publish(&self, state: HostState, client: Option<Arc<SupervisorClient>>) {
        self.publish_with_live(state, client, LiveSessions::Clear);
    }

    /// [`Self::publish`] with an explicit disposition for the in-memory
    /// list an identity-less host serves from (see [`LiveSessions`]).
    ///
    /// Separate from `publish` only so the ordinary call sites cannot get it
    /// wrong: every transition OUT of a live connection must drop that list,
    /// and defaulting to [`LiveSessions::Clear`] is what makes forgetting to
    /// think about it produce the safe answer rather than a host serving
    /// sessions it can no longer see.
    fn publish_with_live(
        &self,
        state: HostState,
        client: Option<Arc<SupervisorClient>>,
        live: LiveSessions,
    ) {
        self.publish_refresh(state, client, live, None, PublishGuard::Always, None, None);
    }

    /// Publish one coherent refresh and its truncation evidence. A failed
    /// refresh leaves the previous cap flag intact because it produced no new list.
    ///
    /// Returns the connection token the publish left in place, or `None`
    /// when it was dropped. A hold, or a guard a withdrawal has overtaken,
    /// drops it whole, and a caller that would otherwise go on to wait on
    /// what it just published must not. The token is the one a withdrawal
    /// during that wait would move: this publish may itself have moved it
    /// (a changed client, a new skew), so the token read before it is not.
    ///
    /// ## The changed-only rule lives here
    ///
    /// This is where a state publication meets [`FleetEvents`]
    /// (see [`Self::publish_failure`] for a change to the diagnostic alone),
    /// and the comparison is by VALUE rather than by "we published
    /// something": a connected host republishes an identical
    /// `Connected { last_refresh: Ok { .. } }` every refresh tick, so a
    /// bump per publication would make the UI channel re-run every pushed
    /// read on every refresh of every host — strictly worse than the polling
    /// the feed replaces. What counts as a change is exactly what a client
    /// can see through the hosts read and the merged list: the state itself
    /// (including a refresh's health and its session count), the
    /// last completed failure (even when only its private text changed),
    /// the outcome of a user's Retry even with identical evidence, and the
    /// in-memory list an identity-less host serves from. A new skew incarnation also
    /// wakes automatic updates when the refusal itself looks identical. The CACHED
    /// sessions of every other host are published separately, by the write
    /// that committed them (see [`RefreshStep::cache_changed`]), because
    /// nothing about the state says whether a replacement changed a row.
    ///
    /// ## The bump TRAILS the change, and readers must treat it that way
    ///
    /// The new status is visible the moment `send_modify` returns; the
    /// revision moves after. So there is always an interval in which a reader
    /// can see the new list beside the old revision, and a revision is
    /// therefore a wake-up ("re-read"), never a token that qualifies what was
    /// read. `crate::aggregate` records what happens when it is used as one:
    /// a cached matching count keyed by the revision paired a stale live count
    /// with fresh rows in the same reply. Closing the interval here would not
    /// help — a reader that sampled the revision before this call would still
    /// see the newer list — which is why the fix belongs on the reading side.
    // Every argument is one field of the single `send_modify` this function
    // exists to make atomic; bundling them into a struct would only rename
    // them at each of the few call sites.
    #[allow(clippy::too_many_arguments)]
    fn publish_refresh(
        &self,
        state: HostState,
        client: Option<Arc<SupervisorClient>>,
        live: LiveSessions,
        truncated: Option<bool>,
        guard: PublishGuard<'_>,
        refusal: Option<RefusalPublication>,
        diagnostic: Option<ConnectionFailure>,
    ) -> Option<u64> {
        let previous = self.status.borrow().state.phase();
        let next = state.phase();
        // `send_replace`, never `send`: a `watch` send is a NO-OP when the
        // channel has no receivers, and this channel legitimately has none
        // most of the time — the manager holds the sender and only
        // subscribes while something is actively waiting. With `send` the
        // published status would silently stop advancing whenever nobody
        // happened to be watching, which is worse than it sounds: the
        // retained value keeps a strong `Arc<SupervisorClient>` alive, so a
        // connection the actor believed it had dropped would stay open and
        // its peer would never see the close. The old status is returned
        // and dropped here, which is what actually releases it.
        // `send_modify` rather than building a whole `ActorStatus`: the
        // generation is the actor's running count of its own connections
        // and must survive a publish that is not about it, so it is read
        // and advanced in place rather than reconstructed from nothing.
        let mut observable_change = false;
        // The connection this publish displaces, if it displaces one —
        // retired below, outside the `send_modify`, since teardown must not
        // run under the watch's lock.
        let mut withdrawn: Option<Arc<SupervisorClient>> = None;
        let mut applied = None;
        self.status.send_modify(|status| {
            // Under a hold the manager owns what is published (see
            // `ActorStatus::hold`); the actor's own word waits.
            if status.hold.is_some() {
                return;
            }
            // A guarded publish that a withdrawal has overtaken is dropped
            // whole. See `PublishGuard`.
            let overtaken = match guard {
                PublishGuard::Always => false,
                PublishGuard::WhileCurrent => {
                    !same_connection(status.client.as_ref(), client.as_ref())
                }
                PublishGuard::WhileIncarnation(expected) => status.incarnation != expected,
                PublishGuard::AfterInterrupt(expected, nudges) => {
                    status.incarnation != expected || nudges.has_changed().unwrap_or(true)
                }
            };
            if overtaken {
                return;
            }
            // Only an accepted publication can change what imports know.
            // A skewed hello neither establishes a conflict nor clears one
            // from a compatible hello (R-NEN0F).
            let duplicate_record = refusal.as_ref().and_then(|r| r.recorded_identity.as_ref());
            match (&state, duplicate_record) {
                (HostState::IdentityMismatch { recorded, .. }, _)
                | (HostState::Duplicate { .. }, Some(recorded)) => {
                    status.unresolved_identity_conflict = Some(recorded.clone());
                }
                (HostState::Connected { .. }, _) => status.unresolved_identity_conflict = None,
                _ => {}
            }
            // Captured BEFORE the match below, which `take`s on the retain
            // path: comparing against the field afterwards would see the
            // hole `take` left and call every retaining publish a change —
            // so a failing refresh on an identity-less host would wake every
            // client on its own cadence, forever. An `Arc` clone, so this
            // costs a refcount rather than a list copy.
            let published_live = status.live_sessions.clone();
            let live_sessions = match live {
                LiveSessions::Retain => status.live_sessions.take(),
                LiveSessions::Set(entries) => Some(Arc::new(
                    entries
                        .into_iter()
                        .map(crate::store::CachedRow::into_info)
                        .collect(),
                )),
                LiveSessions::Clear => None,
            };
            // A fresh token whenever the CLIENT changes — including when it
            // goes away. Bumping only on connect (the shape this replaces)
            // left a disconnect invisible to claim validation, so a
            // mutation reply arriving after the connection dropped could
            // still present a token that matched and republish sessions on
            // a host that was no longer connected. Refresh publishes on one
            // live connection carry the same client and therefore the same
            // token, which is what keeps a claim valid for as long as the
            // connection it was made on lasts, and not one moment longer.
            let client_changed = !same_connection(status.client.as_ref(), client.as_ref());
            // A protocol refusal has no live client for the pointer comparison above to see.
            // A new connection opportunity still matters to an automatic updater that has given up.
            let new_skew = matches!(state, HostState::VersionSkew { .. })
                && (!matches!(status.state, HostState::VersionSkew { .. })
                    || refusal
                        .as_ref()
                        .is_some_and(|refusal| refusal.after_interrupt));
            if client_changed || new_skew {
                status.incarnation = self
                    .incarnations
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            if client_changed {
                withdrawn = status.client.take();
            }
            // Compare by value: equal rows in a fresh allocation do not change
            // the list. A successful drain's cap flag is observable too; a
            // failed drain retains its previous word.
            let published_truncated = status.list_truncated;
            if let Some(truncated) = truncated {
                status.list_truncated = truncated;
                // After the incarnation settled above, so this names the
                // connection that delivered the list.
                status.complete_list_of = (!truncated).then_some(status.incarnation);
            }
            // A question or a fresh retry ladder can erase last_error. Keep
            // the completed attempt separate from that progress. A settled
            // refusal or a successful connection replaces both together.
            let replace = diagnostic.is_some() || !matches!(state, HostState::Connecting { .. });
            // Automatic probes can update the diagnosis while the last
            // user result stays put. Leaving Unreachable ends both the
            // outstanding attempt and any report of a previous one.
            let previous_probe = status.retry_probe;
            if !matches!(state, HostState::Unreachable { .. }) {
                status.retry_probe = None;
            } else if matches!(guard, PublishGuard::AfterInterrupt(..))
                && previous_probe == Some(RetryProbe::Running)
            {
                status.retry_probe = Some(RetryProbe::Failed);
            }
            observable_change = new_skew
                || status.retry_probe != previous_probe
                || (replace && status.connection_failure != diagnostic)
                || status.state != state
                || published_live.as_deref() != live_sessions.as_deref()
                || published_truncated != status.list_truncated;
            if replace {
                status.connection_failure = diagnostic;
            }
            status.state = state;
            status.setting_up_tunnels = Default::default();
            status.client = client;
            status.live_sessions = live_sessions;
            // Not part of `observable_change`: nothing outside the manager
            // shows it. See `ActorStatus::refusal_attempt`.
            status.refusal_attempt = refusal.map_or(0, |refusal| refusal.attempt);
            applied = Some(status.incarnation);
        });
        retire_withdrawn(withdrawn);
        // Logged only for a publish that happened, so a dropped one cannot
        // claim a transition for a destination the host no longer has.
        if applied.is_some() && previous != next {
            info!(
                from = previous,
                to = next,
                destination = %self.destination(),
                "host connection phase changed"
            );
        }
        if observable_change {
            self.events.bump();
        }
        applied
    }

    /// Sleep for `wait`, or return the [`Nudge`] that cut it short.
    ///
    /// A `watch` rather than a `Notify`, so a nudge that arrives in the gap
    /// between two waits is STORED rather than lost — a user decision must
    /// not be dropped because it landed a microsecond before the actor got
    /// around to waiting — and so the request's own terms (see
    /// [`Nudge::fresh_window`]) survive with it, which a bare notification
    /// could not carry.
    async fn wait_or_nudge(&self, nudge: &mut NudgeReceiver, wait: Duration) -> Option<Nudge> {
        tokio::select! {
            _ = tokio::time::sleep(wait) => None,
            nudge = next_nudge(nudge) => Some(nudge),
        }
    }

    /// Wait out a background interval and report whether the next pass runs
    /// in the ACTIVE regime.
    ///
    /// The one place the two regimes are chosen between after a settled
    /// non-connected outcome, so the rule reads in one line: an interval
    /// that simply elapsed means keep re-probing, and one cut short by a
    /// nudge means the ladder only if that nudge asked for it (a registry
    /// edit does; a plain retry does not — see [`Nudge::fresh_window`]).
    async fn hold(&self, nudge: &mut NudgeReceiver, wait: Duration) -> bool {
        self.wait_or_nudge(nudge, wait)
            .await
            .is_some_and(|nudge| nudge.fresh_window)
    }

    /// This actor's current destination, for the log line being written.
    fn destination(&self) -> String {
        self.destination
            .lock()
            .expect("destination mutex poisoned")
            .clone()
    }
}

/// A clean pre-hello close or a failed write can expose the remote command's
/// natural status. An incomplete/malformed frame cannot: it already provides
/// protocol evidence that a status must not replace with a missing-supervisor hint.
fn handshake_termination(error: &anyhow::Error) -> bool {
    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<std::io::Error>())
        .any(|error| {
            farhelm_proto::io::ClosedBeforeHello::is_cause_of(error)
                || error.kind() == std::io::ErrorKind::BrokenPipe
        })
}

/// Whether a supervisor dial that ended before hello looks like an older
/// Farhelm refusing the input deadline, `--stdin-idle-limit-secs` (R-6E396).
///
/// Status 2 is what the argument parser of every release exits with for an
/// option it doesn't know, and releases before 0.36.0 don't know this one. A
/// current helper parses the same command and has no other use for status 2
/// on this path, but a login shell or a wrapper on the host might. Reading it
/// as "refused" (R-R73TB) is safe because the consequence is one more dial,
/// whose own answer replaces the guess. An environment's helper is
/// installed by this Farhelm and always takes the option, and a helper that
/// reached its supervisor has parsed its arguments.
fn refused_input_deadline(row: &HostRow, snapshot: &SshSnapshot) -> bool {
    row.kind.environment_provider().is_none()
        && !snapshot.connected_marker_seen
        // A shell that printed and exited before the command could have
        // returned 2 itself. No older helper refused the option (R-18MN3).
        && matches!(snapshot.stdout_failure, None | Some(StartupBannerError::Unexpected))
        && matches!(&snapshot.exit, Some(SshExit::Status(status)) if status.code() == Some(2))
}

/// A transport-lost RPC already proves closure even before `closed()` wakes.
/// Wrong/invalid replies and remote refusals prove an answer instead; they must
/// not acquire a settlement delay merely because their text mentions a close.
fn request_lost_connection(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<SupervisorTransportError>(),
        Some(SupervisorTransportError::NotSent | SupervisorTransportError::SentUnanswered)
    )
}

/// Clip a raw diagnostic component without escaping it. The complete failure
/// crosses `display_line` once, after composition. Truncation stays visible and
/// UTF-8 boundaries remain valid even for lossy-decoded stderr.
pub(crate) fn diagnostic_excerpt(text: &str, cap: usize) -> String {
    let end = (0..=text.len().min(cap))
        .rev()
        .find(|end| text.is_char_boundary(*end))
        .unwrap_or(0);
    if end < text.len() {
        format!("{} (truncated)", &text[..end])
    } else {
        text.to_string()
    }
}

/// Only direct SSH entries Update cannot handle get a manual start command.
/// Give an exact pasteable remedy only when the command the user will copy is
/// the command that was built: anything else could start a different install.
/// Clipping can cut a path inside shell quotes. Spelling out a control
/// character inside those quotes names a different path too. In either
/// case describe the command without giving the paths.
fn remote_supervisor_remedy(row: &HostRow) -> String {
    const DESCRIPTIVE: &str = "start it there with `farhelm supervisor run`, using this host entry's configured Farhelm program and state directory (command shown without those arguments)";
    let program = row.remote_farhelm.as_deref().unwrap_or("farhelm");
    let state_dir = row.remote_state_dir.as_deref();
    if program.len() > 128 || state_dir.is_some_and(|path| path.len() > 128) {
        return DESCRIPTIVE.to_string();
    }
    let mut command = format!("{} supervisor run", crate::ssh::shell_quote(program));
    if let Some(state_dir) = state_dir {
        command.push_str(&format!(
            " --state-dir {}",
            crate::ssh::shell_quote(state_dir)
        ));
    }
    // Leave room for the diagnosis ahead of the command in the same line.
    if command.len() > 192 || display_line(&command) != command {
        return DESCRIPTIVE.to_string();
    }
    format!("start it there with `{command}`")
}

/// Choose the unreachable cause and text together from the highest observed
/// boundary. Keep stderr ahead of long peer paths unless the cause needs
/// it kept in Hosts and Copy alone. Each displayed line gets 128 raw bytes;
/// the original error gets 320, with its root first so EPIPE cannot be hidden
/// behind an outer context. Retention's 512-byte parser cap is independent.
///
/// Numeric process exits classify only an otherwise unsettled hello.
/// SSH exit 255 takes precedence before hello. A generic SSH failure can
/// still carry the startup diagnosis after the process evidence (R-18MN3).
/// Signals, wait failure and absent status never manufacture an ordinary
/// exit code. A protocol error keeps the literal status as context.
/// The captured route keeps a local exec's 255 from claiming an SSH failure,
/// and a nested channel refusal names the place host whose sshd refused it.
fn ssh_failure_detail(
    row: &HostRow,
    stage: ConnectionStage,
    prior_marker_seen: bool,
    snapshot: &SshSnapshot,
    classify_exit: bool,
    error: Option<&anyhow::Error>,
) -> (UnreachableCause, String) {
    let stage = if snapshot.connected_marker_seen && stage == ConnectionStage::ConnectingToHost {
        ConnectionStage::WaitingForHello
    } else {
        stage
    };
    let code = match &snapshot.exit {
        Some(SshExit::Status(status)) => status.code(),
        _ => None,
    };
    let startup = snapshot.stdout_failure.filter(|_| {
        snapshot.process_route.runs_ssh()
            && matches!(
                stage,
                ConnectionStage::ConnectingToHost | ConnectionStage::WaitingForHello
            )
    });
    let can_classify = (classify_exit && stage == ConnectionStage::ConnectingToHost)
        || (startup.is_some() && code == Some(255));
    // Unexpected text follows a successful start marker. Only earlier output
    // qualifies the login diagnosis. If the peer answered, don't imply SSH
    // never reached it. Keep the private excerpt out of the refusal (R-H3RQE).
    let early_output = startup.filter(|failure| *failure != StartupBannerError::Unexpected);
    let login = if early_output.is_some() {
        "SSH failed while connecting or logging in to"
    } else {
        "SSH could not connect or log in to"
    };
    let mut advice = None;
    let mut unreachable = UnreachableCause::TransportFailure;
    // A broken hello write may be the first failure, with a diagnosis of
    // its own. Once the frame reader has rejected text, only SSH failure
    // can supersede it. Before the start marker even a 75 can be the
    // shell's own exit, unrelated to Farhelm (R-V5KSH).
    let mut detail = match (startup, code) {
        (_, Some(255)) | (None, _) => None,
        (Some(StartupBannerError::Unexpected), Some(code)) if can_classify && code != 0 => None,
        (Some(failure), _) => Some(failure.to_string()),
    }
    .unwrap_or_else(|| match (&snapshot.process_route, can_classify, code) {
        (ProcessRoute::LocalPodman, true, Some(code)) => {
            format!("container execution failed (exit status {code})")
        }
        (ProcessRoute::LocalPodman, _, _) => stage_failure_context(stage).to_string(),
        (ProcessRoute::NestedSsh { place }, true, Some(255))
            if snapshot.session_refusal.is_some()
                || snapshot
                    .stderr_tail
                    .iter()
                    .any(|line| crate::transport::ssh_session_refused(&line.bytes)) =>
        {
            crate::transport::ssh_session_limit_detail(place)
        }
        (ProcessRoute::NestedSsh { place }, true, Some(255)) => {
            advice = early_output;
            format!("{login} container host {}", place.shown())
        }
        (ProcessRoute::NestedSsh { place }, true, Some(code)) => format!(
            "container execution through container host {} failed (exit status {code})",
            place.shown()
        ),
        (ProcessRoute::DirectSsh, true, Some(255)) => {
            advice = early_output;
            format!("{login} the host")
        }
        (ProcessRoute::DirectSsh, true, Some(code @ (75 | 126 | 127))) => {
            // The helper reserves 75 for a missing supervisor. The remote
            // shell uses 126 and 127 when it cannot run or find the program.
            // Update can repair all three, but only for entries it accepts
            // (plan_for_row). The match above already excluded shell startup
            // failures. Text after the marker doesn't displace a natural
            // exit that explains a broken hello write (R-18MN3).
            let program = row.remote_farhelm.as_deref();
            let updatable = row.kind.panel_updates()
                && program.is_none_or(|path| std::path::Path::new(path).is_absolute());
            if updatable {
                unreachable = UnreachableCause::RemoteSupervisorStopped;
            }
            if code == 75 {
                let mut detail =
                    "Farhelm is on the host, but no supervisor is running there".to_owned();
                if !updatable {
                    detail.push_str("; ");
                    detail.push_str(&remote_supervisor_remedy(row));
                }
                detail
            } else {
                let action = if code == 126 { "executed" } else { "found" };
                format!(
                    "reached the host, but Farhelm could not be {action} at {}",
                    diagnostic_excerpt(program.unwrap_or("farhelm"), 128),
                )
            }
        }
        (ProcessRoute::DirectSsh, true, Some(code)) => {
            format!("reached the host, but the remote Farhelm command failed (exit status {code})",)
        }
        (ProcessRoute::DirectSsh | ProcessRoute::NestedSsh { .. }, _, _)
            if !classify_exit && stage == ConnectionStage::ConnectingToHost =>
        {
            "the connection failed before a supervisor hello completed".to_string()
        }
        (ProcessRoute::DirectSsh | ProcessRoute::NestedSsh { .. }, _, _)
            if stage == ConnectionStage::ConnectingToHost && prior_marker_seen =>
        {
            "SSH had not reached Farhelm on the host: still connecting or logging in".to_string()
        }
        (ProcessRoute::DirectSsh | ProcessRoute::NestedSsh { .. }, _, _) => {
            stage_failure_context(stage).to_string()
        }
    });
    // Connecting also carries this text. Keep it to the diagnosis until
    // the state settles and the caller can give the Update remedy (R-NH767).
    // Hosts and Copy get the helper's own stderr separately.
    if unreachable == UnreachableCause::RemoteSupervisorStopped {
        return (unreachable, detail);
    }
    let process = match &snapshot.process_route {
        ProcessRoute::DirectSsh | ProcessRoute::NestedSsh { .. } => "SSH",
        ProcessRoute::LocalPodman => "container exec",
    };

    // The reader also reports overflow as an I/O error. Don't let that
    // repeat the advice or bring it back after a specific channel refusal.
    // A broken hello write or extra context still belongs in the report.
    let cause = error
        .filter(|error| startup.is_none_or(|failure| format!("{error:#}") != failure.to_string()));
    append_process_detail(
        &mut detail,
        snapshot,
        process,
        can_classify && startup.is_none(),
    );
    if let Some(advice) = advice {
        detail.push_str(". ");
        detail.push_str(&advice.to_string());
    }
    if let Some(error) = cause {
        detail.push_str(if detail.ends_with('.') {
            " Cause: "
        } else {
            "; cause: "
        });
        // Alternate Display includes the root at the end. Walk the chain
        // backwards instead so even a clipped cause starts with it, once.
        let chain = error
            .chain()
            .rev()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        detail.push_str(&diagnostic_excerpt(&chain, 320));
    }
    (unreachable, detail)
}

/// Sign-in and supervisor dials share the line cap and report literal
/// status unless the dial already interpreted it at a known boundary.
fn append_process_detail(
    detail: &mut String,
    snapshot: &SshSnapshot,
    process: &str,
    can_classify: bool,
) {
    let code = match &snapshot.exit {
        Some(SshExit::Status(status)) => status.code(),
        _ => None,
    };
    // Keep peer output ahead of the command/error chain: a long configured
    // path or contextual error must not consume the whole-message cap first.
    let quote_line = |detail: &mut String, line: &crate::transport::SshStderrLine| {
        // The relay splits on LF. Drop the CR of a CRLF here so the
        // original bytes remain available to the relay and its log.
        let bytes = line.bytes.strip_suffix(b"\r").unwrap_or(&line.bytes);
        let decoded = String::from_utf8_lossy(bytes);
        detail.push('"');
        detail.push_str(&diagnostic_excerpt(&decoded, 128));
        if line.truncated && decoded.len() <= 128 {
            detail.push_str(" (truncated)");
        }
        detail.push('"');
    };
    if let Some(refusal) = &snapshot.session_refusal
        && !snapshot
            .stderr_tail
            .iter()
            .any(|line| line.bytes == refusal.bytes)
    {
        if !detail.ends_with('.') {
            detail.push('.');
        }
        detail.push_str(&format!(" Earlier {process} refusal "));
        quote_line(detail, refusal);
    }
    // Startup advice ends in a full stop. Begin a fresh sentence for
    // the first piece of evidence, then group stderr and status as usual.
    let mut separator = if detail.ends_with('.') { " " } else { "; " };
    if !snapshot.stderr_tail.is_empty() {
        detail.push_str(&format!("{separator}{process} stderr: "));
        separator = "; ";
        for (index, line) in snapshot.stderr_tail.iter().enumerate() {
            if index != 0 {
                detail.push_str(" / ");
            }
            quote_line(detail, line);
        }
    }
    match &snapshot.exit {
        Some(SshExit::Status(status)) if code.is_none() => {
            detail.push_str(&format!(
                "{separator}{process} terminated without an exit code ({status})"
            ));
        }
        Some(SshExit::WaitFailed) => detail.push_str(&format!(
            "{separator}{process} exit status could not be read"
        )),
        None => detail.push_str(&format!(
            "{separator}{process} exit status is not yet known"
        )),
        Some(SshExit::Status(_)) if !can_classify => {
            detail.push_str(&format!(
                "{separator}{process} exited with status {}",
                code.unwrap()
            ));
        }
        _ => {}
    }
    if snapshot.stderr_read_failed {
        detail.push_str(&format!("; {process} stderr could not be read completely"));
    }
}

/// Preserve setup/protocol errors while adding only the process evidence this
/// attempt owns. Keep the diagnosis and the remedy from the same snapshot.
fn attempt_failure(
    row: &HostRow,
    error: anyhow::Error,
    progress: &AttemptProgress,
    classify_exit: bool,
    snapshot: Option<SshSnapshot>,
) -> AttemptOutcome {
    match progress.ssh.as_ref() {
        Some(ssh) => {
            let (cause, detail) = ssh_failure_detail(
                row,
                progress.stage,
                progress.prior_marker_seen,
                &snapshot.unwrap_or_else(|| ssh.snapshot()),
                classify_exit,
                Some(&error),
            );
            failure_with_cause(cause, anyhow::anyhow!(detail))
        }
        None => failure(row, error.context(stage_failure_context(progress.stage))),
    }
}

/// Without command evidence, lead with the single-line diagnosis from
/// [`failure`]. Don't cap it again after escaping has expanded its text.
fn failure_summary(step: &str, started: bool, error: &str) -> ConnectionFailure {
    let mut view = CommandFailure::reason(step, started, "").into_view();
    view.detail = format!("{error}\n{}", view.detail);
    view
}

/// Build the [`AttemptOutcome::Failed`] for `error`, classifying the local
/// row's "nothing is listening" case (see [`UnreachableCause`]).
///
/// `{error:#}` rather than `{error}`: an `anyhow` chain's top layer is
/// usually the least specific ("spawning ssh"), and the alternate form is
/// what keeps the actual cause in the state the user is shown.
fn failure(row: &HostRow, error: anyhow::Error) -> AttemptOutcome {
    // `anyhow::Error::downcast_ref`, not a `chain()` walk: the marker is
    // attached with `.context(..)`, which wraps it in anyhow's own
    // `ContextError` — so the chain's entries are that wrapper, and only
    // anyhow's specialized downcast looks INSIDE it for the context value.
    // A `chain().any(|c| c.is::<..>())` compiles, always answers false,
    // and would silently reduce this to the generic transport case.
    let cause = if row.kind.reports_missing_local_supervisor()
        && error.downcast_ref::<LocalSupervisorNotRunning>().is_some()
    {
        UnreachableCause::LocalSupervisorNotRunning
    } else {
        UnreachableCause::TransportFailure
    };
    failure_with_cause(cause, error)
}

/// Normalize the public diagnosis once, whether a dial failed directly or
/// its deadline expired while we were waiting for the last process evidence.
fn failure_with_cause(cause: UnreachableCause, error: anyhow::Error) -> AttemptOutcome {
    AttemptOutcome::Failed {
        cause,
        diagnostic: error
            .downcast_ref::<CommandFailure>()
            .cloned()
            .map(CommandFailure::into_view),
        // The host row and session refusals need one bounded line, even
        // when the peer supplied several. Only the log adds field quotes.
        error: display_line(&format!("{error:#}")),
    }
}

/// The first incarnation token this helm process hands out: random,
/// nonzero, and at most 2^52.
///
/// A client holds an incarnation as a claim about which connection it
/// prepared against (the create precondition compares only the number), and
/// a client can outlive the helm process that issued it: a laptop woken with
/// the create dialog open, say. When every process counted from 1, a stale
/// claim could match the same number on a retargeted or adopted host's new
/// connection in the restarted helm, and the session would launch on the
/// replacement machine instead of being refused. A random start makes that
/// coincidence negligible. The bound keeps every number exact in JSON (below
/// 2^53) with 2^52 increments of headroom. If the operating system's
/// randomness cannot be read, this falls back to the clock, which still
/// differs between restarts.
fn initial_incarnation() -> u64 {
    let mut bytes = [0_u8; 8];
    let bits = match getrandom::fill(&mut bytes) {
        Ok(()) => u64::from_le_bytes(bytes),
        Err(error) => {
            warn!(
                %error,
                "operating-system randomness is unavailable; starting connection numbers from the clock"
            );
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |elapsed| elapsed.as_nanos() as u64)
        }
    };
    incarnation_start_from(bits)
}

/// Map any 64 random bits into `1..=2^52`, the range
/// [`initial_incarnation`] promises.
fn incarnation_start_from(bits: u64) -> u64 {
    (bits % (1 << 52)) + 1
}

/// The remediation text a version-skewed host carries.
///
/// R-7H7DZ demands errors be actionable, not merely diagnostic. When the
/// host is behind, the action is to update the farhelm binary on the host;
/// when the host is AHEAD (its protocol is the higher one), the helm is the
/// one to update, and recommending the host's update would be wrong twice
/// over: the panel's Update refuses it, since it would install this helm's
/// older build over a newer one (R-V0PFN: Update never downgrades a host).
///
/// A remote host is named because a user staring at a hosts list needs to
/// know WHICH machine to go to. It is named as the list names it, by its alias
/// if it has one (R-SD8RV): the sentence also stands on the card over a session
/// and in what an agent is told. The local row is worded as this machine, since
/// that is where its supervisor is updated, whatever its alias.
///
/// Another Farhelm known to manage the host is named too: updating changes
/// what that Farhelm can connect to, so the user should know before acting.
fn skew_remediation(row: &HostRow, peer_protocol: u32, our_protocol: u32) -> String {
    let host_is_newer = peer_protocol > our_protocol;
    let host = row.kind.is_remote().then(|| row.display_name());
    let remedy = match (host, host_is_newer) {
        (Some(host), false) => format!(
            "update the farhelm binary on {host} so it speaks the same protocol version as this helm"
        ),
        (Some(host), true) => format!(
            "{host} runs a newer farhelm than this helm; update this helm so the two speak the \
             same protocol version"
        ),
        (None, false) => "update the farhelm binary on this machine so the helm and its local \
                          supervisor speak the same protocol version"
            .to_string(),
        (None, true) => {
            "the local supervisor runs a newer farhelm than this helm; update the helm \
                         so the two speak the same protocol version"
                .to_string()
        }
    };
    match row.known_manager.as_ref().and_then(KnownManager::other) {
        Some(tag) => format!("{remedy}; another Farhelm ({tag}) manages this host"),
        None => remedy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_cache::MAX_SESSION_ID_BYTES;

    use crate::transport::classify_local_dial;
    use farhelm_proto::io::{FrameReader, FrameWriter, parse_control};
    use farhelm_proto::{ControlMsg, PROTOCOL_VERSION, RestartOffer, SessionStatus};
    use std::{future::Future, pin::Pin};
    use tokio::io::{AsyncRead, AsyncWrite};
    use tokio::sync::broadcast;

    /// Stable remote configuration for SSH evidence tests; all three dial
    /// coordinates are explicit so a remedy cannot accidentally use defaults.
    fn diagnostic_ssh_row() -> HostRow {
        HostRow {
            id: 2,
            entry_uuid: "00000000-0000-4000-8000-000000000002".into(),
            kind: HostKind::Ssh,
            destination: Some("diagnostic.example".into()),
            tailscale: false,
            alias: None,
            remote_farhelm: Some("/opt/farhelm fixture".into()),
            remote_state_dir: Some("/state/fixture's data".into()),
            host_identity: None,
            cache_truncated: false,
            sign_in_needed: false,
            known_manager: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            podman: None,
            environment_suspension: None,
            tensorlake: None,
        }
    }

    /// Construct an actual Unix exit status rather than an invented numeric
    /// enum, exercising the same code()/signal distinction as the child wait.
    fn diagnostic_status(code: i32) -> SshExit {
        use std::os::unix::process::ExitStatusExt as _;
        SshExit::Status(std::process::ExitStatus::from_raw(code << 8))
    }

    /// A local Podman exec's 255 belongs to that process, so the diagnostic
    /// must retain its status and stderr without inventing an SSH login failure.
    #[farhelm_testtrace::test]
    fn local_container_exit_does_not_claim_an_ssh_failure() {
        let row = diagnostic_ssh_row();
        let snapshot = SshSnapshot {
            process_route: ProcessRoute::LocalPodman,
            stdout_failure: Some(StartupBannerError::Ended),
            session_refusal: Some(crate::transport::SshStderrLine {
                bytes: b"Session open refused by peer".to_vec(),
                truncated: false,
            }),
            exit: Some(diagnostic_status(255)),
            stderr_tail: vec![crate::transport::SshStderrLine {
                bytes: b"fixture podman exec failure".to_vec(),
                truncated: false,
            }],
            ..Default::default()
        };
        let (_, text) = ssh_failure_detail(
            &row,
            ConnectionStage::ConnectingToHost,
            false,
            &snapshot,
            true,
            None,
        );
        assert!(
            text.contains("container execution failed (exit status 255)"),
            "{text}"
        );
        assert!(text.contains("container exec stderr"), "{text}");
        assert!(text.contains("fixture podman exec failure"), "{text}");
        assert!(!text.contains("SSH"), "{text}");
        assert!(!text.contains("startup"), "{text}");
    }

    /// A nested exec consumes a session on the place host's shared SSH
    /// connection. A refused channel must name that host and the session limit,
    /// keep the underlying diagnostic, and take precedence over startup noise.
    /// With no startup noise, a connected marker rules out that diagnosis.
    /// Every sentence about that host uses its alias and never its address
    /// (R-SD8RV), since the text also stands on session cards and reaches agents.
    #[farhelm_testtrace::test]
    fn nested_container_channel_refusal_names_the_place_host() {
        let row = diagnostic_ssh_row();
        let place = HostRow {
            destination: Some("place.example".into()),
            alias: Some("Place box".into()),
            ..diagnostic_ssh_row()
        };
        let route = crate::access::RemoteRoute::PodmanExec {
            via: crate::access::base_route(&place).unwrap(),
            podman: "/usr/bin/podman".into(),
            container: "a".repeat(64),
            user: crate::access::ContainerUser {
                name: "developer".into(),
                home: "/home/developer".into(),
                uid: 1000,
            },
        };
        let mut snapshot = SshSnapshot {
            process_route: ProcessRoute::for_route(&route),
            exit: Some(diagnostic_status(255)),
            stderr_tail: vec![crate::transport::SshStderrLine {
                bytes: b"mux_client_request_session: session request failed: Session open refused by peer".to_vec(),
                truncated: false,
            }],
            ..Default::default()
        };
        let render = |snapshot: &SshSnapshot| {
            let (_, text) = ssh_failure_detail(
                &row,
                ConnectionStage::ConnectingToHost,
                false,
                snapshot,
                true,
                None,
            );
            assert!(!text.contains("place.example"), "{text}");
            text
        };
        let text = render(&snapshot);
        assert!(
            text.contains("container host Place box refused an SSH session channel"),
            "{text}"
        );
        assert!(text.contains("SSH session limit"), "{text}");
        assert!(text.contains("Session open refused by peer"), "{text}");
        snapshot.session_refusal = Some(snapshot.stderr_tail[0].clone());
        snapshot.stderr_tail = vec![crate::transport::SshStderrLine {
            bytes: b"later fallback diagnostic".to_vec(),
            truncated: false,
        }];
        let text = render(&snapshot);
        assert!(text.contains("SSH session limit"), "{text}");
        assert!(text.contains("Session open refused by peer"), "{text}");
        assert!(text.contains("later fallback diagnostic"), "{text}");
        snapshot.exit = Some(diagnostic_status(125));
        let text = render(&snapshot);
        assert!(!text.contains("SSH session limit"), "{text}");
        assert!(
            text.contains("container host Place box failed (exit status 125)"),
            "{text}"
        );
        // The same exit without a refused channel is an ordinary failed login.
        let login = render(&SshSnapshot {
            process_route: snapshot.process_route.clone(),
            exit: Some(diagnostic_status(255)),
            ..Default::default()
        });
        assert!(
            login.contains("could not connect or log in to container host Place box"),
            "{login}"
        );
        snapshot.exit = None;
        assert!(!render(&snapshot).contains("SSH session limit"));
        snapshot.exit = Some(diagnostic_status(255));
        snapshot.connected_marker_seen = true;
        let text = render(&snapshot);
        assert!(!text.contains("SSH session limit"), "{text}");
        assert!(text.contains("SSH exited with status 255"), "{text}");
        // With startup noise, SSH's own failure wins even over the
        // connected line. A failed fallback still names the place.
        snapshot.stdout_failure = Some(StartupBannerError::Ended);
        let text = render(&snapshot);
        assert!(text.contains("SSH session limit"), "{text}");
        assert!(text.contains("SSH exited with status 255"), "{text}");
        assert!(!text.contains("startup"), "{text}");

        // A reader error that repeats the overflow diagnosis must not
        // smuggle shell advice back into a channel refusal as its cause.
        snapshot.connected_marker_seen = false;
        snapshot.stdout_failure = Some(StartupBannerError::Overflow);
        let (_, text) = ssh_failure_detail(
            &row,
            ConnectionStage::ConnectingToHost,
            false,
            &snapshot,
            true,
            Some(&anyhow::Error::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                StartupBannerError::Overflow,
            ))),
        );
        assert!(
            text.contains("SSH session limit") && !text.contains("startup"),
            "{text}"
        );

        // An arbitrary stderr line still matters, but cannot establish a
        // channel refusal. Keep it and the place ahead of the shell advice.
        snapshot.session_refusal = None;
        snapshot.stdout_failure = Some(StartupBannerError::Ended);
        let text = render(&snapshot);
        assert!(
            text.starts_with(
                "SSH failed while connecting or logging in to container host Place box"
            ),
            "{text}"
        );
        assert!(
            text.contains(&format!(
                "later fallback diagnostic\"; SSH exited with status 255. {}",
                StartupBannerError::Ended
            )),
            "{text}"
        );
    }

    /// SSH owns only 255; all other ordinary statuses came from the remote
    /// command, including zero before hello. Even where Update handles all
    /// three cases, distinguish a missing program from a stopped supervisor.
    #[farhelm_testtrace::test]
    fn ssh_natural_exit_categories_preserve_the_remote_evidence() {
        let row = diagnostic_ssh_row();
        for (code, expected) in [
            (255, "could not connect or log in"),
            (126, "could not be executed"),
            (127, "could not be found"),
            (75, "no supervisor is running"),
            (0, "remote Farhelm command failed (exit status 0)"),
            (23, "remote Farhelm command failed (exit status 23)"),
        ] {
            let snapshot = SshSnapshot {
                exit: Some(diagnostic_status(code)),
                ..Default::default()
            };
            let (_, text) = ssh_failure_detail(
                &row,
                ConnectionStage::ConnectingToHost,
                false,
                &snapshot,
                true,
                None,
            );
            assert!(text.contains(expected), "status {code}: {text}");
            assert!(!text.contains("either no supervisor"), "{text}");
            assert!(!text.contains("supervisor run"), "{text}");
            if matches!(code, 126 | 127) {
                assert!(text.contains("reached the host"), "{text}");
                assert!(
                    text.contains(row.remote_farhelm.as_deref().unwrap()),
                    "{text}"
                );
            }
        }
    }

    /// Update needs both a reliable diagnosis and an entry it can handle.
    /// A shell startup file or a container exec can return the same status
    /// without telling us anything about Farhelm on the SSH host.
    #[farhelm_testtrace::test]
    fn only_updatable_direct_ssh_exits_report_stopped_farhelm() {
        for code in [75, 126, 127] {
            let diagnose = |row: &HostRow, process_route, stdout_failure| {
                let snapshot = SshSnapshot {
                    process_route,
                    stdout_failure,
                    exit: Some(diagnostic_status(code)),
                    ..Default::default()
                };
                let (cause, text) = ssh_failure_detail(
                    row,
                    ConnectionStage::ConnectingToHost,
                    false,
                    &snapshot,
                    true,
                    None,
                );
                assert!(!text.contains("Update"), "{text}");
                (cause, text)
            };
            let mut row = diagnostic_ssh_row();
            for program in [Some("/opt/farhelm"), None] {
                row.remote_farhelm = program.map(str::to_owned);
                for output in [None, Some(StartupBannerError::Unexpected)] {
                    let (cause, text) = diagnose(&row, ProcessRoute::DirectSsh, output);
                    assert_eq!(cause, UnreachableCause::RemoteSupervisorStopped, "{text}");
                    assert!(!text.contains("supervisor run"), "{text}");
                }
            }
            for (route, startup) in [
                (ProcessRoute::LocalPodman, None),
                (
                    ProcessRoute::NestedSsh {
                        place: crate::access::PlaceName::new("Place box"),
                    },
                    None,
                ),
                (ProcessRoute::DirectSsh, Some(StartupBannerError::Ended)),
                (ProcessRoute::DirectSsh, Some(StartupBannerError::Overflow)),
            ] {
                let (cause, text) = diagnose(&row, route, startup);
                assert_eq!(cause, UnreachableCause::TransportFailure, "{text}");
                assert!(!text.contains("supervisor run"), "{text}");
            }
            row.remote_farhelm = Some("bin/farhelm".into());
            let (cause, text) = diagnose(&row, ProcessRoute::DirectSsh, None);
            assert_eq!(cause, UnreachableCause::TransportFailure, "{text}");
            assert_eq!(text.contains("supervisor run"), code == 75, "{text}");
        }
    }

    /// A relative program puts the entry outside Update's reach (R-NH767).
    /// Parse the displayed command to verify that shell quoting survives
    /// the final display escaping. If it would change a path, omit the paths.
    #[farhelm_testtrace::test]
    fn start_remedy_is_exact_after_the_final_escaping_or_descriptive() {
        let shown = |program: &str, state_dir: &str| {
            let mut row = diagnostic_ssh_row();
            row.remote_farhelm = Some(program.into());
            row.remote_state_dir = Some(state_dir.into());
            let snapshot = SshSnapshot {
                exit: Some(diagnostic_status(75)),
                ..Default::default()
            };
            let (_, raw) = ssh_failure_detail(
                &row,
                ConnectionStage::ConnectingToHost,
                false,
                &snapshot,
                true,
                None,
            );
            let AttemptOutcome::Failed { error: text, .. } = failure(&row, anyhow::anyhow!(raw))
            else {
                unreachable!("a diagnostic is a failure");
            };
            text
        };

        for (program, state_dir) in [
            ("bin/farhelm fixture", "/state/fixture data"),
            (r"bin/fixture\program", "/state/fixture's data"),
            ("bin/fixture's program", r#"/state/"fixture"\data"#),
        ] {
            let text = shown(program, state_dir);
            let pasted = text.split('`').nth(1).expect("exact quoted command");
            assert_eq!(
                shell_words::split(pasted).unwrap(),
                [program, "supervisor", "run", "--state-dir", state_dir],
                "{text}"
            );
        }

        for hazard in ["state/fixture\ndata", "state/fixture\u{202e}data"] {
            // The premise: quoting this path and then escaping it changes its
            // bytes, so an exact command built from it would be a wrong one.
            let quoted = crate::ssh::shell_quote(hazard);
            assert_ne!(display_line(&quoted), quoted);
            for (program, state_dir) in [
                ("bin/farhelm fixture", hazard),
                (hazard, "/state/fixture data"),
            ] {
                let text = shown(program, state_dir);
                assert!(
                    text.contains("command shown without those arguments"),
                    "{text}"
                );
                assert!(!text.contains("fixture"), "{text}");
            }
        }
    }

    /// A signal or unavailable wait result cannot be treated as success or as
    /// SSH's special 255. Preserve the uncertainty alongside the current stage.
    #[farhelm_testtrace::test]
    fn ssh_unknown_termination_never_invents_an_exit_code() {
        use std::os::unix::process::ExitStatusExt as _;
        for (exit, expected) in [
            (None, "exit status is not yet known"),
            (Some(SshExit::WaitFailed), "exit status could not be read"),
            (
                Some(SshExit::Status(std::process::ExitStatus::from_raw(
                    libc::SIGTERM,
                ))),
                "terminated without an exit code",
            ),
        ] {
            let (_, text) = ssh_failure_detail(
                &diagnostic_ssh_row(),
                ConnectionStage::ConnectingToHost,
                false,
                &SshSnapshot {
                    exit,
                    ..Default::default()
                },
                true,
                None,
            );
            assert!(text.contains(expected), "{text}");
            assert!(!text.contains("exit status 0"), "{text}");
            assert!(!text.contains("could not connect or log in"), "{text}");
            assert!(!text.contains("supervisor run"), "{text}");
        }
    }

    /// Hello and marker evidence must win over exit codes. Conversely an
    /// unmarked timeout needs the older-remote hedge until this endpoint has
    /// actually demonstrated marker support. Protocol failures keep their own
    /// meaning even if the child later exits with the absence status.
    #[farhelm_testtrace::test]
    fn ssh_failure_uses_the_highest_boundary_and_hedges_only_without_proof() {
        let row = diagnostic_ssh_row();
        let mut snapshot = SshSnapshot::default();
        let render = |stage, prior, snapshot: &SshSnapshot, classify| {
            ssh_failure_detail(&row, stage, prior, snapshot, classify, None).1
        };
        let unknown = render(ConnectionStage::ConnectingToHost, false, &snapshot, true);
        assert!(
            unknown.contains("too old to report its progress"),
            "{unknown}"
        );
        let known = render(ConnectionStage::ConnectingToHost, true, &snapshot, true);
        assert!(known.contains("still connecting or logging in"), "{known}");
        assert!(!known.contains("too old"), "{known}");

        snapshot.connected_marker_seen = true;
        snapshot.exit = Some(diagnostic_status(75));
        let hello = render(ConnectionStage::ConnectingToHost, false, &snapshot, true);
        assert!(
            hello.contains("supervisor accepted the connection"),
            "{hello}"
        );
        assert!(!hello.contains("supervisor run"), "{hello}");
        let setup = render(ConnectionStage::SettingUp, false, &snapshot, true);
        assert!(setup.contains("supervisor answered"), "{setup}");
        assert!(
            !setup.contains("did not finish answering the hello"),
            "{setup}"
        );
        assert!(!setup.contains("supervisor run"), "{setup}");

        snapshot.connected_marker_seen = false;
        let malformed = anyhow::anyhow!("invalid control frame");
        let (_, protocol) = ssh_failure_detail(
            &row,
            ConnectionStage::ConnectingToHost,
            false,
            &snapshot,
            false,
            Some(&malformed),
        );
        assert_eq!(
            protocol.matches("invalid control frame").count(),
            1,
            "{protocol}"
        );
        assert!(protocol.contains("SSH exited with status 75"), "{protocol}");
        assert!(!protocol.contains("supervisor run"), "{protocol}");
    }

    /// A child can exit 75 while a malformed hello is settling and the
    /// attempt deadline can then cancel the stderr wait. Only the protocol
    /// error explains this failure. An identical exit without bad protocol
    /// data must still give the cause that lets the user choose Update.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_deadline_during_settlement_preserves_the_protocol_error() {
        let row = diagnostic_ssh_row();
        let mut progress = AttemptProgress {
            stage: ConnectionStage::ConnectingToHost,
            active: true,
            incarnation: 1,
            ssh: None,
            prior_marker_seen: false,
            protocol_error: None,
            before_dial: None,
            status_command: None,
            deadline_refused: false,
        };
        let snapshot = || {
            Some(SshSnapshot {
                exit: Some(diagnostic_status(75)),
                ..Default::default()
            })
        };
        let (cause, detail) = progress.timeout_detail(&row, snapshot());
        assert_eq!(cause, UnreachableCause::RemoteSupervisorStopped);
        assert!(detail.contains("no supervisor is running"), "{detail}");
        assert!(
            !detail.contains("supervisor run") && !detail.contains("Update"),
            "{detail}"
        );
        let malformed = anyhow::anyhow!("invalid control frame");
        assert!(!handshake_termination(&malformed));
        let (malformed, _) = progress
            .settle_protocol_error(malformed, std::future::ready(SshSnapshot::default()))
            .await;
        assert!(
            progress.protocol_error.is_none(),
            "a finished wait returns ownership to the caller"
        );
        assert!(
            tokio::time::timeout(
                Duration::from_secs(1),
                progress.settle_protocol_error(malformed, std::future::pending()),
            )
            .await
            .is_err()
        );
        let (cause, detail) = progress.timeout_detail(&row, snapshot());
        assert_eq!(cause, UnreachableCause::TransportFailure);
        assert!(detail.contains("invalid control frame"), "{detail}");
        assert!(detail.contains("SSH exited with status 75"), "{detail}");
        assert!(!detail.contains("supervisor run"), "{detail}");
    }

    /// The row and session refusals share one line even when the peer
    /// prints several. Hosts adds the failed step on its own line without
    /// quoting the diagnosis or rewriting paths in it.
    #[farhelm_testtrace::test]
    fn last_error_stays_on_one_line_and_leads_the_failure_summary() {
        let row = diagnostic_ssh_row();
        let message = "cannot open \"a\\b\"\r\npermission denied";
        let AttemptOutcome::Failed { error, .. } = failure(&row, anyhow::anyhow!(message)) else {
            unreachable!("a diagnostic is a failure");
        };
        assert!(error.starts_with(r#"cannot open "a\b""#), "{error}");
        assert!(error.ends_with("permission denied"), "{error}");
        assert!(!error.contains(['\r', '\n']), "{error:?}");
        let summary = failure_summary("SSH sign-in", false, &error);
        assert_eq!(
            summary.detail,
            format!("{error}\nSSH sign-in · SSH started: no")
        );
    }

    /// Keep both recent lines ahead of a noisy error chain, then escape once
    /// at the existing boundary. The root cause must survive long outer text;
    /// invalid UTF-8, control bytes and each kind of clipping remain explicit.
    #[farhelm_testtrace::test]
    fn ssh_failure_tail_is_bounded_escaped_and_does_not_hide_the_io_error() {
        use crate::transport::SshStderrLine;
        let row = diagnostic_ssh_row();
        let snapshot = SshSnapshot {
            exit: Some(diagnostic_status(255)),
            stderr_tail: vec![
                SshStderrLine {
                    bytes: b"\xff\x1b[31mpermission denied\r".to_vec(),
                    truncated: false,
                },
                SshStderrLine {
                    bytes: vec![b'x'; 512],
                    truncated: true,
                },
            ],
            ..Default::default()
        };
        let error = anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::BrokenPipe,
            "owned pipe broke",
        ))
        .context("long path ".repeat(100));
        assert!(handshake_termination(&error));
        let (_, raw) = ssh_failure_detail(
            &row,
            ConnectionStage::ConnectingToHost,
            false,
            &snapshot,
            true,
            Some(&error),
        );
        let AttemptOutcome::Failed { error: text, .. } = failure(&row, anyhow::anyhow!(raw)) else {
            unreachable!("a diagnostic is a failure");
        };
        assert!(text.contains("permission denied\""), "{text}");
        assert!(text.contains("owned pipe broke"), "{text}");
        assert!(text.contains("\\u{1b}"), "{text}");
        assert!(!text.contains('\x1b'));
        assert!(!text.contains('\r'));
        assert!(text.contains('\u{fffd}'));
        assert!(text.contains("truncated"), "{text}");
        assert!(!text.contains(&"x".repeat(129)), "{text}");
        assert!(
            text.len() < PEER_TEXT_CAP,
            "small excerpts should not need whole-message clipping: {text}"
        );
    }

    /// Only the typed clean-EOF payload identifies an empty framed stream.
    /// A mid-frame EOF has the same error kind and must keep its protocol
    /// meaning instead of acquiring a missing-supervisor remedy.
    #[farhelm_testtrace::test]
    fn ssh_status_classification_does_not_mistake_midframe_eof_for_clean_close() {
        let clean = anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            farhelm_proto::io::ClosedBeforeHello,
        ));
        let partial = anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "incomplete frame",
        ));
        assert!(handshake_termination(&clean));
        assert!(!handshake_termination(&partial));
        assert!(!handshake_termination(&anyhow::anyhow!("Broken pipe")));
    }

    /// Browser setup may lose its pending reply before the client's closed
    /// watch is set. Only typed transport loss fills that ordering gap: a
    /// peer's refusal text or wrong reply must not add a two-second wait.
    #[farhelm_testtrace::test]
    fn setup_settles_typed_connection_loss_without_matching_peer_prose() {
        for error in [
            SupervisorTransportError::NotSent,
            SupervisorTransportError::SentUnanswered,
        ] {
            assert!(request_lost_connection(
                &anyhow::Error::new(error).context("browser setup")
            ));
        }
        for error in [
            SupervisorTransportError::SentWrongReply {
                request: "SetBrowserForwarding",
                reply: "Pong",
            },
            SupervisorTransportError::SentInvalidReply {
                request: "SetBrowserForwarding",
                reply: "BrowserForwardingSet",
                problem: "invalid response",
            },
        ] {
            assert!(!request_lost_connection(&anyhow::Error::new(error)));
        }
        assert!(!request_lost_connection(&anyhow::anyhow!(
            "the supervisor connection closed after the request was sent"
        )));
    }

    /// A clipped command must never masquerade as a pasteable remedy for a
    /// different directory. Preserve exact normal quoting and explain omitted
    /// arguments explicitly when configuration exceeds the display budget.
    #[farhelm_testtrace::test]
    fn long_remote_paths_get_descriptive_instead_of_truncated_commands() {
        let mut row = diagnostic_ssh_row();
        row.remote_state_dir = Some(format!("/{}", "a".repeat(256)));
        let remedy = remote_supervisor_remedy(&row);
        assert!(
            remedy.contains("command shown without those arguments"),
            "{remedy}"
        );
        assert!(!remedy.contains(&"a".repeat(128)), "{remedy}");
        assert!(
            remedy.contains("configured Farhelm program and state directory"),
            "{remedy}"
        );
    }

    /// Marker support belongs to the entire current dial snapshot. Changing
    /// any coordinate, then returning to the original, cannot resurrect an
    /// endpoint map or transfer another install's proof to an older helper.
    #[farhelm_testtrace::test]
    fn ssh_capability_is_reset_by_every_dial_coordinate() {
        let original = DialedAs::of(&diagnostic_ssh_row());
        for field in 0..3 {
            let mut slot = None;
            SshCapability::for_dial(&mut slot, &original).seen = true;
            assert!(SshCapability::for_dial(&mut slot, &original).seen);
            let mut changed = original.clone();
            match field {
                0 => changed.destination = Some("other.example".into()),
                1 => changed.remote_farhelm = Some("/other/program".into()),
                2 => changed.remote_state_dir = Some("/other/state".into()),
                _ => unreachable!(),
            }
            assert!(!SshCapability::for_dial(&mut slot, &changed).seen);
            assert!(!SshCapability::for_dial(&mut slot, &original).seen);
        }
    }

    /// Exercise the GUI's fixture at its source. A successful exit with
    /// unexpected stdout must survive a retry that asks a question. The
    /// private text must stay out of the public failure, Debug and the
    /// actor's log even though every failed attempt is logged.
    #[farhelm_testtrace::test]
    async fn a_tailscale_failure_reaches_hosts_while_the_retry_waits_for_sign_in() {
        let captured = crate::test_capture::current();
        // Only the first preflight fails. Keep its successor in the
        // question callback's waiting stage until manager shutdown.
        struct Preflight {
            host: HostId,
            failure: Mutex<Option<anyhow::Error>>,
        }
        impl HostTransport for Preflight {
            fn sign_in<'a>(
                &'a self,
                row: &'a HostRow,
                _timeout: Duration,
                _startup: bool,
                question: &'a mut (dyn FnMut(bool) + Send),
            ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
                Box::pin(async move {
                    if row.id == self.host {
                        if let Some(error) = self.failure.lock().unwrap().take() {
                            return Err(error);
                        }
                        question(true);
                    }
                    std::future::pending().await
                })
            }

            fn connect<'a>(
                &'a self,
                _: &'a HostRow,
            ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>
            {
                panic!("neither attempt finished sign-in")
            }
        }
        let error = crate::ssh::tailscale::failed_status(
            "The Tailscale GUI failed to start: Cannot run Tailscale GUI. Another instance is already running.", "", 0,
        ).await;
        // Only the manager uses virtual time. The command above needs a
        // chance to reach its real OS exit before its own deadline.
        tokio::time::pause();
        let dir = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = store
            .add_ssh_host("tail.example", None, None)
            .await
            .unwrap();
        let transport = Arc::new(Preflight {
            host,
            failure: Mutex::new(Some(error)),
        });
        let manager = ConnectionManager::start(store, transport, Cadence::default())
            .await
            .unwrap();
        tokio::time::timeout(
            Duration::from_secs(10),
            manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 1,
                        stage: ConnectionStage::WaitingForSignIn,
                        ..
                    }
                )
            }),
        )
        .await
        .expect("the first retry must ask")
        .unwrap();
        let row = manager
            .snapshots()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert!(!format!("{row:?}").contains("Another instance"));
        assert!(
            matches!(&row.state, HostState::Connecting { last_error: Some(error), .. } if !error.contains("Another instance"))
        );
        crate::diagnostic::tests::assert_fixture(row.connection_failure.as_ref().unwrap());
        let failures = crate::test_capture::matching(&captured, "host connection attempt failed");
        assert!(
            failures
                .iter()
                .any(|event| event.field("destination") == Some("tail.example")
                    && event.field("error").is_some()),
            "the failed attempt must have reached the log"
        );
        assert!(
            captured
                .matching_events(|event| event
                    .fields
                    .values()
                    .chain(event.span_fields.values())
                    .any(|value| value.contains("Another instance")))
                .expect("the capture must cover every event")
                .is_empty()
        );
        manager.shutdown_and_wait().await;
    }

    /// A silent preflight on the startup dial is an ordinary connection timeout. The actor keeps its retry
    /// ladder, but the next attempt must lose the startup focus eligibility of the first one.
    #[farhelm_testtrace::test]
    async fn silent_ssh_preflight_keeps_the_retry_ladder_and_limits_startup_origin() {
        struct SilentPreflight {
            host: HostId,
            dials: tokio::sync::mpsc::UnboundedSender<bool>,
        }

        impl HostTransport for SilentPreflight {
            fn sign_in<'a>(
                &'a self,
                row: &'a HostRow,
                _timeout: Duration,
                startup: bool,
                _question: &'a mut (dyn FnMut(bool) + Send),
            ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
                Box::pin(async move {
                    if row.id != self.host {
                        return Ok(());
                    }
                    self.dials.send(startup).unwrap();
                    if !startup {
                        return std::future::pending().await;
                    }
                    Err(crate::ssh_sign_in::BeforeQuestion {
                        snapshot: SshObservation::new().snapshot(),
                        timed_out: true,
                    }
                    .into())
                })
            }

            fn connect<'a>(
                &'a self,
                row: &'a HostRow,
            ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>
            {
                assert_ne!(
                    row.id, self.host,
                    "timed-out SSH must not open a batch dial"
                );
                Box::pin(std::future::ready(Err(anyhow::anyhow!(
                    "local fixture offline"
                ))))
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = store
            .add_ssh_host("quiet.example", None, None)
            .await
            .unwrap();
        let (dials, mut observed) = tokio::sync::mpsc::unbounded_channel();
        let cadence = Cadence {
            connect_backoff: vec![Duration::from_secs(1)],
            ..Default::default()
        };
        tokio::time::pause();
        let manager =
            ConnectionManager::start(store, Arc::new(SilentPreflight { host, dials }), cadence)
                .await
                .unwrap();
        tokio::time::timeout(Duration::from_secs(5), async {
            assert_eq!(
                observed.recv().await,
                Some(true),
                "the registry's startup dial"
            );
            let Some(HostState::Connecting {
                last_error: Some(error),
                ..
            }) = manager
                .wait_for_state(host, |state| {
                    matches!(
                        state,
                        HostState::Connecting {
                            attempt: 1,
                            last_error: Some(_),
                            ..
                        }
                    )
                })
                .await
            else {
                panic!("the host should retry with the prior dial's error");
            };
            assert!(
                error.contains("the connection attempt did not complete within"),
                "{error}"
            );
            assert!(
                error.contains("connecting or logging in to the host"),
                "{error}"
            );
            assert_eq!(
                observed.recv().await,
                Some(false),
                "the retry is not a startup dial"
            );
        })
        .await
        .expect("the ordinary retry ladder should continue after the deadline");
    }

    /// Observe SSH dials through the production transport and an injected
    /// executable. Only the optional first dial clone keeps the child alive.
    /// Tests that need it for stdout must drop it before testing cancellation.
    struct ObservedSshTransport {
        system: SystemTransport,
        observations: watch::Sender<Vec<SshObservation>>,
        first_dial: Mutex<Option<tokio::sync::oneshot::Sender<SshDiagnostics>>>,
    }

    impl HostTransport for ObservedSshTransport {
        fn connect<'a>(
            &'a self,
            row: &'a HostRow,
        ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>
        {
            Box::pin(async move {
                let connection = self.system.connect(row).await?;
                if let Some(ssh) = connection.ssh.as_ref() {
                    self.observations.send_modify(|observations| {
                        observations.push(ssh.observation());
                    });
                    if let Some(sender) = self.first_dial.lock().unwrap().take() {
                        let _ = sender.send(ssh.clone());
                    }
                }
                Ok(connection)
            })
        }
    }

    /// A POSIX process fixture exercises the actual child/pipe lifetime and
    /// executable-injection seam. Its shell is needed for descriptor/process
    /// ordering; it is never a snippet added to the production SSH command.
    fn diagnostic_ssh_program(directory: &std::path::Path, body: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        let program = directory.join("diagnostic-ssh");
        std::fs::write(
            &program,
            format!("#!/bin/sh\nprintf 'fixture pid: %s\\n' \"$$\" >&2\n{body}\n"),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        program
    }

    /// A specific retained line proves the owned child has executed, before
    /// any paused-clock deadline is advanced. Keep the bounded observation in
    /// the timeout diagnostic so fixture failure cannot look like stage failure.
    async fn wait_for_ssh_line(observation: &SshObservation, expected: &[u8]) {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let snapshot = observation.snapshot();
                if snapshot
                    .stderr_tail
                    .iter()
                    .any(|line| line.bytes == expected)
                {
                    assert!(
                        snapshot.exit.is_none(),
                        "ready child already exited: {snapshot:?}"
                    );
                    let pid = snapshot
                        .stderr_tail
                        .iter()
                        .find_map(|line| {
                            std::str::from_utf8(&line.bytes)
                                .ok()?
                                .strip_prefix("fixture pid: ")?
                                .parse::<libc::pid_t>()
                                .ok()
                        })
                        .expect("this owned fixture reports its PID before readiness");
                    // SAFETY: signal zero observes only the child PID this
                    // fixture just reported; it sends no signal or mutation.
                    assert_eq!(
                        unsafe { libc::kill(pid, 0) },
                        0,
                        "ready child {pid} is gone: {snapshot:?}"
                    );
                    return;
                }
                // sleep-ok: bounded readiness polling of this owned child's capped stderr observation.
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "SSH fixture did not reach readiness: {:?}",
                observation.snapshot()
            )
        });
    }

    /// The stderr drainer can beat the hello reader. Wait for the full
    /// escaped greeting before cancelling a read or advancing the clock.
    async fn wait_for_stdout_lead(ssh: &SshDiagnostics, lead: &str) {
        tokio::time::timeout(Duration::from_secs(5), async {
            while ssh.stdout_lead() != lead {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("missing greeting: {:?}", ssh.snapshot()));
        assert!(ssh.snapshot().exit.is_none());
    }

    /// A hung shell leaves the scan in flight. Cancelling the read must
    /// retain the greeting for Hosts and the reason alone for the actor.
    /// The child signals readiness after writing its whole greeting.
    #[farhelm_testtrace::test]
    async fn a_timeout_during_shell_startup_keeps_the_private_excerpt() {
        use tokio::io::AsyncReadExt as _;
        let directory = tempfile::tempdir_in("/tmp").unwrap();
        // The idle writer below keeps cat waiting on stdin. Leave stdout
        // connected to the reader too. Redirecting it would deliver EOF
        // before cancellation even though the child is still alive.
        let program = diagnostic_ssh_program(
            directory.path(),
            "printf 'stalled greeting'; echo 'fixture ready' >&2; exec cat",
        );
        let row = diagnostic_ssh_row();
        let connection = SystemTransport::with_ssh_program(directory.path(), program)
            .connect(&row)
            .await
            .unwrap();
        let ssh = connection.ssh.unwrap();
        let (mut reader, _writer) = connection.io;
        let observation = ssh.observation();
        let mut buf = [0; 256];
        tokio::select! {
            biased;
            result = reader.read(&mut buf) => panic!("the reader must still be waiting: {result:?}"),
            () = async {
                wait_for_ssh_line(&observation, b"fixture ready").await;
                wait_for_stdout_lead(&ssh, "The host printed \"stalled greeting\"\n").await;
            } => {}
        }
        drop(reader);
        let snapshot = ssh.timeout_snapshot();
        assert_eq!(snapshot.stdout_failure, Some(StartupBannerError::Timeout));
        let (_, error) = ssh_failure_detail(
            &row,
            ConnectionStage::ConnectingToHost,
            true,
            &snapshot,
            true,
            None,
        );
        assert!(
            error.contains(&StartupBannerError::Timeout.to_string()),
            "{error}"
        );
        assert!(!error.contains("stalled greeting"), "{error}");
        assert!(ssh.stdout_lead().contains("stalled greeting"));
    }

    /// A shell can print a greeting and hang before starting the proxy.
    /// The attempt deadline must publish the startup advice on the first
    /// retry while keeping the greeting exclusive to the Hosts report.
    #[farhelm_testtrace::test]
    async fn a_stalled_greeting_reaches_only_hosts_on_the_first_retry() {
        let captured = crate::test_capture::current();
        let directory = tempfile::tempdir().unwrap();
        // Keep stdout open without echoing the helm's hello or emitting
        // the start marker. Only the manager's deadline should end the dial.
        let program = diagnostic_ssh_program(
            directory.path(),
            r"printf 'private-welcome\033end'; echo 'fixture ready' >&2; exec /bin/sleep 60",
        );
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let host = store
            .add_ssh_host("greeting.example", None, None)
            .await
            .unwrap();
        let (sender, first) = tokio::sync::oneshot::channel();
        let (observations, dials) = watch::channel(Vec::new());
        let transport = Arc::new(ObservedSshTransport {
            system: SystemTransport::with_ssh_program(directory.path(), program),
            observations,
            first_dial: Mutex::new(Some(sender)),
        });
        let manager = ConnectionManager::start(store, transport, Cadence::default())
            .await
            .unwrap();
        let ssh = tokio::time::timeout(Duration::from_secs(5), first)
            .await
            .expect("no SSH dial")
            .unwrap();
        let observation = ssh.observation();
        wait_for_ssh_line(&observation, b"fixture ready").await;
        let lead = "The host printed \"private-welcome\\u{1b}end\"\n";
        wait_for_stdout_lead(&ssh, lead).await;
        drop(ssh);
        tokio::time::pause();
        tokio::time::advance(CONNECT_ATTEMPT_TIMEOUT).await;
        let state = tokio::time::timeout(
            CONNECT_BACKOFF[0],
            manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 1,
                        stage: ConnectionStage::WaitingToConnect,
                        ..
                    }
                )
            }),
        )
        .await
        .expect("missing first retry wait")
        .unwrap();
        assert_eq!(dials.borrow().len(), 1);
        let HostState::Connecting {
            last_error: Some(error),
            ..
        } = state
        else {
            panic!("expected a failed attempt: {state:?}");
        };
        let row = manager
            .snapshots()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let refusal = crate::sessions::session_refusal_for_test(&manager, host);
        manager.shutdown_and_wait().await;

        assert!(
            error.contains("connection attempt did not complete within 20s"),
            "{error}"
        );
        assert!(
            error.contains(&StartupBannerError::Timeout.to_string()),
            "{error}"
        );
        assert!(
            error.contains("finish without printing anything"),
            "{error}"
        );
        assert!(
            !error.contains(&StartupBannerError::Ended.to_string()),
            "{error}"
        );
        assert!(
            error.contains("SSH exit status is not yet known"),
            "{error}"
        );
        assert!(!error.contains("SSH exited with status"), "{error}");
        assert!(refusal.contains(&error), "{refusal}");
        let detail = &row.connection_failure.as_ref().unwrap().detail;
        assert!(detail.starts_with(&format!("{error}\n{lead}")), "{detail}");
        assert!(
            !detail.contains('\x1b')
                && !detail.contains("Exit status:")
                && !detail.contains(" · Signal:"),
            "{detail}"
        );
        for public in [error.as_str(), &refusal, &format!("{row:?}")] {
            assert!(!public.contains("private-welcome"), "{public}");
        }
        let failures = crate::test_capture::matching(&captured, "host connection attempt failed");
        assert!(
            failures.iter().any(|event| {
                event.fields.get("destination").map(String::as_str) == Some("greeting.example")
                    && event.fields.get("error") == Some(&format!("{error:?}"))
                    && event.span_fields.get("host") == Some(&host.to_string())
            }),
            "missing failure event for the timed-out dial"
        );
        assert!(
            captured
                .matching_events(|event| event
                    .fields
                    .values()
                    .chain(event.span_fields.values())
                    .any(|value| value.contains("private-welcome")))
                .expect("the capture must cover every event")
                .is_empty()
        );
    }

    /// Live progress must come from the marker, and that proof must survive
    /// timeout into the next attempt's older-remote decision. OS children reach
    /// their own stderr readiness before each clock pause, so scheduler delay
    /// cannot impersonate a silent SSH login. PR1's scripted tests separately
    /// pin the unchanged full retry ladder and background-probe behavior.
    #[farhelm_testtrace::test]
    async fn ssh_marker_publishes_live_hello_and_refines_the_next_unmarked_timeout() {
        let directory = tempfile::tempdir().unwrap();
        let first = crate::ssh::shell_quote(directory.path().join("first").to_str().unwrap());
        let program = diagnostic_ssh_program(
            directory.path(),
            &format!(
                "if mkdir {first} 2>/dev/null; then printf '%s\\n' '{}' >&2; fi\nprintf 'fixture ready\\n' >&2\nexec /bin/sleep 60",
                farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER,
            ),
        );
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let host = store
            .add_ssh_host("marker.example", None, None)
            .await
            .unwrap();
        let transport = Arc::new(ObservedSshTransport {
            system: SystemTransport::with_ssh_program(directory.path(), program),
            observations: watch::channel(Vec::new()).0,
            first_dial: Mutex::new(None),
        });
        let manager = ConnectionManager::start(store, transport.clone(), Cadence::default())
            .await
            .unwrap();
        let mut observations = transport.observations.subscribe();
        tokio::time::timeout(
            Duration::from_secs(5),
            manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 0,
                        stage: ConnectionStage::WaitingForHello,
                        ..
                    }
                )
            }),
        )
        .await
        .expect("the marker must advance the live detail")
        .unwrap();
        let first = observations.borrow()[0].clone();
        wait_for_ssh_line(&first, b"fixture ready").await;
        assert!(first.snapshot().connected_marker_seen);

        tokio::time::pause();
        tokio::time::advance(CONNECT_ATTEMPT_TIMEOUT).await;
        let state = manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 1,
                        stage: ConnectionStage::WaitingToConnect,
                        last_error: Some(_)
                    }
                )
            })
            .await
            .unwrap();
        let HostState::Connecting {
            last_error: Some(error),
            ..
        } = state
        else {
            unreachable!()
        };
        assert!(
            error.contains("supervisor accepted the connection"),
            "{error}"
        );
        assert!(error.contains("fixture ready"), "{error}");
        assert!(!error.contains("too old"), "{error}");

        tokio::time::advance(CONNECT_BACKOFF[0]).await;
        // Resume before waiting for another OS process. Paused time must never
        // run ahead of a child that has not executed its fixture readiness yet.
        tokio::time::resume();
        let second = tokio::time::timeout(Duration::from_secs(5), async {
            observations
                .wait_for(|entries| entries.len() >= 2)
                .await
                .unwrap()[1]
                .clone()
        })
        .await
        .expect("second real SSH child was launched");
        wait_for_ssh_line(&second, b"fixture ready").await;
        assert!(
            !second.snapshot().connected_marker_seen,
            "the second child must omit the marker"
        );
        assert!(matches!(
            manager.status(host).unwrap().state,
            HostState::Connecting {
                attempt: 1,
                stage: ConnectionStage::ConnectingToHost,
                ..
            }
        ));
        tokio::time::pause();
        tokio::time::advance(CONNECT_ATTEMPT_TIMEOUT).await;
        let state = manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 2,
                        stage: ConnectionStage::WaitingToConnect,
                        last_error: Some(_)
                    }
                )
            })
            .await
            .unwrap();
        let HostState::Connecting {
            last_error: Some(error),
            ..
        } = state
        else {
            unreachable!()
        };
        assert!(error.contains("still connecting or logging in"), "{error}");
        assert!(
            !error.contains("too old"),
            "the first attempt proved capability: {error}"
        );
        assert!(
            !error.contains("supervisor accepted"),
            "the earlier marker is not current progress: {error}"
        );
        manager.shutdown();
    }

    /// History may be sampled before a marker reaches stderr, including after
    /// hello. A non-owning observation must still fold that later fact into the
    /// sticky proof before the next connection replaces it.
    #[farhelm_testtrace::test]
    async fn ssh_capability_learns_a_marker_delivered_after_the_first_snapshot() {
        use tokio::io::AsyncWriteExt as _;
        let directory = tempfile::tempdir().unwrap();
        let program = diagnostic_ssh_program(
            directory.path(),
            &format!(
                "printf 'fixture ready\\n' >&2\nIFS= read -r release\nprintf '%s\\n' '{}' >&2\nexec /bin/sleep 60",
                farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER,
            ),
        );
        let transport = SystemTransport::with_ssh_program(directory.path(), program);
        let row = diagnostic_ssh_row();
        let connection = transport.connect(&row).await.unwrap();
        let ssh = connection.ssh.unwrap();
        let (reader, mut writer) = connection.io;
        let observation = ssh.observation();
        wait_for_ssh_line(&observation, b"fixture ready").await;
        let dialed = DialedAs::of(&row);
        let mut history = None;
        SshCapability::for_dial(&mut history, &dialed).latest = Some(observation);
        assert!(!SshCapability::for_dial(&mut history, &dialed).seen);
        writer.write_all(b"release\n").await.unwrap();
        tokio::time::timeout(Duration::from_secs(5), ssh.wait_connected())
            .await
            .unwrap();
        assert!(SshCapability::for_dial(&mut history, &dialed).seen);
        drop((reader, writer, ssh));
    }

    /// How an old Farhelm's argument parser refuses the input deadline.
    const DEADLINE_REFUSED: &str =
        "printf \"error: unexpected argument '--stdin-idle-limit-secs' found\\n\" >&2; exit 2";

    /// One ordinary SSH host behind a stand-in ssh that runs `with_deadline` for a dial that passes the input deadline
    /// and `without` for one that doesn't, both with their directory as `$here`.
    ///
    /// The production transport builds and runs every command, so what a dial passes is what the stand-in sees.
    struct DeadlineHost {
        directory: tempfile::TempDir,
        store: HelmStore,
        host: HostId,
        manager: Arc<ConnectionManager>,
    }

    impl DeadlineHost {
        /// Start dialing a host with one saved tunnel, so that a connection wrongly kept would claim its port. `hello`
        /// is the protocol version and the build a supervisor greets with, for a script that prints `$here/hello`.
        async fn start(with_deadline: &str, without: &str, hello: (u32, &str)) -> Self {
            Self::start_with_shell(
                with_deadline,
                without,
                hello,
                &format!(
                    "printf 'ordinary greeting'\n{}",
                    crate::transport::PRINT_DIAL_MARKER
                ),
            )
            .await
        }

        /// Record each dial before the shell runs. A startup file can exit
        /// before the proxy, so counting proxy invocations would miss retries.
        async fn start_with_shell(
            with_deadline: &str,
            without: &str,
            hello: (u32, &str),
            shell: &str,
        ) -> Self {
            let directory = tempfile::tempdir_in("/tmp").unwrap();
            let mut greeting = Vec::new();
            FrameWriter::new(&mut greeting)
                .write_control(&ControlMsg::Hello {
                    database_schema: None,
                    protocol_version: hello.0,
                    build_version: hello.1.to_string(),
                    role: "supervisor".to_string(),
                    host_identity: Some("identity-a".to_string()),
                    auth: None,
                    helm: None,
                    helm_owner_refusal: None,
                })
                .await
                .unwrap();
            std::fs::write(directory.path().join("hello"), greeting).unwrap();
            let program = diagnostic_ssh_program(
                directory.path(),
                &format!(
                    "here={}\ncase \"$*\" in\n*--stdin-idle-limit-secs*)\necho with >> \"$here/dials\"\n{shell}\n{with_deadline}\n;;\n*)\necho without >> \"$here/dials\"\n{shell}\n{without}\n;;\nesac",
                    crate::ssh::shell_quote(directory.path().to_str().unwrap()),
                ),
            );
            let store = HelmStore::open(&directory.path().join("helm.db"))
                .await
                .unwrap();
            let host = store.add_ssh_host("old.example", None, None).await.unwrap();
            store
                .save_host_tunnels(
                    host,
                    vec![farhelm_proto::recipes::Tunnel {
                        sandbox_port: 8080,
                        host: "localhost".into(),
                        port: 8000,
                    }],
                    None,
                )
                .await
                .unwrap();
            let manager = ConnectionManager::start(
                store.clone(),
                Arc::new(SystemTransport::with_ssh_program(directory.path(), program)),
                Cadence::default(),
            )
            .await
            .unwrap();
            Self {
                directory,
                store,
                host,
                manager,
            }
        }

        /// The dials so far, oldest first: `with` or `without` the input deadline.
        fn dials(&self) -> Vec<String> {
            std::fs::read_to_string(self.directory.path().join("dials"))
                .unwrap_or_default()
                .lines()
                .map(str::to_string)
                .collect()
        }

        /// The full private report from the same actor that supplied
        /// `first_error`. Only this surface can quote stdout (R-H3RQE).
        fn report(&self) -> String {
            self.manager
                .snapshots()
                .into_iter()
                .find(|row| row.id == self.host)
                .and_then(|row| row.connection_failure)
                .expect("the failed attempt has a detail")
                .detail
        }

        /// Wait for the host's first settled answer: a refusal, a connection, or a failed attempt's error.
        async fn first_answer(&self) -> HostState {
            tokio::time::timeout(
                Duration::from_secs(20),
                self.manager.wait_for_state(self.host, |state| {
                    !matches!(
                        state,
                        HostState::Connecting {
                            last_error: None,
                            ..
                        }
                    )
                }),
            )
            .await
            .unwrap_or_else(|_| panic!("no answer after the dials {:?}", self.dials()))
            .unwrap()
        }

        /// The first failed attempt's error.
        async fn first_error(&self) -> String {
            match self.first_answer().await {
                HostState::Connecting {
                    last_error: Some(error),
                    ..
                } => error,
                other => panic!("expected a failed attempt, not {other:?}"),
            }
        }
    }

    /// A login shell can exit with a status that has a Farhelm meaning
    /// (R-V5KSH). SSH's own failure comes first on 255, but the user
    /// still needs the startup advice. Only the private report may
    /// quote the greeting. Logs and agent refusals share the public error.
    #[farhelm_testtrace::test]
    async fn startup_output_without_a_marker_belongs_to_the_shell() {
        let captured = crate::test_capture::current();
        for code in [2, 75, 127, 255] {
            let host = DeadlineHost::start_with_shell(
                "exit 99",
                "exit 99",
                (68, "unused"),
                &format!(r"printf 'private banner\033'; echo 'shell diagnostic' >&2; exit {code}"),
            )
            .await;
            let error = host.first_error().await;
            let report = host.report();
            let refusal = crate::sessions::session_refusal_for_test(&host.manager, host.host);
            assert!(
                refusal.contains(&error) && !refusal.contains("private banner"),
                "{refusal}"
            );
            assert!(
                crate::test_capture::matching(&captured, "host connection attempt failed")
                    .iter()
                    .any(|event| event.fields.get("error") == Some(&format!("{error:?}"))),
                "the log must include this attempt's public error: {error}"
            );
            assert!(
                captured
                    .matching_events(|event| event
                        .fields
                        .values()
                        .chain(event.span_fields.values())
                        .any(|value| value.contains("private banner")))
                    .expect("the capture must cover every event")
                    .is_empty()
            );
            host.manager.shutdown();
            assert!(error.contains("shell diagnostic"), "{error}");
            assert!(
                error.contains(&format!("SSH exited with status {code}")),
                "{error}"
            );
            assert!(!error.contains("private banner"), "{error}");
            assert!(
                report.starts_with(&format!("{error}\nThe host printed \"private banner")),
                "{report}"
            );
            assert!(!report.contains('\x1b'), "{report}");
            assert!(report.contains("stdout: \"private banner"), "{report}");
            if code == 255 {
                assert!(
                    error.contains("SSH failed while connecting or logging in to the host"),
                    "{error}"
                );
                assert!(
                    error.contains(&format!(
                        "SSH exited with status 255. {}",
                        StartupBannerError::Ended
                    )),
                    "{error}"
                );
                assert!(report.contains(&error), "{report}");
            } else {
                assert!(
                    error.contains(&format!("{} SSH stderr:", StartupBannerError::Ended)),
                    "{error}"
                );
                assert!(
                    !error.contains("supervisor run") && !error.contains("could not be found"),
                    "{error}"
                );
            }
            assert!(host.dials().iter().all(|dial| dial == "with"));
        }
    }

    /// The wait and the reader can settle in either order. Supply both
    /// observations directly so this test never waits for a particular
    /// scheduling of SSH's exit, especially after a banner overflows.
    /// Only pre-marker failures qualify a generic 255. A forced command
    /// needs its own advice, and overflow must not repeat the I/O error.
    #[farhelm_testtrace::test]
    fn ssh_exit_preserves_only_pre_marker_advice_before_hello() {
        use StartupBannerError::*;
        let row = diagnostic_ssh_row();
        for (route, target) in [
            (ProcessRoute::DirectSsh, "the host"),
            (
                ProcessRoute::NestedSsh {
                    place: crate::access::PlaceName::new("Place box"),
                },
                "container host Place box",
            ),
        ] {
            for with_stderr in [false, true] {
                for failure in [
                    None,
                    Some(Ended),
                    Some(Timeout),
                    Some(Overflow),
                    Some(ForcedCommand),
                    Some(Unexpected),
                ] {
                    let snapshot = SshSnapshot {
                        exit: Some(diagnostic_status(255)),
                        stdout_failure: failure,
                        process_route: route.clone(),
                        stderr_tail: with_stderr
                            .then(|| crate::transport::SshStderrLine {
                                bytes: b"Permission denied".to_vec(),
                                truncated: false,
                            })
                            .into_iter()
                            .collect(),
                        ..Default::default()
                    };
                    let cause = (failure == Some(Overflow)).then(|| {
                        anyhow::Error::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            Overflow,
                        ))
                    });
                    let (_, text) = ssh_failure_detail(
                        &row,
                        ConnectionStage::ConnectingToHost,
                        false,
                        &snapshot,
                        true,
                        cause.as_ref(),
                    );
                    let lead = match failure {
                        None | Some(Unexpected) => "SSH could not connect or log in to",
                        Some(_) => "SSH failed while connecting or logging in to",
                    };
                    assert!(text.starts_with(&format!("{lead} {target}")), "{text}");
                    assert_eq!(
                        text.contains("SSH stderr: \"Permission denied\""),
                        with_stderr,
                        "{text}"
                    );
                    match failure {
                        None | Some(Unexpected) => assert!(!text.contains("startup"), "{text}"),
                        Some(advice) => {
                            assert!(
                                text.ends_with(&format!("SSH exited with status 255. {advice}")),
                                "{text}"
                            );
                            assert_eq!(text.matches(&advice.to_string()).count(), 1, "{text}");
                            if advice == ForcedCommand {
                                assert!(!text.contains("shell startup"), "{text}");
                            }
                        }
                    }
                    let (_, setup) = ssh_failure_detail(
                        &row,
                        ConnectionStage::SettingUp,
                        false,
                        &snapshot,
                        true,
                        None,
                    );
                    assert!(setup.contains("supervisor answered"), "{setup}");
                    assert!(
                        !setup.contains("The host printed") && !setup.contains("force a different"),
                        "{setup}"
                    );
                }
            }
        }
    }

    /// A forced proxy can answer in frames without ever running the
    /// requested command. Its bytes must neither count as a hello nor
    /// turn into shell advice or a quoted frame in Hosts.
    #[farhelm_testtrace::test]
    async fn a_forced_proxy_without_the_start_marker_cannot_connect() {
        let host = DeadlineHost::start_with_shell(
            "exit 0",
            "exit 0",
            (68, "private-build"),
            "cat \"$here/hello\"",
        )
        .await;
        let error = host.first_error().await;
        let report = host.report();
        host.manager.shutdown();
        assert!(
            error.contains(&StartupBannerError::ForcedCommand.to_string()),
            "{error}"
        );
        assert!(
            !report.contains("startup") && !report.contains("private-build"),
            "{report}"
        );
        assert!(report.contains("stdout [truncated]"), "{report}");
    }

    /// A wrapper can speak first. Read the helm's hello before closing
    /// stdin so this exercises a rejected frame,
    /// never a broken write with its own exit diagnosis (R-18MN3).
    #[farhelm_testtrace::test]
    async fn unexpected_text_after_the_marker_keeps_its_protocol_diagnosis() {
        for output in [r"private wrapper\000hidden", r"\001\000\000\000"] {
            let host = DeadlineHost::start(
                &format!(
                    "dd bs=65536 count=1 of=/dev/null 2>/dev/null; printf '{output}'; exit 75"
                ),
                "exit 99",
                (68, "unused"),
            )
            .await;
            let error = host.first_error().await;
            let report = host.report();
            host.manager.shutdown();
            assert!(error.contains("frame length"), "{error}");
            assert!(
                !error.contains("supervisor run") && !error.contains("private wrapper"),
                "{error}"
            );
            assert!(
                !report.contains("hidden") && !report.contains("ordinary greeting"),
                "{report}"
            );
            if output.starts_with("private") {
                assert!(
                    error.contains(&StartupBannerError::Unexpected.to_string()),
                    "{error}"
                );
                assert!(
                    error.contains("SSH exited with status 75; cause: "),
                    "{error}"
                );
                assert!(
                    report.starts_with(&format!(
                        "{error}\nThe host printed \"private wrapper\" [truncated]"
                    )),
                    "{report}"
                );
            } else {
                assert!(!error.contains("startup"), "{error}");
            }
        }
    }

    /// Overflow is terminal even if the shell keeps stdout open. The
    /// short excerpt and command evidence have independent byte limits.
    /// The reader's error and the diagnosis have identical advice, which
    /// the host row should show only once.
    #[farhelm_testtrace::test]
    async fn an_overlong_greeting_has_two_bounded_private_excerpts() {
        let host = DeadlineHost::start_with_shell(
            "exit 99",
            "exit 99",
            (68, "unused"),
            "printf '%65537s' '' | tr ' ' x; exec /bin/sleep 60",
        )
        .await;
        let error = host.first_error().await;
        let report = host.report();
        host.manager.shutdown();
        assert_eq!(
            error
                .matches(&StartupBannerError::Overflow.to_string())
                .count(),
            1,
            "{error}"
        );
        assert!(!error.contains("xxxx"), "{error}");
        assert!(report.starts_with(&format!(
            "{error}\nThe host printed \"{}\" [truncated]",
            "x".repeat(128)
        )));
        assert!(report.contains(&format!("stdout: \"{}\" [truncated]", "x".repeat(1024))));
    }

    /// Neither a connected line nor a previous attempt's capability proof
    /// explains away observed text. Only a completed hello does (R-9T0QR).
    /// Without stderr, the status sentence immediately follows the advice.
    #[farhelm_testtrace::test]
    fn startup_noise_outranks_connected_lines_until_hello() {
        let row = diagnostic_ssh_row();
        for connected_marker_seen in [true, false] {
            for failure in [
                StartupBannerError::Overflow,
                StartupBannerError::Ended,
                StartupBannerError::Timeout,
                StartupBannerError::Unexpected,
            ] {
                let snapshot = SshSnapshot {
                    connected_marker_seen,
                    stdout_failure: Some(failure),
                    ..Default::default()
                };
                let render = |stage| ssh_failure_detail(&row, stage, true, &snapshot, true, None).1;
                let error = render(ConnectionStage::ConnectingToHost);
                assert!(
                    error.starts_with(&format!("{failure} SSH exit status is not yet known")),
                    "{error}"
                );
                let setup = render(ConnectionStage::SettingUp);
                assert!(setup.contains("supervisor answered"), "{setup}");
            }
        }
    }

    /// An SSH host whose Farhelm is too old for the input deadline says which version it runs (R-6E396).
    ///
    /// Why: such a host refuses the option before it says hello. Without the second dial its row would show a failed
    /// remote command, and nothing would tell the user that the host's Farhelm is too old.
    ///
    /// Specified: when the dial with the deadline ends with status 2, one dial without it follows in the same attempt,
    /// and the host shows the version difference that dial learned.
    #[farhelm_testtrace::test]
    async fn a_host_too_old_for_the_input_deadline_still_shows_its_version() {
        let host = DeadlineHost::start(
            DEADLINE_REFUSED,
            "cat \"$here/hello\"; exec cat > /dev/null",
            (68, "0.35.0"),
        )
        .await;
        match host.first_answer().await {
            HostState::VersionSkew {
                peer_protocol,
                peer_build,
                ..
            } => {
                assert_eq!(peer_protocol, 68);
                assert_eq!(peer_build, "0.35.0");
            }
            other => panic!("expected the version difference, not {other:?}"),
        }
        assert_eq!(host.dials(), ["with", "without"]);
        host.manager.shutdown();
    }

    /// An old host whose supervisor isn't running is told so (R-6E396, R-V5KSH).
    ///
    /// Why: its helper refuses the option before it looks for the supervisor, so only the second dial can find that
    /// out, and without it the user would not learn that Farhelm is stopped there.
    ///
    /// Specified: status 2 and then 75 ends the attempt with the second dial's diagnosis. The helper's
    /// own manual-start advice survives as command evidence but stays out of the Connecting error.
    #[farhelm_testtrace::test]
    async fn an_old_host_without_a_running_supervisor_says_so() {
        let host = DeadlineHost::start(
            DEADLINE_REFUSED,
            "echo 'start with farhelm supervisor run' >&2; exit 75",
            (68, "0.35.0"),
        )
        .await;
        let error = host.first_error().await;
        assert!(error.contains("no supervisor is running there"), "{error}");
        assert!(
            !error.contains("supervisor run") && !error.contains("Update"),
            "{error}"
        );
        let report = host.report();
        assert!(
            report.contains("start with farhelm supervisor run"),
            "{report}"
        );
        assert_eq!(host.dials()[..2], ["with", "without"]);
        host.manager.shutdown();
    }

    /// Only the refusal of an unknown option costs a second dial.
    ///
    /// Why: every other failure already has its diagnosis (R-V5KSH), and a second dial would double the logins on a
    /// host that is down or refuses the user's key.
    ///
    /// Specified: a first dial that ends with status 1, 75, 127 or 255 fails its attempt with its own diagnosis, and no
    /// dial leaves the deadline out.
    #[farhelm_testtrace::test]
    async fn no_other_failed_dial_is_repeated_without_the_input_deadline() {
        for (status, diagnosis) in [
            (1, "exit status 1"),
            (75, "no supervisor is running there"),
            (127, "could not be found"),
            (255, "SSH could not connect"),
        ] {
            let host = DeadlineHost::start(
                &format!("exit {status}"),
                "cat \"$here/hello\"; exec cat > /dev/null",
                (68, "0.35.0"),
            )
            .await;
            let error = host.first_error().await;
            assert!(error.contains(diagnosis), "status {status}: {error}");
            assert!(!host.report().contains("ordinary greeting"));
            host.manager.shutdown();
            let dials = host.dials();
            assert!(
                !dials.is_empty() && dials.iter().all(|dial| dial == "with"),
                "status {status}: {dials:?}"
            );
        }
    }

    /// A connection without the input deadline is never used, even when its hello matches (R-6E396, R-RXATZ).
    ///
    /// Why: a wrapper on the host can end the first dial with status 2 for its own reasons. Using the second
    /// connection would hold tunnel ports open behind a proxy that never notices a vanished helm.
    ///
    /// Claiming the host over it would lock another Farhelm out for a connection that is closed at once.
    ///
    /// Specified: with a tunnel saved, a second dial answered by this very protocol version asks as an ownership probe,
    /// ends its process while the manager keeps running, records no identity, and leaves the first dial's failure and
    /// command as the attempt's.
    #[farhelm_testtrace::test]
    async fn a_connection_without_the_input_deadline_is_closed_even_if_it_matches() {
        let host = DeadlineHost::start(
            DEADLINE_REFUSED,
            // One `dd` read takes the helm's whole hello, which arrives in one write, before the answer goes out.
            "echo $$ > \"$here/pid\"; dd bs=65536 count=1 of=\"$here/asked\" 2>/dev/null; \
             cat \"$here/hello\"; exec cat > /dev/null",
            (PROTOCOL_VERSION, "peer-build"),
        )
        .await;
        let error = host.first_error().await;
        assert!(error.contains("exit status 2"), "{error}");
        assert_eq!(host.dials()[..2], ["with", "without"]);
        // Read at once: the next attempt's dials write both files again.
        let asked = std::fs::read(host.directory.path().join("asked")).unwrap();
        let pid: libc::pid_t = std::fs::read_to_string(host.directory.path().join("pid"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // Before `shutdown`, which would end the process whatever the dial did with it.
        tokio::time::timeout(Duration::from_secs(5), async {
            // SAFETY: signal zero only asks whether the process this fixture started still exists.
            while unsafe { libc::kill(pid, 0) } == 0 {
                // sleep-ok: bounded polling until the transport has ended and reaped the stand-in ssh.
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the second dial's process is still running");
        let asked = String::from_utf8_lossy(&asked);
        assert!(
            asked.contains(r#""answers_agent_requests":false"#),
            "{asked}"
        );
        let detail = host.report();
        assert!(detail.contains("--stdin-idle-limit-secs"), "{detail}");
        assert!(status_client(&host.manager, host.host).is_none());
        assert!(host.manager.host_tunnel_view(host.host).is_none());
        let rows = host.store.list_hosts().await.unwrap();
        let row = rows.iter().find(|row| row.id == host.host).unwrap();
        assert_eq!(row.host_identity, None);
        host.manager.shutdown();
    }

    /// Which ended dials count as an old Farhelm refusing the input deadline.
    ///
    /// Why: status 2 is only a guess about the remote command. It must not cost an environment a second dial, whose
    /// helper this Farhelm installed, or a host whose helper got far enough to reach its supervisor.
    ///
    /// Specified: on an ordinary SSH host, status 2 alone counts. A connected marker, an unknown exit, another status
    /// or either kind of environment doesn't.
    #[farhelm_testtrace::test]
    fn only_an_ordinary_hosts_status_two_reads_as_a_refused_deadline() {
        let ended = |exit| SshSnapshot {
            exit,
            ..Default::default()
        };
        let mut row = diagnostic_ssh_row();
        assert!(refused_input_deadline(
            &row,
            &ended(Some(diagnostic_status(2)))
        ));
        assert!(!refused_input_deadline(
            &row,
            &ended(Some(diagnostic_status(75)))
        ));
        assert!(!refused_input_deadline(&row, &ended(None)));
        assert!(!refused_input_deadline(
            &row,
            &SshSnapshot {
                connected_marker_seen: true,
                ..ended(Some(diagnostic_status(2)))
            }
        ));
        for kind in [HostKind::Tensorlake, HostKind::Podman] {
            row.kind = kind;
            assert!(!refused_input_deadline(
                &row,
                &ended(Some(diagnostic_status(2)))
            ));
        }
    }

    /// Why this matters: incarnation numbers are compared by clients that
    /// can outlive a helm restart, and a restarted helm that counted from 1
    /// again could hand a stale claim a matching number on a different
    /// machine's connection. Spec: the first token of a process is never
    /// zero (reserved for an unpublished incarnation), never above 2^52 (exact in JSON
    /// with ample headroom below 2^53), and is not a fixed value: eight
    /// draws do not all agree.
    #[farhelm_testtrace::test]
    fn the_first_incarnation_is_random_nonzero_and_json_exact() {
        assert_eq!(incarnation_start_from(0), 1);
        assert_eq!(incarnation_start_from((1 << 52) - 1), 1 << 52);
        assert_eq!(incarnation_start_from(1 << 52), 1);
        assert_eq!(incarnation_start_from(u64::MAX), 1 << 52);
        let drawn: Vec<u64> = (0..8).map(|_| initial_incarnation()).collect();
        assert!(
            drawn.iter().all(|&start| (1..=1 << 52).contains(&start)),
            "{drawn:?}"
        );
        assert!(
            drawn.windows(2).any(|pair| pair[0] != pair[1]),
            "eight draws from 2^52 values must not all agree: {drawn:?}"
        );
    }

    /// A skewed host's remedy names the side that is behind.
    ///
    /// Why it matters: the remedy used to say "update the farhelm binary on
    /// <host>" even when the host was the newer side, sending the user to
    /// the panel's Update, which now refuses to install the helm's older
    /// build over it. For an older host it also offered updating this helm,
    /// which can't bring the two together. Specified: an older host is told
    /// to update the host and only that, a newer host (higher protocol) to
    /// update this helm, for a remote row and for the local one. Each of the
    /// four also names another Farhelm known to manage the host, since
    /// updating the host can lock that one out; a host this helm manages
    /// names nobody. A remote host goes by its alias alone (R-SD8RV), also a
    /// container, whose stored destination is an internal name. Without an
    /// alias it goes by its destination. The local host's own alias changes
    /// nothing: its supervisor is updated on this machine.
    #[farhelm_testtrace::test]
    fn a_skew_remedy_names_the_side_that_is_behind() {
        let row = |id, kind, destination: Option<&str>| HostRow {
            id,
            entry_uuid: "00000000-0000-4000-8000-000000000001".to_string(),
            kind,
            destination: destination.map(str::to_string),
            tailscale: false,
            alias: None,
            remote_farhelm: None,
            remote_state_dir: None,
            host_identity: None,
            cache_truncated: false,
            sign_in_needed: false,
            known_manager: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            podman: None,
            environment_suspension: None,
            tensorlake: None,
        };
        let unnamed = row(7, HostKind::Ssh, Some("box.example"));
        assert_eq!(
            skew_remediation(&unnamed, 9, 10),
            "update the farhelm binary on box.example so it speaks the same protocol version as this helm"
        );
        let aliased = |kind, destination| HostRow {
            alias: Some("Build box".into()),
            ..row(8, kind, destination)
        };
        for remote in [
            aliased(HostKind::Ssh, Some("box.example")),
            aliased(HostKind::Podman, Some("podman:box")),
        ] {
            let older = skew_remediation(&remote, 9, 10);
            assert!(
                older.contains("update the farhelm binary on Build box"),
                "{older}"
            );
            let newer = skew_remediation(&remote, 11, 10);
            assert!(newer.contains("Build box runs a newer farhelm"), "{newer}");
            assert!(newer.contains("update this helm"), "{newer}");
            for text in [older, newer] {
                assert!(!text.contains("box.example"), "{text}");
                assert!(!text.contains("podman:"), "{text}");
            }
        }
        let local = aliased(HostKind::Local, None);
        assert!(skew_remediation(&local, 11, 10).contains("update the helm"));
        assert!(
            skew_remediation(&local, 9, 10).contains("update the farhelm binary on this machine")
        );
        for row in [unnamed, local] {
            for peer in [9, 11] {
                let plain = skew_remediation(&row, peer, 10);
                let managed_by = |manager| HostRow {
                    known_manager: Some(manager),
                    ..row.clone()
                };
                assert_eq!(
                    skew_remediation(&managed_by(KnownManager::ThisFarhelm), peer, 10),
                    plain
                );
                assert_eq!(
                    skew_remediation(&managed_by(KnownManager::Other("ab12".into())), peer, 10),
                    format!("{plain}; another Farhelm (ab12) manages this host")
                );
            }
        }
    }

    /// Build a receiver whose changed bit represents a retarget already
    /// waiting at the settled-result boundary.
    fn pending_nudge(fresh_window: bool) -> (watch::Sender<Nudge>, NudgeReceiver) {
        let (sender, receiver) = watch::channel(Nudge::default());
        Nudge::send(&sender, fresh_window, None);
        (sender, NudgeReceiver::new(receiver))
    }

    /// Both requests can arrive while an actor is between polls. Provisioning can preserve an SSH question
    /// only once the actor has observed the explicit retarget or Sign in that superseded it.
    #[farhelm_testtrace::test]
    fn provisioning_cannot_mask_an_unread_retarget_or_sign_in() {
        let (sender, mut receiver) = pending_nudge(true);
        Nudge::send(&sender, false, Some(Arc::new(AtomicU64::new(0))));
        let request = taken_nudge(&mut receiver).expect("the two requests coalesced");
        assert!(!request.preserves_sign_in());
        assert!(
            request.fresh_window,
            "the retarget's fresh window survives too"
        );

        Nudge::send(&sender, false, Some(Arc::new(AtomicU64::new(0))));
        let request = taken_nudge(&mut receiver).expect("a later provisioning request arrived");
        assert!(request.preserves_sign_in());
        assert!(!request.fresh_window);
    }

    /// Discovery can race Attach by registering the same working host. The run still owns the fresh
    /// retry window and needs the receipt if its existing SSH question resolves to a supervisor refusal.
    #[farhelm_testtrace::test]
    fn discovery_cannot_mask_an_unread_attach_window_or_receipt() {
        let (sender, receiver) = watch::channel(Nudge::default());
        let mut receiver = NudgeReceiver::new(receiver);
        let attach = Arc::new(AtomicU64::new(0));
        let discover = Arc::new(AtomicU64::new(0));
        Nudge::send(&sender, true, Some(Arc::clone(&attach)));
        Nudge::send(&sender, false, Some(Arc::clone(&discover)));
        let request = taken_nudge(&mut receiver).expect("the two requests coalesced");
        assert!(request.fresh_window);
        assert!(Arc::ptr_eq(&request.preserved_attempt.unwrap(), &attach));

        Nudge::send(&sender, false, Some(Arc::clone(&discover)));
        let request = taken_nudge(&mut receiver).expect("a later discovery arrived");
        assert!(!request.fresh_window);
        assert!(Arc::ptr_eq(&request.preserved_attempt.unwrap(), &discover));
    }

    /// A user's Retry or Sign in can land in the same instant as Attach, before the actor reads either. The retry
    /// rightly ends the asking dial, but Attach is still waiting for the new supervisor and needs its fresh retry
    /// window; a single reprobe would fail while the supervisor starts and fail the run after a good install. Both
    /// orders matter, and so does a discovery registration arriving last.
    #[farhelm_testtrace::test]
    fn a_user_retry_cannot_shrink_an_unread_attach_window() {
        let attach = Arc::new(AtomicU64::new(0));
        let discover = Arc::new(AtomicU64::new(0));
        /// One published request: its fresh-window flag and, for a provisioning request, its receipt.
        type Request<'a> = (bool, Option<&'a Arc<AtomicU64>>);
        let orders: [&[Request]; 3] = [
            &[(true, Some(&attach)), (false, None)],
            &[(false, None), (true, Some(&attach))],
            &[
                (false, None),
                (true, Some(&attach)),
                (false, Some(&discover)),
            ],
        ];
        for order in orders {
            let (sender, receiver) = watch::channel(Nudge::default());
            let mut receiver = NudgeReceiver::new(receiver);
            for (fresh_window, receipt) in order {
                Nudge::send(&sender, *fresh_window, receipt.map(Arc::clone));
            }
            let request = taken_nudge(&mut receiver).expect("the requests coalesced");
            assert!(
                !request.preserves_sign_in(),
                "the user's retry ends the asking dial"
            );
            assert!(request.fresh_window, "Attach keeps its fresh window");

            Nudge::send(&sender, false, Some(Arc::clone(&discover)));
            let request = taken_nudge(&mut receiver).expect("a later discovery arrived");
            assert!(!request.fresh_window, "a read Attach is not replayed");
        }
    }

    /// A refusal after Attach's request is current. A numbered dial already running at that boundary counts
    /// only when the actor explicitly kept it, even if its question left the screen before Attach started.
    #[farhelm_testtrace::test]
    fn provisioning_accepts_a_refusal_only_from_a_new_or_preserved_dial() {
        let preserved = Arc::new(AtomicU64::new(0));
        let ticket = ProvisioningRetry {
            after: 42,
            preserved: Arc::clone(&preserved),
        };
        assert!(!ticket.includes(0));
        assert!(!ticket.includes(39));
        assert!(ticket.includes(43));
        preserved.store(39, Ordering::Release);
        assert!(ticket.includes(39));
        assert!(!ticket.includes(38));
    }

    /// When the dial wins the select, Attach can arrive on either side of
    /// settlement. Both requests must learn which dial stopped, and neither
    /// can lift the freeze. The visible row may still show another owner.
    #[farhelm_testtrace::test]
    async fn attach_recognizes_sign_in_failure_at_settlement_and_while_frozen() {
        let (sender, receiver) = watch::channel(Nudge::default());
        let mut nudge = NudgeReceiver::new(receiver);
        let attach = || {
            let preserved = Arc::new(AtomicU64::new(0));
            Nudge::send(&sender, true, Some(Arc::clone(&preserved)));
            ProvisioningRetry {
                after: 42,
                preserved,
            }
        };
        let first = attach();
        assert!(!first.includes(42));
        let failure = CommandFailure::reason("SSH sign-in", true, "Cancelled").into_sign_in_view();
        let mut active = false;
        assert!(matches!(
            take_settled_outcome(
                AttemptOutcome::SignInNeeded(failure),
                42,
                &mut active,
                &mut nudge
            ),
            Some(AttemptOutcome::SignInNeeded(_))
        ));
        assert!(first.includes(42));
        let late = attach();
        let wait = wait_after_sign_in_stopped(&mut nudge, 42);
        tokio::pin!(wait);
        assert!(futures_util::poll!(&mut wait).is_pending());
        assert!(late.includes(42));
        Nudge::send(&sender, false, None);
        assert!(futures_util::poll!(&mut wait).is_ready());
    }

    /// Install a one-shot gate in one of `manager`'s publication gate slots,
    /// for its actor working against `destination`.
    fn install_gate(slot: &DuplicateGateSlot, destination: &str) -> Arc<DuplicatePublicationGate> {
        let gate = Arc::new(DuplicatePublicationGate {
            destination: destination.to_string(),
            reached: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        *slot.lock().expect("publication gate mutex poisoned") = Some(Arc::clone(&gate));
        gate
    }

    /// [`install_gate`] at the duplicate publication boundary.
    fn install_duplicate_gate(
        manager: &ConnectionManager,
        destination: &str,
    ) -> Arc<DuplicatePublicationGate> {
        install_gate(&manager.duplicate_gate, destination)
    }

    /// Remove the test gate before releasing the actor so a second loop pass
    /// cannot consume the same one-shot synchronization point.
    fn clear_duplicate_gate(manager: &ConnectionManager) {
        *manager
            .duplicate_gate
            .lock()
            .expect("duplicate publication gate mutex poisoned") = None;
    }

    /// [`install_gate`] at the refusal publication boundary.
    fn install_refusal_gate(
        manager: &ConnectionManager,
        destination: &str,
    ) -> Arc<DuplicatePublicationGate> {
        install_gate(&manager.refusal_gate, destination)
    }

    /// Subscribe to one actor's status without exposing the watch channel in
    /// the production manager API.
    fn status_receiver(manager: &ConnectionManager, host: HostId) -> watch::Receiver<ActorStatus> {
        manager
            .actors
            .lock()
            .expect("actor map mutex poisoned")
            .actors
            .get(&host)
            .expect("actor is running")
            .status
            .subscribe()
    }

    /// A settled mismatch must be discarded when the manager has already
    /// published a retarget, while a normal no-nudge result remains
    /// publishable. The two branches are the observable distinction between
    /// stale publication and ordinary state handling.
    #[farhelm_testtrace::test]
    fn a_pending_retarget_discards_mismatch_but_no_nudge_keeps_it() {
        let outcome = AttemptOutcome::Mismatch {
            recorded: "old".to_string(),
            reported: "new".to_string(),
        };
        let mut active = false;
        let (_sender, mut nudge) = pending_nudge(true);
        assert!(take_settled_outcome(outcome, 1, &mut active, &mut nudge).is_none());
        assert!(active, "a retarget must preserve its fresh active window");

        let outcome = AttemptOutcome::Mismatch {
            recorded: "old".to_string(),
            reported: "new".to_string(),
        };
        let mut active = false;
        let (_sender, receiver) = watch::channel(Nudge::default());
        let mut no_nudge = NudgeReceiver::new(receiver);
        assert!(matches!(
            take_settled_outcome(outcome, 1, &mut active, &mut no_nudge),
            Some(AttemptOutcome::Mismatch { .. })
        ));
        assert!(
            !active,
            "an ordinary settled result must not change the regime"
        );
    }

    /// Identity-less and transport-failure answers obey the same publication
    /// boundary as mismatches; neither stale diagnostic may overwrite the
    /// row that the manager has already retargeted.
    #[farhelm_testtrace::test]
    fn a_pending_retarget_discards_unverified_and_failed_outcomes() {
        let mut active = true;
        let (_unverified_sender, mut unverified_nudge) = pending_nudge(false);
        assert!(
            take_settled_outcome(
                AttemptOutcome::Unverified {
                    recorded: "known".to_string(),
                },
                1,
                &mut active,
                &mut unverified_nudge,
            )
            .is_none()
        );
        assert!(
            active,
            "a false fresh-window request must not clear active mode"
        );

        let mut active = false;
        let (_failed_sender, mut failed_nudge) = pending_nudge(false);
        assert!(
            take_settled_outcome(
                AttemptOutcome::Failed {
                    diagnostic: None,
                    cause: UnreachableCause::TransportFailure,
                    error: "old destination".to_string(),
                },
                1,
                &mut active,
                &mut failed_nudge,
            )
            .is_none()
        );
        assert!(!active, "a plain retry nudge must remain a single probe");
    }

    /// An interrupted attempt already carries the nudge that stopped it. A
    /// second plain retry must remain pending for the next pass rather than
    /// erasing the first nudge's fresh-window request at this boundary.
    #[farhelm_testtrace::test]
    fn an_interrupted_outcome_keeps_its_fresh_window_for_the_run_loop() {
        let mut active = false;
        let (_sender, mut nudge) = pending_nudge(false);
        let outcome = take_settled_outcome(
            AttemptOutcome::Interrupted { fresh_window: true },
            1,
            &mut active,
            &mut nudge,
        )
        .expect("interrupted outcomes pass through unchanged");
        assert!(matches!(
            outcome,
            AttemptOutcome::Interrupted { fresh_window: true }
        ));
        assert!(
            taken_nudge(&mut nudge).is_some(),
            "a newer nudge must remain for the next loop pass"
        );
    }

    /// A connected result is dropped wholesale at the boundary, including
    /// its client handle, so an old connection cannot be routed after a
    /// retarget has withdrawn it.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_pending_retarget_drops_a_settled_connected_client() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("boundary.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("fixture must establish a connected client");
        let client = status_client(&fixture.manager, host).expect("published client");
        let baseline = Arc::strong_count(&client);
        let outcome = AttemptOutcome::Connected {
            client: Arc::clone(&client),
            identity: Some("identity-a".to_string()),
            build_version: "peer-build".to_string(),
        };
        assert_eq!(
            Arc::strong_count(&client),
            baseline + 1,
            "the synthetic settled outcome must own one additional client handle"
        );
        let mut active = false;
        let (_sender, mut nudge) = pending_nudge(true);
        assert!(take_settled_outcome(outcome, 1, &mut active, &mut nudge).is_none());
        assert_eq!(
            Arc::strong_count(&client),
            baseline,
            "discarding the settled outcome must drop its stale client"
        );
        assert!(active);
    }

    /// Identity-less hosts keep their previous list only in memory. An
    /// unclassified startup reply must retain its last status and restart
    /// flag while still updating other fields. A definite observation,
    /// including an authoritative `Unknown`, replaces both (R-PR742).
    #[farhelm_testtrace::test]
    fn an_identity_less_refresh_keeps_only_a_provisional_status() {
        let mut old = session("s1", 100);
        old.status = SessionStatus::Running;
        old.restart_settling = true;
        let mut fresh = session("s1", 100);
        fresh.title = "new title".to_string();
        fresh.status = SessionStatus::Unknown;
        let mut incoming = [crate::store::CachedRow::new(1, fresh).unwrap()];

        retain_unknown_list_status(std::slice::from_ref(&old), &mut incoming);
        assert_eq!(incoming[0].info().status, SessionStatus::Running);
        assert!(incoming[0].info().restart_settling);
        assert_eq!(incoming[0].info().title, "new title");

        let mut definite = session("s1", 100);
        definite.status = SessionStatus::Idle;
        let mut incoming = [crate::store::CachedRow::new(1, definite).unwrap()];
        retain_unknown_list_status(std::slice::from_ref(&old), &mut incoming);
        assert_eq!(incoming[0].info().status, SessionStatus::Idle);
        assert!(!incoming[0].info().restart_settling);

        let mut refused = session("s1", 100);
        refused.status = SessionStatus::Unknown;
        refused.unknown_authoritative = true;
        let mut incoming = [crate::store::CachedRow::new(1, refused).unwrap()];
        retain_unknown_list_status(&[old], &mut incoming);
        assert_eq!(incoming[0].info().status, SessionStatus::Unknown);
        assert!(incoming[0].info().unknown_authoritative);
        assert!(!incoming[0].info().restart_settling);
    }

    /// A row that has LEARNED an identity, met by a peer that reports none,
    /// must freeze rather than connect.
    ///
    /// The hole this closes is the one the mismatch check structurally
    /// cannot see: with no reported identity there is nothing to compare, so
    /// the comparison never runs and the host connected live-only — with its
    /// old identity-bound cache still in scope for the merged list, and an
    /// unverified peer now answering for it. Old and new installs merge and
    /// operations route through whatever is there, which is exactly the
    /// silent merge R-NEN0F forbids.
    ///
    /// The freeze is a state of its OWN rather than a mismatch, because the
    /// remedy differs: nothing was presented, so there is nothing to adopt.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_identified_row_meeting_an_identity_less_peer_freezes() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("amnesiac.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "identity-known").await;
            transport.set_script(
                host,
                Script {
                    // Answers, speaks the protocol, will not say who it is.
                    identity: None,
                    sessions: vec![session("would-be-merged", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::IdentityUnverified { .. })
            })
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::IdentityUnverified { recorded }
                if recorded == "identity-known"),
            "the freeze must name the identity it could not confirm: {state:?}"
        );
        assert!(
            !state.is_connected(),
            "an unverified peer must not be routable"
        );
        assert!(
            status_client(&fixture.manager, host).is_none(),
            "and must have no client published for anything to route onto"
        );
        assert_eq!(
            recorded_identity(&fixture.store, host).await,
            Some("identity-known".to_string()),
            "nothing is written: the row keeps the identity it already had"
        );
        assert!(
            fixture
                .store
                .cached_sessions(host)
                .await
                .unwrap()
                .is_empty(),
            "and the unverified peer's sessions are cached nowhere at all"
        );
    }

    /// A drain must refuse a list that names one session twice, BEFORE
    /// either publication branch decides what to do with it.
    ///
    /// The durable path has always refused such a list, but the in-memory
    /// path an identity-less host publishes through never touches the
    /// store — so the same malformed reply was accepted there, and a merged
    /// list could show one session twice under one host. Checking on the
    /// drain covers both branches with one rule.
    #[farhelm_testtrace::test]
    async fn a_drain_refuses_a_list_that_names_one_session_twice() {
        let malformed = Script {
            // One id, twice — a list that contradicts itself.
            sessions: vec![session("twice", 100), session("twice", 90)],
            ..Script::default()
        };
        // The peer answers each request from the LIVE map, not from the
        // hello snapshot, so the script has to be in the map too.
        let scripts = Arc::new(Mutex::new(HashMap::from([(1, malformed.clone())])));
        // The kill SENDER is held for the test's whole body: a peer whose
        // kill channel has no sender left sees `recv` resolve immediately
        // and returns before answering anything, which would fail this test
        // for a reason that has nothing to do with it.
        let (kill, kill_rx) = broadcast::channel(1);
        let (ours, theirs) = tokio::io::duplex(256 * 1024);
        let peer = tokio::spawn(run_peer(
            theirs,
            malformed,
            PeerContext {
                scripts,
                requests: Arc::new(Mutex::new(Vec::new())),
                closures: watch::Sender::new(Vec::new()),
                id: 1,
                browser_requests: watch::Sender::new(Vec::new()),
                heartbeats: watch::Sender::new(Vec::new()),
            },
            kill_rx,
        ));
        let (r, w) = tokio::io::split(ours);
        let client = SupervisorClient::start(r, w).await.expect("connect");

        let error = drain_sessions(&client, 1)
            .await
            .expect_err("a self-contradicting list must be refused whole");
        assert!(
            format!("{error:#}").contains("more than once"),
            "the refusal must say what was wrong with the list: {error:#}"
        );
        peer.abort();
        drop(kill);
    }

    /// A session id past [`MAX_SESSION_ID_BYTES`] must be refused at
    /// ingress.
    ///
    /// Every later request naming the session — attach, rename, delete —
    /// embeds its id in a frame head, and an id near the frame limit is
    /// one no such request could carry. Bounded where the value first
    /// enters this process rather than at each of the places it is later
    /// embedded.
    #[farhelm_testtrace::test]
    async fn a_drain_refuses_an_unusably_long_session_id() {
        let script = Script {
            sessions: vec![session(&"x".repeat(MAX_SESSION_ID_BYTES + 1), 100)],
            ..Script::default()
        };
        let scripts = Arc::new(Mutex::new(HashMap::from([(1, script.clone())])));
        let (kill, kill_rx) = broadcast::channel(1);
        let (ours, theirs) = tokio::io::duplex(256 * 1024);
        let peer = tokio::spawn(run_peer(
            theirs,
            script,
            PeerContext {
                scripts,
                requests: Arc::new(Mutex::new(Vec::new())),
                closures: watch::Sender::new(Vec::new()),
                id: 1,
                heartbeats: watch::Sender::new(Vec::new()),
                browser_requests: watch::Sender::new(Vec::new()),
            },
            kill_rx,
        ));
        let (r, w) = tokio::io::split(ours);
        let client = SupervisorClient::start(r, w).await.expect("connect");

        let error = drain_sessions(&client, 1)
            .await
            .expect_err("an unusable session id must be refused");
        assert!(
            format!("{error:#}").contains("could not address"),
            "the refusal must say what this side could not do with it: {error:#}"
        );
        peer.abort();
        drop(kill);
    }

    // ---- Scripted supervisor peers ---------------------------------
    //
    // The state machine's interesting behavior is entirely in WHEN it
    // dials, WHAT the peer says, and what it does with the answer — none
    // of which needs a real process, a real socket, or a real ssh. So this
    // section reuses the peer pattern `client.rs`'s own tests established
    // (`tokio::io::duplex` plus a task playing the supervisor's side of
    // the handshake) and puts it behind a [`HostTransport`], which is the
    // seam that lets an actor be driven without any of the above.
    //
    // Every timing test below runs on tokio's virtual clock
    // (`#[tokio::test(start_paused = true)]`, the discipline
    // `farhelm-supervisor`'s connection and terminal tests established)
    // AGAINST THE PRODUCTION CADENCES. That combination is deliberate: a
    // shortened test-only ladder would pin that the code follows *a*
    // ladder, while the virtual clock makes it free to pin that it follows
    // *the* ladder, down to the exact second each retry lands on.

    /// What a scripted peer does when dialed, mutable between attempts so
    /// a test can bring a host up, take it down, or upgrade it mid-run.
    #[derive(Clone)]
    struct Script {
        /// `false` makes the DIAL itself fail — the host is down, and no
        /// peer is spawned at all.
        reachable: bool,
        /// The sessions sign-in stopped before a supervisor dial. A test can clear this and issue the ordinary Retry.
        sign_in_needed: bool,
        /// An SSH notice that closes before the actor yields to any observer.
        brief_notice: bool,
        /// A private error can change while the public refusal stays identical.
        sign_in_error: &'static str,
        protocol: u32,
        build: String,
        /// The identity the peer's hello reports. `None` models a
        /// supervisor with none to report.
        identity: Option<String>,
        /// A refusal alone cannot establish whether the helm protected
        /// the dial against claiming a different installation.
        observe_expected_identity: Option<tokio::sync::mpsc::Sender<Option<String>>>,
        /// What the peer's session list contains, served whole in one
        /// reply — exactly as a real supervisor answers, however long the
        /// list. A script longer than `farhelm_proto::LIST_SESSIONS_CAP`
        /// is therefore how a test models a peer ignoring the cap.
        sessions: Vec<SessionInfo>,
        /// The `truncated` flag the peer's reply carries — a supervisor
        /// saying its own list was cut at the cap. Independent of the
        /// script's length on purpose: what is under test is the flag's
        /// journey through this side, not the supervisor's arithmetic
        /// (pinned in farhelm-supervisor).
        truncated: bool,
        /// The `sealed` flag the peer's reply carries: the supervisor saying
        /// that it refuses every new session for good.
        sealed: bool,
        /// When set, every `ListSessions` is refused with this message as
        /// an `Internal` error — the shape a record too large to ship
        /// produces on a real supervisor (`build_list_reply`'s refusal,
        /// mapped by `handle_list_sessions`).
        list_error: Option<String>,
        /// The peer accepts the connection and then says NOTHING — no
        /// hello, ever. A dial that succeeds followed by a silence is a
        /// real failure mode (a network that blackholes after the TCP
        /// handshake, a wedged remote proxy) and it is the one the
        /// per-attempt deadline exists for, because it is indistinguishable
        /// from a healthy but slow host until a clock says otherwise.
        silent_hello: bool,
        /// The accepted peer receives placement but never acknowledges it. This must
        /// expire under the connection deadline before any usable client is published.
        silent_browser: bool,
        /// Hold a dial in its final setup, before the actor can take the
        /// connection's snapshot of tunnel destinations.
        browser_gate: Option<Arc<tokio::sync::Semaphore>>,
        /// Refuse placement explicitly, preserving the normal retry/failure contract.
        browser_error: Option<String>,
        /// The peer completes the handshake and then never answers a
        /// `ListSessions`. The connected counterpart of `silent_hello`, and
        /// the failure the refresh deadline exists for.
        silent_list: bool,
        /// The peer drops the connection instead of answering a
        /// `ListSessions` — a supervisor killed, or an ssh channel dying,
        /// while the helm was refreshing from it.
        close_on_list: bool,
        /// The TRANSPORT panics when this host is dialed, standing in for
        /// any bug that takes an actor's task down — there is no honest
        /// smaller stand-in, since a panic is exactly what an unexpected
        /// bug is.
        panic_on_dial: bool,
        /// When set, the peer sends `SessionsChanged` each time a test sends
        /// on this channel: a supervisor's change hint, on demand. Read from
        /// the dial-time snapshot, since a peer subscribes once.
        hint_sender: Option<broadcast::Sender<()>>,
        /// When set, the peer takes one permit before answering each
        /// `ListSessions` (read from the LIVE script), so a test can hold a
        /// refresh in flight and act while it is.
        list_gate: Option<Arc<tokio::sync::Semaphore>>,
        /// The peer sends one `SessionsChanged` right after the handshake,
        /// before the helm has asked for anything: a hint that reaches the
        /// helm while its connection actor is still setting up.
        hint_after_hello: bool,
        /// The peer sends `SessionsChanged` right behind every
        /// `SessionList` reply (read from the LIVE script): the flooding
        /// supervisor a hostile host could run, asking for another refresh
        /// the moment each one is answered.
        hint_after_list: bool,
        /// Model an opted-in proxy's deadline. A cache-stall test must fail
        /// by losing its peer if the actual client writer stops heartbeats.
        stdin_idle_limit: Option<Duration>,
        /// The peer's hello says another helm owns this supervisor, which the
        /// helm settles as an ownership refusal (`HostState::OwnedElsewhere`).
        owner_refusal: Option<farhelm_proto::HelmOwnerRefusal>,
    }

    impl Default for Script {
        fn default() -> Self {
            Script {
                reachable: true,
                sign_in_needed: false,
                brief_notice: false,
                sign_in_error: "private sign-in evidence",
                protocol: PROTOCOL_VERSION,
                build: "peer-build".to_string(),
                identity: Some("identity-a".to_string()),
                observe_expected_identity: None,
                sessions: Vec::new(),
                truncated: false,
                sealed: false,
                list_error: None,
                silent_hello: false,
                silent_browser: false,
                browser_gate: None,
                browser_error: None,
                silent_list: false,
                close_on_list: false,
                panic_on_dial: false,
                hint_sender: None,
                list_gate: None,
                hint_after_hello: false,
                hint_after_list: false,
                stdin_idle_limit: None,
                owner_refusal: None,
            }
        }
    }

    /// One recorded dial: which host, WHERE it was pointed, and when.
    ///
    /// The destination is recorded because it is the only observable that
    /// distinguishes "reconnected" from "reconnected to the edited
    /// address": states and identities look identical either way, so a
    /// reconfiguration test asserting on them alone would pass against a
    /// manager that reconnected to the old destination forever.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Dial {
        host: HostId,
        destination: Option<String>,
        at: Duration,
    }

    /// A [`HostTransport`] serving one [`Script`] per host, recording every
    /// dial with the virtual time it happened at.
    ///
    /// The attempt log is the primary observable for the cadence tests:
    /// asserting on the TIMES OF DIALS pins the ladder itself, whereas
    /// asserting only on states would pass equally for a machine that
    /// reached `Unreachable` by any schedule at all.
    struct ScriptedTransport {
        /// `Arc`-wrapped so a spawned peer can keep reading it: a peer
        /// answers each `ListSessions` from the CURRENT script, not from
        /// a snapshot taken when it was dialed. Without that, a test that
        /// breaks a healthy host's list mid-connection (the failed-refresh
        /// case) would silently keep getting the old, working answers and
        /// hang waiting for a failure that can never arrive.
        scripts: Arc<Mutex<HashMap<HostId, Script>>>,
        /// Sender-side of the attempt log. A `watch` rather than a plain
        /// vector so a test can WAIT for the Nth dial instead of polling
        /// for it, which under a virtual clock is the difference between
        /// deterministic and hung.
        attempts: watch::Sender<Vec<Dial>>,
        /// Every `ListSessions` any peer has received, in arrival order.
        /// Which host each `ListSessions` arrived for, in arrival order.
        /// Recorded because one of the drain's contracts is entirely about
        /// what is SENT: a refresh is exactly one request (each one has the
        /// supervisor build its whole session list — see
        /// [`drain_sessions`]). The message carries nothing but its
        /// `req_id`, so the host is all there is to record, beside when the
        /// peer received it (for pacing tests).
        requests: Arc<Mutex<Vec<(HostId, std::time::Instant)>>>,
        /// Accepted placement requests, independent of lists so rejection tests can
        /// prove no configuration was sent and success tests can pin both bool values.
        browser_requests: watch::Sender<Vec<(HostId, bool)>>,
        origin: tokio::time::Instant,
        /// Broadcast to every live peer, which then drops its half of the
        /// duplex — the client sees EOF, exactly as it would when an ssh
        /// child dies or a supervisor is killed.
        kill: broadcast::Sender<()>,
        /// Every peer that has EXITED, in order, as the far side observing
        /// its connection being closed.
        ///
        /// The only way to assert the helm-side half of teardown from the
        /// peer's point of view: a manager that stopped an actor but leaked
        /// its client would leave the peer's read loop parked forever, and
        /// nothing observable on the helm side would say so.
        closures: watch::Sender<Vec<HostId>>,
        /// Every host whose shared connections were released, in order
        /// ([`HostTransport::release_shared_connections`]).
        releases: watch::Sender<Vec<HostId>>,
        /// Heartbeats received by the peer, independent of session refreshes.
        heartbeats: watch::Sender<Vec<(HostId, tokio::time::Instant)>>,
    }

    impl ScriptedTransport {
        fn new() -> Arc<ScriptedTransport> {
            let (attempts, _) = watch::channel(Vec::new());
            let (kill, _) = broadcast::channel(8);
            Arc::new(ScriptedTransport {
                scripts: Arc::new(Mutex::new(HashMap::new())),
                attempts,
                requests: Arc::new(Mutex::new(Vec::new())),
                browser_requests: watch::Sender::new(Vec::new()),
                origin: tokio::time::Instant::now(),
                kill,
                closures: watch::Sender::new(Vec::new()),
                releases: watch::Sender::new(Vec::new()),
                heartbeats: watch::Sender::new(Vec::new()),
            })
        }

        /// How many times `host`'s shared connections were released.
        fn releases(&self, host: HostId) -> usize {
            self.releases
                .borrow()
                .iter()
                .filter(|id| **id == host)
                .count()
        }

        /// Wait until at least `n` of `host`'s peers have seen their
        /// connection close.
        async fn wait_for_closures(&self, host: HostId, n: usize) {
            let mut rx = self.closures.subscribe();
            let _ = rx
                .wait_for(|log| log.iter().filter(|id| **id == host).count() >= n)
                .await;
        }

        /// Every `ListSessions` one host's peers have received so far.
        fn requests(&self, host: HostId) -> Vec<HostId> {
            self.request_times(host).iter().map(|_| host).collect()
        }

        /// When each of one host's `ListSessions` reached its peer, in
        /// arrival order.
        fn request_times(&self, host: HostId) -> Vec<std::time::Instant> {
            self.requests
                .lock()
                .expect("request log mutex")
                .iter()
                .filter(|(id, _)| *id == host)
                .map(|(_, at)| *at)
                .collect()
        }

        fn set_script(&self, host: HostId, script: Script) {
            self.scripts
                .lock()
                .expect("script mutex")
                .insert(host, script);
        }

        /// Mutate one host's script in place — the "the peer was upgraded"
        /// / "the host came back" move the recovery tests make.
        fn edit(&self, host: HostId, edit: impl FnOnce(&mut Script)) {
            let mut scripts = self.scripts.lock().expect("script mutex");
            edit(scripts.entry(host).or_default());
        }

        /// Every dial of `host` so far, as virtual time since this
        /// transport was created.
        fn attempts(&self, host: HostId) -> Vec<Duration> {
            self.dials(host).into_iter().map(|dial| dial.at).collect()
        }

        /// Every dial of `host` so far, whole.
        fn dials(&self, host: HostId) -> Vec<Dial> {
            self.attempts
                .borrow()
                .iter()
                .filter(|dial| dial.host == host)
                .cloned()
                .collect()
        }

        /// The destination each dial of `host` was pointed at, in order.
        fn dialed_destinations(&self, host: HostId) -> Vec<String> {
            self.dials(host)
                .into_iter()
                .map(|dial| dial.destination.unwrap_or_else(|| "<local>".to_string()))
                .collect()
        }

        /// Wait until `host` has been dialed at least `n` times, then
        /// return the whole log for it.
        async fn wait_for_attempts(&self, host: HostId, n: usize) -> Vec<Duration> {
            let mut rx = self.attempts.subscribe();
            let _ = rx
                .wait_for(|log| log.iter().filter(|dial| dial.host == host).count() >= n)
                .await;
            self.attempts(host)
        }

        /// Kill every live peer connection.
        fn kill_connections(&self) {
            let _ = self.kill.send(());
        }
    }

    impl HostTransport for ScriptedTransport {
        fn sign_in<'a>(
            &'a self,
            host: &'a HostRow,
            _deadline: Duration,
            _startup: bool,
            on_question: &'a mut (dyn FnMut(bool) + Send),
        ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
            let script = self
                .scripts
                .lock()
                .expect("script mutex")
                .get(&host.id)
                .map(|script| {
                    (
                        script.brief_notice,
                        script.sign_in_needed.then_some(script.sign_in_error),
                    )
                });
            let (notice, sign_in_error) = script.unwrap_or_default();
            if notice {
                on_question(true);
                on_question(false);
            }
            Box::pin(std::future::ready(if let Some(reason) = sign_in_error {
                let refusal = farhelm_proto::ui_channel::SignInOutcome::Rejected;
                let evidence = CommandFailure::reason("SSH sign-in", true, reason)
                    .with_sign_in_outcome(Some(refusal));
                Err(anyhow::Error::new(crate::ssh_sign_in::SignInNeeded).context(evidence))
            } else {
                Ok(())
            }))
        }

        fn connect<'a>(
            &'a self,
            host: &'a HostRow,
        ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>
        {
            let id = host.id;
            let destination = host.destination.clone();
            Box::pin(async move {
                let at = self.origin.elapsed();
                self.attempts.send_modify(|log| {
                    log.push(Dial {
                        host: id,
                        destination,
                        at,
                    })
                });
                let script = self
                    .scripts
                    .lock()
                    .expect("script mutex")
                    .get(&id)
                    .cloned()
                    .unwrap_or_default();
                // Panicked with no lock held: the script map's guard is a
                // temporary of the statement above, so this cannot poison
                // a mutex the rest of the fixture still needs.
                assert!(!script.panic_on_dial, "scripted panic dialing host {id}");
                if !script.reachable {
                    anyhow::bail!("scripted host {id} is down");
                }
                let (ours, theirs) = tokio::io::duplex(256 * 1024);
                let kill = self.kill.subscribe();
                let peer = PeerContext {
                    scripts: Arc::clone(&self.scripts),
                    requests: Arc::clone(&self.requests),
                    closures: self.closures.clone(),
                    browser_requests: self.browser_requests.clone(),
                    heartbeats: self.heartbeats.clone(),
                    id,
                };
                tokio::spawn(run_peer(theirs, script, peer, kill));
                let (r, w) = tokio::io::split(ours);
                let mut connection = TransportConnection::plain((
                    Box::new(r) as Box<dyn AsyncRead + Send + Unpin>,
                    Box::new(w) as Box<dyn AsyncWrite + Send + Unpin>,
                ));
                // As the production transport decides it (`HostAccess::stdio_argv`).
                connection.watchdog_enabled = host.kind.is_remote();
                Ok(connection)
            })
        }

        fn release_shared_connections<'a>(
            &'a self,
            host: &'a HostRow,
        ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
            self.releases.send_modify(|log| log.push(host.id));
            Box::pin(std::future::ready(()))
        }
    }

    /// Play the supervisor's side of one connection until the helm hangs
    /// up or the test kills it.
    ///
    /// Writes its hello WITHOUT first waiting for the helm's, matching the
    /// protocol's crossing-hellos rule (`io::handshake`'s own docs) — a
    /// peer that waited would deadlock against a helm that is also
    /// waiting.
    ///
    /// Two script sources on purpose. `hello` is the snapshot taken when
    /// this connection was dialed, because a hello really is exchanged
    /// once and cannot change afterwards; `scripts` is the LIVE map, read
    /// per request, because a test that changes how a host answers must
    /// affect the connection that is already open (see
    /// [`ScriptedTransport::scripts`]).
    /// The shared state one scripted peer reads and writes: the live script
    /// map, the request log, the closure log, and which host it is playing.
    ///
    /// Bundled rather than passed as four parameters because they travel
    /// together everywhere and a peer that received them individually would
    /// invite exactly the mix-up (one host's script, another's log) the
    /// tests would then have to debug.
    #[derive(Clone)]
    struct PeerContext {
        scripts: Arc<Mutex<HashMap<HostId, Script>>>,
        requests: Arc<Mutex<Vec<(HostId, std::time::Instant)>>>,
        closures: watch::Sender<Vec<HostId>>,
        browser_requests: watch::Sender<Vec<(HostId, bool)>>,
        heartbeats: watch::Sender<Vec<(HostId, tokio::time::Instant)>>,
        id: HostId,
    }

    impl Drop for PeerContext {
        /// A peer's exit — for ANY reason: the helm hung up, the test
        /// killed it, the script told it to close mid-walk — is what the
        /// far side of a closed connection looks like. Recorded on drop
        /// rather than at each return so no path can forget to.
        fn drop(&mut self) {
            let id = self.id;
            self.closures.send_modify(|log| log.push(id));
        }
    }

    async fn run_peer(
        io: tokio::io::DuplexStream,
        hello: Script,
        peer: PeerContext,
        mut kill: broadcast::Receiver<()>,
    ) {
        // Copied out rather than borrowed from `peer`: the context itself
        // must stay owned by this function for its whole body, since its
        // DROP is what records the closure this peer's exit represents.
        let (id, scripts, requests) = (
            peer.id,
            Arc::clone(&peer.scripts),
            Arc::clone(&peer.requests),
        );
        let (r, w) = tokio::io::split(io);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        if hello.silent_hello {
            // Hold the connection OPEN and say nothing: dropping the
            // duplex would EOF the helm's reader and produce an ordinary
            // failed dial, which is the opposite of what this models. The
            // kill signal is still honored so a test can tear the peer down
            // deliberately.
            let _ = kill.recv().await;
            return;
        }
        let greeting = ControlMsg::Hello {
            database_schema: None,
            protocol_version: hello.protocol,
            build_version: hello.build.clone(),
            role: "supervisor".to_string(),
            host_identity: hello.identity.clone(),
            auth: None,
            helm: None,
            helm_owner_refusal: hello.owner_refusal.clone(),
        };
        if writer.write_control(&greeting).await.is_err() {
            return;
        }
        // The helm's own hello — or, on skew, its refusal, after which it
        // hangs up and the loop below simply ends.
        let Ok(Some(frame)) = reader.read_frame().await else {
            return;
        };
        if let Some(observer) = hello.observe_expected_identity
            && let Ok(ControlMsg::Hello {
                helm: Some(helm), ..
            }) = parse_control(&frame)
        {
            let _ = observer.try_send(helm.expected_host_identity);
        }
        if hello.hint_after_hello
            && writer
                .write_control(&ControlMsg::SessionsChanged)
                .await
                .is_err()
        {
            return;
        }
        let mut hint_rx = hello.hint_sender.as_ref().map(broadcast::Sender::subscribe);
        loop {
            let frame = tokio::select! {
                _ = kill.recv() => return,
                _ = async {
                    match hint_rx.as_mut() {
                        Some(rx) => {
                            let _ = rx.recv().await;
                        }
                        None => std::future::pending::<()>().await,
                    }
                } => {
                    if writer.write_control(&ControlMsg::SessionsChanged).await.is_err() {
                        return;
                    }
                    continue;
                }
                frame = async {
                    match hello.stdin_idle_limit {
                        Some(limit) => tokio::time::timeout(limit, reader.read_frame()).await
                            .unwrap_or_else(|_| Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "fixture stdin expired"))),
                        None => reader.read_frame().await,
                    }
                } => frame,
            };
            let Ok(Some(frame)) = frame else { return };
            if frame.kind == farhelm_proto::FrameKind::Data {
                // Match the real supervisor: no attachment can own zero,
                // and empty data there needs neither parsing nor a reply.
                if frame.channel == 0 && frame.body.is_empty() {
                    peer.heartbeats
                        .send_modify(|log| log.push((id, tokio::time::Instant::now())));
                }
                continue;
            }
            let Ok(msg) = parse_control(&frame) else {
                return;
            };
            if let ControlMsg::SetBrowserForwarding { req_id, enabled } = msg {
                peer.browser_requests
                    .send_modify(|log| log.push((id, enabled)));
                let current = scripts
                    .lock()
                    .expect("script mutex")
                    .get(&id)
                    .cloned()
                    .unwrap_or_default();
                if current.silent_browser {
                    continue;
                }
                if let Some(gate) = &current.browser_gate {
                    gate.acquire().await.unwrap().forget();
                }
                let reply = match current.browser_error {
                    Some(message) => ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal: false,
                        req_id,
                        message,
                        kind: ErrorKind::Internal,
                    },
                    None => ControlMsg::BrowserForwardingSet { req_id },
                };
                if writer.write_control(&reply).await.is_err() {
                    return;
                }
                continue;
            }
            if let ControlMsg::ListSessions { req_id } = msg {
                requests
                    .lock()
                    .expect("request log mutex")
                    .push((id, std::time::Instant::now()));
                let current = scripts
                    .lock()
                    .expect("script mutex")
                    .get(&id)
                    .cloned()
                    .unwrap_or_default();
                if current.silent_list {
                    // Received, never answered — the connection stays
                    // healthy at the transport level, which is exactly what
                    // makes this invisible without a deadline.
                    continue;
                }
                if current.close_on_list {
                    // Returning drops this peer's half of the duplex: the
                    // helm sees EOF where it expected a reply, as it would
                    // if the supervisor had been killed mid-refresh.
                    return;
                }
                if let Some(gate) = &current.list_gate {
                    gate.acquire()
                        .await
                        .expect("the list gate is never closed")
                        .forget();
                }
                if writer
                    .write_control(&list_reply(&current, req_id))
                    .await
                    .is_err()
                {
                    return;
                }
                if current.hint_after_list
                    && writer
                        .write_control(&ControlMsg::SessionsChanged)
                        .await
                        .is_err()
                {
                    return;
                }
            }
        }
    }

    /// A scripted peer's whole session list, as one reply.
    ///
    /// Never cut, whatever the script's length: the helm's own ingress
    /// check is what a too-long list is meant to trip, and a peer that cut
    /// its list for the helm would hide exactly that. `truncated` is the
    /// script's own word, not derived from the length.
    fn list_reply(script: &Script, req_id: u64) -> ControlMsg {
        if let Some(message) = &script.list_error {
            return ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: message.clone(),
                kind: ErrorKind::Internal,
            };
        }
        ControlMsg::SessionList {
            sealed: script.sealed,
            req_id,
            sessions: script.sessions.clone(),
            truncated: script.truncated,
        }
    }

    /// A minimal, distinct session — mirrors `store.rs`'s helper of the
    /// same shape, since both modules need "a session that round-trips"
    /// and neither needs the other's field coverage.
    fn session(id: &str, created_at: i64) -> SessionInfo {
        SessionInfo {
            persistent_hook_setup: Default::default(),
            tracking_skip: None,
            terminal_missing: false,
            unsaved_conversation: None,
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: farhelm_proto::AgentKind::Generic,
            id: id.to_string(),
            title: id.to_string(),
            created_at,
            last_activity_at: created_at,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: format!("/{id}"),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: SessionStatus::Running,
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        }
    }

    /// A store, a scripted transport, and a manager over both.
    ///
    /// The `TempDir` guard must outlive the store in every caller —
    /// dropping it deletes the database out from under an open connection.
    struct Fixture {
        _dir: tempfile::TempDir,
        store: HelmStore,
        transport: Arc<ScriptedTransport>,
        manager: Arc<ConnectionManager>,
    }

    /// Open a store, let `setup` register whatever hosts and scripts the
    /// test needs, and start a manager over the result.
    ///
    /// `setup` runs BEFORE the manager starts on purpose: an actor that is
    /// already dialing while a test is still writing rows would make
    /// several of the tests below race their own fixtures.
    ///
    /// The reserved local row is scripted UNREACHABLE by default. It exists
    /// in every registry and therefore gets an actor in every test, while
    /// almost no test is about it — and a local row that connected would
    /// interleave its own dials, hellos and refreshes into whatever the
    /// test is actually watching. A test that cares about the local row
    /// overrides the script in `setup` like any other.
    async fn fixture<F, Fut>(cadence: Cadence, setup: F) -> Fixture
    where
        F: FnOnce(HelmStore, Arc<ScriptedTransport>) -> Fut,
        Fut: Future<Output = ()>,
    {
        fixture_before_start(cadence, setup, |_| ()).await.0
    }

    /// [`fixture`], running `before_start` on the manager after it is built
    /// and before any actor is spawned, for a test that must install
    /// something every actor sees from its first step.
    async fn fixture_before_start<F, Fut, T>(
        cadence: Cadence,
        setup: F,
        before_start: impl FnOnce(&ConnectionManager) -> T,
    ) -> (Fixture, T)
    where
        F: FnOnce(HelmStore, Arc<ScriptedTransport>) -> Fut,
        Fut: Future<Output = ()>,
    {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db"))
            .await
            .expect("open store");
        let transport = ScriptedTransport::new();
        transport.set_script(
            local_id(&store).await,
            Script {
                reachable: false,
                ..Script::default()
            },
        );
        setup(store.clone(), Arc::clone(&transport)).await;
        let manager = ConnectionManager::unstarted(
            store.clone(),
            Arc::clone(&transport) as Arc<dyn HostTransport>,
            cadence,
        );
        let installed = before_start(&manager);
        manager.sync_registry().await.expect("start manager");
        (
            Fixture {
                _dir: dir,
                store,
                transport,
                manager,
            },
            installed,
        )
    }

    /// The reserved local row's id, which `HelmStore::open` mints first
    /// and `AUTOINCREMENT` therefore fixes at 1.
    async fn local_id(store: &HelmStore) -> HostId {
        store.list_hosts().await.expect("list hosts")[0].id
    }

    /// Seed a host's identity the way a successful first contact would
    /// have, reading the row's dialed configuration back out of the store
    /// first.
    ///
    /// Every fixture that wants "this host is already known" goes through
    /// here rather than calling the store directly, because the identity
    /// writers now refuse an attempt whose configuration does not match the
    /// row (see [`DialedAs`]) — and a test seeding a plausible-looking
    /// configuration by hand would be pinning its own guess instead of the
    /// registry's answer.
    async fn record_contact(store: &HelmStore, host: HostId, identity: &str) {
        let row = store
            .list_hosts()
            .await
            .expect("list hosts")
            .into_iter()
            .find(|row| row.id == host)
            .expect("host row");
        let outcome = store
            .record_first_contact(host, &DialedAs::of(&row), identity)
            .await
            .expect("record first contact");
        assert_eq!(
            outcome,
            FirstContactOutcome::Recorded,
            "fixtures seed identities on rows that have none yet"
        );
    }

    /// One host's live connection, from the atomic status read — the
    /// client half of [`ConnectionManager::status`], for assertions that
    /// only care about that half.
    fn status_client(manager: &ConnectionManager, host: HostId) -> Option<Arc<SupervisorClient>> {
        manager.status(host).and_then(|status| status.client)
    }

    /// A host's cached session ids, in wire order — the terse form of
    /// "exactly these sessions, in this order".
    async fn cached_ids(store: &HelmStore, host: HostId) -> Vec<String> {
        store
            .cached_sessions(host)
            .await
            .expect("cached sessions")
            .into_iter()
            .map(|info| info.id)
            .collect()
    }

    /// One host's recorded identity, straight from the registry — the
    /// independent check that a state machine decision did (or did not)
    /// reach durable storage.
    async fn recorded_identity(store: &HelmStore, host: HostId) -> Option<String> {
        store
            .list_hosts()
            .await
            .expect("list hosts")
            .into_iter()
            .find(|row| row.id == host)
            .expect("host row")
            .host_identity
    }

    /// Attempt timestamps as whole seconds, for readable assertions
    /// against the ladder. Exact rather than approximate: on tokio's
    /// virtual clock a sleep expires at precisely its deadline, so a
    /// rounding tolerance here would only hide a real drift.
    fn seconds(attempts: &[Duration]) -> Vec<u64> {
        attempts.iter().map(|d| d.as_secs()).collect()
    }

    /// A late rename on an identity-less host must update the title and
    /// keep the refusal that makes Delete ask. A provisional listing clears
    /// the refusal even on the same connection. Across a disconnect the
    /// manager must forget the entire row before it sees another listing.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_late_rename_preserves_identity_less_status_loss_until_a_provisional_listing() {
        let refused = SessionInfo {
            status: SessionStatus::Unknown,
            unknown_authoritative: true,
            ..session("s1", 100)
        };
        let fixture = fixture(Cadence::default(), {
            let refused = refused.clone();
            |store, transport| async move {
                let host = store
                    .add_ssh_host("refused.example", None, None)
                    .await
                    .unwrap();
                transport.set_script(
                    host,
                    Script {
                        identity: None,
                        sessions: vec![refused],
                        ..Script::default()
                    },
                );
            }
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let manager = &fixture.manager;
        let listed = |count| {
            manager.wait_for_state(host, move |state| {
                matches!(state, HostState::Connected {
                    identity: None,
                    last_refresh: RefreshHealth::Ok { sessions },
                    ..
                } if *sessions == count)
            })
        };
        listed(1).await.expect("initial listing");
        let status = || manager.status(host).unwrap();
        let live = || status().live_sessions.expect("served from memory");
        assert_eq!(live().as_slice(), std::slice::from_ref(&refused));
        let claim = SessionClaim {
            host,
            is_session_owned: false,
            entry_uuid: status().entry_uuid,
            incarnation: status().incarnation,
            identity: None,
        };

        // Recording the provisional reply wakes a refresh. Hold its answer
        // until the test has seen the rename on its own. The extra session
        // distinguishes that refresh's publication from the initial one.
        let rename = SessionInfo {
            title: "renamed".into(),
            unknown_authoritative: false,
            ..refused.clone()
        };
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        fixture.transport.edit(host, |script| {
            script.list_gate = Some(gate.clone());
            script.sessions = vec![rename.clone(), session("s2", 90)];
        });
        let reply = crate::store::CachedRow::new(host, rename.clone()).unwrap();
        manager.remember_session(&claim, &reply).await.unwrap();
        let renamed = &live()[0];
        assert_eq!(renamed.title, "renamed");
        assert_eq!(renamed.status, SessionStatus::Unknown);
        assert!(renamed.unknown_authoritative);

        gate.add_permits(1);
        listed(2).await.expect("same-connection listing");
        assert_eq!(status().incarnation, claim.incarnation);
        assert_eq!(live()[0], rename);

        // Disconnect with a marked row again, so the test checks both
        // boundaries independently.
        let reply = crate::store::CachedRow::new(host, refused).unwrap();
        manager.remember_session(&claim, &reply).await.unwrap();
        assert!(live()[0].unknown_authoritative);
        fixture
            .transport
            .edit(host, |script| script.reachable = false);
        fixture.transport.kill_connections();
        manager
            .wait_for_state(host, |state| !state.is_connected())
            .await
            .expect("disconnected");
        assert!(status().live_sessions.is_none());

        fixture.transport.edit(host, |script| {
            script.reachable = true;
            script.list_gate = None;
            script.sessions = vec![rename.clone()];
        });
        assert!(manager.retry_now(host).await.unwrap());
        listed(1).await.expect("first listing after reconnect");
        assert_ne!(status().incarnation, claim.incarnation);
        assert_eq!(live().as_slice(), &[rename]);
    }

    /// The IN-MEMORY cache applies the same monotonic timestamp merges the
    /// durable one does: a mutation reply may push activity and work-start
    /// keys forward, never back, and zero from an old sender never wins.
    ///
    /// Both halves of [`merge_cached_session`] have a call site, and a
    /// helper is only shared as long as both keep calling it. The durable
    /// path's copy of this property is pinned in `store`; this is the
    /// identity-less path, which is not a niche configuration — it is
    /// every supervisor too old to report an identity, and it is the one
    /// with no `session_cache` row anywhere to correct a bad value from.
    ///
    /// The stale reply is the ordinary case rather than a contrived one: a
    /// refresh drain and a create/rename/restart reply both write this
    /// list, nothing orders them, and a reply only ever echoes whatever
    /// the supervisor's entry held when it was built.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_in_memory_reply_never_walks_recency_keys_backwards() {
        let listed = SessionInfo {
            last_activity_at: 900,
            last_work_started_at: 900_000,
            ..session("s-1", 100)
        };
        let fixture = fixture(Cadence::default(), {
            let listed = listed.clone();
            |store, transport| async move {
                let host = store
                    .add_ssh_host("memoryless.example", None, None)
                    .await
                    .unwrap();
                // No identity anywhere: the row has never recorded one and
                // the peer reports none, so this host serves from memory
                // and writes no `session_cache` row at all.
                transport.set_script(
                    host,
                    Script {
                        identity: None,
                        sessions: vec![listed],
                        ..Script::default()
                    },
                );
            }
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        identity: None,
                        last_refresh: RefreshHealth::Ok { sessions: 1 },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        let claim = SessionClaim {
            host,
            is_session_owned: false,
            entry_uuid: fixture.manager.status(host).expect("connected").entry_uuid,
            incarnation: fixture.manager.status(host).expect("connected").incarnation,
            identity: None,
        };
        let cached_stamps = |fixture: &Fixture| {
            let info = &fixture
                .manager
                .status(host)
                .expect("connected")
                .live_sessions
                .expect("an identity-less host serves its list from memory")[0];
            (info.last_activity_at, info.last_work_started_at)
        };
        assert_eq!(
            cached_stamps(&fixture),
            (900, 900_000),
            "what the drain committed"
        );

        for (label, activity, work_start, expected) in [
            (
                "a reply built before the drain landed",
                500,
                500_000,
                (900, 900_000),
            ),
            (
                "a reply from a sender that predates the fields",
                0,
                0,
                (900, 900_000),
            ),
            (
                "genuinely newer observations",
                1_500,
                1_500_000,
                (1_500, 1_500_000),
            ),
        ] {
            fixture
                .manager
                .remember_session(
                    &claim,
                    &crate::store::CachedRow::new(
                        claim.host,
                        (SessionInfo {
                            last_activity_at: activity,
                            last_work_started_at: work_start,
                            ..listed.clone()
                        })
                        .clone(),
                    )
                    .unwrap(),
                )
                .await
                .expect("record the reply");
            assert_eq!(cached_stamps(&fixture), expected, "{label}");
        }
    }

    /// Identity-less mutation seeds enforce the same session-id boundary as
    /// refresh drains and the durable cache.
    ///
    /// This is the only seed path that bypasses `HelmStore`: accepting an
    /// overlong id here would publish a session no later request can name.
    /// The boundary-sized id proves the local check does not narrow the
    /// protocol contract by one byte.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_in_memory_seed_refuses_an_unaddressable_session_id() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("memory-id-bound.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: None,
                    sessions: vec![session("listed", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let initial_refresh = tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        identity: None,
                        last_refresh: RefreshHealth::Ok { sessions: 1 },
                        ..
                    }
                )
            }),
        )
        .await;
        assert!(
            matches!(initial_refresh, Ok(Some(_))),
            "the fixture must finish its identity-less refresh before seeding; status={:?}",
            fixture.manager.state(host)
        );
        assert!(
            fixture
                .manager
                .status(host)
                .and_then(|status| status.live_sessions)
                .is_some_and(|sessions| sessions.iter().any(|entry| entry.id == "listed")),
            "the completed refresh must publish the listed identity-less session"
        );
        let claim = SessionClaim {
            host,
            is_session_owned: false,
            entry_uuid: fixture.manager.status(host).expect("connected").entry_uuid,
            incarnation: fixture.manager.status(host).expect("connected").incarnation,
            identity: None,
        };
        let boundary_id = "b".repeat(MAX_SESSION_ID_BYTES);
        fixture
            .manager
            .remember_session(
                &claim,
                &crate::store::CachedRow::new(claim.host, (session(&boundary_id, 200)).clone())
                    .unwrap(),
            )
            .await
            .expect("the helm-sized id remains addressable");

        let overlong_id = "x".repeat(MAX_SESSION_ID_BYTES + 1);
        crate::store::CachedRow::new(claim.host, session(&overlong_id, 300))
            .expect_err("an id no request can carry cannot become an admitted memory seed");
        let live = fixture
            .manager
            .status(host)
            .expect("connected")
            .live_sessions
            .expect("the identity-less host serves its list from memory");
        assert!(
            live.iter().any(|entry| entry.id == boundary_id),
            "the accepted boundary-sized seed remains routable"
        );
        assert!(
            !live.iter().any(|entry| entry.id == overlong_id),
            "the refused id must never be published as a route"
        );
    }

    /// The in-memory twin of the store's seed eviction: an identity-less
    /// host's actor cache at the cap takes a create seed by EVICTING its
    /// oldest row, keeps the new session listed, and publishes
    /// `list_truncated`.
    ///
    /// This is the F5 path's own storage: a host with no identity writes no
    /// `session_cache` row, so the durable eviction test cannot cover it —
    /// a refusal here (the old behavior) would leave a session the caller
    /// was just told exists unroutable until the next refresh, on exactly
    /// the host whose list vanishes with its connection.
    ///
    /// The seed ties the oldest existing row but sorts after it by id. That
    /// is the case where selecting from the whole post-insert list evicts
    /// the new row instead of the eligible old one.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_in_memory_seed_past_the_cap_evicts_the_oldest_row_and_flags_the_cut() {
        let full: Vec<SessionInfo> = (0..farhelm_proto::LIST_SESSIONS_CAP)
            .map(|n| session(&format!("s-{n:04}"), 1_000 + n as i64))
            .collect();
        let fixture = fixture(Cadence::default(), {
            let full = full.clone();
            |store, transport| async move {
                let host = store
                    .add_ssh_host("memoryfull.example", None, None)
                    .await
                    .unwrap();
                // No identity anywhere: this host serves from the actor's
                // memory, which is the slice under test.
                transport.set_script(
                    host,
                    Script {
                        identity: None,
                        sessions: full,
                        ..Script::default()
                    },
                );
            }
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        identity: None,
                        last_refresh: RefreshHealth::Ok {
                            sessions: farhelm_proto::LIST_SESSIONS_CAP
                        },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        let status = fixture.manager.status(host).expect("connected");
        assert!(!status.list_truncated, "a full-cap drain is not a cut");
        let claim = SessionClaim {
            host,
            is_session_owned: status.is_session_owned,
            entry_uuid: status.entry_uuid.clone(),
            incarnation: status.incarnation,
            identity: None,
        };

        fixture
            .manager
            .remember_session(
                &claim,
                &crate::store::CachedRow::new(claim.host, (session("z-fresh", 1_000)).clone())
                    .unwrap(),
            )
            .await
            .expect("the seed must land, not be refused at the cap");

        let after = fixture.manager.status(host).expect("connected");
        let live = after
            .live_sessions
            .expect("an identity-less host serves its list from memory");
        assert_eq!(live.len(), farhelm_proto::LIST_SESSIONS_CAP);
        assert!(
            live.iter().any(|s| s.id == "z-fresh"),
            "the tied new session must be listed and routable"
        );
        assert!(
            !live.iter().any(|s| s.id == "s-0000"),
            "the oldest row is the one evicted"
        );
        assert!(
            after.list_truncated,
            "the eviction is published as a cut: the list no longer holds everything known"
        );
    }

    // ---- Cadences ---------------------------------------------------

    /// The whole point of the active-retry ladder: a host that is down
    /// must be dialed on PLAN_M6.md item 4's exact schedule — immediately,
    /// then at 1, 2, 4, 8, 15 and 30 second intervals, about a minute in
    /// total — and must then fall back to a steady forty-five-second
    /// re-probe forever, never to a give-up and never to another full
    /// ladder.
    ///
    /// The last clause is the regression this test exists for. Re-running
    /// the ladder on every re-probe (the shape the code has if `run`'s
    /// `active` flag is dropped) still reaches `Unreachable` and still
    /// recovers, so a state-only assertion passes — while the host is
    /// actually being dialed every few seconds forever, which is exactly
    /// the hammering the bounded-then-periodic contract exists to prevent.
    /// Only the dial TIMES catch it.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn active_retries_follow_the_ladder_then_settle_into_reprobing() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("down.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
            // The local row is never dialed in this test; leave it down
            // too so it cannot interleave a connection.
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        // Seven dials: the immediate one plus the six ladder steps.
        let active = fixture.transport.wait_for_attempts(host, 7).await;
        assert_eq!(
            seconds(&active),
            vec![0, 1, 3, 7, 15, 30, 60],
            "the active window must be the immediate attempt plus CONNECT_BACKOFF's six steps"
        );

        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        assert!(
            matches!(
                state,
                HostState::Unreachable {
                    cause: UnreachableCause::TransportFailure,
                    ..
                }
            ),
            "a down ssh host is a plain transport failure, not the local-supervisor case: {state:?}"
        );

        // Two more re-probes, each exactly one dial, forty-five seconds
        // apart — not a fresh ladder.
        let reprobing = fixture.transport.wait_for_attempts(host, 9).await;
        assert_eq!(
            seconds(&reprobing),
            vec![0, 1, 3, 7, 15, 30, 60, 105, 150],
            "re-probes must be single attempts on the 45s cadence, never repeated ladders"
        );
    }

    /// A retry can reset progress or ask a question before the next failure.
    /// Keep the previous refusal until the dial settles, but never carry its
    /// output over to another destination. A silent hello holds the retry
    /// open so a subsequent failure cannot masquerade as retention.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn sign_in_evidence_survives_a_fresh_ladder_but_not_a_retarget() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("before.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sign_in_needed: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let manager = &fixture.manager;
        let snapshot = || {
            manager
                .snapshots()
                .into_iter()
                .find(|row| row.id == host)
                .unwrap()
        };
        wait_for_exact_state(manager, host, HostState::SignInNeeded).await;
        let first = snapshot();
        assert!(
            first
                .connection_failure
                .as_ref()
                .unwrap()
                .detail
                .contains("private sign-in evidence")
        );
        assert!(!format!("{first:?}").contains("private sign-in evidence"));
        assert_eq!(
            first.connection_failure.as_ref().unwrap().sign_in_outcome,
            Some(farhelm_proto::ui_channel::SignInOutcome::Rejected)
        );
        fixture
            .transport
            .edit(host, |script| script.sign_in_error = "replacement evidence");
        let mut publications = status_receiver(manager, host);
        assert!(manager.retry_now(host).await.unwrap());
        tokio::time::timeout(
            Duration::from_secs(60),
            publications.wait_for(|status| {
                status
                    .connection_failure
                    .as_ref()
                    .is_some_and(|detail| detail.detail.contains("replacement evidence"))
            }),
        )
        .await
        .unwrap()
        .unwrap();
        let replacement = snapshot();
        assert_eq!(first.state, replacement.state);
        assert_ne!(first.connection_failure, replacement.connection_failure);

        fixture.transport.edit(host, |script| {
            script.sign_in_needed = false;
            script.silent_hello = true;
        });
        manager
            .retry_now_with_fresh_window(host)
            .await
            .unwrap()
            .unwrap();
        fixture.transport.wait_for_attempts(host, 1).await;
        let retry = snapshot();
        assert!(matches!(
            retry.state,
            HostState::Connecting {
                last_error: None,
                ..
            }
        ));
        assert_eq!(retry.connection_failure, replacement.connection_failure);
        fixture
            .store
            .update_ssh_destination(host, "after.example")
            .await
            .unwrap();
        manager.sync_registry().await.unwrap();
        let edited = snapshot();
        assert_eq!(edited.destination.as_deref(), Some("after.example"));
        assert!(edited.connection_failure.is_none());
    }

    /// A host that comes back while it is being re-probed must reconnect
    /// on its own, with no user action — R-HJNNB's "a host that comes back
    /// overnight reappears without user action", pinned at the cadence it
    /// promises. Its previous failure must disappear on the same publication
    /// that makes the connection usable.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_returning_host_reconnects_on_the_reprobe_cadence() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("flaky.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        let published = status_receiver(&fixture.manager, host);
        assert!(published.borrow().connection_failure.is_some());
        fixture
            .transport
            .edit(host, |script| script.reachable = true);

        let state = fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        let HostState::Connected { identity, .. } = state else {
            unreachable!("filtered on is_connected");
        };
        assert_eq!(identity.as_deref(), Some("identity-a"));
        assert!(published.borrow().connection_failure.is_none());
        // The recovery rode the next scheduled probe, not a new ladder:
        // the eighth dial is the first one after the active window.
        assert_eq!(seconds(&fixture.transport.attempts(host))[7], 105);
    }

    /// A connection that was UP and is lost gets a fresh active window
    /// rather than being made to wait out a re-probe.
    ///
    /// This is the asymmetry `run`'s `active` flag encodes, and it matters
    /// for the most common real failure there is: a supervisor restarted
    /// by hand is back within a second or two, and forty-five seconds of
    /// visible downtime for it would be a papercut of the manager's own
    /// making.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_lost_connection_re_enters_the_active_window_immediately() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("blip.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        assert_eq!(seconds(&fixture.transport.attempts(host)), vec![0]);

        // Take the peer away, but let the next dial succeed: the point is
        // WHEN the redial happens, not that it fails.
        fixture.transport.kill_connections();

        let attempts = fixture.transport.wait_for_attempts(host, 2).await;
        assert_eq!(
            seconds(&attempts),
            vec![0, 0],
            "a redial after a loss must be immediate, not a re-probe away"
        );
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
    }

    /// A dial that CONNECTS and then says nothing must cost one attempt,
    /// not the whole window.
    ///
    /// Without a per-attempt deadline this is the worst of the failure
    /// modes: the transport succeeds, so nothing errors, and the actor
    /// parks inside a single attempt forever — no ladder, no re-probe, no
    /// unreachable state, and a host that reads as "connecting" until the
    /// helm restarts. SSH pipe acceptance is not remote progress, so both live
    /// and failed state stay honest about an older remote. Each attempt
    /// must expire after exactly [`CONNECT_ATTEMPT_TIMEOUT`] and the ladder
    /// must then step as usual, so the dials land at the deadline plus each
    /// backoff rather than at the backoffs alone.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_peer_that_accepts_and_never_says_hello_still_advances_the_ladder() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("mute.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    silent_hello: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 0,
                        stage: ConnectionStage::ConnectingToHost,
                        ..
                    }
                )
            })
            .await
            .expect("fixture premise: the first SSH attempt is running");
        assert_eq!(fixture.transport.attempts(host).len(), 1);

        let attempts = fixture.transport.wait_for_attempts(host, 7).await;
        assert_eq!(
            seconds(&attempts),
            vec![0, 21, 43, 67, 95, 130, 180],
            "each attempt must expire at the 20s deadline and the ladder step from there"
        );
        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::Unreachable { last_error, .. }
                if last_error.contains("did not complete")
                    && last_error.contains("connecting or logging in")
                    && last_error.contains("too old to report its progress")
                    && !last_error.contains("supervisor accepted")),
            "an SSH pipe with no remote progress must not prove a supervisor connection: {state:?}"
        );
    }

    /// Local socket acceptance is enough to name a silent hello exactly, unlike
    /// spawning SSH. The timeout must retain that boundary after cancelling the
    /// handshake, while the retry waits with no stale in-flight stage attached.
    /// Once the ladder is spent, a silent background probe must retain the outage
    /// state rather than publishing its own Connecting stages.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_silent_local_supervisor_reports_hello_then_waits_to_retry() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            transport.set_script(
                local_id(&store).await,
                Script {
                    silent_hello: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = local_id(&fixture.store).await;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 0,
                        stage: ConnectionStage::WaitingForHello,
                        ..
                    }
                )
            })
            .await
            .expect("fixture premise: the local socket accepted the first attempt");
        assert_eq!(fixture.transport.attempts(host).len(), 1);
        assert!(
            fixture.transport.closures.borrow().is_empty(),
            "the silent peer must still own its open socket"
        );

        // This observation window is inside the known live attempt, not a readiness
        // delay. A silent peer must not cause periodic stage publications.
        let revision = fixture.manager.events().revision();
        tokio::time::advance(Duration::from_secs(1)).await;
        assert_eq!(fixture.manager.events().revision(), revision);
        tokio::time::advance(CONNECT_ATTEMPT_TIMEOUT - Duration::from_secs(1)).await;
        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        attempt: 1,
                        stage: ConnectionStage::WaitingToConnect,
                        last_error: Some(_),
                    }
                )
            })
            .await
            .expect("the timed-out local attempt enters the unchanged backoff");
        assert!(
            matches!(&state, HostState::Connecting { last_error: Some(error), .. }
            if error.contains("supervisor accepted the connection")
                && error.contains("did not finish answering the hello")
                && !error.contains("too old")),
            "the failure must retain positive local evidence: {state:?}"
        );
        let attempts = fixture.transport.wait_for_attempts(host, 7).await;
        assert_eq!(seconds(&attempts), vec![0, 21, 43, 67, 95, 130, 180]);

        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("the active retry window must finish");
        fixture.transport.wait_for_attempts(host, 8).await;
        assert!(
            matches!(
                fixture.manager.status(host).unwrap().state,
                HostState::Unreachable { .. }
            ),
            "a background probe waiting for hello must leave the persistent outage state alone"
        );
    }

    // ---- Version skew ------------------------------------------------

    /// A successful sign-in can reach a supervisor that refuses our protocol.
    /// The host becomes eligible for a fresh automatic update even though
    /// signing in did not provide a usable supervisor client. Skew must
    /// supersede the previous failure even without a live connection.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn signing_in_to_an_older_host_establishes_a_new_incarnation() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store.add_ssh_host("old.example", None, None).await.unwrap();
            transport.set_script(
                host,
                Script {
                    sign_in_needed: true,
                    protocol: PROTOCOL_VERSION - 1,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let mut publications = status_receiver(&fixture.manager, host);
        let stopped = publications
            .wait_for(|status| matches!(status.state, HostState::SignInNeeded))
            .await
            .expect("the attempted sign-in must stop before dialing")
            .clone();
        assert!(fixture.transport.attempts(host).is_empty());
        assert!(stopped.connection_failure.is_some());
        let revision = fixture.manager.events().revision();

        fixture
            .transport
            .edit(host, |script| script.sign_in_needed = false);
        assert!(fixture.manager.retry_now(host).await.unwrap());
        let skewed = publications
            .wait_for(|status| matches!(status.state, HostState::VersionSkew { .. }))
            .await
            .expect("the successful sign-in reaches a supervisor that needs an update")
            .clone();
        assert_eq!(fixture.transport.attempts(host).len(), 1);
        assert!(skewed.client.is_none());
        assert!(skewed.connection_failure.is_none());
        assert!(skewed.incarnation > stopped.incarnation);
        assert!(fixture.manager.events().revision() > revision);
    }

    // ---- The sign-in freeze across a helm restart (R-K0SBY, R-MX1T3) ----

    /// A transport for the restart tests below, which must tell a restored freeze from a fresh
    /// dial that asked again: both end in `SignInNeeded`, so the scripted transport's dial log
    /// (which sees only batch dials after a sign-in) cannot separate them. Counts every
    /// sign-in of `host` with the destination it went to, and asks (stops the attempt) while
    /// `asks` is set. Every batch dial fails, since nothing here needs a connected host: a
    /// sign-in that ran is the evidence.
    struct SignInCounter {
        host: HostId,
        asks: std::sync::atomic::AtomicBool,
        sign_ins: watch::Sender<Vec<Option<String>>>,
    }

    impl SignInCounter {
        fn new(host: HostId, asks: bool) -> Arc<SignInCounter> {
            Arc::new(SignInCounter {
                host,
                asks: std::sync::atomic::AtomicBool::new(asks),
                sign_ins: watch::Sender::new(Vec::new()),
            })
        }

        fn sign_ins(&self) -> usize {
            self.sign_ins.borrow().len()
        }

        /// The destination of the latest sign-in, if any happened.
        fn last_destination(&self) -> Option<String> {
            self.sign_ins.borrow().last().cloned().flatten()
        }

        /// Wait for the `n`th sign-in, bounded so a regression fails instead of hanging.
        async fn wait_for_sign_ins(&self, n: usize) {
            let mut rx = self.sign_ins.subscribe();
            tokio::time::timeout(Duration::from_secs(600), rx.wait_for(|log| log.len() >= n))
                .await
                .expect("the host is signed in to")
                .expect("the counter is alive");
        }
    }

    impl HostTransport for SignInCounter {
        fn sign_in<'a>(
            &'a self,
            row: &'a HostRow,
            _timeout: Duration,
            _startup: bool,
            _question: &'a mut (dyn FnMut(bool) + Send),
        ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
            let result = if row.id != self.host {
                Ok(())
            } else {
                self.sign_ins
                    .send_modify(|log| log.push(row.destination.clone()));
                if self.asks.load(Ordering::SeqCst) {
                    Err(crate::ssh_sign_in::SignInNeeded.into())
                } else {
                    Ok(())
                }
            };
            Box::pin(std::future::ready(result))
        }

        fn connect<'a>(
            &'a self,
            _row: &'a HostRow,
        ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>
        {
            Box::pin(std::future::ready(Err(anyhow::anyhow!(
                "the fixture serves no supervisor"
            ))))
        }
    }

    /// Let `window` of paused-clock time pass in which a wrong dial would happen and be counted, before the caller
    /// asserts that none did.
    ///
    /// An actor's timed attempt first reads its row on a blocking thread and dials after that. Moving the clock with
    /// `advance` and yielding once looks before the read is back, so it finds no dial whether or not one is on its way.
    /// A paused clock moves by itself only when every task waits, and not while a blocking read runs, so this sleep
    /// ends after every attempt that was due before the window's end has dialed. Give it at least two of the intervals
    /// that a wrong attempt would run on. Only for tests with a paused clock.
    async fn observe_dials_for(window: Duration) {
        // sleep-ok: an observation window on the paused clock, in which no dial may happen
        tokio::time::sleep(window).await;
    }

    /// Wait until the store's copy of `host`'s sign-in freeze reads `frozen`. The actor writes
    /// it right after publishing the state, with nothing observable in between, so this polls
    /// the row on a bounded budget.
    async fn wait_for_persisted_freeze(store: &HelmStore, host: HostId, frozen: bool) {
        tokio::time::timeout(Duration::from_secs(600), async {
            loop {
                let rows = store.list_hosts().await.expect("read the registry");
                if rows
                    .iter()
                    .any(|row| row.id == host && row.sign_in_needed == frozen)
                {
                    return;
                }
                // sleep-ok: polling pace behind the store's row, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("the persisted freeze never read {frozen}"));
    }

    /// Wait for `host` to reach `state`, bounded so a regression fails instead of hanging.
    async fn wait_for_exact_state(manager: &ConnectionManager, host: HostId, state: HostState) {
        tokio::time::timeout(
            Duration::from_secs(600),
            manager.wait_for_state(host, |current| *current == state),
        )
        .await
        .unwrap_or_else(|_| panic!("{host} never reached {state:?}"))
        .expect("the actor is running");
    }

    /// Start a manager over `store` and `transport`, the way a helm start does.
    async fn start_manager(
        store: &HelmStore,
        transport: &Arc<SignInCounter>,
    ) -> Arc<ConnectionManager> {
        ConnectionManager::start(
            store.clone(),
            Arc::clone(transport) as Arc<dyn HostTransport>,
            Cadence::default(),
        )
        .await
        .expect("start the manager")
    }

    /// The bug this pins: the freeze lived only in the running actor, so every helm start tried
    /// a host whose sign-in the user had cancelled, and asked again (R-K0SBY: a cancelled
    /// sign-in must not ask again at every launch). Specified: a host whose attempt stopped on a
    /// question has its freeze persisted; a new manager over the same store shows it as
    /// Sign-in needed without signing in, and stays that way past several re-probe intervals
    /// (R-Y54PP: no timer re-probes it). Only the freeze survives. The
    /// diagnostic disappears on restart and Retry lifts the freeze.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_restarted_helm_keeps_a_frozen_sign_in_waiting_for_retry() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = store
            .add_ssh_host("asks.example", None, None)
            .await
            .unwrap();

        let before = SignInCounter::new(host, true);
        let first = start_manager(&store, &before).await;
        wait_for_exact_state(&first, host, HostState::SignInNeeded).await;
        assert!(
            status_receiver(&first, host)
                .borrow()
                .connection_failure
                .is_some()
        );
        assert_eq!(before.sign_ins(), 1, "premise: exactly one sign-in asked");
        wait_for_persisted_freeze(&store, host, true).await;
        first.shutdown_and_wait().await;

        // The question would still be asked if the restarted helm signed in at all.
        let after = SignInCounter::new(host, true);
        let restarted = start_manager(&store, &after).await;
        wait_for_exact_state(&restarted, host, HostState::SignInNeeded).await;
        assert!(
            status_receiver(&restarted, host)
                .borrow()
                .connection_failure
                .is_none()
        );
        assert_eq!(
            after.sign_ins(),
            0,
            "the freeze was restored, not asked again"
        );
        // sleep-ok: an observation window, several re-probe intervals long, in which no sign-in may happen
        tokio::time::sleep(REPROBE_INTERVAL * 4).await;
        assert_eq!(after.sign_ins(), 0, "no timer lifts the restored freeze");
        assert_eq!(restarted.state(host), Some(HostState::SignInNeeded));

        after.asks.store(false, Ordering::SeqCst);
        assert!(restarted.retry_now(host).await.unwrap());
        after.wait_for_sign_ins(1).await;
        wait_for_persisted_freeze(&store, host, false).await;
        restarted.shutdown_and_wait().await;
    }

    /// The other way out of the freeze (R-SKZ9H): editing the host's connection settings starts
    /// another attempt, and that must hold for a freeze a restarted helm restored as much as for
    /// one the running actor holds. Specified: with a persisted freeze restored at start, a
    /// destination edit applied through the registry sync signs in to the new destination and
    /// leaves the row unfrozen. That the edit's own write clears the column, even with no actor
    /// to lift it, is pinned by the store's
    /// `a_persisted_sign_in_freeze_survives_reopen_and_lifts_on_retry_or_edit`.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_edit_lifts_a_restored_sign_in_freeze() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = store
            .add_ssh_host("asks.example", None, None)
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert!(
            store
                .set_sign_in_needed(host, &DialedAs::of(&row))
                .await
                .unwrap()
        );

        let transport = SignInCounter::new(host, false);
        let manager = start_manager(&store, &transport).await;
        wait_for_exact_state(&manager, host, HostState::SignInNeeded).await;
        assert_eq!(transport.sign_ins(), 0, "premise: the freeze was restored");

        store
            .update_ssh_destination(host, "fixed.example")
            .await
            .unwrap();
        manager.sync_registry().await.unwrap();
        transport.wait_for_sign_ins(1).await;
        assert_eq!(
            transport.last_destination().as_deref(),
            Some("fixed.example"),
            "the attempt the edit started went to the edited destination"
        );
        wait_for_persisted_freeze(&store, host, false).await;
        manager.shutdown_and_wait().await;
    }

    /// The bug this pins (R-K0SBY: a host waiting at Sign-in needed is not tried, and does not
    /// ask again, until the user presses Sign in or edits its connection settings): a hold
    /// woke the freeze's wait like a retry, which lifted the persisted freeze before the held
    /// operation had changed anything. Toggling Tailscale holds the host before it writes the
    /// new setting, so a write that then failed released the hold onto an unchanged host, which
    /// was dialed at once and asked to sign in again, and a helm restart no longer remembered
    /// the freeze. Specified: a hold and a release with no settings change in between leave
    /// the freeze persisted throughout, bring the host back to Sign-in needed without signing
    /// in, keep it there past several re-probe intervals, and leave Retry as the way out.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_hold_released_without_an_edit_keeps_the_sign_in_freeze() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = store
            .add_ssh_host("asks.example", None, None)
            .await
            .unwrap();
        let transport = SignInCounter::new(host, true);
        let manager = start_manager(&store, &transport).await;
        wait_for_exact_state(&manager, host, HostState::SignInNeeded).await;
        wait_for_persisted_freeze(&store, host, true).await;
        assert_eq!(
            transport.sign_ins(),
            1,
            "premise: exactly one sign-in asked"
        );

        let connecting = HostState::Connecting {
            attempt: 0,
            stage: ConnectionStage::WaitingToConnect,
            last_error: None,
        };
        assert!(manager.hold_connection(host, connecting).await);
        // Parked means the actor has left the freeze's wait and done whatever it does with the
        // persisted copy. `hold_connection` returns after a bounded wait either way.
        assert!(
            status_receiver(&manager, host).borrow().parked.is_some(),
            "premise: the actor parked under the hold"
        );
        assert!(
            store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host && row.sign_in_needed),
            "the hold lifted the persisted freeze"
        );

        manager.release_hold(host, true);
        wait_for_exact_state(&manager, host, HostState::SignInNeeded).await;
        assert_eq!(
            transport.sign_ins(),
            1,
            "the unchanged host was signed in to after the release"
        );
        // sleep-ok: an observation window, several re-probe intervals long, in which no sign-in may happen
        tokio::time::sleep(REPROBE_INTERVAL * 4).await;
        assert_eq!(transport.sign_ins(), 1, "no timer lifts the kept freeze");
        assert_eq!(manager.state(host), Some(HostState::SignInNeeded));
        wait_for_persisted_freeze(&store, host, true).await;

        assert!(manager.retry_now(host).await.unwrap());
        transport.wait_for_sign_ins(2).await;
        manager.shutdown_and_wait().await;
    }

    /// A Sign in pressed while a hold has the host parked still ends its "Sign-in needed" wait
    /// once the hold is released (R-K0SBY: the wait lasts until the user presses Sign in).
    ///
    /// Why it matters: keeping the freeze through a hold (the test above) means the pass after
    /// the release restores it from the row, and the parked actor takes in any nudge without
    /// acting on it. A press during the seconds a Tailscale toggle holds the host would then be
    /// answered 200 and leave the host waiting as if nobody had pressed. Specified: the press
    /// during the hold lifts the persisted freeze at once, and the release dials the host,
    /// which asks to sign in again (the fixture's peer always asks).
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_sign_in_pressed_during_a_hold_counts_after_the_release() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = store
            .add_ssh_host("asks.example", None, None)
            .await
            .unwrap();
        let transport = SignInCounter::new(host, true);
        let manager = start_manager(&store, &transport).await;
        wait_for_exact_state(&manager, host, HostState::SignInNeeded).await;
        wait_for_persisted_freeze(&store, host, true).await;
        assert_eq!(
            transport.sign_ins(),
            1,
            "premise: exactly one sign-in asked"
        );

        let connecting = HostState::Connecting {
            attempt: 0,
            stage: ConnectionStage::WaitingToConnect,
            last_error: None,
        };
        assert!(manager.hold_connection(host, connecting).await);
        assert!(
            status_receiver(&manager, host).borrow().parked.is_some(),
            "premise: the actor parked under the hold"
        );
        // Without this, a hold that lifted the freeze itself (the bug the
        // test above pins) would pass the rest of this test unnoticed.
        assert!(
            store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host && row.sign_in_needed),
            "premise: the hold left the persisted freeze in place"
        );

        assert!(manager.retry_now(host).await.unwrap());
        wait_for_persisted_freeze(&store, host, false).await;
        // The parked actor must take in the press without dialing, over several re-probe intervals.
        // sleep-ok: an observation window in which no sign-in may happen
        tokio::time::sleep(REPROBE_INTERVAL * 4).await;
        assert_eq!(
            transport.sign_ins(),
            1,
            "nothing dials while the host is held"
        );
        assert!(
            status_receiver(&manager, host).borrow().parked.is_some(),
            "the press did not end the hold's park"
        );

        manager.release_hold(host, true);
        transport.wait_for_sign_ins(2).await;
        manager.shutdown_and_wait().await;
    }

    /// Start a manager whose one SSH host, `asks.example`, carries a persisted sign-in freeze,
    /// and hold its actor at the refusal gate, just before it would restore that freeze. The
    /// host's peer is down, so whatever the actor dials once released fails, and the dial ends
    /// at Unreachable: a definite end for [`record_states_until_unreachable`].
    async fn held_before_restoring_a_freeze() -> (Fixture, HostId, Arc<DuplicatePublicationGate>) {
        let (fixture, gate) = fixture_before_start(
            Cadence::default(),
            |store, transport| async move {
                let host = store
                    .add_ssh_host("asks.example", None, None)
                    .await
                    .unwrap();
                let row = store
                    .list_hosts()
                    .await
                    .unwrap()
                    .into_iter()
                    .find(|row| row.id == host)
                    .unwrap();
                assert!(
                    store
                        .set_sign_in_needed(host, &DialedAs::of(&row))
                        .await
                        .unwrap()
                );
                transport.set_script(
                    host,
                    Script {
                        reachable: false,
                        ..Script::default()
                    },
                );
            },
            |manager| install_refusal_gate(manager, "asks.example"),
        )
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        gate.reached.notified().await;
        // The refusal gate also guards the post-dial refusal sites. No dial yet means the
        // actor is held at the restore.
        assert!(
            fixture.transport.dialed_destinations(host).is_empty(),
            "premise: held before any dial, at the restored freeze"
        );
        (fixture, host, gate)
    }

    /// Clear the refusal gate, then let the actor it holds go on, so a later pass cannot stop
    /// at the same one-shot gate.
    fn release_refusal_gate(manager: &ConnectionManager, gate: &DuplicatePublicationGate) {
        *manager
            .refusal_gate
            .lock()
            .expect("refusal gate mutex poisoned") = None;
        gate.release.notify_one();
    }

    /// Record every state `host`'s actor publishes from now on, up to and including the first
    /// Unreachable.
    ///
    /// A `watch` keeps only the latest value, so this sees a state only if it runs before the
    /// next publish. On the paused current-thread runtime these tests use, it does whenever the
    /// actor awaits anything between two publishes, and the transient state these tests look
    /// for (a restored sign-in freeze) is always followed by a store write that the actor
    /// awaits before it publishes again.
    fn record_states_until_unreachable(
        manager: &ConnectionManager,
        host: HostId,
    ) -> tokio::task::JoinHandle<Vec<HostState>> {
        let mut status = status_receiver(manager, host);
        status.mark_unchanged();
        tokio::spawn(async move {
            let mut seen = Vec::new();
            while status.changed().await.is_ok() {
                let state = status.borrow_and_update().state.clone();
                let done = matches!(state, HostState::Unreachable { .. });
                seen.push(state);
                if done {
                    break;
                }
            }
            seen
        })
    }

    /// The bug this pins (R-H7FQC: a hosts list never pairs an edited destination with the old
    /// connection's state): a helm starting with a persisted sign-in freeze reads the row, the
    /// user edits the destination before the actor restores the freeze, and the actor then
    /// publishes Sign-in needed over the edited row, which the edit had already published as
    /// connecting. Specified: with the actor held just before the restore and the destination
    /// edited through the registry sync, Sign-in needed is never published after the edit, every
    /// dial goes to the edited destination, and no freeze stays in the store.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_edit_during_startup_never_shows_the_restored_freeze_on_the_new_row() {
        let (fixture, host, gate) = held_before_restoring_a_freeze().await;
        fixture
            .store
            .update_ssh_destination(host, "fixed.example")
            .await
            .unwrap();
        fixture.manager.sync_registry().await.unwrap();
        assert!(
            matches!(
                fixture.manager.state(host),
                Some(HostState::Connecting { .. })
            ),
            "premise: the edit published the new row as connecting"
        );
        let states = record_states_until_unreachable(&fixture.manager, host);
        release_refusal_gate(&fixture.manager, &gate);
        let states = tokio::time::timeout(Duration::from_secs(600), states)
            .await
            .expect("the edited destination's dial settled")
            .expect("the recorder ran");
        assert!(
            !states.contains(&HostState::SignInNeeded),
            "the restored freeze was published over the edited row: {states:?}"
        );
        let dialed = fixture.transport.dialed_destinations(host);
        assert!(
            !dialed.is_empty() && dialed.iter().all(|to| to == "fixed.example"),
            "only the edited destination is dialed: {dialed:?}"
        );
        wait_for_persisted_freeze(&fixture.store, host, false).await;
        fixture.manager.shutdown_and_wait().await;
    }

    /// The same window for the other way out of the freeze (R-K0SBY: pressing Sign in lifts
    /// it): a retry that reached the starting actor while it reloaded its row used to be
    /// answered by restoring the freeze first, so the host showed Sign-in needed again after
    /// the user had asked to sign in. Specified: with the actor held just before the restore, a
    /// retry leads to a dial of the host with Sign-in needed never published, and the persisted
    /// freeze is lifted.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_retry_during_startup_lifts_the_restored_freeze_without_showing_it() {
        let (fixture, host, gate) = held_before_restoring_a_freeze().await;
        let actor = status_receiver(&fixture.manager, host);
        assert!(fixture.manager.retry_now(host).await.unwrap());
        assert!(
            status_receiver(&fixture.manager, host).same_channel(&actor),
            "premise: the retry nudged the held actor rather than reviving a new one"
        );
        let states = record_states_until_unreachable(&fixture.manager, host);
        release_refusal_gate(&fixture.manager, &gate);
        let states = tokio::time::timeout(Duration::from_secs(600), states)
            .await
            .expect("the retried dial settled")
            .expect("the recorder ran");
        assert!(
            !states.contains(&HostState::SignInNeeded),
            "the freeze the retry lifted was shown again: {states:?}"
        );
        assert!(
            !fixture.transport.dialed_destinations(host).is_empty(),
            "the retry dialed the host"
        );
        wait_for_persisted_freeze(&fixture.store, host, false).await;
        fixture.manager.shutdown_and_wait().await;
    }

    /// The exception in the same window (R-MX1T3: provisioning cannot lift the freeze): host
    /// setup and update nudge the actor too, and only a user's retry or edit may end a freeze.
    /// Specified: with the actor held just before the restore, a provisioning nudge leaves the
    /// host at Sign-in needed, undialed through several re-probe intervals, with the freeze
    /// still persisted.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_provisioning_nudge_during_startup_keeps_the_restored_freeze() {
        let (fixture, host, gate) = held_before_restoring_a_freeze().await;
        assert!(
            fixture
                .manager
                .retry_for_provisioning(host, true)
                .await
                .unwrap()
                .is_some()
        );
        release_refusal_gate(&fixture.manager, &gate);
        wait_for_exact_state(&fixture.manager, host, HostState::SignInNeeded).await;
        // sleep-ok: an observation window, several re-probe intervals long, in which no dial may happen
        tokio::time::sleep(REPROBE_INTERVAL * 4).await;
        assert!(
            fixture.transport.dialed_destinations(host).is_empty(),
            "provisioning's nudge lifted the restored freeze"
        );
        assert_eq!(fixture.manager.state(host), Some(HostState::SignInNeeded));
        wait_for_persisted_freeze(&fixture.store, host, true).await;
        fixture.manager.shutdown_and_wait().await;
    }

    /// A hold can reach a starting actor between its park check and the restored freeze, and
    /// then takes the restore's own exits rather than the freeze's wait: its nudge reads like
    /// a retry's. It is no more a request to sign in there than in the wait (R-K0SBY). The
    /// actor held at the restore gate cannot park, so `hold_connection` returns after its
    /// bounded park wait with the hold set and its nudge pending, which is that window made
    /// deterministic. This pins the restore's pending-nudge exit; the other one, a publish
    /// dropped under a hold whose nudge has not arrived yet, takes a multi-threaded
    /// interleaving to reach. Specified: released into that state, the actor parks under the hold;
    /// after the hold is released with no settings change, the host is back at Sign-in needed,
    /// undialed through several re-probe intervals, with the freeze still persisted.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_hold_reaching_the_restored_freeze_keeps_it() {
        let (fixture, host, gate) = held_before_restoring_a_freeze().await;
        let connecting = HostState::Connecting {
            attempt: 0,
            stage: ConnectionStage::WaitingToConnect,
            last_error: None,
        };
        assert!(fixture.manager.hold_connection(host, connecting).await);
        let mut status = status_receiver(&fixture.manager, host);
        assert!(
            status.borrow().parked.is_none(),
            "premise: held at the gate, the actor could not park, so the hold's nudge is pending"
        );
        release_refusal_gate(&fixture.manager, &gate);
        tokio::time::timeout(
            Duration::from_secs(600),
            status.wait_for(|status| status.parked.is_some()),
        )
        .await
        .expect("the actor parked under the hold")
        .expect("the actor is running");
        assert!(
            fixture
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host && row.sign_in_needed),
            "the hold lifted the persisted freeze"
        );

        fixture.manager.release_hold(host, true);
        wait_for_exact_state(&fixture.manager, host, HostState::SignInNeeded).await;
        // sleep-ok: an observation window, several re-probe intervals long, in which no dial may happen
        tokio::time::sleep(REPROBE_INTERVAL * 4).await;
        assert!(
            fixture.transport.dialed_destinations(host).is_empty(),
            "the unchanged host was dialed after the release"
        );
        assert_eq!(fixture.manager.state(host), Some(HostState::SignInNeeded));
        wait_for_persisted_freeze(&fixture.store, host, true).await;
        fixture.manager.shutdown_and_wait().await;
    }

    /// The scripted peer's `owner_refusal` knob is what the ownership-race test below rests on.
    /// Specified: a peer whose hello says another helm owns it settles the host as owned
    /// elsewhere, with nothing else in the way, and the row remembers that owner for when the
    /// host can no longer say so (R-F3K7T).
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_peer_reporting_another_owner_settles_as_owned_elsewhere() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("owned.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    owner_refusal: Some(farhelm_proto::HelmOwnerRefusal {
                        tag: "ab12".into(),
                        owner_revision: "owner-1".into(),
                        connected: true,
                        last_connected_at: 42,
                    }),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let settled = tokio::time::timeout(
            Duration::from_secs(600),
            fixture
                .manager
                .wait_for_state(host, |state| !matches!(state, HostState::Connecting { .. })),
        )
        .await
        .expect("the dial settled")
        .expect("the actor is running");
        assert!(
            matches!(settled, HostState::OwnedElsewhere { .. }),
            "the owner refusal settled as {settled:?}"
        );
        assert_eq!(
            known_manager(&fixture.store, host).await,
            Some(KnownManager::Other("ab12".into()))
        );
        fixture.manager.shutdown_and_wait().await;
    }

    /// An ownership refusal hides the question from the host row. Even a notice
    /// that ends between reads must leave its completion for Attach, but only
    /// until the host changes destination.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn attach_sees_a_brief_notice_behind_an_ownership_refusal_until_retarget() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("owned.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    owner_refusal: Some(farhelm_proto::HelmOwnerRefusal {
                        tag: "ab12".into(),
                        owner_revision: "owner-1".into(),
                        connected: true,
                        last_connected_at: 42,
                    }),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let manager = &fixture.manager;
        tokio::time::timeout(
            Duration::from_secs(60),
            manager.wait_for_state(host, |state| {
                matches!(state, HostState::OwnedElsewhere { .. })
            }),
        )
        .await
        .expect("the first hello must refuse ownership")
        .unwrap();
        fixture.transport.edit(host, |script| {
            script.brief_notice = true;
            script.silent_hello = true;
        });
        let ticket = manager
            .retry_for_provisioning(host, true)
            .await
            .unwrap()
            .unwrap();
        tokio::time::timeout(
            Duration::from_secs(60),
            fixture.transport.wait_for_attempts(host, 2),
        )
        .await
        .expect("the retry must finish SSH and start its hello");
        let status = manager.status(host).unwrap();
        assert!(matches!(status.state, HostState::OwnedElsewhere { .. }));
        assert!(!ticket.includes(status.refusal_attempt));
        assert!(matches!(
            ticket.sign_in(&status),
            Some(PromptedSignIn::Finished(_))
        ));
        fixture
            .transport
            .edit(host, |script| script.brief_notice = false);
        fixture
            .store
            .update_ssh_destination(host, "new.example")
            .await
            .unwrap();
        manager.sync_registry().await.unwrap();
        assert_eq!(ticket.sign_in(&manager.status(host).unwrap()), None);
        manager.shutdown_and_wait().await;
    }

    /// Who `host`'s row says manages it.
    async fn known_manager(store: &HelmStore, host: HostId) -> Option<KnownManager> {
        let rows = store.list_hosts().await.expect("list hosts");
        rows.into_iter()
            .find(|row| row.id == host)
            .expect("host row")
            .known_manager
    }

    /// Why: automatic updates leave a host alone that another Farhelm manages, but a host on
    /// another protocol version can only say so while it answers, and only if it is new enough.
    /// Forgetting the answer would let an update at the next start lock the other Farhelm out.
    ///
    /// Specified: a version refusal that reports another owner publishes that owner, in its
    /// remedy too, and stores it. A new helm process over the same database still knows it when
    /// the host no longer reports anything. A connection makes the host this Farhelm's, and a
    /// later version refusal without a report leaves it so. An identity other than the recorded
    /// one is marked as unexpected; the recorded one and none at all are not.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_skewed_host_keeps_who_manages_it() {
        /// The next version refusal that `matching` accepts, as its known manager, its
        /// unexpected-identity mark and its remedy.
        async fn skew(
            manager: &ConnectionManager,
            host: HostId,
            matching: impl Fn(Option<&KnownManager>, bool) -> bool,
        ) -> (Option<KnownManager>, bool, String) {
            let state = tokio::time::timeout(
                Duration::from_secs(600),
                manager.wait_for_state(host, |state| {
                    matches!(state, HostState::VersionSkew { known_manager, identity_unexpected, .. }
                        if matching(known_manager.as_ref(), *identity_unexpected))
                }),
            )
            .await
            .unwrap_or_else(|_| panic!("last seen {:?}", manager.state(host)))
            .expect("the actor is running");
            let HostState::VersionSkew {
                known_manager,
                identity_unexpected,
                remediation,
                ..
            } = state
            else {
                unreachable!("filtered on VersionSkew");
            };
            (known_manager, identity_unexpected, remediation)
        }
        let other = KnownManager::Other("ab12".into());
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("kept.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "identity-a").await;
            transport.set_script(
                host,
                Script {
                    protocol: PROTOCOL_VERSION - 1,
                    owner_refusal: Some(farhelm_proto::HelmOwnerRefusal {
                        tag: "ab12".into(),
                        owner_revision: "owner-1".into(),
                        connected: true,
                        last_connected_at: 42,
                    }),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let (manager, unexpected, remedy) = skew(&fixture.manager, host, |_, _| true).await;
        assert_eq!(manager, Some(other.clone()));
        assert!(!unexpected, "it reported the recorded identity");
        assert!(remedy.contains("another Farhelm (ab12)"), "{remedy}");
        assert_eq!(
            known_manager(&fixture.store, host).await,
            Some(other.clone())
        );

        fixture.manager.shutdown_and_wait().await;
        fixture
            .transport
            .edit(host, |script| script.owner_refusal = None);
        let restarted = ConnectionManager::unstarted(
            fixture.store.clone(),
            Arc::clone(&fixture.transport) as Arc<dyn HostTransport>,
            Cadence::default(),
        );
        restarted.sync_registry().await.unwrap();
        let (manager, _, remedy) = skew(&restarted, host, |_, _| true).await;
        assert_eq!(manager, Some(other), "remembered across the restart");
        assert!(remedy.contains("another Farhelm (ab12)"), "{remedy}");

        fixture
            .transport
            .edit(host, |script| script.protocol = PROTOCOL_VERSION);
        restarted
            .wait_for_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await
            .expect("the actor is running");
        assert_eq!(
            known_manager(&fixture.store, host).await,
            Some(KnownManager::ThisFarhelm)
        );

        fixture
            .transport
            .edit(host, |script| script.protocol = PROTOCOL_VERSION - 1);
        fixture.transport.kill_connections();
        let (manager, unexpected, remedy) = skew(&restarted, host, |_, _| true).await;
        assert_eq!(manager, Some(KnownManager::ThisFarhelm));
        assert!(!unexpected);
        assert!(!remedy.contains("another Farhelm"), "{remedy}");

        fixture.transport.edit(host, |script| {
            script.identity = Some("identity-b".to_string());
        });
        skew(&restarted, host, |_, unexpected| unexpected).await;
        fixture
            .transport
            .edit(host, |script| script.identity = None);
        let (manager, _, _) = skew(&restarted, host, |_, unexpected| !unexpected).await;
        assert_eq!(manager, Some(KnownManager::ThisFarhelm));
        restarted.shutdown_and_wait().await;
    }

    /// The worse half of the same race (R-H7FQC, R-QPEP8): an ownership refusal from the old
    /// destination, published over a retargeted row, did not go away. The next pass reads a
    /// standing ownership refusal back as evidence, so when the new destination's dial failed
    /// it republished the old destination's refusal and waited with no timer (R-Y54PP), and Retry,
    /// Probe, Setup and Update stayed refused until the helm restarted or the host was edited
    /// again. Specified: with the actor held after its dial of the old destination answered
    /// "owned by another helm", a destination edit followed by a failed dial of the new
    /// destination leaves the host Unreachable, never owned elsewhere.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_retarget_overtaking_an_ownership_refusal_leaves_the_new_destination_unowned() {
        let (fixture, gate) = fixture_before_start(
            Cadence::default(),
            |store, transport| async move {
                let host = store
                    .add_ssh_host("owned.example", None, None)
                    .await
                    .unwrap();
                transport.set_script(
                    host,
                    Script {
                        owner_refusal: Some(farhelm_proto::HelmOwnerRefusal {
                            tag: "ab12".into(),
                            owner_revision: "owner-1".into(),
                            connected: true,
                            last_connected_at: 42,
                        }),
                        ..Script::default()
                    },
                );
            },
            |manager| install_refusal_gate(manager, "owned.example"),
        )
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        gate.reached.notified().await;

        // The old destination's refusal is settled and held. Take the new one down, then edit.
        fixture.transport.set_script(
            host,
            Script {
                reachable: false,
                ..Script::default()
            },
        );
        fixture
            .store
            .update_ssh_destination(host, "fresh.example")
            .await
            .unwrap();
        fixture.manager.sync_registry().await.unwrap();
        assert!(
            matches!(
                fixture.manager.state(host),
                Some(HostState::Connecting { .. })
            ),
            "premise: the edit published the new row as connecting"
        );
        release_refusal_gate(&fixture.manager, &gate);

        let settled = tokio::time::timeout(
            Duration::from_secs(600),
            fixture.manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Unreachable { .. } | HostState::OwnedElsewhere { .. }
                )
            }),
        )
        .await
        .expect("the new destination's dial settled")
        .expect("the actor is running");
        assert!(
            matches!(settled, HostState::Unreachable { .. }),
            "the new destination inherited the old one's ownership refusal: {settled:?}"
        );
        let dialed = fixture.transport.dialed_destinations(host);
        assert_eq!(dialed.first().map(String::as_str), Some("owned.example"));
        assert!(
            dialed.len() > 1 && dialed[1..].iter().all(|to| to == "fresh.example"),
            "every dial after the edit goes to the new destination: {dialed:?}"
        );
        fixture.manager.shutdown_and_wait().await;
    }

    /// Retry is how a retired entry comes back, and it is also the explicit retry the freeze
    /// waits for, so reviving an actor must not hand the replacement a freeze it then waits on
    /// for the very retry that revived it. Specified: with the host's actor retired and a
    /// persisted freeze on its row, Retry revives the actor, which dials again, and the row is
    /// left unfrozen.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn retry_reviving_a_retired_actor_lifts_the_persisted_freeze() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("revive.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    panic_on_dial: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        wait_until_retired(&fixture.manager, host).await;
        let row = fixture.store.list_hosts().await.unwrap()[1].clone();
        assert!(
            fixture
                .store
                .set_sign_in_needed(host, &DialedAs::of(&row))
                .await
                .unwrap()
        );
        let dials = fixture.transport.attempts(host).len();

        fixture
            .transport
            .edit(host, |script| script.panic_on_dial = false);
        assert!(fixture.manager.retry_now(host).await.unwrap());
        tokio::time::timeout(
            Duration::from_secs(600),
            fixture.transport.wait_for_attempts(host, dials + 1),
        )
        .await
        .expect("the revived actor dials instead of restoring the freeze");
        assert!(
            !fixture.store.list_hosts().await.unwrap()[1].sign_in_needed,
            "the retry lifted the persisted freeze"
        );
    }

    /// Wait for `host`'s actor to be published as retired, bounded.
    async fn wait_until_retired(manager: &ConnectionManager, host: HostId) {
        tokio::time::timeout(
            Duration::from_secs(600),
            manager.wait_for_state(host, |state| matches!(state, HostState::Retired { .. })),
        )
        .await
        .expect("the actor's supervisor must publish for it")
        .expect("the entry is registered");
    }

    /// A retry decides to revive a dead actor before it takes the reconcile lock, so a registry
    /// sync can respawn that actor first, from the row that still records the freeze. The
    /// respawned actor then waits in the freeze while the retry clears it from the store; if
    /// the retry were simply dropped there, nothing would dial and the store and actor would
    /// disagree. Specified: with a persisted freeze and a retired actor, a registry sync
    /// respawns an actor that restores the freeze without dialing; the revival the retry
    /// already decided on then finds that live actor, and the retry reaches it: it dials, and
    /// the row is unfrozen. The race is replayed in order by calling the revival directly.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_retry_reaches_an_actor_a_registry_sync_respawned_frozen() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("respawn.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    panic_on_dial: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        wait_until_retired(&fixture.manager, host).await;
        let row = fixture.store.list_hosts().await.unwrap()[1].clone();
        assert!(
            fixture
                .store
                .set_sign_in_needed(host, &DialedAs::of(&row))
                .await
                .unwrap()
        );
        fixture
            .transport
            .edit(host, |script| script.panic_on_dial = false);
        let dials = fixture.transport.attempts(host).len();

        fixture.manager.sync_registry().await.unwrap();
        wait_for_exact_state(&fixture.manager, host, HostState::SignInNeeded).await;
        assert_eq!(
            fixture.transport.attempts(host).len(),
            dials,
            "premise: the respawned actor restored the freeze without dialing"
        );

        assert!(
            fixture
                .manager
                .revive(host, Some(Retry::User))
                .await
                .unwrap()
        );
        tokio::time::timeout(
            Duration::from_secs(600),
            fixture.transport.wait_for_attempts(host, dials + 1),
        )
        .await
        .expect("the forwarded retry ends the respawned actor's freeze");
        wait_for_persisted_freeze(&fixture.store, host, false).await;
    }

    /// The column is only a mirror of the running actor's freeze, so a set column the actor is
    /// not frozen in means a lift that never reached the store, and would freeze the host at the
    /// next helm start although the user already retried. Specified: a connected host whose row
    /// is marked frozen behind the actor's back has the mark cleared on the actor's next pass,
    /// and that pass dials as usual. The pass here follows a lost connection and not a Retry,
    /// because Retry clears the mark itself.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_stale_persisted_freeze_is_cleared_on_the_next_pass() {
        let fixture = fixture(Cadence::default(), |store, _transport| async move {
            store
                .add_ssh_host("stale.example", None, None)
                .await
                .unwrap();
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        tokio::time::timeout(
            Duration::from_secs(600),
            fixture
                .manager
                .wait_for_state(host, HostState::is_connected),
        )
        .await
        .expect("the host connects")
        .expect("the actor is running");
        let row = fixture.store.list_hosts().await.unwrap()[1].clone();
        assert!(
            fixture
                .store
                .set_sign_in_needed(host, &DialedAs::of(&row))
                .await
                .unwrap()
        );
        let dials = fixture.transport.attempts(host).len();

        fixture.transport.kill_connections();
        tokio::time::timeout(
            Duration::from_secs(600),
            fixture.transport.wait_for_attempts(host, dials + 1),
        )
        .await
        .expect("the pass after the lost connection dials rather than freezing");
        wait_for_persisted_freeze(&fixture.store, host, false).await;
    }

    /// A supervisor speaking another protocol version must land in its own
    /// state carrying BOTH versions and a remediation — never in
    /// `Unreachable`, where the user would be told to check the network
    /// about a problem only a binary upgrade fixes (R-7H7DZ: actionable,
    /// not merely diagnostic).
    ///
    /// The recovery half is what makes the state worth having: once the
    /// host is upgraded, the same forty-five-second re-probe that serves
    /// unreachable hosts brings it back with no user action at all, so an
    /// upgraded host resurfaces alone.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn version_skew_names_both_versions_and_recovers_when_the_host_upgrades() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store.add_ssh_host("old.example", None, None).await.unwrap();
            transport.set_script(
                host,
                Script {
                    protocol: PROTOCOL_VERSION - 1,
                    build: "0.0.1-old".to_string(),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::VersionSkew { .. }))
            .await
            .expect("actor is running");
        let HostState::VersionSkew {
            peer_protocol,
            peer_build,
            our_protocol,
            remediation,
            ..
        } = &state
        else {
            unreachable!("filtered on VersionSkew");
        };
        assert_eq!(*peer_protocol, PROTOCOL_VERSION - 1);
        assert_eq!(peer_build, "0.0.1-old");
        assert_eq!(*our_protocol, PROTOCOL_VERSION);
        assert!(
            remediation.contains("old.example") && remediation.contains("update"),
            "the remediation must name the host to update: {remediation:?}"
        );
        // A refusal is an answer, so it must not have spent the ladder on
        // six identical re-refusals before reporting itself.
        assert_eq!(seconds(&fixture.transport.attempts(host)), vec![0]);

        // Automatic updates need a real connection token even though the refusal never yielded a client.
        let mut publications = status_receiver(&fixture.manager, host);
        let first = publications.borrow().clone();
        assert_ne!(first.incarnation, 0);

        // Nothing was ever recorded for a host we refused to talk to.
        assert_eq!(recorded_identity(&fixture.store, host).await, None);

        let rechecked = publications
            .wait_for(|status| status.refusal_attempt > first.refusal_attempt)
            .await
            .expect("the background probe must publish its refusal")
            .clone();
        assert_eq!(rechecked.state, first.state);
        assert_eq!(
            rechecked.incarnation, first.incarnation,
            "the periodic probe must not reopen an automatic update for the same refusal"
        );

        fixture
            .transport
            .edit(host, |script| script.protocol = PROTOCOL_VERSION);
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        assert_eq!(
            seconds(&fixture.transport.attempts(host)),
            vec![0, 45, 90],
            "a skewed host must be re-probed on the same 45s cadence an unreachable one is"
        );
    }

    // ---- Identity ----------------------------------------------------

    /// First contact records the identity the host reported, and the
    /// connected state carries it — the precondition every cache write
    /// downstream is bound to.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_first_contact_records_the_hosts_identity() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store.add_ssh_host("new.example", None, None).await.unwrap();
            // Asserted HERE, before the manager exists, rather than after
            // it starts: once an actor is running, "nothing is recorded
            // yet" is a claim about a race — the first contact this test is
            // about may already have landed — and a passing assertion would
            // mean only that this thread got there first.
            assert_eq!(
                recorded_identity(&store, host).await,
                None,
                "a freshly added host starts with no identity"
            );
            transport.set_script(
                host,
                Script {
                    identity: Some("fresh-identity".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        assert!(
            matches!(
                &state,
                HostState::Connected { identity, build_version, .. }
                    if identity.as_deref() == Some("fresh-identity")
                        && build_version == "peer-build"
            ),
            "{state:?}"
        );
        assert_eq!(
            recorded_identity(&fixture.store, host).await,
            Some("fresh-identity".to_string()),
            "first contact must reach durable storage, not just the in-memory state"
        );
        assert_eq!(
            &*fixture.transport.browser_requests.borrow(),
            &[(host, true)],
            "a remote connection configures forwarding before it becomes connected"
        );
    }

    /// This-machine connects explicitly disable remote policy, including after a reconnect.
    /// Distinct identities keep the test about placement rather than duplicate detection.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn browser_forwarding_is_explicitly_disabled_on_local_connections() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            transport.set_script(
                local_id(&store).await,
                Script {
                    identity: Some("local-identity".into()),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = local_id(&fixture.store).await;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("connected");
        assert_eq!(
            &*fixture.transport.browser_requests.borrow(),
            &[(host, false)]
        );
        fixture.transport.kill_connections();
        let mut requests = fixture.transport.browser_requests.subscribe();
        requests.wait_for(|log| log.len() >= 2).await.unwrap();
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("reconnected");
        assert_eq!(&*requests.borrow(), &[(host, false), (host, false)]);
    }

    /// A placement acknowledgement is part of connection readiness. The fixture
    /// records the request before going silent, proving that hello already succeeded;
    /// both live and timed-out state must name final setup while the unchanged
    /// attempt deadline/ladder advances without publishing a usable client.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn browser_forwarding_acknowledgement_is_required_before_connection() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("silent-browser.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    silent_browser: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let mut requests = fixture.transport.browser_requests.subscribe();
        // This host's enabled request establishes its completed hello. Another
        // host's request cannot establish which stage this connection reached.
        requests
            .wait_for(|log| log.contains(&(host, true)))
            .await
            .expect("fixture premise: the remote host requested browser-link setup");
        assert!(
            matches!(
                fixture.manager.status(host).unwrap().state,
                HostState::Connecting {
                    stage: ConnectionStage::SettingUp,
                    ..
                }
            ),
            "this host's enabled browser request proves its hello succeeded and final setup is in flight; requests={:?}",
            *requests.borrow()
        );
        assert!(
            status_client(&fixture.manager, host).is_none(),
            "no client before acknowledgement"
        );
        assert!(
            fixture.transport.requests(host).is_empty(),
            "no lists before placement is applied"
        );
        let attempts = fixture.transport.wait_for_attempts(host, 7).await;
        assert_eq!(seconds(&attempts), vec![0, 21, 43, 67, 95, 130, 180]);
        let state = fixture
            .manager
            .wait_for_state(host, |s| matches!(s, HostState::Unreachable { .. }))
            .await
            .unwrap();
        assert!(
            matches!(&state, HostState::Unreachable { last_error, .. }
                if last_error.contains("did not complete")
                    && last_error.contains("supervisor answered")
                    && last_error.contains("connection did not finish setting up")
                    && last_error.contains("browser links")),
            "a missing browser acknowledgement is final setup, not an unanswered hello: {state:?}"
        );
        assert!(status_client(&fixture.manager, host).is_none());
    }

    /// An explicit placement refusal is not a healthy connection. Retrying after the
    /// peer accepts must send configuration again rather than retaining a failed client.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn browser_forwarding_refusal_fails_connection_and_recovers() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("refused-browser.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    browser_error: Some("placement refused".into()),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |s| matches!(s, HostState::Unreachable { .. }))
            .await
            .unwrap();
        assert!(status_client(&fixture.manager, host).is_none());
        assert!(fixture.transport.requests(host).is_empty());
        let before = fixture.transport.browser_requests.borrow().len();
        assert!(before > 0, "the fixture actually refused placement");
        fixture
            .transport
            .edit(host, |script| script.browser_error = None);
        fixture.manager.retry_now(host).await.unwrap();
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .unwrap();
        assert!(fixture.transport.browser_requests.borrow().len() > before);
    }

    /// A fresh registry's reserved Local row takes the same path as an SSH
    /// host. Consent survives an unsuccessful dial, is used by the next
    /// hello, and displaces the first helm without a durable local flag.
    #[farhelm_testtrace::test]
    async fn takeover_recovers_the_local_host_after_a_failed_dial() {
        use tokio::time::timeout;

        struct OwnedSocket {
            supervisor: Arc<farhelm_supervisor::service::Supervisor>,
            down: std::sync::atomic::AtomicBool,
        }

        impl HostTransport for OwnedSocket {
            fn connect<'a>(
                &'a self,
                _row: &'a HostRow,
            ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>
            {
                Box::pin(async move {
                    anyhow::ensure!(
                        !self.down.load(std::sync::atomic::Ordering::SeqCst),
                        "the test transport failed before opening its socket"
                    );
                    let (ours, theirs) = tokio::io::duplex(64 * 1024);
                    let supervisor = Arc::clone(&self.supervisor);
                    tokio::spawn(farhelm_supervisor::service::handle_connection(
                        supervisor, theirs,
                    ));
                    let (r, w) = tokio::io::split(ours);
                    Ok(TransportConnection::plain((Box::new(r), Box::new(w))))
                })
            }
        }

        let root = tempfile::tempdir().unwrap();
        let supervisor = farhelm_supervisor::service::Supervisor::new_with_exe(
            &root.path().join("supervisor"),
            std::env::current_exe().unwrap(),
        )
        .await
        .unwrap();
        assert!(supervisor.owns_state_dir());
        let owner_store = HelmStore::open(&root.path().join("owner.db"))
            .await
            .unwrap();
        let owner_host = local_id(&owner_store).await;
        let owner_identity = owner_store.helm_identity().await.unwrap();
        let cadence = Cadence {
            connect_backoff: Vec::new(),
            reprobe: Duration::from_secs(60),
            ..Cadence::default()
        };
        let owner = ConnectionManager::start(
            owner_store,
            Arc::new(OwnedSocket {
                supervisor: Arc::clone(&supervisor),
                down: std::sync::atomic::AtomicBool::new(false),
            }),
            cadence.clone(),
        )
        .await
        .unwrap();
        let _ = timeout(
            Duration::from_secs(5),
            owner.wait_for_state(owner_host, HostState::is_connected),
        )
        .await
        .expect("initial helm must claim the fixture")
        .unwrap();
        let owner_client = owner.status(owner_host).unwrap().client.unwrap();

        let fresh_store = HelmStore::open(&root.path().join("fresh.db"))
            .await
            .unwrap();
        let fresh_host = local_id(&fresh_store).await;
        let fresh_identity = fresh_store.helm_identity().await.unwrap();
        let fresh_transport = Arc::new(OwnedSocket {
            supervisor,
            down: std::sync::atomic::AtomicBool::new(false),
        });
        let fresh = ConnectionManager::start(fresh_store.clone(), fresh_transport.clone(), cadence)
            .await
            .unwrap();
        let frozen = timeout(
            Duration::from_secs(5),
            fresh.wait_for_state(fresh_host, |state| {
                matches!(state, HostState::OwnedElsewhere { .. })
            }),
        )
        .await
        .expect("fresh Local row should freeze")
        .unwrap();
        let HostState::OwnedElsewhere {
            host_identity,
            owner: refusal,
            ..
        } = frozen
        else {
            unreachable!("wait_for_state checks the phase");
        };
        assert!(refusal.connected);
        assert_eq!(refusal.tag, owner_identity.tag);
        assert_eq!(recorded_identity(&fresh_store, fresh_host).await, None);
        assert!(matches!(
            fresh.take_over(
                fresh_host,
                "different-installation",
                &refusal.owner_revision
            ),
            Err(ManagerError::TakeoverSuperseded(_))
        ));
        fresh_transport
            .down
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let mut status = fresh.actors.lock().unwrap().actors[&fresh_host]
            .status
            .subscribe();
        let refused_attempt = status.borrow().refusal_attempt;
        fresh
            .take_over(fresh_host, &host_identity, &refusal.owner_revision)
            .unwrap();
        timeout(
            Duration::from_secs(5),
            status.wait_for(|current| {
                current.refusal_attempt > refused_attempt
                    && matches!(current.state, HostState::OwnedElsewhere { .. })
            }),
        )
        .await
        .expect("intentional pre-hello dial failure")
        .unwrap();
        assert_eq!(recorded_identity(&fresh_store, fresh_host).await, None);
        fresh_transport
            .down
            .store(false, std::sync::atomic::Ordering::SeqCst);
        assert!(fresh.retry_now(fresh_host).await.unwrap());
        timeout(
            Duration::from_secs(5),
            fresh.wait_for_state(fresh_host, HostState::is_connected),
        )
        .await
        .expect("retry should spend the retained takeover")
        .unwrap();
        timeout(Duration::from_secs(5), owner_client.closed())
            .await
            .expect("the former owner's original connection closed");
        let displaced = timeout(
            Duration::from_secs(5),
            owner.wait_for_state(owner_host, |state| {
                matches!(state, HostState::OwnedElsewhere { .. })
            }),
        )
        .await
        .expect("former owner should see a refusal")
        .unwrap();
        assert!(matches!(displaced, HostState::OwnedElsewhere { owner, .. }
            if owner.tag == fresh_identity.tag));
        assert_eq!(
            recorded_identity(&fresh_store, fresh_host).await.as_deref(),
            Some(host_identity.as_str())
        );
        assert!(
            fresh.actors.lock().unwrap().actors[&fresh_host]
                .status
                .borrow()
                .takeover
                .is_none(),
            "the successful hello spent the grant"
        );
        fresh.shutdown_and_wait().await;
        owner.shutdown_and_wait().await;
    }

    /// A destination reporting a DIFFERENT identity than the one on record
    /// freezes the host and writes nothing — R-NEN0F's never-silently-merge
    /// rule, observed from both sides at once.
    ///
    /// Three separate claims, each of which has failed independently in
    /// designs of this shape: the state carries BOTH identities (so the
    /// user can see what the choice is between), the registry is
    /// untouched (so declining to decide costs nothing), and the actor
    /// makes no further attempts (so a freeze is really frozen, not a slow
    /// retry loop that would re-ask a question only a human can answer).
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_identity_mismatch_freezes_the_host_and_writes_nothing() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("recycled.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "identity-original").await;
            transport.set_script(
                host,
                Script {
                    identity: Some("identity-reinstalled".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await
            .expect("actor is running");
        assert_eq!(
            state,
            HostState::IdentityMismatch {
                recorded: "identity-original".to_string(),
                reported: "identity-reinstalled".to_string(),
            }
        );
        assert_eq!(
            recorded_identity(&fixture.store, host).await,
            Some("identity-original".to_string()),
            "a mismatch must leave the registry exactly as the user last left it"
        );
        assert!(
            fixture.transport.browser_requests.borrow().is_empty(),
            "a rejected identity cannot configure the supervisor"
        );
        assert!(
            status_client(&fixture.manager, host).is_none(),
            "a frozen host must hold no connection"
        );

        // Frozen means frozen: well past several re-probe intervals, the
        // dial count has not moved.
        observe_dials_for(REPROBE_INTERVAL * 5).await;
        assert_eq!(
            fixture.transport.attempts(host).len(),
            1,
            "an identity mismatch must not be re-probed; only a user decision resolves it"
        );
    }

    /// Adopting the reported identity must also purge the old install's
    /// sessions and late successes before reconnecting. The new install
    /// can report the same session IDs.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn adopting_a_mismatched_identity_purges_the_old_cache_and_reconnects() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("recycled.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "identity-original").await;
            // The dead install's sessions, which adoption must not carry
            // forward under the new identity.
            store
                .replace_host_sessions(
                    host,
                    "identity-original",
                    (vec![session("ghost", 100), session("phantom", 90)])
                        .into_iter()
                        .map(|info| crate::store::CachedRow::new(host, info).unwrap())
                        .collect(),
                    false,
                )
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("identity-reinstalled".to_string()),
                    sessions: vec![session("live", 200)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await
            .expect("actor is running");

        let ghost = SessionKey::new(host, "ghost");
        let successes = &fixture.manager.late_successes;
        successes.record(&ghost, farhelm_proto::notices::LateAction::Stop);
        assert!(!successes.get(&ghost).is_empty());
        fixture
            .manager
            .adopt(host, "identity-reinstalled")
            .await
            .expect("adopt");
        assert!(successes.get(&ghost).is_empty());

        let state = fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::Connected { identity, .. }
                if identity.as_deref() == Some("identity-reinstalled")),
            "{state:?}"
        );
        assert_eq!(
            recorded_identity(&fixture.store, host).await,
            Some("identity-reinstalled".to_string())
        );
        let cached = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await;
        assert!(cached.is_some());
        let ids: Vec<String> = fixture
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(
            ids,
            vec!["live".to_string()],
            "the dead install's cached sessions must be gone, not merged with the new one's"
        );
    }

    /// A cadence whose only feed events come from what a test does: the
    /// backstop poll an hour away, and the always-unreachable local row
    /// giving up after one attempt and not re-probing for an hour, so its
    /// retry ladder cannot bump the fleet-wide feed a hint test watches.
    fn quiet_cadence() -> Cadence {
        Cadence {
            refresh: Duration::from_secs(3600),
            connect_backoff: Vec::new(),
            reprobe: Duration::from_secs(3600),
            ..Cadence::default()
        }
    }

    /// Turn ntfy waiting alerts on in `store`, for a test of the host loop's
    /// alert deadline: with them off the policy keeps no waiting spells, so
    /// there is no deadline to refresh at. Call it in the fixture's setup,
    /// before any host connects, so each host's first listing is the waiting
    /// baseline. Nothing is sent: test builds give the alert sender no HTTP
    /// client.
    async fn enable_waiting_alerts(store: &HelmStore) {
        let save = farhelm_proto::ntfy::SaveSettings {
            notify_waiting: Some(true),
            notify_blocked: Some(false),
            custom_blocked_criteria: None,
            ask_agents_when_blocked: None,
            grace_period_secs: None,
            quiet_hours: None,
            enabled: true,
            server_url: "https://ntfy.example".into(),
            topic: "deadline-tests".into(),
            priority: farhelm_proto::ntfy::Priority::Default,
            token: None,
        };
        assert!(
            store.save_ntfy_config(save).await.is_ok(),
            "the premise: the alert settings save"
        );
        assert!(
            store.waiting_alerts_enabled(),
            "the premise: waiting alerts are on"
        );
    }

    /// Connect `fixture`'s one scripted remote host and wait for its first
    /// refresh AND for the local row to have settled into re-probing, then
    /// return the host and the feed's revision: from here, with
    /// [`quiet_cadence`], nothing but the test moves the feed.
    async fn connected_hinting_host(fixture: &Fixture) -> (HostId, u64) {
        let hosts = fixture.store.list_hosts().await.unwrap();
        let (local, host) = (hosts[0].id, hosts[1].id);
        tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(local, |state| {
                matches!(state, HostState::Unreachable { .. })
            }),
        )
        .await
        .expect("fixture premise: the local row settled into re-probing")
        .expect("actor is running");
        tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            }),
        )
        .await
        .expect("fixture premise: the host connected and refreshed")
        .expect("actor is running");
        fixture.manager.sync_registry().await.unwrap();
        (host, fixture.manager.events().revision())
    }

    /// Wait until the feed's revision passes `before`, or fail naming why.
    async fn wait_for_bump(fixture: &Fixture, before: u64, why: &str) {
        let mut revisions = fixture.manager.events().subscribe();
        tokio::time::timeout(
            Duration::from_secs(10),
            revisions.wait_for(|revision| *revision > before),
        )
        .await
        .unwrap_or_else(|_| panic!("no feed event: {why}"))
        .expect("the feed outlives the fixture");
    }

    /// Wait until `fixture`'s transport has received more than `count` list
    /// requests for `host`, or fail naming why. Polls the recorded requests;
    /// under a paused clock the wait's timeout is virtual and the poll's
    /// sleeps let the runtime auto-advance to the actor's next timer.
    async fn wait_for_requests(fixture: &Fixture, host: HostId, count: usize, why: &str) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(7200);
        while fixture.transport.requests(host).len() <= count {
            assert!(tokio::time::Instant::now() < deadline, "no refresh: {why}");
            // sleep-ok: a polling step over the transport's request record; under a paused clock it lets time advance to the actor's next wake.
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Spec: with waiting alerts on and the backstop poll out of reach, a
    /// session that becomes waiting and stays waiting gets a refresh of its
    /// own once its ntfy settling time is up, and not before.
    ///
    /// Why: the waiting alert is decided only on a refresh at least its
    /// settling time into the spell, and a session that stays waiting sends no
    /// further hint. With the poll at thirty seconds (protocol 95) the alert
    /// would come up to thirty seconds late unless the deadline schedules a
    /// refresh, which R-5M4P1's 3-second wait rules out. The
    /// poll is an hour away here, so only the deadline can explain the
    /// refresh; the paused clock makes the timing exact.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_waiting_spell_gets_a_refresh_at_its_alert_deadline() {
        let (hint, _) = broadcast::channel(8);
        let hint_for_setup = hint.clone();
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("waiting.example", None, None)
                .await
                .unwrap();
            enable_waiting_alerts(&store).await;
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("agent", 100)],
                    hint_sender: Some(hint_for_setup),
                    ..Script::default()
                },
            );
        })
        .await;
        let (host, _) = connected_hinting_host(&fixture).await;
        let dials = fixture.transport.dials(host).len();

        // The session starts waiting; its hint's refresh begins the spell.
        let mut waiting = session("agent", 100);
        waiting.status = SessionStatus::Waiting;
        fixture.transport.set_script(
            host,
            Script {
                sessions: vec![waiting],
                hint_sender: Some(hint.clone()),
                ..Script::default()
            },
        );
        let requests = fixture.transport.requests(host).len();
        hint.send(()).expect("the peer is subscribed");
        wait_for_requests(&fixture, host, requests, "the waiting hint's refresh").await;
        let spell_seen = tokio::time::Instant::now();
        let requests = fixture.transport.requests(host).len();
        // The premise that makes the deadline the only explanation: the
        // waiting hint's refresh succeeded, so no failed-refresh retry (which
        // is due after the same three seconds) is pending.
        tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            }),
        )
        .await
        .expect("the premise: the waiting hint's refresh succeeded")
        .expect("actor is running");

        wait_for_requests(&fixture, host, requests, "the alert deadline's refresh").await;
        let waited = tokio::time::Instant::now() - spell_seen;
        assert!(
            waited >= crate::ntfy::SETTLE - Duration::from_millis(200),
            "the deadline's refresh comes at the settling time, not before: {waited:?}"
        );
        assert!(
            waited < Duration::from_secs(60),
            "and well before the backstop poll: {waited:?}"
        );
        assert_eq!(
            fixture.transport.dials(host).len(),
            dials,
            "no reconnect: the deadline's refresh ran on the same connection"
        );
    }

    /// Spec: a refresh that FAILS while a hint is waiting for it is retried
    /// after [`FAILED_HINT_RETRY`], without a further hint and with the
    /// backstop poll out of reach.
    ///
    /// Why: with the poll at thirty seconds a transient failure would
    /// otherwise leave the window stale that long, although the hint already
    /// said it was out of date; retrying at the old poll's pace, and no
    /// faster, keeps a failing host from spinning.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_failed_refresh_with_a_hint_pending_is_retried_soon() {
        let (hint, _) = broadcast::channel(8);
        let hint_for_setup = hint.clone();
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("flaky.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("agent", 100)],
                    hint_sender: Some(hint_for_setup),
                    ..Script::default()
                },
            );
        })
        .await;
        let (host, _) = connected_hinting_host(&fixture).await;
        let dials = fixture.transport.dials(host).len();

        fixture.transport.set_script(
            host,
            Script {
                sessions: vec![session("agent", 100)],
                hint_sender: Some(hint.clone()),
                list_error: Some("transient".to_string()),
                ..Script::default()
            },
        );
        let requests = fixture.transport.requests(host).len();
        hint.send(()).expect("the peer is subscribed");
        wait_for_requests(&fixture, host, requests, "the hint's failing refresh").await;
        let failed_at = tokio::time::Instant::now();
        let requests = fixture.transport.requests(host).len();
        // The premise: the refresh failed and the connection stayed up, so
        // what follows is the failed-refresh retry, not a reconnect's refresh.
        tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Failed { .. },
                        ..
                    }
                )
            }),
        )
        .await
        .expect("the premise: the hinted refresh failed while connected")
        .expect("actor is running");

        wait_for_requests(&fixture, host, requests, "the retry of the failed refresh").await;
        let waited = tokio::time::Instant::now() - failed_at;
        assert!(
            waited >= FAILED_HINT_RETRY - Duration::from_millis(200),
            "the retry waits out its pace: {waited:?}"
        );
        assert!(
            waited < Duration::from_secs(60),
            "and does not wait for the backstop poll: {waited:?}"
        );
        assert_eq!(
            fixture.transport.dials(host).len(),
            dials,
            "no reconnect: the retry ran on the same connection"
        );
    }

    /// Spec: a refresh at a waiting session's alert deadline that FAILS does
    /// not wake the loop again at once (no back-to-back refreshes of a failing
    /// host), and the overdue deadline is retried at [`FAILED_HINT_RETRY`]
    /// rather than left to the backstop poll.
    ///
    /// Why: a deadline already in the past would wake the loop's
    /// `sleep_until` immediately, so without the filter a failing host would
    /// be refreshed at round-trip rate; without the retry, one failed refresh
    /// would push the waiting alert from three seconds to the thirty-second poll.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_failed_alert_deadline_refresh_neither_spins_nor_waits_for_the_poll() {
        let (hint, _) = broadcast::channel(8);
        let hint_for_setup = hint.clone();
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("deadline-fails.example", None, None)
                .await
                .unwrap();
            enable_waiting_alerts(&store).await;
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("agent", 100)],
                    hint_sender: Some(hint_for_setup),
                    ..Script::default()
                },
            );
        })
        .await;
        let (host, _) = connected_hinting_host(&fixture).await;
        let dials = fixture.transport.dials(host).len();

        let mut waiting = session("agent", 100);
        waiting.status = SessionStatus::Waiting;
        fixture.transport.set_script(
            host,
            Script {
                sessions: vec![waiting.clone()],
                hint_sender: Some(hint.clone()),
                ..Script::default()
            },
        );
        let requests = fixture.transport.requests(host).len();
        hint.send(()).expect("the peer is subscribed");
        wait_for_requests(&fixture, host, requests, "the waiting hint's refresh").await;
        let spell_seen = tokio::time::Instant::now();

        // Every later listing fails, the deadline's included.
        fixture.transport.set_script(
            host,
            Script {
                sessions: vec![waiting],
                hint_sender: Some(hint.clone()),
                list_error: Some("transient".to_string()),
                ..Script::default()
            },
        );
        let requests = fixture.transport.requests(host).len();
        wait_for_requests(&fixture, host, requests, "the deadline's failing refresh").await;
        let failed_at = tokio::time::Instant::now();
        // The premise: nothing but the deadline refreshes a quiet host, so the
        // failing refresh came at the settling time and not earlier.
        let deadline_wait = failed_at - spell_seen;
        assert!(
            deadline_wait >= crate::ntfy::SETTLE - Duration::from_millis(200),
            "the premise: the failing refresh is the deadline's: {deadline_wait:?}"
        );
        let requests = fixture.transport.requests(host).len();

        // sleep-ok: a negative observation window on the paused clock; a spinning loop would refresh many times inside it.
        tokio::time::sleep(FAILED_HINT_RETRY - Duration::from_millis(500)).await;
        assert_eq!(
            fixture.transport.requests(host).len(),
            requests,
            "a passed deadline must not wake the loop again at once"
        );
        wait_for_requests(&fixture, host, requests, "the overdue deadline's retry").await;
        let waited = tokio::time::Instant::now() - failed_at;
        assert!(
            waited < Duration::from_secs(10),
            "the overdue alert is retried at the failed-refresh pace, not the poll: {waited:?}"
        );
        assert_eq!(
            fixture.transport.dials(host).len(),
            dials,
            "no reconnect: the deadline and its retry ran on the same connection"
        );
    }

    /// Spec: a change hint makes the helm refresh the host at once, and the
    /// refresh it causes raises a feed event even though the host's list is
    /// exactly what the cache already held. The backstop poll is an hour
    /// away, so only the hint can explain the refresh.
    ///
    /// Why: clients re-read only on a feed event, and the poll raises one
    /// only when the cache changed. A hint says that a client may be showing
    /// something stale, so its refresh must not obey the poll's rule
    /// (R-PA1T9).
    #[farhelm_testtrace::test]
    async fn a_hint_refreshes_at_once_and_always_raises_a_feed_event() {
        let (hint, _) = broadcast::channel(8);
        let hint_for_setup = hint.clone();
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("hinting.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("steady", 100)],
                    hint_sender: Some(hint_for_setup),
                    ..Script::default()
                },
            );
        })
        .await;
        let (host, before) = connected_hinting_host(&fixture).await;
        let requests_before = fixture.transport.requests(host).len();

        hint.send(()).expect("the peer is subscribed");
        wait_for_bump(
            &fixture,
            before,
            "a hint-driven refresh of an unchanged host",
        )
        .await;
        assert_eq!(
            fixture.transport.requests(host).len(),
            requests_before + 1,
            "the hint must cause exactly one refresh"
        );
    }

    /// Spec: against a peer that answers every listing with another hint,
    /// the helm starts hint-driven refreshes at least
    /// `SESSIONS_CHANGED_MIN_GAP` apart, and keeps answering them.
    ///
    /// Why: supervisor messages are untrusted, and the supervisor's own
    /// spacing of its hints is only a promise. Without the helm's side of
    /// the gap, a hostile host drives back-to-back refreshes at round-trip
    /// rate, each raising a fleet-wide feed event on which the helm re-runs
    /// every list it pushes to the window. The spacing asserted is a lower
    /// bound that delays only widen, so a slow or loaded machine cannot
    /// fail it; the closing wait shows the pacing delays hints rather than
    /// dropping them. How promptly paced hints are answered is deliberately
    /// not asserted: a lower bound on refreshes per second would be a
    /// timing budget a loaded machine can miss.
    #[farhelm_testtrace::test]
    async fn a_flooding_peer_gets_at_most_one_hint_refresh_per_gap() {
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("flooding.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("steady", 100)],
                    hint_after_list: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let (host, _) = connected_hinting_host(&fixture).await;
        // Premise: the flood is running, so the bound below measures pacing
        // rather than a peer whose hints never arrive.
        let connected_at = fixture.transport.requests(host).len();
        tokio::time::timeout(Duration::from_secs(10), async {
            while fixture.transport.requests(host).len() < connected_at + 2 {
                // sleep-ok: polling pace behind the request log, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("fixture premise: the peer's hint after each listing drives further refreshes");

        let observed_from = fixture.transport.requests(host).len();
        // sleep-ok: the observation window whose refresh spacing is checked below
        tokio::time::sleep(Duration::from_secs(1)).await;
        let arrivals = fixture.transport.request_times(host);
        let arrivals = &arrivals[observed_from..];
        // Refreshes run one at a time, so each one's request reaches the
        // peer after its own start and before the next refresh starts. The
        // refreshes behind arrivals i+1..=j therefore all started between
        // arrival i and arrival j, at least one gap apart: j-i-1 gaps must
        // fit between those two arrivals. Delays on a loaded machine only
        // widen the spacing, so this cannot fail for a correct helm, while
        // spacing under the gap fails it as soon as it is sustained.
        for i in 0..arrivals.len() {
            for j in i + 1..arrivals.len() {
                let gaps = u32::try_from(j - i - 1).expect("a handful of refreshes");
                assert!(
                    arrivals[j] - arrivals[i] >= SESSIONS_CHANGED_MIN_GAP * gaps,
                    "refreshes {i} and {j} of a flooding peer's {} arrived {:?} apart, under {gaps} gaps; \
                     spacing: {:?}",
                    arrivals.len(),
                    arrivals[j] - arrivals[i],
                    arrivals.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()
                );
            }
        }

        let answered_so_far = fixture.transport.requests(host).len();
        tokio::time::timeout(Duration::from_secs(10), async {
            while fixture.transport.requests(host).len() < answered_so_far + 2 {
                // sleep-ok: polling pace behind the request log, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("paced hints must still be answered, not dropped");
    }

    /// Spec: a hint stays pending through a refresh that a seeded write
    /// threw away, and the helm refreshes again without waiting for the
    /// backstop poll, then raises the hint's feed event.
    ///
    /// Why: a discarded refresh answers nothing, since it read the host
    /// before the seed. Waiting for the backstop, which may be slow, would
    /// defeat the hint, and dropping the pending hint would lose it.
    #[farhelm_testtrace::test]
    async fn a_pending_hint_survives_a_discarded_refresh() {
        let (hint, _) = broadcast::channel(8);
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let (hint_for_setup, gate_for_setup) = (hint.clone(), Arc::clone(&gate));
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("discarding.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("discarding-peer".to_string()),
                    sessions: vec![session("steady", 100)],
                    hint_sender: Some(hint_for_setup),
                    list_gate: Some(gate_for_setup),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        // The first refresh is gated too; let it through.
        gate.add_permits(1);
        let (_, before) = connected_hinting_host(&fixture).await;
        let requests_before = fixture.transport.requests(host).len();

        hint.send(()).expect("the peer is subscribed");
        // Wait until the hint's refresh is parked at the gate.
        tokio::time::timeout(Duration::from_secs(10), async {
            while fixture.transport.requests(host).len() == requests_before {
                // sleep-ok: polling pace behind the request log, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the hint caused a refresh");
        // A seed lands while that refresh is in flight, so it is discarded.
        let current = fixture.manager.status(host).expect("connected host");
        let claim = SessionClaim {
            host,
            is_session_owned: current.is_session_owned,
            entry_uuid: current.entry_uuid.clone(),
            incarnation: current.incarnation,
            identity: Some("discarding-peer".to_string()),
        };
        fixture
            .manager
            .remember_session(
                &claim,
                &crate::store::CachedRow::new(claim.host, (session("seeded", 200)).clone())
                    .unwrap(),
            )
            .await
            .expect("the seed commits");
        let seeded_revision = fixture.manager.events().revision();
        assert!(seeded_revision >= before);
        // Release the discarded refresh and the retry that must follow it.
        gate.add_permits(2);
        tokio::time::timeout(Duration::from_secs(10), async {
            while fixture.transport.requests(host).len() < requests_before + 2 {
                // sleep-ok: polling pace behind the request log, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("a discarded hint refresh must be retried without waiting for the hourly poll");
        wait_for_bump(
            &fixture,
            seeded_revision,
            "the retried refresh answering the hint",
        )
        .await;
    }

    /// Spec: a refresh thrown away because a seeded write overtook it leaves
    /// the host's published refresh result as it was, whether that is Pending,
    /// Failed or Ok. If what it learned is a failure (an ordinary host whose
    /// supervisor is sealed), it publishes that failure.
    ///
    /// Why: the discarded list was never recorded, so it is no evidence that
    /// the recorded one is current. Reporting success dated a mark-read as if
    /// the user had seen work the helm had not listed yet, and let Suspend
    /// skip its question.
    ///
    /// Every refresh waits at the gate, and a change hint stays pending
    /// through each discarded one. The retry it causes starts only after the
    /// discarded refresh was published, so its arrival is the moment to look.
    #[farhelm_testtrace::test]
    async fn a_discarded_refresh_keeps_the_published_health() {
        let (hint, _) = broadcast::channel(8);
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let (hint_for_setup, gate_for_setup) = (hint.clone(), Arc::clone(&gate));
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("discarding.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("discarding-peer".to_string()),
                    sessions: vec![session("steady", 100)],
                    hint_sender: Some(hint_for_setup),
                    hint_after_hello: true,
                    list_gate: Some(gate_for_setup),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let arrived = async |n: usize| {
            tokio::time::timeout(Duration::from_secs(10), async {
                while fixture.transport.requests(host).len() < n {
                    // sleep-ok: polling pace behind the request log, which alone decides readiness
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .unwrap_or_else(|_| panic!("list request {n} must arrive"));
        };
        // Record another session while a refresh is parked at the gate, so
        // that refresh is discarded once the gate lets it answer.
        let seed = async |id: &str| {
            let current = fixture.manager.status(host).expect("connected host");
            let claim = SessionClaim {
                host,
                is_session_owned: current.is_session_owned,
                entry_uuid: current.entry_uuid.clone(),
                incarnation: current.incarnation,
                identity: Some("discarding-peer".to_string()),
            };
            fixture
                .manager
                .remember_session(
                    &claim,
                    &crate::store::CachedRow::new(host, session(id, 200)).unwrap(),
                )
                .await
                .expect("the seed commits");
        };
        let health = || match fixture.manager.status(host).expect("connected host").state {
            HostState::Connected { last_refresh, .. } => last_refresh,
            other => panic!("the host must stay connected: {other:?}"),
        };
        let settled = async |expected: fn(&RefreshHealth) -> bool| {
            tokio::time::timeout(
                Duration::from_secs(10),
                fixture.manager.wait_for_state(host, |state| {
                    matches!(state, HostState::Connected { last_refresh, .. } if expected(last_refresh))
                }),
            )
            .await
            .expect("the kept refresh is published")
            .expect("actor is running");
        };

        // The peer copies the script when a request arrives, so each edit
        // below applies from the NEXT request on.
        arrived(1).await;
        assert_eq!(
            health(),
            RefreshHealth::Pending,
            "premise: nothing kept yet"
        );
        fixture
            .transport
            .edit(host, |script| script.list_error = Some("no list".into()));
        seed("during-the-first").await;
        gate.add_permits(1);
        arrived(2).await;
        assert_eq!(health(), RefreshHealth::Pending);

        // The retry is refused, so the helm has a failure to keep.
        fixture
            .transport
            .edit(host, |script| script.list_error = None);
        gate.add_permits(1);
        settled(|health| matches!(health, RefreshHealth::Failed { .. })).await;
        let failed = health();
        hint.send(()).expect("the peer is subscribed");
        arrived(3).await;
        seed("after-a-failure").await;
        gate.add_permits(1);
        arrived(4).await;
        assert_eq!(health(), failed);

        // A kept success, then a discarded walk that found another count.
        gate.add_permits(1);
        settled(|health| *health == RefreshHealth::Ok { sessions: 1 }).await;
        fixture.transport.edit(host, |script| {
            script.sessions = vec![session("steady", 100), session("second", 150)];
        });
        hint.send(()).expect("the peer is subscribed");
        arrived(5).await;
        fixture.transport.edit(host, |script| script.sealed = true);
        seed("after-a-success").await;
        gate.add_permits(1);
        arrived(6).await;
        assert_eq!(health(), RefreshHealth::Ok { sessions: 1 });

        // This one learned something bad about the supervisor itself.
        seed("during-the-sealed-one").await;
        gate.add_permits(1);
        arrived(7).await;
        assert!(
            matches!(health(), RefreshHealth::Failed { error } if error.contains("(sealed)")),
            "a discarded refresh must still report a sealed supervisor"
        );
    }

    /// Spec: a hint the supervisor sends during the handshake, before the
    /// connection actor's first refresh has started, is pending for that
    /// refresh: when a seeded write discards it, the actor refreshes again
    /// without leaving the hint to the (hourly) backstop.
    ///
    /// Why: the connection's reader runs from the handshake on, so a hint
    /// can be counted before the actor starts serving. Treating hints
    /// counted by then as already answered would silently drop exactly the
    /// hint a freshly (re)connected helm most needs.
    #[farhelm_testtrace::test]
    async fn a_hint_sent_during_the_handshake_is_still_pending() {
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let gate_for_setup = Arc::clone(&gate);
        let fixture = fixture(quiet_cadence(), |store, transport| async move {
            let host = store
                .add_ssh_host("early-hint.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("early-peer".to_string()),
                    sessions: vec![session("steady", 100)],
                    hint_after_hello: true,
                    list_gate: Some(gate_for_setup),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        // The first refresh has been asked for and is parked at the gate.
        tokio::time::timeout(Duration::from_secs(10), async {
            while fixture.transport.requests(host).is_empty() {
                // sleep-ok: polling pace behind the request log, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the first refresh started");
        let current = fixture.manager.status(host).expect("connected host");
        assert!(
            current
                .client
                .as_ref()
                .is_some_and(|client| *client.hints().borrow() == 1),
            "premise: the handshake-time hint was counted before the first refresh"
        );
        let claim = SessionClaim {
            host,
            is_session_owned: current.is_session_owned,
            entry_uuid: current.entry_uuid.clone(),
            incarnation: current.incarnation,
            identity: Some("early-peer".to_string()),
        };
        fixture
            .manager
            .remember_session(
                &claim,
                &crate::store::CachedRow::new(claim.host, (session("seeded", 200)).clone())
                    .unwrap(),
            )
            .await
            .expect("the seed commits while the first refresh is in flight");
        gate.add_permits(2);
        tokio::time::timeout(Duration::from_secs(10), async {
            while fixture.transport.requests(host).len() < 2 {
                // sleep-ok: polling pace behind the request log, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the discarded first refresh must be retried for the pending hint, not left to the poll");
    }

    /// A host's provisioning lock survives the replacement of its connection
    /// actor.
    ///
    /// Why it matters: actors are replaced when revived or reconciled,
    /// including by a provisioning run's own re-registration. A lock that
    /// lived on the actor was replaced with it, so a retarget or removal
    /// could proceed while the run still held the old lock and moved the
    /// registry out from under its frozen plan. Specified: with the lock held,
    /// stopping and respawning the host's actor leaves a second acquisition
    /// waiting until the holder releases it.
    #[farhelm_testtrace::test]
    async fn the_provisioning_lock_survives_actor_replacement() {
        let fixture = fixture(
            Cadence {
                refresh: Duration::from_secs(3600),
                ..Cadence::default()
            },
            |store, transport| async move {
                let host = store
                    .add_ssh_host("provisioning-lock.example", None, None)
                    .await
                    .unwrap();
                transport.set_script(host, Script::default());
            },
        )
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let run = fixture.manager.host_provision_lock(host).await;
        assert!(
            fixture.manager.stop_actor(host).await,
            "test premise: the host had an actor"
        );
        fixture.manager.sync_registry().await.unwrap();
        assert!(
            fixture.manager.status(host).is_some(),
            "test premise: reconciling respawned the host's actor"
        );

        let mut second = std::pin::pin!(fixture.manager.host_provision_lock(host));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(
            second.as_mut().poll(&mut cx).is_pending(),
            "a registry edit must still wait for the running provisioning after actor replacement"
        );
        drop(run);
        tokio::time::timeout(Duration::from_secs(10), second)
            .await
            .expect("the released provisioning lock is acquired");
    }

    /// A cache-write lock remains shared when a host's connection actor is
    /// replaced while the registry row still exists.
    ///
    /// Why: refreshes and session mutations use this lock to serialize cache
    /// writes. If a respawn created a new mutex, the replacement's refresh
    /// could write underneath a handler that still holds the old lock.
    #[farhelm_testtrace::test]
    async fn the_cache_write_lock_survives_actor_replacement() {
        let fixture = fixture(
            Cadence {
                refresh: Duration::from_secs(3600),
                ..Cadence::default()
            },
            |store, transport| async move {
                let host = store
                    .add_ssh_host("cache-lock.example", None, None)
                    .await
                    .unwrap();
                transport.set_script(host, Script::default());
            },
        )
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let run = fixture
            .manager
            .host_write_lock(host)
            .await
            .expect("the registered host has a cache-write lock");
        assert!(
            fixture.manager.stop_actor(host).await,
            "test premise: the host had an actor"
        );
        fixture.manager.sync_registry().await.unwrap();
        assert!(
            fixture.manager.status(host).is_some(),
            "test premise: reconciling respawned the host's actor"
        );

        {
            let map = fixture.manager.actors.lock().unwrap();
            assert!(
                map.actors[&host].cache_lock.try_lock().is_err(),
                "the replacement actor's own writers share the held lock"
            );
        }

        let mut second = std::pin::pin!(fixture.manager.host_write_lock(host));
        // `host_write_lock` is an async function, so poll its future directly
        // to prove that a later caller waits on the pre-replacement guard.
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(
            second.as_mut().poll(&mut cx).is_pending(),
            "a replacement actor must wait for the existing cache writer"
        );
        drop(run);
        tokio::time::timeout(Duration::from_secs(10), second)
            .await
            .expect("the released cache-write lock is acquired")
            .expect("the replacement host still has a cache-write lock");
    }

    /// Why: provisioning locks are taken before the store says whether the
    /// host exists, and the map used to keep an entry for every id ever
    /// requested, so an authenticated client could grow it without bound.
    /// Spec: the map holds only locks someone holds or waits on. Releasing
    /// the last holder (by either lock call, for registered or unregistered
    /// ids) removes the entry, a holder with a waiter keeps it until the
    /// waiter is done too, and a refused `try` changes nothing.
    #[farhelm_testtrace::test]
    async fn provision_locks_live_only_while_held_or_awaited() {
        let fixture = fixture(Cadence::default(), |store, _transport| async move {
            store
                .add_ssh_host("provision-map.example", None, None)
                .await
                .unwrap();
        })
        .await;
        let manager = &fixture.manager;
        let size = || manager.provision_locks.lock().unwrap().len();
        let hosts = fixture.store.list_hosts().await.unwrap();
        let registered = hosts[1].id;
        // Premise: the ids below name no registered host.
        assert!(hosts.iter().all(|host| host.id < 10_000), "{hosts:?}");

        for id in 10_000..10_200 {
            drop(manager.host_provision_lock(id).await);
            drop(manager.try_host_provision_lock(id).expect("free"));
        }
        assert_eq!(
            size(),
            0,
            "released locks for unregistered ids leave no entry"
        );

        let held = manager.host_provision_lock(registered).await;
        assert_eq!(size(), 1);
        assert!(
            manager.try_host_provision_lock(registered).is_none(),
            "a held lock refuses a try"
        );
        assert_eq!(size(), 1, "the refused try neither adds nor removes");
        let mut waiter = std::pin::pin!(manager.host_provision_lock(registered));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(waiter.as_mut().poll(&mut cx).is_pending());
        drop(held);
        assert_eq!(size(), 1, "the waiter's lock outlives the first holder");
        let second = tokio::time::timeout(Duration::from_secs(10), waiter)
            .await
            .expect("the waiter acquires the released lock");
        assert_eq!(size(), 1);
        drop(second);
        assert_eq!(size(), 0, "the last release removes the entry");
    }

    /// Setup and idle expiry need the same exclusion, but counting a
    /// recheck as work would perpetually postpone its own deadline.
    #[farhelm_testtrace::test]
    async fn idle_recheck_excludes_provisioning_without_extending_idle_time() {
        let fixture = fixture(Cadence::default(), |_, _| async {}).await;
        let manager = &fixture.manager;
        // No actor can refresh this unregistered id during the comparison.
        let host = 10_000;
        assert!(manager.status(host).is_none());
        let before = manager.activity().snapshot(host);
        let idle = manager.try_host_provision_lock_for_idle(host).unwrap();
        assert!(manager.try_host_provision_lock(host).is_none());
        drop(idle);
        assert_eq!(manager.activity().snapshot(host), before);
        let setup = manager.host_provision_lock(host).await;
        assert!(manager.try_host_provision_lock_for_idle(host).is_none());
        assert_eq!(manager.activity().snapshot(host).in_flight, 1);
        drop(setup);
        let after = manager.activity().snapshot(host);
        assert_eq!(after.in_flight, 0);
        assert!(after.last_activity.is_some());
    }

    /// Why: a configuration import's inspection reports busy hosts with
    /// this probe, and host removal refuses as busy whenever its own
    /// non-waiting try fails (R-09A25). A probe that took the lock, even for
    /// an instant, could refuse a removal nobody raced; one that missed a
    /// waiter would report a host idle while a run is about to start on it.
    /// Spec: `host_provision_lock_in_use` is false for an idle host, true
    /// while the lock is held and while a waiter is queued for it, false
    /// again after the last release, and a probe never leaves the lock taken
    /// (a try right after one succeeds).
    #[farhelm_testtrace::test]
    async fn the_provision_lock_probe_sees_holders_and_waiters_without_taking_the_lock() {
        let fixture = fixture(Cadence::default(), |store, _transport| async move {
            store
                .add_ssh_host("provision-probe.example", None, None)
                .await
                .unwrap();
        })
        .await;
        let manager = &fixture.manager;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        assert!(!manager.host_provision_lock_in_use(host), "idle");
        // The probe leaves nothing held: a try right behind it wins. A take
        // and release inside the probe would be invisible here; that it
        // takes nothing at all is the implementation's reference-count read,
        // which this test pins only through what it reports.
        drop(
            manager
                .try_host_provision_lock(host)
                .expect("a try right after a probe of an idle host succeeds"),
        );
        assert!(!manager.host_provision_lock_in_use(host), "released");

        let held = manager.host_provision_lock(host).await;
        assert!(manager.host_provision_lock_in_use(host), "held");
        let mut waiter = std::pin::pin!(manager.host_provision_lock(host));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(waiter.as_mut().poll(&mut cx).is_pending());
        drop(held);
        assert!(
            manager.host_provision_lock_in_use(host),
            "a queued waiter still counts once the holder is gone"
        );
        let second = tokio::time::timeout(Duration::from_secs(10), waiter)
            .await
            .expect("the waiter acquires the released lock");
        assert!(
            manager.host_provision_lock_in_use(host),
            "held by the waiter"
        );
        drop(second);
        assert!(!manager.host_provision_lock_in_use(host), "after release");
        drop(
            manager
                .try_host_provision_lock(host)
                .expect("the probe never leaves the lock taken"),
        );
    }

    /// Adoption must not hide a supervisor's retirement when the registry
    /// read needed to revive the actor fails. The store mutex gates the real
    /// adoption before commit; manual polling then keeps its post-await
    /// publication pending until the scripted actor has actually panicked.
    /// The same gates let us check that adoption excludes a credential
    /// save during the write but releases the lock before reconnecting.
    #[farhelm_testtrace::test]
    async fn adoption_preserves_concurrent_retirement_when_revival_fails() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("recycled.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "identity-original").await;
            store
                .replace_host_sessions(
                    host,
                    "identity-original",
                    (vec![session("ghost", 100)])
                        .into_iter()
                        .map(|info| crate::store::CachedRow::new(host, info).unwrap())
                        .collect(),
                    false,
                )
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("identity-reinstalled".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let rows = fixture.store.list_hosts().await.unwrap();
        let host = rows[1].id;
        // No unrelated actor may bump the revision used below as the
        // adoption's post-commit boundary.
        assert!(fixture.manager.stop_actor(rows[0].id).await);
        let mismatch = tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            }),
        )
        .await
        .expect("the scripted peer must reach the adoption boundary")
        .expect("actor is registered");
        assert_eq!(
            mismatch,
            HostState::IdentityMismatch {
                recorded: "identity-original".to_string(),
                reported: "identity-reinstalled".to_string(),
            }
        );

        let connection = fixture.store.connection_for_test();
        // A single poll must get to the write even at the end of a tokio
        // budget. The mismatch is frozen, so there is no actor writing.
        let write = fixture.manager.cache_lock_entry(host);
        assert!(write.try_lock().is_ok());
        let mut adoption = std::pin::pin!(tokio::task::unconstrained(
            fixture.manager.adopt(host, "identity-reinstalled")
        ));
        {
            let _commit_gate = connection.lock();
            let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(
                adoption.as_mut().poll(&mut cx).is_pending(),
                "adoption must capture the mismatch and await the gated store write"
            );
            assert!(
                write.try_lock().is_err(),
                "adoption must exclude saves before commit"
            );
        }
        // Do not poll adoption again yet. Its snapshot is now fixed, but
        // its post-store publication cannot run, even if commit finishes.
        fixture
            .transport
            .edit(host, |script| script.panic_on_dial = true);
        assert!(fixture.manager.retry_now(host).await.unwrap());
        let retired = tokio::time::timeout(
            Duration::from_secs(10),
            fixture
                .manager
                .wait_for_state(host, |state| matches!(state, HostState::Retired { .. })),
        )
        .await
        .expect("the scripted panic must retire the actor")
        .expect("the retired entry remains registered");
        assert!(
            matches!(&retired, HostState::Retired { reason } if reason.contains("panicked")),
            "the supervisor must publish the scripted failure: {retired:?}"
        );

        // Let adoption publish, but hold its revival before the registry
        // read. Only then damage that read: adoption itself must commit.
        let revival_gate = fixture.manager.reconcile.lock().await;
        let revision = fixture.manager.events().revision();
        tokio::time::timeout(
            Duration::from_secs(10),
            std::future::poll_fn(|cx| {
                assert!(
                    adoption.as_mut().poll(cx).is_pending(),
                    "adoption must await revival while reconciliation is locked"
                );
                if fixture.manager.events().revision() != revision {
                    std::task::Poll::Ready(())
                } else {
                    std::task::Poll::Pending
                }
            }),
        )
        .await
        .expect("adoption must commit and publish before attempting revival");
        assert!(write.try_lock().is_ok(), "revival must not hold up saves");
        assert_eq!(
            recorded_identity(&fixture.store, host).await,
            Some("identity-reinstalled".to_string()),
            "the adoption must be durable before the registry read is broken"
        );
        assert!(cached_ids(&fixture.store, host).await.is_empty());
        connection
            .lock()
            .execute_batch("ALTER TABLE hosts RENAME COLUMN kind TO unavailable_kind")
            .unwrap();
        assert!(
            fixture.store.list_hosts().await.is_err(),
            "revival's registry read must fail, not merely miss the host"
        );
        drop(revival_gate);
        tokio::time::timeout(Duration::from_secs(10), adoption.as_mut())
            .await
            .expect("failed revival must not hang adoption")
            .expect("failed revival must not undo committed adoption");

        let snapshot = fixture
            .manager
            .snapshots()
            .into_iter()
            .find(|snapshot| snapshot.id == host)
            .expect("the host remains visible");
        assert_eq!(
            snapshot.state, retired,
            "a committed adoption must not conceal retirement behind Connecting"
        );
        assert!(status_client(&fixture.manager, host).is_none());

        // Once the registry works again, an explicit retry must replace
        // retirement with a real connection using the adopted identity.
        connection
            .lock()
            .execute_batch("ALTER TABLE hosts RENAME COLUMN unavailable_kind TO kind")
            .unwrap();
        fixture
            .transport
            .edit(host, |script| script.panic_on_dial = false);
        assert!(fixture.manager.retry_now(host).await.unwrap());
        let connected = tokio::time::timeout(
            Duration::from_secs(10),
            fixture
                .manager
                .wait_for_state(host, HostState::is_connected),
        )
        .await
        .expect("the replacement actor must connect")
        .expect("the replacement actor is registered");
        assert!(
            matches!(&connected, HostState::Connected { identity, .. }
                if identity.as_deref() == Some("identity-reinstalled")),
            "revival must use the committed identity: {connected:?}"
        );
        assert!(status_client(&fixture.manager, host).is_some());
    }

    /// Adoption is refused for a host that is not actually awaiting a
    /// decision. A caller that adopts on the wrong host would otherwise
    /// perform a compare-and-swap against whatever the state happened to
    /// be, which is exactly the silent merge the whole mechanism exists to
    /// prevent.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn adopting_a_host_that_is_not_mismatched_is_refused() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("fine.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");

        let error = fixture
            .manager
            .adopt(host, "identity-a")
            .await
            .expect_err("must refuse");
        assert!(
            matches!(
                error.downcast_ref::<ManagerError>(),
                Some(ManagerError::NotAwaitingAdoption { phase, .. }) if *phase == "connected"
            ),
            "the refusal must be TYPED and name the state the host is actually in — untyped, it \
             reaches the REST edge as a 500: {error:#}"
        );
    }

    /// Adopting must accept the identity the USER approved, not whatever the
    /// host happens to be reporting when the request lands.
    ///
    /// The window is real: a re-probe between the mismatch being displayed
    /// and the adopt arriving can change the reported identity, so an
    /// empty-bodied "adopt current" would let a user shown "adopt install B?"
    /// silently adopt install C. Nothing is written, and the caller's correct
    /// response is to re-render and ask again about what is on offer now.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn adopting_a_superseded_identity_is_refused_and_writes_nothing() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("reinstalled.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "identity-original").await;
            transport.set_script(
                host,
                Script {
                    identity: Some("identity-now".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await
            .expect("actor is running");

        let error = fixture
            .manager
            .adopt(host, "identity-the-user-was-shown-earlier")
            .await
            .expect_err("an adoption of a superseded identity must be refused");
        assert!(
            matches!(
                error.downcast_ref::<ManagerError>(),
                Some(ManagerError::AdoptionSuperseded { reported, .. })
                    if reported == "identity-now"
            ),
            "the refusal must name what the host is reporting NOW so the caller can re-ask: \
             {error:#}"
        );
        assert_eq!(
            recorded_identity(&fixture.store, host).await,
            Some("identity-original".to_string()),
            "a refused adoption must write nothing at all"
        );
    }

    // ---- Registry edits take effect ------------------------------------

    /// Editing a CONNECTED host's destination must actually retarget it:
    /// the live connection goes, and the next dial is pointed at the new
    /// address.
    ///
    /// The behavior this replaces did the opposite — an edited row kept its
    /// connection until it happened to drop on its own — so a user fixing a
    /// wrong address saw their fix silently do nothing, for as long as the
    /// wrong host stayed up. Asserting on the dialed DESTINATIONS rather
    /// than on states is what makes the difference visible: a manager that
    /// merely reconnected to the old address would satisfy every
    /// state-shaped assertion here.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn editing_a_connected_hosts_destination_reconnects_to_the_new_one() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("before.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        // The peer at the NEW address is a different machine, and says so
        // — which is how the reconnection proves it reached it. (No client
        // handle is held anywhere in this test: one would keep the old
        // connection alive and hide exactly the teardown being asserted.)
        fixture
            .transport
            .edit(host, |script| script.build = "after-build".to_string());

        fixture
            .store
            .update_ssh_destination(host, "after.example")
            .await
            .expect("retarget the host");
        fixture.manager.sync_registry().await.unwrap();

        fixture.transport.wait_for_closures(host, 1).await;
        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::Connected { build_version, .. }
                    if build_version == "after-build")
            })
            .await
            .expect("actor is running");
        assert!(
            state.is_connected(),
            "the host must end up connected to the edited destination: {state:?}"
        );
        // Asserted only once the NEW connection is up, which is what makes
        // the count meaningful rather than a race: at this instant every
        // dial the retarget was going to make has been made, whereas the
        // same assertion taken the moment the second dial was logged would
        // pass or fail depending on whether a superfluous third dial got
        // scheduled before the test task woke. Two entries, not merely "the
        // last one is right": a retarget that dials the new address twice
        // has cancelled a connection it opened, and on a real ssh transport
        // that is a child process spawned and killed for nothing.
        assert_eq!(
            fixture.transport.dialed_destinations(host),
            vec!["before.example", "after.example"],
            "the edit must be dialed exactly once, not merely recorded"
        );
    }

    /// A save while the host waits for adoption must leave that decision
    /// with the user. Observe the wake request itself, since a dial count
    /// taken before the actor runs would also pass after a mistaken wake.
    #[farhelm_testtrace::test]
    async fn saving_tunnels_does_not_nudge_an_identity_mismatch() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("changed.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "old").await;
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let manager = &fixture.manager;
        tokio::time::timeout(
            Duration::from_secs(10),
            manager.wait_for_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            }),
        )
        .await
        .unwrap()
        .unwrap();
        let before = manager.nudge_revision(host);
        let tunnel = farhelm_proto::recipes::Tunnel {
            sandbox_port: 8080,
            host: "localhost".into(),
            port: 8000,
        };
        assert!(
            fixture
                .store
                .save_host_tunnels(host, vec![tunnel], Some("old".into()))
                .await
                .unwrap()
        );
        manager.host_tunnels_changed(host);
        assert_eq!(manager.nudge_revision(host), before);
    }

    /// A tunnel save during a dial neither interrupts it nor costs another one, and a save that revokes the mapping
    /// before the host shows connected still ends that connection.
    ///
    /// Why: the first save finds no client to withdraw, so the connection has to read the list it left behind. The
    /// second finds a client that holds the lease and isn't public yet. A save checking only the public client would
    /// leave the revoked mapping active for the whole connection.
    ///
    /// Specified: the first tunnel, saved while the dial waits in its final setup, is up on that very connection at
    /// the moment before Connected. Clearing the list there closes the connection, and the next one has no tunnels.
    #[farhelm_testtrace::test]
    async fn ssh_tunnel_saves_during_dial_and_before_publication_replace_obsolete_connections() {
        let destination = "tunnel.example";
        let browser = Arc::new(tokio::sync::Semaphore::new(0));
        let gate = Arc::clone(&browser);
        let (fixture, publication) = fixture_before_start(
            Cadence::default(),
            |store, transport| async move {
                let host = store.add_ssh_host(destination, None, None).await.unwrap();
                transport.set_script(
                    host,
                    Script {
                        browser_gate: Some(gate),
                        ..Script::default()
                    },
                );
            },
            |manager| install_gate(&manager.connect_gate, destination),
        )
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let manager = &fixture.manager;
        let mut requests = fixture.transport.browser_requests.subscribe();
        let bound = Duration::from_secs(10);
        drop(
            tokio::time::timeout(bound, requests.wait_for(|log| log.contains(&(host, true))))
                .await
                .expect("peer never reached final setup")
                .unwrap(),
        );
        assert!(matches!(
            manager.status(host).unwrap().state,
            HostState::Connecting {
                stage: ConnectionStage::SettingUp,
                ..
            }
        ));
        let tunnel = farhelm_proto::recipes::Tunnel {
            sandbox_port: 8080,
            host: "localhost".into(),
            port: 8000,
        };
        let identity = Some("identity-a".to_string());
        assert!(
            fixture
                .store
                .save_host_tunnels(host, vec![tunnel.clone()], identity.clone())
                .await
                .unwrap()
        );
        manager.host_tunnels_changed(host);
        assert_eq!(
            manager.nudge_revision(host),
            0,
            "save interrupted a pending dial"
        );
        fixture
            .transport
            .edit(host, |script| script.browser_gate = None);
        browser.add_permits(1);
        tokio::time::timeout(bound, publication.reached.notified())
            .await
            .expect("no connection reached publication");
        assert_eq!(
            fixture.transport.attempts(host).len(),
            1,
            "the pending dial takes the saved tunnel"
        );
        assert!(status_client(manager, host).is_none());
        assert_eq!(
            manager.host_tunnel_view(host).unwrap().tunnels,
            vec![tunnel]
        );

        assert!(
            fixture
                .store
                .save_host_tunnels(host, vec![], identity)
                .await
                .unwrap()
        );
        manager.host_tunnels_changed(host);
        // The actor is still at the gate, so only the save can retire this
        // client. Waiting until serve runs would miss a leaked connection.
        tokio::time::timeout(bound, fixture.transport.wait_for_closures(host, 1))
            .await
            .expect("save left the unpublished transport alive");
        *manager.connect_gate.lock().unwrap() = None;
        publication.release.notify_one();
        tokio::time::timeout(bound, manager.wait_for_state(host, HostState::is_connected))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(fixture.transport.attempts(host).len(), 2);
        assert!(manager.host_tunnel_view(host).is_none());
    }

    /// `retry_now` against a connected host is a RECONNECT, not a nudged
    /// refresh.
    ///
    /// This was the ambiguity in the old contract: the call only shortened
    /// the refresh sleep, so a user asking a connected-but-misbehaving host
    /// to retry got one early poll on the same connection — which is
    /// precisely the thing that was already not working. One dial before
    /// and two after is the whole assertion.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn retry_now_on_a_connected_host_reconnects_rather_than_refreshing() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("live.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        assert_eq!(fixture.transport.attempts(host).len(), 1);
        // A distinguishable hello on the far side of the retry: the state's
        // build version is what proves a NEW handshake happened rather than
        // the old connection being polled again. No client handle is held
        // here — holding one would keep the connection this test is trying
        // to observe being dropped.
        fixture
            .transport
            .edit(host, |script| script.build = "after-retry".to_string());

        fixture
            .manager
            .retry_now(host)
            .await
            .expect("the host exists");
        fixture.transport.wait_for_closures(host, 1).await;
        fixture.transport.wait_for_attempts(host, 2).await;
        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::Connected { build_version, .. }
                    if build_version == "after-retry")
            })
            .await
            .expect("actor is running");
        assert!(
            state.is_connected(),
            "a retry on a connected host must produce a genuinely new connection: {state:?}"
        );
    }

    /// `retry_now` against an UNREACHABLE host is a single probe, and
    /// leaves the displayed state alone while it makes it.
    ///
    /// The other half of the contract, and the reason the two are not the
    /// same call: a user clicking retry is not evidence the host is back,
    /// so unfolding a fresh sixty-second ladder per click would let the UI
    /// hammer a dead host on demand. The state must also not flicker into
    /// "connecting" for the duration — an entry that has been down for
    /// hours reads as down, which is the same rule background re-probing
    /// follows.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn retry_now_on_an_unreachable_host_is_a_single_probe() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("down.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let settled = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        // The whole active window, and nothing after it yet.
        assert_eq!(fixture.transport.attempts(host).len(), 7);

        fixture
            .manager
            .retry_now(host)
            .await
            .expect("the host exists");
        assert_eq!(
            status_receiver(&fixture.manager, host).borrow().retry_probe,
            None
        );
        let attempts = fixture.transport.wait_for_attempts(host, 8).await;
        assert_eq!(
            seconds(&attempts)[7],
            60,
            "the retry must be dialed immediately, at the moment it was asked for"
        );
        assert_eq!(
            fixture.manager.state(host),
            Some(settled),
            "a retry must not disturb what the user is being shown"
        );

        // ...and the cadence it returns to is the ordinary re-probe, not a
        // ladder the retry smuggled in.
        let attempts = fixture.transport.wait_for_attempts(host, 9).await;
        assert_eq!(
            seconds(&attempts)[8],
            105,
            "the next probe must be one full re-probe interval later"
        );
    }

    /// The fixture's lone local host fails every dial. Wait out the
    /// initial ladder so only this host can account for a feed bump,
    /// and a second identical failure won't change its phase or text.
    async fn unreachable_fixture() -> (Fixture, HostId) {
        let fixture = fixture(Cadence::default(), |_, _| async {}).await;
        let host = local_id(&fixture.store).await;
        tokio::time::timeout(
            Duration::from_secs(120),
            fixture
                .manager
                .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. })),
        )
        .await
        .unwrap_or_else(|_| panic!("host did not settle: {:?}", fixture.manager.state(host)))
        .expect("actor is running");
        let snapshot = fixture.manager.snapshots().pop().unwrap();
        assert!(snapshot.connection_failure.is_some());
        assert_eq!(snapshot.retry_probe, None);
        (fixture, host)
    }

    /// Identical failures still have to tell a waiting window when it
    /// can try again. Check both edges twice, including Failed to Running,
    /// and that the next automatic probe leaves the user's result alone.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn user_retry_reports_running_then_failed() {
        let (fixture, host) = unreachable_fixture().await;
        let manager = &fixture.manager;
        let mut published = status_receiver(manager, host);
        let initial = manager.snapshots().pop().unwrap();
        for _ in 0..2 {
            let before = manager.events().revision();
            assert!(manager.user_retry(host).await.unwrap());
            // On this single-threaded runtime the actor can't run between
            // the synchronous nudge and this snapshot.
            let running = manager.snapshots().pop().unwrap();
            assert_eq!(running.retry_probe, Some(RetryProbe::Running));
            assert_eq!(running.state, initial.state);
            assert_eq!(running.connection_failure, initial.connection_failure);
            let started = manager.events().revision();
            assert!(started > before);
            let _ = tokio::time::timeout(
                Duration::from_secs(30),
                published.wait_for(|status| status.retry_probe == Some(RetryProbe::Failed)),
            )
            .await
            .unwrap_or_else(|_| panic!("retry did not settle: {:?}", manager.snapshots()))
            .expect("actor is running");
            let failed = manager.snapshots().pop().unwrap();
            assert_eq!(failed.state, initial.state);
            assert_eq!(failed.connection_failure, initial.connection_failure);
            assert!(manager.events().revision() > started);
        }
        // A dial is counted when it starts. The next one proves the actor
        // published the first automatic result before we check the report.
        let dials = fixture.transport.attempts(host).len();
        tokio::time::timeout(
            Duration::from_secs(120),
            fixture.transport.wait_for_attempts(host, dials + 2),
        )
        .await
        .unwrap_or_else(|_| panic!("no automatic probe: {:?}", manager.snapshots()));
        assert_eq!(published.borrow().retry_probe, Some(RetryProbe::Failed));
    }

    /// A silent peer keeps the dial open. A second press must leave it
    /// alone, but a removal hold must stop it without reporting failure
    /// even when the holder keeps showing the same unreachable state.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_hold_clears_a_running_user_retry() {
        let (fixture, host) = unreachable_fixture().await;
        let manager = &fixture.manager;
        let shown = manager.state(host).unwrap();
        let published = status_receiver(manager, host);
        let dials = fixture.transport.attempts(host).len();
        fixture.transport.edit(host, |script| {
            script.reachable = true;
            script.silent_hello = true;
        });
        assert!(manager.user_retry(host).await.unwrap());
        tokio::time::timeout(
            Duration::from_secs(10),
            fixture.transport.wait_for_attempts(host, dials + 1),
        )
        .await
        .unwrap_or_else(|_| panic!("no user dial: {:?}", manager.snapshots()));
        assert_eq!(published.borrow().retry_probe, Some(RetryProbe::Running));
        let nudge = manager.nudge_revision(host);
        assert!(manager.user_retry(host).await.unwrap());
        assert_eq!(manager.nudge_revision(host), nudge);
        assert_eq!(published.borrow().retry_probe, Some(RetryProbe::Running));
        assert!(manager.hold_connection(host, shown).await);
        assert!(published.borrow().parked.is_some());
        assert_eq!(published.borrow().retry_probe, None);
    }

    /// A dial that panics never answers the user's request. Neither
    /// retirement nor the new actor's own failed startup can settle it.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_replacement_actor_does_not_inherit_a_user_retry() {
        let (fixture, host) = unreachable_fixture().await;
        let manager = &fixture.manager;
        fixture
            .transport
            .edit(host, |script| script.panic_on_dial = true);
        assert!(manager.user_retry(host).await.unwrap());
        assert_eq!(
            manager.snapshots()[0].retry_probe,
            Some(RetryProbe::Running)
        );
        wait_until_retired(manager, host).await;
        assert_eq!(manager.snapshots()[0].retry_probe, None);
        fixture
            .transport
            .edit(host, |script| script.panic_on_dial = false);
        manager.sync_registry().await.unwrap();
        assert_eq!(manager.snapshots()[0].retry_probe, None);
        tokio::time::timeout(
            Duration::from_secs(120),
            manager.wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. })),
        )
        .await
        .unwrap_or_else(|_| panic!("replacement did not settle: {:?}", manager.snapshots()))
        .expect("replacement actor is running");
        assert_eq!(manager.snapshots()[0].retry_probe, None);
    }

    /// An attach retry against an UNREACHABLE host runs the whole ladder.
    ///
    /// The provisioning-attach half of the contract: unlike a user's "try
    /// now" click, attach runs seconds after starting or restarting the
    /// supervisor's own unit, so the host is coming back by our own action.
    /// A single probe would race that start latency and, on losing, sit out a
    /// full re-probe past the attach step's own deadline — the ladder
    /// dials through it instead. The host stays DOWN so the schedule is
    /// observable; one that answered would settle on the first attempt
    /// and prove nothing about the other six.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn attach_retry_on_an_unreachable_host_runs_the_ladder() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("down.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        // The whole first window, and nothing after it yet.
        assert_eq!(fixture.transport.attempts(host).len(), 7);

        fixture
            .manager
            .retry_now_with_fresh_window(host)
            .await
            .expect("the host exists");
        let attempts = fixture.transport.wait_for_attempts(host, 14).await;
        assert_eq!(
            seconds(&attempts),
            vec![0, 1, 3, 7, 15, 30, 60, 60, 61, 63, 67, 75, 90, 120],
            "attach must dial through the restart latency, not probe once and wait out the re-probe"
        );
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
    }

    /// A refusal that settled before a retry took its ticket never passes
    /// that ticket, even when it is published after the retry; the next
    /// dial's refusal does.
    ///
    /// Why it matters: provisioning's attach step stops early on a refusal
    /// only if it answers the step's own reconnect. A refusal the host held
    /// before the step (typically the protocol skew an update is fixing)
    /// must never stop it, or every update of an outdated host would fail at
    /// once. The dangerous window is exactly this one: the old dial has
    /// settled and is about to publish when the retry lands. Specified: an
    /// outcome held at the refusal-publication gate while the retry reads
    /// its ticket is published with a number at or below the ticket, and the
    /// dial the retry caused publishes one above it.
    ///
    /// The retry here is a plain nudge on purpose. A fresh-window retry
    /// publishes `Connecting` before its first dial, which would overwrite
    /// the stale refusal before the second gate lets the test look at it, so
    /// a wrongly numbered stale refusal would go unseen. The ticket is the
    /// same either way (`nudge_now` reads it before sending either kind).
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refusal_settled_before_a_retry_never_passes_its_ticket() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("skew.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    protocol: PROTOCOL_VERSION - 1,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::VersionSkew { .. }))
            .await
            .expect("actor is running");

        // Hold the next periodic refusal after it settles, before it publishes. A later Retry
        // opens a new update opportunity only when the dial it requested actually answers.
        let original = fixture.manager.status(host).expect("actor is running");
        let held = install_refusal_gate(&fixture.manager, "skew.example");
        held.reached.notified().await;
        let stale_dials = fixture.transport.attempts(host).len();
        assert_eq!(seconds(&fixture.transport.attempts(host)), vec![0, 45]);
        let revision = fixture.manager.events().revision();

        // The retry under test lands in that window.
        let ticket = fixture
            .manager
            .nudge_now(host, Retry::Internal, None)
            .await
            .unwrap()
            .expect("the host exists");

        // Catch the dial the retry causes at the same gate, so the stale
        // publication in between is what the status holds.
        let next = install_refusal_gate(&fixture.manager, "skew.example");
        held.release.notify_one();
        next.reached.notified().await;
        assert_eq!(
            fixture.transport.attempts(host).len(),
            stale_dials + 1,
            "test premise: the retry caused exactly one new dial"
        );
        let stale = fixture.manager.status(host).expect("actor is running");
        assert!(
            matches!(stale.state, HostState::VersionSkew { .. }),
            "test premise: the stale refusal is what is published: {:?}",
            stale.state
        );
        assert!(
            stale.refusal_attempt > 0 && stale.refusal_attempt <= ticket,
            "a refusal from a dial that began before the retry must not pass its ticket \
             (stamp {}, ticket {ticket})",
            stale.refusal_attempt
        );
        assert_eq!(stale.incarnation, original.incarnation);
        assert_eq!(fixture.manager.events().revision(), revision);

        *fixture
            .manager
            .refusal_gate
            .lock()
            .expect("refusal gate mutex poisoned") = None;
        next.release.notify_one();
        let mut status = status_receiver(&fixture.manager, host);
        let fresh = status
            .wait_for(|status| status.refusal_attempt != stale.refusal_attempt)
            .await
            .expect("actor is running")
            .clone();
        assert!(matches!(fresh.state, HostState::VersionSkew { .. }));
        assert_eq!(fresh.state, stale.state, "both dials saw the same protocol");
        assert!(fresh.incarnation > stale.incarnation);
        assert!(
            fixture.manager.events().revision() > revision,
            "the explicit Retry must wake automatic updates even when the refusal is identical"
        );
        assert!(
            fresh.refusal_attempt > ticket,
            "the retry's own dial must pass the ticket (stamp {}, ticket {ticket})",
            fresh.refusal_attempt
        );
        let rechecked = status
            .wait_for(|status| status.refusal_attempt > fresh.refusal_attempt)
            .await
            .expect("the next periodic probe must publish")
            .clone();
        assert_eq!(
            rechecked.incarnation, fresh.incarnation,
            "the background probe must not spend the same Retry again"
        );
    }

    /// A retry that has to revive a dead actor still hands out a ticket the
    /// revived actor's refusals pass.
    ///
    /// Why it matters: the attach step's retry revives an actor that died,
    /// and the replacement is a new actor. With a counter per actor its
    /// numbers would restart and could sit below the ticket forever, so the
    /// step would fall back to its timeout. Specified: after a panicked
    /// (retired) actor, a fresh-window retry returns a ticket, and the
    /// revived actor's skew refusal is stamped above it.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_revived_actors_refusal_passes_the_retry_ticket() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("revive.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    panic_on_dial: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Retired { .. }))
            .await
            .expect("the actor's supervisor must publish for it");

        fixture.transport.edit(host, |script| {
            script.panic_on_dial = false;
            script.protocol = PROTOCOL_VERSION - 1;
        });
        let ticket = fixture
            .manager
            .retry_now_with_fresh_window(host)
            .await
            .unwrap()
            .expect("the retired entry is revived");
        assert!(
            ticket > 0,
            "test premise: the panicked dial drew a number, so the ticket is not vacuous"
        );
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::VersionSkew { .. }))
            .await
            .expect("the revived actor is running");
        let status = fixture.manager.status(host).expect("actor is running");
        assert!(
            status.refusal_attempt > ticket,
            "the revived actor continues the manager's sequence (stamp {}, ticket {ticket})",
            status.refusal_attempt
        );
    }

    /// An attach retry against a host that comes back mid-ladder connects
    /// instead of dialing out the window.
    ///
    /// The complement of the schedule test above: the ladder exists so a
    /// supervisor that returns seconds after our own start is caught by an
    /// early step, not so the actor performs all seven dials. The host flips
    /// reachable after the fresh window's immediate dial has already failed,
    /// so the connection below is unambiguously a later ladder step's — and
    /// nothing may dial after the settle.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn attach_retry_connects_when_the_host_comes_back_mid_ladder() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("back.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        assert_eq!(fixture.transport.attempts(host).len(), 7);

        fixture
            .manager
            .retry_now_with_fresh_window(host)
            .await
            .expect("the host exists");
        // The fresh window's immediate dial lands while the host is still
        // down; the flip after it means the NEXT ladder step connects.
        // Paused time makes this ordering exact: nothing advances the
        // clock between the wait returning and the synchronous edit.
        fixture.transport.wait_for_attempts(host, 8).await;
        fixture
            .transport
            .edit(host, |script| script.reachable = true);
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("attach connects once the host is back");
        let attempts = fixture.transport.attempts(host);
        assert_eq!(
            seconds(&attempts).last(),
            Some(&61),
            "the early ladder step must do the connecting, not a later re-probe"
        );
        let settled = attempts.len();
        observe_dials_for(Duration::from_secs(120)).await;
        assert_eq!(
            fixture.transport.attempts(host).len(),
            settled,
            "no dials after the settle"
        );
    }

    /// The freeze-resolution ladder, reached through a registry EDIT rather
    /// than through adoption: a mismatched entry whose destination is
    /// corrected gets the full active window at its new address.
    ///
    /// The replacement is deliberately DOWN, because that is the only way
    /// to observe the window at all — a host that answers settles on the
    /// first attempt and proves nothing about what the other six would have
    /// done. What this pins is that an edit is treated as the user action
    /// it is: the same ladder a resolved freeze earns, not the single probe
    /// a background re-check would make.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn fixing_a_mismatched_hosts_destination_runs_the_full_ladder() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("recycled.example", None, None)
                .await
                .unwrap();
            record_contact(&store, host, "identity-original").await;
            transport.set_script(
                host,
                Script {
                    identity: Some("identity-someone-else".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await
            .expect("actor is running");

        // The user fixes the address. The machine at the NEW one is down —
        // and, being a different machine, no longer answers with the
        // identity that caused the mismatch.
        fixture.transport.edit(host, |script| {
            script.reachable = false;
            script.identity = Some("identity-original".to_string());
        });
        fixture
            .store
            .update_ssh_destination(host, "corrected.example")
            .await
            .expect("correct the destination");
        fixture.manager.sync_registry().await.unwrap();

        let attempts = fixture.transport.wait_for_attempts(host, 8).await;
        assert_eq!(
            seconds(&attempts),
            vec![0, 0, 1, 3, 7, 15, 30, 60],
            "the corrected destination must get a whole fresh active window, not one probe"
        );
        assert_eq!(
            fixture.transport.dialed_destinations(host)[1..],
            vec!["corrected.example"; 7],
            "every attempt after the edit must go to the corrected destination"
        );
        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        assert!(matches!(state, HostState::Unreachable { .. }));
    }

    // ---- Duplicates ---------------------------------------------------

    /// A failed save keeps the approval, but another entry can claim the
    /// identity before Retry. Check again before changing the delivery
    /// record, or a duplicate could cause a needless credential update.
    /// Even when the sandbox status is unknown, the local save must be
    /// diagnosed on its own. The actor hasn't tried to reach the supervisor.
    #[farhelm_testtrace::test]
    async fn a_failed_take_over_save_keeps_approval_but_retry_checks_for_duplicates() {
        use crate::provisioning::credential_delivery::CredentialDelivery;
        const STAMPS: &str = r#"{"claude_environment":"Cleared","github":"Absent"}"#;
        let dir = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = crate::tensorlake::hosts::test_support::plant(
            &store,
            "gpu dev",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            "gpu-dev",
            Some("sbx-1"),
        )
        .await;
        store
            .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
            .await
            .unwrap();
        let sandboxes = ScriptedEnvironments::new(Err(crate::tensorlake::hosts::unanswered(
            "fixture status outage".into(),
        )));
        let transport = ScriptedTransport::new();
        transport.edit(local_id(&store).await, |script| script.reachable = false);
        transport.edit(host, |script| {
            script.owner_refusal = Some(farhelm_proto::HelmOwnerRefusal {
                tag: "ab12".into(),
                owner_revision: "owner-1".into(),
                connected: true,
                last_connected_at: 42,
            });
        });
        let manager = ConnectionManager::start_with_providers(
            store.clone(),
            transport.clone(),
            // Stop at the failed save so the test controls the next attempt.
            Cadence {
                connect_backoff: Vec::new(),
                ..Cadence::default()
            },
            Providers::with_tensorlake(sandboxes.clone()),
            Some(CredentialDelivery::detached(store.clone())),
        )
        .await
        .unwrap();
        let HostState::OwnedElsewhere {
            host_identity,
            owner,
            ..
        } = tokio::time::timeout(
            Duration::from_secs(5),
            manager.wait_for_state(host, |state| {
                matches!(state, HostState::OwnedElsewhere { .. })
            }),
        )
        .await
        .expect("the first hello should ask for Take over")
        .unwrap()
        else {
            unreachable!()
        };
        assert_eq!(recorded_identity(&store, host).await, None);
        store
            .conn()
            .call("seed delivery stamps", move |conn| {
                assert_eq!(
                    conn.execute(
                        "UPDATE hosts SET tensorlake_credential_delivery = ?1 WHERE id = ?2",
                        rusqlite::params![STAMPS, host],
                    )?,
                    1
                );
                conn.execute_batch(
                    "CREATE TRIGGER refuse_note BEFORE UPDATE OF tensorlake_credential_delivery
                     ON hosts BEGIN SELECT RAISE(ABORT, 'fixture refusal'); END;",
                )?;
                Ok(())
            })
            .await
            .unwrap();
        assert_eq!(transport.attempts(host).len(), 1);

        let mut published = status_receiver(&manager, host);
        let prior = published.borrow().refusal_attempt;
        manager
            .take_over(host, &host_identity, &owner.owner_revision)
            .unwrap();
        {
            let failed = tokio::time::timeout(
                Duration::from_secs(5),
                published.wait_for(|s| s.refusal_attempt > prior),
            )
            .await
            .expect("the failed save should settle")
            .unwrap();
            assert!(failed.takeover.is_some());
            let detail = &failed.connection_failure.as_ref().unwrap().detail;
            assert!(detail.contains("SSH started: no"), "{detail}");
            assert!(detail.contains("couldn't record locally"), "{detail}");
            assert_eq!(
                sandboxes.checks().len(),
                2,
                "both attempts asked for status"
            );
            assert!(!detail.contains("fixture status outage"), "{detail}");
        }
        assert_eq!(transport.attempts(host).len(), 1);

        // A second successful check of the database now has to find the
        // twin. Let the write succeed so its effects would be visible.
        store
            .conn()
            .call("allow delivery stamps", |conn| {
                conn.execute_batch("DROP TRIGGER refuse_note")?;
                Ok(())
            })
            .await
            .unwrap();
        let twin = store
            .add_ssh_host("twin.example", None, None)
            .await
            .unwrap();
        record_contact(&store, twin, &host_identity).await;
        assert!(manager.retry_now(host).await.unwrap());
        let state = tokio::time::timeout(
            Duration::from_secs(5),
            manager.wait_for_state(host, |state| matches!(state, HostState::Duplicate { .. })),
        )
        .await
        .expect("the approved attempt should find the new claimant")
        .unwrap();
        assert_eq!(
            state,
            HostState::Duplicate {
                twin,
                identity: host_identity
            }
        );
        assert_eq!(transport.attempts(host).len(), 1);
        store
            .conn()
            .call("read delivery stamps", move |conn| {
                let stamps: String = conn.query_row(
                    "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                    [host],
                    |row| row.get(0),
                )?;
                assert_eq!(stamps, STAMPS);
                Ok(())
            })
            .await
            .unwrap();
        manager.shutdown_and_wait().await;
    }

    /// Two registry entries reaching one host: the second must connect
    /// NOTHING and record nothing, so the host appears exactly once (under
    /// the entry that already owns it) while the duplicate entry stays
    /// visible as something to resolve.
    ///
    /// The twin is pre-recorded rather than raced into existence, so the
    /// test pins the detection rather than which of two concurrent actors
    /// happened to win.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_second_entry_reaching_a_known_identity_is_a_duplicate() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let first = store
                .add_ssh_host("host.example", None, None)
                .await
                .unwrap();
            record_contact(&store, first, "shared").await;
            let second = store
                .add_ssh_host("host.example.via-vpn", None, None)
                .await
                .unwrap();
            // The twin is deliberately unreachable: this test is about the
            // SECOND entry's decision, and a live twin would only add a
            // second connection to reason about.
            transport.set_script(
                first,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
            transport.set_script(
                second,
                Script {
                    identity: Some("shared".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let rows = fixture.store.list_hosts().await.unwrap();
        let (first, second) = (rows[1].id, rows[2].id);

        let state = fixture
            .manager
            .wait_for_state(second, |state| matches!(state, HostState::Duplicate { .. }))
            .await
            .expect("actor is running");
        assert_eq!(
            state,
            HostState::Duplicate {
                twin: first,
                identity: "shared".to_string(),
            }
        );
        assert!(
            status_client(&fixture.manager, second).is_none(),
            "a duplicate entry must hold no connection"
        );
        assert_eq!(
            recorded_identity(&fixture.store, second).await,
            None,
            "a duplicate must not record the identity; that would make the collision durable"
        );
        assert!(
            fixture.transport.browser_requests.borrow().is_empty(),
            "a duplicate cannot configure the other host's supervisor"
        );
    }

    /// A retry after failed setup must send the identity recorded on the
    /// first dial, even though the ladder started with an empty row. A
    /// changed identity blocks import even when another helm owns the new
    /// installation. An existing claim still takes priority over mismatch.
    #[farhelm_testtrace::test]
    async fn a_retry_after_failed_setup_sends_the_newly_recorded_identity() {
        for (reported, refused) in [("other", false), ("other", true), ("replacement", true)] {
            let gate = Arc::new(tokio::sync::Semaphore::new(0));
            let browser_gate = Some(Arc::clone(&gate));
            let cadence = Cadence {
                connect_backoff: vec![Duration::ZERO],
                ..Cadence::default()
            };
            let fixture = fixture(cadence, |store, transport| async move {
                let twin = store
                    .add_ssh_host("twin.example", None, None)
                    .await
                    .unwrap();
                record_contact(&store, twin, "other").await;
                transport.edit(twin, |script| script.reachable = false);
                let local = local_id(&store).await;
                assert_eq!(recorded_identity(&store, local).await, None);
                transport.set_script(
                    local,
                    Script {
                        identity: Some("original".into()),
                        browser_gate,
                        browser_error: Some("placement refused".into()),
                        ..Script::default()
                    },
                );
            })
            .await;
            let local = local_id(&fixture.store).await;
            let mut requests = fixture.transport.browser_requests.subscribe();
            let bound = Duration::from_secs(10);
            drop(
                tokio::time::timeout(
                    bound,
                    requests.wait_for(|log| log.contains(&(local, false))),
                )
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "no local browser setup, dials: {:?}",
                        fixture.transport.dials(local)
                    )
                })
                .unwrap(),
            );
            let rows = fixture.store.list_hosts().await.unwrap();
            assert_eq!(rows[0].host_identity.as_deref(), Some("original"));
            assert_eq!(rows[1].host_identity.as_deref(), Some("other"));
            assert_eq!(fixture.transport.dials(local).len(), 1);

            // Let setup fail only once the next hello will report a change.
            // An explicit Retry here would reload the row and hide the bug.
            let (observer, mut expected) = tokio::sync::mpsc::channel(1);
            fixture.transport.edit(local, |script| {
                script.observe_expected_identity = Some(observer);
                script.identity = Some(reported.into());
                script.owner_refusal = refused.then(|| farhelm_proto::HelmOwnerRefusal {
                    tag: "ab12".into(),
                    owner_revision: "owner-1".into(),
                    connected: true,
                    last_connected_at: 42,
                });
            });
            gate.add_permits(1);
            let settled = tokio::time::timeout(
                bound,
                fixture.manager.wait_for_state(local, |state| {
                    !matches!(state, HostState::Connecting { .. })
                }),
            )
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "local dials after setup: {:?}",
                    fixture.transport.dials(local)
                )
            })
            .expect("local actor is running");
            let expected_state = if reported == "other" {
                HostState::Duplicate {
                    twin: rows[1].id,
                    identity: "other".into(),
                }
            } else {
                HostState::IdentityMismatch {
                    recorded: "original".into(),
                    reported: reported.into(),
                }
            };
            assert_eq!(settled, expected_state);
            assert_eq!(
                tokio::time::timeout(bound, expected.recv())
                    .await
                    .expect("the peer never saw the retry hello"),
                Some(Some("original".into())),
                "the retry must identify the expected installation before claiming it"
            );
            assert_eq!(fixture.transport.dials(local).len(), 2);
            assert!(
                fixture
                    .manager
                    .has_unresolved_identity_conflict_for_row(&rows[0]),
                "the conflict must block import (reported={reported}, refused={refused})"
            );
            fixture.manager.shutdown_and_wait().await;
        }
    }

    /// Removing the other entry and pressing Retry resolves a duplicate,
    /// and nothing resolves it before the Retry.
    ///
    /// Why it matters: this is the remedy the duplicate message tells the
    /// user to take (R-JWFRY: remove that entry or change this one's
    /// destination, then press Retry), so it has to work end to end. The
    /// state has no timer of its own any more, so the entry must stay
    /// frozen until the Retry even though its cause is gone.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn retry_clears_a_duplicate_once_the_other_entry_is_gone() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let first = store
                .add_ssh_host("host.example", None, None)
                .await
                .unwrap();
            record_contact(&store, first, "shared").await;
            let second = store
                .add_ssh_host("host.example.via-vpn", None, None)
                .await
                .unwrap();
            transport.set_script(
                first,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
            transport.set_script(
                second,
                Script {
                    identity: Some("shared".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let rows = fixture.store.list_hosts().await.unwrap();
        let (first, second) = (rows[1].id, rows[2].id);
        fixture
            .manager
            .wait_for_state(second, |state| matches!(state, HostState::Duplicate { .. }))
            .await
            .expect("actor is running");

        fixture.store.remove_ssh_host(first).await.unwrap();
        fixture.manager.sync_registry().await.unwrap();
        // Let the actor run as long as it likes: the paused clock only
        // advances once its store work has drained, so a re-check or a dial
        // on any timer would get through within this window.
        assert!(
            tokio::time::timeout(
                REPROBE_INTERVAL * 3,
                fixture
                    .manager
                    .wait_for_state(second, HostState::is_connected),
            )
            .await
            .is_err(),
            "a duplicate waits for the user, however long its cause has been gone"
        );
        assert_eq!(
            fixture.transport.attempts(second).len(),
            1,
            "and it does not dial again before the Retry"
        );

        assert!(fixture.manager.retry_now(second).await.unwrap());
        let state = fixture
            .manager
            .wait_for_state(second, HostState::is_connected)
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::Connected { identity, .. }
                if identity.as_deref() == Some("shared")),
            "{state:?}"
        );
        assert_eq!(
            recorded_identity(&fixture.store, second).await,
            Some("shared".to_string()),
            "the surviving entry becomes the host's entry, identity and all"
        );
    }

    /// An adoption refused because another entry holds the identity turns
    /// the entry into a duplicate naming that entry.
    ///
    /// Why it matters: the natural order of a reinstall is that the old
    /// entry dials the reinstalled machine first and shows its adopt prompt,
    /// and the user then adds the machine again as a new entry. Checking the
    /// claim first in the store does not help that old entry, because a
    /// mismatch never dials again on its own, so its prompt stayed up and
    /// every adopt was refused. Spec: the refused adopt starts a new attempt,
    /// which the store answers as a duplicate of the new entry.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refused_adoption_of_a_claimed_identity_becomes_a_duplicate() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let old = store
                .add_ssh_host("reinstalled.example", None, None)
                .await
                .unwrap();
            record_contact(&store, old, "identity-before").await;
            transport.set_script(
                old,
                Script {
                    identity: Some("identity-after".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let old = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(old, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await
            .expect("actor is running");

        let readded = fixture
            .store
            .add_ssh_host("reinstalled.example.again", None, None)
            .await
            .unwrap();
        fixture.transport.set_script(
            readded,
            Script {
                identity: Some("identity-after".to_string()),
                ..Script::default()
            },
        );
        fixture.manager.sync_registry().await.unwrap();
        fixture
            .manager
            .wait_for_state(readded, HostState::is_connected)
            .await
            .expect("actor is running");

        fixture
            .manager
            .adopt(old, "identity-after")
            .await
            .expect_err("another entry holds the identity, so adoption is refused");
        let state = fixture
            .manager
            .wait_for_state(old, |state| matches!(state, HostState::Duplicate { .. }))
            .await
            .expect("actor is running");
        assert_eq!(
            state,
            HostState::Duplicate {
                twin: readded,
                identity: "identity-after".to_string(),
            }
        );
    }

    /// A duplicate never dials again on its own.
    ///
    /// "Connects nothing" is the whole content of the duplicate state, and
    /// it is a claim about the network, not about the state label:
    /// discovering the collision costs exactly one connection, and after
    /// that the entry waits for the user. A timer that dialed would mean two
    /// entries holding connections to one machine, which R-JWFRY forbids,
    /// in the one place it is hardest to notice, since the extra connection
    /// is invisible in the state. The dial count is pinned across several
    /// re-probe intervals, which is what distinguishes "not dialing" from
    /// "not dialing yet".
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_frozen_duplicate_never_dials_again_on_its_own() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let first = store
                .add_ssh_host("owner.example", None, None)
                .await
                .unwrap();
            record_contact(&store, first, "shared").await;
            let second = store
                .add_ssh_host("owner.example.via-vpn", None, None)
                .await
                .unwrap();
            transport.set_script(
                first,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
            transport.set_script(
                second,
                Script {
                    identity: Some("shared".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let second = fixture.store.list_hosts().await.unwrap()[2].id;
        fixture
            .manager
            .wait_for_state(second, |state| matches!(state, HostState::Duplicate { .. }))
            .await
            .expect("actor is running");
        assert_eq!(
            fixture.transport.attempts(second).len(),
            1,
            "learning the identity costs exactly one connection"
        );

        observe_dials_for(REPROBE_INTERVAL * 5).await;

        assert_eq!(
            fixture.transport.attempts(second).len(),
            1,
            "a duplicate must not dial again until the user asks"
        );
        assert!(
            matches!(
                fixture.manager.state(second),
                Some(HostState::Duplicate { .. })
            ),
            "and it must still be a duplicate, since the twin is still there"
        );
        assert!(
            status_client(&fixture.manager, second).is_none(),
            "a duplicate holds no connection while it waits"
        );
    }

    /// A duplicate resolved by EDITING it rather than by removing its twin:
    /// the twin stays exactly where it is, and the duplicate entry is
    /// pointed somewhere else.
    ///
    /// This is the other half of "edit it or remove it", and it was the
    /// broken half: a duplicate actor re-evaluated its freeze before
    /// reloading its row, so an edited duplicate went on re-checking a
    /// question about the destination it no longer pointed at, forever,
    /// while its twin lived. Reloading the row first — and treating the
    /// edit as a reconfiguration that clears the freeze — is what makes the
    /// resolution the user was offered actually work.
    ///
    /// The scripted peer's identity is changed together with the
    /// destination, which is what "this address is a different machine"
    /// means for a transport keyed by row rather than by address.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn editing_a_duplicates_destination_resolves_it_while_the_twin_lives() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let first = store
                .add_ssh_host("host.example", None, None)
                .await
                .unwrap();
            record_contact(&store, first, "shared").await;
            let second = store
                .add_ssh_host("host.example.via-vpn", None, None)
                .await
                .unwrap();
            // The twin is up and stays up for the whole test: the point is
            // that the duplicate resolves WITHOUT it going away.
            transport.set_script(
                first,
                Script {
                    identity: Some("shared".to_string()),
                    ..Script::default()
                },
            );
            transport.set_script(
                second,
                Script {
                    identity: Some("shared".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let rows = fixture.store.list_hosts().await.unwrap();
        let (first, second) = (rows[1].id, rows[2].id);
        fixture
            .manager
            .wait_for_state(second, |state| matches!(state, HostState::Duplicate { .. }))
            .await
            .expect("actor is running");

        fixture.transport.edit(second, |script| {
            script.identity = Some("its-own-identity".to_string())
        });
        fixture
            .store
            .update_ssh_destination(second, "the-other-machine.example")
            .await
            .expect("point the duplicate somewhere else");
        fixture.manager.sync_registry().await.unwrap();

        let state = fixture
            .manager
            .wait_for_state(second, HostState::is_connected)
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::Connected { identity, .. }
                if identity.as_deref() == Some("its-own-identity")),
            "the edited entry must connect to its new destination: {state:?}"
        );
        assert_eq!(
            recorded_identity(&fixture.store, first).await,
            Some("shared".to_string()),
            "the twin must be entirely undisturbed by the other entry's edit"
        );
        assert!(
            fixture
                .manager
                .state(first)
                .is_some_and(|state| state.is_connected()),
            "the twin must still be connected"
        );
    }

    /// A retarget that lands while the initial duplicate answer is waiting to
    /// publish must keep the manager's new row state and retry the new
    /// destination with a fresh active window.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn retargeting_during_duplicate_attempt_drops_the_stale_freeze() {
        let old_destination = "duplicate-old.example";
        let new_destination = "duplicate-new.example";
        let (fixture, gate) = fixture_before_start(
            Cadence::default(),
            |store, transport| async move {
                let first = store
                    .add_ssh_host("duplicate-owner.example", None, None)
                    .await
                    .unwrap();
                record_contact(&store, first, "shared").await;
                let second = store
                    .add_ssh_host(old_destination, None, None)
                    .await
                    .unwrap();
                transport.set_script(
                    first,
                    Script {
                        reachable: false,
                        ..Script::default()
                    },
                );
                transport.set_script(
                    second,
                    Script {
                        identity: Some("shared".to_string()),
                        ..Script::default()
                    },
                );
            },
            |manager| install_duplicate_gate(manager, old_destination),
        )
        .await;
        let rows = fixture.store.list_hosts().await.unwrap();
        let second = rows[2].id;
        let mut status = status_receiver(&fixture.manager, second);
        let _ = status.borrow_and_update();

        // The gate is after the duplicate answer settles but before the
        // post-attempt arm publishes it, so the edit and its nudge are known
        // to the actor at exactly the publication boundary.
        gate.reached.notified().await;
        fixture.transport.edit(second, |script| {
            script.reachable = false;
            script.identity = Some("edited-identity".to_string());
        });
        fixture
            .store
            .update_ssh_destination(second, new_destination)
            .await
            .expect("retarget the duplicate entry");
        fixture.manager.sync_registry().await.unwrap();
        clear_duplicate_gate(&fixture.manager);
        gate.release.notify_one();

        let mut saw_unreachable = false;
        while !saw_unreachable {
            status
                .changed()
                .await
                .expect("the duplicate actor is still running");
            let state = status.borrow().state.clone();
            assert!(
                !matches!(state, HostState::Duplicate { .. }),
                "the stale duplicate state must not be republished after the retarget"
            );
            saw_unreachable = matches!(state, HostState::Unreachable { .. });
        }

        let attempts = fixture.transport.wait_for_attempts(second, 8).await;
        assert_eq!(
            seconds(&attempts),
            vec![0, 0, 1, 3, 7, 15, 30, 60],
            "the edited destination must receive a fresh active window"
        );
        assert_eq!(
            fixture.transport.dialed_destinations(second),
            [old_destination.to_string()]
                .into_iter()
                .chain(std::iter::repeat_n(new_destination.to_string(), 7))
                .collect::<Vec<_>>(),
            "every retry after the edit must use the edited destination"
        );
    }

    /// A refresh whose publish races a retarget does not republish the
    /// connection the retarget withdrew.
    ///
    /// Why it matters: the refresh loop checks for a pending retarget and
    /// then publishes as a separate step. A retarget landing between the two
    /// had its withdrawal undone: the old connection was published again,
    /// routable and with a fresh connection token, until the loop's next
    /// pass noticed the retarget. A session operation sent in that interval
    /// would reach the machine the user had just stopped pointing at.
    /// Specified: with the refresh held after its check, a retarget withdraws
    /// the client; once released, the connection token stays the one the
    /// retarget minted until the new destination's dial settles (it fails
    /// here, so no new connection mints another). The token is the detector:
    /// the status channel only delivers its latest value, and the actor's
    /// next pass overwrites a bad publish before this test runs again, so
    /// the check that no delivered status carries the old client is only a
    /// backstop.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refresh_racing_a_retarget_cannot_republish_the_old_connection() {
        let old_destination = "refresh-old.example";
        let new_destination = "refresh-new.example";
        let (fixture, gate) = fixture_before_start(
            Cadence::default(),
            |store, transport| async move {
                let host = store
                    .add_ssh_host(old_destination, None, None)
                    .await
                    .unwrap();
                transport.set_script(host, Script::default());
            },
            |manager| install_gate(&manager.refresh_gate, old_destination),
        )
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let mut status = status_receiver(&fixture.manager, host);

        gate.reached.notified().await;
        let old_client = status_client(&fixture.manager, host)
            .expect("test premise: the connection is published before its first refresh publishes");
        fixture
            .transport
            .edit(host, |script| script.reachable = false);
        fixture
            .store
            .update_ssh_destination(host, new_destination)
            .await
            .expect("retarget the host");
        fixture.manager.sync_registry().await.unwrap();
        let after_retarget = {
            let published = status.borrow_and_update();
            assert!(
                published.client.is_none(),
                "test premise: the retarget withdrew the published client"
            );
            published.incarnation
        };
        *fixture
            .manager
            .refresh_gate
            .lock()
            .expect("publication gate mutex poisoned") = None;
        gate.release.notify_one();

        loop {
            status
                .changed()
                .await
                .expect("the retargeted actor is still running");
            let published = status.borrow().clone();
            assert!(
                !published
                    .client
                    .as_ref()
                    .is_some_and(|client| Arc::ptr_eq(client, &old_client)),
                "the withdrawn connection must not be published again"
            );
            assert_eq!(
                published.incarnation, after_retarget,
                "no publish after the retarget may mint a connection token"
            );
            if matches!(published.state, HostState::Unreachable { .. }) {
                break;
            }
        }
    }

    /// A new connection's first publish that races a retarget does not make
    /// the old destination's connection routable.
    ///
    /// Why it matters: the actor checks a settled dial for a pending retarget
    /// and then publishes the new connection as a separate step. A retarget
    /// landing between them was overwritten by a connection to the old
    /// destination that nothing had retired, so a session operation in that
    /// interval reached the machine the user had stopped pointing at.
    /// Specified: with the actor held after the dial's check, a retarget's
    /// token stays the published one, and no client is published, until the
    /// new destination's dial settles (it fails here).
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_connect_racing_a_retarget_cannot_publish_the_old_connection() {
        let old_destination = "connect-old.example";
        let new_destination = "connect-new.example";
        let (fixture, gate) = fixture_before_start(
            Cadence::default(),
            |store, transport| async move {
                let host = store
                    .add_ssh_host(old_destination, None, None)
                    .await
                    .unwrap();
                transport.set_script(host, Script::default());
            },
            |manager| install_gate(&manager.connect_gate, old_destination),
        )
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let mut status = status_receiver(&fixture.manager, host);

        gate.reached.notified().await;
        fixture
            .transport
            .edit(host, |script| script.reachable = false);
        fixture
            .store
            .update_ssh_destination(host, new_destination)
            .await
            .expect("retarget the host");
        fixture.manager.sync_registry().await.unwrap();
        let after_retarget = {
            let published = status.borrow_and_update();
            assert!(
                published.client.is_none(),
                "test premise: no connection is published while the actor is held"
            );
            published.incarnation
        };
        *fixture
            .manager
            .connect_gate
            .lock()
            .expect("publication gate mutex poisoned") = None;
        gate.release.notify_one();

        loop {
            status
                .changed()
                .await
                .expect("the retargeted actor is still running");
            let published = status.borrow().clone();
            assert_eq!(
                published.incarnation, after_retarget,
                "the old destination's connection must not be published over the retarget"
            );
            // A backstop like the refresh test's: a short-lived publish is
            // overwritten before this sees it, and the token is the detector.
            assert!(
                published.client.is_none(),
                "no connection may be published before the new destination answers"
            );
            if matches!(published.state, HostState::Unreachable { .. }) {
                break;
            }
        }
    }

    // ---- Session refresh ----------------------------------------------

    /// A refresh takes the supervisor's whole list in one reply and
    /// replaces the whole cache slice with it — PLAN_M6.md item 5's
    /// drain-then-replace, minus the drain.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refresh_replaces_the_cache_with_the_whole_list() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("busy.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: (0..5).map(|n| session(&format!("s{n}"), 100 - n)).collect(),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        assert!(
            matches!(
                state,
                HostState::Connected {
                    last_refresh: RefreshHealth::Ok { sessions: 5 },
                    ..
                }
            ),
            "{state:?}"
        );
        let ids: Vec<String> = fixture
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(
            ids,
            vec!["s0", "s1", "s2", "s3", "s4"],
            "every listed session must land in the cache"
        );
    }

    /// Unknown must inhibit suspension even when the cache keeps showing
    /// Idle. A second Idle then starts a new interval without needing a
    /// visible change to the cached row. Keeping a shell tab open throughout
    /// must not prevent the clock from restarting.
    #[farhelm_testtrace::test]
    async fn raw_unknown_breaks_idle_even_when_the_cache_keeps_idle() {
        let mut idle = session("one", 100);
        idle.status = SessionStatus::Idle;
        idle.tabs.push(farhelm_proto::TabInfo {
            id: "shell".into(),
            number: None,
        });
        let harness = crate::rest_harness::helm_listing(vec![idle]).await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        let activity = || harness.manager.activity().snapshot(host);
        assert!(!activity().listing_blocked);
        harness.fleet.edit(host, |script| {
            script.sessions[0].status = SessionStatus::Unknown
        });
        harness.refresh_to_completion(host).await;
        let blocked = activity();
        assert!(blocked.listing_blocked);
        assert_eq!(
            harness.store.cached_sessions(host).await.unwrap()[0].status,
            SessionStatus::Idle
        );
        harness.fleet.edit(host, |script| {
            script.sessions[0].status = SessionStatus::Idle
        });
        harness.refresh_to_completion(host).await;
        let cleared = activity();
        assert!(!cleared.listing_blocked);
        assert!(cleared.generation > blocked.generation);
    }

    /// A supervisor's `truncated: true` reaches the published snapshot AND
    /// the host's registry row, and both keep saying so across a failed
    /// refresh.
    ///
    /// The flag's journey is the one piece of state machinery the whole-
    /// list change added, and it is what every client's cut-list notice
    /// (R-39S32) hangs on. Pinned through the actor rather than at
    /// `drain_sessions` alone because the actor is where the word could be
    /// dropped (a `RefreshStep` built without it) or wrongly cleared (a
    /// failed refresh that reset it), and neither shows at the drain.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_supervisors_cap_flag_is_published_and_persisted_and_kept_across_a_failed_refresh() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("capped.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("only", 100)],
                    truncated: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        let published = || fixture.manager.status(host).expect("actor").list_truncated;
        let persisted = async || {
            fixture
                .store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id == host)
                .unwrap()
                .cache_truncated
        };
        assert!(published(), "the snapshot carries the supervisor's word");
        assert!(persisted().await, "and so does the host's registry row");

        // A refresh that fails produces no word at all, and must not be
        // read as "not cut": the rows being served are still the cut ones.
        fixture.transport.edit(host, |script| {
            script.list_error = Some("a session record is too large to send".to_string());
        });
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Failed { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        assert!(published(), "a failed refresh keeps the previous word");
        assert!(
            persisted().await,
            "in the registry row as well as the snapshot"
        );

        // And a later UNCUT reply clears it everywhere — the guard against
        // a sticky `|=` implementation, which every assertion above would
        // wave through. The script gains a second session so the Ok state
        // this leg waits for is unambiguously the new refresh's.
        fixture.transport.edit(host, |script| {
            script.list_error = None;
            script.truncated = false;
            script.sessions = vec![session("only", 100), session("second", 90)];
        });
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { sessions: 2 },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        assert!(
            !published(),
            "an uncut reply clears the published word; the flag is the last drain's, not sticky"
        );
        assert!(!persisted().await, "and the registry row clears with it");
    }

    /// A failed refresh must NOT wipe the cache.
    ///
    /// This is the difference between "we could not reach the list just
    /// now" and "this host genuinely has no sessions", and the stale list
    /// is exactly what a user falls back to when a host is having trouble
    /// — so wiping on failure would destroy the data at the moment it
    /// becomes the only data there is. The failure modelled here is the
    /// real one PLAN_M6.md names: the supervisor's `Internal` refusal for a
    /// record too large to ship.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_failed_refresh_keeps_the_previous_cache() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store.add_ssh_host("fat.example", None, None).await.unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("kept-a", 200), session("kept-b", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        fixture.transport.edit(host, |script| {
            script.list_error = Some("a session record is too large to send".to_string());
        });

        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Failed { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::Connected { last_refresh: RefreshHealth::Failed { error }, .. }
                if error.contains("too large")),
            "the refusal's own words must survive into the state: {state:?}"
        );
        assert!(
            state.is_connected(),
            "a failed refresh is not a lost connection"
        );
        let ids: Vec<String> = fixture
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(
            ids,
            vec!["kept-a", "kept-b"],
            "the previous cache must survive a failed refresh untouched"
        );
    }

    /// The race the store's identity-bound cache write was built for, run
    /// end to end through the manager: a refresh produced under an
    /// identity that has since been superseded must be REFUSED, not
    /// allowed to repopulate the cache an adoption just purged — and the
    /// CONNECTION that produced it must then go.
    ///
    /// The teardown half is the regression this test exists for. A
    /// connection whose identity is no longer the row's cannot ever cache
    /// again: every refresh it makes will be refused for the same reason,
    /// so leaving it up produces a host that reads as healthily connected
    /// while its stale list silently stops advancing, forever. Dropping it
    /// re-asks the identity question against the row as it now stands,
    /// which here is a genuine mismatch (the peer still reports the
    /// superseded identity) and surfaces as the freeze a user can act on.
    ///
    /// Driving it through the manager rather than the store alone is the
    /// point — the store's own test proves the check exists, this one
    /// proves the connection actor is actually subject to it, which is
    /// where a real deployment would find out otherwise.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refresh_under_a_superseded_identity_tears_the_connection_down() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("adopted.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("identity-old".to_string()),
                    sessions: vec![session("stale", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        assert_eq!(fixture.store.cached_sessions(host).await.unwrap().len(), 1);

        // The user adopts a new identity while the connection above is
        // still live and still refreshing under the old one. The purge is
        // part of that same transaction.
        let row = fixture.store.list_hosts().await.unwrap()[1].clone();
        fixture
            .store
            .adopt_identity(host, &DialedAs::of(&row), "identity-old", "identity-new")
            .await
            .unwrap();
        assert!(
            fixture
                .store
                .cached_sessions(host)
                .await
                .unwrap()
                .is_empty()
        );

        // The refused write ends the connection, and the reconnection
        // behind it re-asks the identity question — which the peer answers
        // with the identity the user just superseded, so the host lands in
        // the mismatch freeze rather than back in a doomed Connected.
        // Waiting on THAT rather than on the intervening failed-refresh
        // state is deliberate: the failure is published, but a `watch`
        // keeps only the newest value, so asserting on an intermediate one
        // would be asserting on a race.
        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await
            .expect("actor is running");
        assert_eq!(
            state,
            HostState::IdentityMismatch {
                recorded: "identity-new".to_string(),
                reported: "identity-old".to_string(),
            },
            "the reconnection must surface the mismatch the adoption created"
        );
        assert!(
            status_client(&fixture.manager, host).is_none(),
            "the connection that can no longer cache must not stay routable"
        );
        assert!(
            fixture
                .store
                .cached_sessions(host)
                .await
                .unwrap()
                .is_empty(),
            "the superseded identity's refresh must not repopulate the purged cache"
        );
    }

    /// A connected host whose registry row is deleted without stopping its
    /// actor must stop serving and retire at its next refresh.
    ///
    /// Such a row is refused by every later cache write (`HostNotFound`),
    /// and the actor only re-reads its row between connections. Before, the
    /// refusal was recorded as an ordinary failed refresh, so the host stayed
    /// `Connected`, kept its transport open, and kept answering for a host
    /// the registry no longer had, until some unrelated reconcile dropped it.
    /// Ending the connection sends the actor back to the row reload, which
    /// retires it.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refresh_for_a_deleted_row_ends_the_connection_and_retires() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("removed.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("identity-removed".to_string()),
                    sessions: vec![session("orphan", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        // Deleted behind the actor's back: the store alone, no stop_actor.
        fixture.store.remove_ssh_host(host).await.unwrap();

        // Bounded, on the paused clock, so a connection that never ends
        // fails this test instead of hanging it: the refresh loop keeps
        // timers armed, so virtual time runs through many refresh
        // intervals before the bound fires.
        tokio::time::timeout(
            Duration::from_secs(24 * 60 * 60),
            fixture
                .manager
                .wait_for_state(host, |state| matches!(state, HostState::Retired { .. })),
        )
        .await
        .expect("a refresh refused for a deleted row must end the connection")
        .expect("the actor is still in the map, retired");
        assert!(
            status_client(&fixture.manager, host).is_none(),
            "a host the registry no longer has must not stay routable"
        );
    }

    /// A supervisor that reports no identity at all — a construction with
    /// no standing to mint one, not an old build, which the protocol
    /// version gate refuses whatever it reports — is still
    /// usable: it connects and its list still walks, but it writes no
    /// cache, because there is nothing to bind a cache write to.
    ///
    /// Worth pinning because the tempting alternative, synthesizing an
    /// identity so the cache "works", would make every such host look
    /// permanently identified under a value the host itself has never
    /// heard of.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_host_reporting_no_identity_connects_but_caches_nothing() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("ancient.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: None,
                    sessions: vec![session("a", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::Connected { identity: None, .. }),
            "{state:?}"
        );
        assert_eq!(recorded_identity(&fixture.store, host).await, None);
        assert_eq!(
            &*fixture.transport.browser_requests.borrow(),
            &[(host, true)],
            "identity-less accepted peers still need remote browser placement"
        );
        assert!(
            fixture
                .store
                .cached_sessions(host)
                .await
                .unwrap()
                .is_empty(),
            "an unidentified host must not write cache rows nothing could ever validate"
        );
    }

    /// A connected host that stops answering `ListSessions` — without
    /// closing anything — must not park the actor.
    ///
    /// The nastiest of the stalls, because every layer below looks healthy:
    /// the transport is open, the peer is reading, nothing errors, and the
    /// host reads as connected while its cached list quietly stops
    /// advancing forever. Expiry drops the connection so the ordinary loss
    /// path runs, and the previous cache — the whole reason the cache
    /// exists — is left exactly as it was.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_host_that_stops_answering_its_list_is_dropped_and_keeps_its_cache() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("mute-list.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("kept", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        // The peer goes silent: it still reads, it still holds the
        // connection open, it simply never answers again.
        fixture
            .transport
            .edit(host, |script| script.silent_list = true);

        // The connection is dropped at the refresh deadline and the actor
        // re-enters its connect path, which dials again.
        fixture.transport.wait_for_closures(host, 1).await;
        let attempts = fixture.transport.wait_for_attempts(host, 2).await;
        assert_eq!(
            seconds(&attempts)[1] - seconds(&attempts)[0],
            REFRESH_TIMEOUT.as_secs() + REFRESH_INTERVAL.as_secs(),
            "the redial must follow the refresh deadline, not some other clock"
        );
        let ids: Vec<String> = fixture
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(
            ids,
            vec!["kept"],
            "a host that went silent must keep the list it last gave us"
        );
    }

    /// A connection lost MID-WALK, between two pages, must leave the whole
    /// previous cache intact — not the pages that happened to arrive.
    ///
    /// The wholesale-replacement contract makes this a real risk rather
    /// than a theoretical one: a walk that wrote what it had so far would
    /// replace a complete list with a partial one, and the resulting stale
    /// view would be missing exactly the sessions that were listed last.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_connection_lost_during_a_refresh_keeps_the_previous_cache() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store.add_ssh_host("cut.example", None, None).await.unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("a", 300), session("b", 200), session("c", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        // From here on the peer dies instead of answering, so every later
        // refresh ends with no reply at all.
        fixture
            .transport
            .edit(host, |script| script.close_on_list = true);

        fixture.transport.wait_for_attempts(host, 2).await;
        fixture
            .manager
            .wait_for_state(host, |state| !state.is_connected())
            .await
            .expect("actor is running");
        let ids: Vec<String> = fixture
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(
            ids,
            vec!["a", "b", "c"],
            "a refresh that never got its reply must leave the previous cache whole"
        );
    }

    /// A list that grows past `farhelm_proto::LIST_SESSIONS_CAP` is a
    /// refused refresh like any other: the cache the host last gave us
    /// survives.
    ///
    /// Pinned through the actor rather than only at [`drain_sessions`]
    /// because the bound's WHOLE value is what it does to the connection —
    /// a walk that gave up but then wiped the cache, or dropped the
    /// connection, would satisfy the drain's own test and still be wrong
    /// here.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refresh_past_the_session_ceiling_keeps_the_previous_cache() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("huge.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("kept", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        // One session past the cap, which a conforming supervisor would
        // never send: the scripted peer serves its list uncut precisely so
        // this side's ingress check is what gets exercised.
        fixture.transport.edit(host, |script| {
            script.sessions = (0..=farhelm_proto::LIST_SESSIONS_CAP)
                .map(|n| session(&format!("many-{n}"), 1_000_000 - n as i64))
                .collect();
        });

        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Failed { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        assert!(
            matches!(&state, HostState::Connected { last_refresh: RefreshHealth::Failed { error }, .. }
                if error.contains(&farhelm_proto::LIST_SESSIONS_CAP.to_string())),
            "the refusal must name the ceiling: {state:?}"
        );
        assert!(
            state.is_connected(),
            "exceeding the ceiling is a failed refresh, not a lost connection"
        );
        let ids: Vec<String> = fixture
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(ids, vec!["kept"], "the previous cache must survive intact");
    }

    /// Why: a list refresh used to check only an id's length and uniqueness,
    /// while a create's reply also refused empty and control-character ids,
    /// and neither refused `.` or `..`, which the old browser client's
    /// percent-encoding could not keep from resolving as a dot segment (the
    /// desktop app's `ApiPath` refuses them outright). Spec: a listing that
    /// contains any id breaking `session_cache::session_id_problem`'s rule is
    /// a refused refresh, naming the problem, and the host's previous cache
    /// survives intact (dropping just the bad row would read that session as
    /// ended).
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refresh_listing_an_unusable_session_id_keeps_the_previous_cache() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("badid.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("kept", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        let refreshed_ok = |state: &HostState| {
            matches!(
                state,
                HostState::Connected {
                    last_refresh: RefreshHealth::Ok { .. },
                    ..
                }
            )
        };
        fixture
            .manager
            .wait_for_state(host, refreshed_ok)
            .await
            .expect("actor is running");

        for (bad, problem) in [
            ("", "empty"),
            ("a\nb", "control characters"),
            (".", "dot segment"),
            ("..", "dot segment"),
        ] {
            fixture.transport.edit(host, |script| {
                // A good row the cache does not have yet, beside the bad
                // one: a cache of only "kept" afterwards then means the
                // list was refused whole, not filtered.
                script.sessions = vec![
                    session("kept", 100),
                    session("fresh", 150),
                    session(bad, 200),
                ];
            });
            let state = fixture
                .manager
                .wait_for_state(host, |state| {
                    matches!(
                        state,
                        HostState::Connected {
                            last_refresh: RefreshHealth::Failed { .. },
                            ..
                        }
                    )
                })
                .await
                .expect("actor is running");
            assert!(
                matches!(&state, HostState::Connected { last_refresh: RefreshHealth::Failed { error }, .. }
                    if error.contains(problem)),
                "the refusal of {bad:?} must name the problem: {state:?}"
            );
            let ids: Vec<String> = fixture
                .store
                .cached_sessions(host)
                .await
                .unwrap()
                .into_iter()
                .map(|s| s.id)
                .collect();
            assert_eq!(
                ids,
                vec!["kept"],
                "{bad:?}: the previous cache must survive intact"
            );

            // Back to a clean list so the next case starts from a healthy
            // refresh rather than an already-failed one.
            fixture.transport.edit(host, |script| {
                script.sessions = vec![session("kept", 100)];
            });
            fixture
                .manager
                .wait_for_state(host, refreshed_ok)
                .await
                .expect("actor is running");
        }
    }

    /// A live host's list is replaced WHOLESALE on the next refresh tick,
    /// and not before it.
    ///
    /// Two claims, and the second is the one that needs a paused clock: a
    /// cache that updated the moment the far side changed would mean
    /// something other than the refresh cadence is writing it, and a cache
    /// that never dropped the sessions missing from the new list would mean
    /// the replacement is really an upsert. Sessions that VANISH are what
    /// separates the two.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_periodic_refresh_replaces_the_cached_list_wholesale() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("churn.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: vec![session("gone-soon", 200), session("stays", 100)],
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { sessions: 2 },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        fixture.transport.edit(host, |script| {
            script.sessions = vec![session("stays", 100), session("brand-new", 50)]
        });
        assert_eq!(
            cached_ids(&fixture.store, host).await,
            vec!["gone-soon", "stays"],
            "the cache must not change until a refresh actually runs"
        );

        // The tick lands at the refresh cadence; waiting for the CONTENT
        // rather than for a state is what makes this immune to which
        // publish happened to be observed (both lists are two entries long,
        // so the states are indistinguishable).
        let deadline = tokio::time::Instant::now() + REFRESH_INTERVAL * 4;
        loop {
            if cached_ids(&fixture.store, host).await == vec!["stays", "brand-new"] {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the next refresh tick must replace the whole list, got {:?}",
                cached_ids(&fixture.store, host).await
            );
            // sleep-ok: poll exact cache contents under the paused clock; equal counts cannot prove refresh.
            tokio::time::sleep(REFRESH_INTERVAL / 2).await;
        }
    }

    /// A refresh is exactly ONE `ListSessions`, however long the list.
    ///
    /// A contract about what goes OUT, which no state assertion can see,
    /// and one that matters beyond tidiness: every request has the
    /// supervisor build its whole session list (see [`drain_sessions`]). A
    /// drain that asked twice — to confirm a count, say — would double that
    /// cost on every host on every refresh.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_refresh_is_one_list_request() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("paged.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    sessions: (0..5).map(|n| session(&format!("s{n}"), 100 - n)).collect(),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { sessions: 5 },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");

        // The first successful refresh has just been observed and the next
        // tick is paused-clock time away, so the log holds exactly that
        // refresh's traffic.
        let requests = fixture.transport.requests(host);
        assert_eq!(
            requests,
            vec![host],
            "one refresh must be one request: {requests:?}"
        );
    }

    // ---- Registry reconciliation and the local row ---------------------

    /// `sync_registry` is the primary reconciliation path — the one a
    /// caller invokes after any registry change — and it must decide which
    /// actors exist: a newly added host gains one, a removed host loses
    /// one, and snapshots come back in registry order with the local row
    /// first. (An actor can also retire itself when it finds its own row
    /// gone, which is the backstop `HostActor::run` documents; that path is
    /// not what this pins.)
    #[farhelm_testtrace::test(start_paused = true)]
    async fn sync_registry_starts_and_stops_actors_to_match_the_registry() {
        let fixture = fixture(Cadence::default(), |_store, transport| async move {
            transport.set_script(
                1,
                Script {
                    reachable: false,
                    ..Script::default()
                },
            );
        })
        .await;
        let local = local_id(&fixture.store).await;
        assert_eq!(
            fixture
                .manager
                .snapshots()
                .into_iter()
                .map(|s| (s.id, s.kind, s.destination))
                .collect::<Vec<_>>(),
            vec![(local, HostKind::Local, None)],
            "a fresh registry has exactly the reserved local row"
        );

        let added = fixture
            .store
            .add_ssh_host("added.example", None, None)
            .await
            .unwrap();
        fixture.transport.set_script(
            added,
            Script {
                reachable: false,
                ..Script::default()
            },
        );
        fixture.manager.sync_registry().await.unwrap();
        assert_eq!(
            fixture
                .manager
                .snapshots()
                .into_iter()
                .map(|s| (s.id, s.destination))
                .collect::<Vec<_>>(),
            vec![(local, None), (added, Some("added.example".to_string()))]
        );

        fixture.store.remove_ssh_host(added).await.unwrap();
        fixture.manager.sync_registry().await.unwrap();
        assert!(fixture.manager.state(added).is_none());
        assert_eq!(fixture.manager.snapshots().len(), 1);
    }

    /// The local row with no supervisor running must be honestly
    /// distinguished from a generic unreachable host, because it is the
    /// one case whose remedy is something the user does on the machine they
    /// are already sitting at (with the desktop app, quitting it and opening
    /// it again), never an offer to install. Its recorded error names no
    /// hand-start command: the desktop app starts the helm's own machine's
    /// supervisor when it opens, so `farhelm supervisor run` is the wrong fix
    /// there, and the dial (`farhelm_common::supervisor_socket::connect`) leaves
    /// the remedy to its caller.
    ///
    /// Runs against the REAL [`SystemTransport`] and a genuinely empty
    /// state directory, not a scripted peer: the whole claim is about how
    /// a real unix-socket dial failure is classified, which a script could
    /// only assert about itself.
    #[farhelm_testtrace::test]
    async fn the_local_row_with_no_supervisor_says_so() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db"))
            .await
            .expect("open store");
        let manager = ConnectionManager::start(
            store.clone(),
            Arc::new(SystemTransport::new(dir.path())),
            Cadence {
                // No ladder and a short re-probe: this test is about the
                // classification, and there is nothing to wait for. The
                // deadlines stay at their production values — nothing here
                // is supposed to reach them, and a short one would only be
                // able to mask the classification with a timeout.
                connect_backoff: Vec::new(),
                reprobe: Duration::from_millis(50),
                refresh: Duration::from_millis(50),
                ..Cadence::default()
            },
        )
        .await
        .expect("start manager");
        let local = local_id(&store).await;

        let state = tokio::time::timeout(
            Duration::from_secs(10),
            manager.wait_for_state(local, |state| {
                matches!(state, HostState::Unreachable { .. })
            }),
        )
        .await
        .expect("the local row must reach unreachable promptly")
        .expect("actor is running");
        let HostState::Unreachable {
            cause: UnreachableCause::LocalSupervisorNotRunning,
            last_error,
        } = &state
        else {
            panic!("an absent local socket must be classified as no local supervisor: {state:?}");
        };
        assert!(
            last_error.contains("supervisor does not appear to be running"),
            "the error must say no supervisor answered: {last_error}"
        );
        assert!(
            !last_error.contains("farhelm supervisor run"),
            "the local row's error must name no hand-start command: {last_error}"
        );
    }

    /// `sync_registry`'s reconciliation must reach the ACTORS, not just the
    /// map they are listed in.
    ///
    /// The map-level version of this claim (an entry appears, an entry
    /// disappears) is already pinned above, and it is the weaker half: an
    /// added actor that never dialed and a removed actor that kept dialing
    /// would both satisfy it. This one watches the transport instead — the
    /// added host is really connected to, and the removed host's peer
    /// really sees its connection close and is never dialed again.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn sync_registry_starts_and_stops_the_actors_work_not_just_their_entries() {
        let fixture = fixture(Cadence::default(), |_store, _transport| async {}).await;

        let added = fixture
            .store
            .add_ssh_host("arrives.example", None, None)
            .await
            .unwrap();
        fixture.transport.set_script(added, Script::default());
        fixture.manager.sync_registry().await.unwrap();

        fixture
            .manager
            .wait_for_state(added, HostState::is_connected)
            .await
            .expect("the added host must get a working actor");
        let dials_while_registered = fixture.transport.attempts(added).len();

        fixture.store.remove_ssh_host(added).await.unwrap();
        fixture.manager.sync_registry().await.unwrap();

        // The far side observes the close — the only evidence that the
        // connection went away rather than merely being forgotten about.
        fixture.transport.wait_for_closures(added, 1).await;
        assert!(fixture.manager.state(added).is_none());
        // Well past several re-probe intervals, nothing further is dialed.
        observe_dials_for(REPROBE_INTERVAL * 3).await;
        assert_eq!(
            fixture.transport.attempts(added).len(),
            dials_while_registered,
            "a removed host's actor must stop attempting, not merely stop being listed"
        );
    }

    /// Removing an actor retires its transport even when a caller retained
    /// the client it had published.
    ///
    /// The registry-reconcile and direct-removal paths both discard an actor.
    /// A retained clone used to keep the peer transport serving after either
    /// path, so the peer's observed closure is the consumer boundary this
    /// test protects rather than a check that an internal map entry vanished.
    /// Both paths must also forget just this host's late successes. Those
    /// live outside the actor, so retirement alone would leave them behind.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn removing_an_actor_retires_a_retained_published_client() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            for destination in ["reconcile-remove.example", "direct-remove.example"] {
                let host = store.add_ssh_host(destination, None, None).await.unwrap();
                // These are independent peers, not duplicate routes to one
                // supervisor; both must publish a client before removal.
                transport.set_script(
                    host,
                    Script {
                        identity: Some(destination.to_string()),
                        ..Script::default()
                    },
                );
            }
        })
        .await;
        let rows = fixture.store.list_hosts().await.unwrap();
        let (reconciled, direct) = (rows[1].id, rows[2].id);
        for host in [reconciled, direct] {
            let refreshed = tokio::time::timeout(
                Duration::from_secs(10),
                fixture.manager.wait_for_state(host, |state| {
                    matches!(
                        state,
                        HostState::Connected {
                            last_refresh: RefreshHealth::Ok { sessions: 0 },
                            ..
                        }
                    )
                }),
            )
            .await;
            assert!(
                matches!(refreshed, Ok(Some(_))),
                "the removal fixture must finish its initial refresh; host={host}, status={:?}",
                fixture.manager.state(host)
            );
        }
        let retained_reconciled = status_client(&fixture.manager, reconciled)
            .expect("the reconciled actor published a client");
        let retained_direct =
            status_client(&fixture.manager, direct).expect("the direct actor published a client");

        let successes = &fixture.manager.late_successes;
        let keys = [reconciled, direct].map(|host| SessionKey::new(host, "same"));
        for key in &keys {
            successes.record(key, farhelm_proto::notices::LateAction::Stop);
            assert!(!successes.get(key).is_empty());
        }
        fixture.store.remove_ssh_host(reconciled).await.unwrap();
        fixture.manager.sync_registry().await.unwrap();
        assert!(successes.get(&keys[0]).is_empty());
        assert!(!successes.get(&keys[1]).is_empty());
        // Keep this clone alive through the peer observation: closure must
        // come from explicit retirement, not from its final `Arc` drop.
        let _ = &retained_reconciled;
        let reconciled_close = tokio::time::timeout(
            Duration::from_secs(10),
            fixture.transport.wait_for_closures(reconciled, 1),
        )
        .await;
        assert!(
            reconciled_close.is_ok(),
            "the removed peer must close while its client is retained; status={:?}, closures={:?}, retained_refs={}",
            fixture.manager.state(reconciled),
            fixture.transport.closures.borrow().clone(),
            Arc::strong_count(&retained_reconciled)
        );

        assert!(fixture.manager.stop_actor(direct).await);
        assert!(successes.get(&keys[1]).is_empty());
        let _ = &retained_direct;
        let direct_close = tokio::time::timeout(
            Duration::from_secs(10),
            fixture.transport.wait_for_closures(direct, 1),
        )
        .await;
        assert!(
            direct_close.is_ok(),
            "the directly stopped peer must close while its client is retained; status={:?}, closures={:?}, retained_refs={}",
            fixture.manager.state(direct),
            fixture.transport.closures.borrow().clone(),
            Arc::strong_count(&retained_direct)
        );
    }

    /// Shutdown closes every published transport even while callers retain
    /// client clones and the runtime continues serving other work.
    ///
    /// Actor cancellation alone used to leave these clones live. The peer's
    /// observed close proves retirement, and a retained status receiver must
    /// also lose the client so it cannot hand out a fresh clone after shutdown.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn shutdown_retires_a_retained_published_client() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            transport.set_script(local_id(&store).await, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[0].id;
        let refreshed = tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            }),
        )
        .await;
        assert!(
            matches!(refreshed, Ok(Some(_))),
            "fixture must finish its initial refresh"
        );
        let retained = status_client(&fixture.manager, host).expect("published client");
        let status = fixture.manager.actors.lock().unwrap().actors[&host]
            .status
            .subscribe();
        fixture.manager.shutdown_and_wait().await;
        assert!(
            status.borrow().client.is_none(),
            "shutdown must withdraw publication"
        );
        assert!(
            status.has_changed().is_err(),
            "drain must release the actor and supervisor's status senders before returning"
        );
        let closed = tokio::time::timeout(
            Duration::from_secs(10),
            fixture.transport.wait_for_closures(host, 1),
        )
        .await;
        assert!(
            closed.is_ok(),
            "peer must close while client is retained; closures={:?}, refs={}",
            fixture.transport.closures.borrow().clone(),
            Arc::strong_count(&retained)
        );
        fixture.manager.shutdown();
    }

    /// Replacing an actor that looks dead but has not yet retired its
    /// client must retire that client itself.
    ///
    /// A respawn (`sync_registry`) or revival treats an actor as dead once
    /// its nudge channel is closed, which happens as soon as a panicking
    /// actor drops its receiver, before its supervisor task has run the
    /// retirement that withdraws and retires the published client. Aborting
    /// that supervisor task skipped the retirement, so a client clone a
    /// caller still held kept the old transport open and answering. The
    /// fixture stages exactly that gap: the published client is still in the
    /// status and the task still runs, but the nudge channel is closed.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn replacing_a_dead_actor_retires_its_unretired_client() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            for destination in ["respawned.example", "revived.example"] {
                let host = store.add_ssh_host(destination, None, None).await.unwrap();
                transport.set_script(
                    host,
                    Script {
                        identity: Some(destination.to_string()),
                        ..Script::default()
                    },
                );
            }
        })
        .await;
        let rows = fixture.store.list_hosts().await.unwrap();
        let (respawned, revived) = (rows[1].id, rows[2].id);
        for host in [respawned, revived] {
            tokio::time::timeout(
                Duration::from_secs(10),
                fixture.manager.wait_for_state(host, |state| {
                    matches!(
                        state,
                        HostState::Connected {
                            last_refresh: RefreshHealth::Ok { .. },
                            ..
                        }
                    )
                }),
            )
            .await
            .expect("fixture premise: the host connected")
            .expect("actor is running");
        }
        let retained_respawned =
            status_client(&fixture.manager, respawned).expect("a published client");
        let retained_revived =
            status_client(&fixture.manager, revived).expect("a published client");
        // Close a handle's nudge channel by swapping in a sender whose only
        // receiver is already dropped: the "receiver gone, retirement not
        // yet run" gap, held open for as long as the test needs it. Each
        // host is staged only right before the path it exercises.
        let stage_dead = |host: HostId| {
            let mut map = fixture.manager.actors.lock().expect("actor map");
            let handle = map.actors.get_mut(&host).expect("an actor");
            handle.nudge = watch::channel(Nudge::default()).0;
            assert!(handle.nudge.is_closed(), "fixture premise: looks dead");
            assert!(!handle.task.is_finished(), "fixture premise: not retired");
        };

        stage_dead(respawned);
        fixture.manager.sync_registry().await.unwrap();
        let _ = &retained_respawned;
        assert!(
            tokio::time::timeout(
                Duration::from_secs(10),
                fixture.transport.wait_for_closures(respawned, 1),
            )
            .await
            .is_ok(),
            "a respawn must retire the replaced actor's retained client; closures={:?}",
            fixture.transport.closures.borrow().clone()
        );

        stage_dead(revived);
        assert!(
            fixture
                .manager
                .revive(revived, Some(Retry::User))
                .await
                .unwrap()
        );
        let _ = &retained_revived;
        assert!(
            tokio::time::timeout(
                Duration::from_secs(10),
                fixture.transport.wait_for_closures(revived, 1),
            )
            .await
            .is_ok(),
            "a revival must retire the replaced actor's retained client; closures={:?}",
            fixture.transport.closures.borrow().clone()
        );
    }

    /// A reconcile that applies an alias-only edit announces it, and a
    /// reconcile with nothing new announces nothing.
    ///
    /// An alias edit needs no reconnection, so it used to be copied into the
    /// actor's row without a fleet-revision bump, leaving the announcement to
    /// the alias handler's before/after comparison. When some unrelated
    /// reconcile (any other host edit) applied the new alias first, that
    /// comparison saw nothing change and no open client ever learned the new
    /// name. The `sync_registry` call here plays that unrelated reconcile.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_reconcile_applying_an_alias_edit_announces_it() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("aliased.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    identity: Some("aliased".to_string()),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        tokio::time::timeout(
            Duration::from_secs(10),
            fixture.manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            }),
        )
        .await
        .expect("fixture premise: the host connected")
        .expect("actor is running");
        // Settle the initial reconcile's own bookkeeping, so the revision
        // read below is not racing it.
        fixture.manager.sync_registry().await.unwrap();

        fixture
            .store
            .update_alias(host, Some("renamed"))
            .await
            .unwrap();
        let before = fixture.manager.events().revision();
        fixture.manager.sync_registry().await.unwrap();
        assert!(
            fixture.manager.events().revision() > before,
            "the reconcile that applies an alias edit must announce it"
        );
        let settled = fixture.manager.events().revision();
        fixture.manager.sync_registry().await.unwrap();
        assert_eq!(
            fixture.manager.events().revision(),
            settled,
            "a reconcile with nothing new must stay silent"
        );
    }

    /// Shutting the manager down must stop every actor and drop every
    /// connection — and dropping the manager must do the same, since that
    /// is what the desktop app's teardown and every test's scope exit
    /// actually do.
    ///
    /// Actors are `tokio::spawn`ed, so nothing about going out of scope
    /// stops them on its own: without the explicit teardown they would keep
    /// dialing, keep writing to a store nobody reads, and keep holding
    /// connections open against hosts that have no manager left to serve.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn dropping_the_manager_stops_every_actor_and_closes_its_connections() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("shutdown.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        let dials_while_running = fixture.transport.attempts(host).len();

        let Fixture {
            manager,
            transport,
            _dir,
            store,
        } = fixture;
        drop(manager);

        transport.wait_for_closures(host, 1).await;
        observe_dials_for(REPROBE_INTERVAL * 3).await;
        assert_eq!(
            transport.attempts(host).len(),
            dials_while_running,
            "a dropped manager must leave no actor still dialing"
        );
        // Held to the end: dropping the store's tempdir out from under a
        // still-running actor would be a different failure than the one
        // this test is about.
        drop(store);
    }

    /// An actor whose task DIES must not leave its last published status
    /// standing — least of all a `Connected` one with a live-looking
    /// client.
    ///
    /// Nothing else watches a spawned task, so without supervision a
    /// panicked actor leaves the entry claiming a connection that no longer
    /// has anyone driving it: session operations route onto it, the hosts
    /// list shows it as healthy, and no timer ever corrects either, because
    /// every mechanism that would is inside the task that died. The
    /// retired state is a worse-looking answer and a truthful one.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_panicking_actor_is_retired_rather_than_left_claiming_its_host() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("doomed.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    panic_on_dial: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Retired { .. }))
            .await
            .expect("the actor's supervisor must publish for it");
        assert!(
            matches!(&state, HostState::Retired { reason } if reason.contains("panicked")),
            "the reason must say what happened: {state:?}"
        );
        assert!(
            status_client(&fixture.manager, host).is_none(),
            "a host with no actor must not stay routable"
        );
        assert!(
            !state.is_connected(),
            "a retired entry is not a connected one"
        );
        // Nothing restarts it on a timer: an actor is not something a
        // re-probe can bring back.
        let dials = fixture.transport.attempts(host).len();
        observe_dials_for(REPROBE_INTERVAL * 4).await;
        assert_eq!(fixture.transport.attempts(host).len(), dials);
        assert_eq!(
            fixture.manager.state(host),
            Some(state),
            "the host stays in that state for the whole window"
        );
    }

    /// Discarding a gated replacement produces no actor lifecycle event,
    /// whether its start gate is dropped or its unpolled supervisor is aborted.
    ///
    /// Slot arbitration creates this shape before a replacement has entered
    /// `HostActor::run`. Its supervisor must distinguish that completion
    /// from a started actor ending, or merely dropping the gate retires an
    /// unpublished row and wakes every fleet subscriber.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_discarded_replacements_dropped_start_gate_is_silent() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db"))
            .await
            .expect("open store");
        let row = store.list_hosts().await.unwrap()[0].clone();
        // No previously released actor may publish into this observation.
        // Build the manager before registry reconciliation starts any actors.
        let manager = ConnectionManager {
            late_successes: Default::default(),
            self_ref: std::sync::Weak::new(),
            ntfy: crate::ntfy::Alerts::new(store.clone()),
            incarnations: Arc::new(std::sync::atomic::AtomicU64::new(1)),
            attempts: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            store,
            transport: ScriptedTransport::new(),
            providers: Providers::default(),
            credential_delivery: None,
            host_tunnels: Default::default(),
            podman_places: Default::default(),
            cadence: Cadence::default(),
            duplicate_gate: DuplicateGateSlot::default(),
            refresh_gate: DuplicateGateSlot::default(),
            connect_gate: DuplicateGateSlot::default(),
            refusal_gate: DuplicateGateSlot::default(),
            events: Arc::new(FleetEvents::new()),
            ui_seat: UiSeat::default(),
            reconcile: tokio::sync::Mutex::new(()),
            actors: Mutex::new(ActorMap::default()),
            activity: activity::HostActivity::default(),
            provision_locks: Arc::new(Mutex::new(HashMap::new())),
            environment_delete_turns: Arc::new(Mutex::new(HashMap::new())),
            sealed: Mutex::new(HashMap::new()),
            sealed_wake: tokio::sync::Notify::new(),
            wake_outcomes: Mutex::new(HashMap::new()),
            cache_locks: Mutex::new(HashMap::new()),
            agent_requests: Arc::new(std::sync::OnceLock::new()),
        };
        let revision = manager.events().revision();
        let mut discarded = manager.spawn_actor(row.clone(), false);
        drop(discarded.start.take());

        tokio::time::timeout(Duration::from_secs(10), &mut discarded.task)
            .await
            .expect("the discarded supervisor must finish")
            .expect("the discarded supervisor must not panic");
        assert_eq!(
            manager.events().revision(),
            revision,
            "a never-started replacement must not publish retirement or invalidate the fleet"
        );

        // The current-thread runtime cannot poll either new task until this
        // test yields. Keep the actor gated until supervision has finished
        // cancelling, so an actor publication cannot race guard cleanup.
        // Only a captured guard can prevent it becoming unmanaged afterward.
        let mut cancelled = manager.spawn_actor(row, false);
        let mut status = cancelled.status.subscribe();
        assert!(!cancelled.task.is_finished());
        cancelled.task.abort();
        assert!(cancelled.task.await.unwrap_err().is_cancelled());
        // Guard cleanup may already have dropped the gate's receiver. With
        // the old placement, releasing this gate exposes the orphaned actor.
        let _ = cancelled.start.take().unwrap().send(());
        drop(cancelled.status);
        assert!(
            tokio::time::timeout(Duration::from_secs(10), status.changed())
                .await
                .expect("the unpolled actor must release its status sender")
                .is_err(),
            "an actor whose supervisor never ran must not publish any state"
        );
    }

    /// The status pair, state and client, stays coherent across a
    /// connection loss and a reconnection (R-VDBMV). Session routing relies on
    /// it.
    ///
    /// The sampler and the actor share one thread, so a sample falls only
    /// where the actor waits. A wrong pair is caught here when the actor
    /// leaves it published across an await, and not when it is corrected
    /// before the next one.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn the_status_pair_is_coherent_across_a_transition() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("flapping.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");

        // One sample of the connected side before anything is disturbed, so
        // the straddle's first half is a fact rather than a hope.
        //
        // The coherence assertion itself lives in one place, applied to
        // every sample: a client is published exactly while the state is
        // connected, and nothing else is allowed to be observable.
        fn sample(status: HostStatus) -> bool {
            assert_eq!(
                status.client.is_some(),
                status.state.is_connected(),
                "a client must be published exactly while the state is connected: {:?}",
                status.state
            );
            status.state.is_connected()
        }
        let mut saw_connected = sample(fixture.manager.status(host).expect("actor is running"));
        let mut saw_disconnected = false;
        assert!(saw_connected, "the fixture starts connected");

        // Hold the host DOWN across the kill, so the disconnected side
        // cannot be over before the sampler has seen it.
        //
        // The blind version of this loop — kill, then sample a fixed number
        // of times and hope — is what this replaces, and it failed on CI:
        // an actor that noticed the close and redialled successfully
        // between two of the sampler's own reads leaves the transition
        // invisible, so the guard below fired on a run where the property
        // it guards held perfectly. Gating the RECONNECT on the sampler
        // having observed the disconnected state removes the scheduling
        // luck without weakening anything: the per-sample assertion is
        // untouched, and it now runs across a transition that is guaranteed
        // to be sampled from both sides.
        fixture
            .transport
            .edit(host, |script| script.reachable = false);
        fixture.transport.kill_connections();

        let mut released = false;
        let mut reconnected = false;
        // Bounded only so a genuine hang fails as a test rather than
        // running forever; the loop's real exit is the reconnect below.
        for _ in 0..50_000 {
            let connected = sample(fixture.manager.status(host).expect("actor is running"));
            saw_connected |= connected;
            saw_disconnected |= !connected;
            if released && connected {
                reconnected = true;
                break;
            }
            if saw_disconnected && !released {
                // The disconnected side is now on the record, so the host
                // may come back. `retry_now` rather than waiting out the
                // backoff: the sampler's own yielding keeps this runtime
                // busy, so the paused clock would never advance a sleep.
                fixture
                    .transport
                    .edit(host, |script| script.reachable = true);
                fixture
                    .manager
                    .retry_now(host)
                    .await
                    .expect("the host is registered");
                released = true;
            }
            tokio::task::yield_now().await;
        }
        assert!(
            saw_connected && saw_disconnected,
            "the sampling must actually straddle the transition (connected: {saw_connected}, \
             disconnected: {saw_disconnected})"
        );
        assert!(
            reconnected,
            "the host must come back once it is released, so the sampling covers the return \
             transition too"
        );
    }

    /// Removing a host handle cancels its actor without waiting for its
    /// supervising task to propagate cancellation.
    ///
    /// Shutdown retires the published client after draining the handles.
    /// If only supervision requests cancellation, closing that client can
    /// wake another dial first. Keep supervision alive independently here:
    /// its completion then proves that removing the handle itself ended
    /// the actor, rather than a favorable order of task cancellation.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn dropping_a_host_handle_cancels_its_actor_without_cancelling_supervision() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("removing.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("fixture premise: actor is connected");
        let mut handle = fixture
            .manager
            .actors
            .lock()
            .unwrap()
            .actors
            .remove(&host)
            .unwrap();
        // A JoinHandle detaches on drop. Retain the real supervision here
        // and give the registry handle an already-completing stand-in, so
        // neither dropping nor aborting that handle can cancel supervision.
        let supervision = std::mem::replace(&mut handle.task, tokio::spawn(async {}));
        let _cleanup = AbortOnDrop(supervision.abort_handle());
        assert!(
            !supervision.is_finished(),
            "fixture premise: supervision is live"
        );
        drop(handle);
        tokio::time::timeout(Duration::from_secs(10), supervision)
            .await
            .expect("the handle must cancel its actor while supervision stays live")
            .expect("supervision must finish normally after actor cancellation");
        fixture.transport.wait_for_closures(host, 1).await;
    }

    /// A shutdown must be TERMINAL against a reconciliation that is already
    /// in flight.
    ///
    /// `sync_registry` reads the registry before it touches the actor map,
    /// and that read is an await — so a shutdown can land in the middle of
    /// it, drain the map, and then have the reconcile repopulate it from
    /// rows it read while the manager was still alive. The actors that
    /// creates are unreachable and unstoppable: the map they would be
    /// stopped through has already been drained, and the manager they
    /// belong to is on its way out.
    ///
    /// The existing database mutex holds the registry read. A manual poll
    /// proves reconciliation is pending while owning its admission lock,
    /// then shutdown runs before that read can complete. A scheduling yield
    /// alone would also pass when reconciliation finished before shutdown.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_shutdown_beats_a_reconciliation_that_is_already_running() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("racing.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");
        let dials = fixture.transport.attempts(host).len();

        let connection = fixture.store.connection_for_test();
        let mut reconciling = std::pin::pin!(fixture.manager.sync_registry());
        {
            let _registry_gate = connection.lock();
            let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(
                reconciling.as_mut().poll(&mut cx).is_pending(),
                "the reconcile must await the held registry connection"
            );
            assert!(
                fixture.manager.reconcile.try_lock().is_err(),
                "the pending reconcile must own admission before shutdown"
            );
            fixture.manager.shutdown();
        }
        reconciling
            .await
            .expect("a reconcile after shutdown is a no-op, not an error");

        assert!(
            fixture.manager.snapshots().is_empty(),
            "a reconcile that lost to a shutdown must not repopulate the map"
        );
        // And a plain call afterwards is a no-op too, for the same reason.
        fixture.manager.sync_registry().await.unwrap();
        assert!(fixture.manager.snapshots().is_empty());
        observe_dials_for(REPROBE_INTERVAL * 3).await;
        assert_eq!(
            fixture.transport.attempts(host).len(),
            dials,
            "no resurrected actor may still be dialing"
        );
    }

    /// Preserve the diagnostic trail for a peer that returns the same hostile error on every refresh.
    ///
    /// The wire's frame cap is measured in megabytes and a connected host
    /// refreshes over and over. This test checks both independent
    /// boundaries: retained and logged peer text stays safe to display, and
    /// every repeated failure remains available in the diagnostic trail.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_hostile_error_message_is_bounded_escaped_and_logged_repeatedly() {
        let captured = crate::test_capture::current();
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("shouty.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    // Screen-clearing escapes, then far more text than any
                    // diagnostic could need.
                    list_error: Some(format!("\u{1b}[2J\u{1b}[H{}", "x".repeat(200_000))),
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;

        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Failed { .. },
                        ..
                    }
                )
            })
            .await
            .expect("actor is running");
        let HostState::Connected {
            last_refresh: RefreshHealth::Failed { error },
            ..
        } = &state
        else {
            unreachable!("filtered on a failed refresh");
        };
        assert!(
            error.len() < PEER_TEXT_CAP * 2,
            "the retained failure must be bounded, got {} bytes",
            error.len()
        );
        assert!(
            !error.contains('\u{1b}'),
            "no raw escape byte may survive into the retained state: {error:?}"
        );
        assert!(
            error.contains("truncated"),
            "a cut message must say so: {error:?}"
        );

        // A failed refresh publishes the actor status after logging its
        // error. Wait for that publication before advancing the next tick:
        // one scheduler yield cannot prove the scripted peer answered.
        let mut status = {
            let actors = fixture
                .manager
                .actors
                .lock()
                .expect("actor map mutex poisoned");
            actors
                .actors
                .get(&host)
                .expect("the host actor is running")
                .status
                .subscribe()
        };
        for completed in 1..=5 {
            status.mark_unchanged();
            tokio::time::advance(REFRESH_INTERVAL).await;
            tokio::time::timeout(Duration::from_secs(1), status.changed())
                .await
                .expect("the next failed refresh must finish")
                .expect("the host actor must keep publishing");
            assert!(
                matches!(
                    &status.borrow_and_update().state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Failed { .. },
                        ..
                    }
                ),
                "the subscribed publication must be a failed refresh"
            );
            let logged =
                crate::test_capture::matching(&captured, "refreshing the host's session list")
                    .into_iter()
                    .filter(|event| event.field("destination") == Some("shouty.example"))
                    .count();
            assert_eq!(logged, completed + 1, "each completed refresh logs once");
        }
        let refresh_events =
            crate::test_capture::matching(&captured, "refreshing the host's session list")
                .into_iter()
                .filter(|event| event.field("destination") == Some("shouty.example"))
                .collect::<Vec<_>>();
        for event in &refresh_events {
            let error = event
                .field("error")
                .expect("refresh diagnostics include error text");
            assert!(
                error.len() < PEER_TEXT_CAP * 2,
                "logged peer text must be bounded"
            );
            assert!(
                !error.contains('\u{1b}'),
                "logged peer text must escape control bytes"
            );
        }
        assert_eq!(
            refresh_events.len(),
            6,
            "every failing refresh must be logged"
        );
    }

    /// `peer_text`'s two jobs, at the unit level: bound the length, and
    /// escape what a terminal would otherwise act on.
    #[farhelm_testtrace::test]
    fn peer_text_bounds_and_escapes() {
        let short = peer_text("connection refused");
        assert!(
            short.contains("connection refused") && !short.contains("truncated"),
            "an ordinary message must survive intact: {short}"
        );

        let hostile = peer_text("\u{1b}[2Jgone\u{7}");
        assert!(
            !hostile.contains('\u{1b}') && !hostile.contains('\u{7}'),
            "control bytes must not survive: {hostile:?}"
        );
        assert!(hostile.contains("gone"), "the readable part must survive");

        let long = peer_text(&"x".repeat(PEER_TEXT_CAP * 4));
        assert!(long.len() < PEER_TEXT_CAP * 2, "must be bounded");
        assert!(long.contains("truncated"), "a cut must be marked");

        // A multi-byte character straddling the cap must not panic, and
        // must not produce invalid text.
        let multibyte = peer_text(&"é".repeat(PEER_TEXT_CAP));
        assert!(multibyte.contains("truncated"));
    }

    // ---- The diagnostic trail -----------------------------------------

    /// R-X0VQ2 requires a reconnection trail, and a trail is only usable if
    /// every line says WHICH host it is about and WHERE that host is —
    /// including after the answer to "where" changes.
    ///
    /// Two failures this pins. The destination used to be a SPAN field
    /// fixed when the actor was created, so every line about a retargeted
    /// host named the address it no longer used — worst of all in the very
    /// lines describing the reconnection to its new one. And phase
    /// transitions must be logged only when the phase actually CHANGES: a
    /// connected host republishes its status on every refresh tick, and a
    /// line per tick would bury the handful that describe what happened to
    /// the host.
    ///
    /// The test-owned capture follows the manager actor through the runtime,
    /// so this filters the two destination-specific transition lines it owns.
    /// Each steady-state tick is observed through its completed publication;
    /// advancing several intervals at once need not complete several refreshes.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn the_reconnection_trail_names_the_host_and_its_current_destination() {
        let captured = crate::test_capture::current();
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("trail-before.example", None, None)
                .await
                .unwrap();
            transport.set_script(host, Script::default());
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("actor is running");

        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                )
            })
            .await
            .expect("initial refresh completed");
        let mut status = fixture
            .manager
            .actors
            .lock()
            .expect("actor map mutex poisoned")
            .actors[&host]
            .status
            .subscribe();
        for _ in 0..5 {
            let requests = fixture.transport.requests(host).len();
            status.mark_unchanged();
            tokio::time::advance(REFRESH_INTERVAL).await;
            tokio::time::timeout(Duration::from_secs(1), status.changed())
                .await
                .expect("the next refresh must finish")
                .expect("actor keeps publishing");
            assert!(
                matches!(
                    &status.borrow_and_update().state,
                    HostState::Connected {
                        last_refresh: RefreshHealth::Ok { .. },
                        ..
                    }
                ),
                "the observed publication must complete a successful refresh"
            );
            assert!(
                fixture.transport.requests(host).len() > requests,
                "the publication must follow a new list request"
            );
        }

        fixture
            .store
            .update_ssh_destination(host, "trail-after.example")
            .await
            .expect("retarget");
        fixture.manager.sync_registry().await.unwrap();
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await
            .expect("actor is running");

        let transitions = crate::test_capture::matching(&captured, "host connection phase changed");
        let ours: Vec<_> = transitions
            .iter()
            .filter(|event| {
                event
                    .field("destination")
                    .is_some_and(|destination| destination.starts_with("trail-"))
            })
            .collect();
        assert!(
            ours.iter().all(
                |event| event.field("host") == Some(host.to_string().as_str())
                    && event.field("kind") == Some("Ssh")
            ),
            "every line must carry the host span's context: {ours:?}"
        );
        let phases: Vec<(Option<&str>, Option<&str>)> = ours
            .iter()
            .map(|event| (event.field("from"), event.field("to")))
            .collect();
        assert_eq!(
            phases,
            vec![
                (Some("connecting"), Some("connected")),
                (Some("connecting"), Some("connected")),
            ],
            "one line per real phase change — not one per refresh tick: {ours:?}"
        );
        assert_eq!(
            ours.iter()
                .map(|event| event.field("destination"))
                .collect::<Vec<_>>(),
            vec![Some("trail-before.example"), Some("trail-after.example")],
            "the reconnection's own line must name the destination it is reconnecting TO, not \
             the one the actor was created with"
        );

        // The connected → connecting step of that trail is the EDIT's own
        // line, which is where it belongs: it is the only line that can
        // also say why the connection went away.
        let edits = crate::test_capture::matching(&captured, "connection settings changed");
        let ours: Vec<_> = edits
            .iter()
            .filter(|event| event.field("destination") == Some("trail-after.example"))
            .collect();
        assert_eq!(ours.len(), 1, "exactly one edit happened: {ours:?}");
        assert_eq!(
            (ours[0].field("from"), ours[0].field("to")),
            (Some("connected"), Some("connecting")),
            "the edit must record the transition it performed: {ours:?}"
        );
    }

    // ---- Classification, without a state machine around it -------------

    /// The local row's "no supervisor is running here" hint must be
    /// attached for exactly the two dial failures that mean it, and for no
    /// others — table-driven, because the failure modes are a set and a
    /// test that checked one of them would leave the rest to be discovered
    /// by a user being told to start a supervisor that is already running.
    ///
    /// Both a bare error and a CONTEXT-WRAPPED one are checked for each
    /// kind: the marker is attached with `.context(..)`, and recovering it
    /// requires anyhow's own downcast rather than a `chain()` walk — a
    /// distinction that compiles either way and silently answers "no" if
    /// gotten wrong (see [`failure`]'s own comment).
    #[farhelm_testtrace::test]
    fn local_dial_failures_are_classified_by_kind_including_wrapped_ones() {
        use std::io::ErrorKind;

        let local = HostRow {
            id: 1,
            entry_uuid: "00000000-0000-4000-8000-000000000001".to_string(),
            kind: HostKind::Local,
            destination: None,
            tailscale: false,
            alias: None,
            remote_farhelm: None,
            remote_state_dir: None,
            host_identity: None,
            cache_truncated: false,
            sign_in_needed: false,
            known_manager: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            podman: None,
            environment_suspension: None,
            tensorlake: None,
        };
        let cases = [
            (
                ErrorKind::NotFound,
                UnreachableCause::LocalSupervisorNotRunning,
            ),
            (
                ErrorKind::ConnectionRefused,
                UnreachableCause::LocalSupervisorNotRunning,
            ),
            (
                ErrorKind::PermissionDenied,
                UnreachableCause::TransportFailure,
            ),
            (ErrorKind::NotADirectory, UnreachableCause::TransportFailure),
        ];
        for (kind, expected) in cases {
            for wrapped in [false, true] {
                let raw = anyhow::Error::new(std::io::Error::new(kind, "planted"));
                // The real dial path wraps its io error in context before
                // this ever sees it; both shapes must classify the same.
                let error = if wrapped {
                    raw.context("connecting to the local supervisor socket")
                } else {
                    raw
                };
                let outcome = failure(&local, classify_local_dial(error));
                let AttemptOutcome::Failed { cause, .. } = outcome else {
                    panic!("a dial failure must be a failed attempt");
                };
                assert_eq!(
                    cause, expected,
                    "{kind:?} (wrapped: {wrapped}) must classify as {expected:?}"
                );
            }
        }
    }

    /// The same classification must NOT fire for an ssh row, whatever the
    /// io error says: "start a supervisor on this machine" is advice about
    /// the wrong machine entirely when the host is remote.
    #[farhelm_testtrace::test]
    fn a_remote_rows_refused_dial_is_never_the_local_supervisor_hint() {
        let remote = HostRow {
            id: 2,
            entry_uuid: "00000000-0000-4000-8000-000000000001".to_string(),
            kind: HostKind::Ssh,
            destination: Some("remote.example".to_string()),
            tailscale: false,
            alias: None,
            remote_farhelm: None,
            remote_state_dir: None,
            host_identity: None,
            cache_truncated: false,
            sign_in_needed: false,
            known_manager: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            podman: None,
            environment_suspension: None,
            tensorlake: None,
        };
        let error = classify_local_dial(anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "planted",
        )));
        let AttemptOutcome::Failed { cause, .. } = failure(&remote, error) else {
            panic!("a dial failure must be a failed attempt");
        };
        assert_eq!(cause, UnreachableCause::TransportFailure);
    }

    /// A version-skewed LOCAL row's remediation must name THIS machine.
    ///
    /// The remote-shaped sentence ("update the farhelm binary on <name>")
    /// would send the user looking for another machine, so the row's kind
    /// picks the wording — and skew is precisely the state R-7H7DZ requires to
    /// carry an actionable remedy rather than a diagnosis.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_skewed_local_row_is_told_to_update_this_machine() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            transport.set_script(
                local_id(&store).await,
                Script {
                    protocol: PROTOCOL_VERSION - 1,
                    build: "0.0.1-old-local".to_string(),
                    ..Script::default()
                },
            );
        })
        .await;
        let local = local_id(&fixture.store).await;

        let state = fixture
            .manager
            .wait_for_state(local, |state| {
                matches!(state, HostState::VersionSkew { .. })
            })
            .await
            .expect("actor is running");
        let HostState::VersionSkew { remediation, .. } = &state else {
            unreachable!("filtered on VersionSkew");
        };
        assert!(
            remediation.contains("this machine") && !remediation.contains("<local>"),
            "the local row's remedy must name this machine in prose, not a placeholder \
             destination: {remediation:?}"
        );
    }

    // ---- The drain primitive on its own --------------------------------

    /// [`drain_sessions`] must refuse a reply longer than
    /// `farhelm_proto::LIST_SESSIONS_CAP` rather than retain it.
    ///
    /// The cap is the ONE bound on what this side keeps per host, and a
    /// registered host is a machine the helm does not control: a peer that
    /// ignores the cap must not be able to make the helm hold an unbounded
    /// list on its say-so. Pinned directly rather than only through an
    /// actor because the bound is a safety property, not a behavior: it
    /// should hold for every caller this function ever gains.
    #[farhelm_testtrace::test]
    async fn draining_a_peer_that_ignores_the_cap_is_refused() {
        let script = Script {
            sessions: (0..=farhelm_proto::LIST_SESSIONS_CAP)
                .map(|n| session(&format!("s{n}"), 1_000_000 - n as i64))
                .collect(),
            ..Script::default()
        };
        let scripts = Arc::new(Mutex::new(HashMap::from([(1, script.clone())])));
        let (kill, kill_rx) = broadcast::channel(1);
        let (ours, theirs) = tokio::io::duplex(1 << 20);
        let peer = tokio::spawn(run_peer(
            theirs,
            script,
            PeerContext {
                scripts,
                requests: Arc::new(Mutex::new(Vec::new())),
                closures: watch::Sender::new(Vec::new()),
                id: 1,
                heartbeats: watch::Sender::new(Vec::new()),
                browser_requests: watch::Sender::new(Vec::new()),
            },
            kill_rx,
        ));
        let (r, w) = tokio::io::split(ours);
        let client = SupervisorClient::start(r, w).await.expect("connect");

        let error = drain_sessions(&client, 1)
            .await
            .expect_err("a list past the cap must be refused, not retained");
        assert!(
            error
                .to_string()
                .contains(&farhelm_proto::LIST_SESSIONS_CAP.to_string()),
            "the error must name the cap it enforces: {error:#}"
        );
        peer.abort();
        drop(kill);
    }

    /// A reply of EXACTLY the cap is accepted whole, with the peer's own
    /// `truncated` word carried through in both values.
    ///
    /// The boundary the refusal test above cannot see: a `>` regressed to
    /// `>=` would refuse every legal full-cap reply and park the host in
    /// failed-refresh health while satisfying that test perfectly. Both
    /// flag values are exercised because a full-cap list is legal either
    /// way — cut (more existed) or complete (the count landed on the
    /// ceiling) — and the drain must not infer one from the length.
    #[farhelm_testtrace::test]
    async fn draining_exactly_the_cap_is_accepted_with_the_peers_flag() {
        for peer_truncated in [false, true] {
            let script = Script {
                sessions: (0..farhelm_proto::LIST_SESSIONS_CAP)
                    .map(|n| session(&format!("s{n}"), 1_000_000 - n as i64))
                    .collect(),
                truncated: peer_truncated,
                ..Script::default()
            };
            let scripts = Arc::new(Mutex::new(HashMap::from([(1, script.clone())])));
            let (kill, kill_rx) = broadcast::channel(1);
            let (ours, theirs) = tokio::io::duplex(1 << 20);
            let peer = tokio::spawn(run_peer(
                theirs,
                script,
                PeerContext {
                    scripts,
                    requests: Arc::new(Mutex::new(Vec::new())),
                    closures: watch::Sender::new(Vec::new()),
                    id: 1,
                    heartbeats: watch::Sender::new(Vec::new()),
                    browser_requests: watch::Sender::new(Vec::new()),
                },
                kill_rx,
            ));
            let (r, w) = tokio::io::split(ours);
            let client = SupervisorClient::start(r, w).await.expect("connect");

            let listing = drain_sessions(&client, 1)
                .await
                .expect("a full-cap reply is legal and must be retained whole");
            assert_eq!(listing.sessions.len(), farhelm_proto::LIST_SESSIONS_CAP);
            assert_eq!(
                listing.truncated, peer_truncated,
                "the flag is the peer's word, never derived from the length"
            );
            peer.abort();
            drop(kill);
        }
    }

    // ---- Environment hosts: the status check before every dial ----------

    /// A scripted environment status source: answers whatever the test last
    /// set, and logs the virtual time of every check so a test can count
    /// them and see their spacing. Its stopped-state test also exercises the
    /// real manager hold from an owned resume task, with a counted refusal.
    struct ScriptedEnvironments {
        answer: Mutex<Result<EnvironmentStatus, StatusUnanswered>>,
        /// Leave the status lookup pending without launching a command.
        stall_status: bool,
        checks: watch::Sender<Vec<Duration>>,
        origin: tokio::time::Instant,
        starts: watch::Sender<u64>,
    }

    impl ScriptedEnvironments {
        /// Start with one observation shared by every later attempt.
        fn new(answer: Result<EnvironmentStatus, StatusUnanswered>) -> Arc<Self> {
            Arc::new(Self {
                answer: Mutex::new(answer),
                stall_status: false,
                checks: watch::Sender::new(Vec::new()),
                origin: tokio::time::Instant::now(),
                starts: watch::Sender::new(0),
            })
        }

        /// Switch the provider observation without nudging the retry ladder.
        fn answer(&self, answer: Result<EnvironmentStatus, StatusUnanswered>) {
            *self.answer.lock().unwrap() = answer;
        }

        /// Inspect only this fixture's virtual-time observations.
        fn checks(&self) -> Vec<Duration> {
            self.checks.borrow().clone()
        }

        /// Wait on the provider boundary, avoiding guesses about actor timing.
        async fn wait_for_checks(&self, n: usize) -> Vec<Duration> {
            let mut rx = self.checks.subscribe();
            let _ = rx.wait_for(|log| log.len() >= n).await;
            self.checks()
        }
    }

    #[async_trait::async_trait]
    impl crate::environment::EnvironmentProvider for ScriptedEnvironments {
        /// This observation fixture must fail if production sends creation or Settings work here.
        async fn places(&self) -> anyhow::Result<Vec<crate::environment::EnvironmentPlace>> {
            unreachable!("observation fixture")
        }
        async fn rebuild_recipe(
            &self,
            _: &str,
            _: farhelm_proto::Place,
            _: std::sync::Arc<crate::feed::FleetEvents>,
        ) -> anyhow::Result<()> {
            unreachable!("observation fixture")
        }
        async fn clean_recipe(
            &self,
            _: &str,
            _: &crate::environment::build::DeleteGuard,
        ) -> anyhow::Result<()> {
            unreachable!("observation fixture")
        }
        async fn ensure_prepared(
            &self,
            _: &str,
            _: &crate::environment::recipes::Recipe,
            _: farhelm_proto::Place,
            _: std::sync::Arc<crate::feed::FleetEvents>,
            _: &dyn crate::environment::PreparationProgress,
        ) -> anyhow::Result<crate::environment::PreparedArtifact> {
            unreachable!("observation fixture")
        }
        async fn create(
            &self,
            _: &crate::environment::EnvironmentBinding,
            _: Option<crate::environment::PreparedArtifact>,
            _: &dyn crate::environment::PreparationProgress,
        ) -> anyhow::Result<crate::environment::CreatedEnvironment> {
            unreachable!("observation fixture")
        }
        async fn list_owned(
            &self,
            _: farhelm_proto::Place,
        ) -> anyhow::Result<Vec<crate::environment::OwnedEnvironment>> {
            unreachable!("observation fixture")
        }
        /// This fixture scripts status only; it intentionally acquires no connection resources.
        async fn connected(
            &self,
            _: &crate::store::HostRow,
            _: std::sync::Arc<crate::client::SupervisorClient>,
            _: std::sync::Arc<crate::feed::FleetEvents>,
        ) -> crate::environment::ConnectedResources {
            crate::environment::ConnectedResources::default()
        }

        async fn status(
            &self,
            _binding: &crate::environment::EnvironmentBinding,
        ) -> Result<EnvironmentStatus, StatusUnanswered> {
            let at = self.origin.elapsed();
            self.checks.send_modify(|log| log.push(at));
            if self.stall_status {
                return std::future::pending().await;
            }
            self.answer.lock().unwrap().clone()
        }

        async fn change_lifecycle(
            &self,
            change: crate::environment::lifecycle::Change<'_>,
        ) -> anyhow::Result<()> {
            assert!(change.is_resume());
            let manager = change.manager;
            let host = change.row.id;
            // A real lifecycle adapter waits for this actor to park. Running
            // this wait inside the actor would deadlock until the hold bound.
            assert!(
                matches!(manager.state(host), Some(HostState::Stopped { .. })),
                "Stopped must be published before the owned start task runs"
            );
            self.starts.send_modify(|starts| *starts += 1);
            manager
                .hold_connection(
                    host,
                    HostState::EnvironmentChanging {
                        starting: true,
                        direction: farhelm_proto::LifecycleDirection::Resuming,
                        requested_at: Some(unix_millis()),
                        observed_at: None,
                    },
                )
                .await;
            manager.release_hold(host, true);
            anyhow::bail!("scripted automatic start failed; use Resume to try again")
        }

        async fn destroy(
            &self,
            _binding: &crate::environment::EnvironmentBinding,
        ) -> anyhow::Result<crate::environment::Destroyed> {
            unreachable!("the scripted actor fixture performs no resource destruction")
        }
    }

    /// Reuse the provider's state translation while the fixture scripts I/O.
    fn sandbox_status(
        status: crate::tensorlake::api::SandboxStatus,
    ) -> Result<EnvironmentStatus, StatusUnanswered> {
        Ok(crate::tensorlake::hosts::environment_status(
            "farhelm-host-k7q2-x-m3x9",
            status,
            None,
        ))
    }

    /// A fixture whose registry holds one Tensorlake host (besides the
    /// local row), with `sandboxes` installed before any actor runs.
    /// Returns the fixture and the Tensorlake host's id.
    async fn sandbox_fixture(
        sandboxes: Arc<ScriptedEnvironments>,
        script: Script,
    ) -> (Fixture, HostId) {
        // These status-gate fixtures represent hosts whose initial setup
        // already admitted their supervisor. An unadmitted one has a separate
        // durable dial gate.
        sandbox_fixture_with(sandboxes, script, Some("sbx-1"), async |store, host| {
            store
                .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
                .await
                .expect("record admitted install coordinates");
        })
        .await
    }

    /// [`sandbox_fixture`] with a stored row of the test's choosing: the
    /// recorded sandbox ID, and whatever `prepare` writes before the actor
    /// first reads the row.
    async fn sandbox_fixture_with(
        sandboxes: Arc<ScriptedEnvironments>,
        script: Script,
        sandbox_id: Option<&str>,
        prepare: impl AsyncFnOnce(&HelmStore, HostId),
    ) -> (Fixture, HostId) {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db"))
            .await
            .expect("open store");
        let transport = ScriptedTransport::new();
        transport.set_script(
            local_id(&store).await,
            Script {
                reachable: false,
                ..Script::default()
            },
        );
        let host = crate::tensorlake::hosts::test_support::plant(
            &store,
            "gpu dev",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            "gpu-dev",
            sandbox_id,
        )
        .await;
        transport.set_script(host, script);
        prepare(&store, host).await;
        let manager = ConnectionManager::unstarted_with(
            store.clone(),
            Arc::clone(&transport) as Arc<dyn HostTransport>,
            Cadence::default(),
            Providers::with_tensorlake(sandboxes),
            None,
            crate::ntfy::Alerts::new(store.clone()),
        );
        manager.sync_registry().await.expect("start manager");
        (
            Fixture {
                _dir: dir,
                store,
                transport,
                manager,
            },
            host,
        )
    }

    /// A provider's unknown answer must never inherit an unanswered read's
    /// fallback. Every answered state keeps the same gate under either policy,
    /// while failed reads either dial with context or refuse and retry.
    #[farhelm_testtrace::test]
    fn the_environment_gate_decides_every_status() {
        for policy in [
            WhenStatusUnanswered::DialAnyway,
            WhenStatusUnanswered::RetryLater,
        ] {
            assert_eq!(
                environment_gate(Ok(EnvironmentStatus::Suspending), policy),
                EnvironmentGate::Suspending
            );
            assert_eq!(
                environment_gate(Ok(EnvironmentStatus::Stopped), policy),
                EnvironmentGate::Stopped
            );
            assert_eq!(
                environment_gate(Ok(EnvironmentStatus::Running), policy),
                EnvironmentGate::Dial { unanswered: None }
            );
            for resume_failed in [None, Some("restore failed".to_string())] {
                assert_eq!(
                    environment_gate(
                        Ok(EnvironmentStatus::Suspended {
                            resume_failed: resume_failed.clone()
                        }),
                        policy
                    ),
                    EnvironmentGate::Suspended { resume_failed }
                );
            }
            for status in [
                EnvironmentStatus::Changing("still starting".into()),
                EnvironmentStatus::Missing("delete this host".into()),
                EnvironmentStatus::NotFound("delete this host too".into()),
                EnvironmentStatus::Unknown("unknown answer".into()),
            ] {
                let expected = match &status {
                    EnvironmentStatus::Changing(reason)
                    | EnvironmentStatus::Missing(reason)
                    | EnvironmentStatus::NotFound(reason)
                    | EnvironmentStatus::Unknown(reason) => reason.clone(),
                    other => panic!("fixture contains a dialable status: {other:?}"),
                };
                assert_eq!(
                    environment_gate(Ok(status), policy),
                    EnvironmentGate::Refuse(expected)
                );
            }
        }
        let unanswered = Err(StatusUnanswered(
            "could not ask".into(),
            None,
            AskAgain::Later,
        ));
        assert_eq!(
            environment_gate(
                unanswered.clone(),
                farhelm_proto::ProviderKind::Tensorlake.when_status_unanswered()
            ),
            EnvironmentGate::Dial {
                unanswered: Some("could not ask".into())
            }
        );
        assert_eq!(
            environment_gate(
                unanswered,
                farhelm_proto::ProviderKind::Podman.when_status_unanswered()
            ),
            EnvironmentGate::Refuse("could not ask".into())
        );
    }

    /// Even if a sandbox were to report Stopped, a status check must never
    /// start it, since that starts billing. A second observation gives a wrongly
    /// spawned task a chance to run and must still leave manual Resume available.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn stopped_sandbox_needs_manual_resume() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Stopped));
        let (fixture, host) = sandbox_fixture(source.clone(), Script::default()).await;
        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Stopped { .. }))
            .await
            .unwrap();
        assert!(matches!(state, HostState::Stopped { start_failed: None }));
        source.wait_for_checks(2).await;
        assert_eq!(*source.starts.borrow(), 0);
        assert!(matches!(
            fixture.manager.state(host),
            Some(HostState::Stopped { start_failed: None })
        ));
    }

    /// A container whose place's own supervisor cannot be reached, the state a
    /// rebooted container host is in until Farhelm runs there again. Both
    /// actors use real registry rows, and are running when this returns.
    /// `installed` says whether setup recorded where Farhelm is in the
    /// container.
    async fn stopped_container_fixture(
        source: Arc<ScriptedEnvironments>,
        installed: bool,
    ) -> (Fixture, HostId, HostId) {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place = store
            .add_ssh_host("place.example", None, None)
            .await
            .unwrap();
        let host = store
            .register_session_container(crate::store::NewPodmanHost {
                name: "farhelm-sess-stopped-gate".into(),
                recipe: "dev".into(),
                place_host: place,
                user: "ubuntu".into(),
                home: "/home/ubuntu".into(),
                uid: 1000,
            })
            .await
            .unwrap();
        store
            .set_podman_container_id(host, &"a".repeat(64))
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        if installed {
            assert!(
                store
                    .admit_podman_install(
                        crate::store::PodmanInstallGuard::of(&row).unwrap(),
                        "/fixture/farhelm",
                        "/fixture/state"
                    )
                    .await
                    .unwrap()
            );
        }
        let transport = ScriptedTransport::new();
        for target in [local_id(&store).await, place, host] {
            transport.set_script(
                target,
                Script {
                    reachable: false,
                    ..Default::default()
                },
            );
        }
        let manager = ConnectionManager::unstarted_with(
            store.clone(),
            transport.clone(),
            Cadence::default(),
            Providers::new(source.clone(), source),
            None,
            crate::ntfy::Alerts::new(store.clone()),
        );
        manager.sync_registry().await.unwrap();
        (
            Fixture {
                _dir: directory,
                store,
                transport,
                manager,
            },
            place,
            host,
        )
    }

    /// Why: a stopped container is started by itself as soon as Podman says it
    /// is stopped, which has to stay limited to containers that were set up.
    /// Checking an unfinished one, as for a sandbox, would start it at every
    /// startup although nothing in it can connect (R-S1AE1).
    ///
    /// Spec: a container without install locations is neither checked, started
    /// nor dialed, also with its place connected, and its host is Unreachable.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_unfinished_container_is_neither_checked_nor_started() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Stopped));
        let (fixture, place, host) = stopped_container_fixture(source.clone(), false).await;
        let manager = &fixture.manager;
        fixture
            .transport
            .edit(place, |script| script.reachable = true);
        assert!(manager.retry_now(place).await.unwrap());
        manager
            .wait_for_state(place, HostState::is_connected)
            .await
            .unwrap();
        assert!(manager.retry_now(host).await.unwrap());
        let refusal = unreachable_error(manager, host).await;
        assert!(refusal.contains("hasn't finished"), "{refusal}");
        // The host is looked at again on every re-probe, and a wrong start would only run after the state it follows
        // was published, so counting now would miss it.
        observe_dials_for(REPROBE_INTERVAL * 3).await;
        assert!(source.checks().is_empty());
        assert_eq!(*source.starts.borrow(), 0);
        assert!(fixture.transport.attempts(host).is_empty());
    }

    /// After a container host reboots, its containers are stopped and Farhelm
    /// may not be running there yet, or at all, while Podman answers over the
    /// same route that starts a container. Waiting for that Farhelm would leave
    /// sessions stopped that could be running.
    ///
    /// Specified: with the place's supervisor unreachable, a Stopped answer gets
    /// exactly one automatic start, and further Stopped answers after it failed
    /// get none. The stopped container must stay eligible for Resume without
    /// any evidence of absence. The user's Resume is tried without the place's
    /// supervisor. The actor must release the manager once the start
    /// settles, so an idle stopped actor cannot keep the manager and its other
    /// actors alive.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn stopped_container_starts_while_its_place_supervisor_is_disconnected() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Stopped));
        let (fixture, place, host) = stopped_container_fixture(source.clone(), true).await;
        let manager = fixture.manager;
        manager
            .wait_for_state(place, |state| {
                matches!(state, HostState::Unreachable { .. })
            })
            .await
            .expect("premise: the place's supervisor cannot be reached");
        manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Stopped {
                        start_failed: Some(_)
                    }
                )
            })
            .await
            .unwrap();
        assert_eq!(
            *source.starts.borrow(),
            1,
            "the Stopped answer alone is enough for the automatic start"
        );
        // The second check here starts only after everything the first one's
        // answer led to has run, a wrongly spawned start included.
        let observations = source.checks().len();
        source.wait_for_checks(observations + 2).await;
        assert_eq!(
            *source.starts.borrow(),
            1,
            "another Stopped answer does not repeat a start that failed"
        );
        // The actor has checked the saved container again after releasing
        // the automatic start hold. Stopped and missing both look offline.
        let status = status_receiver(&manager, host);
        assert!(matches!(
            status.borrow().environment_status,
            Some(EnvironmentStatus::Stopped)
        ));
        assert!(status.borrow().missing_resource.is_none());
        drop(status);

        crate::environment::lifecycle::change_with_manager(
            &manager,
            host,
            crate::environment::lifecycle::LifecycleOp::Resume,
        )
        .await
        .expect_err("the scripted start always fails");
        assert_eq!(*source.starts.borrow(), 2, "the user's Resume was tried");
        assert!(
            !manager.status(place).unwrap().state.is_connected(),
            "premise: the place's supervisor is still disconnected"
        );
        let weak = Arc::downgrade(&manager);
        drop(manager);
        assert!(
            weak.upgrade().is_none(),
            "an idle stopped actor cannot keep its manager alive"
        );
    }

    /// A stopped episode permits one owned start, even when later status
    /// reads fail. The provider's real actor hold must park without deadlock,
    /// and its failure survives a settled unreachable cycle until Suspended
    /// resets it.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn stopped_autostart_is_owned_once_and_retains_failure_across_unanswered_reads() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Stopped));
        let (fixture, _place, host) = stopped_container_fixture(source.clone(), true).await;
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Stopped {
                        start_failed: Some(_),
                        ..
                    }
                )
            })
            .await
            .unwrap();
        assert_eq!(
            *source.starts.borrow(),
            1,
            "premise: the first owned start failed after its hold parked"
        );
        source.answer(Err(StatusUnanswered(
            "scripted unanswered read".into(),
            None,
            AskAgain::Later,
        )));
        // The outer failure transition runs after the retry ladder settles.
        // A retry nudge during the ladder could bypass that transition.
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .unwrap();
        source.answer(Ok(EnvironmentStatus::Stopped));
        fixture.manager.retry_now(host).await.unwrap();
        let state = fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Stopped {
                        start_failed: Some(_),
                        ..
                    }
                )
            })
            .await
            .unwrap();
        assert!(
            matches!(state, HostState::Stopped { start_failed: Some(reason), .. } if reason.contains("use Resume"))
        );
        // Every Stopped answer is a chance for a wrong start, which runs only after the state above was published. The
        // second check from here starts only after everything the first one's answer led to has run.
        let observations = source.checks().len();
        source.wait_for_checks(observations + 2).await;
        assert_eq!(
            *source.starts.borrow(),
            1,
            "status retries cannot become start retries"
        );
        source.answer(Ok(EnvironmentStatus::Suspended {
            resume_failed: None,
        }));
        fixture.manager.retry_now(host).await.unwrap();
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .unwrap();
        source.answer(Ok(EnvironmentStatus::Stopped));
        fixture.manager.retry_now(host).await.unwrap();
        let mut starts = source.starts.subscribe();
        starts.wait_for(|starts| *starts == 2).await.unwrap();
        fixture
            .manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Stopped {
                        start_failed: Some(_),
                        ..
                    }
                )
            })
            .await
            .unwrap();
    }

    /// A reported seal blocks even the first start after a restart. The
    /// public Deleting state masks the actor, so check its own publication
    /// and count the provider's status reads and starts independently.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn sealed_containers_keep_checking_status_without_starting() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Suspended {
            resume_failed: None,
        }));
        let (fixture, _, host) = stopped_container_fixture(source.clone(), true).await;
        let manager = &fixture.manager;
        manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .unwrap();
        manager.note_sealed(host);
        source.answer(Ok(EnvironmentStatus::Stopped));
        manager.retry_now(host).await.unwrap();
        let check = async |manager: &Arc<ConnectionManager>| {
            let n = source.checks().len();
            tokio::time::timeout(4 * REPROBE_INTERVAL, source.wait_for_checks(n + 2))
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "status checks stalled: {:?}, {:?}",
                        source.checks(),
                        manager.state(host)
                    )
                });
            assert_eq!(
                status_receiver(manager, host).borrow().state,
                HostState::Stopped { start_failed: None }
            );
            assert_eq!(*source.starts.borrow(), 0);
            let mut episode = StoppedEpisode::default();
            // Even a task refused by the locked recheck would be redundant.
            episode.schedule(manager.clone(), host);
            assert!(episode.start.is_none());
        };
        assert!(manager.seal_is_pending(host));
        check(manager).await;
        fixture
            .store
            .remember_environment_seal(host, 123)
            .await
            .unwrap();
        manager.sealed_outcome(host, Some("could not remove".into()));
        assert!(manager.sealed_failed(host));
        check(manager).await;

        manager.shutdown_and_wait().await;
        let restarted = ConnectionManager::start_with_providers(
            fixture.store.clone(),
            fixture.transport.clone(),
            Cadence::default(),
            Providers::new(source.clone(), source.clone()),
            None,
        )
        .await
        .unwrap();
        assert!(restarted.seal_is_pending(host));
        check(&restarted).await;
    }

    /// On this single-threaded runtime a spawned task cannot run until we
    /// yield. Put the seal exactly between the actor's scheduling check and
    /// the task's locked check. The refusal must neither offer Resume nor
    /// re-arm the attempt as a busy refusal would.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_scheduled_start_observes_a_later_seal() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Suspended {
            resume_failed: None,
        }));
        let (fixture, _, host) = stopped_container_fixture(source.clone(), true).await;
        let manager = &fixture.manager;
        manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .unwrap();
        let mut episode = StoppedEpisode::default();
        episode.schedule(manager.clone(), host);
        let task = episode
            .start
            .as_mut()
            .expect("start scheduled before deletion");
        manager.note_sealed(host);
        let result = task.await;
        assert!(
            matches!(&result, Ok(Err(error)) if error.to_string().contains("being deleted")),
            "{result:?}"
        );
        assert!(!episode.finish(manager, host, result));
        assert!(episode.attempted && episode.start.is_none());
        assert!(episode.failed.is_none() && episode.diagnostic.is_none());
        assert_eq!(*source.starts.borrow(), 0);
    }

    /// A container can stop while something else is at work on its host, an
    /// update for one. If the refusal counted as the one automatic start, the
    /// container would stay stopped until the user pressed Resume, although the
    /// other work was over moments later.
    ///
    /// Specified: while another operation holds the host, checks that find it
    /// Stopped start nothing and show no failure. Once the operation ends, a
    /// status check makes exactly one start, and that start's real failure is
    /// shown and not repeated.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_busy_host_does_not_use_up_the_automatic_start() {
        // Suspended first, so the lock is held before Stopped is ever seen.
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Suspended {
            resume_failed: None,
        }));
        let (fixture, _place, host) = stopped_container_fixture(source.clone(), true).await;
        let manager = &fixture.manager;
        manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .unwrap();
        let other_operation = manager.try_host_provision_lock(host).expect("nothing runs");
        source.answer(Ok(EnvironmentStatus::Stopped));
        manager.retry_now(host).await.unwrap();
        manager
            .wait_for_state(host, |state| matches!(state, HostState::Stopped { .. }))
            .await
            .unwrap();
        // Each check starts only after the refusal of the one before it was
        // handled, so this covers more than one refused start.
        let observations = source.checks().len();
        source.wait_for_checks(observations + 2).await;
        assert_eq!(*source.starts.borrow(), 0, "the host is still busy");
        assert_eq!(
            manager.state(host),
            Some(HostState::Stopped { start_failed: None }),
            "a refusal that started nothing is no failed start"
        );

        drop(other_operation);
        let state = manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Stopped {
                        start_failed: Some(_)
                    }
                )
            })
            .await
            .unwrap();
        assert!(
            matches!(&state, HostState::Stopped { start_failed: Some(reason) } if reason.contains("scripted automatic start failed")),
            "{state:?}"
        );
        let observations = source.checks().len();
        source.wait_for_checks(observations + 2).await;
        assert_eq!(
            *source.starts.borrow(),
            1,
            "one start once the host is free, and none after it failed"
        );
    }

    /// A provider answer cannot resolve who owns the supervisor. Retry
    /// must keep that refusal and its Take over identity, but still show
    /// the suspension so Hosts can withhold competing actions. Only a
    /// fresh check can clear it, even if that check also prevents dialing.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn retry_keeps_an_observed_suspension_beside_an_ownership_refusal() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Running));
        let (fixture, host) = sandbox_fixture(
            Arc::clone(&source),
            Script {
                owner_refusal: Some(farhelm_proto::HelmOwnerRefusal {
                    tag: "ab12".into(),
                    owner_revision: "owner-1".into(),
                    connected: true,
                    last_connected_at: 42,
                }),
                ..Script::default()
            },
        )
        .await;
        let manager = &fixture.manager;
        let mut published = status_receiver(manager, host);
        let original = manager
            .wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::OwnedElsewhere {
                        suspending_observed_at: None,
                        ..
                    }
                )
            })
            .await
            .unwrap();
        assert_eq!(fixture.transport.attempts(host).len(), 1);

        // Wait for each Retry to settle. The provider answer alone does
        // not prove the final refusal publication kept the new evidence.
        let mut first_observed = None;
        for answer in [
            EnvironmentStatus::Suspending,
            EnvironmentStatus::Suspending,
            EnvironmentStatus::Missing("Delete this host".into()),
        ] {
            let prior = published.borrow().refusal_attempt;
            source.answer(Ok(answer.clone()));
            assert!(manager.retry_now(host).await.unwrap());
            let mut state = tokio::time::timeout(
                Duration::from_secs(600),
                published.wait_for(|s| s.refusal_attempt > prior),
            )
            .await
            .expect("Retry should settle the refusal")
            .unwrap()
            .state
            .clone();
            let HostState::OwnedElsewhere {
                suspending_observed_at,
                ..
            } = &mut state
            else {
                panic!("lost ownership refusal: {state:?}");
            };
            if answer == EnvironmentStatus::Suspending {
                let observed = suspending_observed_at
                    .take()
                    .expect("missing suspension time");
                assert_eq!(*first_observed.get_or_insert(observed), observed);
                let checks = source.checks().len();
                assert!(
                    tokio::time::timeout(REPROBE_INTERVAL * 2, source.wait_for_checks(checks + 1))
                        .await
                        .is_err(),
                    "a refusal stays frozen"
                );
            }
            assert_eq!(state, original);
            assert_eq!(fixture.transport.attempts(host).len(), 1);
        }
        assert_eq!(fixture.transport.releases(host), 2);
    }

    /// An external suspension can fall back to Running. The actor must
    /// close stale masters even when it never observes a completed pause,
    /// and must not attribute the operation to Farhelm or dial mid-pause.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_suspending_sandbox_waits_for_confirmation_or_running() {
        use crate::tensorlake::api::SandboxStatus;
        let sandboxes = ScriptedEnvironments::new(sandbox_status(SandboxStatus::Suspending));
        let (fixture, host) = sandbox_fixture(Arc::clone(&sandboxes), Script::default()).await;
        let manager = &fixture.manager;
        let first = manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::EnvironmentChanging { .. })
            })
            .await
            .unwrap();
        assert!(matches!(
            first,
            HostState::EnvironmentChanging {
                direction: farhelm_proto::LifecycleDirection::Suspending,
                requested_at: None,
                observed_at: Some(1..),
                starting: false,
            }
        ));
        sandboxes.wait_for_checks(3).await;
        assert_eq!(manager.state(host), Some(first));
        assert_eq!(fixture.transport.releases(host), 1);
        assert!(fixture.transport.attempts(host).is_empty());

        sandboxes.answer(sandbox_status(SandboxStatus::Running));
        manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .unwrap();
        assert_eq!(fixture.transport.attempts(host).len(), 1);

        // The next suspension completes. Only then can the actor report
        // Suspended, and the observer still has no evidence of who asked.
        assert_eq!(fixture.transport.releases(host), 1);
        sandboxes.answer(sandbox_status(SandboxStatus::Suspending));
        assert!(manager.retry_now(host).await.unwrap());
        manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::EnvironmentChanging { .. })
            })
            .await
            .unwrap();
        assert_eq!(fixture.transport.releases(host), 2);
        sandboxes.answer(sandbox_status(SandboxStatus::Suspended));
        let confirmed = manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .unwrap();
        assert!(matches!(
            confirmed,
            HostState::Suspended {
                suspension: None,
                ..
            }
        ));
        assert_eq!(fixture.transport.attempts(host).len(), 1);
    }

    /// Why: dialing a suspended sandbox is refused by the gateway at best
    /// and hangs on a stale shared connection at worst; the host must read
    /// Suspended instead, cost one API call per re-probe, and come back on
    /// its own when the sandbox is resumed elsewhere (P7, D5).
    ///
    /// Spec: with Tensorlake reporting the sandbox suspended, the actor
    /// publishes Suspended without ever dialing, releases the host's shared
    /// ssh connections once on the way in, and checks again once per
    /// re-probe interval with the first observation time kept. Re-probes
    /// recover persisted attribution and preserve a newer confirmation even
    /// across an active probe using an older registry row.
    /// Running retires the earlier attribution. A stale row must not bring
    /// it back when Retry sees a later pause, even after actor replacement.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_suspended_sandbox_is_never_dialed_and_resumes_by_itself() {
        use crate::tensorlake::api::SandboxStatus;
        let sandboxes = ScriptedEnvironments::new(sandbox_status(SandboxStatus::Suspended));
        let (fixture, host) = sandbox_fixture(Arc::clone(&sandboxes), Script::default()).await;
        let first = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .expect("actor is running");
        let HostState::Suspended {
            observed_at,
            suspension: None,
            resume_failed: None,
        } = first
        else {
            panic!("expected an ordinary suspension, got {first:?}");
        };
        assert_eq!(fixture.transport.releases(host), 1);
        assert!(
            fixture
                .store
                .set_environment_suspension(
                    host,
                    Some(crate::store::EnvironmentSuspension {
                        at: 10,
                        cause: farhelm_proto::SuspendCause::Idle
                    })
                )
                .await
                .unwrap()
        );
        let checks = sandboxes.wait_for_checks(3).await;
        assert_eq!(
            checks
                .windows(2)
                .map(|pair| pair[1] - pair[0])
                .collect::<Vec<_>>(),
            [REPROBE_INTERVAL, REPROBE_INTERVAL],
            "one check per re-probe, none in between"
        );
        assert!(fixture.transport.attempts(host).is_empty(), "never dialed");
        assert_eq!(
            fixture.transport.releases(host),
            1,
            "released on the way in only"
        );
        assert_eq!(
            fixture.manager.state(host),
            Some(HostState::Suspended {
                observed_at,
                suspension: Some(crate::store::EnvironmentSuspension {
                    at: 10,
                    cause: farhelm_proto::SuspendCause::Idle
                }),
                resume_failed: None
            }),
            "re-probes keep the first observation time and load persisted attribution"
        );

        // Model a confirmed state joined to an older actor row, then force
        // an active probe. The confirmed stamp must survive the stale read.
        let checked = sandboxes.checks().len();
        fixture
            .manager
            .hold_connection(
                host,
                HostState::Suspended {
                    observed_at,
                    suspension: Some(crate::store::EnvironmentSuspension {
                        at: 30,
                        cause: farhelm_proto::SuspendCause::User,
                    }),
                    resume_failed: None,
                },
            )
            .await;
        fixture.manager.release_hold(host, true);
        sandboxes.wait_for_checks(checked + 1).await;
        assert!(matches!(
            fixture.manager.state(host),
            Some(HostState::Suspended {
                suspension: Some(crate::store::EnvironmentSuspension {
                    at: 30,
                    cause: farhelm_proto::SuspendCause::User
                }),
                ..
            })
        ));

        sandboxes.answer(sandbox_status(SandboxStatus::Running));
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await
            .expect("the host connects once the sandbox runs again");
        assert_eq!(fixture.transport.attempts(host).len(), 1);

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            let rows = fixture.store.list_hosts().await.unwrap();
            let row = rows.iter().find(|row| row.id == host).unwrap();
            if row.environment_suspension.is_none() {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "Running should clear the stored stamp"
            );
        }
        let manager = &fixture.manager;
        for replace_actor in [false, true] {
            if replace_actor {
                // The next Running probe retires the actor at its dial.
                sandboxes.answer(sandbox_status(SandboxStatus::Running));
                fixture
                    .transport
                    .edit(host, |script| script.panic_on_dial = true);
                assert!(manager.retry_now(host).await.unwrap());
                manager
                    .wait_for_state(host, |s| matches!(s, HostState::Retired { .. }))
                    .await
                    .expect("the actor retired after the failed dial");
            }
            let running_seen_at = manager.running_seen_at(host).unwrap();
            sandboxes.answer(sandbox_status(SandboxStatus::Suspended));
            fixture
                .store
                .set_environment_suspension(
                    host,
                    Some(crate::store::EnvironmentSuspension {
                        at: 10,
                        cause: farhelm_proto::SuspendCause::Idle,
                    }),
                )
                .await
                .unwrap();
            assert!(manager.retry_now(host).await.unwrap());
            let later = manager
                .wait_for_state(host, |s| matches!(s, HostState::Suspended { .. }))
                .await
                .expect("Retry observes the later pause");
            assert_eq!(manager.running_seen_at(host), Some(running_seen_at));
            assert!(
                matches!(later, HostState::Suspended {
                observed_at, suspension: None, ..
            } if observed_at >= running_seen_at),
                "later pause has its own observation: {later:?}"
            );
        }
    }

    /// A repeated Suspend on a pause made outside Farhelm must not look
    /// like a new episode after the actor rechecks the provider. Use a
    /// distinct observation time so a fresh wall clock read cannot pass.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_unattributed_suspend_keeps_its_observation_across_the_recheck() {
        let sandboxes = ScriptedEnvironments::new(sandbox_status(
            crate::tensorlake::api::SandboxStatus::Suspended,
        ));
        let (fixture, host) = sandbox_fixture(Arc::clone(&sandboxes), Script::default()).await;
        let manager = &fixture.manager;
        manager
            .wait_for_state(host, |s| matches!(s, HostState::Suspended { .. }))
            .await
            .unwrap();
        let shown = HostState::Suspended {
            observed_at: 123,
            suspension: None,
            resume_failed: None,
        };
        assert!(manager.hold_connection(host, shown.clone()).await);
        let checks = sandboxes.checks().len();
        manager.release_hold(host, true);
        // The next probe cannot start until the result of the first one
        // has been published. The paused clock advances through the wait.
        tokio::time::timeout(REPROBE_INTERVAL * 3, sandboxes.wait_for_checks(checks + 2))
            .await
            .unwrap_or_else(|_| panic!("no recheck after release: {:?}", manager.state(host)));
        assert_eq!(manager.state(host), Some(shown));
        assert_eq!(fixture.transport.releases(host), 1);
    }

    /// The error of a host that is Unreachable, for the refusals below.
    async fn unreachable_error(manager: &ConnectionManager, host: HostId) -> String {
        let state = manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        let HostState::Unreachable { last_error, .. } = state else {
            unreachable!()
        };
        last_error
    }

    /// Why: a sandbox suspended before its setup finished used to say only
    /// "run setup again", and that rerun then failed because of the
    /// suspension. Its host has to show Suspended, which is what offers Resume.
    /// Its supervisor may still be a copy from the image, so nothing may dial
    /// it, whatever Tensorlake answers (R-W601X).
    ///
    /// Spec: for a host with a saved sandbox and no install locations, as a
    /// restarted helm finds it, Suspending and then Suspended show as on any
    /// sandbox. Once it runs, the host says to run setup again. The suspension
    /// the user asked for ends there: a later one shows neither its time nor
    /// its cause. No step dials.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_unfinished_sandbox_shows_its_suspension_and_is_never_dialed() {
        use crate::tensorlake::api::SandboxStatus;
        let asked_for = crate::store::EnvironmentSuspension {
            at: 10,
            cause: farhelm_proto::SuspendCause::User,
        };
        let sandboxes = ScriptedEnvironments::new(sandbox_status(SandboxStatus::Suspending));
        let (fixture, host) = sandbox_fixture_with(
            Arc::clone(&sandboxes),
            Script::default(),
            Some("sbx-1"),
            async |store, host| {
                store
                    .set_environment_suspension(host, Some(asked_for))
                    .await
                    .unwrap();
            },
        )
        .await;
        let manager = &fixture.manager;
        manager
            .wait_for_state(host, |state| {
                matches!(state, HostState::EnvironmentChanging { .. })
            })
            .await
            .unwrap();
        sandboxes.answer(sandbox_status(SandboxStatus::Suspended));
        let first = manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .unwrap();
        assert!(
            matches!(first, HostState::Suspended { suspension: Some(shown), .. } if shown == asked_for),
            "the premise: the user's own suspension is shown: {first:?}"
        );

        sandboxes.answer(sandbox_status(SandboxStatus::Running));
        assert!(manager.retry_now(host).await.unwrap());
        let refusal = unreachable_error(manager, host).await;
        assert!(refusal.contains("Run setup again"), "{refusal}");
        assert_eq!(
            status_receiver(manager, host).borrow().environment_status,
            Some(EnvironmentStatus::Running)
        );

        sandboxes.answer(sandbox_status(SandboxStatus::Suspended));
        assert!(manager.retry_now(host).await.unwrap());
        let later = manager
            .wait_for_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await
            .unwrap();
        assert!(
            matches!(
                later,
                HostState::Suspended {
                    suspension: None,
                    ..
                }
            ),
            "seen running in between: {later:?}"
        );
        assert!(fixture.transport.attempts(host).is_empty(), "never dialed");
    }

    /// Why: what the helm may ask, and what an answer proves, depends on what
    /// it recorded about the sandbox. Without any record, the sandbox's name
    /// could belong to somebody else's (R-37D2V). A create that is not found
    /// may still appear and bill (R-689P5). A saved sandbox that is gone cannot
    /// be set up any more, so advice to run setup again would lead nowhere
    /// (R-BPR6W).
    ///
    /// Spec: with no install locations, a host with no recorded create is not
    /// checked, even on Retry. An outstanding create that is not found, and no
    /// answer, leave no observation, not even the Running seen before. All
    /// three say to run setup again. A saved sandbox that is gone says to
    /// delete the host. A Running or a failed status never leads to a dial.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it() {
        let not_found = || {
            Ok(crate::tensorlake::hosts::not_found(
                "farhelm-host-k7q2-gpu-dev-m3x9",
            ))
        };
        let unanswered = || {
            Err(StatusUnanswered(
                "could not ask".into(),
                None,
                AskAgain::Later,
            ))
        };
        for (case, saved, pending, last, advice, observed) in [
            (
                "no create",
                None,
                false,
                not_found(),
                "Run setup again",
                None,
            ),
            (
                "an outstanding create",
                None,
                true,
                not_found(),
                "Run setup again",
                None,
            ),
            (
                "no answer",
                Some("sbx-1"),
                false,
                unanswered(),
                "Run setup again",
                None,
            ),
            (
                "a saved sandbox",
                Some("sbx-1"),
                false,
                not_found(),
                "Delete this host",
                not_found().ok(),
            ),
        ] {
            let sandboxes = ScriptedEnvironments::new(Ok(EnvironmentStatus::Running));
            let (fixture, host) = sandbox_fixture_with(
                Arc::clone(&sandboxes),
                Script::default(),
                saved,
                async |store, host| {
                    if pending {
                        assert!(
                            store
                                .set_tensorlake_pending_create(
                                    host,
                                    Some((
                                        1,
                                        crate::tensorlake::reach::fingerprint_of("tl_test_key")
                                    ))
                                )
                                .await
                                .unwrap()
                        );
                    }
                },
            )
            .await;
            let manager = &fixture.manager;
            let refusal = unreachable_error(manager, host).await;
            assert!(refusal.contains("Run setup again"), "{case}: {refusal}");
            let recorded = saved.is_some() || pending;
            let mut status = status_receiver(manager, host);
            assert_eq!(
                status.borrow_and_update().environment_status,
                recorded.then_some(EnvironmentStatus::Running),
                "{case}"
            );

            let checks = sandboxes.checks().len();
            assert_eq!(checks > 0, recorded, "{case}");
            sandboxes.answer(last);
            assert!(manager.retry_now(host).await.unwrap());
            if recorded {
                // The second check starts only once the first one's result
                // has been published.
                sandboxes.wait_for_checks(checks + 2).await;
            } else {
                // Retry nudges a separate channel. The actor keeps the old
                // Unreachable visible until it publishes the attempt's result,
                // even when the two failures are identical. Require a fresh
                // publication before the next scheduled probe can stand in.
                tokio::time::timeout(REPROBE_INTERVAL / 2, async {
                    loop {
                        status.changed().await.expect("actor is running");
                        if matches!(
                            status.borrow_and_update().state,
                            HostState::Unreachable { .. }
                        ) {
                            break;
                        }
                    }
                })
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "{case}: retry did not finish: {:?}, checks: {:?}",
                        status.borrow().state,
                        sandboxes.checks()
                    )
                });
                assert!(
                    sandboxes.checks().is_empty(),
                    "{case}: retry asked Tensorlake"
                );
            }
            let refusal = unreachable_error(manager, host).await;
            assert!(refusal.contains(advice), "{case}: {refusal}");
            assert_eq!(
                status_receiver(manager, host).borrow().environment_status,
                observed,
                "{case}"
            );
            assert!(fixture.transport.attempts(host).is_empty(), "{case}");
        }
    }

    /// Why: a connected Tensorlake host must cost no API traffic, and a
    /// running sandbox must connect exactly as any ssh host does.
    ///
    /// Spec: with the sandbox running, the actor checks once, dials once
    /// and connects; while it stays connected, through several refreshes, no
    /// further check is made.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_running_sandbox_is_dialed_and_not_checked_while_connected() {
        use crate::tensorlake::api::SandboxStatus;
        let sandboxes = ScriptedEnvironments::new(sandbox_status(SandboxStatus::Running));
        let (fixture, host) = sandbox_fixture(Arc::clone(&sandboxes), Script::default()).await;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await
            .expect("actor is running");
        // Several refresh intervals of an established connection.
        tokio::time::sleep(REFRESH_INTERVAL * 10).await; // sleep-ok: an observation window over which no check may happen
        assert!(
            fixture.transport.requests(host).len() >= 5,
            "premise: refreshes ran"
        );
        assert!(matches!(
            fixture.manager.state(host),
            Some(HostState::Connected { .. })
        ));
        assert_eq!(sandboxes.checks().len(), 1);
        assert_eq!(fixture.transport.attempts(host).len(), 1);
        assert_eq!(fixture.transport.releases(host), 0);
    }

    /// A blocked cache completion can exceed the proxy's idle budget even
    /// after ListSessions succeeds. The real writer must keep an opted-in
    /// Tensorlake peer alive without another refresh, and keep its token.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn tensorlake_heartbeats_survive_cache_work_beyond_the_proxy_budget() {
        use crate::tensorlake::api::SandboxStatus;
        let sandboxes = ScriptedEnvironments::new(sandbox_status(SandboxStatus::Running));
        let (fixture, host) = sandbox_fixture(
            sandboxes,
            Script {
                stdin_idle_limit: Some(Duration::from_secs(120)),
                ..Script::default()
            },
        )
        .await;
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .unwrap();
        let token = fixture.manager.status(host).unwrap().incarnation;
        let cache = fixture.manager.host_write_lock(host).await.unwrap();
        let before = fixture.transport.requests(host).len();
        // sleep-ok: let the next refresh reach the held cache-completion boundary.
        tokio::time::sleep(REFRESH_INTERVAL * 2).await;
        let blocked = fixture.transport.requests(host).len();
        assert_eq!(
            blocked,
            before + 1,
            "premise: one refresh reached the cache lock"
        );
        let mut beats = fixture.transport.heartbeats.subscribe();
        let mut observed = 0;
        for _ in 0..5 {
            tokio::time::timeout(Duration::from_secs(35), async {
                beats
                    .wait_for(|log| log.iter().filter(|(id, _)| *id == host).count() > observed)
                    .await
                    .unwrap();
            })
            .await
            .expect("independent heartbeat reached the opted-in peer");
            observed = beats.borrow().iter().filter(|(id, _)| *id == host).count();
        }
        let times: Vec<_> = beats
            .borrow()
            .iter()
            .filter(|(id, _)| *id == host)
            .map(|(_, at)| *at)
            .collect();
        assert!(times.last().unwrap().duration_since(times[0]) >= Duration::from_secs(120));
        assert!(
            times
                .windows(2)
                .all(|pair| pair[1] - pair[0] == Duration::from_secs(30))
        );
        assert_eq!(
            fixture.transport.requests(host).len(),
            blocked,
            "cache work still blocks polling"
        );
        let current = fixture.manager.status(host).unwrap();
        assert!(current.state.is_connected());
        assert!(
            tokio::time::timeout(Duration::ZERO, current.client.unwrap().closed())
                .await
                .is_err()
        );
        assert_eq!(current.incarnation, token);
        assert_eq!(fixture.transport.attempts(host).len(), 1);
        assert!(
            fixture
                .transport
                .closures
                .borrow()
                .iter()
                .all(|id| *id != host)
        );
        drop(cache);
        fixture.manager.shutdown();
    }

    /// Why: an API outage or a cleared key must not take running Tensorlake
    /// hosts offline (a decision recorded in the design), but a failure
    /// must still say that Tensorlake could not be asked.
    ///
    /// Spec: with the check unavailable, the actor dials; a reachable host
    /// connects and establishes Running evidence. An unreachable one shows
    /// both the dial's failure and the check's reason.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_unanswered_status_check_dials_anyway() {
        let sandboxes = ScriptedEnvironments::new(Err(crate::tensorlake::hosts::unanswered(
            "no Tensorlake API key is saved".into(),
        )));
        let (fixture, host) = sandbox_fixture(Arc::clone(&sandboxes), Script::default()).await;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await
            .expect("a reachable host connects without an answer");
        assert!(fixture.manager.running_seen_at(host).is_some());

        let sandboxes = ScriptedEnvironments::new(Err(crate::tensorlake::hosts::unanswered(
            "no Tensorlake API key is saved".into(),
        )));
        let (fixture, host) = sandbox_fixture(
            Arc::clone(&sandboxes),
            Script {
                reachable: false,
                ..Script::default()
            },
        )
        .await;
        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        let HostState::Unreachable { last_error, .. } = state else {
            unreachable!()
        };
        assert!(last_error.contains("is down"), "{last_error}");
        assert!(
            last_error.contains("could not ask Tensorlake")
                && last_error.contains("no Tensorlake API key is saved"),
            "{last_error}"
        );
        assert_eq!(
            fixture.transport.attempts(host).len(),
            7,
            "the whole ladder dialed"
        );
    }

    /// A failed dial says nothing about compute. Keep a Running answer
    /// through that failure, but discard it as soon as the next check
    /// goes unanswered, even though the host remains unreachable.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_unanswered_check_replaces_running_after_a_failed_dial() {
        let source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Running));
        let (fixture, host) = sandbox_fixture(
            Arc::clone(&source),
            Script {
                reachable: false,
                ..Script::default()
            },
        )
        .await;
        let manager = &fixture.manager;
        let observation = || {
            manager
                .snapshots()
                .into_iter()
                .find(|snapshot| snapshot.id == host)
                .unwrap()
                .environment_status
        };
        manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .unwrap();
        assert_eq!(observation(), Some(EnvironmentStatus::Running));
        source.answer(Err(StatusUnanswered(
            "provider unavailable".into(),
            None,
            AskAgain::Later,
        )));
        manager.wait_for_state(host, |state| {
            matches!(state, HostState::Unreachable { last_error, .. } if last_error.contains("provider unavailable"))
        }).await.unwrap();
        assert_eq!(observation(), None);
        assert!(
            manager.running_seen_at(host).is_some(),
            "earlier Running still retires old suspension stamps"
        );
    }

    /// A status lookup can spend the whole attempt waiting for a probe.
    /// The failure must name that boundary without inferring a supervisor
    /// dial or SSH invocation from the environment's normal route.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_status_deadline_before_spawn_does_not_claim_a_dial() {
        let mut source = ScriptedEnvironments::new(Ok(EnvironmentStatus::Running));
        Arc::get_mut(&mut source).unwrap().stall_status = true;
        let (fixture, host) = sandbox_fixture(Arc::clone(&source), Script::default()).await;
        let mut published = status_receiver(&fixture.manager, host);
        let status = tokio::time::timeout(
            CONNECT_ATTEMPT_TIMEOUT * 2,
            published.wait_for(|status| status.connection_failure.is_some()),
        )
        .await
        .expect("a stalled lookup should time out on the first attempt")
        .unwrap();
        assert_eq!(source.checks().len(), 1);
        assert!(fixture.transport.attempts(host).is_empty());
        let detail = &status.connection_failure.as_ref().unwrap().detail;
        assert!(detail.contains("checking host status"));
        assert!(detail.contains("did not complete"));
        assert!(!detail.contains("SSH started"));
        assert!(!detail.contains("supervisor"));
    }

    /// Why: a sandbox deleted outside Farhelm can never come back, so the
    /// host must say so and how to remove it, without dialing a name that no
    /// longer exists.
    ///
    /// Spec: with Tensorlake reporting no such sandbox, every attempt of the
    /// ladder fails without a dial and the host settles Unreachable with the
    /// delete remedy. The first answer already establishes absence. A later
    /// probe can withdraw it without changing the phase or diagnostic, so
    /// that answer alone must wake the hosts feed.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_deleted_sandbox_is_unreachable_with_the_remedy() {
        let sandboxes = ScriptedEnvironments::new(Ok(crate::tensorlake::hosts::not_found(
            "farhelm-host-k7q2-x-m3x9",
        )));
        let (fixture, host) = sandbox_fixture(Arc::clone(&sandboxes), Script::default()).await;
        let mut published = status_receiver(&fixture.manager, host);
        {
            let first = tokio::time::timeout(
                CONNECT_ATTEMPT_TIMEOUT,
                published.wait_for(|status| {
                    matches!(status.state, HostState::Connecting { attempt: 1, .. })
                }),
            )
            .await
            .expect("first retry should be waiting")
            .unwrap();
            assert!(first.missing_resource.is_some());
            assert_eq!(sandboxes.checks().len(), 1);
        }
        let state = fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await
            .expect("actor is running");
        let HostState::Unreachable { last_error, .. } = state else {
            unreachable!()
        };
        // The diagnostic survives the next probe. It must never give
        // unconditional deletion advice beside a newer answer.
        assert!(
            last_error.contains("Delete this host only if Hosts still says"),
            "{last_error}"
        );
        {
            let status = published.borrow();
            assert!(matches!(
                status.environment_status,
                Some(EnvironmentStatus::NotFound(_))
            ));
            assert!(status.missing_resource.is_some());
            let detail = &status.connection_failure.as_ref().unwrap().detail;
            assert!(detail.contains("Checking host status"));
            assert!(detail.contains("Delete this host"));
            assert!(!detail.contains("SSH started"));
        }
        assert!(fixture.transport.attempts(host).is_empty(), "never dialed");
        assert_eq!(
            sandboxes.checks().len(),
            7,
            "one check per attempt of the ladder"
        );

        let revision = fixture.manager.events().revision();
        sandboxes.answer(Ok(EnvironmentStatus::Unknown(last_error.clone())));
        {
            let probe = tokio::time::timeout(
                REPROBE_INTERVAL * 2,
                published.wait_for(|status| {
                    matches!(
                        status.environment_status,
                        Some(EnvironmentStatus::Unknown(_))
                    )
                }),
            )
            .await
            .expect("background probe should replace the answer")
            .unwrap();
            assert!(
                matches!(&probe.state, HostState::Unreachable { last_error: reason, .. } if reason == &last_error)
            );
            assert!(probe.missing_resource.is_none());
            assert!(fixture.manager.events().revision() > revision);
        }
        sandboxes.answer(Ok(EnvironmentStatus::Running));
        tokio::time::timeout(
            REPROBE_INTERVAL * 2,
            fixture
                .manager
                .wait_for_state(host, HostState::is_connected),
        )
        .await
        .expect("the next probe should connect")
        .unwrap();
        assert!(published.borrow().missing_resource.is_none());
    }

    /// A hold acquired while revival reads the registry must reach the
    /// replacement, rather than being captured before the await. The store
    /// mutex and manual poll establish that boundary without relying on task
    /// scheduling. The new actor must park without dialing, preserve the
    /// displayed reason, and reconnect when the current entry is released.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_hold_acquired_during_revivals_registry_read_is_preserved() {
        let fixture = fixture(Cadence::default(), |store, transport| async move {
            let host = store
                .add_ssh_host("held-revival.example", None, None)
                .await
                .unwrap();
            transport.set_script(
                host,
                Script {
                    panic_on_dial: true,
                    ..Script::default()
                },
            );
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Retired { .. }))
            .await
            .expect("premise: the actor has retired before revival");
        fixture
            .transport
            .edit(host, |script| script.panic_on_dial = false);
        let previous = {
            let map = fixture.manager.actors.lock().unwrap();
            Arc::clone(&map.actors.get(&host).unwrap().status)
        };
        let dials = fixture.transport.attempts(host).len();
        let connection = fixture.store.connection_for_test();
        let mut revival = std::pin::pin!(fixture.manager.retry_now(host));
        {
            let _registry_gate = connection.lock();
            let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(revival.as_mut().poll(&mut cx).is_pending());
            assert!(
                fixture.manager.reconcile.try_lock().is_err(),
                "premise: revival owns admission and awaits the registry"
            );
        }
        // Revival stays unpolled after its store await, so the hold arrives
        // after its initial liveness check and before replacement installation.
        let shown = HostState::Unreachable {
            cause: UnreachableCause::TransportFailure,
            last_error: "held during revival".into(),
        };
        assert!(fixture.manager.hold_connection(host, shown.clone()).await);
        let hold = previous.borrow().hold.expect("hold was acquired");
        assert!(revival.await.unwrap());
        let replacement = {
            let map = fixture.manager.actors.lock().unwrap();
            Arc::clone(&map.actors.get(&host).unwrap().status)
        };
        assert!(
            !Arc::ptr_eq(&previous, &replacement),
            "the dead actor was replaced"
        );
        assert_eq!(replacement.borrow().hold, Some(hold));
        assert_eq!(
            replacement.borrow().parked,
            None,
            "the replacement must acknowledge parking for itself"
        );
        let mut status = replacement.subscribe();
        tokio::time::timeout(
            HOLD_PARK_TIMEOUT,
            status.wait_for(|status| status.parked == Some(hold)),
        )
        .await
        .expect("the replacement parks")
        .unwrap();
        assert_eq!(fixture.transport.attempts(host).len(), dials);
        assert_eq!(fixture.manager.state(host), Some(shown));
        assert!(fixture.manager.status(host).unwrap().client.is_none());

        fixture.manager.release_hold(host, true);
        fixture
            .manager
            .wait_for_state(host, HostState::is_connected)
            .await
            .expect("the released replacement connects");
        assert_eq!(fixture.transport.attempts(host).len(), dials + 1);
    }

    /// Why: deleting a Tensorlake host's sandbox closes its shared ssh
    /// connections and then waits on Tensorlake, and the host's own actor
    /// must not reopen a connection (or offer one for routing) in between;
    /// Suspend will rely on the same hold.
    ///
    /// Spec: holding a connected host publishes the given state with no
    /// client at once and returns only once the actor has parked; while
    /// held, neither a retry nudge nor minutes of retry time produce a dial
    /// or a publication; releasing with a fresh window dials at once and
    /// connects again.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_held_connection_dials_nothing_until_released() {
        let fixture = fixture(Cadence::default(), |store, _transport| async move {
            store
                .add_ssh_host("held.example", None, None)
                .await
                .unwrap();
        })
        .await;
        let host = fixture.store.list_hosts().await.unwrap()[1].id;
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await
            .expect("actor is running");
        let shown = HostState::Unreachable {
            cause: UnreachableCause::TransportFailure,
            last_error: "held for the test".to_string(),
        };
        assert!(fixture.manager.hold_connection(host, shown.clone()).await);
        let status = fixture.manager.status(host).unwrap();
        assert_eq!(status.state, shown);
        assert!(status.client.is_none(), "nothing is routable while held");
        fixture.transport.wait_for_closures(host, 1).await;
        let dials = fixture.transport.attempts(host).len();

        fixture.manager.retry_now(host).await.unwrap();
        observe_dials_for(REPROBE_INTERVAL * 4).await;
        assert_eq!(
            fixture.transport.attempts(host).len(),
            dials,
            "no dial while held"
        );
        assert_eq!(
            fixture.manager.state(host),
            Some(shown),
            "no publication while held"
        );

        fixture.manager.release_hold(host, true);
        fixture
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await
            .expect("the released host connects again");
        assert_eq!(fixture.transport.attempts(host).len(), dials + 1);
    }
}
