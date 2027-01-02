//! Wire protocol shared by the helm and supervisors.
//!
//! This crate is the seam that keeps helm and supervisor honestly
//! decoupled: they meet only over this protocol, whether the transport is
//! a local unix socket or an ssh exec channel — "local host" and "remote
//! host" differ only in transport (R-YNFPR). The codec itself is
//! IO-free: frames encode to and decode from byte buffers, so golden
//! tests pin the wire format without async machinery. Transport-agnostic
//! async read/write helpers live in `io`.
//!
//! It also holds the few tokens the helm's HTTP API hands the desktop app for
//! the UI to branch on (`http`): the UI already depends on this crate, and
//! these need one definition both sides read, just like the frame types do.
//!
//! Wire format, deliberately minimal (all integers big-endian):
//!
//! ```text
//! u32  length of everything after this field
//! u8   frame kind: 0 = control, 1 = data
//! u32  channel id (0 for control frames)
//! ...  body
//! ```
//!
//! Control frames carry JSON (`ControlMsg`) on channel 0 — JSON so a human
//! can eyeball a protocol trace. Data frames carry opaque bytes on a
//! per-channel basis. The establishing request fixes their meaning:
//! `Attach` for terminal streams, `BeginUpload` for attachment uploads,
//! `BeginDownload` for file reads, and `BeginTcpRelay` for bidirectional
//! loopback TCP. Keeping these binary keeps PTY, file and socket bytes off
//! the JSON path.
//!
//! ## Paths that cross this protocol are UTF-8-only
//!
//! Every path field that actually travels over the wire (`SessionInfo::cwd`,
//! `ControlMsg::CreateSession::cwd`, and — as of version 6 —
//! `ControlMsg::UploadCommitted::path`) is a Rust `String`, and a `String`
//! is valid UTF-8 by construction — there is no wire representation for a
//! path that isn't. For `UploadCommitted::path` the producing boundary is
//! the supervisor itself: a published attachment path that is not valid
//! UTF-8 (a non-UTF-8 state-directory override is the only way to get
//! one) must fail the commit with an actionable error, never launder
//! through a lossy conversion — the inserted path IS the product here, so
//! a path that merely resembles the real one is worse than a refusal. This is a deliberate v1 contract for *this specific
//! boundary*, not an oversight: a bytes-preserving encoding was considered
//! and rejected, because JSON and SQLite fight arbitrary bytes (as did the
//! old web UI), while every place a session `cwd` actually enters the system
//! (clap's `String` args, JSON request bodies) already rejects non-UTF-8
//! input on its own.
//!
//! The corollary is what matters operationally: a session `cwd` that is
//! not valid UTF-8 cannot be represented on this protocol at all, and must
//! be rejected — loudly, with an actionable error — at the boundary where
//! it first enters (CLI argument parsing, the HTTP API), never
//! lossy-converted into something that merely *resembles* it. A lossy
//! conversion (`Path::to_string_lossy`) does not fail; it silently
//! produces a different path, and every downstream consumer would then act
//! on that different path with no indication anything went wrong. Callers
//! on both sides of this crate must reject at the boundary rather than
//! launder a non-UTF-8 `cwd` through `to_string_lossy` on the way in.
//!
//! This contract governs only paths that are `ControlMsg`/`SessionInfo`
//! fields. It says nothing about host paths that never cross this wire —
//! `farhelm-helm`'s ssh ControlPath and `--remote-state-dir`, for
//! instance, are textual for reasons specific to ssh, and enforce their
//! own UTF-8 requirement independently (see that crate's docs).
//!
//! Terminal *output*, by contrast, is fine as arbitrary bytes — see
//! `Frame::data`. The UTF-8-only rule is specifically about paths, not
//! about the protocol as a whole.

use serde::{Deserialize, Serialize};

pub mod environment;
pub use environment::{
    ContainerLeftoverView, EnvironmentHostView, EnvironmentRunningState, LaunchTarget,
    LifecycleDirection, Place, ProviderKind, RecipePlaceDetails, RecipePlaceView, RunningCost,
    SessionOwnedStop, SuspendCause, TensorlakeRecipeDetails, TunnelState, TunnelView,
    WhenStatusUnanswered,
};

pub mod tcp_relay;

/// Declares a fieldless enum and its `ALL` constant from one list of
/// variants.
///
/// The point is that a variant cannot exist without being in `ALL`. A
/// hand-maintained array next to an enum can only be checked for order and
/// density, not for a variant appended after the last entry, and stable Rust
/// has no variant count to compare against. Generating both from the same
/// token list makes the omission impossible rather than detectable. Used for
/// enums whose `ALL` stands in for "every one of these" somewhere a missing
/// entry would fail silently: the UI's harness picker and search orders are
/// checked against [`LaunchHarness::ALL`], so a harness missing from it would
/// pass those checks while being silently unlaunchable.
///
/// `ALL` lists the variants in declaration order.
macro_rules! enum_with_all {
    ($(#[$enum_meta:meta])* pub enum $name:ident { $($(#[$variant_meta:meta])* $variant:ident,)+ }) => {
        $(#[$enum_meta])*
        pub enum $name {
            $($(#[$variant_meta])* $variant,)+
        }

        impl $name {
            /// Every variant, in declaration order. Generated with the enum
            /// (see `enum_with_all!`), so it cannot drift from it.
            pub const ALL: &'static [$name] = &[$($name::$variant,)+];
        }
    };
}
pub(crate) use enum_with_all;

/// Require named fields even though serde also accepts positional arrays
/// for structs. Both the grid format and SSH tunnel saves require objects.
/// Passing the map directly to the decoder preserves duplicate field errors.
fn object_only<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    use serde::de::{self, MapAccess, Visitor};

    struct ObjectOnly<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectOnly<T> {
        type Value = T;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(de::value::MapAccessDeserializer::new(map))
        }
    }
    deserializer.deserialize_map(ObjectOnly(std::marker::PhantomData))
}

/// The helm's announcement queue, as it serves it to the GUI.
pub mod announcements;
/// Acting `farhelm` commands waiting for the user's approval, as the helm
/// serves them to the GUI (see the module's own docs).
pub mod approvals;
pub mod conversation;
pub mod custom_agents;
// The grid stream a terminal's attachment carries, and the input its viewer
// sends back. Its docs are all its own: an outer doc comment here would make
// rustdoc resolve the module's links from this file, where its items are not
// in scope.
pub mod grid;
// The direct-agent stream a directly integrated agent's attachment carries instead of a grid, and the input its viewer
// sends back. Like `grid`, its docs are its own.
pub mod direct_agent;
/// Stable remote-host identity choices shared with the desktop app.
pub mod host_appearance;
/// The display-only short-name rule; callers retain raw text until rendering.
pub mod host_name;
/// Tokens the UI branches on in the helm's HTTP replies (see the module's own
/// docs).
pub mod http;
pub mod io;
pub mod launch;
/// Shared notices about hosts, as the helm serves them to the GUI.
pub mod notices;
/// Final-extension policy shared by desktop settings and the helm's opener.
pub mod open_extensions;
/// Host provisioning progress, as the helm serves it to the GUI.
pub mod provisioning;
/// Dictation preferences shared by the GUI, helm and configuration importer.
pub mod voice;
// The GUI's one ordered channel to the helm. Its docs are its own, for the
// same rustdoc-link reason as `grid`.
pub mod ui_channel;
pub use ui_channel::{DEFAULT_IDLE_AUTO_SUSPEND_MINUTES, IDLE_AUTO_SUSPEND_MINUTES_RANGE};
// Shared GUI and helm request bodies, including grouped Stop and suspend.
pub mod session_requests;
pub use gui_api::{InspectResumeGoalBody, ResumeGoalInspection};
pub use session_requests::{
    HostStopAndSuspendOutcome, HostStopAndSuspendRequest, HostStopResult, HostStopSessionResult,
    HostStopSessionTarget, HostSuspendOutcome,
};

/// The JSON bodies of the helm's file stat, native save and attachment upload routes, which the helm and its GUI
/// client both use (see the module's own docs).
pub mod file_transfers;

// The control messages beside a terminal socket's grid stream, typed once for both ends (see the module's own docs).
pub mod terminal_socket;

/// What counts as a YOLO launch (see the module's own docs).
pub mod yolo;

pub mod credentials;
/// The feedback submission the UI composes and the helm forwards, with the
/// caps both enforce (see the module's own docs).
pub mod feedback;
/// Helm-GUI API bodies kept in the `gui_api` module directory (configuration
/// export and import so far; see the module's own docs).
pub mod gui_api;
pub mod ntfy;
/// The shared environment recipe catalog and validation.
pub mod recipes;
/// The helm's Tensorlake account settings and compatibility recipe imports.
pub mod tensorlake;

/// Which characters peer-supplied text may not show a human as themselves, and
/// which ones a value is refused for (see the module's own docs).
pub mod text;

/// UTC calendar arithmetic shared by the crates that print dates.
pub mod time;
/// Build classification shared by the GUI's wording and native release decisions.
pub mod version;
pub use launch::{
    ContainerConfig, ContainerEngine, GuardedReviewer, LaunchEffort, LaunchEffortValue,
    LaunchHarness, LaunchPermission, LaunchSelection, NamedConversationCapture,
    NamedConversationStart, RETIRED_CONTAINER_REASON, WRAPPER_PREFIX_MAX_BYTES,
    WRAPPER_PREFIX_MAX_WORDS, check_permission_flags, check_wrapper_prefix,
    check_wrapper_prefix_shape, join_permission_flags, split_permission_flags,
    split_wrapper_prefix,
};
pub use version::{UPGRADE_FLOOR, below_upgrade_floor, is_development_build};
/// Bash placeholder admission and original-source rendering.
pub mod command_shell;
/// The launcher's shared rules: the model catalog, agent-type
/// reconciliation and launch templates.
pub mod launcher;
/// What a session runs, resolved: the launch kinds of R-DTKM4 and R-M92Q2.
pub mod session_launch;
pub use session_launch::{
    CREATE_FIELD_CAP, CommandLaunch, CreateFields, LaunchKind, LaunchRequest, SessionLaunch,
    create_launch_field_bytes,
};

/// Entry-bound session references at the helm's client boundary. Supervisor messages
/// continue carrying bare IDs; this module adds no wire fields or protocol change.
pub mod session_ref;
pub use session_ref::{
    MAX_BARE_SESSION_ID_BYTES, MAX_FULL_SESSION_ID_BYTES, SessionRef, SessionRefError,
    bare_session_id_problem,
};

/// Owned GitHub checkouts: validated repo identity, deterministic naming,
/// and the preview/create payload shapes (see the module's own docs).
pub mod github_checkout;
pub use github_checkout::{
    AcceptedGithubPreview, CheckoutPreviewBinding, ClaimContext, GithubCheckoutIntent,
    GithubCheckoutRequest, GithubPreviewRequest, GithubPreviewResponse, GithubRepo, RepoError,
    ResolvedGithubCheckout, WorkingCopyInfo, parse_github_repo,
};

/// Longest session identity accepted from a protocol peer.
///
/// Farhelm currently mints UUIDs (36 bytes), but the wire treats the value
/// as opaque and the helm embeds it verbatim in REST paths and query
/// strings. One kibibyte leaves ample room for a future identity format
/// while keeping those URLs inside the HTTP request-head limits that carry
/// them. The handshake applies the same bound to `SessionAuth::session_id`, so an
/// authenticated connection cannot retain an identity the rest of the
/// protocol would later refuse.
pub const MAX_SESSION_ID_BYTES: usize = 1024;

/// Protocol version exchanged in the hello. Bumped for incompatible frames,
/// messages or host behavior a communicating peer relies on. The receiving
/// side refuses a mismatch per R-AF6SM. Build versions travel
/// alongside for diagnostics only and never gate anything.
///
/// There is no compatibility across protocol versions (R-HECB1): a bump
/// requires upgrading every supervisor, and a peer on another version is
/// refused at the hello before any other message is exchanged. Nothing in
/// this crate, the helm, or the supervisor decodes, tests, or shims another
/// version's messages; the hello itself is the one exception, because it is
/// what carries the version a peer is refused by.
///
/// Builds that share a protocol version do talk to each other (an older
/// supervisor build shows as `old version` but stays connected), so within
/// one version the additive discipline applies: new optional fields with
/// decode defaults are fine WHEN ignoring one is harmless; a field whose
/// omission changes behavior, a new tagged variant, a new REQUIRED field,
/// or a field REMOVAL earns the next bump. A field whose whole purpose is
/// to CHANGE what the receiver does is not additive, whatever serde makes
/// of it: R-7H7DZ's "Incompatible versions refuse to connect with a clear,
/// actionable error; there is no silent degradation" is the standard, and
/// the hello refusal is the machinery that meets it.
///
/// A launch ([`SessionLaunch`], [`CommandLaunch`]) is the exception to
/// "optional fields are fine": it refuses unknown fields on purpose, so a
/// peer can never run a launch while silently dropping part of what it was
/// told (a YOLO answer, a resume command). Any new launch field therefore
/// earns the next bump.
/// Template fields also refuse unknown fields and travel inside agent control
/// replies; adding one has the same strict-decoder constraint even though the
/// template itself is stored only by the helm.
///
/// The GUI edge has no hello either: the desktop app embeds its helm, so the
/// two are always the same build.
///
/// Two standing decisions shape what this protocol carries. There is no
/// supervisor-to-helm push channel except for the messages R-V4HZN lists
/// (`crates/SHARED/agent-relay.md`), such as [`ControlMsg::AgentRequest`]
/// (an agent inside a session has no route back to the helm's machine) and
/// [`ControlMsg::TcpTunnelAccepted`] (only the helm can select the
/// destination of a socket accepted on the host). The helm learns session and
/// terminal state by drain and post-write wake. And remembered launcher
/// defaults never travel here: the helm resolves them into a concrete launch
/// bundle before it sends a create.
///
/// `protocol_version_is_pinned_at_136` (renamed at every bump) and
/// `unknown_control_message_tag_fails_decode` below, plus the loop-level
/// teardown test in the farhelm crate's e2e suite, pin the number and the
/// fact that an unknown message tag is fatal rather than ignored.
///
/// Why each past version was bumped is history, kept in lore:
/// `lore/2026-08-20-protocol-version-changelog.md` (versions 2 through 11)
/// and `lore/2026-09-25-protocol-version-notes-to-v30.md` (through 30). A
/// future bump records its reason in the commit that makes it, and in
/// the module spec tree when it establishes a wire contract later readers
/// need; this comment states only the rules in force.
pub const PROTOCOL_VERSION: u32 = 136;

/// The supervisor database's current schema version: the one this build's
/// supervisor creates, migrates older databases up to, and refuses to open
/// past.
///
/// The supervisor's store owns the schema and its migration ladder
/// (`crates/farhelm-supervisor/src/store.rs`, where it reads this as
/// `SCHEMA_VERSION`); the number lives here because two other places need it
/// and neither may link the supervisor (R-8F135). The supervisor's hello
/// reports it as `database_schema`, and the helm's Update compares a host's
/// reported value against it to refuse installing a supervisor that would
/// refuse that host's database. Bumping it is a store change: it goes with
/// the matching migration step and the fresh schema's `user_version` in the
/// store, never on its own.
pub const SUPERVISOR_SCHEMA_VERSION: i64 = 48;

/// The most characters an [`AgentVerb::Notify`] reason may have once the helm has cleaned it; the helm refuses a longer
/// one rather than cut it. One short sentence is what the instruction asks for; the cap keeps a runaway reason out of
/// the bell and the ntfy alert.
pub const AGENT_NOTIFY_REASON_CAP: usize = 500;

/// The longest link, in UTF-8 bytes, that an agent may ask the helm to open (R-VNDSJ) and that a tunnel may carry
/// (R-EAST9). A link the user clicks in the app opens directly and is not held to it (R-47Y29). It lives here because
/// three places hold a link to it on their own: the helm, which judges every link it is asked to open; the supervisor,
/// which must not relay an agent's longer one; and the app, which must not offer to tunnel a link the helm would refuse.
pub const MAX_URL_BYTES: usize = 4096;

/// What an agent is told when its link is over [`MAX_URL_BYTES`]. The supervisor and the helm both refuse one, and share
/// the words so that the answer does not depend on which of them got to it first.
pub const URL_TOO_LONG: &str = "the URL is too long (maximum 4096 bytes)";

/// The most connections one host's outbound tunnels carry at once (R-8GDN4),
/// and separately its localhost tunnels (R-ES0QW). The supervisor and the helm
/// each count outbound ones on their own, so a change to it is behavior the two
/// sides rely on (R-BHMV9).
pub const MAX_TCP_TUNNEL_CONNECTIONS: usize = 256;

/// A claim cannot exceed the recipe's existing mapping limit.
pub const MAX_TCP_TUNNEL_PORTS: usize = 32;

/// Both hosts enforce this decimal 100 MB cap, set when the old browser client's saves buffered the body.
pub const DOWNLOAD_LIMIT_BYTES: u64 = 100_000_000;

/// The host's answer to a hover. Refusals are data so the UI can distinguish a
/// folder or oversized file from a transport failure without parsing prose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadFileStatus {
    Ready,
    NotFound,
    Folder,
    TooLarge,
    NotReadable,
    NotRegular,
}

/// Resolved host path and fresh metadata. An absent size means no readable
/// metadata was available; callers must not infer a zero-byte file from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadFileInfo {
    pub path: String,
    pub size: Option<u64>,
    pub status: DownloadFileStatus,
}

// ---------------------------------------------------------------------------
// Managed credential files (`ControlMsg::SyncCredentialFile`)
// ---------------------------------------------------------------------------

/// Largest `agent-credentials` file the helm may hand a supervisor over the protocol.
///
/// Equal to the supervisor reader's own cap (`farhelm_common::recipe_credentials::MAX_FILE_BYTES`), so the
/// supervisor never installs a file its spawn path would refuse as too large. This crate does not depend on
/// `farhelm-common`, so the supervisor's tests assert the two stay equal.
pub const MAX_SYNCED_AGENT_CREDENTIALS_BYTES: usize = 1024 * 1024;

/// Largest `github-token` file the helm may hand a supervisor over the protocol.
///
/// A GitHub token is tens of bytes; the bound exists so a request cannot make the supervisor write an arbitrarily
/// large file into its state directory, not to fit any particular token format.
pub const MAX_SYNCED_GITHUB_TOKEN_BYTES: usize = 4096;

// A maximal payload must still fit one control frame after JSON escaping, which can grow a byte to at most six
// (`\u00XX` for a control character). The slack covers the message's other fields.
const _: () = assert!(MAX_SYNCED_AGENT_CREDENTIALS_BYTES * 6 + 4096 <= MAX_FRAME_LEN as usize);
const _: () = assert!(MAX_SYNCED_GITHUB_TOKEN_BYTES <= MAX_SYNCED_AGENT_CREDENTIALS_BYTES);

/// Which of Farhelm's own private credential files in the supervisor's state directory a
/// [`ControlMsg::SyncCredentialFile`] replaces or removes.
///
/// A closed set on purpose: the request names a slot, never a path, so a helm cannot use it to write anywhere else
/// on the host, and in particular never into a vendor's configuration (`~/.claude*`, `~/.codex`, `~/.gitconfig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialFileSlot {
    /// `<state_dir>/agent-credentials`: the managed launch environment (API endpoint settings and tokens) the
    /// supervisor reads at every agent spawn.
    AgentCredentials,
    /// `<state_dir>/github-token`: the `GH_TOKEN` the supervisor injects into agents, tabs and managed clones.
    GithubToken,
}

impl CredentialFileSlot {
    /// The most bytes this slot's file content may have. Both ends enforce it: the helm before it sends, the
    /// supervisor before it writes.
    pub const fn max_bytes(self) -> usize {
        match self {
            CredentialFileSlot::AgentCredentials => MAX_SYNCED_AGENT_CREDENTIALS_BYTES,
            CredentialFileSlot::GithubToken => MAX_SYNCED_GITHUB_TOKEN_BYTES,
        }
    }
}

/// Secret text on the wire whose `Debug` never prints the value (R-TD045).
///
/// `ControlMsg` derives `Debug`, and the supervisor logs unexpected messages with it, so a secret carried as a
/// plain `String` would reach logs the first time a message is misrouted. This wrapper keeps the derived `Debug`
/// of every enclosing type safe, as [`SessionAuth`]'s hand-written one does for its token. Serialization is
/// transparent: on the wire it is an ordinary JSON string.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SecretText(pub String);

impl std::fmt::Debug for SecretText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretText(<redacted>)")
    }
}

/// Most sessions one [`ControlMsg::SessionList`] reply carries; a supervisor
/// with more cuts the list here and says so with `truncated`.
///
/// The number is a ceiling on the fleet the product is built for, not a
/// page size: R-H5R6G fixes the scale assumption at
/// tens of sessions on a few hosts, and asks that the list be served and
/// held whole up to R-39S32's "fixed cap of a few hundred". Five hundred is an
/// order of magnitude past the assumption — comfortably above anything a
/// person accumulates by hand, so hitting it means something has gone
/// wrong (a runaway agent spawning sessions, retained sessions nobody deletes)
/// rather than an ordinary fleet — while staying small enough that every
/// consumer downstream (the helm merging and sorting every host's reply
/// in memory, the desktop app holding the capped array) does so in
/// milliseconds. It is also what keeps a whole reply under
/// [`MAX_FRAME_LEN`] for any ordinary fleet: a `SessionInfo` is a few
/// hundred bytes, or about three kilobytes for a session holding its full
/// ten notifications, so five hundred of them stay a fraction of the frame.
/// A fleet of deliberately fat records (titles near the supervisor's
/// 64 KiB field cap) could still overflow the frame; the writer refuses
/// such a frame whole and the helm keeps its previous cache, which is an
/// accepted failure mode rather than a case the wire budgets for.
///
/// A supervisor cuts its list in creation order, newest first. A host at the
/// cap is already outside the fleet this product is built for, and the
/// truncation notice is the whole of the answer.
///
/// The helm's own listing applies the same cap to its merged view, so the
/// cut-list notice (R-39S32) a client shows means that this cap was hit —
/// nothing else produces it.
pub const LIST_SESSIONS_CAP: usize = 500;

/// The least time between two [`ControlMsg::SessionsChanged`] hints, and
/// between two refreshes a helm runs because of them.
///
/// Both ends hold to it, for different reasons. Each hint costs the helm a
/// whole `ListSessions` round trip (an ssh round trip for a remote host, plus
/// the supervisor's reading of every session's terminals), and each refresh
/// that answers one raises a fleet-wide event on which the helm re-runs
/// every list it pushes to the window. An honest supervisor spaces its
/// hints this far apart to bound that during a burst. The helm enforces the
/// same gap on its side, because supervisor messages are untrusted
/// (R-BN9KY): without it, a host that hints after every reply would drive
/// back-to-back refreshes at round-trip rate, and with it a hostile host
/// costs the helm no more than a busy honest one.
///
/// Far under the helm's backstop poll, which since protocol 95 is thirty
/// seconds and covers only a change no hint reports: a supervisor of that
/// version keeps a hint it could not queue owed and retries it rather than
/// dropping it, so hints are the path every change normally takes. Lowering
/// this on one side only does nothing: the slower of the two ends sets the
/// pace.
pub const SESSIONS_CHANGED_MIN_GAP: std::time::Duration = std::time::Duration::from_millis(200);

/// The build version compiled into this binary, carried in the hello for
/// diagnostics.
pub const BUILD_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Frame kind tags on the wire. `Control` is JSON on channel 0; `Data` is
/// raw bytes on an attachment channel. An empty `Data` on channel zero is
/// the helm's lightweight heartbeat; it has no routing or reply semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameKind {
    Control,
    Data,
}

/// One decoded frame. `channel` is 0 for control frames; a data frame's
/// channel was established by whichever control request created it —
/// `Attach` for a terminal stream, `BeginUpload` for an attachment upload,
/// `BeginDownload` for a file read, or `BeginTcpRelay` for bidirectional TCP.
/// That request fixes the channel's permitted directions and meaning.
/// Empty data on channel zero is an exception: it is a heartbeat, ignored by
/// supervisors (including older peers, whose data router has no channel zero).
/// It introduces no control-message variant or protocol-version requirement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: FrameKind,
    pub channel: u32,
    pub body: Vec<u8>,
}

/// Coarse classification of `ControlMsg::Error`, deliberately minimal: the
/// original three kinds (M1) were exactly the statuses the HTTP surface
/// could honestly distinguish at the time (404 / 400 / 500); PLAN_M3.md
/// item 6 added the fourth, `Conflict` (409), for intent-key reuse with a
/// mismatched fingerprint — a genuinely different situation from all
/// three, not an HTTP-status-table nicety. Adding a variant here is
/// always a wire-format change — an older peer's decoder has no fallback
/// for a tag it does not recognize — so it takes the same
/// `PROTOCOL_VERSION` bump as any other incompatible change; there is
/// still no need to over-design this set beyond what a caller can
/// currently act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// The referenced resource (a session id, typically) does not exist.
    NotFound,
    /// The request itself is malformed or fails a precondition the caller
    /// could have avoided (bad cwd, empty invocation, oversized request).
    InvalidRequest,
    /// Anything else: a server-side fault the caller could not have
    /// prevented by sending a different request.
    Internal,
    /// The request conflicts with an outcome already recorded under the
    /// same identifier. As of `PROTOCOL_VERSION` 5 the one producer is
    /// `CreateSession`'s intent key (PLAN_M3.md item 6) reused with a
    /// different fingerprint: the caller has replayed a retry identifier
    /// for what is, per the fingerprint, a genuinely different request —
    /// a client bug (a stale or reused key), not something the server can
    /// honestly merge or route around. Neither `NotFound` (nothing to
    /// operate on) nor `InvalidRequest` (a self-contained flaw in this
    /// request alone) fits: only `Conflict` names "this identifier already
    /// has a meaning, and it is not the one you just sent."
    Conflict,
    /// The supervisor cannot verify what still runs. An unconditional
    /// Delete could end it. Only a user warned about that uncertainty
    /// can authorize the change of guard (R-BE18C).
    DeleteNeedsUnconditional,
    /// An unreadable launch record may hide a running host. Even an
    /// unconditional Delete needs separate consent to skip that record.
    /// Neither Delete kind applies if a known blocker would still refuse
    /// the override. Environment Deletes can report both but never force.
    DeleteNeedsForce,
    /// Restart would stop a working agent without the caller's consent.
    /// The helm can name the CLI option that gives that consent even
    /// when the supervisor uses different words to explain the refusal.
    RestartNeedsStopConsent,
    /// A fresh checkout's preview or exclusive mkdir conflicted before this
    /// intent allocated any directory. For keyed creates, the refusal is
    /// durably settled before this is returned and replays with the same kind.
    /// Failed settlement, retained allocations, and recovery attempts must
    /// never manufacture this proof from an ordinary Conflict.
    ///
    /// Maps to HTTP 409 with a definitely-unaccepted outcome. A caller may
    /// obtain a new preview and explicitly resubmit, but prior transport
    /// ambiguity still requires preserving that attempt's original key.
    CheckoutConflict,
    /// The peer failed connection admission or a restricted peer requested
    /// an operation outside its permitted slice (PLAN_M7.md item 2).
    Unauthorized,
    /// The request was well-formed and authorized, and the party that
    /// would have answered it is not currently reachable. Added with
    /// `PROTOCOL_VERSION` 13 for the agent relay's defining failure: no
    /// helm is connected to the asking session's host, so there is nobody
    /// to forward [`ControlMsg::AgentRequest`] to.
    ///
    /// Distinct from all four of the kinds above in what the caller should
    /// DO. `NotFound` says the thing named does not exist; here it does,
    /// and only the path to it is missing. `InvalidRequest` says resend a
    /// different request; here the same request will work once the helm is
    /// connected again. `Internal` says nothing the caller does can help,
    /// which is precisely wrong for a condition an operator fixes by
    /// opening Farhelm and getting the host connected.
    /// Retry-when-the-fleet-changes is the action, and no existing kind
    /// carries it.
    ///
    /// A supervisor also answers a management request (a stop, restart,
    /// rename, tab open or close, permission change, or directory browse)
    /// with this kind, and [`HOST_BUSY_REFUSAL`], when every one of its
    /// management slots is taken. That is the same promise: nothing
    /// happened, and the same request works once the host is less busy.
    /// So does a create, a Restart or a tab open on a Linux host whose
    /// systemd user manager is not usable: it is refused before anything is
    /// started or stopped, and works once the manager does.
    Unavailable,
    /// The request was queued for forwarding and no usable answer arrived
    /// inside the relay's budget (or the link died after queueing a mutation).
    /// Added with `PROTOCOL_VERSION` 13.
    ///
    /// Deliberately NOT folded into `Unavailable` (R-8K281, R-56C4C, R-JMKA8):
    /// `Unavailable` normally means nothing is holding the request and
    /// listings can repeat freely (links and notify still return `Unavailable`
    /// after queueing, though repeating them can open a second page or send a
    /// duplicate alert); `Timeout` means the request was queued and the
    /// outcome is unknown — it may or may not have reached the far side, which
    /// may still be working or have completed it. That distinction tells a
    /// caller whether to check before retrying without parsing prose.
    ///
    /// A supervisor also sends it for a permission change that its runtime
    /// took but whose save it could not confirm.
    Timeout,
    /// A non-displacing attach (`Attach::if_unowned`) was refused because
    /// another client holds the terminal. Added with `PROTOCOL_VERSION` 31,
    /// replacing a `Conflict` whose message text the helm had to compare
    /// against [`ATTACH_REFUSED_TAKEN_OVER`]; the message still reads that
    /// way for people. The helm relays it to the client as
    /// [`DetachCode::TakenOver`].
    TakenOver,
    /// The supervisor is sealed: a Delete found its environment's last
    /// session and closed the environment to new sessions for good
    /// ([`ControlMsg::DeleteSessionOrSeal`]). Added with `PROTOCOL_VERSION`
    /// 76 for every refusal a sealed supervisor gives (a create, a retry
    /// that would launch, a checkout recovery, a Restart, a tab open).
    ///
    /// Its own kind because the action differs from every other refusal's:
    /// the environment is about to be destroyed, so retrying, resuming or
    /// waiting cannot help, and Replace must tell the user that its
    /// environment is being deleted rather than report a failed create.
    /// A sealed supervisor records nothing for a create it refuses, so this
    /// kind on its own says that nothing was created; the reply's
    /// `create_unaccepted`, which needs a durable refusal record, stays false.
    Sealed,
}

/// Frames larger than this are rejected at decode time. Data frames have
/// their own, smaller bounds (a grid message at most
/// [`grid::GRID_MAX_MESSAGE`]); control frames, a session listing among
/// them, have only this one, which exists so a corrupted length prefix
/// cannot make the reader allocate gigabytes.
pub const MAX_FRAME_LEN: u32 = 8 * 1024 * 1024;

/// The `reason` string a `ControlMsg::Detached` carries when a stalled
/// viewer is given up on (PLAN_M2_5.md's stall-detach contract). Two
/// emitters send it: the supervisor, when a single pause lasts
/// longer than the stall timeout (a hard maximum pause duration — there
/// is deliberately no progress measurement while paused), and the helm,
/// when a terminal's bounded event channel fills because its consumer
/// stopped draining without ever pausing. Named here, in the proto
/// crate, so the emitters and the tests that match on it cannot drift
/// independently.
///
/// Keep this a bare, one-line cause for clients that add a banner prefix.
/// The desktop recognizes this exact reason and explains the stall in its own words.
pub const DETACH_REASON_STALLED: &str = "terminal stopped consuming output (stalled)";

/// Why a non-displacing attach ([`ControlMsg::Attach::if_unowned`]) was
/// refused: another client holds this session.
///
/// This is the text a person sees; nothing decides behavior from it. The
/// refusal itself is [`ErrorKind::TakenOver`]. Older helms made this attach
/// and relayed the refusal as [`DetachCode::TakenOver`], on which the old
/// browser client latched a takeover and showed its take-control surface.
/// The current helm never makes it (see `Attach::if_unowned`).
///
/// The wording is deliberately IDENTICAL to what a displaced client is
/// told when it is taken over while attached, because the fact is
/// identical — another client attached — and only the timing differs
/// (this one had no socket to be told on at the time). Keeping the two
/// strings the same is what lets a client render one state for one
/// situation instead of inventing a second vocabulary for the half of it
/// that happens to be observed late.
pub const ATTACH_REFUSED_TAKEN_OVER: &str = "another client attached";

/// Why an attachment ended, for code to act on; `reason` beside it is for
/// people to read.
///
/// See R-NVPBC and R-48MNQ for how viewers use this distinction.
/// The helm and browser once recognized detaches by
/// comparing the English `reason` with their own copies of the messages.
/// Rewording a message silently broke them. The code is the contract
/// now, and the text is free to change.
///
/// Closed on purpose: a new code is a new decision for clients, which is a
/// protocol bump, not an optional field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DetachCode {
    /// Another client attached to this terminal (a takeover), or a
    /// non-displacing attach was refused because another client holds it.
    /// Reason text: [`ATTACH_REFUSED_TAKEN_OVER`].
    TakenOver,
    /// This viewer stopped consuming output and was given up on, by the
    /// supervisor's stall timer or the helm's full event channel. Reason
    /// text: [`DETACH_REASON_STALLED`].
    Stalled,
    /// The terminal tab itself was closed or reaped.
    TabClosed,
    /// The same client's newer attachment (equal lease) replaced this one:
    /// an ordinary reconnect, not a takeover.
    Replaced,
    /// Grid input was refused or its delivery could not be confirmed.
    /// Reconnecting restores the stream but cannot say which input arrived.
    InputFailed,
    /// Anything else (the session was stopped, restarted, or deleted, the
    /// connection was lost): show the reason, decide nothing from it.
    Other,
}

/// Errors surfaced by frame encoding/decoding.
#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("frame length {0} exceeds maximum {MAX_FRAME_LEN}")]
    TooLarge(usize),
    #[error("frame truncated: need {need} bytes, have {have}")]
    Truncated { need: usize, have: usize },
    #[error("unknown frame kind tag {0}")]
    UnknownKind(u8),
}

impl Frame {
    /// Wrap a control message as a channel-0 frame. Infallible: the
    /// serialization cannot fail, so callers get a `Frame` rather than a
    /// `Result` they would only ever unwrap.
    pub fn control(msg: &ControlMsg) -> Frame {
        Frame {
            kind: FrameKind::Control,
            channel: 0,
            // ControlMsg contains no map types or non-string keys, so
            // serialization cannot fail.
            body: serde_json::to_vec(msg).expect("ControlMsg is always serializable"),
        }
    }

    /// Wrap opaque bytes for a data channel — terminal output on an
    /// `Attach`-established channel, or an upload chunk on a
    /// `BeginUpload`-established one; the channel's controlling request
    /// is what gives the bytes their meaning and direction. `bytes` is
    /// opaque either way — never inspected, never re-encoded — which is
    /// what keeps arbitrary PTY output (binary, invalid UTF-8) and raw
    /// file contents crossing the wire intact. Encoding rejects a body
    /// that would exceed [`MAX_FRAME_LEN`], before writing any partial
    /// frame.
    pub fn data(channel: u32, bytes: Vec<u8>) -> Frame {
        Frame {
            kind: FrameKind::Data,
            channel,
            body: bytes,
        }
    }

    /// Bytes this frame would occupy on the wire *after* the 4-byte length
    /// prefix — i.e. the value that prefix itself carries, and the same
    /// quantity [`Frame::exceeds_max_len`] and `encode` compare against
    /// [`MAX_FRAME_LEN`].
    pub fn encoded_len(&self) -> usize {
        5 + self.body.len()
    }

    /// Whether `encode` would refuse this frame for exceeding
    /// [`MAX_FRAME_LEN`].
    ///
    /// This exists so a sender can check *before* handing a frame to the
    /// writer task: senders enqueue frames onto that task's channel
    /// without observing whether the eventual encode succeeds, and the
    /// writer only discovers an oversized frame later as a write error it
    /// cannot attribute — indistinguishable, at that point, from the
    /// transport genuinely breaking. Checking here lets the sender
    /// substitute something small (a per-request error reply, say)
    /// instead of losing the whole connection over one oversized message.
    /// Deliberately shares `encoded_len`'s arithmetic with `encode` rather
    /// than recomputing the header size independently: the two must never
    /// drift, because a false "fits" here still turns into that same
    /// fatal write error downstream.
    pub fn exceeds_max_len(&self) -> bool {
        self.encoded_len() > MAX_FRAME_LEN as usize
    }

    /// Encode to the wire format, appending to `out`.
    ///
    /// The size check mirrors [`Frame::decode`]: anything written here
    /// must be acceptable to the peer. The output is untouched on error,
    /// so a caller may reuse its scratch buffer after rejecting a frame.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), FrameError> {
        let len = self.encoded_len();
        if len > MAX_FRAME_LEN as usize {
            return Err(FrameError::TooLarge(len));
        }
        let len = len as u32;
        out.extend_from_slice(&len.to_be_bytes());
        out.push(match self.kind {
            FrameKind::Control => 0,
            FrameKind::Data => 1,
        });
        out.extend_from_slice(&self.channel.to_be_bytes());
        out.extend_from_slice(&self.body);
        Ok(())
    }

    /// Decode one frame from the front of `buf`. Returns the frame and the
    /// number of bytes consumed, or `None` when `buf` does not yet hold a
    /// complete frame (the caller reads more and retries). Errors are
    /// unrecoverable protocol violations; the connection should be closed.
    pub fn decode(buf: &[u8]) -> Result<Option<(Frame, usize)>, FrameError> {
        if buf.len() < 4 {
            return Ok(None);
        }
        let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
        if len > MAX_FRAME_LEN {
            return Err(FrameError::TooLarge(len as usize));
        }
        if len < 5 {
            // A frame body is at least kind + channel.
            return Err(FrameError::Truncated {
                need: 5,
                have: len as usize,
            });
        }
        let total = 4 + len as usize;
        if buf.len() < total {
            return Ok(None);
        }
        let kind = match buf[4] {
            0 => FrameKind::Control,
            1 => FrameKind::Data,
            other => return Err(FrameError::UnknownKind(other)),
        };
        let channel = u32::from_be_bytes([buf[5], buf[6], buf[7], buf[8]]);
        let body = buf[9..total].to_vec();
        Ok(Some((
            Frame {
                kind,
                channel,
                body,
            },
            total,
        )))
    }
}

/// What a session's agent is doing, and — once it is doing nothing ever
/// again — how it ended.
///
/// Additive within `PROTOCOL_VERSION` 3 (PLAN_M2.md's "Proto growth"):
/// this enum, `SessionInfo::status`, and `SessionList::total`/`truncated`
/// are the one wire change M2's list step gets, and it must stay
/// tolerant on decode both ways — see `SessionInfo::status`'s docs.
///
/// `Error` and `Interrupted` are NOT additive the same way — they are new
/// tagged-enum variants, exactly the case `PROTOCOL_VERSION`'s own docs
/// say cannot be additive, which is why they ride the bump to 5 rather
/// than landing as a same-version addition the way `total`/`truncated`
/// did.
///
/// ## The live split (`PROTOCOL_VERSION` 10)
///
/// Version 10 REPLACES the single live status `Alive` with three:
/// [`Running`](SessionStatus::Running), [`Waiting`](SessionStatus::Waiting)
/// and [`Idle`](SessionStatus::Idle) (PLAN_M6_75.md item 3). All three mean
/// the agent's process is up; they differ only in what it appears to be
/// doing, which is R-NDD3T's whole promise for this milestone — a fleet
/// list where a user can see which agent needs them.
///
/// Two consequences a reader must hold onto:
///
/// - **Screen readings are heuristic.** Use the liveness predicate unless
///   the decision needs an activity reading under R-4MQ7F.
/// - **Replacement, not addition.** `Alive` is gone from the wire, so this
///   is a removal alongside three new tagged variants — the two cases
///   `PROTOCOL_VERSION`'s own docs say can never be additive, in one
///   change. A v9 decoder cannot represent `running`; a v10 decoder cannot
///   represent `alive`. The hello refusal is the machinery that makes
///   neither reachable.
///
/// ## Where the three come from, and why no consumer may model it
///
/// A supervisor classifies a live session by SAMPLING its terminal
/// periodically (PLAN_M6_75.md item 2): recent output means `Running`,
/// quiet means `Idle`, and a captured screen matching a known per-agent
/// prompt shape means `Waiting`. That is the mechanism today, and naming it
/// here is documentation, not a promise: the heuristic is expected to be
/// re-tuned as real agents change, and a peer that inferred timing or
/// transition ORDER from it — "idle is always preceded by running", "a
/// waiting session must have been running within N seconds" — would be
/// building on something no version of this protocol guarantees. The
/// guarantees are the ones above: all three mean alive, and their distinction
/// controls only the decisions in R-4MQ7F and presentation.
///
/// No longer `Copy` as of `Error { detail: String }`: an owned `String`
/// cannot be duplicated bit-for-bit, so `Copy` and `String` are mutually
/// exclusive on any type containing one, forcing every prior call site
/// that copied a `SessionStatus` implicitly to `clone()` it instead
/// (`cargo check --all-targets` finds every such site).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SessionStatus {
    /// The default exists for wire tolerance first: a peer built before this
    /// field existed sends `SessionInfo` JSON with no `state` at all, and
    /// `#[serde(default)]` on the field decodes that as `Unknown` — never as
    /// a fabricated liveness claim one way or the other. This build's own
    /// supervisor ALSO produces `Unknown` deliberately, for the exact same
    /// reason: `SessionCreated`'s reply carries it as a create-time
    /// placeholder, because creation establishes only that the session and
    /// terminal exist, not that the agent's later `exec` inside it succeeded
    /// (see `ControlMsg::SessionCreated`'s own docs) — a fast-exiting command
    /// can already be dead by the time that reply reaches the caller, so
    /// claiming a live status there would itself be a fabricated liveness
    /// claim. List and rename replies ask the agent's terminal afresh whether
    /// its program still runs (its terminal host) and read the supervisor's
    /// cached classification. A directly integrated agent's restart reply
    /// computes its status the same way. Create replies and a terminal
    /// agent's restart reply instead use this placeholder: "not yet known",
    /// not "known to be running".
    ///
    /// ## Internal/compat vocabulary: this variant MUST NEVER RENDER
    ///
    /// As of `PROTOCOL_VERSION` 10 (PLAN_M6_75.md item 3) `Unknown` is
    /// plumbing, not a status a user is ever shown. It stays on the wire
    /// because it has two jobs nothing else can do — decoding a sender that
    /// predates the field, and letting a create-time reply refuse to
    /// fabricate liveness — but "the system has not classified this yet" is
    /// not information a badge can honestly carry, and a badge reading
    /// `unknown` is worse than no badge: it looks like a verdict.
    ///
    /// So the rule is stated here, at the vocabulary, because two different
    /// mechanisms enforce it in two different places and neither can see the
    /// other:
    ///
    /// - On **Restart**, the helm keeps the prior classification across
    ///   a provisional `Unknown` (R-PR742). An authoritative `Unknown`
    ///   replaces it ([`SessionInfo::unknown_authoritative`]).
    /// - **Create** has no prior definite status to hold, so the client
    ///   shows NO STATUS BADGE until the first classified status arrives
    ///   (the old Dioxus GUI rendered no badge element at all for this
    ///   variant).
    ///
    /// No latency is promised for that gap, and none can be: nothing in
    /// this protocol orders a classification against the write that created
    /// the session, so "until the first classified status arrives" is the
    /// whole of what can honestly be said. The badge's ABSENCE is what
    /// makes the gap harmless at any length — which is precisely why the
    /// never-render rule, not a latency bound, is the contract.
    ///
    /// The authoritative `Unknown` gets no badge of its own either, for as
    /// long as the supervisor cannot use the host. Only a question that depends
    /// on it, such as Delete's, says that the status is unknown.
    #[default]
    Unknown,
    /// The agent is alive and appears to be working — the baseline live
    /// status, and the one a session gets whenever nothing more specific
    /// has been established, including before it has ever been sampled.
    ///
    /// Alive-ness is the agent's terminal reporting its program not ended (a
    /// terminal host's child not exited), exactly as `Alive` was before
    /// version 10; what is NEW is the
    /// claim about activity, which is sampled rather than observed and
    /// therefore heuristic. A consumer that needs "is this session live" must
    /// ask that question directly (its own liveness predicate over all three
    /// live variants), never by comparing against this one variant — that
    /// comparison is exactly what the version-10 split turned into a silent
    /// wrong answer.
    Running,
    /// The agent is alive and appears to be blocked on the user — a detected
    /// question or an approval prompt sitting unanswered.
    ///
    /// This is the status the whole milestone exists for: R-NDD3T's promise
    /// is a fleet list where the sessions that need a human stand out.
    /// Detection is per-agent-kind and best-effort by contract (the captured
    /// tail matching a known prompt shape), so a `Waiting` that is really
    /// idle, or an idle that is really waiting, is a cosmetic wrong answer
    /// and never a functional one.
    Waiting,
    /// The agent is alive and at rest — no recent output, and nothing that
    /// looks like a pending question.
    ///
    /// Deliberately distinct from `Waiting` rather than merged into one
    /// not-running status: "finished, awaiting nothing" and "stuck on a
    /// question nobody answered" call for opposite user actions, and
    /// collapsing them would hide exactly the sessions the list is supposed
    /// to surface. Distinct from `Exited` in the other direction: the agent
    /// is still there, and typing into it still works.
    Idle,
    /// The agent's process has ended. `exit_code` is the status it exited
    /// with, as its terminal host records the child's exit. `None` covers a
    /// death by signal, which does not reduce to a plain code, and the restart-gap
    /// and stale-lookup cases where there is no terminal to ask at all
    /// (see the supervisor's `ListSessions` handler). As of PLAN_M3.md
    /// item 2 a code the supervisor witnessed EARLIER is retained once the
    /// terminal that held it is gone, so `None` now means nothing ever
    /// observed one — not merely that nothing can observe one right now.
    Exited { exit_code: Option<i32> },
    /// The agent's process could not be started at all — the launch
    /// shim's exec-failure sentinel (PLAN_M3.md item 3), never inferred
    /// from an exit code: an invocation that execs successfully and then
    /// exits 126 or 127 is `Exited`, not `Error`, because it DID run.
    /// Or the session's create failed, the supervisor confirmed that no
    /// terminal or agent host of it is left, and the session was kept, for
    /// its checkout or so that a Delete can retry a cleanup that could not
    /// be confirmed: its program may have run (R-NDD3T, R-158VX).
    /// Or, for a directly integrated agent, its program started but its
    /// protocol session could not be opened or kept (the supervisor's
    /// R-N0Z5E): its process may still be running, idle, and the status
    /// stays `Error` after it ends. `agent_ended` says when the supervisor
    /// knows it has ended.
    /// `detail` is the sentinel's own errno-derived explanation, the failed
    /// create's own error, or the directly integrated agent's failure
    /// report, carried as a plain required `String` rather than `Option`
    /// (unlike `Exited::exit_code`) because each source is only ever read
    /// when it exists — there is no "error, but no detail" case the way there is
    /// an "exited, but its terminal could not reduce it to a code" case.
    Error {
        detail: String,
        /// Keep the launch identity with the failure. A Restart reply can
        /// say Unknown while the helm still shows this cached Error. Taking
        /// an identity from the new reply would then authorize the new run.
        /// Terminal errors and older cached rows carry no identity.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        failed_run: Option<FailedRun>,
        /// Whether the supervisor has seen a directly integrated agent's
        /// process end for good (when it sets this: R-CF6Z6). `false` means
        /// "may still be running", never "running", and every older cached row
        /// or peer reads as `false`, so a reader that promises nothing runs
        /// never rests on a guess (R-399SH).
        ///
        /// Always `false` for a terminal agent's `Error`, which counts as
        /// ended without it: [`SessionStatus::has_ended`] answers for those
        /// (R-CF6Z6). Omitted from the wire when `false`, so such an `Error` encodes
        /// exactly as it did before the field existed. `failed_run` stays
        /// populated when this is `true`, so a Stop, Delete or Replace sent for
        /// the run while it may still have been running still matches it after
        /// it ends ([`SessionInfo::failed_run`]).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        agent_ended: bool,
    },
    /// A host reboot interrupted a session recorded as launching, running
    /// or stopping. A row can also carry it for a legacy tmux terminal: one
    /// an earlier release ended at startup, or one the supervisor's schema
    /// 42 upgrade still found live. The terminal can no longer
    /// report how the program ended. This outcome persists
    /// until the user acts or the supervisor replaces it with a launch error.
    /// The error can come from a confirmed shim failure or from missing,
    /// unreadable or incomplete managed-checkout preparation evidence.
    Interrupted,
}

impl SessionStatus {
    /// Restart asks before interrupting known work. A question takes
    /// priority in the list even when a child is still running. A gap in
    /// child status alone is insufficient evidence to ask.
    pub fn reports_work(&self, has_background_work: bool) -> bool {
        match self {
            Self::Running => true,
            Self::Waiting => has_background_work,
            Self::Idle
            | Self::Unknown
            | Self::Exited { .. }
            | Self::Interrupted
            | Self::Error { .. } => false,
        }
    }

    /// Whether the agent behind this session is still there — the question
    /// a consumer of this enum branches behavior on (see the type's own
    /// docs for where a consumer needs the activity distinction too).
    ///
    /// Exists because `PROTOCOL_VERSION` 10 turned "is this session live"
    /// from an equality against a single variant into a three-way question,
    /// and every `== Alive` in the tree would otherwise have become a silent
    /// `false` for a session that is very much alive — a wrong answer with
    /// no compile error to announce it. Routing the question through one
    /// predicate is what makes the NEXT such split a single edit.
    ///
    /// Written as an exhaustive `match` rather than a `matches!`: `matches!`
    /// would send every future variant to `false` by default, moving the
    /// trap rather than removing it. Spelling out every arm makes a new
    /// status a compile error here, which is where the decision belongs.
    ///
    /// `Unknown` is deliberately NOT live: an unclassified status is
    /// uncertainty, and a session nothing has classified yet shows no status
    /// at all (R-NDD3T, R-A2A3P). Rounding it up to a liveness claim would
    /// invent a classification no evidence supports.
    pub fn is_live(&self) -> bool {
        match self {
            SessionStatus::Running | SessionStatus::Waiting | SessionStatus::Idle => true,
            SessionStatus::Unknown
            | SessionStatus::Exited { .. }
            | SessionStatus::Error { .. }
            | SessionStatus::Interrupted => false,
        }
    }

    /// Whether this status is one of the ended ones: exited, lost to a
    /// reboot, or failed (`Error`). For every agent but a directly
    /// integrated one that also means it no longer runs in a terminal. It can
    /// still have survived the end of its terminal host, or a process it
    /// started can have survived it, which Stop, Restart and Delete sweep for
    /// under the same ended-agent consent (R-M5PQW). A directly integrated
    /// agent's `Error` can leave the agent running in its host (see the
    /// variant), so consent that promises nothing runs asks
    /// [`SessionInfo::agent_known_ended`] instead.
    ///
    /// The complement of [`SessionStatus::is_live`] over the KNOWN states,
    /// not its logical negation: `Unknown` is neither, for the same
    /// no-guessing reason. Callers that must act on every status therefore
    /// still need a third branch, which is the point: a status nobody has
    /// resolved yet is a real case, and a two-way split would quietly file
    /// it under one of the answers.
    ///
    /// Exhaustive for the same reason `is_live` is, with one extra edge: a
    /// default-`false` here reads as "not finished", which for the desktop
    /// app's delete confirmation means a new status would start prompting rather
    /// than silently skipping the prompt. That is the safe direction, which is
    /// exactly why it would go unnoticed, so this side gets the compile error
    /// too.
    pub fn has_ended(&self) -> bool {
        match self {
            SessionStatus::Exited { .. }
            | SessionStatus::Interrupted
            | SessionStatus::Error { .. } => true,
            SessionStatus::Running
            | SessionStatus::Waiting
            | SessionStatus::Idle
            | SessionStatus::Unknown => false,
        }
    }

    /// Whether a session with this status reads as waiting on the user once the helm's blocked mark is counted:
    /// `blocked` is whether its agent said it is blocked (`farhelm agent notify`) and nothing has cleared that since.
    ///
    /// The one definition of "effective Waiting" that the helm's Activity order, its `?status=` filter and the
    /// desktop app's waiting presentation share, so a blocked session is waiting everywhere or nowhere. A blocked
    /// session reads as waiting whatever live or unclassified status the supervisor reports, and so never as Running
    /// or Idle; an ended session never does, blocked or not, because an agent that has exited is no longer asking
    /// anything (the helm clears the mark when it sees the end, and this keeps the moment before that from showing an
    /// exited session as waiting). The raw status itself is left alone: lifecycle guards (Restart's confirmation,
    /// prompt delivery and the like) keep reading what the supervisor reported.
    ///
    /// Exhaustive for the same reason as [`Self::is_live`]: a new status must decide here whether a blocked mark
    /// makes it waiting.
    pub fn effectively_waiting(&self, blocked: bool) -> bool {
        match self {
            SessionStatus::Waiting => true,
            SessionStatus::Running | SessionStatus::Idle | SessionStatus::Unknown => blocked,
            SessionStatus::Exited { .. }
            | SessionStatus::Error { .. }
            | SessionStatus::Interrupted => false,
        }
    }
}

/// Why the supervisor skipped conversation tracking for one launch. A missing report alone
/// establishes none of these. Persistent hooks have a separate setup result because a
/// previously installed hook can still report even when this launch didn't install one.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrackingSkip {
    /// Host policy silenced this agent, regardless of any conflicting command flags.
    HostPolicy,
    /// The command actually expanded for this start or resume supplied its own settings.
    UserSettingsFlag,
    /// The reporter extension needed for this launch was unavailable.
    ReporterUnavailable,
}

impl TrackingSkip {
    /// Explain a missing capture to the app or an agent, leaving final punctuation to the caller.
    /// Call this only for a skip the supervisor would publish in [`SessionInfo::tracking_skip`].
    /// A launch that skipped tracking can still resume a conversation captured earlier.
    pub fn restart_blocker(self, kind: AgentKind, wording: ReadinessWording) -> Option<String> {
        let name = kind.display_name()?;
        Some(match self {
            Self::HostPolicy => format!(
                "FARHELM_AGENT_HOOKS on this host disabled conversation tracking for {name} at launch"
            ),
            Self::UserSettingsFlag => {
                let command = match wording {
                    ReadinessWording::ToTheUser => "your command",
                    ReadinessWording::Neutral => "the launch command",
                };
                format!(
                    "Farhelm skipped {name} conversation tracking because {command} already used --settings"
                )
            }
            Self::ReporterUnavailable => format!(
                "Farhelm couldn't track the conversation because its {name} extension was unavailable at launch"
            ),
        })
    }
}

/// What the supervisor did with the opt-in to install persistent conversation hooks for this run.
/// Older session snapshots and launches without the opt-in default to `NotRequested`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PersistentHookSetup {
    #[default]
    NotRequested,
    Installed,
    Failed {
        reason: String,
    },
}

/// The explanation of a missing hook setup, still split at the boundary between app and host text.
pub struct RestartHookBlocker<'a> {
    /// Authored explanation, ending with the opening parenthesis when there is a host error.
    pub message: String,
    /// Unescaped host error. The caller supplies its own display escaping and direction isolation.
    pub host_error: Option<&'a str>,
}

impl PersistentHookSetup {
    /// Session snapshots omit the default so older stored rows and launches without setup use the same shape.
    pub fn is_not_requested(&self) -> bool {
        matches!(self, Self::NotRequested)
    }

    /// Format a missing or failed hook setup for a terminal, escaping any host-supplied error.
    pub fn restart_blocker(&self, kind: AgentKind, wording: ReadinessWording) -> Option<String> {
        self.restart_blocker_parts(kind, wording).map(|parts| {
            if let Some(reason) = parts.host_error {
                format!("{}{})", parts.message, crate::text::escaped(reason))
            } else {
                parts.message
            }
        })
    }

    /// Explain a missing or failed setup for an uncaptured session. Installed hooks use ordinary report timing.
    /// Keep the raw error apart so the desktop can isolate it without treating it as part of the app's prose.
    pub fn restart_blocker_parts(
        &self,
        kind: AgentKind,
        wording: ReadinessWording,
    ) -> Option<RestartHookBlocker<'_>> {
        if !kind.offers_persistent_hooks() {
            return None;
        }
        let name = kind.display_name()?;
        match self {
            Self::Installed => None,
            Self::NotRequested => {
                let instruction = match wording {
                    ReadinessWording::ToTheUser => "Turn on hook setup",
                    ReadinessWording::Neutral => "The user can turn on hook setup",
                };
                Some(RestartHookBlocker {
                    message: format!(
                        "Farhelm did not set up its {name} conversation hooks for this session. {instruction} in Settings → Agents → {name} and start a new session"
                    ),
                    host_error: None,
                })
            }
            Self::Failed { reason } => Some(RestartHookBlocker {
                message: format!("Farhelm could not set up its {name} conversation hooks ("),
                host_error: Some(reason),
            }),
        }
    }
}

/// The helm's current hook setup consent for Restart. The supervisor knows the session's actual kind under its
/// lifecycle claim, even when the helm cannot read its cached launch or the target is outside the session list.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PersistentHookOptIns {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub grok: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub antigravity: bool,
}

impl PersistentHookOptIns {
    /// The empty policy grants no setup consent and can be omitted from a restart request.
    pub const fn is_empty(&self) -> bool {
        !self.grok && !self.antigravity
    }

    /// Whether this operation authorizes writing the resolved kind's hook files before starting it again.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn allows(self, kind: AgentKind) -> bool {
        match kind {
            AgentKind::Grok => self.grok,
            AgentKind::Antigravity => self.antigravity,
            AgentKind::AntigravityAcp
            | AgentKind::ClaudeDirect
            | AgentKind::CodexDirect
            | AgentKind::Claude
            | AgentKind::Codex
            | AgentKind::Goose
            | AgentKind::Pi
            | AgentKind::Omp
            | AgentKind::Muse
            | AgentKind::Custom
            | AgentKind::Generic => false,
        }
    }
}

/// Which launch supplied a session's command and settings. A permission
/// reply can update the warning before the new launch itself reaches the
/// helm, so the generation in a direct permission summary is independent.
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LaunchOrder {
    /// Older cached rows cannot establish the order of two launches.
    #[default]
    Unknown,
    /// Supervisor generation within this session, including terminal runs.
    Known(i64),
    /// The helm's unresolved launch conflict (R-86HKJ). The optional
    /// number gives the highest generation seen in the conflicting rows.
    Disputed(Option<i64>),
}

impl LaunchOrder {
    /// A disputed command still has a lower bound on its generation.
    /// An older reply cannot resolve the tie, but a later launch can.
    pub fn generation(self) -> Option<i64> {
        match self {
            Self::Unknown => None,
            Self::Known(number) => Some(number),
            Self::Disputed(number) => number,
        }
    }

    /// Keep the old wire shape when re-encoding a row with no launch number.
    fn is_unknown(&self) -> bool {
        *self == Self::Unknown
    }
}

/// A session as the supervisor reports it. The supervisor is authoritative over these facts (R-D81RN).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionInfo {
    /// A Restart keeps this ID. A Replace changes it even when the
    /// settings are identical. Older cached rows describe first agents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_instance: Option<String>,
    /// Orders mutation replies against the cache even before the first
    /// permission reading, and independently of the session's creation time.
    #[serde(default, skip_serializing_if = "LaunchOrder::is_unknown")]
    pub launch_order: LaunchOrder,
    /// The current generation's result, so advice about Restart reflects what this launch attempted.
    #[serde(default, skip_serializing_if = "PersistentHookSetup::is_not_requested")]
    pub persistent_hook_setup: PersistentHookSetup,
    /// Optional Restart explanation (R-F9K19). Older listings and cached rows decode without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_skip: Option<TrackingSkip>,
    /// The session has no agent terminal or its terminal host is known gone.
    /// An unreadable host may recover, and an exited agent's host may retain
    /// output. Older cached rows omit this field and keep the ordinary
    /// attach behavior until a fresh report says otherwise.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub terminal_missing: bool,
    /// Running during a Restart's startup (R-54KKX). Use this only to
    /// suppress the turn-finished sound when startup goes idle (R-5SAXR).
    /// Older peers and cached rows omit it, so a restart can still ring.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restart_settling: bool,
    /// A direct agent has work continuing in the background. A blocking
    /// question still reads Waiting, so the status alone cannot tell
    /// Restart or Suspend whether it would interrupt work.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_background_work: bool,
    /// Some child activity is unaccounted for after a gap. This can
    /// coexist with known work. Suspend needs to know even if the last
    /// child we can still see has finished.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub background_work_unknown: bool,
    /// Current workspace-trust question for the session's harness. This is an
    /// informational managed-checkout hint, never permission authority. Missing
    /// screen evidence and older stored rows mean false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub workspace_trust_prompt: bool,
    /// Current sampled Claude trust dialog, used only for an informational
    /// hint on eligible launches. This stays Claude-only for older UIs that do not
    /// check the harness. Missing evidence and older stored rows mean false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub claude_trust_prompt: bool,
    /// Advisory permission-footer evidence from the current agent run. False
    /// means no observed bypass, not proof of guardrails. Never use this to admit
    /// launches or inherit permissions; only the stored launch has that authority.
    /// Older peers omit it and older decoders ignore it, so no protocol bump is needed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub screen_yolo: bool,
    /// Direct agent evidence for this listing only. A cached reading
    /// cannot establish current restrictions or authorize a command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_summary: Option<direct_agent::permissions::PermissionSummary>,
    pub id: String,
    pub title: String,
    /// Seconds since the Unix epoch when this session was created —
    /// `StoredSession::created_at`'s own value, carried onto the wire
    /// unchanged (see that field's docs for where it comes from: the
    /// supervisor mints it once at insert time and every later reply
    /// re-reads the stored row, so SQLite is the durable record, not a
    /// second independently-timed source). The helm's creation-time
    /// order sorts by it, and every other order falls through to it as
    /// the tiebreak, so it is the one stamp the whole listing depends on.
    /// `#[serde(default)]` is what makes this additive within
    /// `PROTOCOL_VERSION` 8, the same tolerance argument `status` and
    /// `tabs` make above: an old sender's JSON has no `created_at` at all
    /// and decodes to `0`, which readers must document as "sender predates
    /// the field", not "created at the epoch". In the descending order
    /// the helm lists by, a 0 simply sorts last; no consumer may assign it
    /// more meaning than that.
    ///
    /// DECISION (accepted collision, not guarded against): a genuine
    /// pre-epoch host clock also mints `0` (`store::now_unix`'s own docs
    /// carry the mirrored argument), which is indistinguishable on this
    /// side of the wire from "sender predates the field" — both read the
    /// same way and sort the same way. Accepted rather than special-cased,
    /// because a pre-epoch system clock is not a supported configuration
    /// and the worst case is exactly the sort-last treatment a legacy
    /// sender already gets; the listing's order stays total either way
    /// through the `id` tiebreak.
    #[serde(default)]
    pub created_at: i64,
    /// Seconds since the Unix epoch when the supervisor last saw this
    /// session's agent working or starting to wait for the user (R-5T2HF):
    /// the stamp behind the displayed age and the seen/unseen comparison, and
    /// nothing more. It is deliberately not
    /// the activity sort's key: that order groups by reported status first
    /// and compares work-start keys inside each group.
    ///
    /// R-R1Z4Y in the supervisor's `service/status` says which observations
    /// count. For an agent in a terminal those are the
    /// screen samples that also drive `status`, so it inherits their
    /// coarseness: output that lands and is overwritten between two samples
    /// was never seen, and a session sampled rarely because its host is busy
    /// advances this rarely. For a directly integrated agent they are turn
    /// starts and lines of its protocol, whose time is not known exactly when
    /// the supervisor was away while the agent wrote them (the accepted gaps
    /// there). While a session keeps working, newer values are also published
    /// only about once a minute (R-RRR6Z), so consumers must read it as
    /// "activity around this time", never as a precise instant.
    /// Nothing about liveness may be inferred
    /// from it: `status` is the only field that answers "is this session
    /// doing something right now", and this one keeps its last value for
    /// a session that has exited.
    ///
    /// A session that has never produced observed output carries its own
    /// `created_at`, so its displayed age reads as the session's age rather
    /// than as a count from the epoch. That is what a
    /// CURRENT sender always sends — including for rows that predate the
    /// field, which the supervisor's schema-13 migration normalized at
    /// upgrade time — so 0 on the wire says one thing only: the sender is
    /// older than the field, and `#[serde(default)]` filled the missing
    /// key in. Receivers must read that 0 as "unknown, fall back to
    /// `created_at`" rather than as 1970, and the fallback is exactly that
    /// compatibility rule rather than a general one — nothing local
    /// should be storing a synthesized value back. It carries the same
    /// pre-epoch-clock collision `created_at`'s own docs accept —
    /// indistinguishable, and harmless for the same reason.
    ///
    /// [`SessionInfo::effective_activity`] is that fallback, written once so
    /// that every reader rendering an age or deciding seen/unseen applies
    /// the same rule; read this field raw only when the distinction between
    /// "unknown" and a real stamp is the point.
    #[serde(default)]
    pub last_activity_at: i64,
    /// Milliseconds when this supervisor last observed a new burst of work.
    ///
    /// This intentionally differs from activity: continued output advances
    /// the latter but must not reorder a recent-work list. A zero from an
    /// older sender falls back to creation time through
    /// [`Self::effective_work_started_at`].
    #[serde(default)]
    pub last_work_started_at: i64,
    /// Monotonic creation order assigned by this session's supervisor.
    ///
    /// `None` means the sender predates the field. Consumers comparing
    /// provenance must then fall back to the older `(created_at, id)`
    /// ordering; they must not compare a present sequence with an absent
    /// one as though absence meant zero.
    #[serde(default)]
    pub creation_seq: Option<u64>,
    /// Working directory the session was created in. UTF-8-only by
    /// construction (see the module-level "Paths are UTF-8-only" note) —
    /// a non-UTF-8 host path cannot reach this field; it must have been
    /// rejected at the boundary before a `SessionInfo` could exist.
    pub cwd: String,
    /// The canonical directory the supervisor accepted when creating this
    /// session, retained separately from [`Self::cwd`].
    ///
    /// This is an identity fact, not a display replacement: `cwd` remains
    /// the supervisor's accepted session directory (including its `~`
    /// expansion), while this path is what the supervisor resolved at the
    /// one accepted-create boundary. Consumers retaining a submitted spelling
    /// must carry that request fact separately.
    /// Recomputing it later could follow a repointed symlink and identify a
    /// different directory. `None` means this sender or durable row has no
    /// such accepted fact; consumers must keep the display spelling distinct
    /// rather than canonically resolving it on another machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_cwd: Option<String>,
    /// The start command as text, for display only ([`SessionLaunch::
    /// display_command`]). Every decision reads [`SessionInfo::launch`]
    /// instead; this exists so a reader that only shows the command does not
    /// have to know the launch kinds.
    pub invocation: String,
    /// What this session runs, resolved (R-DTKM4's launch kinds): the value
    /// restart, clone, replace, inherit and the YOLO mark all read.
    pub launch: SessionLaunch,
    /// The integrated agent kind the supervisor recorded for this session,
    /// or [`AgentKind::Generic`] when it has none.
    ///
    /// This is the supervisor's own classification, fixed at creation from
    /// the launch ([`SessionLaunch::agent_kind`]) and the same value that
    /// drives hook injection and resume. Several launch types share a kind,
    /// so this field alone can't distinguish their labels (R-Y95TV).
    /// A reader never needs to inspect `invocation`, which can carry a credential.
    ///
    /// A sender that predates the field leaves it absent, which reads as
    /// `Generic`; a reader cannot tell that apart from a genuinely generic
    /// session, and no current reader needs to.
    #[serde(default = "AgentKind::generic")]
    pub agent_kind: AgentKind,
    /// `Unknown`, the live statuses (`Running`/`Waiting`/`Idle`), and
    /// `Exited` are computed fresh by the supervisor on
    /// every `ListSessions` reply from the LIVE state of the agent's
    /// terminal (its terminal host's report of its child) — that half of
    /// this field is never persisted, because
    /// the terminal's own state is the only truth for a currently-reachable
    /// session, and it does not survive a supervisor restart on its own
    /// terms either. `Interrupted` and `Error` (PLAN_M3.md items 2 and 3)
    /// are the opposite case: they exist BECAUSE the live terminal has
    /// nothing to say (it did not survive the reboot, or the agent never
    /// started in it at all) and are instead read back from the
    /// supervisor's own durable last-known-outcome record — so "never
    /// persisted" describes the live-probed variants only, not this field
    /// as a whole. `Exited` is now BOTH: computed from the terminal while
    /// it still holds the ended program, and otherwise retained from that
    /// same record — which is what lets an exit code and a stop annotation
    /// outlive the terminal that held them.
    /// Either way, this field is never trusted from an older sender.
    /// `#[serde(default)]` is what makes this field additive within
    /// `PROTOCOL_VERSION` 3: an old peer's JSON has no `status` at all and
    /// decodes to `SessionStatus::Unknown` rather than failing, and
    /// `SessionInfo` itself carries no `deny_unknown_fields`, so a NEW
    /// `status` reaching an OLD decoder is silently ignored rather than
    /// rejected. Both directions must keep holding for any later M2 wire
    /// addition, per `PROTOCOL_VERSION`'s own docs. The one strict member is
    /// `launch` ([`SessionLaunch`] refuses unknown fields), so a new launch
    /// field is never additive: it needs a protocol bump.
    #[serde(default)]
    pub status: SessionStatus,
    /// Whether an `Unknown` [`Self::status`] is a finding rather than a gap
    /// (R-8F034). `true` only on a listed `Unknown` that the supervisor means
    /// as its answer (see R-PR742 for the causes and which end without another
    /// supervisor start). The distinction matters when a cached status belongs
    /// to an older launch. Without it a cached `Exited` stayed on
    /// screen for good, and its Delete and Replace asked for an ended
    /// agent the supervisor could not vouch for.
    ///
    /// Read it through [`Self::has_provisional_unknown_status`]. It says
    /// nothing on any other status, where it is always `false`. Cached rows
    /// from before protocol 113 omit it and read as provisional.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unknown_authoritative: bool,
    /// User-legible qualifier shown alongside an `Exited` status — R-ZKTPS's
    /// "A user stop yields Exited with an annotation". A bare
    /// optional string, not a coded enum, for the same
    /// reason `ControlMsg::Detached::reason` is one (see that field's
    /// docs): this is prose the UI renders verbatim, not a value it
    /// branches on. The supervisor's StopSession handler records it
    /// durably (PLAN_M3.md item 4); sessions never stopped by the user
    /// carry `None`; an `Option<String>` field defaults to `None` on a
    /// missing key without needing `#[serde(default)]` (serde's own
    /// built-in `Option` handling — the same mechanism
    /// `ControlMsg::CreateSession::title` already relies on elsewhere in
    /// this file; `SessionInfo`'s OWN `title` above is a required
    /// `String`, not a comparable case).
    ///
    /// It also comes with a provisional `Unknown` that stands in for a
    /// recorded exit nobody could confirm yet (R-N0Z5E), for the `Exited` the
    /// helm goes on showing (R-PR742). A reader shows it only beside an
    /// `Exited` status.
    pub annotation: Option<String>,
    /// Whether restarting THIS session can currently resume its own
    /// conversation, and why not when it cannot — see [`RestartOffer`]'s
    /// own docs for what it means and why it lives here rather than behind
    /// a dedicated query message. `#[serde(default)]` decodes a missing
    /// field to the safe `NotCaptured` rather than an invented "captured"
    /// claim.
    #[serde(default)]
    pub restart_offer: RestartOffer,
    /// The last conversation Farhelm saw an ended direct agent name, for the
    /// Restart with… hint when no conversation was saved (R-1DHJ0). Display
    /// only. The supervisor decides what Restart can resume (R-BQ832).
    /// Older senders and cached rows can omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsaved_conversation: Option<String>,
    /// The session's terminal tabs, in creation order (PLAN_M4.md item 2). Read
    /// from the terminals themselves for every reply that carries a
    /// `SessionInfo` (the terminal hosts the supervisor holds for them) — never
    /// stored in the session's row, exactly like the live-probed half of
    /// `status`, and for the same reason: the terminals are the only truth for
    /// which tabs exist, and R-W8CDF makes tabs non-durable anyway. Rides on
    /// `SessionInfo` rather than behind a dedicated list message for
    /// `RestartOffer`'s reason (see that type's design-decision doc): every
    /// client that could ask already holds a `SessionInfo`, so a query pair
    /// would buy a round trip and nothing else. Empty for a session with no
    /// tabs — and, via `#[serde(default)]`, for a sender that predates the
    /// field, which is the same honest statement: no tabs known.
    #[serde(default)]
    pub tabs: Vec<TabInfo>,
    /// The repository this session was created from by a fresh GitHub
    /// checkout — provenance, fixed at create time. `None` for every other
    /// kind of session and for any sender predating protocol 24 (the field
    /// decodes absent as `None`).
    ///
    /// The UI uses this as Clone's repository fallback when `working_copy`
    /// is absent. Current membership takes precedence so a borrower and the
    /// original session clone the same way. Replace and Replace with keep
    /// their existing-directory defaults; the metadata itself does not
    /// allocate anything. It is deliberately not updated by later sessions
    /// that merely attach to the checkout; see
    /// [`WorkingCopyInfo::origin_session_id`]'s docs for the same decision
    /// on the registry side.
    #[serde(default)]
    pub github_repo: Option<GithubRepo>,
    /// The managed checkout association for this session, as the
    /// supervisor's checkout registry tracks it — the registry identity,
    /// repository, and canonical directory this session belongs to.
    /// `None` for sessions with no managed association and for senders
    /// predating protocol 24.
    ///
    /// The UI prefers this repository when seeding Clone onto a fresh
    /// checkout, including for existing-directory borrowers. Replace and
    /// Replace with retain the existing directory. The supervisor recomputes
    /// the association from its registry on every reply; clients treat it
    /// as read-only and request any new allocation separately.
    /// If managed ancestors nest, this singular display field names the
    /// innermost allocated checkout. Every ancestor membership still counts
    /// for lifetime; this projection is not the membership inventory.
    #[serde(default)]
    pub working_copy: Option<WorkingCopyInfo>,
    /// The session's most recent notifications, newest first, at most
    /// [`SESSION_NOTIFICATION_CAP`] of them (R-2S0ZX). Includes warnings
    /// about conversation tracking and about cleaning up containers.
    ///
    /// An absent list decodes to an empty one. Keeping the kind off
    /// the wire lets an older reader decode a new kind of warning
    /// without losing the session (R-DDMCR). For marks see R-AHHN1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notifications: Vec<SessionNotification>,
}

/// How many notifications a session keeps; recording one more drops the
/// oldest (R-2S0ZX: "each session keeps its 10 most recent").
pub const SESSION_NOTIFICATION_CAP: usize = 10;

/// Shared limit for the containers the warning names and the IDs
/// it carries separately (R-1E79V).
pub const PODMAN_NOTICE_LIMIT: usize = 4;

/// Recognizes a full Podman container ID in either a monitor's argv
/// or the peer's notification (R-1E79V).
pub fn is_podman_container_id(id: &[u8]) -> bool {
    id.len() == 64 && id.iter().all(u8::is_ascii_hexdigit)
}

/// One session notification as it travels on [`SessionInfo`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionNotification {
    /// Per-session sequence number. It only grows, so a client can name
    /// "everything up to here" (the helm's read and cleared marks) without
    /// comparing clocks, and a notification that aged out never has its
    /// number reused.
    pub seq: u64,
    /// When the supervisor recorded it, in unix seconds on the session's
    /// host clock.
    pub at: i64,
    /// What happened and what the user can do about it, written by the
    /// supervisor. Peer text: a client renders it escaped.
    pub text: String,
    /// The conversation Restart gave up. This is peer input for
    /// [`conversation::copyable_conversation_id`] (R-NEB0H).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped_conversation_id: Option<String>,
    /// Bare IDs in display order, without the container names in the
    /// text. See [`is_podman_container_id`] and R-1E79V.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub podman_container_ids: Vec<String>,
    /// The problem no longer holds for this launch. Resolved entries remain
    /// history but count as read; a recurrence gets a newer sequence number.
    /// Older readers ignore this additive flag and keep their old display.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub resolved: bool,
}

/// The activity stamp a reader should display and compare by: `last_activity_at`
/// when the sender supplied one (positive), `created_at` otherwise.
///
/// A free function rather than only [`SessionInfo::effective_activity`] because
/// the old browser client's session row was the helm's HTTP view, not a
/// `SessionInfo`, and had to apply exactly this fallback: the seen/unseen
/// comparison and the rendered age would otherwise have drifted from every
/// other reader. Both zero stays zero, which callers read as "no stamp",
/// never as 1970.
pub fn effective_activity(last_activity_at: i64, created_at: i64) -> i64 {
    if last_activity_at > 0 {
        last_activity_at
    } else {
        created_at
    }
}

impl SessionInfo {
    /// Use the same raw activity as the supervisor's final check. The
    /// helm's blocked mark only changes how the row is presented.
    pub fn reports_work(&self) -> bool {
        self.status.reports_work(self.has_background_work)
    }

    /// Suspend treats incomplete activity information conservatively,
    /// even for a session selected for Stop and suspend.
    pub fn activity_uncertain(&self) -> bool {
        self.status == SessionStatus::Unknown || self.background_work_unknown
    }

    /// Restart/Replace can act on an ended session or one that has lost
    /// its terminal. This includes a directly integrated agent's Error,
    /// which alone cannot authorize stopping the agent on Replace.
    pub fn bulk_startable(&self) -> bool {
        self.status.has_ended() || self.terminal_missing
    }

    /// Refuse a marked Replace if the session can resume or no longer
    /// qualifies for Restart/Replace (R-M429Y).
    ///
    /// Before creation, pass the queued guard to check that the row would
    /// still get the same action (R-T6SEX). Pass `None` only at teardown,
    /// after checking actual liveness against the original guard (R-9BG71).
    /// A tab closing during creation leaves less to stop and is no reason
    /// to keep both sessions.
    pub fn bulk_replace_refusal(&self, queued_guard: Option<DeleteGuard>) -> Option<&'static str> {
        if self.restart_offer.can_restart() {
            Some("This session can now resume. Use Restart to keep its conversation.")
        } else if !self.bulk_startable() {
            Some("Farhelm can't confirm this session has ended or lost its terminal.")
        } else if let Some(reason) = queued_guard.and_then(|guard| guard.failed_run_refusal(self)) {
            Some(reason)
        } else if queued_guard.is_some_and(|guard| !guard.still_describes(self)) {
            Some(
                "The session's running program or open tabs changed. Check the session and try again.",
            )
        } else {
            None
        }
    }

    /// The failed run a new Stop, Delete or Replace drawn from this row must
    /// name: a directly integrated agent's `Error` whose agent is not shown as
    /// ended, the one row whose consent covers stopping a particular run that
    /// may still be running (R-9BG71). An older cached Error without an
    /// identity still requires this check and must fail it until the user
    /// acts on an identified run.
    ///
    /// `None` once the row shows the agent ended (`agent_ended`): consent then
    /// stops nothing, so it takes the ordinary ended-agent guards instead.
    /// Checking a guard that arrives later is [`Self::failed_run`]'s job,
    /// which ignores `agent_ended`, so that a request sent while the run might
    /// still have been running still matches it once it has ended.
    pub fn failed_run_guard(&self) -> Option<FailedRun> {
        match &self.status {
            SessionStatus::Error {
                agent_ended: true, ..
            } => None,
            SessionStatus::Error { .. } => self.failed_run(),
            _ => None,
        }
    }

    /// The failed run a directly integrated agent's `Error` row identifies,
    /// whether or not its agent has ended, for checking a `FailedRun` guard
    /// that arrives after the row was drawn ([`DeleteGuard::failed_run_refusal`],
    /// the supervisor's check under its lifecycle claim). A guard names the
    /// run the user saw; if exactly that run has ended since, the request
    /// still matches and goes ahead as an ended agent's would, rather than
    /// being refused for a change that stops less than the user agreed to.
    ///
    /// `Unknown` for such a row with no identity (an older cached Error, or
    /// one whose host cannot be identified), which no guard matches. `None`
    /// for every other row, which has no failed run to name.
    pub fn failed_run(&self) -> Option<FailedRun> {
        match &self.status {
            SessionStatus::Error { failed_run, .. } => match self.agent_kind.stream_kind() {
                StreamKind::Grid => None,
                StreamKind::DirectAgent => Some(failed_run.unwrap_or(FailedRun::Unknown)),
            },
            _ => None,
        }
    }

    /// Whether this listing proves the session's agent has ended: the one
    /// answer consent that promises nothing of the agent runs may rest on (a
    /// Delete or Replace that stops nothing, Stop's ended-agent guard, the
    /// running-sessions check before an uninstall).
    ///
    /// It is [`SessionStatus::has_ended`], except for a directly integrated
    /// agent's `Error`: its program can start and its protocol session still
    /// fail, and its process then stays, idle, until the user stops,
    /// restarts, replaces or deletes the session (the supervisor's R-N0Z5E).
    /// Treating every such row as ended made the desktop app's and the agent
    /// CLI's consent a guard the supervisor refuses for the very agent it
    /// showed, and let uninstall go ahead while that agent ran. So such a row
    /// answers with its `agent_ended`, which the supervisor sets only on
    /// authoritative evidence of the exit; an unreadable host and an older
    /// cached row read `false`. Decided by the agent kind's stream kind, so no
    /// harness is named here.
    ///
    /// The Error outlives the exit, so after a Stop (or the agent ending on
    /// its own) the row keeps its failure and its cause and answers `true`:
    /// Delete, Replace and Uninstall then need no further step.
    pub fn agent_known_ended(&self) -> bool {
        match &self.status {
            SessionStatus::Error { agent_ended, .. } => match self.agent_kind.stream_kind() {
                StreamKind::Grid => true,
                StreamKind::DirectAgent => *agent_ended,
            },
            status => status.has_ended(),
        }
    }

    /// Whether the status only says that the supervisor has not classified
    /// the session yet, so a definite status already known for it still
    /// stands. `false` for every definite status, and for the `Unknown` the
    /// supervisor means as its answer ([`Self::unknown_authoritative`]).
    pub fn has_provisional_unknown_status(&self) -> bool {
        self.status == SessionStatus::Unknown && !self.unknown_authoritative
    }

    /// The activity stamp to DISPLAY by and to compare seen state against:
    /// [`Self::last_activity_at`] when the sender supplied one, and
    /// [`Self::created_at`] when it did not.
    ///
    /// One spelling of the compatibility rule `last_activity_at`'s own docs
    /// state, so every reader that renders an age or decides seen/unseen
    /// applies it identically. This stamp deliberately does not order the
    /// activity-sorted list — that order groups by reported status first
    /// and compares work-start keys inside each group — so a list whose ages
    /// disagree with its rank is the contract, not a second fallback
    /// disagreeing with the first.
    ///
    /// Deliberately NOT written back into the field it falls back from:
    /// storing the synthesized value would make a guess indistinguishable
    /// from an observation for every later merge (see
    /// `farhelm-helm`'s `merge_cached_session`, which keeps the raw value
    /// monotonic). Derive it at read time, every time.
    pub fn effective_activity(&self) -> i64 {
        effective_activity(self.last_activity_at, self.created_at)
    }

    /// The within-group ordering key for recent work, with a legacy
    /// creation-time fallback that never follows later output.
    ///
    /// The activity sort groups connected Running and Waiting rows first
    /// and compares this key inside both groups; the grouping moves rows
    /// without touching this key, and this key never moves a row across the
    /// groups.
    pub fn effective_work_started_at(&self) -> i64 {
        if self.last_work_started_at > 0 {
            self.last_work_started_at
        } else {
            self.created_at.saturating_mul(1_000)
        }
    }
}

/// A spawned session's attribution credential, presented once in its
/// connection hello (PLAN_M7.md item 2).
///
/// Presence asks the supervisor to treat the peer as restricted. This is
/// deliberate self-scoping rather than a same-uid security boundary: a
/// local process can still omit the credential and connect through the
/// user's protected socket. Admission and operation filtering arrive in
/// PLAN_M7.md item 4; this type only fixes the wire shape.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionAuth {
    /// The session identity this credential authenticates, capped at
    /// [`MAX_SESSION_ID_BYTES`] during the handshake.
    pub session_id: String,
    /// The unguessable bearer value minted specifically for that session.
    /// It remains opaque, but the handshake bounds its encoded length; see
    /// [`io::MAX_SESSION_AUTH_TOKEN_BYTES`].
    pub token: String,
}

impl std::fmt::Debug for SessionAuth {
    /// Keep attribution useful in diagnostics without exposing the bearer
    /// value through `ControlMsg`'s derived `Debug` implementation.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionAuth")
            .field("session_id", &self.session_id)
            .field("token", &"<redacted>")
            .finish()
    }
}

/// Maximum number of argv elements in a resume command, or in the command a
/// named conversation start runs, besides the launch's wrapper prefix.
/// [`SessionLaunch::check_command_length`] applies it to every create, Restart
/// with and named start.
///
/// Independent of the byte caps it is enforced alongside, because the two
/// bound different things: a command of ten thousand EMPTY elements costs
/// almost nothing in bytes while still being nothing a resume could
/// legitimately be, and a create stores it. 64 elements is far beyond every
/// real resume command (`claude --resume {conversation}` is three). A wrapper
/// is the user's own and can be far longer, so its words are left out and
/// bounded apart (R-NQHRB).
pub const RESUME_TEMPLATE_ELEMENT_CAP: usize = 64;

/// Whether restarting a session can resume its own conversation, and when it
/// cannot, why — as the supervisor currently understands it from the
/// session's snapshot and its captured conversation identity. Never
/// re-derived by a client, which can see neither.
///
/// R-75ND8 requires plain Restart to target the session's own conversation.
/// Only [`RestartOffer::Resume`] offers it. The offer cannot promise that
/// the vendor will actually reopen the target (R-X7AK4).
/// Restart with has separate eligibility rules and can sometimes name a
/// target even when plain Restart is unavailable.
///
/// ## Design decision: on `SessionInfo`, not a dedicated query message
///
/// A client must know BEFORE it asks the user to confirm a restart whether
/// there is anything to restart into. Opening a session (or just having
/// listed sessions at all) already means the client holds that session's
/// `SessionInfo`, so a dedicated `QueryRestartOffer` request pair would
/// exist ONLY to answer a question the supervisor could have answered for
/// free while building the reply it was sending anyway. The cost of
/// embedding is a few bytes of enum per listed session.
///
/// Whether to SHOW a confirm-stop dialog because the agent looks busy
/// needs no field here either: it is exactly "is `status`
/// [`SessionStatus::Running`]". That is only ever a UI-flow HINT, never an
/// authorization, because this `SessionInfo` can go stale before a
/// `RestartSession` is sent; the authorization to stop a working agent is
/// the request's own `stop_if_running`, checked by the supervisor at
/// handling time.
///
/// Every variant is a unit variant, so this serializes as a bare
/// snake_case string. `resume` keeps the spelling earlier releases used, so
/// an agent taught to restart a session whose `restart_offer` is `resume`
/// keeps reading the field correctly (R-Q21HW); the reasons are new
/// spellings that replace the
/// removed `fresh_only` and `fallback_template`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RestartOffer {
    /// Plain Restart can resume the session's own conversation. Restart with
    /// has its own restrictions, including the old Grok exclusion.
    Resume,
    /// The session's agent type reports conversations, but no conversation
    /// Farhelm can resume has been captured: the report never arrived, the
    /// harness was not set up to report, or what was captured cannot be
    /// verified as this session's own (an identity from before ownership
    /// proofs, or a saved file that no longer matches). Also covers old Grok
    /// when compatibility of the stored command is unproven, even with a
    /// verified capture. Defaulting to a refusal until classification finishes
    /// avoids the wrong-conversation resume R-3VMY2 forbids.
    #[default]
    NotCaptured,
    /// Farhelm has no conversation reporting for this session's agent: the
    /// agent type is one Farhelm cannot resume (Cursor, OpenCode), or
    /// the session runs a command Farhelm does not know as an agent type.
    NoConversationReporting,
    /// The session's agent type reports conversations, but its launch has
    /// no resume command. A command launch can omit Resume, and an older
    /// agent launch can predate it. Farhelm never derives one from the start command.
    NoResumeCommand,
}

/// An old Grok command can be incompatible even when the session has a capture.
/// Keep the refusal independent of hook setup and timing. The app adds repair
/// guidance where available and invites feedback.
pub const OLD_GROK_RESTART_UNAVAILABLE: &str = "Restart unavailable. Farhelm can’t verify that Grok Build 2.x can reopen this conversation \
     with the saved command and permissions.";

/// Name the app, because a session can't replace itself through the CLI and a refused Restart
/// shouldn't steer an agent to a command that deletes. Pick the control by launch kind (R-EY4Z6).
/// The caller supplies the final period, as for `unavailable_reason`.
pub fn restart_replacement_advice(launch: LaunchKind) -> &'static str {
    match launch {
        LaunchKind::Legacy => "To start over, use Replace with… in the app",
        LaunchKind::Agent | LaunchKind::Command => "To start over, use Replace in the app",
    }
}

impl RestartOffer {
    /// Whether plain Restart is available.
    pub fn can_restart(self) -> bool {
        matches!(self, RestartOffer::Resume)
    }

    /// Why Restart is unavailable for a session of `kind`, worded so it also
    /// reads right to an agent, or `None` when it is available. `ended` says
    /// the session's agent is gone for good (exited, failed, interrupted by a
    /// reboot), so it will not report a conversation any more.
    ///
    /// The supervisor's refusals of Restart and Restart with use it, so the
    /// reason a client shows after a refused request is the one the
    /// supervisor decided. The UI words the same reasons in its own tooltips
    /// (lowercase, with its own surrounding sentence), and the agent CLI
    /// prints the variant's spelling.
    ///
    /// For [`RestartOffer::NotCaptured`] the reason says, for an agent that
    /// reports conversations, when Restart normally becomes available
    /// ([`AgentKind::restart_readiness`]), naming the agent, or for an ended
    /// session that its conversation was never captured. An ended Grok Build
    /// 2.x session's says instead that Farhelm couldn't find a saved
    /// conversation: that agent reports its ID at startup, so the ID may well
    /// have arrived and only the check of its saved records failed. "Normally"
    /// because the supervisor answering here does not know whether the report
    /// is still coming. It carries no invitation to send feedback: agents read
    /// it through the `farhelm` command, where the app's help menu means
    /// nothing.
    ///
    /// For a terminal agent, `NotCaptured` means the launch has a resume command. Use
    /// [`AgentKind::uncaptured_restart_remedy`] for the shared refusal ending (R-C34JG).
    ///
    /// A directly integrated agent's [`RestartOffer::NotCaptured`] reason
    /// names no timing and no capture either way: it says Farhelm has no
    /// conversation it can resume for the session. Point to Restart with only
    /// when a named start is possible (R-C34JG). That offer can also stand for
    /// a run whose agent can continue no conversation at all, so "Restart
    /// normally becomes available as soon as it starts" would be false, and
    /// "never captured" would be false for a session that kept a capture from
    /// an earlier run. A Restart of a run the supervisor knows continues no
    /// conversation is refused before this reason is reached: the refusal
    /// names the conversation the session kept when there is one, and
    /// otherwise says the agent can neither resume nor load one (direct_agent
    /// R-A6JEC). So this text speaks only for a run not known to continue no
    /// conversation.
    ///
    /// The launch kind distinguishes a missing stored command from an explicit choice on a command launch.
    /// Check the stored launch for old Grok first. Its shared integration kind cannot
    /// distinguish a compatibility refusal ([`OLD_GROK_RESTART_UNAVAILABLE`]) from a missing report.
    /// Shells share the generic agent kind with other programs, so only
    /// the stored launch can tell us when to offer a fresh shell.
    pub fn unavailable_reason(
        self,
        kind: AgentKind,
        launch_kind: LaunchKind,
        is_shell: bool,
        undeclared_command: bool,
        ended: bool,
        hook_setup: &PersistentHookSetup,
    ) -> Option<String> {
        let remedy = if self == RestartOffer::NotCaptured {
            kind.uncaptured_restart_remedy(launch_kind)
        } else {
            restart_replacement_advice(launch_kind)
        };
        let reason = match self {
            RestartOffer::Resume => return None,
            _ if is_shell => return Some(
                "This shell has no conversation to resume; Replace in the app starts a fresh shell"
                    .into(),
            ),
            RestartOffer::NotCaptured => {
                match kind.stream_kind() {
                    StreamKind::DirectAgent => {
                        if kind.requires_confirmed_conversation() {
                            return Some(CLAUDE_NO_CAPTURE.into());
                        }
                        return Some(direct_not_captured_reason(kind.display_name(), launch_kind));
                    }
                    StreamKind::Grid => {}
                }
                if let Some(reason) = hook_setup.restart_blocker(kind, ReadinessWording::Neutral) {
                    return Some(format!("{reason}. {remedy}"));
                }
                match (kind.display_name(), kind.restart_readiness(), ended) {
                    (Some(name), Some(readiness), false) => format!(
                        "Restart needs this session's own conversation, and Farhelm hasn't \
                         captured one it can resume. For {name} sessions, Restart normally \
                         becomes available {}",
                        readiness.clause(ReadinessWording::Neutral)
                    ),
                    (Some(name), Some(RestartReadiness::GrokBuild), true) => format!(
                        "Restart needs this session's own conversation, and Farhelm couldn't \
                         find a saved conversation to resume for this {name} session"
                    ),
                    (Some(name), Some(_), true) => format!(
                        "Restart needs this session's own conversation, and Farhelm never \
                         captured this {name} session's conversation"
                    ),
                    _ => "Restart needs this session's own conversation, and Farhelm hasn't \
                          captured one it can resume"
                        .to_string(),
                }
            }
            RestartOffer::NoConversationReporting if undeclared_command => return Some(
                "Restart needs this session's own conversation, and this command was started without an agent type, so Farhelm didn't track one. To track conversations, use Replace with… in the app and choose an agent type. Replace starts the session over".to_owned()
            ),
            RestartOffer::NoConversationReporting => {
                "Farhelm can't track a conversation to resume for this session".to_string()
            }
            RestartOffer::NoResumeCommand if launch_kind == LaunchKind::Command => {
                "This session's command isn't configured for Resume".to_string()
            }
            RestartOffer::NoResumeCommand => "This session has no saved resume command".to_string(),
        };
        Some(format!("{reason}. {remedy}"))
    }
}

/// Farhelm requires a confirmed conversation for Claude. Suggest a new session so Replace won't discard the history.
pub const CLAUDE_NO_CAPTURE: &str = "Farhelm has no confirmed Claude conversation to resume. Start a new session instead. This one keeps its history";

/// Why plain Restart is unavailable for a directly integrated agent that allows named starts and whose offer is
/// [`RestartOffer::NotCaptured`], in the supervisor's neutral words (R-C34JG), the same whether or not the agent ended.
///
/// The listing can name an ended run's unsaved conversation ([`SessionInfo::unsaved_conversation`]), and the
/// supervisor gives its own refusal in that case. The offer alone still can't distinguish a run
/// that has not reported its conversation yet, a run whose agent can continue no conversation, and such a run in a
/// session that kept an earlier run's capture. The fallback gives no timing and makes no claim about a capture.
/// The way back is Restart with, naming a conversation on a launch whose agent can continue it (the
/// supervisor's `direct_agent` R-A6JEC refuses one whose agent cannot). Replace starts over. `name` is the agent's
/// display name, left out when the kind has none. Only an agent launch
/// has a field for the ID.
fn direct_not_captured_reason(name: Option<&str>, launch: LaunchKind) -> String {
    let session = match name {
        Some(name) => format!("this {name} session"),
        None => "this session".to_string(),
    };
    let named = match launch {
        LaunchKind::Agent => {
            " In the app, use Restart with… to enter a conversation ID and choose a launch that can continue it."
        }
        LaunchKind::Command | LaunchKind::Legacy => "",
    };
    format!(
        "Farhelm has no conversation it can resume for {session}.{named} {}",
        restart_replacement_advice(launch)
    )
}

/// The moment an agent normally reports a conversation Restart can resume
/// ([`AgentKind::restart_readiness`]), as a small set of moments rather than
/// a sentence per kind, so every surface words them from one place
/// ([`RestartReadiness::clause`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestartReadiness {
    /// A few seconds after the agent starts.
    ShortlyAfterStart,
    /// As the agent starts.
    AtStart,
    /// When the user submits the first prompt.
    FirstPrompt,
    /// After the agent's first reply, once its conversation is saved.
    FirstReply,
    /// After the first prompt with Farhelm's persistent hooks set up. Carries the name of the agent's Settings page.
    FirstPromptWithHooks(&'static str),
    /// Unified Grok reports the ID at startup. The records needed for Restart
    /// normally follow the first reply, or arrive at once on a successful load.
    GrokBuild,
}

/// Who a [`RestartReadiness::clause`] is addressed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadinessWording {
    /// The person using the app, as "you".
    ToTheUser,
    /// Anyone: an agent reading the `farhelm` command's output or its
    /// instructions, or a person reading a refusal the app relays. Names
    /// the user in the third person.
    Neutral,
}

impl RestartReadiness {
    /// Whether the report is due no later than the user's first prompt, so
    /// that a report still missing a minute after it means the hook is not
    /// working. False for [`RestartReadiness::FirstReply`]: an agent's first
    /// reply can take as long as its first turn does, so no wait proves
    /// anything, and the supervisor's silent-hook notification (R-C7QWK)
    /// is not recorded for such an agent. For Grok Build 2.x only the ID
    /// is due by then, even during a long first turn.
    pub fn due_by_first_prompt(self) -> bool {
        match self {
            RestartReadiness::ShortlyAfterStart
            | RestartReadiness::AtStart
            | RestartReadiness::FirstPrompt
            | RestartReadiness::FirstPromptWithHooks(_)
            | RestartReadiness::GrokBuild => true,
            RestartReadiness::FirstReply => false,
        }
    }

    /// Whether the report comes with the user's first prompt and with nothing
    /// before it. Until then its absence means nothing: an Enter can also have
    /// sent a command that the agent answers by itself, such as `/model`, so
    /// the silent-hook clock needs better evidence of a prompt than the Enter
    /// (R-C7QWK). An agent that reports at or soon after its start is overdue
    /// whatever the user typed.
    pub fn comes_with_first_prompt(self) -> bool {
        match self {
            RestartReadiness::FirstPrompt | RestartReadiness::FirstPromptWithHooks(_) => true,
            RestartReadiness::ShortlyAfterStart
            | RestartReadiness::AtStart
            | RestartReadiness::FirstReply
            | RestartReadiness::GrokBuild => false,
        }
    }

    /// When Restart becomes available, as a clause that completes "Restart
    /// becomes available …" ("once you submit your first prompt").
    ///
    /// The desktop's per-session reasons use the ordinary timing once the setup result is installed. The agent
    /// instructions also name the setting because those instructions describe agents before a session starts.
    pub fn clause(self, wording: ReadinessWording) -> std::borrow::Cow<'static, str> {
        use std::borrow::Cow;
        let clause = match (self, wording) {
            (RestartReadiness::ShortlyAfterStart, _) => "a few seconds after it starts",
            (RestartReadiness::AtStart, _) => "as soon as it starts",
            (RestartReadiness::FirstPrompt, ReadinessWording::ToTheUser) => {
                "once you submit your first prompt"
            }
            (RestartReadiness::FirstPrompt, ReadinessWording::Neutral) => {
                "once the user submits the first prompt"
            }
            (RestartReadiness::FirstReply, _) => {
                "after the agent's first reply, once the conversation is saved"
            }
            (RestartReadiness::GrokBuild, _) => {
                let timing = "once Farhelm verifies the saved conversation, usually after the first reply or when an existing conversation opens. \
                              Grok Build 2.x normally reports its ID at startup";
                if wording == ReadinessWording::Neutral {
                    return Cow::Owned(format!(
                        "{timing} with Farhelm's hooks set up (Settings → Agents → {})",
                        LaunchHarness::GrokBuild.display_name()
                    ));
                }
                timing
            }
            (RestartReadiness::FirstPromptWithHooks(_), ReadinessWording::ToTheUser) => {
                "after your first prompt"
            }
            (RestartReadiness::FirstPromptWithHooks(agent), ReadinessWording::Neutral) => {
                return Cow::Owned(format!(
                    "after the first prompt with Farhelm's hooks set up (Settings → Agents → {agent})"
                ));
            }
        };
        Cow::Borrowed(clause)
    }
}

crate::enum_with_all! {
    /// An agent's integration kind (PLAN_M3.md item 7): the integrated
    /// harnesses (R-4JAN2's required set, plus OMP and custom agents, whose
    /// integration their own harness parts define) and `Generic` for
    /// everything else: a launch that names no kind gets generic treatment.
    ///
    /// A session's kind comes from its launch, never from reading its
    /// command ([`SessionLaunch::agent_kind`]): an agent launch's agent
    /// type, a command launch's declared type, or a legacy session's
    /// stored kind. `Generic` is what a command launch that declares no
    /// type gets, and what Cursor and OpenCode run as: a personal
    /// script named `claude` that is not Anthropic's CLI stays generic
    /// unless the user says otherwise, so Claude-Code-specific status
    /// heuristics and identity capture never run against it.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum AgentKind {
        Claude,
        /// The Agent SDK reports its own session ID. Terminal Claude's
        /// hooks and transcript locators don't apply to this stream.
        #[serde(rename = "claude-direct")]
        ClaudeDirect,
        Codex,
        /// Codex driven over its app server. It shares neither terminal hooks nor their resume locators.
        #[serde(rename = "codex-direct")]
        CodexDirect,
        /// Goose reports its durable session identifier through a persisted,
        /// credential-free MCP extension; Farhelm never searches Goose state.
        Goose,
        /// Pi reports a typed locator containing its session id and exact saved
        /// file; Farhelm verifies that file only when a restart asks to resume.
        Pi,
        /// OMP reports a typed locator containing its session id and exact saved
        /// file, under its own `omp:` prefix; Farhelm verifies that file only when
        /// a restart asks to resume. The wire vocabulary is shared with Pi's
        /// locator, but a locator reported for one of these kinds is never
        /// accepted for the other, and neither may pass as a plain conversation
        /// id for the id-reporting kinds.
        Omp,
        /// Both Grok choices share the hook setup and vendor word. The saved
        /// launch identifies which reporting and Restart rules apply.
        Grok,
        /// Antigravity CLI with conversation reports from user-installed hooks.
        Antigravity,
        /// Experimental: Antigravity driven over the Agent Client Protocol. Its main surface is a direct-agent stream
        /// ([`AgentKind::stream_kind`]), and its conversation identity is the protocol's own session ID, captured
        /// when the session starts rather than reported by a hook. Its wire word is `antigravity-acp`, the same
        /// as its launch harness's, so even a session with only the kind recorded has the same `agent` label
        /// that `--agent` accepts (R-7XYR0).
        #[serde(rename = "antigravity-acp")]
        AntigravityAcp,
        /// Muse Code, with per-launch hooks and positional conversation capture.
        Muse,
        /// A user-provided program that reports a conversation through the public wrapper contract.
        Custom,
        /// Explicitly non-integrated: no status heuristics beyond the
        /// generic ones and no conversation-identity capture, whatever the
        /// command's program is called.
        Generic,
    }
}

/// Which prompts can put a session in Waiting and trigger a waiting-for-answer alert.
///
/// Settings uses [`AgentKind::waiting_alert_support`] to group agents by prompt coverage (R-GY219).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitingAlertSupport {
    /// In-conversation questions or approval requests, including permission requests and forms over a direct agent's
    /// protocol.
    QuestionsAndApprovals,
    /// Only the agent's startup workspace-trust question.
    WorkspaceTrustOnly,
    /// No waits at all: the session never reads Waiting.
    None,
}

/// Where an agent finds Farhelm's persistent hooks ([`AgentKind::persistent_hook_place`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersistentHookPlace {
    /// The path below the user's home folder.
    pub under_home: &'static str,
    /// Whether Farhelm has the whole folder at that path, rather than one file.
    pub is_folder: bool,
}

impl AgentKind {
    /// The supervisor's advice for a terminal launch refused for missing capture, including a known tracking
    /// skip (R-C34JG). Check the stored launch for old Grok first.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn uncaptured_restart_remedy(self, launch_kind: LaunchKind) -> &'static str {
        let built_in_terminal = match self {
            Self::Claude
            | Self::Codex
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Grok
            | Self::Antigravity
            | Self::Muse => true,
            Self::Custom
            | Self::Generic
            | Self::AntigravityAcp
            | Self::ClaudeDirect
            | Self::CodexDirect => false,
        };
        if launch_kind == LaunchKind::Agent && built_in_terminal {
            "In the app, use Restart with… to specify the conversation, or Replace to start over"
        } else {
            restart_replacement_advice(launch_kind)
        }
    }

    /// Whether Restart with also needs this session's confirmed conversation.
    /// A missing capture then rules out both ways back, even for an agent launch.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn requires_confirmed_conversation(self) -> bool {
        match self {
            Self::ClaudeDirect => true,
            Self::Claude
            | Self::Codex
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Grok
            | Self::Antigravity
            | Self::Muse
            | Self::Custom
            | Self::Generic
            | Self::AntigravityAcp
            | Self::CodexDirect => false,
        }
    }

    /// Whether Farhelm checks for autonomous work before resuming.
    /// Check this for a captured or named conversation, never for a fresh start.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn requires_goal_inspection(self) -> bool {
        match self {
            Self::CodexDirect => true,
            Self::Claude
            | Self::Codex
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Grok
            | Self::Antigravity
            | Self::ClaudeDirect
            | Self::AntigravityAcp
            | Self::Muse
            | Self::Custom
            | Self::Generic => false,
        }
    }

    /// The helm needs to look up the destination's Codex endpoint only for agents that would refuse it.
    /// The supervisor also uses this when preparing the child's environment.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn refuses_codex_endpoint(self) -> bool {
        match self {
            Self::CodexDirect => true,
            Self::Claude
            | Self::Codex
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Grok
            | Self::Antigravity
            | Self::ClaudeDirect
            | Self::AntigravityAcp
            | Self::Muse
            | Self::Custom
            | Self::Generic => false,
        }
    }

    /// Check both the helm's selection and, at spawn, the credentials actually delivered to the supervisor.
    /// Silently ignoring an endpoint could bill the host's own account instead.
    pub fn validate_codex_endpoint(self, configured: bool) -> Result<(), String> {
        if configured && self.refuses_codex_endpoint() {
            return Err(
                "Codex (Farhelm) needs the host's own Codex sign-in. Choose terminal Codex or remove the \
                 Codex API endpoint from the host or recipe.".into(),
            );
        }
        Ok(())
    }

    /// A legacy session predates the unified Grok choice. Its recorded kind is
    /// all we have, and a generic kind cannot identify a particular program.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) const fn legacy_compatibility(self) -> launch::LaunchCompatibility {
        match self {
            Self::Grok => launch::LaunchCompatibility::OldGrok,
            Self::Claude
            | Self::Codex
            | Self::CodexDirect
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Antigravity
            | Self::ClaudeDirect
            | Self::AntigravityAcp
            | Self::Muse
            | Self::Custom
            | Self::Generic => launch::LaunchCompatibility::Ordinary,
        }
    }

    /// Whether the agent discovers Farhelm's conversation hooks from a dedicated file in its own configuration.
    /// The setting and launch prompt use this same answer for agent and declared command launches.
    ///
    /// Answering true also commits the real-agent drift tests to running that setup in a private copy of the
    /// vendor's configuration, never in the user's real one; their guard test fails until a new kind's hook paths
    /// fit that copy (`crates/farhelm/tests/e2e/real_agent_capture/drift/private_config.rs`).
    pub const fn offers_persistent_hooks(self) -> bool {
        self.persistent_hook_place().is_some()
    }

    /// Where Farhelm's persistent hooks for this agent are by default, or `None` for an agent that has none.
    ///
    /// Stated here and not in the supervisor's vendor modules, which join this value, because the helm names these
    /// places when it uninstalls a remote host and may not link the supervisor (R-8F135). An agent's own setting can
    /// move them: Grok's follow `GROK_HOME`, which only the supervisor crate's `agent_kind/grok.rs` knows.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn persistent_hook_place(self) -> Option<PersistentHookPlace> {
        match self {
            Self::Grok => Some(PersistentHookPlace {
                under_home: ".grok/hooks/farhelm.json",
                is_folder: false,
            }),
            Self::Antigravity => Some(PersistentHookPlace {
                under_home: ".gemini/config/plugins/farhelm",
                is_folder: true,
            }),
            Self::Claude
            | Self::Codex
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Muse
            | Self::CodexDirect
            | Self::ClaudeDirect
            | Self::AntigravityAcp
            | Self::Custom
            | Self::Generic => None,
        }
    }

    /// What an uninstall says about this agent's hooks that it found at `path` and leaves there (R-S2GM6, R-D9RM5).
    ///
    /// Shared so that the local and the remote uninstall say the same. `path` is text the caller has already made safe
    /// to show.
    pub fn kept_hooks_note(self, path: &str) -> Option<String> {
        let place = self.persistent_hook_place()?;
        Some(format!(
            "The hooks Farhelm set up for {} stay in {path}. Delete that {} to remove them.",
            self.display_name()?,
            if place.is_folder { "folder" } else { "file" },
        ))
    }

    /// Whether Farhelm delivers launch-time instructions to this agent (the `farhelm agent instructions` pointer and,
    /// while agents are asked to notify when blocked, the blocked-agent instruction). The supervisor's test
    /// `instruction_delivery_follows_the_start_expansion` pins this against what each integration's start expansion
    /// actually carries, and Settings names the agents under "Ask agents to notify when blocked" from it.
    ///
    /// A direct-integration kind delivers them over its protocol (Antigravity (Farhelm) appends them to the agent's
    /// system prompt) rather than in its start expansion, so that test exempts it by stream kind; the protocol
    /// delivery is the supervisor's direct-agent runtime's to test.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn supports_instruction_injection(self) -> bool {
        match self {
            Self::Claude
            | Self::Codex
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Muse
            | Self::CodexDirect
            | Self::ClaudeDirect
            | Self::AntigravityAcp => true,
            Self::Grok | Self::Antigravity | Self::Custom | Self::Generic => false,
        }
    }

    /// Whether a plain Restart of this agent can run the session's start command instead of its resume command
    /// (R-KFY26). The answer is for the agent, not for one session, and approval cards go by it alone (R-6CE4M).
    ///
    /// The supervisor decides each case with `agent_kind::unsaved_conversation_check`. Its test
    /// `restarts_that_can_start_fresh_are_the_ones_cards_name` compares the two answers, using a capture in the form
    /// each kind stores today.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn restart_can_start_fresh(self) -> bool {
        match self {
            Self::Claude => true,
            Self::Codex
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::Muse
            | Self::Grok
            | Self::Antigravity
            | Self::CodexDirect
            | Self::ClaudeDirect
            | Self::AntigravityAcp
            | Self::Custom
            | Self::Generic => false,
        }
    }

    /// Which prompts Settings can list for this agent (R-GY219). The supervisor's
    /// `agent_kind::screen_fixtures` tests compare this answer with captured waits
    /// so the list keeps up when a reader learns a new prompt.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn waiting_alert_support(self) -> WaitingAlertSupport {
        match self {
            // Direct agents report waiting requests over their protocol.
            Self::Claude
            | Self::Codex
            | Self::Muse
            | Self::CodexDirect
            | Self::ClaudeDirect
            | Self::AntigravityAcp => WaitingAlertSupport::QuestionsAndApprovals,
            Self::Antigravity => WaitingAlertSupport::WorkspaceTrustOnly,
            Self::Goose | Self::Pi | Self::Omp | Self::Grok | Self::Custom | Self::Generic => {
                WaitingAlertSupport::None
            }
        }
    }

    /// [`AgentKind::Generic`], as a function so it can name the serde
    /// default for a field that older senders omit.
    ///
    /// Deliberately not a `Default` impl: "generic" is the right reading of
    /// an ABSENT kind on the wire, not a value any code should reach for
    /// when it has not decided what a session is.
    pub fn generic() -> Self {
        AgentKind::Generic
    }

    /// The agent's name as Farhelm shows it to people ("Claude", "Codex",
    /// "OMP", …), the one the session launcher and the documentation use, or
    /// `None` for [`AgentKind::Generic`], which names no particular agent.
    /// Grok names the offered choice. Use [`SessionLaunch::integration_display_name`] for
    /// a session label because the integration kind alone preserves no version.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn display_name(self) -> Option<&'static str> {
        match self {
            AgentKind::Claude => Some("Claude"),
            AgentKind::ClaudeDirect => Some(LaunchHarness::ClaudeDirect.display_name()),
            AgentKind::Codex => Some("Codex"),
            AgentKind::CodexDirect => Some(LaunchHarness::CodexDirect.display_name()),
            AgentKind::Goose => Some("Goose"),
            AgentKind::Pi => Some("Pi"),
            AgentKind::Omp => Some("OMP"),
            AgentKind::Grok => Some(LaunchHarness::GrokBuild.display_name()),
            AgentKind::Antigravity => Some("Antigravity"),
            AgentKind::AntigravityAcp => Some(LaunchHarness::AntigravityAcp.display_name()),
            AgentKind::Muse => Some("Muse"),
            AgentKind::Custom => Some("Custom agent"),
            AgentKind::Generic => None,
        }
    }

    /// When a session of this kind normally gets a conversation that Restart
    /// can resume. `None` covers kinds with no reporting and custom agents, which do not have a fixed reporting time.
    ///
    /// The single source of these facts for every place that explains a
    /// `not_captured` restart offer while the agent may still report: the
    /// app's Restart tooltip and Restart with reason, the supervisor's
    /// refusal, and the agent instructions (`AGENTS.md`,
    /// "Code rules"; the map in `farhelm-supervisor`'s
    /// `agent_kind` module lists this place). It states what normally
    /// happens. A known tracking skip has its own explanation. Without
    /// that evidence the app cannot tell a late report from one that
    /// Farhelm refused, so it invites feedback when Restart never comes.
    /// The timings come from each agent's reporter (see `agent_kind`'s
    /// per-kind modules and its reporter assets). Grok's timing applies
    /// to the unified choice. An old Grok session needs a separate
    /// compatibility decision before any timing can apply.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn restart_readiness(self) -> Option<RestartReadiness> {
        match self {
            // Its injected SessionStart hook fires when the process starts.
            AgentKind::Claude => Some(RestartReadiness::ShortlyAfterStart),
            // The ID supplied to the SDK at startup doesn't establish
            // that Claude has a conversation the user can resume.
            AgentKind::ClaudeDirect => Some(RestartReadiness::FirstPrompt),
            // Its MCP reporter extension reports as Goose loads it.
            AgentKind::Goose => Some(RestartReadiness::AtStart),
            // Terminal Codex and Muse fire SessionStart at first prompt submission. The app server
            // can name a thread earlier, before it has a turn worth resuming.
            AgentKind::Codex | AgentKind::CodexDirect | AgentKind::Muse => {
                Some(RestartReadiness::FirstPrompt)
            }
            // The first reply is the normal save point for Pi and OMP.
            // OMP can also save a new conversation immediately on /new.
            AgentKind::Pi | AgentKind::Omp => Some(RestartReadiness::FirstReply),
            // The protocol names the conversation when the session is created, before any prompt.
            AgentKind::AntigravityAcp => Some(RestartReadiness::AtStart),
            AgentKind::Grok => Some(RestartReadiness::GrokBuild),
            AgentKind::Antigravity => self
                .display_name()
                .map(RestartReadiness::FirstPromptWithHooks),
            // The custom agent's caller decides when to report.
            AgentKind::Custom | AgentKind::Generic => None,
        }
    }

    /// The kind's wire word (`claude`, `codex`, …, `generic`), matching its
    /// serde spelling.
    pub fn word(self) -> &'static str {
        match self {
            AgentKind::Claude => "claude",
            AgentKind::Codex => "codex",
            AgentKind::CodexDirect => "codex-direct",
            AgentKind::ClaudeDirect => "claude-direct",
            AgentKind::Goose => "goose",
            AgentKind::Pi => "pi",
            AgentKind::Omp => "omp",
            AgentKind::Grok => "grok",
            AgentKind::Antigravity => "antigravity",
            AgentKind::AntigravityAcp => "antigravity-acp",
            AgentKind::Muse => "muse",
            AgentKind::Custom => "custom",
            AgentKind::Generic => "generic",
        }
    }

    /// What a session of this kind's main surface streams to its viewer: a terminal's grid, or a directly
    /// integrated agent's structured events ([`crate::direct_agent`]).
    ///
    /// The one place the split between the two surfaces is decided, so a new agent kind gets its surface by
    /// answering here (R-HJEGZ). An attach must ask for this stream ([`ControlMsg::Attach::stream`]), the helm
    /// judges input by it, and the supervisor runs a session whose kind streams as a direct agent in an agent host
    /// rather than a terminal host. Shell tabs are always grids, whatever the session's kind.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn stream_kind(self) -> StreamKind {
        match self {
            AgentKind::ClaudeDirect | AgentKind::CodexDirect | AgentKind::AntigravityAcp => {
                StreamKind::DirectAgent
            }
            AgentKind::Claude
            | AgentKind::Codex
            | AgentKind::Goose
            | AgentKind::Pi
            | AgentKind::Omp
            | AgentKind::Grok
            | AgentKind::Antigravity
            | AgentKind::Muse
            | AgentKind::Custom
            | AgentKind::Generic => StreamKind::Grid,
        }
    }
}

/// What an attachment's data channel carries.
///
/// One enum for both questions that need it: which stream an `Attach` asks for and an `Attached` confirms, and which
/// stream a session's kind produces ([`AgentKind::stream_kind`]). Deliberately not a backend or protocol name: how the
/// supervisor runs the agent (a terminal host, an agent host, which protocol driver) is the supervisor's own business,
/// and nothing on the wire branches on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamKind {
    /// A terminal's grid stream ([`grid`]): binary rows and JSON controls out, `GridInput` in.
    Grid,
    /// A directly integrated agent's event stream ([`direct_agent`]): JSON `DirectAgentOutput` out,
    /// `DirectAgentInput` in. Experimental.
    DirectAgent,
}

impl StreamKind {
    /// The wire spelling (the serde `snake_case` name), for the terminal socket's `?stream=` query.
    pub const fn word(self) -> &'static str {
        match self {
            StreamKind::Grid => "grid",
            StreamKind::DirectAgent => "direct_agent",
        }
    }
}

/// A user Stop after the agent consumed its launch spec, or when that is unknown.
///
/// Stop is an annotation on `Exited`, never a distinct status. Writers and
/// compact status icons share the wording so an explicitly stopped session
/// remains distinguishable from an agent that exited on its own.
pub const STOP_ANNOTATION: &str = "stopped by user";

/// A user Stop before the session's program finished starting.
///
/// See R-V9P78 for the supervisor's evidence and R-VJNMX for mixed builds.
pub const STOP_BEFORE_START_ANNOTATION: &str = "stopped before it finished starting";

/// Match the earlier spelling in stored and remote rows (R-ZKTPS).
pub const LEGACY_STOP_BEFORE_START_ANNOTATION: &str = "stopped before the agent finished starting";

/// Which of a session's terminals an `Attach` targets (PLAN_M4.md item 1).
/// Before version 6 a session had exactly one terminal, so `Attach` named
/// none; the selector makes that implicit choice explicit without
/// breaking it — `#[default]` is `Agent`, and the field it lives on
/// (`ControlMsg::Attach::terminal`) is `#[serde(default)]`, so a request
/// that says nothing still means what every pre-M4 request meant.
///
/// Internally tagged (`kind`) rather than a bare string because `Tab`
/// carries the tab id — the same reason `SessionStatus` is tagged while
/// `ErrorKind` is not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TerminalSelector {
    /// The agent's own terminal, the one the supervisor holds for the
    /// session's agent: the terminal host the session's row names. The
    /// only terminal that existed before M4.
    #[default]
    Agent,
    /// A terminal tab by id. The id is the one `TabInfo::id` carries;
    /// naming a tab that no longer exists (closed, or erased by a reboot)
    /// is a `NotFound` error, not a silent fallback to the agent
    /// terminal — attaching the WRONG terminal quietly would be worse
    /// than failing.
    Tab { id: String },
}

/// The supervisor reports a tab's identity for as long as its shell survives (R-W8CDF).
/// The helm caches the last listing, so an id in a cached row doesn't establish
/// that the tab still exists. Keep decoding tolerant of the shell activity
/// field in older rows (R-W8FW7).
///
/// The tab's number is for display only. Use [`tab_numbers`] on the
/// creation-ordered list to name each tab, including ones whose numbers
/// the supervisor couldn't read (R-PEVNX).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabInfo {
    /// Supervisor-assigned opaque tab identity — MINTED per tab and kept
    /// with the tab's terminal (its terminal host and its launch record),
    /// deliberately never a name the terminal itself assigns, so it is
    /// unique across terminal lifetimes: a client holding a selector
    /// from before a reboot must get `NotFound`, never a recycled id that
    /// happens to name someone else's new tab. Clients echo it back
    /// (`TerminalSelector::Tab`, `ControlMsg::CloseTab`) and never parse
    /// it.
    pub id: String,
    /// The number kept by the terminal host (R-30NDZ). Older peers
    /// and cached rows omit it. Accept zero as absent for display so
    /// one bad number can't make the whole session list unreadable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
}

/// The numbers shown in the strip and used in notices, in list order
/// (R-PEVNX). Pass all the listed tabs of one session. An unreadable
/// tab can regain a number a newer tab has since claimed. The older
/// tab gets it back, so don't use these numbers to identify a tab.
pub fn tab_numbers(tabs: &[TabInfo]) -> Vec<u32> {
    // Reserve even the last tab's number before naming the first
    // unnumbered one. Zero marks the places still to fill.
    let mut reserved = std::collections::HashSet::with_capacity(tabs.len());
    let mut numbers: Vec<_> = tabs
        .iter()
        .map(|tab| {
            tab.number
                .filter(|&n| n != 0 && reserved.insert(n))
                .unwrap_or(0)
        })
        .collect();

    // Each missing number starts at its tab's one-based position.
    // Everything from the previous search's start through the number
    // it chose is taken, so we never need to scan that range again.
    // Neither the index nor the search can reach u32::MAX in a list
    // that fits in MAX_FRAME_LEN, even if a stored number is that high.
    let mut next = 1;
    for (index, number) in numbers.iter_mut().enumerate() {
        if *number == 0 {
            next = next.max(index as u32 + 1);
            while reserved.contains(&next) {
                next += 1;
            }
            *number = next;
            next += 1;
        }
    }
    numbers
}

/// Ceiling for one attachment-upload data frame's body (PLAN_M4.md item
/// 1). Uploads are chunked well below [`MAX_FRAME_LEN`] for the same
/// reason terminal output is — no bulk payload may monopolize the
/// framing layer. The 32 KiB cap matches OpenSSH's session-channel packet
/// size; larger frames bought little on remote hosts. With the helm's
/// four-frame bulk allowance it reduces bulk queued ahead of terminal
/// input from about 1 MiB to 128 KiB. That bounds queued payload, not
/// latency: bytes already in the pipe, ssh and TCP buffers remain in flight.
/// Rechunking is the PROTOCOL-FRAME SENDER's job,
/// independent of whatever boundaries the bytes arrived with: the helm
/// relay splits at this size no matter how its HTTP body stream chunked,
/// and any client speaking this protocol directly owes the same. The
/// window alone does not keep typing responsive — a whole window of
/// chunks sitting in the shared writer's FIFO would still delay input
/// frames behind megabytes of bulk — so a sender must also bound how
/// many upload frames it has ENQUEUED to the shared writer at once,
/// interleaving them with whatever else the connection carries; the
/// credit window bounds transit, the sender bounds queue occupancy.
/// An oversized chunk arriving anyway is a data frame with no `req_id`
/// to hang an `Error` on, so the receiver rejects it the
/// channel-correlated way: [`ControlMsg::UploadAborted`] on that
/// channel, temp cleaned — never an uncorrelated `Error` some other
/// upload might claim.
pub const UPLOAD_CHUNK_BYTES: usize = 32 * 1024;

/// Maximum bytes an upload sender may have in flight beyond the highest
/// cumulative [`ControlMsg::UploadAck`] it has seen (PLAN_M4.md item 1).
/// This is the upload direction's flow control — the analogue of the
/// terminal path's watermark pause/resume, shaped as a credit window
/// because the receiver (disk, or the helm→supervisor relay) is the slow
/// side here, not a rendering client. The initial credit is explicit so
/// no implementation pair can deadlock waiting for the other to move:
/// [`ControlMsg::UploadStarted`] itself grants the first window from a
/// cumulative baseline of zero — the sender may put `UPLOAD_WINDOW_BYTES`
/// on the wire before the first ack ever arrives. The window is what
/// keeps "no size cap in v1" honest: a large file costs time, never
/// memory, on every hop. It bounds ONE transfer; the bound on how many
/// transfers may run at once is `BeginUpload`'s admission decision (see
/// that variant's docs), not this constant.
pub const UPLOAD_WINDOW_BYTES: u64 = 4 * 1024 * 1024;

/// The `reason` an unsolicited [`ControlMsg::UploadAborted`] carries when
/// a transfer was given up on for lack of progress (PLAN_M4.md item 4's
/// per-hop progress timeout — R-H9Y9G's health-check requirement applied
/// to the paste path). Like [`DETACH_REASON_STALLED`], it is named here
/// because two independent emitters produce it — the supervisor (its
/// receiving hop stopped progressing) and the helm (the client→helm hop
/// stalled) — and their tests must match the identical string. Clients
/// render it inside their upload-failure surface verbatim, so it reads
/// as a bare cause: one line, user-legible, no leading "aborted:".
pub const UPLOAD_ABORT_REASON_STALLED: &str = "transfer stopped making progress (stalled)";

/// Settings an agent asks to remove from a saved template (R-WVMVV).
///
/// In [`launcher::TemplateFields`], omitting a setting leaves it alone on
/// edit and a null can itself be a value to store (reset to default).
/// Removal needs its own place on the edit request and has no place in
/// the stored template.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TemplateFieldClear {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub model: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub effort: bool,
    /// Custom flags go with the permission they belong to (R-2NW45).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub permissions: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub prompt: bool,
}

impl TemplateFieldClear {
    /// An edit can consist entirely of removals. Only the empty set
    /// can be omitted from the request.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A template write's optional edits to the fleet's shortcut bindings.
///
/// The bindings are deliberately outside [`launcher::TemplateFields`]:
/// templates can stack, while a shortcut names one saved template. `None`
/// means leave that binding alone; `Some(false)` or `Clear` removes the
/// named template's own binding after the helm verifies it owns one.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TemplateShortcutEdit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quick_launch: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<TemplateKeyEdit>,
}

impl TemplateShortcutEdit {
    /// Whether the request leaves both fleet bindings alone. Such writes
    /// retain the older template-only approval kind.
    pub fn is_empty(&self) -> bool {
        self.quick_launch.is_none() && self.key.is_none()
    }
}

/// Give a template one physical number key, or clear the key it owns.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TemplateKeyEdit {
    Set(String),
    Clear,
}

/// What an agent inside a session is asking the helm for
/// ([`ControlMsg::AgentRequest`]).
///
/// Internally tagged by `verb`, and every variant is a struct variant even
/// where it currently carries nothing, so that giving a verb an argument
/// later keeps the object shape on the wire. A field an older peer cannot
/// safely ignore still needs a protocol bump (R-BHMV9), as with template
/// field removals. Protocol 38 carries two discovery verbs, three lifecycle
/// verbs, and the two creating verbs; the profiles listing and profile
/// resolution for spawn went with profiles. The exact-version handshake
/// refuses older peers before they can interpret the now-required selectors
/// with their former defaults.
///
/// ## The two creating verbs, and why they take a host NAME
///
/// `Create` and `Clone` both carry `host: Option<String>`, naming a host by
/// the display NAME [`AgentHost::name`] reports. An ordinary `Clone` names a
/// host. A clone of an environment omits it and uses the source's recipe and
/// place. `Create` may leave placement to its templates, and a spawn never
/// names a host (protocol 40).
/// The listing also exposes the stable host ID so duplicate names remain
/// distinct, but acting commands accept names only and refuse ambiguity.
///
/// That widening is the point of routing creates through the helm at all.
/// A supervisor-local implementation could create on the asking session's
/// own host and nowhere else — it has no fleet, no host names, and no
/// route to another machine — so "create over there" is precisely the
/// capability this relay exists to add.
///
/// EVERY verb is answered by the helm, including questions about the
/// asking session's own host. One code path and one place for policy is
/// the reason; the cost is that "no helm is connected" is a real failure
/// rather than something the supervisor could quietly answer locally, and
/// that is the honest trade — a silent downgrade to local semantics would
/// give an agent a fleet view that is sometimes the fleet and sometimes
/// one machine, with nothing on the wire saying which.
///
/// The lifecycle verbs share one target shape: `session_id:
/// Option<String>`. The optional wire representation lets the authoritative
/// boundaries reject old requests with a correlated error; protocol 20
/// requires `Some(id)`, including for deliberate self-actions. A named id
/// may still select any session the helm knows, on any host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "verb", rename_all = "snake_case")]
pub enum AgentVerb {
    /// Every host the helm knows, so an agent can name one without
    /// guessing. See [`AgentHost`].
    Hosts {},
    /// Every session the helm knows across every host. See [`AgentSession`].
    ///
    /// "Every" up to the listing cap ([`LIST_SESSIONS_CAP`]), and the reply
    /// says when that cap was reached — see
    /// [`AgentReply::Sessions::truncated`]. There is no cursor here, as
    /// there is none anywhere in the session listing: an agent has no use
    /// for a page walk, and the honest shape when the fleet outgrows one
    /// answer is a filter on this verb rather than paging state.
    Sessions {},
    /// Built-in types and registered custom IDs that an agent can pass as `--agent`.
    /// The reply carries capabilities and display names, with executable commands omitted.
    Agents {},
    /// Every launch template the helm holds, by name, with the fields each
    /// sets. Answered with [`AgentReply::Templates`], which withholds the
    /// text of a command line or resume command (R-W5QJT: it shows only
    /// as set).
    Templates {},
    /// Ask to open an absolute web URL on the user's machine. Waits for the user's answer
    /// but takes no session mutation fence: a pending link must not hold lifecycle work.
    OpenUrl { url: String },
    /// Tell the user the asking session is blocked: `farhelm agent notify`. Always about the asking session itself, so
    /// it names no target and needs no approval card. The helm marks the session blocked, so the session list counts it
    /// as waiting until the user attends to it (`SessionRow::blocked`), and, when ntfy alerts and their blocked switch
    /// are on, sends an ntfy alert. Answered with [`AgentReply::Notified`].
    Notify {
        /// Why the session is blocked, in the agent's words: what is blocked and what it needs. The helm strips
        /// control and invisible formatting characters (R-7CNC8), and refuses an empty one or one longer than
        /// [`AGENT_NOTIFY_REASON_CAP`] characters.
        reason: String,
    },
    /// Change a session's title — R-6YE9T's rename verb, reached through
    /// the same routing and recording the REST `/rename` route uses.
    /// Answered with [`AgentReply::Session`], the session's freshly
    /// recomputed row.
    Rename {
        /// The exact target id. Acting on oneself requires naming it.
        session_id: Option<String>,
        /// The exact title observed during discovery. The owning supervisor
        /// compares it atomically with the write.
        expected_title: Option<String>,
        /// Forwarded to the supervisor VERBATIM, with the exact acceptance
        /// rule `RenameSession::title` documents (control characters
        /// refused, otherwise anything up to the field cap, including the
        /// empty string) — an agent gets no separate, looser rule.
        title: String,
    },
    /// Kill a session's agent process tree, leaving the session listed and
    /// its terminal viewable — R-B6ZV0's "stop". Answered with
    /// [`AgentReply::Stopped`], which carries nothing beyond success: unlike
    /// `Rename`, a stop's REST counterpart already replies with an
    /// empty object, so there is no fresher row to hand back.
    Stop {
        /// The exact target id, including for an intentional self action.
        session_id: Option<String>,
    },
    /// Type a literal follow-up into another live Claude or Codex session.
    /// The owning supervisor checks status, liveness and paste mode after
    /// approval. Busy agents queue it in their TUI; no Farhelm queue exists.
    /// Answered with [`AgentReply::Prompted`]. A retry sends the message again.
    Prompt {
        /// Required exact target id. Self-targets are refused at both relay hops.
        session_id: Option<String>,
        /// The initial-prompt validation rule applies, including its byte cap
        /// and legal empty string. ESC cannot terminate the enclosing paste.
        prompt: String,
    },
    /// Remove an explicitly named session and its state. Self-deletion is
    /// refused: the relay's requesting-session fence must outlive the reply.
    /// Answered with [`AgentReply::Deleted`], including checkout recovery advice.
    Delete {
        session_id: Option<String>,
        /// Consent to stop the agent and tabs. The helm still binds deletion
        /// to the liveness state actually shown on the approval card.
        stop_if_running: bool,
    },
    /// Start fresh in another session's folder, then remove that session.
    /// The source fixes the destination. See R-8885F and [`AgentReply::Replaced`].
    Replace {
        session_id: Option<String>,
        /// Same consent as [`AgentVerb::Delete`], including open tabs.
        stop_if_running: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        templates: Vec<String>,
        /// Title and prompt alone still copy the source launch. A template
        /// or other launch edit asks the helm to resolve a whole new launch.
        #[serde(default)]
        edits: crate::launcher::TemplateFields,
    },
    /// Relaunch one session through the owning supervisor's ordinary
    /// restart lifecycle, resuming its own conversation. The target must
    /// CURRENTLY offer [`RestartOffer::Resume`] (it revalidates rather than
    /// trusting the caller's discovery), and a live target is stopped only
    /// when the caller sends explicit consent. There is no mode: restart
    /// only ever resumes (protocol 37). Answered with
    /// [`AgentReply::Restarted`].
    Restart {
        /// The exact target id, including for an intentional self action.
        session_id: Option<String>,
        /// Permission to stop a target found working at handling time. False
        /// is a refusal for a working target, not a request to wait or
        /// retry. Waiting with confirmed background work counts as
        /// working. Waiting alone, idle and unknown don't.
        stop_if_running: bool,
    },
    /// Create a session — R-6YE9T's creation verb reached from inside a
    /// session, for `farhelm agent create` and for `farhelm spawn` with
    /// launch flags. Answered with [`AgentReply::Created`].
    ///
    /// The request is the launcher's edits rather than a launch: the named
    /// `templates` are applied first, in order, and `edits` (the command
    /// line's flags) after them as one more template, exactly as
    /// `farhelm_proto::launcher::apply_templates` applies them in the GUI.
    /// The HELM resolves the result, because it owns the templates and
    /// composes agent launches; nothing here is checked against a launch
    /// until then, and no remembered GUI default fills a field the
    /// templates and flags left empty (protocol 40).
    Create {
        /// The target host's display NAME. `None` when a template names the
        /// host, and always for a spawn, which targets the asking session's
        /// own host.
        host: Option<String>,
        /// Template names, applied in order before `edits`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        templates: Vec<String>,
        /// The flags, as the launcher fields they set: `--cwd` is the
        /// destination folder and `--title` the session's name.
        #[serde(default)]
        edits: crate::launcher::TemplateFields,
        /// Select an existing conversation for this start only. The launch and templates remain reusable.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        conversation: Option<String>,
        /// The create's idempotency key. The helm sends the target a digest
        /// of this request beside it (`CreateSession::request_fingerprint`),
        /// so a retry repeating the request returns the first attempt's
        /// session even after a template it names was edited. A keyed create
        /// that is not a spawn must name `host`.
        intent_key: Option<String>,
        /// The YOLO override an agent used to pass itself. The helm IGNORES it
        /// (R-HB607: there is no override an agent can
        /// pass) and the CLI no longer sends it; it stays on the wire only so a
        /// request carrying it still decodes and is judged by the agent rule
        /// rather than refused as malformed.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confirm_yolo: bool,
        /// Present for `farhelm spawn`: create on the asking session's own
        /// host. Such a request names no host and applies no template that
        /// sets one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spawn: Option<SpawnPlacement>,
    },
    /// Copy an explicitly named session, preserving its launch and title by
    /// default. An ordinary clone names the destination host. An environment
    /// clone uses the source's recipe and place. Both answer with
    /// [`AgentReply::Created`].
    ///
    /// AGENT RESOLUTION is the whole substance of this verb, and it has no
    /// silent fallback:
    ///
    /// - The source's stored launch is copied as stored and run on the
    ///   target; nothing is re-derived from its command line.
    Clone {
        /// The exact session to copy. It may be the asking session, but is
        /// never inferred from it.
        source_session_id: Option<String>,
        /// Display NAME of the ordinary target host. Omit this for an
        /// environment clone, whose source supplies the placement.
        host: Option<String>,
        /// Override the source's working directory. Absent copies it,
        /// which is what makes a same-host clone mean "another session on
        /// this project". Omit this for an environment clone too.
        cwd: Option<String>,
        /// Override the source's title. Absent copies it.
        title: Option<String>,
        /// See [`AgentVerb::Create::intent_key`].
        intent_key: Option<String>,
        /// Ignored by the helm; see [`AgentVerb::Create::confirm_yolo`].
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confirm_yolo: bool,
    },
    /// `farhelm agent create --recipe`: a session in a NEW disposable
    /// environment built from `recipe`, a Tensorlake sandbox or, with
    /// `container_host`, a container on the host of that display name
    /// (protocol 75). Answered with [`AgentReply::Created`].
    ///
    /// A verb of its own rather than a field on [`AgentVerb::Create`]: a
    /// helm that predates it must fail to decode the request, never ignore
    /// the placement and create an ordinary session instead. `templates` and
    /// `edits` are [`AgentVerb::Create`]'s, applied the same way; the recipe
    /// replaces any placement a template carries. There is no host and no
    /// idempotency key: the environment does not exist until the user allows
    /// the launch, so nothing could hold a key for a retry (R-KEW1Q).
    CreateEnvironment {
        recipe: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        container_host: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        templates: Vec<String>,
        #[serde(default)]
        edits: crate::launcher::TemplateFields,
    },
    /// `farhelm agent template create`: a new launch template named `name`
    /// setting `fields`, refused if one of that name exists (protocol 42).
    /// Answered with [`AgentReply::TemplateWritten`].
    ///
    /// `fields.host` is never set by the CLI; `host` names a host by the
    /// display name the hosts listing reports, and the helm writes that host's
    /// install identity into the template, as the GUI's editor does.
    TemplateCreate {
        name: String,
        #[serde(default)]
        fields: crate::launcher::TemplateFields,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        host: Option<String>,
        /// Optional quick-launch and number-key changes, separate from the
        /// template's fields because bindings live on fleet preferences.
        #[serde(default, skip_serializing_if = "TemplateShortcutEdit::is_empty")]
        shortcuts: TemplateShortcutEdit,
    },
    /// `farhelm agent template edit` patches an existing template (R-WVMVV).
    /// A whole replacement would risk losing command text the listing
    /// withholds (R-W5QJT). Answered with [`AgentReply::TemplateWritten`].
    TemplateEdit {
        name: String,
        #[serde(default)]
        fields: crate::launcher::TemplateFields,
        #[serde(default, skip_serializing_if = "TemplateFieldClear::is_empty")]
        clear: TemplateFieldClear,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        host: Option<String>,
        #[serde(default, skip_serializing_if = "TemplateShortcutEdit::is_empty")]
        shortcuts: TemplateShortcutEdit,
    },
    /// `farhelm agent template delete`. Answered with
    /// [`AgentReply::TemplateDeleted`].
    TemplateDelete { name: String },
    /// Ask the user to add an SSH host through the ordinary GUI dialog.
    /// HostAddAccepted means approved, not installed: discovery/setup may
    /// fail or be cancelled, and callers must check the hosts listing.
    HostAdd {
        destination: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alias: Option<String>,
        /// `--tailscale`: ask for the dialog's Tailscale host option, which
        /// reaches the host through the local Tailscale daemon instead of
        /// ordinary SSH resolution. It is a request, not a setting: the card
        /// shows it, the dialog starts with the option checked, and the user's
        /// final choice is what [`AgentReply::HostAddAccepted`] reports. The
        /// helm refuses a destination Tailscale mode cannot use before it
        /// raises a card. Added with `PROTOCOL_VERSION` 92, because an older
        /// helm would drop the field and add the host as ordinary SSH.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tailscale: bool,
    },
    /// `farhelm agent host edit`: change a host's alias, icon or color, and
    /// nothing else. Answered with [`AgentReply::HostEdited`].
    ///
    /// The three fields are the whole of what an agent may change about a
    /// host, by design rather than as a first cut: the host's permissions
    /// would let an agent grant itself more authority, and its destination
    /// would move the host's settings, permissions included, to a machine the
    /// agent chose (R-RFQ34). A field left `None` is
    /// left as it is. The helm always shows the change on a card that needs
    /// the user's own Allow, whatever the requesting host's "without asking"
    /// setting says ([`approvals::ApprovalAction::HostEdit`]).
    HostEdit {
        /// The host's display NAME, resolved exactly as
        /// [`Self::Create::host`] is.
        host: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alias: Option<HostAliasEdit>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<host_appearance::HostIcon>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<host_appearance::HostColor>,
    },
    /// `farhelm agent host remove`: forget a host exactly as the GUI's remove
    /// does. Answered with [`AgentReply::HostRemoved`].
    ///
    /// The helm refuses, without a card, this machine (which nothing can
    /// remove) and the asking session's own host (removing it would cut the
    /// connection the request is waiting on, the reason a session cannot
    /// delete itself). Every other removal needs the user's own Allow.
    HostRemove {
        /// The host's display NAME, resolved exactly as
        /// [`Self::Create::host`] is.
        host: String,
    },
}

/// Set a host's alias, or clear it so the host is named by its destination.
///
/// A separate tri-state rather than `Option<Option<String>>` so the wire
/// spells the intent: `{"set": "baz"}` or `"clear"`, never a `null` that a
/// decoder could confuse with "leave it alone". The helm applies the same
/// canonicalization the host settings dialog's alias route does (trimmed; a
/// value that trims to nothing clears).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HostAliasEdit {
    Set(String),
    Clear,
}

impl AgentVerb {
    /// Whether answering this verb changes state or delivers input at its target,
    /// as opposed to only describing the fleet.
    ///
    /// The single authority for a distinction three separate places have to
    /// agree on, and the reason it lives on the type rather than at each of
    /// them: the supervisor decides from it whether to hold the
    /// delete-fence (`agent_request_locks`) and whether a lost connection
    /// may be reported as a free retry; the helm decides from it whether a
    /// completed answer may still be withdrawn as "the connection was
    /// replaced". Both used to spell the same non-exhaustive `matches!`
    /// list independently, so a verb added to one and forgotten in the
    /// other would silently bypass whichever fence its author did not think
    /// of — a failure with no compile error and no test that could see it.
    ///
    /// The `match` is EXHAUSTIVE on purpose. A new variant does not compile
    /// until somebody says which side of this line it falls on, which is
    /// the whole point of centralizing it.
    pub fn is_mutating(&self) -> bool {
        match self {
            AgentVerb::Hosts {} | AgentVerb::Sessions {} | AgentVerb::Agents {} | AgentVerb::Templates {} | AgentVerb::OpenUrl { .. } => false,
            // Notify leaves a blocked mark and maybe a held alert behind, but it
            // must not take the session's change fence (R-QDESX): an agent is
            // often blocked on its own change still waiting for an approval
            // card, which holds that fence for minutes, and notify is how it
            // says so. A retry after a lost answer is safe to repeat: the
            // session is already marked, and at worst the alert goes out
            // twice. While the first one is still held, the repeat only keeps
            // its earlier due time (R-30P76). Being non-mutating also lets
            // the helm cancel the answer when its connection is withdrawn, so
            // the helm runs the mark and what follows from it on a task of its
            // own (R-S6GA7).
            AgentVerb::Notify { .. } => false,
            // The creating verbs sit on this side for a stronger reason
            // than the lifecycle four: what they leave behind is a session
            // that did not exist, running an agent process on some host. A
            // create whose answer is lost is the one outcome a caller can
            // neither observe nor safely repeat, so it must never be
            // reported as a free retry.
            AgentVerb::Rename { .. }
            | AgentVerb::Stop { .. }
            | AgentVerb::Prompt { .. }
            | AgentVerb::Delete { .. }
            | AgentVerb::Replace { .. }
            | AgentVerb::Restart { .. }
            | AgentVerb::Create { .. }
            | AgentVerb::Clone { .. }
            | AgentVerb::CreateEnvironment { .. }
            // A template write changes helm state that every later launch
            // from the template reads, so a lost answer is an unknown
            // outcome, not a free retry.
            | AgentVerb::TemplateCreate { .. }
            | AgentVerb::TemplateEdit { .. }
            | AgentVerb::TemplateDelete { .. }
            // Host changes affect the helm's registry, which every client
            // and every later agent request reads. Add accepts a client
            // continuation, so a lost answer is not proof that it never began.
            | AgentVerb::HostAdd { .. }
            | AgentVerb::HostEdit { .. }
            | AgentVerb::HostRemove { .. } => true,
        }
    }

    /// Advice to retain before moving a mutation onto the wire (R-66SF7).
    /// A non-mutation has no such advice, even if repeating it can open
    /// another browser tab or send another alert.
    pub fn mutation_unknown_remedy(&self) -> Option<&'static str> {
        if !self.is_mutating() {
            return None;
        }
        Some(if matches!(self, Self::Replace { .. }) {
            AGENT_REPLACE_UNKNOWN_REMEDY
        } else {
            AGENT_MUTATION_UNKNOWN_REMEDY
        })
    }

    /// Whether answering this verb may wait for the user's approval in the
    /// GUI (R-RS4TZ): every acting verb, and no
    /// listing.
    ///
    /// The relay's supervisor half reads it to give such a verb an answer
    /// budget of [`approvals::APPROVAL_WAIT`] beyond its ordinary one, so the
    /// helm's own expiry answer always arrives before the relay gives up. It
    /// is a separate question from [`Self::is_mutating`]: opening a link waits
    /// without holding a session change fence. One decides what a lost answer means, the other
    /// how long an answer can take, and a future mutation that never asks
    /// (or a question that does) must be able to answer them differently.
    ///
    /// Exhaustive for the reason `is_mutating` is.
    pub fn may_wait_for_user(&self) -> bool {
        match self {
            AgentVerb::Hosts {}
            | AgentVerb::Sessions {}
            | AgentVerb::Agents {}
            | AgentVerb::Templates {}
            // Asks nobody: the blocked mark and the alert are the whole answer.
            | AgentVerb::Notify { .. } => false,
            AgentVerb::Rename { .. }
            | AgentVerb::Stop { .. }
            | AgentVerb::Prompt { .. }
            | AgentVerb::Delete { .. }
            | AgentVerb::Replace { .. }
            | AgentVerb::Restart { .. }
            | AgentVerb::Create { .. }
            | AgentVerb::Clone { .. }
            | AgentVerb::CreateEnvironment { .. }
            | AgentVerb::TemplateCreate { .. }
            | AgentVerb::TemplateEdit { .. }
            | AgentVerb::TemplateDelete { .. }
            | AgentVerb::HostAdd { .. }
            | AgentVerb::HostEdit { .. }
            | AgentVerb::HostRemove { .. }
            | AgentVerb::OpenUrl { .. } => true,
        }
    }

    /// Whether answering this verb may also wait for a new disposable
    /// environment to be built and started after the user allows it
    /// (R-J2P84), which the relay covers with
    /// [`approvals::ENVIRONMENT_LAUNCH_WAIT`] on top of the approval wait.
    ///
    /// `Create` and `Clone` are included whatever they name: only the helm
    /// knows whether a template carries a recipe or a clone's source lives in
    /// an environment, so the relay cannot tell one that launches an
    /// environment from one that does not. The longer bound costs an ordinary
    /// create nothing, because the helm answers it as soon as it is done; it
    /// only moves the point where the relay would give up on a helm that
    /// never answers.
    ///
    /// Exhaustive for the reason `is_mutating` is.
    pub fn may_launch_environment(&self) -> bool {
        match self {
            AgentVerb::CreateEnvironment { .. }
            | AgentVerb::Create { .. }
            | AgentVerb::Clone { .. } => true,
            AgentVerb::Hosts {}
            | AgentVerb::Sessions {}
            | AgentVerb::Agents {}
            | AgentVerb::Templates {}
            | AgentVerb::OpenUrl { .. }
            | AgentVerb::Notify { .. }
            | AgentVerb::Rename { .. }
            | AgentVerb::Stop { .. }
            | AgentVerb::Prompt { .. }
            | AgentVerb::Delete { .. }
            | AgentVerb::Replace { .. }
            | AgentVerb::Restart { .. }
            | AgentVerb::TemplateCreate { .. }
            | AgentVerb::TemplateEdit { .. }
            | AgentVerb::TemplateDelete { .. }
            | AgentVerb::HostAdd { .. }
            | AgentVerb::HostEdit { .. }
            | AgentVerb::HostRemove { .. } => false,
        }
    }
}

/// Marks a create as `farhelm spawn`: it lands on the asking session's own
/// host (R-BE7NZ).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SpawnPlacement {
    /// `farhelm spawn --inherit-agent`: run the asking session's own stored
    /// launch rather than one resolved from templates and flags. The asking
    /// CLI sets this and nothing else; the launch itself is filled in by the
    /// session's supervisor ([`Self::inherited_launch`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inherit_agent: bool,
    /// The asking session's stored launch, which its supervisor reads from
    /// its own store and puts here as it relays an `inherit_agent` spawn up
    /// to the helm (protocol 41). The supervisor overwrites whatever the CLI
    /// sent, so the launch is the session's own; the helm believes it because
    /// a spawn only ever acts on the asking session's own host (R-KA084
    /// accepts that a compromised supervisor could misreport it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited_launch: Option<Box<SessionLaunch>>,
}

/// A choice in [`AgentReply::Agents`]. This projection carries the ID an agent can
/// pass as `--agent` and omits the configured executable for a custom registration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentListingEntry {
    /// The exact value to pass as `--agent`: a built-in type's wire word or a registered custom ID.
    pub id: String,
    pub kind: AgentListingKind,
    /// The name people see: the built-in product name, or the registration's own display name.
    pub display_name: String,
    /// Whether a launch can take a one-time `--conversation` selector. The
    /// running session's own readiness for Restart is reported separately.
    pub supports_named_conversation: bool,
    /// Whether a fresh launch can take an initial prompt.
    pub supports_initial_prompt: bool,
    /// Whether a launch can take `--model`.
    pub supports_model: bool,
    /// Whether a launch can take `--effort`.
    pub supports_effort: bool,
}

/// Where an agent ID comes from. Built-in IDs come from the release and custom IDs
/// come from the helm's registered integrations.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentListingKind {
    BuiltIn,
    Custom,
}

/// One launch template as an agent sees it: what [`AgentVerb::Templates`]
/// lists.
///
/// `fields` is the template as stored except for the two command texts,
/// which a listing never carries: a template's command line can be run by
/// every host the helm manages, and R-W5QJT lists it only as set. A command
/// or resume command the template sets shows up as the matching `sets_*`
/// flag instead; a resume command the template explicitly clears carries no
/// text and stays in `fields` as `null`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentTemplate {
    pub name: String,
    pub fields: crate::launcher::TemplateFields,
    pub sets_command: bool,
    pub sets_resume_command: bool,
    /// The display name of the host a template's `host` (an install
    /// identity) currently names, or `None` when it sets no host or no
    /// host here has that install.
    pub host_name: Option<String>,
    /// The ⚡ mark and number key are fleet bindings, not template fields.
    /// Both are always present in listing JSON, including `false` and `null`.
    #[serde(default)]
    pub quick_launch: bool,
    #[serde(default)]
    pub key: Option<String>,
}

impl AgentTemplate {
    /// Redact command text for an agent-facing listing or write reply.
    ///
    /// The caller fills in the current fleet shortcut bindings, which are
    /// stored separately from this template's fields.
    pub fn listed(template: &crate::launcher::LaunchTemplate, host_name: Option<String>) -> Self {
        let mut fields = template.fields.clone();
        let sets_command = fields.command.take().is_some();
        let sets_resume_command = matches!(fields.resume_command, Some(Some(_)));
        if sets_resume_command {
            fields.resume_command = None;
        }
        AgentTemplate {
            name: template.name.clone(),
            fields,
            sets_command,
            sets_resume_command,
            host_name,
            quick_launch: false,
            key: None,
        }
    }
}

/// The two ways an [`ControlMsg::AgentResponse`] can land.
///
/// A tagged outcome rather than "reply, or else a bare `ControlMsg::Error`"
/// because this message crosses two hops: the supervisor has refusals of
/// its own to report (no connected helm, a timed-out upcall) and the helm
/// has refusals of its own, and one shape carrying both means the CLI
/// decodes exactly one thing and renders `message` verbatim whoever wrote
/// it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "result", rename_all = "snake_case")]
#[allow(
    clippy::large_enum_variant,
    reason = "one value per answered request, taken apart on arrival; boxing would only add an allocation"
)]
pub enum AgentOutcome {
    Ok { reply: AgentReply },
    Err { kind: ErrorKind, message: String },
}

/// The answer to one [`AgentVerb`], tagged by `reply` so a decoder never
/// has to remember which question it asked.
///
/// The tag is redundant with the request for a well-behaved pair and is
/// carried anyway: the relay hands a response back by `req_id` alone, and a
/// reply whose shape disagreed with its question would otherwise be
/// undetectable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "reply", rename_all = "snake_case")]
pub enum AgentReply {
    /// The user opened or allowed the link, or the desktop's native opener returned success.
    /// The old web client could not tell whether its popup blocker accepted the new window.
    UrlOpened {},
    /// The helm recorded the asking session's [`AgentVerb::Notify`] and queued its alert, if one was due.
    Notified {},
    Hosts {
        hosts: Vec<AgentHost>,
        /// Host discovery is all-or-error; a partial catalog could make a
        /// duplicate name look safe to select.
        complete: bool,
        /// Helm-assigned entry UUID of the authenticated asking session.
        caller_host_id: String,
    },
    Sessions {
        sessions: Vec<AgentSession>,
        /// Helm-assigned entry UUID of the authenticated asking session.
        caller_host_id: String,
        /// True when the helm stopped short of the whole fleet, for either
        /// of two reasons: the row cap ([`LIST_SESSIONS_CAP`], the same one
        /// each supervisor applies to its own reply) was reached on some
        /// host or on the merge, or the agent path's own encoded-byte
        /// allowance was — this reply must fit one frame, rows carry
        /// unbounded caller text, and the helm stops projecting rows before
        /// the reply would exceed what a frame can carry (the 6 MiB budget
        /// in farhelm-helm's `agent_requests`). Both cuts mean the same
        /// thing to a reader: rows exist that this reply does not carry.
        ///
        /// On the wire rather than left implicit because the alternative is
        /// the one failure an agent cannot detect: a partial listing is
        /// shaped exactly like a complete one, so "that session does not
        /// exist" and "that session is past the cut" are the same answer.
        /// The verb promises the fleet; this is how it admits when it did
        /// not deliver it.
        truncated: bool,
    },
    /// Answers `Agents` in built-in order, followed by custom entries ordered by ID.
    Agents {
        agents: Vec<AgentListingEntry>,
        /// Helm-assigned entry UUID of the authenticated asking session.
        caller_host_id: String,
    },
    /// Answers `Templates`, in name order.
    Templates {
        templates: Vec<AgentTemplate>,
        /// Helm-assigned entry UUID of the authenticated asking session.
        caller_host_id: String,
    },
    /// Answers `Rename` with the one freshly recomputed session row.
    Session { session: AgentSession },
    /// Answers `Restart` with the session's post-relaunch row. This is a
    /// distinct tag from [`AgentReply::Session`] because a restart's
    /// acknowledged relaunch is not interchangeable with a rename or
    /// archive merely because all three project one row.
    Restarted { session: AgentSession },
    /// Answers `Stop`. Empty on purpose, matching the REST `/stop` route's
    /// own empty-object success body: a stop has nothing fresher to report
    /// than "it happened", and the session's `status` is whatever the next
    /// `sessions` listing observes rather than something this reply could
    /// know synchronously.
    Stopped {},
    /// Both the prompt paste and submit were confirmed delivered by the
    /// agent's terminal host. This does not acknowledge vendor processing or completion; retrying
    /// sends another prompt.
    Prompted {},
    /// A completed session deletion. Its notice (a checkout left behind, or
    /// a Podman container whose stop could not be confirmed) is part of the
    /// success and must be reported even though the session is gone.
    Deleted { outcome: SessionDeleteOutcome },
    /// Both halves succeeded. `session` is the replacement, `outcome`
    /// belongs to the old session. A create alone can't earn this tag.
    Replaced {
        session: AgentSession,
        outcome: SessionDeleteOutcome,
    },
    /// Answers `Create` and `Clone`: the session that now exists, in the
    /// same [`AgentSession`] shape a listing would show it in.
    ///
    /// A DISTINCT tag from [`AgentReply::Session`] even though the payload
    /// is identical, because the two answer different questions and the tag
    /// is the only thing a caller can check. `Session` means "the row you
    /// asked me to change, as it is now"; this means "the row your creating
    /// verb succeeded with". A CLI that printed the id of a session it had
    /// merely renamed under `create` — the confusion one shared tag invites
    /// — would hand an agent a target it never made and might then go on to
    /// stop.
    ///
    /// It does NOT prove the row was absent a moment ago. A create carrying
    /// an `intent_key` that the target has already served replays the
    /// original outcome by design — that is the whole point of the key —
    /// and the replayed session arrives under this tag, correctly: the
    /// caller's verb succeeded, and the session it names is the one that
    /// verb produced. Callers must therefore read this as "the creating
    /// verb's result", never as "brand new". The helm draws the one
    /// distinction that actually matters from it: a `Clone` whose result is
    /// the ASKING session is refused rather than reported, because a caller
    /// handed its own id under this tag would act on it as a copy.
    ///
    /// `current` on this row is expected to be false, since a created
    /// session is not the asking one — but it is a PROJECTION of the
    /// listing's own rule rather than a constant, and the replay case above
    /// is exactly where it could come back true. That is the reason it is
    /// carried rather than special-cased away: a reply that dropped fields
    /// would be a second, nearly-identical shape to keep true.
    Created { session: AgentSession },
    /// A template write's result: the template as stored, in the listing's
    /// form (command text withheld, as [`AgentTemplate::listed`] makes it).
    // Template fields grow independently of most replies. Keep their owned
    // payload behind one pointer so adding a template choice does not enlarge
    // every agent response, including refusals. Serde keeps the same wire shape.
    TemplateWritten { template: Box<AgentTemplate> },
    /// A template delete's confirmation, carrying nothing beyond success.
    TemplateDeleted {},
    /// The user approved this edited destination and Tailscale choice.
    /// Installation is not promised; the answering GUI continues the
    /// ordinary add flow.
    ///
    /// Both fields are the user's answer, not an echo of the request: the
    /// user can edit the destination and toggle Tailscale before clicking
    /// Add, so the caller learns here what the approved add (and its first
    /// probe) uses. If setup is then refused and the user changes the
    /// reopened dialog, that later Add is an ordinary one the agent is not
    /// told about; `farhelm agent hosts` shows what was added.
    HostAddAccepted {
        destination: String,
        tailscale: bool,
    },
    /// Answers `HostEdit` with the host as the listing now shows it, so the
    /// caller learns the display name an alias change gave it.
    HostEdited { host: AgentHost },
    /// A host removal's confirmation, carrying nothing beyond success.
    HostRemoved {},
}

/// What a supervisor tells a management request it refuses because every
/// one of its management slots is taken (see [`ErrorKind::Unavailable`]).
///
/// Admission refuses the request before it changes anything, so trying
/// again when a management slot is free is safe.
pub const HOST_BUSY_REFUSAL: &str =
    "this host is busy with other session operations; try again in a moment";

/// The recovery sentence every relay-produced [`ErrorKind::Unavailable`]
/// ends with.
///
/// One constant across two crates because R-0GZCQ requires concrete
/// failures to carry a remedy, and every way the relay can end in
/// `Unavailable` has the SAME remedy: the owning helm has no working
/// connection to this host right now, and getting Farhelm running and
/// connected to the host is what gives it one. Spelled once so the four
/// sites that produce such a refusal (no helm connected, connection already
/// closed, closing before enqueue, lost after acceptance) cannot drift into
/// three different half-answers.
///
/// It says "open Farhelm and check that this host is connected" rather than
/// naming one cause, because the supervisor cannot tell them apart: Farhelm
/// being closed and Farhelm running but unable to reach this host look the
/// same from here. Until protocol 73 it said to open the session in the UI,
/// which was the remedy for the old attachment-based routing and is wrong
/// now that what is on screen does not matter.
pub const AGENT_UNAVAILABLE_REMEDY: &str =
    "open Farhelm and check that this host is connected, then try again";

/// Default advice for a lost mutation reply. Use
/// [`AgentVerb::mutation_unknown_remedy`] when the request may be a Replace.
///
/// Deliberately different advice from [`AGENT_UNAVAILABLE_REMEDY`], because
/// the situation is the opposite one. That remedy is "nothing happened,
/// make the helm reachable and send it again"; this one covers the ending
/// where the verb may ALREADY have taken effect on its target and only the
/// answer was lost. Telling such a caller to try again would be advice to
/// repeat a mutation it cannot know it did not already perform — re-stopping
/// a session someone has since restarted, or re-renaming one a user has
/// since retitled. So the action offered is to LOOK first, which is the only
/// step that is safe whichever way the ambiguity resolved.
///
/// The creating verbs are the sharpest case, and the reason this sentence
/// says "the change" rather than naming a lifecycle action: a lost
/// `Create`/`Clone` answer may have left a session RUNNING on some host
/// whose id the asking process was never told, so a blind retry is how one
/// ask becomes two live sessions. An `intent_key` is what makes that retry
/// safe; a caller that sent none has only the listing to look at.
///
/// Spelled once, in the same crate as the outcome kind it accompanies, for
/// the same reason its sibling is: the sites that produce this ending sit
/// in three crates — the supervisor's relay on the near hop, the helm's
/// classifier on the far one, and the agent CLI for everything that goes
/// wrong after its own write — and must not drift into different
/// half-answers.
pub const AGENT_MUTATION_UNKNOWN_REMEDY: &str = "check the session's current state before retrying, since the change may already have taken \
     effect";

/// The same refusal whether the relay recognized a bare self target or
/// the helm resolved a full ID (R-568QD).
pub const AGENT_REPLACE_SELF_REFUSAL: &str = "A session cannot replace itself. Ask the user to replace it in the app or run \
     `farhelm agent replace` from another session.";

/// Advice for a lost or unconfirmed `farhelm agent replace` reply (R-66SF7, R-YMJV2).
///
/// The old session can look unchanged even after a replacement started, `farhelm agent sessions`
/// reads the helm's latest cached listing, and a failed launch can also leave a second session
/// behind. Only seeing the old session gone and a replacement listed in its resolved folder proves
/// the replacement finished; anything else must stop the batch and ask the user rather than
/// retrying Replace or deleting the original.
pub const AGENT_REPLACE_UNKNOWN_REMEDY: &str = "check `farhelm agent sessions` for a replacement in the same folder. \
     Look for the new title if you or a template changed it. \
     The new session's folder is listed by its real path, which differs if the old path goes through a symlink. \
     If the old session is gone and a replacement is listed there, the replacement finished. \
     Otherwise stop, tell the user what is listed, and do not replace other sessions, retry replace, or delete the old session on your own.";

/// One host, as an agent sees it.
///
/// Deliberately a NARROWER projection than the helm's own `HostView`: an
/// agent needs a name it can pass back as a target, enough state to know
/// whether passing it is worth trying, and which host it is itself sitting
/// on. Registry ids join host and session discovery without relying on
/// unique display names. Destinations, install identities and incarnations
/// remain private to the helm; discovery is not a way to retarget a host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentHost {
    /// Canonical helm-assigned entry UUID. It is discovery context, while
    /// `name` remains the accepted destination selector.
    pub id: String,
    /// The registry display name an agent can pass back as a host selector (R-93YW1).
    pub name: String,
    /// The registry host kind, including the environment provider where applicable.
    pub kind: String,
    /// The helm's own stable phase word for this host (`connected`,
    /// `unreachable-reprobing`, `version-skew`, …). It matches the diagnostic
    /// log. The UI and operation refusals describe the state in prose.
    pub state: String,
    /// True for the host the ASKING session runs on. Computed by the helm
    /// from the connection the upcall arrived on, which is by construction
    /// that host's connection.
    pub current: bool,
    /// True for an SSH host the helm reaches through the local Tailscale
    /// daemon (the Add host dialog's Tailscale host option), false for every
    /// other host. It lets an agent check that a `host add --tailscale` it
    /// asked for was added that way. It says how the helm connects, not
    /// where: the destination itself stays private, as above.
    pub tailscale: bool,
}

/// The same session details go to agents in listings and mutation replies.
///
/// An agent deciding whether to restart or replace a session can see the
/// restart offer and recorded launch choices. Commands, resume templates,
/// conversation locators, wrapper words and custom permission flags stay
/// out of the row, as do timestamps and tabs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentSession {
    /// From the same listing as the launch. Absent for the first agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_instance: Option<String>,
    /// Full entry-UUID-prefixed reference supplied by the helm. The typed
    /// supervisor relay carries it unchanged; authentication remains bare.
    pub id: String,
    /// Entry UUID from the same snapshot or mutation claim as this row.
    /// Unlike the display name, it distinguishes hosts whose names coincide.
    /// A stale mutation reply retains the claimed id without claiming that
    /// the registry still points at the same supervisor incarnation.
    pub host_id: String,
    /// The host's display name, matching [`AgentHost::name`]. Join discovery
    /// rows using `host_id`; names need not be unique.
    ///
    /// `None` means the helm had no name it could VOUCH for, which is a
    /// different statement from a host whose name happens to be short or
    /// odd. This can happen on any mutation that returns a row. The row's
    /// host is pinned to the connection the mutation actually routed
    /// through, and a retarget, adoption or removal in the window between
    /// the mutation and its projection leaves that connection no longer
    /// current — so there is a session to report but no name that describes
    /// the machine it was acted on (or, for a create, started on). An empty string was the previous encoding and could not be
    /// told apart from a real value; the option makes the absence explicit
    /// on the wire. `stale` is always set alongside it, and says why.
    ///
    /// Widening this field was a BREAKING wire change made inside protocol
    /// 13 rather than by bumping it, and that is allowed exactly once, for
    /// the reason `spec-lore/crates/farhelm-proto/HISTORY.md` records: 13 has not
    /// shipped, so no released build speaks it and no decoder exists that
    /// this can break. A decoder built earlier in 13's own development
    /// refuses `host: null` outright — this is not additive under the
    /// running "optional field with a decode default" rule, and nothing
    /// about it should be read as precedent. Once 13 ships, the same edit
    /// needs a version of its own.
    pub host: Option<String>,
    pub title: String,
    pub cwd: String,
    /// The selected or declared agent type's wire word, falling back to
    /// the recorded integration kind. Custom agents, undeclared commands
    /// and legacy rows with no integration all read `custom`.
    /// Only an explicit unified Grok selection or declaration yields `grok-build`.
    /// A Grok kind on its own retains the old `grok` label.
    ///
    /// Nothing derived from the invocation ever appears here, and that is
    /// the field's whole contract rather than an economy of space. Users put
    /// credentials in command lines (the repo warns against it and it
    /// happens anyway), and this listing is fleet-wide: any process holding
    /// ANY attached session's credential can read every row, and an agent
    /// will quote what it read into a model's context. One session's
    /// `--token abc123`, or a leading `API_KEY=… claude`, must not become
    /// another session's transcript. Taking even the program's basename was
    /// not safe: a leading environment assignment IS the first word. A
    /// caller that needs the real command line has the helm's own APIs,
    /// which are not reached by a session credential.
    pub agent: String,
    /// Saved launch choices can differ from the session's live settings.
    /// Command, legacy and disputed launches omit this field. So does an
    /// older helm, and an older supervisor or CLI drops it on decode.
    /// Absence tells the caller nothing about the session's settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch: Option<AgentSessionLaunch>,
    /// The status word the UI shows (`running`, `waiting`, `idle`,
    /// `exited`, `interrupted`, `error`), or empty for a session nothing
    /// has classified yet — `SessionStatus::Unknown` is plumbing that must
    /// never render (see that variant's docs), and an empty string is this
    /// wire's way of saying the same "no verdict" rather than inventing a
    /// further word for it.
    pub status: String,
    /// True for the asking session itself — matched on host AND session id,
    /// never on the id alone (see [`AgentHost::current`] for who computes
    /// this and how).
    pub current: bool,
    /// The currently advertised non-secret restart capability: `resume`
    /// when a restart is possible, otherwise the reason it is not. It names
    /// neither the command nor the captured conversation that would
    /// implement a resume; the target still revalidates the offer
    /// immediately before it mutates anything.
    pub restart_offer: RestartOffer,
    /// True when this row is last-known knowledge rather than a live
    /// report — the host it belongs to is not currently connected.
    ///
    /// R-MYHGM requires retained rows from unreachable hosts to stay listed
    /// and be clearly marked, and without this flag `status` reads the
    /// same whether the helm watched a session go idle a second ago or
    /// cached that word before the host vanished overnight.
    pub stale: bool,
}

/// The part of a recorded agent or shell launch that other sessions can read.
///
/// `LaunchSelection` carries private arguments and rejects unknown fields.
/// A relay must be able to pass on the words it knows even when a newer
/// helm adds another setting.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentSessionLaunch {
    /// Agent type in CLI spelling, including retired types and `custom`.
    pub agent: String,
    /// A custom agent's ID can itself be a built-in agent's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /// Shells have none. On an agent, a missing or unsupported stored mode
    /// is omitted (see R-Q190K for classification). `custom` says only
    /// that flags were set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<String>,
    /// True if the launch has a wrapper. Omit false on the wire and
    /// never include the wrapper's words.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wrapper: bool,
}

/// Which vendor adapter produced a conversation report.
///
/// Reports do not travel over this protocol: a hook drops them as files
/// for its supervisor (see `farhelm_supervisor::hook_report`), and this enum
/// lives here because both sides of that file name the vendor with it. It
/// names the private entry point the report came through — the injected
/// hook command, the Goose helper, or the shipped asset — so the supervisor
/// can reject a report addressed to a session of another kind before
/// spending any vendor I/O on it. It is an adapter identifier,
/// not a secret and not an ownership proof: a shell child can copy argv
/// as easily as it inherits environment, so admission still requires the
/// per-kind foreground-runtime and root-conversation proofs. There is
/// deliberately no `Generic` or `Unknown` variant: generic sessions
/// accept no reports at all, and an untagged report is refused rather
/// than inferred.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReportVendor {
    /// Anthropic's Claude Code CLI, via the injected `--settings` hook.
    Claude,
    /// OpenAI's Codex CLI, via the injected hooks-config entry.
    Codex,
    /// The Goose agent, via the persisted credential-free MCP reporter
    /// (`internal goose-hook` supplies this value internally; it is never
    /// a flag on a stored command).
    Goose,
    /// The Pi coding agent, via the shipped extension asset.
    Pi,
    /// Oh-my-pi, via the shipped extension asset.
    Omp,
    /// xAI's Grok Build CLI, via lifecycle hooks Farhelm installs on opt-in or the user installed by hand.
    Grok,
    /// Antigravity CLI's SessionStart and Stop hooks, installed by Farhelm on opt-in or by hand.
    Antigravity,
    /// Muse Code, via the per-launch JSON hooks override.
    Muse,
    /// User integrations call the public custom-agent reporter with a literal conversation ID.
    Custom,
}

/// The source of a bulk Replace and the consent the marked row supplied.
///
/// An agent's exit can reach the list before its first conversation report.
/// Only the owning supervisor can drain that report and recheck the offer
/// before admitting the create. The later delete rechecks the offer and
/// enforces the original guard against what's still alive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkReplace {
    /// Bare id on the supervisor receiving both requests.
    pub session_id: String,
    /// Creation requires the live source to yield the same guard as the
    /// marked row. The later Delete carries this same guard (R-M429Y).
    pub guard: DeleteGuard,
}

/// Carry the same source conditions through both halves of an agent's
/// Replace (R-0RPAD). Nothing reserves the source between the two calls.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentReplace {
    /// Bare id on the supervisor receiving both requests.
    pub session_id: String,
    /// The same consent the helm will send on the source Delete. Passing
    /// the check here reserves nothing for that later request.
    pub guard: DeleteGuard,
    /// For a copy, compare the saved launch before applying the host's
    /// current folder trust. The new launch can differ for that reason
    /// alone. A fresh launch has no such dependency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_launch: Option<Box<SessionLaunch>>,
}

/// A direct Error can outlive its agent. Only the supervisor can identify
/// the actual launch, which may predate the row's current generation after
/// a failed Restart. Clients carry its opaque answer back unchanged.
///
/// On a request, `None` requests no run check (R-399SH). An action bound
/// to a direct Error missing its evidence sends `Some(Unknown)` instead,
/// so a lost identity can never turn into permission to stop any run.
///
/// The same identity names the run every direct-agent snapshot shows
/// (`DirectAgentSnapshot::run`, protocol 105), failed or not, so a viewer
/// can tell a reattachment from a replacement. Either way only
/// [`FailedRun::check`]'s positive match counts as the same run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum FailedRun {
    Unknown,
    Id([u8; 16]),
}

impl FailedRun {
    /// Only a positive match authorizes teardown. A direct Error without
    /// evidence yields `Some(Unknown)` even if it looks identical on both
    /// reads. A current `None` means the session no longer shows that Error.
    pub fn check(self, current: Option<Self>) -> Result<(), &'static str> {
        match (self, current) {
            (Self::Unknown, _) | (_, Some(Self::Unknown)) => {
                Err("Farhelm can't identify the failed agent run")
            }
            (Self::Id(shown), Some(Self::Id(now))) if shown == now => Ok(()),
            _ => Err("this session may have a different agent run"),
        }
    }
}

/// Use the same scalar in Delete's query string and in JSON. A fixed
/// lowercase alphabet also keeps arbitrary host text out of the query.
impl std::fmt::Display for FailedRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown => f.write_str("unknown"),
            Self::Id(bytes) => write!(f, "{:032x}", u128::from_be_bytes(*bytes)),
        }
    }
}

impl Serialize for FailedRun {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl TryFrom<String> for FailedRun {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value == "unknown" {
            return Ok(Self::Unknown);
        }
        if value.len() == 32
            && value
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            && let Ok(id) = u128::from_str_radix(&value, 16)
        {
            return Ok(Self::Id(id.to_be_bytes()));
        }
        Err("expected a failed run identifier or unknown")
    }
}

/// A Stop card can lack target details (R-CPAAY). An absent agent ID
/// on a known target means something else, the session's first agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentTarget {
    Unchecked,
    Exact(Option<String>),
}

/// Only a single-session request from the app can name a conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplaceSource {
    App,
    Bulk,
    Agent,
}

/// Which known states the caller agreed to stop. Even Always leaves
/// an unknown state to the separate answer in `allow_unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplaceConsent {
    Ended,
    Idle,
    Always,
}

/// Guard the old agent independently of what to launch in its place.
/// Restart can change the launch number alone. A restored backup can
/// put a different agent at the same number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplaceAgentRequest {
    pub session_id: String,
    pub expected_generation: i64,
    pub expected_agent_instance: Option<String>,
    pub expected_launch: SessionLaunch,
    /// None reuses the saved settings, subject to Create's checks.
    pub launch: Option<SessionLaunch>,
    pub named_start: Option<NamedConversationStart>,
    pub goal_consent: Option<ResumeGoalConsent>,
    pub prompt: Option<String>,
    pub synthetic_prompt: bool,
    pub title: Option<String>,
    pub extra_instructions: Option<String>,
    pub setup_persistent_hooks: bool,
    pub consent: ReplaceConsent,
    pub allow_unknown: bool,
    pub failed_run: Option<FailedRun>,
    /// The real path on the approval card, required for an agent request.
    pub approved_cwd: Option<String>,
    pub source: ReplaceSource,
}

/// How far Replace got. A missing reply proves none of these outcomes.
/// Keep recovery decisions independent of the wording of the error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum ReplaceOutcome {
    /// The new agent started and the record was saved. The listing
    /// may already show it exited. A later failure becomes a notice.
    Started {
        session: Box<SessionInfo>,
        notice: Option<String>,
    },
    /// The session's agent wasn't stopped. A leftover may have been.
    Refused {
        kind: ErrorKind,
        message: String,
        needs_unknown_consent: bool,
    },
    /// The old agent might still be running. No new agent started.
    StopUnclear { message: String },
    /// The old agent stopped, but the replacement never got started.
    Stopped {
        message: String,
        deleted: bool,
        restart_offered: bool,
    },
    /// Undo recovered the old record after the new launch failed.
    Restored {
        message: String,
        restart_offered: bool,
    },
    /// The new launch failed and undo couldn't recover the old record.
    NotRestored { message: String, deleted: bool },
    /// The old agent stopped. The new one might have started.
    Unclear { message: String, deleted: bool },
    /// The new agent started but saving that fact failed.
    RunningUnsaved { message: String },
    /// Even the fate of the old agent is unknown.
    TaskFailed { message: String },
}

/// What the supervisor must establish before deleting a session (R-9BG71).
///
/// Permission to stop the agent and permission to close terminal tabs are
/// independent. The client takes both from the question the user answered,
/// or the row they acted on when confirmations were skipped (R-MSEN9).
/// An explicit warning about all tabs covers even a tab opened after the
/// warning (R-7KJS4). A warning about the agent alone covers no tabs.
///
/// Replace carries the same guard through creation to the source Delete.
/// Recomputing it then could authorize ending something the user never saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeleteGuard {
    /// Delete whatever is alive. Skipping an unreadable launch record
    /// still takes separate consent on the Delete request (R-BE18C).
    Unconditional,
    /// Require proof the agent ended. Close any tabs.
    AgentEnded,
    /// Require proof no tabs are open. The agent may still be running.
    NoTabs,
    /// Require proof the agent ended and no tabs are open.
    NothingAlive,
    /// The user saw a failed direct agent which may still run. Permission
    /// to stop it covers only this launch, independently of the tabs.
    FailedRun {
        run: FailedRun,
        refuse_if_tabs_open: bool,
    },
}

impl DeleteGuard {
    /// The ordinary GUI row authorizes stopping the main program unless
    /// it showed an ended agent, and closing tabs only if it showed tabs.
    /// A direct Error limits that permission to the failed run shown.
    /// A batch checks this same choice against the source again even when
    /// the queued row has left the list.
    pub fn for_session(info: &SessionInfo) -> Self {
        if let Some(run) = info.failed_run_guard() {
            return Self::FailedRun {
                run,
                refuse_if_tabs_open: info.tabs.is_empty(),
            };
        }
        Self::from_flags(false, info.agent_known_ended(), info.tabs.is_empty())
    }

    /// The run to check on both sides of a Replace, including when the
    /// source showed tabs and no other check is needed.
    pub fn failed_run(self) -> Option<FailedRun> {
        match self {
            Self::FailedRun { run, .. } => Some(run),
            Self::Unconditional | Self::AgentEnded | Self::NoTabs | Self::NothingAlive => None,
        }
    }

    /// Whether the user was warned about the session's open tabs, so that
    /// this consent covers closing every one of them, a tab that has
    /// stopped answering included (R-9BG71).
    ///
    /// A guard that allows no tabs carries no such consent: the screen
    /// showed none, so there was nothing to warn about. Nor does
    /// [`Self::Unconditional`], which describes no screen at all; whoever
    /// handles it ends the tabs without asking this.
    pub fn warned_about_tabs(self) -> bool {
        match self {
            Self::AgentEnded => true,
            Self::FailedRun {
                refuse_if_tabs_open,
                ..
            } => !refuse_if_tabs_open,
            Self::Unconditional | Self::NoTabs | Self::NothingAlive => false,
        }
    }

    /// Refuse an already stale Replace before creating another session.
    /// The supervisor must still check the source again at deletion.
    /// Checked against the source's raw failed run
    /// ([`SessionInfo::failed_run`]), so the run the user saw still matches
    /// after it has ended.
    pub fn failed_run_refusal(self, source: &SessionInfo) -> Option<&'static str> {
        self.failed_run()?
            .check(source.failed_run())
            .is_err()
            .then_some("Farhelm can't confirm this is the same failed run. Check the session and try again.")
    }

    /// Whether a guard drawn from an earlier listing of `source` still
    /// describes it: the guard [`Self::for_session`] would draw now, or a
    /// `FailedRun` guard whose run has since ended with the same tabs shown.
    ///
    /// The second case is the consent the user gave, now asking less: it
    /// covered stopping that run, which has ended, so no more is stopped than
    /// agreed. Refusing it would turn a run ending on its own into a spurious
    /// "something changed" for an in-flight Replace. The caller must have
    /// checked the run itself ([`Self::failed_run_refusal`]); this compares
    /// only what the guard asks of the agent and the tabs.
    ///
    /// This covers a guard already sent. The desktop app's bulk queue is
    /// stricter before it sends: a queued row whose listing changes from
    /// "may still be running" to "has ended" counts as changed and asks
    /// again, since a change of whether the agent is shown ended requires
    /// a fresh bulk answer (R-5939G).
    pub fn still_describes(self, source: &SessionInfo) -> bool {
        let current = Self::for_session(source);
        current == self
            || matches!(self, Self::FailedRun { refuse_if_tabs_open, .. }
                if source.agent_known_ended()
                    && current == Self::from_flags(false, true, refuse_if_tabs_open))
    }

    /// Combine the liveness flags in the Delete query or Replace body
    /// when the action has no failed-run condition.
    /// Asking separately for an ended agent and no tabs is equivalent to
    /// asking for nothing alive.
    pub fn from_flags(
        only_if_nothing_alive: bool,
        only_if_agent_ended: bool,
        refuse_if_tabs_open: bool,
    ) -> Self {
        if only_if_nothing_alive {
            return Self::NothingAlive;
        }
        match (only_if_agent_ended, refuse_if_tabs_open) {
            (true, true) => Self::NothingAlive,
            (true, false) => Self::AgentEnded,
            (false, true) => Self::NoTabs,
            (false, false) => Self::Unconditional,
        }
    }

    /// The HTTP flag that asks for both checks at once.
    pub fn only_if_nothing_alive(self) -> bool {
        self == Self::NothingAlive
    }

    /// The HTTP flag for just the agent check.
    pub fn only_if_agent_ended(self) -> bool {
        self == Self::AgentEnded
    }

    /// The separate tab flag still applies when the user saw a failed run.
    pub fn refuse_if_tabs_open(self) -> bool {
        matches!(
            self,
            Self::NoTabs
                | Self::FailedRun {
                    refuse_if_tabs_open: true,
                    ..
                }
        )
    }
}

/// The scope selects which cached copies the supervisor may remove.
/// See R-B9MTB for the exception for old nested checkouts.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckoutCacheClearScope {
    ReadyCheckoutsOnly,
    All,
}

/// The counts can overlap. Do not sum them to infer a repository total (R-FQSWW).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckoutCacheClearResult {
    pub cleared_repos: u32,
    pub skipped_busy: u32,
    pub failures: u32,
    pub first_error: Option<String>,
}

impl CheckoutCacheClearResult {
    /// Keep even a worst-case JSON-escaped failure well inside one frame.
    /// The supervisor applies this before replying and the helm repeats it
    /// before forwarding untrusted host text to the window.
    pub fn cap_first_error(&mut self) {
        if let Some(error) = &mut self.first_error {
            error.truncate(error.floor_char_boundary(4096));
        }
    }
}

/// One recorded archive on the answering supervisor's host. Retained removal
/// records remain visible even when their files cannot currently be verified.
/// Paths are recovery information, never client-supplied deletion authority.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedCheckout {
    pub id: String,
    /// Display name without the host's private removal-journal prefix. The
    /// recorded path still names the retained folder, not this display name.
    pub name: String,
    pub repository: String,
    pub path: String,
    /// UTC seconds from the recorded archive name; malformed historical names
    /// have no time rather than a guessed filesystem timestamp.
    pub archived_at: Option<i64>,
    /// Allocated disk bytes, including directory and symlink blocks. Unknown
    /// means not requested, inaccessible, or the measurement budget expired.
    pub bytes: Option<u64>,
    /// Queued or active removal, including an unsettled listing snapshot whose
    /// next read must observe completion. Older supervisors omit this field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removing: bool,
    /// The last failed attempt in this supervisor process. Retrying clears it
    /// while work runs; clients may retain their unresolved notice meanwhile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stuck: Option<CheckoutTrashStuck>,
}

/// A failed or unavailable removal observed this supervisor run, never durable
/// state. A later attempt updates it without changing the checkout's identity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckoutTrashStuck {
    pub reason: String,
    /// UTC seconds when the failure was observed, rather than archive time.
    pub at: i64,
}

/// A checkout's preservation or incomplete cleanup, with its recovery path.
/// Deletion may have removed some contents before failing; the message states
/// that partial outcome instead of implying the whole folder was untouched.
/// An ID may carry more than one diagnostic, such as an identity refusal and
/// a failure to forget that unusable record; clients display all of them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckoutTrashIssue {
    pub id: String,
    pub path: String,
    pub message: String,
}

/// A host's current trash, including retained background-removal records when
/// `reports_retired` is true. Ordinary archive diagnostics stay in `issues`;
/// known removal failures stay on their entries. No unrecorded folder enters.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckoutTrashListing {
    pub checkouts: Vec<ArchivedCheckout>,
    pub issues: Vec<CheckoutTrashIssue>,
    /// Background work is queued/running, or completion raced this listing and
    /// needs a final poll. Retained failures alone do not set it. Older peers
    /// omit the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removing: bool,
    /// Successful listings from this supervisor include retained removal
    /// records. Absence can resolve a notice only when this capability is true.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reports_retired: bool,
}

/// The disposition of each selected archive. Removed records include absent
/// or mismatched folders and verified folders accepted for background removal.
/// Acceptance does not imply that their disk space has already been freed.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckoutTrashDeleted {
    pub removed: Vec<String>,
    pub issues: Vec<CheckoutTrashIssue>,
}

/// Facts established by a completed session Delete. The archive flag is
/// absent in JSON unless a checkout really moved, so bare successes retain
/// their existing shape and never imply that a cue should play.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionDeleteOutcome {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
    /// The saved cleanup notice, so Dismiss can mark it read. Only the helm sets this, and only on a client reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice_id: Option<i64>,
    /// Left-behind checkout paths for copying, even if saving the notice failed.
    /// Empty on agent replies and when the supervisor supplied only prose (R-CJASV).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notice_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
    /// Set when the Delete of a session in a disposable environment kept
    /// the environment: how many other sessions its own supervisor counted
    /// there ([`SealOutcome::Deleted`]). Never a count of the helm's own,
    /// which can miss sessions; absent for every other Delete, including
    /// one that removed the environment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment_remaining: Option<u32>,
}

/// What a supervisor did with [`ControlMsg::DeleteSessionOrSeal`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum SealOutcome {
    /// Other sessions remain: only this one was deleted, its checkout
    /// discarded unless another session still uses it, and the supervisor
    /// stays open to new sessions. `remaining` counts the other sessions in
    /// its store in any state, one still launching or restarting included.
    Deleted { remaining: u32 },
    /// No other session remained, so the supervisor is now sealed for good
    /// (or already was): the environment can be destroyed.
    Sealed,
}

/// Facts established by a completed Stop. The agent stopped even when a
/// tab could not be closed; `notice` names cleanup that remains unresolved.
/// An ordinary success stays an empty object for older HTTP callers.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionStopOutcome {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
}

/// The body of `POST /api/sessions/{id}/stop`: consent from the state shown when the user asked for the Stop. Older
/// callers never warned about closing tabs, so an omitted field refuses open tabs ([`Default`]); their original
/// authority to stop the first agent stays.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct SessionStopRequest {
    /// None targets the session's first agent, including in a grouped Stop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_agent_instance: Option<String>,
    /// Refuse if any terminal tab is open: the click showed none.
    pub refuse_if_tabs_open: bool,
    /// Refuse if the agent is alive again, or cannot be confirmed ended: the click showed it ended.
    pub refuse_if_agent_running: bool,
    /// An idle agent can start work after the click. Unless stopping work was authorized,
    /// have the supervisor check again even if closing tabs was authorized separately.
    pub refuse_if_working: bool,
    /// A direct Error authorizes stopping just the displayed launch, even
    /// when the same action also suspends the environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_run: Option<FailedRun>,
}

impl Default for SessionStopRequest {
    /// HTTP omission cannot authorize the tab-closing consequence. This deliberately differs from the unrestricted
    /// internal wire default.
    fn default() -> Self {
        Self {
            expected_agent_instance: None,
            refuse_if_tabs_open: true,
            refuse_if_agent_running: false,
            refuse_if_working: false,
            failed_run: None,
        }
    }
}

/// The body of `PUT /api/sessions/{id}/seen`, shared by the helm that decodes it and the GUI that sends it (R-S6QD9,
/// R-X848T). `Some(stamp)` records the session as seen at that activity stamp: a manual Mark read, or the automatic
/// mark a client sends when a session is opened and whenever its activity advances while it stays open. `None` clears
/// the stamp, which is a manual Mark unread. One field rather than two verbs, because both directions share everything
/// else on the helm's side: the existence check, the changed-or-not decision about bumping the fleet feed, and the
/// reply.
///
/// The key is required, `null` included: a body without it (`{}`) does not decode, so a malformed or truncated request
/// can never be read as a Mark unread that wipes the session's seen state (`require_present_seen_activity_at`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionSeenRequest {
    /// The activity stamp to record as seen, or `None` to clear it. Always serialized, as `null` when `None`.
    #[serde(deserialize_with = "require_present_seen_activity_at")]
    pub seen_activity_at: Option<i64>,
}

/// Decodes [`SessionSeenRequest::seen_activity_at`] through `Option<i64>`'s ordinary implementation, so an explicit JSON
/// `null` is `None` and an integer is `Some`. What matters is that it is a `deserialize_with` at all: serde's derive
/// treats a missing `Option` field as `None` only when the field has no `deserialize_with`, so attaching one is what
/// turns an absent key into a decode error (axum's 422 on the helm's route) instead of a silent "mark unread".
fn require_present_seen_activity_at<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<i64>::deserialize(deserializer)
}

/// The body of `POST /api/sessions/{id}/attention`: evidence that the user is attending to that one session, shared by
/// the helm that decodes it and the desktop app that sends it.
///
/// Its own route rather than a variant of `PUT /api/sessions/{id}/seen`, because the two signals have different
/// senders: the seen mark is also sent for a session opened automatically or in a window that is not active, and skips
/// muted or unchanged rows, while attention must come only from the user acting on that session in an active window.
/// Extra fields are refused, so a body carrying something this helm does not understand is not silently treated as a
/// bare switch or interaction.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SessionAttentionRequest {
    pub kind: SessionAttention,
    /// A switch names the agent on the waiting row. Omission targets the session's first agent, so a delayed
    /// switch can't clear its replacement's blocked mark. Interactions omit this and never clear a mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_instance: Option<String>,
    /// How long ago, in milliseconds, the user did what this reports, when the app sends it later than that: the
    /// desktop app's throttled interaction signal goes up to a couple of seconds after the interaction it stands for,
    /// and the helm must count the user as aware from the interaction, not from the send, or an alert that began in
    /// between would be withdrawn with no evidence. Absent means now (a switch, an interaction sent at once). The helm
    /// refuses more than [`MAX_ATTENTION_AGE_MS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_ms: Option<u32>,
}

/// The oldest attention a request may report ([`SessionAttentionRequest::age_ms`]): one minute. The desktop app's
/// delayed signals are a few seconds old at most, so anything older comes from a broken client, and the helm refuses it
/// rather than guess what it meant.
pub const MAX_ATTENTION_AGE_MS: u32 = 60_000;

/// What the user did that shows they are attending to a session (R-KAMR0, R-8XZ82).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionAttention {
    /// The user switched to the session themselves in an active window. Clears only the named agent's blocked mark.
    Switch,
    /// The user pressed a key, clicked or scrolled inside the session while it was already open, and reading as
    /// waiting, in an active window. Withdraws the session's ntfy alert during its grace period, but leaves a blocked
    /// mark alone: a stray click is weaker evidence that the user has read what the agent is blocked on than switching
    /// to it or typing into its terminal (which the helm sees as terminal input and counts on its own). The desktop app
    /// sends it at most once every few seconds per session.
    Interaction,
}

/// A session's active mute as stored by the helm. The client that mutes it
/// computes the absolute deadline once, so clients in different time zones
/// still agree on when the mute ends.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionMute {
    /// Unix milliseconds, or `None` for a mute that ends only by user action.
    pub until: Option<i64>,
}

/// The body of `PUT /api/sessions/{id}/mute`. An explicit action distinguishes
/// an indefinite mute from clearing a mute and marking the session seen.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum SessionMuteRequest {
    Mute { until: Option<i64> },
    Unmute,
}

/// The success body of `POST /api/sessions/{id}/replace`: the replacement's own session, plus the notice the source's
/// Delete carried, only when it carried one, so a reader of the body as a bare session still works.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionReplaceReply {
    #[serde(flatten)]
    pub session: SessionInfo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_notice: Option<String>,
    /// The source Delete's saved notice, with the same omissions as [`SessionDeleteOutcome::notice_id`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_notice_id: Option<i64>,
    /// These belong to the source Delete, independently of the replacement's own folder.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delete_notice_paths: Vec<String>,
}

/// The original managed-checkout request retained under one authenticated key.
///
/// An inspection may be followed by a launch-capable reconciliation. The
/// fingerprint must be supplied back as `expected_fingerprint`, since a card
/// for this snapshot cannot authorize a different winner of the same key.
/// A snapshot is returned only while recovery can still launch; a settled or
/// already-running attempt is returned as a session instead.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GithubCheckoutRecovery {
    /// The command the first accepted attempt would start, unchanged by a
    /// later edit to a named template.
    pub launch: SessionLaunch,
    /// The first message, if any, shown with the command on an approval card.
    pub prompt: Option<String>,
    /// The title and destination shown for this accepted checkout.
    pub title: Option<String>,
    pub repo: GithubRepo,
    pub cwd: String,
    /// Opaque equality token the helm must return for launch-capable recovery.
    pub fingerprint: String,
    /// Provenance frozen at acceptance; today's template resolution cannot
    /// turn an agent-supplied prefix into a user-configured one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub agent_wrapper_supplied: bool,
    /// Direct Allow for this attempt, retained across an interrupted retry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wrapper_approved: bool,
}

/// Identity of one helm installation across reconnects and process restarts.
///
/// Only the full id decides ownership. The tag is short enough to show in
/// prompts and is derived independently, so two installations can share it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HelmIdentity {
    pub id: String,
    pub tag: String,
}

/// A full-authority peer claiming to be a helm. Only a host connection
/// answers agent requests, records ownership and can ask to take over.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HelmHello {
    #[serde(flatten)]
    pub identity: HelmIdentity,
    pub answers_agent_requests: bool,
    /// A known host's recorded identity. The supervisor must match it
    /// before a hello can claim or take over ownership.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_host_identity: Option<String>,
    /// The owner revision shown when the user approved Take over. It
    /// becomes unusable for another transfer when this ownership ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take_over: Option<String>,
}

/// A supervisor's snapshot of the owner when it refuses a different helm.
///
/// The timestamp is the latest successful host hello, in Unix seconds. It
/// counts even if the connection subsequently dropped without a goodbye.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HelmOwnerRefusal {
    pub tag: String,
    pub owner_revision: String,
    pub connected: bool,
    pub last_connected_at: i64,
}

/// What the supervisor could establish about autonomous work on resume.
/// Only the fingerprint of an active goal crosses the wire. A changed goal
/// needs a new answer even if both readings say active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResumeGoal {
    Inactive,
    Active([u8; 32]),
    /// A missing or inconclusive reading gives no assurance about spending.
    Unknown,
}

impl ResumeGoal {
    /// A failed inspection needs the same warning as an active goal. The two
    /// readings stay distinct when checking what the user actually approved.
    pub const fn requires_consent(&self) -> bool {
        match self {
            Self::Inactive => false,
            Self::Active(_) | Self::Unknown => true,
        }
    }
}

/// The exact subject of the goal question. An inspection grants nothing.
/// The owning helm binds the answer to the host and returns these values
/// with the mutation for the supervisor to check again before it acts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeGoalConsent {
    pub thread_id: String,
    pub goal: ResumeGoal,
    /// The launch that would resume the thread, including any edits.
    pub launch: SessionLaunch,
    /// The stored launch before edits on Restart. A create has none.
    pub expected_launch: Option<SessionLaunch>,
}

/// Immediate child directories that Browse skipped because their names
/// aren't UTF-8. The count covers only the entries the supervisor examined.
/// Examples are untrusted, potentially lossy display text. Never use them
/// as paths, even if they happen to match a usable sibling's name.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvalidFolderNames {
    pub count: u32,
    pub examples: Vec<String>,
}

impl InvalidFolderNames {
    /// A single scan can only skip as many folders as it examines.
    pub const MAX_COUNT: u32 = 1_024;
    /// Leave room for selectable folders in the bounded listing. The GUI
    /// reapplies both limits because a remote host can ignore them.
    pub const MAX_EXAMPLES: usize = 3;
    /// Per example, before JSON escaping.
    pub const MAX_EXAMPLE_BYTES: usize = 96;
}

/// Control-channel messages. `req_id` correlates a response to its request
/// so one connection can carry concurrent requests; unsolicited events —
/// `Detached`, as of version 6 `UploadAck` and `UploadAborted`, and as of
/// version 7 `ReplayComplete` — carry no `req_id` and correlate by
/// `channel` instead, so a demultiplexer must route them by channel
/// rather than treating a missing `req_id` as an error.
///
/// Compatibility posture: within one protocol version the set of messages
/// is fixed; anything incompatible bumps `PROTOCOL_VERSION` rather than
/// negotiating per-message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ControlMsg {
    /// Claim IPv4 loopback listeners for this full-authority connection's
    /// lifetime. Ports must be unique, nonzero, not 22, and at most
    /// MAX_TCP_TUNNEL_PORTS. One successful all-or-nothing claim is allowed;
    /// failed claims may be retried and no claim takes over another owner.
    ClaimTcpTunnelPorts { req_id: u64, ports: Vec<u16> },
    /// Every requested listener is bound and belongs to this connection.
    TcpTunnelPortsClaimed { req_id: u64 },
    /// An owned listener accepted a socket. The id is unique within this
    /// connection. The helm alone chooses its destination from its recipe;
    /// the event carries no destination address or port on the helm's machine.
    TcpTunnelAccepted { accepted: u64, port: u16 },
    /// Consume this connection's pending accepted socket on a fresh channel.
    /// Admission answers with TcpRelayStarted or Error, as BeginTcpRelay does.
    BeginAcceptedTcpRelay {
        req_id: u64,
        accepted: u64,
        channel: u32,
    },
    /// Refuse a pending accepted socket. Unknown ids are harmless and cannot
    /// affect another connection or a socket already admitted to a relay.
    RejectTcpTunnel { accepted: u64 },
    /// Open one raw, bidirectional TCP stream on the session's host. Only
    /// full-authority helm connections may open relays. A missing address
    /// tries IPv4 loopback then IPv6 loopback, without DNS; wildcard literals
    /// use that fallback too. Other literals must be loopback, and port zero
    /// is invalid. The channel is
    /// nonzero and remains reserved for this connection's entire lifetime.
    BeginTcpRelay {
        req_id: u64,
        session_id: String,
        channel: u32,
        address: Option<std::net::IpAddr>,
        port: u16,
    },
    /// The loopback TCP connection is open. Each direction may initially
    /// send UPLOAD_WINDOW_BYTES and must then respect cumulative credit.
    /// Data frames use at most UPLOAD_CHUNK_BYTES, including short reads.
    TcpRelayStarted { req_id: u64, channel: u32 },
    /// Bytes accepted by the destination socket in the opposite direction.
    /// Counts are monotonic and never exceed bytes sent; duplicates are
    /// harmless and invalid credit ends the relay. No idle timer is implied.
    TcpRelayAck { channel: u32, received: u64 },
    /// End only this sender's byte direction, after earlier data in the same
    /// bulk FIFO. The receiver drains those bytes before shutting down its
    /// socket's write half; the opposite direction and its credit remain live.
    TcpRelayEof { channel: u32 },
    /// Abort both directions. Unknown or already-ended channels are harmless.
    /// This need not produce an admission reply.
    CloseTcpRelay { channel: u32 },
    /// Full relay termination, after both directions end or on failure.
    /// Success drains preceding data; a failure ends both directions at once.
    TcpRelayEnded {
        channel: u32,
        reason: Option<String>,
    },
    /// Configure future agent/tab browser forwarding after the helm accepts this host.
    /// Full-authority peers only; the transport cannot infer whether this is the helm's
    /// own machine. Explicit false on a local reconnect clears a previous remote policy.
    SetBrowserForwarding { req_id: u64, enabled: bool },
    /// The policy has been applied, so the helm may publish this connection as usable.
    BrowserForwardingSet { req_id: u64 },
    /// Replace (`Some`) or remove (`None`) one of Farhelm's own private credential files in the supervisor's
    /// state directory: `<state_dir>/agent-credentials` or `<state_dir>/github-token`, which the supervisor
    /// already reads at every agent spawn, shell tab and managed clone.
    ///
    /// This is how an ordinary SSH host receives the credentials chosen for it. It travels over the helm
    /// connection that is already open, rather than a separate SSH session, so delivery works for a host that
    /// signed in interactively (password, 2FA, passphrase, security key) and for a server that allows one SSH
    /// session at a time. It never touches a vendor's own configuration files.
    ///
    /// The content is at most [`CredentialFileSlot::max_bytes`], and its `Debug` form is redacted
    /// ([`SecretText`]).
    ///
    /// `order` is the helm's place for this delivery among its deliveries to this host's `slot`, never 0: later
    /// deliveries carry greater orders. Only a connection that declared itself the helm's host connection may send
    /// it, and the supervisor takes it only while no helm connection admitted after this one has sent one: otherwise
    /// it answers [`ControlMsg::CredentialFileReplaced`], so a request the helm abandoned on an old connection cannot
    /// undo a newer one. Past that check the supervisor applies a request only when its order is greater than the
    /// last order it tried on the slot, so a request abandoned on the same connection cannot either. Answered by
    /// [`ControlMsg::CredentialFileSynced`] once the file holds this content (or is gone), by
    /// [`ControlMsg::CredentialFileBehind`] when the order is not greater, by [`ControlMsg::CredentialFileReplaced`],
    /// or by `Error`. Handled per R-YRX91 and R-4FXJF.
    SyncCredentialFile {
        req_id: u64,
        slot: CredentialFileSlot,
        order: u64,
        content: Option<SecretText>,
    },
    /// The [`ControlMsg::SyncCredentialFile`] request took effect: the slot holds this request's content, or no file
    /// for a removal (R-4FXJF).
    CredentialFileSynced { req_id: u64 },
    /// The [`ControlMsg::SyncCredentialFile`] request was not applied because its order is not greater than
    /// `tried`, the slot's last tried order: the last one whose file operation the supervisor attempted there,
    /// successfully or not. The file is untouched. A helm that still wants its content in place resends it with an
    /// order above `tried` (R-4FXJF, R-0FYHC).
    CredentialFileBehind { req_id: u64, tried: u64 },
    /// The [`ControlMsg::SyncCredentialFile`] request was not applied, whatever its order, because a helm connection
    /// the supervisor admitted after the one it came on has since sent a credential file request (R-4FXJF). The
    /// file is untouched. What the helm makes of it is R-26B5T's and R-0FYHC's.
    CredentialFileReplaced { req_id: u64 },
    /// Resolve and inspect a path on the session's host. Only full-authority
    /// helm connections may ask; relative paths use the recorded session cwd.
    StatFile {
        req_id: u64,
        session_id: String,
        path: String,
    },
    /// Fresh filesystem evidence for a hover, never a promise about a later read.
    FileStat { req_id: u64, info: DownloadFileInfo },
    /// Open a regular file and start a credit-paced read on a nonzero channel
    /// never previously used for a download on this connection. A download id
    /// stays reserved after abort/end, including against Attach, BeginUpload
    /// and BeginTcpRelay,
    /// because queued bytes can outlive their producer. Helm ids never recycle.
    /// The sender may initially send UPLOAD_WINDOW_BYTES, then needs advancing
    /// DownloadAck credit. No data or successful end precedes DownloadStarted.
    BeginDownload {
        req_id: u64,
        session_id: String,
        path: String,
        channel: u32,
    },
    /// The descriptor was opened and checked. Size is opening metadata; the
    /// stream runs to EOF and fails if it exceeds DOWNLOAD_LIMIT_BYTES.
    DownloadStarted {
        req_id: u64,
        channel: u32,
        info: DownloadFileInfo,
    },
    /// Cumulative bytes consumed. Monotonic and never greater than bytes sent;
    /// a duplicate is harmless. Uses the attachment upload credit window.
    DownloadAck { channel: u32, received: u64 },
    /// Cancel an in-flight read. Unknown/already-ended channels are harmless.
    AbortDownload { channel: u32 },
    /// Terminal event, ordered after every data frame on this channel. None is
    /// EOF; a reason means the whole download failed and must not be saved.
    DownloadEnded {
        channel: u32,
        reason: Option<String>,
    },
    /// First message in each direction on every connection. The receiver
    /// refuses a `protocol_version` mismatch by replying `Error` and
    /// closing — R-7H7DZ's version-skew rule, enforced at the edge.
    Hello {
        protocol_version: u32,
        build_version: String,
        /// Diagnostic free text such as "helm" or "supervisor". It is
        /// never an authorization input; only `auth` selects restricted
        /// admission.
        role: String,
        /// The supervisor's identity (PLAN_M6.md item 2): a UUIDv4 minted
        /// once at first run (`SessionStore::ensure_host_identity`) and
        /// stored in `supervisor_meta`, never regenerated while that row
        /// exists — R-VDHBP's promise that a supervisor is "generated by
        /// its supervisor at install time" and immutable thereafter, so
        /// wiping a supervisor's state dir mints a new one and is exactly
        /// R-VDHBP's reinstall semantics. The supervisor reports it here
        /// whenever it has one. A helm sends its different identity in
        /// `helm`. This field is consulted by the
        /// connection manager's first-contact and mismatch handling
        /// (PLAN_M6.md item 4, a later PR: this one only fills the field,
        /// it does not yet act on a mismatch).
        host_identity: Option<String>,
        /// Attribution and deliberate self-scoping for a spawned peer.
        /// Presence, never `role`, selects restricted admission. The
        /// admission logic itself arrives in PLAN_M7.md item 4.
        auth: Option<SessionAuth>,
        /// The supervisor's database schema version, which is always its own
        /// compiled one (it migrates anything older and refuses anything
        /// newer). Update reads it to refuse installing a supervisor that
        /// would refuse this host's database. `None` from the helm and from
        /// supervisors built before the field existed. Additive within the
        /// protocol: a peer that ignores it does exactly what it did before
        /// the field existed. Omitted rather than `null` when absent, so a
        /// hello without one is byte-identical to before.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        database_schema: Option<i64>,
        /// Ownership claim or probe from a helm. A session-authenticated
        /// peer retains its restricted authority even if it supplies this.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        helm: Option<HelmHello>,
        /// A refused supervisor hello still reports its build, schema and
        /// host identity. No requests are accepted after this reply.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        helm_owner_refusal: Option<HelmOwnerRefusal>,
        /// Only the session host knows which platform will run the adapter.
        /// Silence grants no support. This says nothing about installed tools
        /// or the user's willingness to trust a folder.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        claude_direct_supported: bool,
    },
    /// Create and launch a session. This is the one true creation path:
    /// the M1 CLI flags and any future UI dialog both land here
    /// (PLAN_M1.md: flags bypass the creation UI, never the creation API).
    ///
    /// ## Resolved launch
    ///
    /// `launch` is the resolved launch the session will run (an agent
    /// launch the helm composed, or a command launch as the user wrote it;
    /// never a legacy one). Only the helm sends this message now: since
    /// protocol 41 a session-authenticated peer's create is refused outright,
    /// because every `farhelm spawn` goes through the helm, which asks the
    /// user (`--inherit-agent` included, as [`SpawnPlacement`]).
    ///
    /// **A request carrying no launch, or setting `inherit_agent`, is refused
    /// with [`ErrorKind::InvalidRequest`]**: the inheritance selector is a
    /// relic of the session-answered spawn, kept on the wire so the refusal
    /// has a message rather than a decode error.
    ///
    /// The resolved bundle joins the idempotency fingerprint (`intent_key`
    /// below): a retry under the same key with different launch settings is
    /// refused as key reuse rather than replaying an outcome under the old
    /// ones. The exception is an agent's create, which
    /// the helm fingerprints by the request the agent sent instead
    /// (`request_fingerprint`).
    CreateSession {
        /// Only for a named resume. Omission gives no consent to autonomous work.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        goal_consent: Option<ResumeGoalConsent>,
        /// Present only for Restart/Replace on marked sessions. Refuse before
        /// creating if the source can now resume or no longer qualifies for
        /// the same Replace. A deliberate single Replace can discard Resume.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bulk_replace: Option<BulkReplace>,
        /// Only for an agent's Replace. Check without touching the source,
        /// since the launch itself can still fail (R-0RPAD).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_replace: Option<AgentReplace>,
        /// Helm consent for the supervisor to set up the supported agent's configuration before this start.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        setup_persistent_hooks: bool,
        /// Instructions the helm wants the agent given at this start, beside the `farhelm agent instructions` pointer
        /// (today the blocked-agent instruction, while agents are asked to notify when blocked). This launch's only:
        /// never stored with the session and never part of the idempotency fingerprint, so a later Restart gets the
        /// helm's current choice. Delivered only to agents whose integration carries instructions, and not when
        /// `FARHELM_AGENT_INSTRUCTIONS` turns them off.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        extra_instructions: Option<String>,
        /// Literal first message, appended only after the chosen start argv's
        /// Farhelm placeholders have been expanded. Never part of stored launch.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt: Option<String>,
        /// The helm received this Claude prompt from another agent.
        /// Approval doesn't make it a message typed by the user.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        synthetic_prompt: bool,
        req_id: u64,
        /// One-time named start. It never replaces the durable launch or a
        /// captured identity; named creates refuse new managed checkouts.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        named_start: Option<NamedConversationStart>,
        /// Working directory to launch the agent in. UTF-8-only (see the
        /// module-level "Paths are UTF-8-only" note); the sender must
        /// reject a non-UTF-8 host path before it ever reaches this
        /// field, not launder it through a lossy conversion.
        ///
        /// Required for every create: the launch says what to run, never
        /// where. R-VVQ91's session identity is an agent in a
        /// directory, and the directory is always the caller's choice.
        cwd: String,
        /// What the new session runs (R-DTKM4's launch kinds), resolved by
        /// the helm: an agent launch it composed or a command launch the user
        /// wrote. Required; a legacy launch is refused, since nothing creates
        /// one.
        launch: Option<SessionLaunch>,
        /// The session-answered spawn's inheritance selector, refused since
        /// protocol 41 (see this variant's docs).
        #[serde(default)]
        inherit_agent: bool,
        title: Option<String>,
        cols: u16,
        rows: u16,
        /// Client-supplied idempotency key (PLAN_M3.md item 6): a create
        /// retried with the same key and an identical fingerprint of
        /// every session-shaping field (this struct's fields below
        /// included, but never `cols`/`rows` — those shape the
        /// attachment, not the session) replays the original outcome
        /// instead of launching a second process. The resolved launch joins
        /// the fingerprint; a retry cannot change any of them under cover of
        /// the same key, unless `request_fingerprint` replaces them as what is
        /// compared. `None` preserves
        /// pre-M3 behavior exactly: every request is its own create, with
        /// no deduplication — the safe default for raw API callers (curl,
        /// an older UI build) that never learned this field exists, so
        /// its mere addition does not newly expose them to anything.
        intent_key: Option<String>,
        /// Unused. Protocol 32 added it for a spawn whose launch the helm resolved on
        /// the supervisor's behalf; since protocol 40 a spawn with launch flags is an
        /// agent `create` the helm resolves and checks itself (its own `confirm_yolo`),
        /// and an inherited spawn is never asked. Every receiver ignores it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confirm_yolo: bool,
        /// Set by the helm for a `farhelm spawn` it creates on the asking session's own
        /// host (protocol 40): the intent key is then spent only while the child
        /// exists, the lifetime a spawn's key has when the session's own supervisor
        /// answers it (R-76B1T). Honored only from the helm's
        /// full-authority connection; it can only narrow a key's lifetime, never widen
        /// it. Serialized only when true.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        key_lives_with_session: bool,
        /// What an agent's keyed create is compared by on a retry, in place of
        /// the resolved fields (protocol 43): a digest the helm computes from
        /// the request as the agent sent it (the templates and flags it named,
        /// or the session it cloned, never what they resolved to). With it, a
        /// retry repeating the request replays the first attempt's outcome even
        /// when a template it names, or a clone's source, changed in between;
        /// a different request under the same key is still refused as key
        /// reuse (R-H61H7).
        ///
        /// Exactly 64 lowercase hexadecimal characters, or the create is
        /// refused. It widens what replays, so it is the helm's alone to send:
        /// only a full-authority connection's create reaches the create path,
        /// since a session-authenticated one is refused outright (protocol 41).
        /// It never accompanies `github_checkout`, which agent creates do not
        /// carry, and means nothing without `intent_key`; a create with both
        /// fields, or with this one and no key, is refused. Serialized only
        /// when present.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        request_fingerprint: Option<String>,
        /// An owned fresh GitHub checkout this create must perform before
        /// launching: which repository to clone, where, and what runs after
        /// the clone. Absent (`None`) is the entire pre-checkout behavior, and
        /// every pre-checkout encoder's create decodes to exactly that: this
        /// crate's `Option` fields decode a missing key as `None` (serde's
        /// built-in handling, no `#[serde(default)]` needed) and the
        /// encoder never omits an `Option` key — so the only visible
        /// difference to an old peer is the handshake refusal, by design.
        ///
        /// **Who may supply it: nobody but the helm**, and only in a
        /// full-authority create. A session-authenticated (restricted)
        /// create carrying `Some` is refused with `Unauthorized` before any
        /// credential or selector validation — the payload is
        /// helm-supplied, resolved from helm-side configuration (checkout
        /// root, post-clone hook) that a spawned session must never see or
        /// influence. Settings can read the all-hosts command,
        /// but never this host-resolved payload. The resolved value travels TO the
        /// supervisor; nothing on this wire ever carries it back out to a
        /// client.
        ///
        /// In protocol 24's plumbing slice the supervisor refuses ANY
        /// `Some` value with an explicit "not supported yet" error at the
        /// very top of create handling — before intent resolution, before
        /// validation, before locks, before any side effect — because the
        /// backend (clone, registry, post-clone hook) arrives in a later
        /// unit. That refusal is temporary scaffolding, not the long-term
        /// contract; the long-term contract is this field's presence on a
        /// full-authority create and its absence everywhere else.
        github_checkout: Option<ResolvedGithubCheckout>,
    },
    /// Success reply to `CreateSession`. The session and terminal exist,
    /// but this does not establish that the agent's later `exec`
    /// succeeded. M1 has no structured launch-status message; failures
    /// remain visible as terminal diagnostics for future classification.
    ///
    /// Consequently `session.status` here is `SessionStatus::Unknown`, not a
    /// live status — a create-time placeholder consistent with the paragraph
    /// above, since a fast-exiting command can already be dead by the time
    /// this reply reaches the caller. `ListSessions` computes the real answer
    /// from the agent's terminal (the supervisor's `status.rs`,
    /// `session_status`); nothing about creation itself can honestly claim
    /// more.
    SessionCreated { req_id: u64, session: SessionInfo },
    /// An agent's Replace failed to launch cleanly, but the host kept
    /// a session for inspection or cleanup. The new ID identifies that
    /// record. It does not confirm a start or authorize removing the
    /// original. Both sessions need to be accounted for (R-3SVK0).
    AgentReplacementRetained { req_id: u64, session_id: String },
    /// Reconcile an already-recorded fresh create using its original client
    /// identity before consulting current configuration or launch catalogs.
    /// Full-authority helm connections only. An unknown key never allocates;
    /// a matching pending attempt recovers under its recorded snapshot.
    /// `inspect_only` reports a matching attempt's original snapshot without
    /// settling or launching it. `expected_fingerprint` binds a later
    /// launch-capable call to that inspection under the same intent admission.
    /// `refuse_unknown` spends an unknown key permanently under create
    /// admission. Its durable CheckoutConflict permits a new explicit user
    /// submission; a concurrent accepted request instead replays its outcome.
    ReconcileGithubCheckout {
        req_id: u64,
        intent_key: String,
        client_identity: String,
        cols: u16,
        rows: u16,
        #[serde(default)]
        refuse_unknown: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        inspect_only: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_fingerprint: Option<String>,
        /// Persist this card's direct Allow on the already-inspected pending
        /// attempt before trying to launch it. It cannot approve a new key.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        approve_wrapper_recovery: bool,
    },
    /// `None` observes no reservation at lookup time; it does not prevent
    /// a concurrent create from accepting the key afterward. A refusal
    /// request must never treat None as durable non-acceptance proof.
    /// Settled refusals, spent keys, and identity mismatches use `Error`;
    /// they must never be interpreted as permission to allocate again.
    GithubCheckoutReconciled {
        req_id: u64,
        session: Option<SessionInfo>,
        /// Present only for an inspect-only request of a matching live
        /// managed-checkout reservation. Indirection keeps this optional
        /// recovery payload from inflating every control message in memory;
        /// serde still sends the same JSON object.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        snapshot: Option<Box<GithubCheckoutRecovery>>,
    },
    /// List every session this supervisor has, in one reply. There is no
    /// cursor and no page size, by contract (`PROTOCOL_VERSION` 14 and
    /// R-BC26T): the whole set comes back in the
    /// `SessionList` that answers this, cut only at [`LIST_SESSIONS_CAP`].
    ListSessions { req_id: u64 },
    /// Reply to `ListSessions`: the supervisor's whole session set, or the
    /// first [`LIST_SESSIONS_CAP`] of it with `truncated` set.
    ///
    /// The wire promises NO order: the helm accepts any sequence and
    /// re-sorts every host's rows into whichever order a client asked for,
    /// so a receiver validating or resuming an order has nothing to
    /// validate or resume. Creation-time descending (id ascending on ties)
    /// is only THIS supervisor's policy for choosing which rows survive
    /// its cut — the newest ones, so a fleet past the cap loses its oldest
    /// sessions from view rather than an arbitrary slice — and happens to
    /// also be the sequence it sends.
    ///
    /// `truncated` is the one place the wire admits a partial answer.
    /// Without it a capped reply is shaped exactly like a complete one,
    /// and "that session does not exist" would be indistinguishable from
    /// "that session is past the cut"; the helm carries the flag through
    /// to every client so the cut-list notice (R-39S32) can
    /// say so on screen. A reply that reaches the cap with nothing left
    /// behind it is not truncated — the flag means rows were left out, not
    /// that the count happened to land on the ceiling.
    ///
    /// A whole list has no byte budget: the cap bounds an ordinary fleet's
    /// reply far under [`MAX_FRAME_LEN`] (see the cap's own docs for the
    /// arithmetic and the accepted failure past it).
    SessionList {
        req_id: u64,
        sessions: Vec<SessionInfo>,
        truncated: bool,
        /// This supervisor is sealed ([`ControlMsg::DeleteSessionOrSeal`]):
        /// its environment's last session was deleted and it refuses every
        /// new session for good. Carried on every listing, not in the hello,
        /// because the hello is sent once per connection and the seal can
        /// be set during one. A helm that sees it finishes destroying the
        /// environment, whether or not it sent the Delete (a lost reply, a
        /// failed destruction, its own restart). Serialized only when true;
        /// arrived with `PROTOCOL_VERSION` 76.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        sealed: bool,
    },
    /// List immediate child directories on the supervisor's filesystem.
    ///
    /// `cwd` may use the same `~` spelling as a create request. The
    /// supervisor expands and validates it; neither the helm nor the client
    /// is allowed to substitute its own home directory.
    BrowseDirectory {
        req_id: u64,
        cwd: String,
        /// Launch composition needs canonical ownership without enumerating
        /// unrelated children. This mode accepts the same paths as admission,
        /// including control characters that the visual picker cannot render.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        membership_only: bool,
    },
    /// Browse returns the canonical `cwd`, its parent (except at the root)
    /// and immediate child directories. `truncated` reports a scan, child
    /// count or encoded size limit, independently of skipped names. A
    /// membership check returns the canonical cwd with no parent, children
    /// or diagnostic. Both modes require the supervisor's registry snapshot
    /// (`managed_checkout`) for this cwd.
    DirectoryListing {
        req_id: u64,
        cwd: String,
        parent: Option<String>,
        children: Vec<String>,
        truncated: bool,
        managed_checkout: bool,
        /// Older builds of this protocol omit the warning even on a skip.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invalid_utf8: Option<InvalidFolderNames>,
    },
    /// Only full-authority connections may discard this host's cached copies.
    ClearCheckoutCaches {
        req_id: u64,
        scope: CheckoutCacheClearScope,
    },
    /// Sent after the sweep, so a busy repository is distinguishable from
    /// one whose cached copies were actually removed.
    CheckoutCachesCleared {
        req_id: u64,
        result: CheckoutCacheClearResult,
    },
    /// Read only recorded retired archives on this host. Size measurement is
    /// optional because the sidebar count must not traverse checkout trees.
    ListCheckoutTrash { req_id: u64, measure_sizes: bool },
    /// Complete host answer. Missing archives beneath a verified root are
    /// pruned silently; every other unlistable record recurs in `issues`.
    CheckoutTrashListed {
        req_id: u64,
        listing: CheckoutTrashListing,
    },
    /// Permanently remove the selected recorded archives after confirmation.
    /// IDs select rows; the supervisor derives and re-verifies every path.
    DeleteCheckoutTrash { req_id: u64, ids: Vec<String> },
    /// Per-checkout disposition; individual refusals do not hide successful
    /// removal of the other explicitly selected archives.
    CheckoutTrashDeleted {
        req_id: u64,
        deleted: CheckoutTrashDeleted,
    },

    /// Ask the supervisor to preview where a fresh GitHub checkout of one
    /// repository would land on a host: the checkout root, the proposed
    /// basename, the resulting working directory, and the claim context the
    /// answer is valid against. `request`'s raw `owner/repo` text is parsed
    /// (and a malformed one refused) by the eventual backend; in protocol
    /// 22's plumbing slice the ordinary dispatch answers this with an
    /// explicit "not supported yet" error and nothing else.
    ///
    /// Helm→supervisor control connections ONLY: a session-authenticated
    /// peer is refused with `Unauthorized` by the restricted dispatcher's
    /// off-list refusal, because a checkout preview is a question about
    /// where new work may be materialized on the host — a full-authority
    /// question. The client never sends this frame and never sees its
    /// reply's raw plumbing; the helm owns the preview REST surface, and
    /// the effective post-clone command it resolves server-side never
    /// appears in a preview reply. Settings exposes the all-hosts command
    /// separately, without host overrides.
    GithubCheckoutPreview {
        req_id: u64,
        request: GithubPreviewRequest,
    },
    /// Reply to [`ControlMsg::GithubCheckoutPreview`]: the proposed
    /// destination, bound to the host connection and configuration revision
    /// it was computed under. A refusal (invalid repository text, a
    /// collided basename, a stale claim) travels as the crate's ordinary
    /// [`ControlMsg::Error`] with the `req_id` correlated — there is no
    /// second error channel.
    GithubCheckoutPreviewed {
        req_id: u64,
        preview: GithubPreviewResponse,
    },
    /// Kill the agent's entire process tree (MCP servers, dev servers, every
    /// descendant), leaving the session and its terminal in place — R-B6ZV0's
    /// "stop" (as distinct from "delete", below). The terminal survives the
    /// program (a terminal host keeps running with the final screen), so it
    /// stays viewable,
    /// including replaying to a client that was attached when the agent died.
    /// Stop also closes the session's terminal tabs and their process trees.
    /// A tab that cannot be closed is left in place and named in the reply's
    /// notice; the other tabs still close. The agent's attachment stays live.
    ///
    /// Idempotent by design, not by accident: stopping a session whose
    /// agent already exited (or one whose terminal never existed, the
    /// restart-gap case) still replies `SessionStopped` rather than
    /// erring: its agent cleanup is already unnecessary, and its tabs still
    /// close. Such a stop records a PLAIN exit, not
    /// [`SessionInfo::annotation`]'s "stopped by user": the annotation
    /// says who ended the run, and a run that had already ended was not
    /// ended by this request (PLAN_M3.md item 4). A stop that does find a
    /// live agent annotates it, and that annotation stays with the session
    /// until a restart replaces the run it describes or a delete removes
    /// the session — surviving supervisor restarts and reboots alike.
    ///
    /// An unknown `session_id` is reported the same way `Attach` reports it.
    /// A guarded request also refuses before stopping anything when tabs
    /// are open or an agent is running beyond what its display authorized:
    /// a click showing no tabs cannot close a new one, and a click showing
    /// an ended agent cannot stop one restarted meanwhile. The kill sweep
    /// itself — enumerating and signaling the
    /// process tree, see `kill_process_tree` in the supervisor — can also
    /// fail (a `/proc` read erroring out, a signal coming back `EPERM`),
    /// and that is reported as an `Error` too rather than a false
    /// `SessionStopped`: a caller must be able to tell "nothing was
    /// running" from "the sweep could not confirm nothing is running"
    /// apart. And the durable record of the stop can fail to write, which
    /// is reported as well — with wording that distinguishes the two
    /// sides of the kill, since a failure BEFORE it means nothing was
    /// killed at all while one after it means the session did stop but may
    /// list as an ordinary exit.
    StopSession {
        expected_agent: AgentTarget,
        req_id: u64,
        session_id: String,
        /// Set when the user authorized Stop from a display with no tabs.
        /// This includes a zero shown on an agent Stop card (R-1K60C).
        /// Omission authorizes closing every tab.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        refuse_if_tabs_open: bool,
        /// Set when the displayed agent had ended, including tabs-only
        /// confirmation. A running or uncertain agent then refuses the whole
        /// Stop before recording intent or closing any tab. An agent Stop
        /// card never sets this guard (R-399SH).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        refuse_if_agent_running: bool,
        /// The caller did not authorize stopping a working agent. Use Restart's work check
        /// before stopping anything. This applies independently of the exit and run checks.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        refuse_if_working: bool,
        /// Check the launch before recording Stop intent or closing tabs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        failed_run: Option<FailedRun>,
    },
    /// Acknowledges `StopSession`: sent only once the kill sweep has
    /// actually run to completion (or been confirmed unnecessary — an
    /// ended program or no terminal, the restart-gap case), never merely
    /// because the request was accepted. A notice reports tabs that could not
    /// be closed or checked after the agent stopped.
    SessionStopped {
        req_id: u64,
        /// The agent under the lifecycle claim, even for an unchecked
        /// Stop. Absence identifies the session's first agent. By the
        /// time the helm processes this reply a replacement can already
        /// have reported itself blocked.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_instance: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        notice: Option<String>,
    },
    /// Remove a session and all its stored state — the DB row, the
    /// in-memory entry, and (if the terminal is still live) the agent's
    /// process tree and its terminal hosts, subject to the exception
    /// for an unreadable record in R-BE18C — regardless of whether the
    /// agent is running, stopped, or was never live this process
    /// (R-K3WPG's delete works "in any state"). Unlike `StopSession`, this
    /// ends the session's existence outright; a subsequent `ListSessions`
    /// or `Attach` must not find it.
    ///
    /// A live attachment is torn down as part of deletion: the attached
    /// client is told `Detached` before its connection loses the ability
    /// to reach this session at all, so it learns why rather than just
    /// going quiet.
    DeleteSession {
        /// None checks for the first agent, even on unconditional Delete.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_agent_instance: Option<String>,
        req_id: u64,
        session_id: String,
        /// Recheck the bulk Replace offer under the source's deletion claim.
        /// This is in addition to the caller's ordinary delete guards.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        bulk_replace: bool,
        /// Required even for an unconditional Delete (R-399SH). Check
        /// liveness and any failed run before teardown. An unauthorized
        /// run or tab is a `Conflict`. Uncertainty cannot satisfy a check.
        guard: DeleteGuard,
        /// The user accepted that a process behind an unreadable launch
        /// record may keep running (R-BE18C). Requires an unconditional
        /// guard. Keep this separate from the guard shared with Replace
        /// and agent approvals, which cannot grant that consent.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        force_damaged_records: bool,
        /// Set for agent requests (R-3GFG3). Waiting on crossing requests
        /// would leave each holding the fence the other needs.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        refuse_if_agent_request_in_flight: bool,
    },
    /// Remove the original under the conditions sent at creation
    /// (R-0RPAD). Uses the ordinary Delete reply. Separating the request
    /// keeps the app's override flags out of this second check.
    DeleteReplacedSession { req_id: u64, source: AgentReplace },
    /// Acknowledges removal of the row and confirmed teardown of the
    /// session's terminals and process tree. A confirmed force-delete
    /// can leave a process known only to an unreadable record (R-A2RY0).
    /// A teardown failure never yields this reply — it yields
    /// `Error` instead, with the row and in-memory entry left in place for a
    /// retry (see the supervisor's delete handler and
    /// lore/2026-07-27-m2-process-tree-stop.md for why removing the last
    /// handle on a possibly-running agent is the one outcome that must never
    /// happen silently).
    ///
    /// `notice` describes cleanup issues after a successful Delete (R-0H21T, R-74JV4).
    /// It stands on its own for peers that ignore `notice_paths`.
    SessionDeleted {
        req_id: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        notice: Option<String>,
        /// Untrusted host paths for display and copying. An uncertain move can
        /// name both locations without establishing which one holds the checkout.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notice_paths: Vec<String>,
        /// True only after this Delete archived a managed checkout. Clients
        /// use it for a local cue; session disappearance alone is not proof.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        archived: bool,
    },
    /// The user's Delete of a session in a disposable environment (a
    /// sandbox or container whose host exists for its sessions alone):
    /// delete this session and, if no other session remains on this
    /// supervisor, seal it. Added with `PROTOCOL_VERSION` 76 (R-NE49M,
    /// R-HGZ4T).
    ///
    /// Only the supervisor inside the environment knows every session it
    /// holds; the helm's list can miss some (a Replace whose reply was lost,
    /// sessions started while no helm was connected). So the count and the
    /// seal happen here, in one step under the lock every create holds while
    /// it launches, after the session's in-flight agent requests finished. A
    /// sealed supervisor refuses every new session and new run from then on,
    /// from any source, with [`ErrorKind::Sealed`], and never unseals.
    ///
    /// Meant only for environment supervisors: on an ordinary host a seal
    /// would refuse every create for good. The helm sends it only for a
    /// session-owned host whose removal deletes its machine; a
    /// session-authenticated connection is refused. Its confirmation
    /// covers all tabs, but a displayed direct Error still limits which
    /// run may be stopped. No intent key is needed. A sealed supervisor answers
    /// [`SealOutcome::Sealed`] to any repeat, and on an unsealed one a
    /// repeat that finds its session gone gets `NotFound`, meaning the
    /// earlier attempt deleted only that session.
    ///
    /// Neither [`ControlMsg::DeleteSession`] nor [`ControlMsg::DeleteReplacedSession`]
    /// seals the environment. An agent's Replace uses the latter (R-0RPAD).
    DeleteSessionOrSeal {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_agent_instance: Option<String>,
        req_id: u64,
        session_id: String,
        /// Verify the failed run before the count and seal transaction.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        failed_run: Option<FailedRun>,
    },
    /// Acknowledges [`ControlMsg::DeleteSessionOrSeal`]. `Deleted` is sent
    /// only once the session is positively gone, like `SessionDeleted`.
    /// `Sealed` is sent once the seal is durable, even when the teardown
    /// after it failed (the failure is then `notice`, and the session's row
    /// stays): the environment's destruction ends what remains, and the
    /// sealed supervisor refuses to restart it.
    SessionDeletedOrSealed {
        req_id: u64,
        outcome: SealOutcome,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        notice: Option<String>,
        /// As on `SessionDeleted`, for a checkout left in a kept environment.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notice_paths: Vec<String>,
    },
    /// Read metadata without resuming or stopping anything. For a create,
    /// supply `cwd`, `named_start` and the proposed launch in `with`. For Restart,
    /// supply the bare session ID instead of `cwd` and the same optional edits
    /// and named start as on the eventual restart. For an agent's plain
    /// Restart, `with` instead carries the exact launch the helm authorized.
    InspectResumeGoal {
        req_id: u64,
        session_id: Option<String>,
        cwd: Option<String>,
        named_start: Option<NamedConversationStart>,
        with: Option<SessionLaunch>,
        /// The helm has authorized execution of `with` for this request.
        /// Require it to match the stored launch on Restart. When false,
        /// only the capture's launch may run, even if an edit was supplied.
        use_authorized_launch: bool,
    },
    /// The observation for this request alone. It reserves neither the
    /// conversation nor the session while the user decides.
    ResumeGoalInspected {
        req_id: u64,
        inspection: ResumeGoalConsent,
    },
    /// Relaunch a session's agent (PLAN_M3.md item 9) — the only relaunch
    /// mechanism R-8NVQA's lifecycle "restart" names; the resume offered
    /// when opening an interrupted session sends this same message, not a
    /// separate one. `mode` is the user's resolution among what
    /// [`SessionInfo::restart_offer`] told the client was possible for
    /// this session AT THE TIME IT WAS CACHED — see the staleness note
    /// below, because that offer can go stale before this message is
    /// sent.
    ///
    /// Deciding whether to SHOW a confirm-stop dialog is client-side UI
    /// flow, derived from [`SessionInfo::reports_work`] on the last row
    /// the client saw. The supervisor also demands consent for confirmed
    /// background work while Waiting (R-ZHVGQ). That row is only a
    /// hint, not an authorization: it can be stale by the time this
    /// message actually arrives (an agent's or the command line's action, or
    /// the agent exiting or relaunching in the interim), so `stop_if_running`
    /// carries the user's actual consent onto the wire, and the handler
    /// rechecks liveness and the agent's activity before deciding whether
    /// it is needed — see that field's own docs for the full rationale. A
    /// client only sets it after the user has confirmed; the field is what
    /// lets the supervisor tell "the user agreed to stop a working agent"
    /// apart from "the client forgot to ask."
    ///
    /// ## Offer staleness contract
    ///
    /// `SessionInfo::restart_offer` is a snapshot the client cached from
    /// its last listing; conversation capture can make a session resumable
    /// asynchronously, and a withdrawn report or a failed file check can
    /// make it unresumable, after that snapshot was taken and before this
    /// request arrives. The handler therefore checks the supervisor's
    /// CURRENT offer at handling time rather than trusting the client's
    /// copy: without `named_start`, anything but [`RestartOffer::Resume`] is refused with
    /// `Conflict` naming the reason, and the client is expected to refresh
    /// its `SessionInfo` and re-present the changed state rather than retry
    /// blindly. An eligible agent Restart with may instead explicitly name
    /// its target. For Codex (Farhelm) even a named target must be a captured
    /// root on this host. Old Grok cannot use this route to bypass compatibility checks.
    /// The request cannot ask for a fresh start or a fallback command.
    ///
    /// The handler stops a still-running agent when this request carries
    /// consent, reaps the prior run's descendants, relaunches into the
    /// session's own terminal when it survived, and replies
    /// `SessionRestarted`. Every refusal it can make — no resumable
    /// conversation, a working agent without consent, a vanished or
    /// repointed working directory — leaves the session untouched.
    RestartSession {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_agent_instance: Option<String>,
        /// Independent of `stop_if_running`. A batch can never authorize
        /// autonomous work, even if the request supplies this field.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        goal_consent: Option<ResumeGoalConsent>,
        /// A queued Restart/Replace must still find the session ended or
        /// missing its terminal. A single Restart can also act on live rows.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        bulk: bool,
        /// Use current consent for the session's resolved agent. A saved launch does not own the opt-in.
        #[serde(default, skip_serializing_if = "PersistentHookOptIns::is_empty")]
        setup_persistent_hooks: PersistentHookOptIns,
        /// As [`ControlMsg::CreateSession`]'s `extra_instructions`, for the relaunch.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        extra_instructions: Option<String>,
        req_id: u64,
        /// Explicitly enter this conversation once, with Restart with only.
        /// This bypasses the need for the session's own capture. Codex
        /// (Farhelm) still requires a matching capture on the host.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        named_start: Option<NamedConversationStart>,
        session_id: String,
        /// Explicit consent to stop a working agent before relaunching
        /// (`#[serde(default)]` false — the safe direction: an old-shaped
        /// or naive request never kills a working process by accident).
        /// R-ZHVGQ and R-2AHS7 require restart on a working agent to confirm before it
        /// stops it, and that confirmation has to be
        /// something the SUPERVISOR checks, not something the client
        /// merely promises: a client's `SessionInfo.status` is a
        /// snapshot from its last list or its own cached copy, and the
        /// agent can transition between "the user was shown a confirm
        /// dialog" and "the request actually arrives" (an agent's or the
        /// command line's action, the agent exiting or being launched in the
        /// interim).
        /// Missing consent returns [`ErrorKind::RestartNeedsStopConsent`]
        /// (R-CVRP0). Cached status cannot supply consent (R-2AHS7).
        #[serde(default)]
        stop_if_running: bool,
        /// Restart with: the ordinary launch to store and resume under (R-2S4A6).
        /// Its launch kind and agent type must match
        /// the stored launch's, and it is validated before anything is
        /// stopped. Absent means a plain restart with the stored launch.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        with: Option<SessionLaunch>,
        /// The stored launch the requester showed the user, or `None` for
        /// no precondition (protocol 41). When set, the supervisor refuses
        /// with `Conflict`, before stopping anything, unless the session's
        /// stored launch is exactly this, checked under the session's
        /// lifecycle claim so no Restart with can land between the check and
        /// the relaunch. The helm sets it for an agent's restart, whose
        /// approval card showed the launch: R-HFCDH has an approval carry out
        /// exactly what its card showed, and a Restart with from the GUI
        /// while the card waited would otherwise resume a launch the user
        /// never saw on it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_launch: Option<SessionLaunch>,
    },
    /// Success reply to `RestartSession`, shaped like `SessionCreated`:
    /// `session` carries the session's resulting state (including its
    /// freshly recomputed `restart_offer`) so a caller does not have to
    /// re-list to see it.
    SessionRestarted { req_id: u64, session: SessionInfo },
    /// Replace the main agent in place, leaving shell tabs alone.
    ReplaceAgent {
        req_id: u64,
        request: Box<ReplaceAgentRequest>,
    },
    /// A refusal also comes back here, so the caller can distinguish
    /// missing consent from a failure after the old agent stopped.
    AgentReplaced {
        req_id: u64,
        outcome: ReplaceOutcome,
    },
    /// Read back only the offer on the requesting connection's existing
    /// attachment. This is a precondition check, never a new viewer.
    ReadPermissionOffer {
        req_id: u64,
        session_id: String,
        binding: direct_agent::permissions::PermissionBinding,
    },
    PermissionOffered {
        req_id: u64,
        offer: Box<direct_agent::permissions::PermissionOffer>,
    },
    /// A separate operation keeps permission grants out of the opaque
    /// direct stream. The supervisor consumes the revision on admission.
    ChangePermission {
        req_id: u64,
        session_id: String,
        change: direct_agent::permissions::PermissionChange,
    },
    /// The host saved the request. The agent can still refuse the change.
    PermissionRecorded {
        req_id: u64,
        request: [u8; 16],
        session: SessionInfo,
    },
    /// Snapshot the target's display facts and whether any client has one of
    /// its terminals open. Full-authority only: session credentials must use
    /// the approved agent-request relay rather than inspecting targets directly.
    PromptTargetInfo { req_id: u64, session_id: String },
    /// Approval-time information, allowed to go stale while the user decides.
    /// `attached` includes terminal tabs, not just the agent's terminal.
    PromptTarget {
        req_id: u64,
        session: SessionInfo,
        attached: bool,
    },
    /// Deliver a validated prompt to a live supported agent through its TUI.
    /// The owning supervisor rechecks status and paste mode at handling time.
    /// This full-authority operation has no idempotency key: retrying sends again.
    PromptSession {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_agent_instance: Option<String>,
        req_id: u64,
        session_id: String,
        prompt: String,
    },
    /// Both paste and submit were confirmed delivered by the agent's
    /// terminal host; this says
    /// nothing about whether the agent has started or completed the
    /// requested work.
    SessionPrompted { req_id: u64 },
    /// Rename a session (PLAN_M5.md item 1) — R-6YE9T's v1 client-surface
    /// rename verb. The supervisor is the authority on accepted title text;
    /// clients carry it verbatim and render any refusal.
    ///
    /// Validation is supervisor-authoritative, and deliberately identical
    /// in shape to `CreateSession`'s explicit-title rule rather than a
    /// stricter rename-specific rule: a `title` containing any
    /// `char::is_control` character is refused `InvalidRequest` (the
    /// title is echoed into terminals by `tracing` consumers, so an
    /// embedded escape sequence would be terminal injection), and
    /// `title` is capped at create's existing 64 KiB field cap — same
    /// constant, same reason, keeping the `SessionRenamed` reply that
    /// echoes it back structurally deliverable. An empty `title` is
    /// accepted, exactly as an explicit empty title is on create:
    /// R-EGXWB names control characters as THE refusal for a supplied
    /// title, and rename inventing a stricter rule would be an asymmetry
    /// R-EGXWB nowhere asks for. There is likewise no U+FFFD
    /// sanitization here: sanitization exists for server-derived titles
    /// the caller never chose, and a rename is always caller data, so it
    /// gets the refuse-don't-rewrite treatment instead. Renaming a
    /// session that does not exist is `NotFound`.
    ///
    /// Concurrent renames are last-write-wins, with no version token:
    /// this is one mutable metadata field, both writers hold equal
    /// authority to set it, and optimistic concurrency for a label would
    /// add a conflict surface no user flow can hit deliberately — both
    /// callers get a success reply, and the store ends up holding
    /// whichever write lands last.
    RenameSession {
        req_id: u64,
        session_id: String,
        /// Sent verbatim: no trimming, no client-side validation. The
        /// supervisor's refusal text is the contract (see this variant's
        /// own docs above); duplicating its rules client-side would let
        /// them drift, and rewriting the caller's input before sending
        /// would be the same silently-altering-caller-data move the
        /// supervisor itself refuses to make.
        title: String,
        /// `Some` makes this an exact compare-and-mutate operation.
        /// The client's renames use `None`; agent rename always uses `Some`.
        expected_title: Option<String>,
    },
    /// Success reply to `RenameSession`, shaped like `SessionCreated` and
    /// `SessionRestarted` deliberately: the caller gets the authoritative
    /// answer back, not an ack it must follow with a fetch. `session` is
    /// built the same way `ListSessions` builds one — live-probed
    /// `status`, rediscovered `tabs`, the same cached `restart_offer` a list
    /// carries —
    /// never a stale stored row with the new title spliced in.
    /// `SessionInfo` is more than a stored title (see its own docs), and
    /// echoing the rest of it stale would hand the caller a `SessionInfo`
    /// that lies about everything but the one field this request changed.
    SessionRenamed { req_id: u64, session: SessionInfo },
    /// Open a terminal tab: a plain shell in the session's working
    /// directory, in a terminal host of its own (PLAN_M4.md item 2). Refused —
    /// with the session untouched — when the working directory has
    /// vanished (M3's restart precondition, same error shape), when the
    /// agent's terminal no longer exists (a rebooted session must be
    /// restarted first; a tab-only session is not a state this system
    /// has), when the agent's terminal cannot be read, and when the shell
    /// is already dead by reply time (its last words travel as the error
    /// detail — a launch that failed must not masquerade as a successful
    /// open holding a dead shell).
    OpenTab { req_id: u64, session_id: String },
    /// Success reply to `OpenTab`. The tab exists and its shell was alive
    /// when this was sent; attach it via `Attach` with
    /// `TerminalSelector::Tab`. Carries the `TabInfo` alone rather than a
    /// whole refreshed `SessionInfo` because opening a tab changes
    /// nothing else about the session — which also means this reply
    /// says nothing about order. A client that needs the tab's place in
    /// the strip, or the name of a tab without a stored number, reads
    /// the creation-ordered list from a refreshed `SessionInfo::tabs`.
    TabOpened { req_id: u64, tab: TabInfo },
    /// Close a terminal tab: kill its shell and every process it left
    /// behind (R-1TMAS: close "kills that shell and its processes" —
    /// daemonized children included), then end its terminal host. The reap
    /// runs in M2's stop
    /// ordering, scoped to the one tab (PLAN_M4.md item 2); the agent
    /// terminal and other tabs are untouched. An unknown `tab_id` is
    /// `NotFound`; closing a tab whose shell already exited still succeeds
    /// — like `StopSession`, "make sure nothing is running" already holds,
    /// and the terminal is ended either way.
    CloseTab {
        req_id: u64,
        session_id: String,
        tab_id: String,
    },
    /// Acknowledges `CloseTab`: sent only once the tab-scoped reap ran to
    /// completion and the tab's terminal is gone — `SessionStopped`'s
    /// honesty rule, per tab. A reap or teardown failure yields `Error`
    /// instead, never a false success.
    TabClosed { req_id: u64 },
    /// Attach to one of a session's terminals. The requester picks the
    /// (connection-unique) data channel; the supervisor sends the terminal's
    /// grid stream on it ([`grid`]): its catch-up, then live updates. R-CQ5K5's one-viewer
    /// rule is enforced per SESSION across all its terminals, grouped by
    /// `lease` (PLAN_M4.md item 3): an attach under a different lease
    /// detaches EVERY channel the previous lease held on this session,
    /// atomically — all old channels are detached before the new attach
    /// completes, so no interleaving where both leases hold terminals is
    /// ever observable. Each detached channel still gets its own
    /// `Detached` (there is deliberately no session-scoped takeover
    /// message: the losing client knows its own lease, and back-to-back
    /// `Detached`s sharing a reason coalesce into one banner client-side
    /// without any new vocabulary). An attach under the SAME lease
    /// replaces only the named terminal's channel — an ordinary
    /// reconnect.
    ///
    /// If the program exited with the alternate screen still showing,
    /// `cols` and `rows` describe only the viewer's window. The grid keeps
    /// its size at exit and the viewer scrolls to see the rest (R-7BF1B).
    Attach {
        req_id: u64,
        session_id: String,
        channel: u32,
        cols: u16,
        rows: u16,
        /// Which of the session's terminals to attach. `#[serde(default)]`
        /// is the agent terminal, so a request that says nothing means
        /// what every pre-M4 request meant — see [`TerminalSelector`].
        #[serde(default)]
        terminal: TerminalSelector,
        /// The client identity this attachment belongs to, minted by the
        /// CLIENT (one per session view instance) — not by the helm,
        /// because every client session view multiplexes over the helm's
        /// single supervisor connection, so connection identity cannot tell
        /// clients apart (the same fact that put `channel` on `Resize`).
        /// The supervisor groups a session's terminal channels by this
        /// value to enforce the session-scoped takeover described above.
        /// Version-6 clients must mint it high-entropy and non-empty
        /// (one random id per session-view instance): grouping is by
        /// bare equality, so a collision would fuse two session views into one
        /// lease and silently bypass the visible takeover. It is a
        /// CORRECTNESS mechanism, not an authentication boundary —
        /// anything that can speak this protocol already runs as the
        /// user (the unix socket is the auth boundary), so guessing a
        /// lease grants nothing an attacker did not have.
        /// `#[serde(default)]` (empty) preserves the pre-M4 reading: an
        /// un-leased attach is its own one-terminal client, so it both
        /// takes over everything and is taken over by anything — exactly
        /// the single-terminal semantics every older caller expects.
        #[serde(default)]
        lease: String,
        /// Refuse this attach instead of displacing another client
        /// (PLAN_M6.md item 7's auto-reconnect).
        ///
        /// The default — `false`, and therefore every pre-M6 caller — is
        /// the displacing attach the takeover rule above describes: last
        /// attach wins. `true` asks for the opposite trade, and exists
        /// because ONE caller cannot honestly make that claim: a client
        /// reconnecting after transport loss was not there to be told the
        /// session had been taken over (it had no socket to be told on),
        /// so its attach carries no user intent at all. A displacing
        /// automatic attach would silently take the session back from
        /// whoever legitimately holds it, which is the eviction loop the
        /// takeover latch exists to prevent — and worse than the latched
        /// case, because no one pressed anything.
        ///
        /// Refused with [`ErrorKind::TakenOver`], which is what lets a
        /// client treat the refusal as the ordinary takeover it is (older
        /// helms relayed it as [`DetachCode::TakenOver`]; the current helm
        /// never sends this attach); the
        /// message, [`ATTACH_REFUSED_TAKEN_OVER`], is display text only. A refusal installs nothing: the channel this attach named
        /// stays unattached and its caller must not send on it.
        ///
        /// "Owned" means the session-scoped rule already spelled out
        /// above: any attachment under a DIFFERENT lease, on any of this
        /// session's terminals. The client's OWN stale attachment — same
        /// lease, same terminal — is not ownership by anyone else and is
        /// replaced exactly as it always was, which is precisely what a
        /// reconnect after transport loss finds waiting for it.
        #[serde(default)]
        if_unowned: bool,
        /// The stream the requester expects on `channel`, which must be the terminal's own (R-HJEGZ): the
        /// session's kind's [`AgentKind::stream_kind`] for the agent's own terminal, and [`StreamKind::Grid`] for a
        /// tab. Required: a peer of this protocol always knows which stream it decodes.
        stream: StreamKind,
    },
    /// Attach accepted; `channel` now carries the stream `stream` names: the terminal's grid stream ([`grid`]) or a
    /// directly integrated agent's event stream ([`direct_agent`]). It echoes the attach's own `stream` (R-HJEGZ).
    /// Data frames on `channel` may arrive *before* this
    /// reply is processed — the supervisor starts the replay as soon as
    /// the attachment is installed — so a client must have the channel
    /// registered before it sends `Attach`, not after it sees `Attached`.
    Attached {
        /// Identity of the attached agent, absent for a first agent or a shell tab.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_instance: Option<String>,
        req_id: u64,
        channel: u32,
        stream: StreamKind,
    },
    /// Give up an attachment voluntarily. No reply, and no error if the
    /// channel was never attached or was already taken over: detach is
    /// idempotent so a client tearing down a closed terminal never has to
    /// reason about who won a race.
    Detach { channel: u32 },
    /// Unsolicited: this channel's attachment was taken over or torn down.
    ///
    /// Carry display text separately from the typed cause (R-PSX9S, see [`DetachCode`]).
    Detached {
        channel: u32,
        reason: String,
        code: DetachCode,
    },
    /// Unsolicited: this attach's initial catch-up is over — everything
    /// the supervisor is going to replay FOR THE ATTACH has been written to
    /// `channel`, and the live stream follows (PLAN_M5.md item 1).
    ///
    /// The contract in one sentence: **exactly once per attach that
    /// completes its catch-up**, after that attach's catch-up and before
    /// any live output. The catch-up is the grid stream's `hello`, `state`,
    /// screen and history ([`grid`], "Attach sequence"). That
    /// is a consequence of the attach-cutover contract (PLAN_M5.md item
    /// 2) rather than a best-effort claim — one task writes the catch-up,
    /// this marker, and then the live stream into one ordered pipe. A
    /// terminal whose program has ended is caught up like any other (its
    /// final screen and its history), and a terminal with no history still
    /// gets the fixed part first: `hello`, `state` and the screen.
    ///
    /// The qualifier is load-bearing: an attach whose catch-up is ENDED
    /// early never receives one. The attachment can be torn down wherever
    /// it happens to be, including between the `Attached` reply and the
    /// marker, and nothing is sent on a channel that no longer exists.
    /// There are two such endings and they look different to a client:
    ///
    /// - **Someone else ended it** — a takeover, a delete, a stall, the
    ///   terminal's own end. A [`ControlMsg::Detached`] for the channel
    ///   reports it, and that notice ends the catch-up phase whether or
    ///   not a marker preceded it.
    /// - **This client ended it** with [`ControlMsg::Detach`]. Nothing
    ///   comes back at all — the initiator already knows — so a client
    ///   must stop expecting a marker on a channel it detached itself.
    ///
    /// Either way, a presentation that waits for the marker ALONE hides a
    /// terminal forever on exactly these paths.
    ///
    /// There is deliberately no marker outside an attach: it describes the
    /// catch-up phase of ONE attachment, not a property of the session, so
    /// a second attach to the same terminal gets its own marker and a
    /// takeover's incumbent never sees the replacement's.
    ///
    /// One boundary is drawn deliberately narrow: "the live stream follows"
    /// does not promise history can never appear on this channel again. A grid
    /// stream sends its history again after a `history_reset`: when history
    /// changed shape (a resize, an erasure, a restored emulator or a redefined
    /// palette entry), or when the viewer fell so far behind that lines it was
    /// owed were evicted ([`grid`], "History" and "Flow control"). That resend
    /// comes with no `ReplayComplete` of its own. The marker bounds the
    /// attach's catch-up, not every catch-up the attachment will ever perform;
    /// recovery presentation is explicitly outside M5's scope (PLAN_M5.md
    /// scopes REATTACH presentation), and a consumer that assumed everything
    /// after the marker is fresh would misrender exactly those paths.
    ///
    /// The emitting side is the supervisor's attach cutover (PLAN_M5.md
    /// item 2). The contract is stated HERE because the wire vocabulary is
    /// where every implementation and test points.
    ///
    /// ## Why a control message, not an in-band byte sentinel
    ///
    /// The alternative — a sentinel inside the data stream itself — was
    /// rejected (PLAN_M5.md item 1, when attachments still carried the
    /// program's raw bytes, where any sentinel could be forged by output the
    /// agent printed). A control message keeps the data channel's content
    /// purely the terminal's: it travels its own channel-0 JSON path, never
    /// mixed into the data it describes. Its POSITION in the combined
    /// control-and-data stream is its whole meaning, and that needs no new
    /// ordering machinery anywhere — the supervisor writes replay data frames
    /// and then this message into one pipe, the helm demultiplexes that pipe
    /// sequentially, and one WebSocket's messages arrive in the order they were
    /// sent, so every hop already preserves the ordering this message depends
    /// on.
    ///
    /// Consumers must not branch anything but PRESENTATION on this
    /// message: it drives exactly one transition — a terminal's catch-up
    /// phase ending — and no session, lifecycle, or other client
    /// behavior may key off it (PLAN_M5.md's scope explicitly rules this
    /// out).
    ReplayComplete { channel: u32 },
    /// Supervisor to client: something a user can see about this host's
    /// sessions has changed, so a client showing them should list them again
    /// now rather than on its next poll. Content-free on purpose: the hint
    /// says only THAT something changed, and the client learns what through
    /// its ordinary `ListSessions` round trip. Much of a listed row is
    /// derived as the reply is built (tabs, status, the restart offer), so
    /// pushing rows or deltas would need a detector and a snapshot for every
    /// such field, and a missed one would leave a client wrong with nothing
    /// to correct it.
    ///
    /// Sent on every connection registered as a helm link, which since
    /// protocol 73 means the owning helm's connections only, and ignored by
    /// a connection that does not show sessions. The supervisor sends one only
    /// when a user-visible value actually changed, never merely because a
    /// listing was served, so hints and the refreshes they cause cannot feed
    /// each other; it coalesces bursts into at most one hint per short gap.
    /// It never blocks on a connection's full writer queue, and since
    /// protocol 95 it never drops the hint either: the connection owes it and
    /// is retried shortly, which is what lets a helm poll only every thirty
    /// seconds, as a backstop for a change no hint reports.
    ///
    /// Protocol 33.
    SessionsChanged,
    /// Set the dimensions of the terminal `channel` is attached to (the
    /// session's agent terminal or one of its tabs, whichever that
    /// attachment named). The target comes from `channel` alone;
    /// `session_id` is only a cross-check, and a resize whose channel
    /// belongs to another session is ignored. Fire-and-forget: no `req_id`,
    /// no reply, and the supervisor ignores it unless `channel` is a live
    /// attachment of `session_id` on the sending connection — otherwise a
    /// resize still in flight from a client that just lost a takeover would
    /// reflow the winner's terminal. `channel` is what makes that
    /// enforceable when several clients multiplex over one connection (every
    /// client session view rides the helm's single supervisor connection, so
    /// connection identity alone cannot tell them apart). A grid terminal
    /// ignores a resize to the size it already has ([`grid`], "Client to
    /// supervisor"). While an exited program's alternate screen is
    /// showing, the supervisor keeps the latest request and applies it
    /// only if that screen closes.
    Resize {
        session_id: String,
        channel: u32,
        cols: u16,
        rows: u16,
    },
    /// The attachment's viewer cannot keep up: stop sending this
    /// attachment's output until a matching `ResumeOutput`. Watermark
    /// flow control (PLAN_M2_5.md). The helm sends it once its own queue for
    /// the attachment passes a mark, since the grid client applies messages
    /// as they arrive and sends no pause of its own. A paused grid stream is
    /// sent no terminal output until the resume, history included, beyond
    /// finishing an update already under way; then it sends one screen
    /// update to the current screen and the history lines it is owed
    /// ([`grid`], "Flow control").
    ///
    /// An attachment that stays paused past the supervisor's
    /// stall timeout is ended as stalled ([`DETACH_REASON_STALLED`]), which
    /// is what ends a viewer that stopped reading. Fire-and-forget like
    /// `Resize`, and `channel` exists for exactly `Resize`'s reason: see
    /// that variant's doc comment for why the supervisor must be able to
    /// ignore a pause still in flight from a client that just lost this
    /// attachment's takeover.
    PauseOutput { channel: u32 },
    /// The viewer has caught up (the helm's queue for it has drained to its
    /// resume mark); output may flow again. Pairs
    /// with `PauseOutput` and shares its rationale for carrying `channel`
    /// (see `Resize`'s doc comment) and its fire-and-forget shape.
    ResumeOutput { channel: u32 },
    /// Start an attachment upload into a session's attachments directory
    /// (PLAN_M4.md items 1 and 4). The requester picks a
    /// connection-unique data channel — `Attach`'s convention, but the
    /// bytes flow the OTHER way (client toward supervisor), and the
    /// ordering contract is simpler than `Attach`'s
    /// register-before-request rule because nothing can arrive early
    /// here: choose an unused non-zero channel, send this, wait for
    /// `UploadStarted`, and only then send chunks. `filename` is a
    /// proposal: the supervisor reduces it to a shell-safe basename,
    /// generates a fallback name when nothing survives sanitizing — an
    /// empty proposal, or one that reduces to nothing or to the reserved
    /// path components `.` and `..`, is NEVER a refusal, because R-9A5T9
    /// rejects only directories, not files for their names — and
    /// resolves collisions; only `UploadCommitted` says what path
    /// actually published. `size` is a declaration the commit verifies
    /// byte-for-byte — a mismatch publishes nothing. What DOES refuse a
    /// begin: an unknown session, channel 0 (the control channel), a
    /// channel already in use, and the receiver's admission bound — an
    /// implementation may cap concurrent uploads per connection, and a
    /// begin past that cap is an ordinary correlated `Error`, which
    /// bounds aggregate temp files and window memory the way
    /// [`UPLOAD_WINDOW_BYTES`] bounds a single transfer.
    BeginUpload {
        req_id: u64,
        session_id: String,
        channel: u32,
        filename: String,
        size: u64,
    },
    /// Upload accepted: data frames may flow on `channel`, in chunks of
    /// at most [`UPLOAD_CHUNK_BYTES`], subject to the credit window.
    /// This reply IS the initial credit — it grants
    /// [`UPLOAD_WINDOW_BYTES`] from a cumulative baseline of zero, so
    /// the sender never waits for a first ack that the receiver is
    /// waiting to send until data arrives (the deadlock an implicit
    /// baseline would invite). A refused begin (see `BeginUpload` for
    /// the refusal set — filenames are never in it) is `Error`, and
    /// nothing was created on disk.
    UploadStarted { req_id: u64, channel: u32 },
    /// Unsolicited receiver progress: `received` is the CUMULATIVE byte
    /// count safely written so far on `channel`. Two jobs in one message
    /// (PLAN_M4.md items 1 and 4): it extends the sender's credit window,
    /// and it is the per-hop progress evidence the stall detection
    /// watches — a window that stays open with no advancing ack is
    /// exactly what "stopped making progress" means. Both jobs put
    /// obligations on the receiver's cadence: acks must advance
    /// promptly as bytes are written (per chunk, or batched no coarser
    /// than a fraction of the window) and must not queue behind bulk
    /// frames, or a healthy transfer stalls on credit and a healthy
    /// receiver gets declared stalled by the sender's own timeout.
    /// Validity is part of the contract, not left to good faith:
    /// `received` is monotonic, never exceeds the bytes actually sent,
    /// and never exceeds `BeginUpload`'s declared `size` — a violating
    /// ack is a protocol error the sender answers by aborting the
    /// transfer, and window arithmetic is checked so no ack value can
    /// overflow it.
    UploadAck { channel: u32, received: u64 },
    /// All bytes sent; publish the file. The supervisor verifies the
    /// received count against `BeginUpload`'s declared `size`, fsyncs,
    /// and publishes atomically WITHOUT CLOBBERING (item 4's atomicity
    /// tier): the staged file is `link`ed to the first candidate name
    /// that is not already taken, so two concurrent uploads proposing one
    /// filename both publish under distinct paths and neither can replace
    /// an existing attachment. A plain rename would satisfy the atomicity
    /// requirement and violate that one. The reply is
    /// `UploadCommitted` only for a file that actually published. Every
    /// failure AT commit — size mismatch, a link or fsync error, the
    /// session's deletion winning the race — is a correlated `Error`. When
    /// the publication itself failed (a link or fsync error, so nothing was
    /// stored), `UploadAborted` with the same text goes out before that
    /// `Error`: both failures are `ErrorKind::Internal`, and the abort is
    /// what tells this one from an unknown completion.
    /// Definite prepublication failures attempt staging cleanup. If the
    /// final publication wait is interrupted, completion is unknown: a
    /// complete attachment may remain without an acknowledged path.
    /// It has ordinary retention until session deletion, not cleanup on
    /// startup or Stop. Retrying may create another copy; there
    /// is no rollback or deduplication. A torn or partial file is never
    /// observable at the published path. Failures BEFORE commit are not
    /// this message's to report: they already tore the channel down as
    /// `UploadAborted`, and a commit naming a channel that no longer
    /// carries an upload is itself an `Error`.
    CommitUpload { req_id: u64, channel: u32 },
    /// The upload published. `path` is the RAW absolute host-side path —
    /// UTF-8 by the module-level path contract (a non-UTF-8 publish path
    /// fails the commit, never lossy-converts), but otherwise
    /// unescaped: the FILENAME component is shell-safe by item 4's
    /// sanitizing, while the parent directory is whatever the state dir
    /// is, spaces and all. How it enters the terminal (the text-paste
    /// code path, and any insertion-time escaping) is the client's
    /// contract, decided where insertion lives (PLAN_M4.md item 7) —
    /// this field just promises the true path, exactly as the
    /// filesystem knows it.
    UploadCommitted { req_id: u64, path: String },
    /// Abandon an upload. Fire-and-forget and idempotent like `Detach`,
    /// and for the same reason: a client tearing down (a cancelled drop,
    /// a closed view) must never have to reason about who won a race
    /// against a concurrent abort or completion. The receiver drops the
    /// channel and attempts staging cleanup. This does not stop or roll
    /// back final publication already in progress; see `CommitUpload`.
    AbortUpload { channel: u32 },
    /// Unsolicited: the receiver gave up on this upload, published
    /// nothing and no longer can. This is the
    /// outcome for receiver-side failures BEFORE commit — the stall
    /// timeout ([`UPLOAD_ABORT_REASON_STALLED`]), the session deleted
    /// mid-transfer, a storage or write error while streaming, an
    /// oversized or otherwise invalid chunk — because once
    /// `UploadStarted` answered the begin, no pending `req_id` exists
    /// for an `Error` to correlate with, and `channel` is the only
    /// identity that can name one of several concurrent transfers. It
    /// also precedes the commit's `Error` when a commit was already
    /// queued behind such a failure, and when the publication itself
    /// failed (see `CommitUpload`).
    /// `Detached`'s shape and philosophy, including deliberately NO
    /// `ErrorKind` field: `reason` is a small open-ended set of
    /// user-legible strings the client renders verbatim in its
    /// upload-failure surface, never a coded enum it branches on — every
    /// abort means the same thing to a client (show the reason, insert
    /// nothing), so a classification would be dead weight on the wire.
    ///
    /// The helm relies on "published nothing": it reports an upload that
    /// this message ended as definitely not stored (R-69QAJ). So this is
    /// never the outcome of an interrupted final-publication wait,
    /// which is only a correlated `Error` with unknown completion (see
    /// `CommitUpload`). The receiver's own staging file is a weaker
    /// promise: its removal is ATTEMPTED (and retried) before this
    /// message is sent, but a removal can fail for reasons no
    /// implementation can overrule — a read-only mount, a filesystem
    /// error — and what survives such a failure is a file in the
    /// receiver's private staging area, which its next startup
    /// reconciles. Neither case is visible to the client, and neither
    /// affects the published path.
    UploadAborted { channel: u32, reason: String },
    /// A question asked by an agent from inside its own session, on its
    /// way to the helm — `PROTOCOL_VERSION` 13's whole addition, and the
    /// first request shape on this protocol that also travels
    /// supervisor→helm.
    ///
    /// ## Why the message exists at all
    ///
    /// The mental model the user has is that the agent is talking to the
    /// HELM — the thing they are looking at, which knows the whole fleet.
    /// The agent cannot: a session runs on a host that has no route,
    /// address, or credential back to the machine the helm runs on, and
    /// inventing one would mean every host dialling out to a laptop. What
    /// the session CAN reach is its own supervisor's socket, over the
    /// per-session credential it already holds for `farhelm spawn`. So the
    /// supervisor proxies: it accepts this message from a
    /// session-authenticated peer and re-sends it up the helm↔supervisor
    /// control connection, unchanged apart from the `req_id`.
    ///
    /// ## The same shape on both legs, two `req_id` namespaces
    ///
    /// CLI→supervisor and supervisor→helm carry this identical variant.
    /// `req_id` is minted by whoever SENDS the leg — the CLI on the first,
    /// the supervisor's own counter on the second — because a `req_id` has
    /// only ever meant "correlates with request N on THIS connection", and
    /// two connections' numbering spaces are unrelated. The relay holds the
    /// mapping between them for the life of one round trip.
    ///
    /// ## Authorization
    ///
    /// `session_id` must equal the session the connection authenticated as.
    /// It is carried explicitly rather than inferred so that the far end —
    /// the helm, which never sees the credential — can still say which
    /// session is asking, which is what makes `current` answerable on the
    /// replies below. A mismatch is [`ErrorKind::Unauthorized`]: a
    /// credential for one session is not authority to ask questions as
    /// another.
    ///
    /// ## Failure vocabulary
    ///
    /// Refusals ride in [`ControlMsg::AgentResponse`]'s outcome rather than
    /// as a bare `Error`, so one reply shape covers both legs and the CLI
    /// has exactly one thing to decode. Two kinds are specific to this
    /// exchange (R-8K281, R-56C4C, R-66SF7):
    /// [`ErrorKind::Unavailable`] normally means nothing is holding the
    /// request (no helm connected, its connection died before queueing or on a
    /// non-mutating request, the request could not be queued, the helm is
    /// starting up or shutting down, or a supervisor refused it before doing
    /// anything — listings are safe to repeat, while links and notify can
    /// open a second page or send a duplicate alert), while
    /// [`ErrorKind::Timeout`] means the request was queued and no usable
    /// answer arrived in time (or the link died after queueing a mutation), so
    /// it may or may not have reached the helm and the outcome is unknown.
    AgentRequest {
        /// The supervisor supplies both fields on the second leg.
        /// A CLI can't choose which agent's authority to use.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_instance: Option<String>,
        generation: i64,
        req_id: u64,
        /// The session asking — always the connection's own authenticated
        /// session on the first leg; carried forward verbatim on the
        /// second.
        session_id: String,
        request: AgentVerb,
    },
    /// The answer to an [`ControlMsg::AgentRequest`], carrying either the
    /// reply or the refusal (see [`AgentOutcome`]).
    ///
    /// A reply for `reply_req_id`'s purposes on BOTH legs: the helm sends
    /// it to the supervisor under the supervisor's `req_id`, and the
    /// supervisor re-sends it to the asking session under the session's.
    AgentResponse { req_id: u64, outcome: AgentOutcome },
    /// A request failed, or (with `req_id` 0) something went wrong that no
    /// request is waiting on. `message` is meant for the user verbatim —
    /// R-0GZCQ requires concrete, actionable errors, so it travels
    /// unabridged from the supervisor to the client.
    Error {
        /// A keyed create durably failed with no surviving session or checkout.
        /// False is deliberately inconclusive: it must not retire an unresolved
        /// key. Only the create reply path can establish this proof.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        create_unaccepted: bool,
        /// On an Unavailable reply to Attach, waiting alone won't cure the
        /// problem described by `message`. This affects the explanation only.
        /// A peer can omit the field even if the problem needs intervention.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lasting_refusal: bool,
        /// 0 when the error is not tied to a specific request.
        req_id: u64,
        message: String,
        /// Coarse classification an HTTP-facing caller can map to a status
        /// code without parsing `message` (see [`ErrorKind`]).
        kind: ErrorKind,
    },
}

impl ControlMsg {
    /// A hello with only version and role, suitable for local tools and
    /// test peers that have neither a host nor a helm identity to report.
    pub fn hello(role: &str) -> ControlMsg {
        ControlMsg::Hello {
            database_schema: None,
            protocol_version: PROTOCOL_VERSION,
            build_version: BUILD_VERSION.to_string(),
            role: role.to_string(),
            host_identity: None,
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        }
    }

    /// The request this message is a REPLY to, or `None` if it is not a
    /// reply at all.
    ///
    /// What a demultiplexer needs to know before it hands a message to
    /// whoever is waiting on a `req_id`. Living here rather than in each
    /// client is what keeps that decision in step with the enum: a reply
    /// variant added beside its request, in this file, is one edit away
    /// from being routed, instead of silently hanging every caller whose
    /// or-pattern was never extended.
    ///
    /// **The match below is exhaustive on purpose — no wildcard arm.** That
    /// is the enforcement, and it is why this method is worth having at
    /// all. A `_ => None` would classify a newly added reply variant as
    /// "not a reply", which is precisely the silent hang this exists to
    /// prevent, and no test could catch it without re-deriving the variant
    /// list somewhere else. Listing every variant makes adding one a
    /// compile error HERE, at the moment someone must decide what it is.
    ///
    /// **`None` for REQUESTS, even though most of them carry a `req_id`.**
    /// That is the whole point of the distinction and not an oversight:
    /// `req_id` means "this correlates with request N" in both directions,
    /// so a peer that echoed a `CreateSession` back — through malice, a
    /// crossed connection, or a loopback bug — would otherwise be handed to
    /// the caller as if it were that request's ANSWER. Direction is not on
    /// the wire; it is only ever inferable from the message type, which is
    /// exactly what this method encodes.
    ///
    /// `Error` counts as a reply because it is the failure form of every
    /// request — but it is also the ONE message that can arrive
    /// uncorrelated, and it says so with `req_id` 0 (see that variant's
    /// docs). That convention is `Error`'s alone: the other unsolicited
    /// messages carry no `req_id` field at all and correlate by `channel`.
    /// It is deliberately not special-cased here, because "is this a reply"
    /// and "is this reply anybody's" are separate questions and only the
    /// caller holding the pending-request table can answer the second.
    pub fn reply_req_id(&self) -> Option<u64> {
        match self {
            ControlMsg::BrowserForwardingSet { req_id }
            | ControlMsg::CredentialFileSynced { req_id }
            | ControlMsg::CredentialFileBehind { req_id, .. }
            | ControlMsg::CredentialFileReplaced { req_id }
            | ControlMsg::FileStat { req_id, .. }
            | ControlMsg::DownloadStarted { req_id, .. }
            | ControlMsg::TcpRelayStarted { req_id, .. }
            | ControlMsg::TcpTunnelPortsClaimed { req_id }
            | ControlMsg::SessionCreated { req_id, .. }
            | ControlMsg::AgentReplacementRetained { req_id, .. }
            | ControlMsg::GithubCheckoutReconciled { req_id, .. }
            | ControlMsg::SessionList { req_id, .. }
            | ControlMsg::DirectoryListing { req_id, .. }
            | ControlMsg::CheckoutTrashListed { req_id, .. }
            | ControlMsg::CheckoutCachesCleared { req_id, .. }
            | ControlMsg::CheckoutTrashDeleted { req_id, .. }
            | ControlMsg::GithubCheckoutPreviewed { req_id, .. }
            | ControlMsg::SessionStopped { req_id, .. }
            | ControlMsg::SessionDeleted { req_id, .. }
            | ControlMsg::SessionDeletedOrSealed { req_id, .. }
            | ControlMsg::SessionRestarted { req_id, .. }
            | ControlMsg::ResumeGoalInspected { req_id, .. }
            | ControlMsg::PermissionOffered { req_id, .. }
            | ControlMsg::PermissionRecorded { req_id, .. }
            | ControlMsg::PromptTarget { req_id, .. }
            | ControlMsg::SessionPrompted { req_id }
            | ControlMsg::SessionRenamed { req_id, .. }
            | ControlMsg::Attached { req_id, .. }
            | ControlMsg::AgentReplaced { req_id, .. }
            | ControlMsg::TabOpened { req_id, .. }
            | ControlMsg::TabClosed { req_id, .. }
            | ControlMsg::UploadStarted { req_id, .. }
            | ControlMsg::UploadCommitted { req_id, .. }
            // A reply on BOTH legs of the relay: the helm answers the
            // supervisor's upcall with it, and the supervisor answers the
            // asking session with it. Nothing distinguishes the two here,
            // and nothing needs to — each side completes it against its own
            // pending table.
            | ControlMsg::AgentResponse { req_id, .. }
            | ControlMsg::Error { req_id, .. } => Some(*req_id),
            // Requests are listed one by one rather than swept up by a
            // wildcard: each is a message a hostile or confused peer could
            // echo back, and this `None` is what stops that echo from being
            // delivered as an answer.
            ControlMsg::SetBrowserForwarding { .. }
            | ControlMsg::SyncCredentialFile { .. }
            | ControlMsg::StatFile { .. }
            | ControlMsg::BeginDownload { .. }
            | ControlMsg::BeginTcpRelay { .. }
            | ControlMsg::ClaimTcpTunnelPorts { .. }
            | ControlMsg::BeginAcceptedTcpRelay { .. }
            | ControlMsg::CreateSession { .. }
            | ControlMsg::ReconcileGithubCheckout { .. }
            | ControlMsg::ListSessions { .. }
            | ControlMsg::BrowseDirectory { .. }
            | ControlMsg::ListCheckoutTrash { .. }
            | ControlMsg::ClearCheckoutCaches { .. }
            | ControlMsg::DeleteCheckoutTrash { .. }
            | ControlMsg::GithubCheckoutPreview { .. }
            | ControlMsg::StopSession { .. }
            | ControlMsg::DeleteSession { .. }
            | ControlMsg::DeleteReplacedSession { .. }
            | ControlMsg::DeleteSessionOrSeal { .. }
            | ControlMsg::RestartSession { .. }
            | ControlMsg::ReplaceAgent { .. }
            | ControlMsg::InspectResumeGoal { .. }
            | ControlMsg::ReadPermissionOffer { .. }
            | ControlMsg::ChangePermission { .. }
            | ControlMsg::PromptTargetInfo { .. }
            | ControlMsg::PromptSession { .. }
            | ControlMsg::RenameSession { .. }
            | ControlMsg::OpenTab { .. }
            | ControlMsg::CloseTab { .. }
            | ControlMsg::Attach { .. }
            | ControlMsg::BeginUpload { .. }
            | ControlMsg::CommitUpload { .. }
            // A request, in both directions it travels. Classifying it as
            // a reply would let a helm's echo of an upcall complete the
            // supervisor's own pending entry for it.
            | ControlMsg::AgentRequest { .. } => None,
            // The handshake, and the channel-correlated events: nothing
            // here has a `req_id` field to return in the first place.
            ControlMsg::DownloadAck { .. }
            | ControlMsg::TcpRelayAck { .. }
            | ControlMsg::TcpRelayEof { .. }
            | ControlMsg::TcpTunnelAccepted { .. }
            | ControlMsg::RejectTcpTunnel { .. }
            | ControlMsg::CloseTcpRelay { .. }
            | ControlMsg::TcpRelayEnded { .. }
            | ControlMsg::AbortDownload { .. }
            | ControlMsg::DownloadEnded { .. }
            | ControlMsg::Hello { .. }
            | ControlMsg::Detach { .. }
            | ControlMsg::Detached { .. }
            | ControlMsg::ReplayComplete { .. }
            | ControlMsg::SessionsChanged
            | ControlMsg::Resize { .. }
            | ControlMsg::PauseOutput { .. }
            | ControlMsg::ResumeOutput { .. }
            | ControlMsg::UploadAck { .. }
            | ControlMsg::AbortUpload { .. }
            | ControlMsg::UploadAborted { .. } => None,
        }
    }

    /// The request id a server must correlate a refusal with.
    ///
    /// Restricted peers are rejected before ordinary dispatch. Keeping the
    /// request classification here lets that authorization gate answer the
    /// caller instead of sending an uncorrelated error that would leave its
    /// request waiting forever.
    pub fn request_req_id(&self) -> Option<u64> {
        match self {
            ControlMsg::SetBrowserForwarding { req_id, .. }
            | ControlMsg::SyncCredentialFile { req_id, .. }
            | ControlMsg::StatFile { req_id, .. }
            | ControlMsg::BeginDownload { req_id, .. }
            | ControlMsg::BeginTcpRelay { req_id, .. }
            | ControlMsg::ClaimTcpTunnelPorts { req_id, .. }
            | ControlMsg::BeginAcceptedTcpRelay { req_id, .. }
            | ControlMsg::CreateSession { req_id, .. }
            | ControlMsg::ReconcileGithubCheckout { req_id, .. }
            | ControlMsg::ListSessions { req_id, .. }
            | ControlMsg::BrowseDirectory { req_id, .. }
            | ControlMsg::ListCheckoutTrash { req_id, .. }
            | ControlMsg::ClearCheckoutCaches { req_id, .. }
            | ControlMsg::DeleteCheckoutTrash { req_id, .. }
            | ControlMsg::GithubCheckoutPreview { req_id, .. }
            | ControlMsg::StopSession { req_id, .. }
            | ControlMsg::DeleteSession { req_id, .. }
            | ControlMsg::DeleteReplacedSession { req_id, .. }
            | ControlMsg::DeleteSessionOrSeal { req_id, .. }
            | ControlMsg::RestartSession { req_id, .. }
            | ControlMsg::ReplaceAgent { req_id, .. }
            | ControlMsg::InspectResumeGoal { req_id, .. }
            | ControlMsg::ReadPermissionOffer { req_id, .. }
            | ControlMsg::ChangePermission { req_id, .. }
            | ControlMsg::PromptTargetInfo { req_id, .. }
            | ControlMsg::PromptSession { req_id, .. }
            | ControlMsg::RenameSession { req_id, .. }
            | ControlMsg::OpenTab { req_id, .. }
            | ControlMsg::CloseTab { req_id, .. }
            | ControlMsg::Attach { req_id, .. }
            | ControlMsg::BeginUpload { req_id, .. }
            | ControlMsg::CommitUpload { req_id, .. }
            // Named here so the supervisor's restricted-admission gate can
            // correlate its refusal — an uncorrelated one would leave the
            // asking `farhelm agent` waiting on a reply that never comes.
            | ControlMsg::AgentRequest { req_id, .. } => Some(*req_id),
            ControlMsg::BrowserForwardingSet { .. }
            | ControlMsg::CredentialFileSynced { .. }
            | ControlMsg::CredentialFileBehind { .. }
            | ControlMsg::CredentialFileReplaced { .. }
            | ControlMsg::FileStat { .. }
            | ControlMsg::DownloadStarted { .. }
            | ControlMsg::TcpRelayStarted { .. }
            | ControlMsg::TcpTunnelPortsClaimed { .. }
            | ControlMsg::TcpTunnelAccepted { .. }
            | ControlMsg::RejectTcpTunnel { .. }
            | ControlMsg::TcpRelayEof { .. }
            | ControlMsg::TcpRelayAck { .. }
            | ControlMsg::CloseTcpRelay { .. }
            | ControlMsg::TcpRelayEnded { .. }
            | ControlMsg::DownloadAck { .. }
            | ControlMsg::AbortDownload { .. }
            | ControlMsg::DownloadEnded { .. }
            | ControlMsg::Hello { .. }
            | ControlMsg::GithubCheckoutReconciled { .. }
            | ControlMsg::SessionCreated { .. }
            | ControlMsg::AgentReplacementRetained { .. }
            | ControlMsg::SessionList { .. }
            | ControlMsg::DirectoryListing { .. }
            | ControlMsg::CheckoutTrashListed { .. }
            | ControlMsg::CheckoutCachesCleared { .. }
            | ControlMsg::CheckoutTrashDeleted { .. }
            | ControlMsg::GithubCheckoutPreviewed { .. }
            | ControlMsg::SessionStopped { .. }
            | ControlMsg::SessionDeleted { .. }
            | ControlMsg::SessionDeletedOrSealed { .. }
            | ControlMsg::SessionRestarted { .. }
            | ControlMsg::ResumeGoalInspected { .. }
            | ControlMsg::PermissionOffered { .. }
            | ControlMsg::PermissionRecorded { .. }
            | ControlMsg::PromptTarget { .. }
            | ControlMsg::SessionPrompted { .. }
            | ControlMsg::SessionRenamed { .. }
            | ControlMsg::Attached { .. }
            | ControlMsg::AgentReplaced { .. }
            | ControlMsg::TabOpened { .. }
            | ControlMsg::TabClosed { .. }
            | ControlMsg::UploadStarted { .. }
            | ControlMsg::UploadCommitted { .. }
            | ControlMsg::AgentResponse { .. }
            | ControlMsg::Error { .. }
            | ControlMsg::Detach { .. }
            | ControlMsg::Detached { .. }
            | ControlMsg::ReplayComplete { .. }
            | ControlMsg::SessionsChanged
            | ControlMsg::Resize { .. }
            | ControlMsg::PauseOutput { .. }
            | ControlMsg::ResumeOutput { .. }
            | ControlMsg::UploadAck { .. }
            | ControlMsg::AbortUpload { .. }
            | ControlMsg::UploadAborted { .. } => None,
        }
    }

    /// This message's variant name, and NOTHING from its payload.
    ///
    /// Exists for diagnostics that outlive the message and travel to
    /// somewhere the message itself must not go. A `{msg:?}` rendering is
    /// unbounded — a `SessionList` legitimately reaches megabytes, past
    /// [`MAX_FRAME_LEN`] once it is quoted inside another frame — and it is
    /// also indiscriminate, printing fields (a session's raw invocation
    /// argv, its cwd) that the agent-facing surfaces deliberately redact.
    /// The variant name carries the whole of what a "the peer answered the
    /// wrong thing" diagnostic actually needs and none of the risk; see
    /// `farhelm_helm::SupervisorTransportError::SentWrongReply`, which is
    /// rendered into an error chain that ends up in an agent's terminal.
    ///
    /// The match is exhaustive with no wildcard arm, for the same reason
    /// [`Self::reply_req_id`]'s is: a new variant must be a compile error
    /// here rather than silently reporting itself as something else. The
    /// names are the RUST identifiers, not the snake_case `type` tag on the
    /// wire — these strings are read by humans debugging a peer, and the
    /// identifier is what they will grep for.
    pub fn variant_name(&self) -> &'static str {
        match self {
            ControlMsg::BeginTcpRelay { .. } => "BeginTcpRelay",
            ControlMsg::ClaimTcpTunnelPorts { .. } => "ClaimTcpTunnelPorts",
            ControlMsg::TcpTunnelPortsClaimed { .. } => "TcpTunnelPortsClaimed",
            ControlMsg::TcpTunnelAccepted { .. } => "TcpTunnelAccepted",
            ControlMsg::BeginAcceptedTcpRelay { .. } => "BeginAcceptedTcpRelay",
            ControlMsg::RejectTcpTunnel { .. } => "RejectTcpTunnel",
            ControlMsg::TcpRelayEof { .. } => "TcpRelayEof",
            ControlMsg::TcpRelayStarted { .. } => "TcpRelayStarted",
            ControlMsg::TcpRelayAck { .. } => "TcpRelayAck",
            ControlMsg::CloseTcpRelay { .. } => "CloseTcpRelay",
            ControlMsg::TcpRelayEnded { .. } => "TcpRelayEnded",
            ControlMsg::SetBrowserForwarding { .. } => "SetBrowserForwarding",
            ControlMsg::BrowserForwardingSet { .. } => "BrowserForwardingSet",
            ControlMsg::SyncCredentialFile { .. } => "SyncCredentialFile",
            ControlMsg::CredentialFileSynced { .. } => "CredentialFileSynced",
            ControlMsg::CredentialFileBehind { .. } => "CredentialFileBehind",
            ControlMsg::CredentialFileReplaced { .. } => "CredentialFileReplaced",
            ControlMsg::StatFile { .. } => "StatFile",
            ControlMsg::FileStat { .. } => "FileStat",
            ControlMsg::BeginDownload { .. } => "BeginDownload",
            ControlMsg::DownloadStarted { .. } => "DownloadStarted",
            ControlMsg::DownloadAck { .. } => "DownloadAck",
            ControlMsg::AbortDownload { .. } => "AbortDownload",
            ControlMsg::DownloadEnded { .. } => "DownloadEnded",
            ControlMsg::Hello { .. } => "Hello",
            ControlMsg::CreateSession { .. } => "CreateSession",
            ControlMsg::SessionCreated { .. } => "SessionCreated",
            ControlMsg::AgentReplacementRetained { .. } => "AgentReplacementRetained",
            ControlMsg::ListSessions { .. } => "ListSessions",
            ControlMsg::SessionList { .. } => "SessionList",
            ControlMsg::BrowseDirectory { .. } => "BrowseDirectory",
            ControlMsg::ListCheckoutTrash { .. } => "ListCheckoutTrash",
            ControlMsg::ClearCheckoutCaches { .. } => "ClearCheckoutCaches",
            ControlMsg::CheckoutCachesCleared { .. } => "CheckoutCachesCleared",
            ControlMsg::CheckoutTrashListed { .. } => "CheckoutTrashListed",
            ControlMsg::DeleteCheckoutTrash { .. } => "DeleteCheckoutTrash",
            ControlMsg::CheckoutTrashDeleted { .. } => "CheckoutTrashDeleted",
            ControlMsg::DirectoryListing { .. } => "DirectoryListing",
            ControlMsg::GithubCheckoutPreview { .. } => "GithubCheckoutPreview",
            ControlMsg::ReconcileGithubCheckout { .. } => "ReconcileGithubCheckout",
            ControlMsg::GithubCheckoutReconciled { .. } => "GithubCheckoutReconciled",
            ControlMsg::GithubCheckoutPreviewed { .. } => "GithubCheckoutPreviewed",
            ControlMsg::StopSession { .. } => "StopSession",
            ControlMsg::SessionStopped { .. } => "SessionStopped",
            ControlMsg::DeleteSession { .. } => "DeleteSession",
            ControlMsg::DeleteReplacedSession { .. } => "DeleteReplacedSession",
            ControlMsg::SessionDeleted { .. } => "SessionDeleted",
            ControlMsg::DeleteSessionOrSeal { .. } => "DeleteSessionOrSeal",
            ControlMsg::SessionDeletedOrSealed { .. } => "SessionDeletedOrSealed",
            ControlMsg::RestartSession { .. } => "RestartSession",
            ControlMsg::ReplaceAgent { .. } => "ReplaceAgent",
            ControlMsg::AgentReplaced { .. } => "AgentReplaced",
            ControlMsg::InspectResumeGoal { .. } => "InspectResumeGoal",
            ControlMsg::ResumeGoalInspected { .. } => "ResumeGoalInspected",
            ControlMsg::SessionRestarted { .. } => "SessionRestarted",
            ControlMsg::ReadPermissionOffer { .. } => "ReadPermissionOffer",
            ControlMsg::ChangePermission { .. } => "ChangePermission",
            ControlMsg::PermissionOffered { .. } => "PermissionOffered",
            ControlMsg::PermissionRecorded { .. } => "PermissionRecorded",
            ControlMsg::PromptTargetInfo { .. } => "PromptTargetInfo",
            ControlMsg::PromptTarget { .. } => "PromptTarget",
            ControlMsg::PromptSession { .. } => "PromptSession",
            ControlMsg::SessionPrompted { .. } => "SessionPrompted",
            ControlMsg::RenameSession { .. } => "RenameSession",
            ControlMsg::SessionRenamed { .. } => "SessionRenamed",
            ControlMsg::OpenTab { .. } => "OpenTab",
            ControlMsg::TabOpened { .. } => "TabOpened",
            ControlMsg::CloseTab { .. } => "CloseTab",
            ControlMsg::TabClosed { .. } => "TabClosed",
            ControlMsg::Attach { .. } => "Attach",
            ControlMsg::Attached { .. } => "Attached",
            ControlMsg::Detach { .. } => "Detach",
            ControlMsg::Detached { .. } => "Detached",
            ControlMsg::ReplayComplete { .. } => "ReplayComplete",
            ControlMsg::SessionsChanged => "SessionsChanged",
            ControlMsg::Resize { .. } => "Resize",
            ControlMsg::PauseOutput { .. } => "PauseOutput",
            ControlMsg::ResumeOutput { .. } => "ResumeOutput",
            ControlMsg::BeginUpload { .. } => "BeginUpload",
            ControlMsg::UploadStarted { .. } => "UploadStarted",
            ControlMsg::UploadAck { .. } => "UploadAck",
            ControlMsg::CommitUpload { .. } => "CommitUpload",
            ControlMsg::UploadCommitted { .. } => "UploadCommitted",
            ControlMsg::AbortUpload { .. } => "AbortUpload",
            ControlMsg::UploadAborted { .. } => "UploadAborted",
            ControlMsg::AgentRequest { .. } => "AgentRequest",
            ControlMsg::AgentResponse { .. } => "AgentResponse",
            ControlMsg::Error { .. } => "Error",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resolution is additive across mixed versions: old notifications decode
    /// unresolved, false preserves their wire shape, and true survives a newer
    /// supervisor's round trip without changing the protocol version.
    #[test]
    fn notification_resolution_is_an_additive_wire_flag() {
        let old = serde_json::json!({"seq": 4, "at": 100, "text": "warning"});
        let mut notification: SessionNotification = serde_json::from_value(old.clone()).unwrap();
        assert!(!notification.resolved);
        assert_eq!(serde_json::to_value(&notification).unwrap(), old);
        notification.resolved = true;
        let wire = serde_json::to_value(&notification).unwrap();
        assert_eq!(wire["resolved"], true);
        assert_eq!(
            serde_json::from_value::<SessionNotification>(wire).unwrap(),
            notification
        );
    }

    /// A supervisor that sends only prose must still be readable. Newer
    /// notifications carry just the IDs for their respective Copy control.
    #[test]
    fn notification_ids_are_optional_on_the_wire() {
        let legacy = serde_json::json!({"seq": 1, "at": 10, "text": "warning"});
        for extra in [
            serde_json::json!({}),
            serde_json::json!({"dropped_conversation_id": "a-b"}),
            serde_json::json!({"podman_container_ids": ["a".repeat(64), "b".repeat(64)]}),
        ] {
            let mut wire = legacy.clone();
            wire.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let notice: SessionNotification = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(serde_json::to_value(notice).unwrap(), wire);
        }
    }

    /// Existing lookup requests must stay non-mutating when the new refusal
    /// field is absent. An explicit flag survives the wire round trip, so
    /// mutation authority is never inferred from an unknown-key response.
    #[test]
    fn fresh_reconciliation_defaults_to_lookup_without_refusal() {
        let request = ControlMsg::ReconcileGithubCheckout {
            req_id: 1,
            intent_key: "key".into(),
            client_identity: "request".into(),
            cols: 80,
            rows: 24,
            refuse_unknown: true,
            inspect_only: false,
            expected_fingerprint: None,
            approve_wrapper_recovery: false,
        };
        let mut value = serde_json::to_value(request).unwrap();
        assert!(value.get("inspect_only").is_none());
        assert!(value.get("expected_fingerprint").is_none());
        assert!(value.get("approve_wrapper_recovery").is_none());
        assert!(matches!(
            serde_json::from_value::<ControlMsg>(value.clone()).unwrap(),
            ControlMsg::ReconcileGithubCheckout {
                refuse_unknown: true,
                ..
            }
        ));
        assert_eq!(
            value.as_object_mut().unwrap().remove("refuse_unknown"),
            Some(serde_json::json!(true))
        );
        assert!(matches!(
            serde_json::from_value::<ControlMsg>(value).unwrap(),
            ControlMsg::ReconcileGithubCheckout {
                refuse_unknown: false,
                inspect_only: false,
                expected_fingerprint: None,
                approve_wrapper_recovery: false,
                ..
            }
        ));
    }

    /// A later Allow must name the exact snapshot an inspection returned.
    /// The optional request fields and recovery reply are one wire contract:
    /// dropping any of them would let the helm display one attempt and resume
    /// another after a concurrent same-key acceptance.
    #[test]
    fn checkout_recovery_snapshot_and_fingerprint_roundtrip() {
        let request = ControlMsg::ReconcileGithubCheckout {
            req_id: 7,
            intent_key: "key".into(),
            client_identity: "request".into(),
            cols: 80,
            rows: 24,
            refuse_unknown: false,
            inspect_only: false,
            expected_fingerprint: Some("original".into()),
            approve_wrapper_recovery: true,
        };
        let wire = serde_json::to_value(&request).unwrap();
        assert_eq!(wire["expected_fingerprint"], "original");
        assert_eq!(wire["approve_wrapper_recovery"], true);
        assert_eq!(serde_json::from_value::<ControlMsg>(wire).unwrap(), request);

        let response = ControlMsg::GithubCheckoutReconciled {
            req_id: 7,
            session: None,
            snapshot: Some(Box::new(GithubCheckoutRecovery {
                launch: SessionLaunch::plain_command("agent"),
                prompt: Some("continue".into()),
                title: Some("work".into()),
                repo: parse_github_repo("acme/bar").unwrap(),
                cwd: "/checkouts/bar".into(),
                fingerprint: "original".into(),
                agent_wrapper_supplied: true,
                wrapper_approved: false,
            })),
        };
        let wire = serde_json::to_value(&response).unwrap();
        assert_eq!(wire["snapshot"]["fingerprint"], "original");
        assert_eq!(wire["snapshot"]["agent_wrapper_supplied"], true);
        assert!(wire["snapshot"].get("wrapper_approved").is_none());
        assert_eq!(
            serde_json::from_value::<ControlMsg>(wire).unwrap(),
            response
        );
    }

    /// Round-trip through the real encoder/decoder: any drift between
    /// encode and decode shows up here before it shows up between a helm
    /// and a supervisor built from different checkouts.
    #[farhelm_testtrace::test]
    fn frame_roundtrip_control_and_data() {
        let mut wire = Vec::new();
        let hello = ControlMsg::hello("helm");
        Frame::control(&hello).encode(&mut wire).unwrap();
        Frame::data(7, b"hello \x1b[1mworld\x1b[0m".to_vec())
            .encode(&mut wire)
            .unwrap();

        let (f1, used1) = Frame::decode(&wire).unwrap().unwrap();
        assert_eq!(f1.kind, FrameKind::Control);
        assert_eq!(f1.channel, 0);
        assert_eq!(
            serde_json::from_slice::<ControlMsg>(&f1.body).unwrap(),
            hello
        );
        let (f2, used2) = Frame::decode(&wire[used1..]).unwrap().unwrap();
        assert_eq!(f2.kind, FrameKind::Data);
        assert_eq!(f2.channel, 7);
        assert_eq!(f2.body, b"hello \x1b[1mworld\x1b[0m");
        assert_eq!(used1 + used2, wire.len());
    }

    /// Hosts can stay on earlier builds of the same protocol. An earlier
    /// helm ignores the warning and a newer helm accepts its absence
    /// without losing any path, truncation or registry information.
    #[farhelm_testtrace::test]
    fn directory_listing_warning_is_optional_within_one_protocol_version() {
        #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        enum EarlierReply {
            DirectoryListing {
                req_id: u64,
                cwd: String,
                parent: Option<String>,
                children: Vec<String>,
                truncated: bool,
                managed_checkout: bool,
            },
        }
        let earlier = EarlierReply::DirectoryListing {
            req_id: 17,
            cwd: "/src".into(),
            parent: Some("/".into()),
            children: vec!["tools".into()],
            truncated: true,
            managed_checkout: true,
        };
        for invalid_utf8 in [
            None,
            Some(InvalidFolderNames {
                count: 2,
                examples: vec!["bad�".into(), "src�".into()],
            }),
        ] {
            let listing = ControlMsg::DirectoryListing {
                req_id: 17,
                cwd: "/src".into(),
                parent: Some("/".into()),
                children: vec!["tools".into()],
                truncated: true,
                managed_checkout: true,
                invalid_utf8: invalid_utf8.clone(),
            };
            let mut wire = Vec::new();
            Frame::control(&listing).encode(&mut wire).unwrap();
            let (frame, _) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(
                serde_json::from_slice::<EarlierReply>(&frame.body).unwrap(),
                earlier
            );
            if invalid_utf8.is_none() {
                // The real decoder below now sees exactly the earlier bytes.
                assert_eq!(frame.body, serde_json::to_vec(&earlier).unwrap());
            }
            assert_eq!(crate::io::parse_control(&frame).unwrap(), listing);
        }
    }

    /// Golden bytes for the simplest data frame. This is the test that
    /// makes wire-format changes loud: if it fails, PROTOCOL_VERSION must
    /// be bumped, not the expectation silently updated.
    #[farhelm_testtrace::test]
    fn frame_wire_format_is_pinned() {
        let mut wire = Vec::new();
        Frame::data(2, vec![0x41, 0x42]).encode(&mut wire).unwrap();
        assert_eq!(
            wire,
            vec![
                0x00, 0x00, 0x00, 0x07, // len = kind(1) + channel(4) + body(2)
                0x01, // kind = data
                0x00, 0x00, 0x00, 0x02, // channel 2
                0x41, 0x42, // body
            ]
        );
    }

    /// Partial buffers must return None (read more), not an error: the
    /// stream reader depends on this to handle short reads.
    #[farhelm_testtrace::test]
    fn decode_of_partial_frame_asks_for_more() {
        let mut wire = Vec::new();
        Frame::data(1, vec![1, 2, 3]).encode(&mut wire).unwrap();
        for cut in 0..wire.len() {
            assert!(Frame::decode(&wire[..cut]).unwrap().is_none());
        }
    }

    /// A hostile or corrupt length prefix must be rejected before
    /// allocation, and an unknown kind tag must fail decode.
    #[farhelm_testtrace::test]
    fn decode_rejects_garbage() {
        let huge = (MAX_FRAME_LEN + 1).to_be_bytes();
        let mut buf = huge.to_vec();
        buf.extend_from_slice(&[0; 16]);
        assert!(matches!(Frame::decode(&buf), Err(FrameError::TooLarge(_))));

        let mut wire = Vec::new();
        Frame::data(1, vec![9]).encode(&mut wire).unwrap();
        wire[4] = 0xff; // corrupt the kind tag
        assert!(matches!(
            Frame::decode(&wire),
            Err(FrameError::UnknownKind(0xff))
        ));

        // A length too small to hold even kind+channel must error, not
        // report "need more bytes": returning Ok(None) here would make
        // the reader wait forever for bytes that can never complete a
        // frame.
        let undersized = [0u8, 0, 0, 2, 0, 0];
        assert!(matches!(
            Frame::decode(&undersized),
            Err(FrameError::Truncated { .. })
        ));
    }

    /// The frame cap includes kind and channel but excludes the four-byte
    /// length prefix. Pinning both sides of that exact boundary prevents
    /// encoder and decoder limits from drifting by one header width.
    ///
    /// Also pins that `exceeds_max_len` agrees with `encode` at that same
    /// boundary in both directions: a false "fits" from the predicate
    /// would sail past a sender's guard undetected and only surface once
    /// the frame reaches the writer, as a write error it cannot attribute
    /// to this specific oversized message.
    #[farhelm_testtrace::test]
    fn frame_size_boundary_accepts_the_maximum_and_rejects_one_more() {
        let largest_body = MAX_FRAME_LEN as usize - 5;
        let at_cap = Frame::data(1, vec![0; largest_body]);
        assert!(!at_cap.exceeds_max_len());
        let mut wire = Vec::new();
        at_cap
            .encode(&mut wire)
            .expect("largest valid frame must encode");
        let (decoded, used) = Frame::decode(&wire).unwrap().unwrap();
        assert_eq!(decoded.body.len(), largest_body);
        assert_eq!(used, wire.len());

        let one_past = Frame::data(1, vec![0; largest_body + 1]);
        assert!(one_past.exceeds_max_len());
        let mut unchanged = b"prefix".to_vec();
        assert!(matches!(
            one_past.encode(&mut unchanged),
            Err(FrameError::TooLarge(_))
        ));
        assert_eq!(unchanged, b"prefix");
    }

    /// The JSON control encoding is part of the wire contract (a different
    /// serde representation is a protocol change even if the Rust types
    /// compile), so pin one message's exact JSON. `terminal`/`lease`
    /// (PLAN_M4.md item 1) are `#[serde(default)]` but — like every other
    /// defaulted field in this file (see
    /// `session_info_annotation_and_restart_offer_json_shapes_are_pinned`)
    /// — still serialize on every encode, so this default-valued case
    /// (agent terminal, empty lease) belongs here rather than only in
    /// `attach_terminal_selector_and_lease_json_shapes_are_pinned` below,
    /// which covers the non-default values.
    #[farhelm_testtrace::test]
    fn control_json_shape_is_pinned() {
        let msg = ControlMsg::Attach {
            req_id: 3,
            session_id: "s1".into(),
            channel: 9,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::default(),
            lease: String::new(),
            if_unowned: false,
            stream: StreamKind::Grid,
        };
        let json = serde_json::to_value(&msg).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "type": "attach",
                "req_id": 3,
                "session_id": "s1",
                "channel": 9,
                "cols": 80,
                "rows": 24,
                "terminal": { "kind": "agent" },
                "lease": "",
                "if_unowned": false,
                "stream": "grid",
            })
        );
    }

    /// `Attached`'s exact JSON, in both directions.
    ///
    /// Why: protocol 77 removed a `stream` field when every attachment streamed a grid, and protocol 97 brought one
    /// back with a different meaning, the stream kind ([`StreamKind`]) the reply confirms; a reply that grew another
    /// field, lost this one, or spelled a kind differently would still round-trip in Rust while a peer of this
    /// protocol read it differently. Both streams also identify the attached agent after Replace.
    #[farhelm_testtrace::test]
    fn attached_json_shape_is_pinned() {
        for (stream, word) in [
            (StreamKind::Grid, "grid"),
            (StreamKind::DirectAgent, "direct_agent"),
        ] {
            // First agents and shell tabs keep the original reply, without
            // even a null agent_instance field (R-NBMWX).
            let original = ControlMsg::Attached {
                agent_instance: None,
                req_id: 4,
                channel: 2,
                stream,
            };
            let json =
                serde_json::json!({"type": "attached", "req_id": 4, "channel": 2, "stream": word});
            assert_eq!(serde_json::to_value(&original).unwrap(), json);
            assert_eq!(
                serde_json::from_value::<ControlMsg>(json).unwrap(),
                original
            );
            let attached = ControlMsg::Attached {
                agent_instance: Some("second".into()),
                req_id: 4,
                channel: 2,
                stream,
            };
            let json = serde_json::json!({
                "type": "attached", "req_id": 4, "channel": 2, "stream": word,
                "agent_instance": "second"
            });
            assert_eq!(serde_json::to_value(&attached).unwrap(), json);
            assert_eq!(
                serde_json::from_value::<ControlMsg>(json).unwrap(),
                attached
            );
            assert_eq!(stream.word(), word);
        }
        assert!(
            serde_json::from_value::<ControlMsg>(
                serde_json::json!({"type": "attached", "req_id": 4, "channel": 2})
            )
            .is_err()
        );
    }

    /// PLAN_M4.md item 1's `terminal`/`lease` additions to `Attach`, golden-
    /// pinned with non-default values for both `TerminalSelector` shapes —
    /// the sibling test above only exercises the default (agent, empty
    /// lease) case. A (message, expected JSON) table rather than two
    /// separately-named locals with their own assertion blocks, since the
    /// two cases differ only in the `terminal` value. Checked in both
    /// directions (`to_value` then `from_value` on the real type) since
    /// these are the two new fields this PR actually adds meaning to,
    /// unlike the rest of `Attach`.
    #[farhelm_testtrace::test]
    fn attach_terminal_selector_and_lease_json_shapes_are_pinned() {
        for (msg, expected) in [
            (
                ControlMsg::Attach {
                    req_id: 10,
                    session_id: "s1".into(),
                    channel: 1,
                    cols: 80,
                    rows: 24,
                    terminal: TerminalSelector::Agent,
                    lease: "client-abc".into(),
                    if_unowned: false,
                    stream: StreamKind::DirectAgent,
                },
                serde_json::json!({
                    "type": "attach",
                    "req_id": 10,
                    "session_id": "s1",
                    "channel": 1,
                    "cols": 80,
                    "rows": 24,
                    "terminal": { "kind": "agent" },
                    "lease": "client-abc",
                    "if_unowned": false,
                    "stream": "direct_agent",
                }),
            ),
            (
                ControlMsg::Attach {
                    req_id: 11,
                    session_id: "s1".into(),
                    channel: 2,
                    cols: 80,
                    rows: 24,
                    terminal: TerminalSelector::Tab { id: "t1".into() },
                    lease: "client-abc".into(),
                    if_unowned: true,
                    stream: StreamKind::Grid,
                },
                serde_json::json!({
                    "type": "attach",
                    "req_id": 11,
                    "session_id": "s1",
                    "channel": 2,
                    "cols": 80,
                    "rows": 24,
                    "terminal": { "kind": "tab", "id": "t1" },
                    "lease": "client-abc",
                    "if_unowned": true,
                    "stream": "grid",
                }),
            ),
        ] {
            let json = serde_json::to_value(&msg).unwrap();
            assert_eq!(json, expected);
            assert_eq!(serde_json::from_value::<ControlMsg>(json).unwrap(), msg);
        }
    }

    /// `ControlMsg::Error`'s `kind` field is the thing `PROTOCOL_VERSION`
    /// was bumped for (see that const's docs), so its exact snake_case wire
    /// form deserves the same golden-JSON pinning as any other message: a
    /// serde attribute change here (dropping `rename_all`, renaming a
    /// variant) would compile and pass every round-trip test while quietly
    /// producing bytes an unmodified peer cannot parse. `Conflict`
    /// (PLAN_M3.md item 6, the fourth variant this enum has ever grown) is
    /// pinned here too, bare — as `ErrorKind` alone, not wrapped in a full
    /// `ControlMsg::Error` — since its wire shape (a snake_case string) is
    /// independent of which message happens to carry it.
    #[farhelm_testtrace::test]
    fn error_kind_json_shape_is_pinned() {
        let msg = ControlMsg::Error {
            create_unaccepted: false,
            lasting_refusal: false,
            req_id: 7,
            message: "no such session: abc".to_string(),
            kind: ErrorKind::NotFound,
        };
        let json = serde_json::to_value(&msg).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "type": "error",
                "req_id": 7,
                "message": "no such session: abc",
                "kind": "not_found",
            })
        );
        assert_eq!(
            serde_json::to_value(ErrorKind::Conflict).unwrap(),
            serde_json::json!("conflict")
        );
        assert_eq!(
            serde_json::to_value(ErrorKind::CheckoutConflict).unwrap(),
            serde_json::json!("checkout_conflict")
        );
        assert_eq!(
            serde_json::from_value::<ErrorKind>(serde_json::json!("checkout_conflict")).unwrap(),
            ErrorKind::CheckoutConflict
        );
        let unauthorized = ControlMsg::Error {
            create_unaccepted: false,
            lasting_refusal: false,
            req_id: 8,
            message: "session credential rejected".to_string(),
            kind: ErrorKind::Unauthorized,
        };
        let expected = serde_json::json!({
            "type": "error",
            "req_id": 8,
            "message": "session credential rejected",
            "kind": "unauthorized",
        });
        assert_eq!(serde_json::to_value(&unauthorized).unwrap(), expected);
        assert_eq!(
            serde_json::from_value::<ControlMsg>(expected).unwrap(),
            unauthorized
        );
    }

    /// The helm recognizes missing stop consent by this wire spelling.
    /// A rename would break that agreement even if both ends of a local
    /// round trip picked up the same new spelling.
    #[farhelm_testtrace::test]
    fn restart_needs_stop_consent_round_trips_on_the_wire() {
        let kind = ErrorKind::RestartNeedsStopConsent;
        let wire = serde_json::to_value(kind).unwrap();
        assert_eq!(wire, "restart_needs_stop_consent");
        assert_eq!(serde_json::from_value::<ErrorKind>(wire).unwrap(), kind);
    }

    /// A mixed-build pair must agree on the refusal even when only one end
    /// understands the hint. Use an unfamiliar spelling to exercise the
    /// actual decoder's handling of an additional field on this variant.
    #[farhelm_testtrace::test]
    fn lasting_refusal_is_additive() {
        let refusal = |lasting_refusal| ControlMsg::Error {
            req_id: 7,
            kind: ErrorKind::Unavailable,
            message: "cannot read terminal".into(),
            create_unaccepted: false,
            lasting_refusal,
        };
        let mut wire = serde_json::json!({
            "type": "error", "req_id": 7, "kind": "unavailable", "message": "cannot read terminal",
        });
        assert_eq!(serde_json::to_value(refusal(false)).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<ControlMsg>(wire.clone()).unwrap(),
            refusal(false)
        );
        wire["lasting_refusal"] = serde_json::json!(true);
        assert_eq!(serde_json::to_value(refusal(true)).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<ControlMsg>(wire.clone()).unwrap(),
            refusal(true)
        );
        wire["future_hint"] = wire
            .as_object_mut()
            .unwrap()
            .remove("lasting_refusal")
            .unwrap();
        assert_eq!(
            serde_json::from_value::<ControlMsg>(wire).unwrap(),
            refusal(false)
        );
    }

    /// The refusal proof is opt-in metadata, preserving the original error.
    /// An absent field is inconclusive, never permission to mint another key.
    #[farhelm_testtrace::test]
    fn create_refusal_proof_defaults_false_and_round_trips_true() {
        let mut json = serde_json::json!({
            "type": "error", "req_id": 7,
            "message": "session folder is missing", "kind": "invalid_request",
        });
        let without = serde_json::from_value::<ControlMsg>(json.clone()).unwrap();
        assert!(matches!(
            without,
            ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                ..
            }
        ));
        assert_eq!(serde_json::to_value(without).unwrap(), json);
        json["create_unaccepted"] = serde_json::json!(true);
        let proof = serde_json::from_value::<ControlMsg>(json.clone()).unwrap();
        assert!(matches!(
            proof,
            ControlMsg::Error {
                create_unaccepted: true,
                lasting_refusal: false,
                ..
            }
        ));
        assert_eq!(serde_json::to_value(proof).unwrap(), json);
    }

    /// `Hello::host_identity` (PLAN_M6.md item 1), golden-pinned in both
    /// the explicit-`null` and the present-value shape — both are real
    /// production shapes now, not just what this crate's `Serialize` impl
    /// happens to be capable of producing. `None` is what `ControlMsg::
    /// hello` sends (the helm, and every identity-less test double — see
    /// that function's own docs) and what a claimless supervisor
    /// construction sends too (`Supervisor::host_identity`'s own docs);
    /// `Some` is what the connection loop sends for a
    /// supervisor that minted or read back a real one. Each pair
    /// round-trips (encode matches the golden value, decoding that same
    /// value returns the original message) — but round-tripping this
    /// crate's own `null` says nothing about a KEY that never appears on
    /// the wire at all, which is what a real absent-field sender would
    /// produce; the sibling test below covers that case with hand-written
    /// JSON instead.
    #[farhelm_testtrace::test]
    fn hello_json_shape_is_pinned_with_and_without_host_identity() {
        for (msg, expected) in [
            (
                ControlMsg::Hello {
                    database_schema: None,
                    protocol_version: 8,
                    build_version: "1.2.3".to_string(),
                    role: "supervisor".to_string(),
                    host_identity: None,
                    auth: None,
                    helm: None,
                    helm_owner_refusal: None,
                    claude_direct_supported: false,
                },
                serde_json::json!({
                    "type": "hello",
                    "protocol_version": 8,
                    "build_version": "1.2.3",
                    "role": "supervisor",
                    "host_identity": null,
                    "auth": null,
                }),
            ),
            (
                ControlMsg::Hello {
                    database_schema: None,
                    protocol_version: 8,
                    build_version: "1.2.3".to_string(),
                    role: "supervisor".to_string(),
                    host_identity: Some("11111111-1111-1111-1111-111111111111".to_string()),
                    auth: None,
                    helm: None,
                    helm_owner_refusal: None,
                    claude_direct_supported: false,
                },
                serde_json::json!({
                    "type": "hello",
                    "protocol_version": 8,
                    "build_version": "1.2.3",
                    "role": "supervisor",
                    "host_identity": "11111111-1111-1111-1111-111111111111",
                    "auth": null,
                }),
            ),
            (
                ControlMsg::Hello {
                    database_schema: None,
                    protocol_version: 11,
                    build_version: "0.0.3".to_string(),
                    role: "spawn".to_string(),
                    host_identity: None,
                    auth: Some(SessionAuth {
                        session_id: "parent-1".to_string(),
                        token: "secret-token".to_string(),
                    }),
                    helm: None,
                    helm_owner_refusal: None,
                    claude_direct_supported: false,
                },
                serde_json::json!({
                    "type": "hello",
                    "protocol_version": 11,
                    "build_version": "0.0.3",
                    "role": "spawn",
                    "host_identity": null,
                    "auth": {
                        "session_id": "parent-1",
                        "token": "secret-token",
                    },
                }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
            let decoded: ControlMsg = serde_json::from_value(expected).unwrap();
            assert_eq!(decoded, msg);
        }
    }

    /// Debugging a hello must retain the authenticated session identity
    /// without copying its bearer secret into logs or panic output.
    #[farhelm_testtrace::test]
    fn session_auth_debug_redacts_the_bearer_token() {
        let token = "token-that-must-never-appear";
        let hello = ControlMsg::Hello {
            database_schema: None,
            protocol_version: PROTOCOL_VERSION,
            build_version: BUILD_VERSION.to_string(),
            role: "spawn".to_string(),
            host_identity: None,
            auth: Some(SessionAuth {
                session_id: "session-1".to_string(),
                token: token.to_string(),
            }),
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        };
        let rendered = format!("{hello:?}");
        assert!(
            rendered.contains("session-1") && rendered.contains("<redacted>"),
            "the diagnostic must retain attribution and mark the omitted secret: {rendered}"
        );
        assert!(
            !rendered
                .as_bytes()
                .windows(token.len())
                .any(|bytes| bytes == token.as_bytes()),
            "the bearer token bytes must not appear in Debug output: {rendered}"
        );
    }

    /// The case the golden test above cannot reach: a hello whose JSON
    /// never mentions `host_identity` at all, the shape an OLD-8 or
    /// genuinely pre-8 sender's `Hello` would have (impossible in
    /// practice for a real peer — the handshake refuses a mismatched
    /// version before any other field is inspected — but decode
    /// tolerance for it is still part of the contract `#[serde(default)]`-
    /// less `Option` fields make elsewhere in this file, see that field's
    /// own docs). Hand-written JSON, not `serde_json::json!` built from a
    /// `ControlMsg`, is what makes the key's absence real instead of an
    /// explicit `null` that merely happens to render the same in this
    /// one crate's own encoder.
    #[farhelm_testtrace::test]
    fn hello_json_decodes_with_host_identity_key_entirely_absent() {
        let raw = r#"{
            "type": "hello",
            "protocol_version": 8,
            "build_version": "1.2.3",
            "role": "supervisor"
        }"#;
        let decoded: ControlMsg = serde_json::from_str(raw)
            .expect("a hello JSON object with no host_identity key at all must still decode");
        let ControlMsg::Hello {
            host_identity,
            auth,
            ..
        } = decoded
        else {
            panic!("expected ControlMsg::Hello, got {decoded:?}");
        };
        assert_eq!(
            host_identity, None,
            "an absent key must decode the same as an explicit null"
        );
        assert_eq!(auth, None, "a v10 hello has no session attribution");
    }

    /// A client cannot infer support from its own platform. Only an
    /// affirmative supervisor hello permits the helm to offer a launch.
    #[farhelm_testtrace::test]
    fn hello_requires_explicit_claude_direct_support() {
        let mut json = serde_json::to_value(ControlMsg::hello("supervisor")).unwrap();
        assert!(json.get("claude_direct_supported").is_none());
        for expected in [false, true] {
            if expected {
                json["claude_direct_supported"] = serde_json::json!(true);
            }
            let hello: ControlMsg = serde_json::from_value(json.clone()).unwrap();
            assert!(
                matches!(hello, ControlMsg::Hello { claude_direct_supported, .. }
                if claude_direct_supported == expected)
            );
            assert_eq!(serde_json::to_value(hello).unwrap(), json);
        }
    }

    /// A local tool can omit the helm field. The wire spelling of a
    /// claim and a refusal is shared by independently built peers.
    #[farhelm_testtrace::test]
    fn helm_hello_claim_and_refusal_are_structured() {
        let mut json = serde_json::to_value(ControlMsg::hello("helm")).unwrap();
        assert!(json.get("helm").is_none());
        assert!(json.get("helm_owner_refusal").is_none());
        let quiet: ControlMsg = serde_json::from_value(json.clone()).unwrap();
        assert!(matches!(quiet, ControlMsg::Hello { helm: None, .. }));

        json["helm"] = serde_json::json!({
            "id": "a".repeat(64),
            "tag": "ab12",
            "answers_agent_requests": true,
            "expected_host_identity": "host-1",
            "take_over": "owner-1"
        });
        let declaring: ControlMsg = serde_json::from_value(json.clone()).unwrap();
        assert!(matches!(
            &declaring,
            ControlMsg::Hello {
                helm: Some(HelmHello {
                    take_over: Some(_),
                    ..
                }),
                ..
            }
        ));
        assert_eq!(serde_json::to_value(declaring).unwrap(), json);

        let mut json = serde_json::to_value(ControlMsg::hello("supervisor")).unwrap();
        json["helm_owner_refusal"] = serde_json::json!({
            "tag": "cd34",
            "owner_revision": "owner-2",
            "connected": false,
            "last_connected_at": 42
        });
        let refused: ControlMsg = serde_json::from_value(json.clone()).unwrap();
        assert!(matches!(
            &refused,
            ControlMsg::Hello {
                helm_owner_refusal: Some(HelmOwnerRefusal {
                    last_connected_at: 42,
                    ..
                }),
                ..
            }
        ));
        assert_eq!(serde_json::to_value(refused).unwrap(), json);
    }

    /// The REVERSE direction from the two tests above: a hand-rolled decoder
    /// shaped like the genuine v7 `Hello` — before
    /// `host_identity` existed at all (see the version history linked from
    /// `PROTOCOL_VERSION`'s own docs for when it was added) — must still
    /// decode a NEW v8 sender's `Hello` JSON, silently ignoring the field it
    /// does not recognize.
    /// The greeting is the one message whose decode is pinned across
    /// protocol versions (R-JS9B1: no other message is expected to cross a
    /// version boundary): it is what carries the version a peer is refused
    /// by, so it must stay readable on both sides of a bump even though
    /// today's handshake reads `protocol_version` before any other field.
    #[derive(Debug, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    enum LegacyHelloControlMsg {
        Hello {
            protocol_version: u32,
            build_version: String,
            role: String,
        },
    }

    /// Older peers must still read the greeting that carries a supervisor's
    /// identity and database schema, including across protocol versions.
    /// The literal schema key is pinned independently of this crate's own
    /// decoder so renaming both sides cannot silently break older builds.
    #[farhelm_testtrace::test]
    fn new_hello_json_decodes_under_a_legacy_pre_host_identity_decoder() {
        let new_msg = ControlMsg::Hello {
            database_schema: Some(31),
            protocol_version: 8,
            build_version: "1.2.3".to_string(),
            role: "supervisor".to_string(),
            host_identity: Some("11111111-1111-1111-1111-111111111111".to_string()),
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        };
        let json = serde_json::to_value(&new_msg).unwrap();
        assert_eq!(json["database_schema"], 31);

        let LegacyHelloControlMsg::Hello {
            protocol_version,
            build_version,
            role,
        } = serde_json::from_value(json.clone())
            .expect("a legacy decoder without host_identity must still decode new-shape JSON");
        assert_eq!(protocol_version, 8);
        assert_eq!(build_version, "1.2.3");
        assert_eq!(role, "supervisor");

        // The REAL type round-trips the same JSON too — same discipline as
        // the SessionList sibling test, making explicit that `json` is
        // exactly what a real `ControlMsg::Hello` produces.
        let real_decoded: ControlMsg = serde_json::from_value(json).unwrap();
        assert_eq!(real_decoded, new_msg);
    }

    /// `ListSessions` carries nothing but its `req_id` (`PROTOCOL_VERSION`
    /// 14 removed `cursor` and `limit`), golden-pinned so a paging field
    /// cannot creep back in as an "optional" addition: R-BC26T
    /// says no layer paginates, and the wire shape is where
    /// that rule is cheapest to enforce.
    #[farhelm_testtrace::test]
    fn list_sessions_json_shape_is_pinned() {
        let msg = ControlMsg::ListSessions { req_id: 1 };
        let expected = serde_json::json!({
            "type": "list_sessions",
            "req_id": 1,
        });
        assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
        let decoded: ControlMsg = serde_json::from_value(expected).unwrap();
        assert_eq!(decoded, msg);
    }

    /// `SessionInfo::created_at` (PLAN_M6.md item 1), golden-pinned as its
    /// own test rather than only riding along inside the larger
    /// `SessionInfo` golden tests elsewhere in this file: this is the one
    /// field whose exact wire NAME and TYPE (a bare integer, seconds since
    /// the Unix epoch — not a nested object, not an RFC 3339 string) the
    /// helm's creation order and every other order's tiebreak depend on,
    /// so a rename or a type change here deserves a failure that points
    /// straight at this field rather than getting lost in a larger
    /// struct's diff.
    #[farhelm_testtrace::test]
    fn session_info_created_at_json_shape_is_pinned() {
        let info = SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: crate::AgentKind::Generic,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_000,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: Some("/resolved/tmp".to_string()),
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status: SessionStatus::default(),
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        assert_eq!(
            serde_json::to_value(&info).unwrap()["created_at"],
            serde_json::json!(1_700_000_000)
        );
        assert_eq!(
            serde_json::to_value(&info).unwrap()["canonical_cwd"],
            serde_json::json!("/resolved/tmp"),
            "the accepted identity is distinct from the display spelling on the wire"
        );
    }

    /// Old supervisors omit advisory screen evidence; false must also stay off
    /// the wire so this display addition preserves old golden messages and peers.
    #[farhelm_testtrace::test]
    fn screen_yolo_is_additive_and_false_is_omitted() {
        let value = serde_json::json!({
            "id": "s", "title": "demo", "created_at": 1, "cwd": "/work",
            "invocation": "agent", "launch": SessionLaunch::plain_command("agent")
        });
        let mut info: SessionInfo = serde_json::from_value(value).expect("old sender");
        assert!(!info.screen_yolo);
        assert_eq!(info.permission_summary, None);
        // A legacy row and an unresolved conflict must stay distinguishable
        // after the helm reopens its cache, even without direct evidence.
        assert_eq!(info.launch_order, LaunchOrder::Unknown);
        for order in [
            LaunchOrder::Disputed(None),
            LaunchOrder::Disputed(Some(6)),
            LaunchOrder::Known(7),
        ] {
            info.launch_order = order;
            let saved = serde_json::to_value(&info).unwrap();
            let restored: SessionInfo = serde_json::from_value(saved).unwrap();
            assert_eq!(restored.launch_order, order);
            assert_eq!(restored.permission_summary, None);
        }
        assert!(
            serde_json::to_value(&info)
                .unwrap()
                .get("permission_summary")
                .is_none()
        );
        info.permission_summary = Some(direct_agent::permissions::PermissionSummary {
            listed_generation: Some(7),
            pending_elevation: true,
            ..Default::default()
        });
        let decoded: SessionInfo =
            serde_json::from_value(serde_json::to_value(&info).unwrap()).unwrap();
        assert_eq!(decoded.permission_summary, info.permission_summary);
        // A persisted row from before run attribution has no proof
        // that its warning describes the process running today.
        let mut old = serde_json::to_value(&info).unwrap();
        old["permission_summary"]
            .as_object_mut()
            .unwrap()
            .remove("listed_generation");
        let old: SessionInfo = serde_json::from_value(old).unwrap();
        assert_eq!(old.permission_summary.unwrap().listed_generation, None);
        assert!(
            serde_json::to_value(&info)
                .unwrap()
                .get("screen_yolo")
                .is_none()
        );
        info.screen_yolo = true;
        let encoded = serde_json::to_value(&info).unwrap();
        assert_eq!(encoded["screen_yolo"], true);
        assert!(
            serde_json::from_value::<SessionInfo>(encoded)
                .unwrap()
                .screen_yolo
        );
    }

    /// A cached row or an older supervisor can lack the hint. Omit it in that case and preserve the exact ID
    /// when present, since the user may need to enter it in the Restart with… dialog.
    #[farhelm_testtrace::test]
    fn unsaved_conversation_is_optional_on_the_wire() {
        let mut info: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agy acp",
            "agent_kind": "antigravity-acp", "status": {"state": "exited", "exit_code": 0},
            "launch": {
                "kind": "agent", "selection": {"harness": "antigravity-acp", "permissions": "guarded"},
                "start": ["agy", "acp"], "resume": null
            }
        }))
        .expect("a cached row without the hint decodes");
        assert_eq!(info.unsaved_conversation, None);
        let absent = serde_json::to_value(&info).unwrap();
        assert!(absent.get("unsaved_conversation").is_none());

        info.unsaved_conversation = Some("chat-123".into());
        let present = serde_json::to_value(&info).unwrap();
        assert_eq!(present["unsaved_conversation"], "chat-123");
        assert_eq!(
            serde_json::from_value::<SessionInfo>(present).unwrap(),
            info
        );
    }

    /// A helm and supervisor on the same protocol version can upgrade in either order.
    /// The older listing has no explanation. An older reader of a newer listing must
    /// still see the same offer and the same strictly decoded launch.
    #[farhelm_testtrace::test]
    fn tracking_skip_is_additive_on_session_list_rows() {
        let mut frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: serde_json::to_vec(&serde_json::json!({
                "type": "session_list", "req_id": 1, "truncated": false,
                "sessions": [{
                    "id": "s", "title": "demo", "cwd": "/work", "invocation": "claude",
                    "agent_kind": "claude", "restart_offer": "not_captured",
                    "launch": {
                        "kind": "command", "command": "claude {farhelm_args}",
                        "yolo": false, "agent": "claude",
                        "resume": "claude --resume {conversation} {farhelm_args}"
                    }
                }]
            }))
            .unwrap(),
        };
        let old = crate::io::parse_control(&frame).unwrap();
        let ControlMsg::SessionList { sessions, .. } = &old else {
            panic!("expected a session list");
        };
        assert_eq!(sessions[0].tracking_skip, None);
        let original = serde_json::to_value(&old).unwrap();
        assert!(original["sessions"][0].get("tracking_skip").is_none());

        let mut wire = original;
        wire["sessions"][0]["tracking_skip"] = serde_json::json!("host_policy");
        frame.body = serde_json::to_vec(&wire).unwrap();
        let new = crate::io::parse_control(&frame).unwrap();
        let ControlMsg::SessionList { sessions, .. } = &new else {
            panic!("expected a session list");
        };
        assert_eq!(sessions[0].tracking_skip, Some(TrackingSkip::HostPolicy));
        assert_eq!(serde_json::to_value(&new).unwrap(), wire);

        // An unknown spelling makes the real decoder see the field as an older build would.
        let row = wire["sessions"][0].as_object_mut().unwrap();
        let reason = row.remove("tracking_skip").unwrap();
        row.insert("future_tracking_skip".into(), reason);
        frame.body = serde_json::to_vec(&wire).unwrap();
        assert_eq!(crate::io::parse_control(&frame).unwrap(), old);
    }

    /// A Running row from an older supervisor or cache must keep its usual
    /// sound behavior. Only a positive report distinguishes startup from
    /// work, and that distinction must survive the helm's JSON round trip.
    #[farhelm_testtrace::test]
    fn restart_settling_defaults_to_false_and_only_true_is_sent() {
        let mut row: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent"),
            "status": { "state": "running" }
        }))
        .expect("a row without restart_settling decodes");
        assert!(!row.restart_settling);
        let ordinary = serde_json::to_value(&row).unwrap();
        assert!(ordinary.get("restart_settling").is_none());

        row.restart_settling = true;
        let settling = serde_json::to_value(&row).unwrap();
        assert_eq!(settling["restart_settling"], true);
        assert_eq!(
            serde_json::from_value::<SessionInfo>(settling).unwrap(),
            row
        );
    }

    /// Old caches have neither field. New ones must distinguish confirmed
    /// work from incomplete coverage, including when both are true.
    #[farhelm_testtrace::test]
    fn waiting_background_work_round_trips_independently() {
        let mut row: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent"),
            "status": { "state": "waiting" }
        }))
        .unwrap();
        assert!(!row.reports_work());
        assert!(!row.activity_uncertain());
        for (known, unknown) in [(false, false), (false, true), (true, false), (true, true)] {
            row.has_background_work = known;
            row.background_work_unknown = unknown;
            let wire = serde_json::to_value(&row).unwrap();
            assert_eq!(wire.get("has_background_work").is_some(), known);
            assert_eq!(wire.get("background_work_unknown").is_some(), unknown);
            let decoded: SessionInfo = serde_json::from_value(wire).unwrap();
            assert_eq!(decoded.reports_work(), known);
            assert_eq!(decoded.activity_uncertain(), unknown);
        }
    }

    /// A row cached before protocol 79 takes the ordinary attach path. Only
    /// a positive report of a missing terminal needs a new wire field.
    #[farhelm_testtrace::test]
    fn session_terminal_missing_defaults_to_false_and_round_trips() {
        let mut info: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent")
        }))
        .expect("a cached row without the flag decodes");
        assert!(!info.terminal_missing);
        let present = serde_json::to_value(&info).expect("encode present terminal");
        assert!(present.get("terminal_missing").is_none());

        info.terminal_missing = true;
        let missing = serde_json::to_value(&info).expect("encode missing terminal");
        assert_eq!(missing["terminal_missing"], true);
        assert!(
            serde_json::from_value::<SessionInfo>(missing)
                .expect("decode missing terminal")
                .terminal_missing
        );
    }

    /// A missing terminal is positive evidence for a batch. An unknown
    /// status alone is insufficient even with confirmations skipped. The
    /// drawn guard must match before creation, so even with a missing
    /// terminal a newly opened tab invalidates a no-tabs Replace. Once
    /// teardown has checked liveness, a closed tab is harmless but a new
    /// Resume offer still rules out Replace.
    #[farhelm_testtrace::test]
    fn bulk_replace_requires_current_eligibility_and_the_drawn_guard() {
        let mut row: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent")
        }))
        .unwrap();
        assert_eq!(row.status, SessionStatus::Unknown);
        assert_eq!(DeleteGuard::for_session(&row), DeleteGuard::NoTabs);
        assert!(
            row.bulk_replace_refusal(Some(DeleteGuard::NoTabs))
                .is_some()
        );
        assert!(row.bulk_replace_refusal(None).is_some());
        row.terminal_missing = true;
        assert_eq!(row.bulk_replace_refusal(Some(DeleteGuard::NoTabs)), None);
        row.tabs.push(TabInfo {
            id: "t".into(),
            number: None,
        });
        assert!(
            row.bulk_replace_refusal(Some(DeleteGuard::NoTabs))
                .is_some()
        );
        assert_eq!(
            row.bulk_replace_refusal(Some(DeleteGuard::Unconditional)),
            None
        );

        row.tabs.clear();
        row.terminal_missing = false;
        row.status = SessionStatus::Interrupted;
        assert_eq!(
            row.bulk_replace_refusal(Some(DeleteGuard::NothingAlive)),
            None
        );
        assert!(
            row.bulk_replace_refusal(Some(DeleteGuard::AgentEnded))
                .is_some()
        );
        row.tabs.push(TabInfo {
            id: "t".into(),
            number: None,
        });
        assert_eq!(
            row.bulk_replace_refusal(Some(DeleteGuard::AgentEnded)),
            None
        );
        assert!(
            row.bulk_replace_refusal(Some(DeleteGuard::NothingAlive))
                .is_some()
        );

        row.tabs.clear();
        assert_eq!(row.bulk_replace_refusal(None), None);
        row.restart_offer = RestartOffer::Resume;
        assert!(row.bulk_replace_refusal(None).is_some());
    }

    /// An old cache can show Error without saying which run failed. It
    /// must still load, but two such errors must never count as a match.
    /// A newer Error with identical words can also be a different launch.
    #[farhelm_testtrace::test]
    fn a_direct_error_requires_positive_evidence_of_the_same_failed_run() {
        let mut row: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent"),
            "agent_kind": "antigravity-acp",
            "status": { "state": "error", "detail": "session closed" }
        }))
        .unwrap();
        assert_eq!(row.failed_run_guard(), Some(FailedRun::Unknown));
        let missing = DeleteGuard::for_session(&row);
        assert_eq!(missing.failed_run(), Some(FailedRun::Unknown));
        assert!(row.bulk_replace_refusal(Some(missing)).is_some());
        let failed = |byte| SessionStatus::Error {
            detail: "session closed".into(),
            failed_run: Some(FailedRun::Id([byte; 16])),
            agent_ended: false,
        };
        row.status = failed(1);
        let shown = DeleteGuard::for_session(&row);
        assert_eq!(shown.failed_run(), Some(FailedRun::Id([1; 16])));
        assert!(shown.refuse_if_tabs_open());
        assert_eq!(row.bulk_replace_refusal(Some(shown)), None);
        assert!(row.bulk_replace_refusal(Some(missing)).is_some());
        row.status = failed(2);
        assert!(row.bulk_replace_refusal(Some(shown)).is_some());
        row.tabs.push(TabInfo {
            id: "tab".into(),
            number: None,
        });
        let with_tabs = DeleteGuard::for_session(&row);
        assert_eq!(with_tabs.failed_run(), Some(FailedRun::Id([2; 16])));
        assert!(!with_tabs.refuse_if_tabs_open());
        assert!(!with_tabs.only_if_agent_ended() && !with_tabs.only_if_nothing_alive());
        assert!(with_tabs.warned_about_tabs() && !shown.warned_about_tabs());
        row.agent_kind = AgentKind::Generic;
        assert_eq!(row.failed_run_guard(), None);
        assert_eq!(row.failed_run(), None);
        assert_eq!(DeleteGuard::for_session(&row), DeleteGuard::AgentEnded);
    }

    /// Why: the supervisor ends a tab that stopped answering only under
    /// consent that covered the tabs (R-9BG71). A guard wrongly counted as
    /// such consent would close a shell nobody was told about.
    ///
    /// Specified: consent given over an ended agent with tabs showing
    /// covers them; a guard that allows no tabs, and one that describes no
    /// screen, do not say so. The failed-run guards are checked with the
    /// rows they are drawn from.
    #[test]
    fn only_a_guard_drawn_beside_open_tabs_covers_them() {
        assert!(DeleteGuard::AgentEnded.warned_about_tabs());
        for guard in [
            DeleteGuard::Unconditional,
            DeleteGuard::NoTabs,
            DeleteGuard::NothingAlive,
        ] {
            assert!(!guard.warned_about_tabs(), "{guard:?}");
        }
    }

    /// Why: the helm caches these rows across upgrades and keeps a cached
    /// status against an `Unknown` unless the mark says otherwise
    /// (R-8F034). A row from before the mark must therefore decode as
    /// provisional, or an upgraded helm would drop good statuses, and an
    /// unmarked row must encode as it always did.
    ///
    /// Specified: a row with no `unknown_authoritative` decodes as a
    /// provisional Unknown and encodes without the field; a marked Unknown
    /// survives the round trip, is not provisional, and does not count its
    /// agent as ended, so its Delete promises nothing about the agent; a
    /// definite status is never provisional.
    #[farhelm_testtrace::test]
    fn an_authoritative_unknown_is_marked_and_an_unmarked_one_is_provisional() {
        let mut row: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent"),
            "agent_kind": "antigravity-acp",
            "status": { "state": "unknown" }
        }))
        .expect("a row from before the mark decodes");
        assert!(row.has_provisional_unknown_status());
        let encoded = serde_json::to_value(&row).expect("encode");
        assert!(encoded.get("unknown_authoritative").is_none(), "{encoded}");

        row.unknown_authoritative = true;
        let encoded = serde_json::to_value(&row).expect("encode");
        assert_eq!(encoded["unknown_authoritative"], true);
        let decoded: SessionInfo = serde_json::from_value(encoded).expect("decode");
        assert_eq!(decoded, row);
        assert!(!decoded.has_provisional_unknown_status());
        assert!(!decoded.agent_known_ended());
        assert_eq!(DeleteGuard::for_session(&decoded), DeleteGuard::NoTabs);

        row.unknown_authoritative = false;
        row.status = SessionStatus::Exited { exit_code: Some(0) };
        assert!(!row.has_provisional_unknown_status());
    }

    /// Why: a stopped, failed direct agent used to keep blocking Uninstall
    /// and keep Delete asking whether to stop it, because no listing could
    /// say its process was gone. `agent_ended` says so; this pins how it
    /// travels and what each guard accessor makes of it.
    ///
    /// Specification:
    /// - the field is omitted from the JSON while `false`, so a grid session's
    ///   `Error` (and every Error before the field) encodes as before, and an
    ///   older cached row without it decodes as `false`;
    /// - on a direct agent's `Error` it is what `agent_known_ended` answers,
    ///   and once it is set `failed_run_guard` is `None` (new consent uses the
    ///   ended-agent guards) while `failed_run` still names the run;
    /// - a `FailedRun` guard drawn while the run might still run passes a
    ///   Replace's pre-create check after exactly that run has ended, with the
    ///   tabs unchanged, and still refuses for another run or new tabs.
    #[farhelm_testtrace::test]
    fn an_ended_direct_error_takes_ended_agent_guards_and_still_matches_its_run() {
        let mut row: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent"),
            "agent_kind": "antigravity-acp",
            "status": { "state": "error", "detail": "session closed",
                        "failed_run": "01010101010101010101010101010101" }
        }))
        .expect("a cached Error without agent_ended decodes");
        assert!(matches!(
            row.status,
            SessionStatus::Error {
                agent_ended: false,
                ..
            }
        ));
        assert!(!row.agent_known_ended());
        let drawn_while_running = DeleteGuard::for_session(&row);
        assert_eq!(
            drawn_while_running,
            DeleteGuard::FailedRun {
                run: FailedRun::Id([1; 16]),
                refuse_if_tabs_open: true,
            }
        );
        let running_json = serde_json::to_value(&row.status).expect("encode");
        assert!(running_json.get("agent_ended").is_none());

        row.status = SessionStatus::Error {
            detail: "session closed".into(),
            failed_run: Some(FailedRun::Id([1; 16])),
            agent_ended: true,
        };
        let ended_json = serde_json::to_value(&row.status).expect("encode");
        assert_eq!(ended_json["agent_ended"], true);
        assert_eq!(
            serde_json::from_value::<SessionStatus>(ended_json).expect("decode"),
            row.status
        );
        assert!(row.agent_known_ended());
        assert_eq!(row.failed_run_guard(), None);
        assert_eq!(row.failed_run(), Some(FailedRun::Id([1; 16])));
        assert_eq!(DeleteGuard::for_session(&row), DeleteGuard::NothingAlive);
        assert_eq!(drawn_while_running.failed_run_refusal(&row), None);
        assert_eq!(row.bulk_replace_refusal(Some(drawn_while_running)), None);
        assert!(
            DeleteGuard::FailedRun {
                run: FailedRun::Id([2; 16]),
                refuse_if_tabs_open: true,
            }
            .failed_run_refusal(&row)
            .is_some()
        );
        row.tabs.push(TabInfo {
            id: "tab".into(),
            number: None,
        });
        assert_eq!(DeleteGuard::for_session(&row), DeleteGuard::AgentEnded);
        assert!(
            row.bulk_replace_refusal(Some(drawn_while_running))
                .is_some()
        );

        // A grid session's Error is ended whatever the flag, and never
        // writes it, so its wire form is unchanged.
        let grid = SessionStatus::Error {
            detail: "exec failed".into(),
            failed_run: None,
            agent_ended: false,
        };
        assert_eq!(
            serde_json::to_value(&grid).expect("encode"),
            serde_json::json!({ "state": "error", "detail": "exec failed" })
        );
    }

    /// The GitHub-checkout vocabulary is protocol 24's surface, so its wire
    /// JSON is golden-pinned like every request/reply pair before it: a
    /// serde-attribute change here would compile and pass a round-trip
    /// while quietly producing bytes a peer on the same version cannot
    /// parse. It also pins the reply's correlation by `req_id`.
    #[farhelm_testtrace::test]
    fn github_checkout_message_json_shapes_are_pinned() {
        let preview_request = ControlMsg::GithubCheckoutPreview {
            req_id: 21,
            request: GithubPreviewRequest {
                host: None,
                expected_incarnation: None,
                repo: "acme/bar".to_string(),
                title: None,
                root: None,
                config_revision: None,
            },
        };
        assert_eq!(
            serde_json::to_value(&preview_request).unwrap(),
            serde_json::json!({
                "type": "github_checkout_preview",
                "req_id": 21,
                "request": {
                    "host": null,
                    "expected_incarnation": null,
                    "repo": "acme/bar",
                    "title": null,
                    "root": null,
                    "config_revision": null,
                },
            })
        );

        let previewed = ControlMsg::GithubCheckoutPreviewed {
            req_id: 22,
            preview: GithubPreviewResponse {
                canonical_root: "/checkouts".to_string(),
                basename: "bar".to_string(),
                cwd: "/checkouts/bar".to_string(),
                config_revision: 3,
                claim_context: ClaimContext {
                    host: "host-1".to_string(),
                    incarnation: 9,
                },
            },
        };
        assert_eq!(
            serde_json::to_value(&previewed).unwrap(),
            serde_json::json!({
                "type": "github_checkout_previewed",
                "req_id": 22,
                "preview": {
                    "canonical_root": "/checkouts",
                    "basename": "bar",
                    "cwd": "/checkouts/bar",
                    "config_revision": 3,
                    "claim_context": {"host": "host-1", "incarnation": 9},
                },
            })
        );
    }

    /// The SessionInfo extension is additive within one decoder only in the
    /// DECODE direction: an old frame without the fields must decode with
    /// both absent (as with pre-checkout senders), and a new frame must
    /// roundtrip both. The golden JSON also pins the exact keys, so a key
    /// rename cannot pass silently behind the `Option` defaults.
    #[farhelm_testtrace::test]
    fn session_info_github_fields_decode_absent_and_roundtrip() {
        let mut info = SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: crate::AgentKind::Generic,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 0,
            last_activity_at: 0,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status: SessionStatus::default(),
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        info.github_repo = Some(parse_github_repo("acme/bar").expect("valid repo"));
        info.working_copy = Some(WorkingCopyInfo {
            id: "wc-1".to_string(),
            repo: parse_github_repo("acme/bar").expect("valid repo"),
            canonical_path: "/checkouts/bar".to_string(),
            origin_session_id: "sess-1".to_string(),
        });

        let json = serde_json::to_value(&info).unwrap();
        assert_eq!(
            json["github_repo"],
            serde_json::json!({"owner": "acme", "name": "bar"})
        );
        assert_eq!(json["working_copy"]["id"], serde_json::json!("wc-1"));
        let decoded: SessionInfo = serde_json::from_value(json).unwrap();
        assert_eq!(decoded, info);

        // The old-frame half: delete both keys and decode again.
        let old = serde_json::to_value(&info).unwrap();
        let old = match old {
            serde_json::Value::Object(mut map) => {
                map.remove("github_repo");
                map.remove("working_copy");
                serde_json::Value::Object(map)
            }
            _ => panic!("expected an object"),
        };
        let decoded: SessionInfo = serde_json::from_value(old).unwrap();
        assert_eq!(decoded.github_repo, None);
        assert_eq!(decoded.working_copy, None);
    }

    /// The create payload's compat story, pinned at both ends: a pre-checkout
    /// encoder's create (no `github_checkout` key at all) decodes with the
    /// field `None`, and a present payload roundtrips. Together with the
    /// exact-match handshake this is what makes the field's addition
    /// invisible to old peers until the handshake refuses them.
    #[farhelm_testtrace::test]
    fn create_session_github_checkout_decodes_absent_and_roundtrips() {
        let repo = parse_github_repo("acme/bar").expect("valid repo");
        let resolved = ResolvedGithubCheckout {
            client_identity: "fixture-request".into(),
            agent_wrapper_supplied: false,
            wrapper_approved: false,
            repo,
            root: "/checkouts".to_string(),
            post_clone: Some("cargo fetch".to_string()),
            claude_trust: false,
            keep_spare: false,
            preview: CheckoutPreviewBinding {
                canonical_root: "/checkouts".to_string(),
                basename: "bar".to_string(),
                cwd: "/checkouts/bar".to_string(),
                config_revision: 3,
            },
        };
        let with_payload = ControlMsg::CreateSession {
            bulk_replace: None,
            agent_replace: None,
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            goal_consent: None,
            req_id: 30,
            cwd: "/checkouts/bar".to_string(),
            launch: Some(SessionLaunch::plain_command("claude")),
            inherit_agent: false,
            title: None,
            cols: 80,
            rows: 24,
            intent_key: None,
            confirm_yolo: false,
            github_checkout: Some(resolved.clone()),
            key_lives_with_session: false,
            request_fingerprint: None,
        };
        let decoded: ControlMsg =
            serde_json::from_value(serde_json::to_value(&with_payload).unwrap()).unwrap();
        assert_eq!(decoded, with_payload);

        let mut old_shape = serde_json::to_value(&with_payload).unwrap();
        old_shape["github_checkout"] = serde_json::Value::Null;
        let decoded: ControlMsg = serde_json::from_value(old_shape).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            goal_consent: None,
            github_checkout,
            ..
        } = decoded
        else {
            panic!("expected a CreateSession");
        };
        assert_eq!(
            github_checkout, None,
            "a pre-checkout create must decode as an ordinary create with no checkout intent"
        );

        // And with the key REMOVED entirely — a pre-checkout encoder's actual
        // byte shape, since this crate's encoder never omitted a field, but
        // an older hand-rolled JSON may not carry it either.
        let mut old_shape = serde_json::to_value(&with_payload).unwrap();
        if let serde_json::Value::Object(ref mut map) = old_shape {
            map.remove("github_checkout");
        }
        let decoded: ControlMsg = serde_json::from_value(old_shape).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            goal_consent: None,
            github_checkout,
            ..
        } = decoded
        else {
            panic!("expected a CreateSession");
        };
        assert_eq!(
            github_checkout, None,
            "a create with no checkout key at all must decode as an ordinary create"
        );
        let _ = resolved;
    }

    /// The same command text with and without a declaration must get
    /// distinct advice even when both launches have the generic kind.
    #[farhelm_testtrace::test]
    fn command_restart_refusal_uses_the_declaration() {
        for agent in [None, Some(LaunchHarness::OpenCode)] {
            let launch = SessionLaunch::Command(CommandLaunch {
                custom_agent: None,
                command: "opencode".into(),
                agent,
                yolo: false,
                resume: None,
            });
            let reason = RestartOffer::NoConversationReporting
                .unavailable_reason(
                    AgentKind::Generic,
                    LaunchKind::Command,
                    launch.is_shell(),
                    launch.is_undeclared_command(),
                    false,
                    &PersistentHookSetup::NotRequested,
                )
                .unwrap();
            assert_eq!(
                reason.contains("started without an agent type"),
                agent.is_none(),
                "{reason}"
            );
            assert_eq!(
                reason.contains("choose an agent type"),
                agent.is_none(),
                "{reason}"
            );
            assert!(reason.contains("Replace"), "{reason}");
        }
    }

    /// Bash has no agent conversation. Every refusal should lead back to
    /// the app's shell replacement action, without changing an offered Resume.
    #[farhelm_testtrace::test]
    fn shell_restart_refusals_explain_how_to_start_a_fresh_shell() {
        for offer in [
            RestartOffer::Resume,
            RestartOffer::NotCaptured,
            RestartOffer::NoConversationReporting,
            RestartOffer::NoResumeCommand,
        ] {
            let reason = offer.unavailable_reason(
                AgentKind::Generic,
                LaunchKind::Agent,
                true,
                false,
                true,
                &PersistentHookSetup::NotRequested,
            );
            assert_eq!(reason.is_none(), offer == RestartOffer::Resume);
            if let Some(reason) = reason {
                assert!(
                    reason.contains("Replace in the app")
                        && reason.contains("fresh shell")
                        && !reason.contains("agent"),
                    "{reason}"
                );
            }
        }
    }

    /// A command can declare Muse for reporting without opting into Resume. An older composed Muse launch can
    /// report conversations too, but its missing stored resume command was never a choice on the Command tab.
    #[farhelm_testtrace::test]
    fn no_resume_reason_follows_the_launch_kind() {
        let offer = RestartOffer::NoResumeCommand;
        assert_eq!(
            offer
                .unavailable_reason(
                    AgentKind::Muse,
                    LaunchKind::Agent,
                    false,
                    false,
                    false,
                    &PersistentHookSetup::Installed
                )
                .as_deref(),
            Some("This session has no saved resume command. To start over, use Replace in the app")
        );
        assert_eq!(
            offer
                .unavailable_reason(
                    AgentKind::Muse,
                    LaunchKind::Command,
                    false,
                    false,
                    false,
                    &PersistentHookSetup::Installed
                )
                .as_deref(),
            Some(
                "This session's command isn't configured for Resume. To start over, use Replace in the app"
            )
        );
    }

    /// A command or legacy launch can report the same agent as a composed launch, but neither accepts a named
    /// restart. A custom launch's stored command alone says nothing about its current registration.
    #[farhelm_testtrace::test]
    fn restart_refusals_omit_unavailable_or_unconfirmed_named_restarts() {
        for (kind, launch) in [
            (AgentKind::Claude, LaunchKind::Command),
            (AgentKind::Claude, LaunchKind::Legacy),
            (AgentKind::Custom, LaunchKind::Agent),
        ] {
            let reason = RestartOffer::NotCaptured
                .unavailable_reason(
                    kind,
                    launch,
                    false,
                    false,
                    false,
                    &PersistentHookSetup::Installed,
                )
                .unwrap();
            assert!(reason.contains("Replace"), "{reason}");
            assert!(!reason.contains("Restart with"), "{reason}");
        }
    }

    /// A not-yet-captured launch distinguishes missing consent, a failed installation, and ordinary per-agent
    /// readiness. Both persistent hook agents use the same Settings route in the supervisor's refusal, and the
    /// terminal keeps the escaped host error. Even a failed setup leaves named restart available.
    #[farhelm_testtrace::test]
    fn persistent_hooks_explain_restart_readiness_from_the_launch_result() {
        for (kind, timing) in [
            (AgentKind::Grok, "after the first reply"),
            (AgentKind::Antigravity, "after the first prompt"),
        ] {
            let reason = |setup| {
                RestartOffer::NotCaptured
                    .unavailable_reason(kind, LaunchKind::Agent, false, false, false, setup)
                    .expect("there is no conversation to resume")
            };
            let missing = reason(&PersistentHookSetup::NotRequested);
            let agent = kind.display_name().unwrap();
            assert!(missing.contains(&format!("Settings → Agents → {agent}")));
            assert!(missing.contains("start a new session"));
            assert!(
                missing.contains("In the app, use Restart with…"),
                "{missing}"
            );
            let installed = reason(&PersistentHookSetup::Installed);
            assert!(installed.contains(timing), "{installed}");
            let failed = reason(&PersistentHookSetup::Failed {
                reason: "تعذّر\u{202e}".into(),
            });
            assert_eq!(
                failed,
                format!(
                    "Farhelm could not set up its {agent} conversation hooks (تعذّر<U+202E>). \
                     In the app, use Restart with… to specify the conversation, or Replace to start over"
                )
            );
        }
    }

    /// A long first turn can delay the saved records indefinitely. Only the ID
    /// is due by the first prompt, and both audiences need to know when a new
    /// or loaded conversation normally becomes resumable.
    #[farhelm_testtrace::test]
    fn grok_build_reports_its_id_before_a_new_conversation_can_resume() {
        let timing = AgentKind::Grok.restart_readiness().unwrap();
        assert!(timing.due_by_first_prompt());
        for wording in [ReadinessWording::Neutral, ReadinessWording::ToTheUser] {
            let clause = timing.clause(wording);
            for fact in [
                "ID at startup",
                "Farhelm verifies the saved conversation",
                "after the first reply",
                "when an existing conversation opens",
            ] {
                assert!(clause.contains(fact), "{clause}");
            }
        }
    }

    /// Built-in reporters have a known readiness moment with wording for both readers.
    /// A user-provided reporter cannot predict when it writes a conversation.
    /// Once the session has ended there is no timing to give (R-C34JG): the
    /// refusal says that the conversation was never captured, or for Grok
    /// Build 2.x that no saved conversation was found, because that agent's
    /// report may have arrived and only its saved records are missing.
    ///
    /// Why: these are the one source of the "when does Restart become
    /// available" facts for the app, the supervisor's refusal and the agent
    /// instructions. A kind added without them would silently fall back to
    /// the generic wording on every surface, and a second-person clause in
    /// the neutral wording would tell an agent to submit a prompt itself.
    #[farhelm_testtrace::test]
    fn every_reporting_kind_says_when_restart_becomes_available() {
        for &kind in AgentKind::ALL {
            let name = kind.display_name();
            let readiness = kind.restart_readiness();
            if readiness.is_none() {
                let expected_name = match kind {
                    AgentKind::Generic => None,
                    AgentKind::Custom => Some("Custom agent"),
                    AgentKind::Claude
                    | AgentKind::Codex
                    | AgentKind::Goose
                    | AgentKind::Pi
                    | AgentKind::Omp
                    | AgentKind::Grok
                    | AgentKind::Antigravity
                    | AgentKind::AntigravityAcp
                    | AgentKind::ClaudeDirect
                    | AgentKind::CodexDirect
                    | AgentKind::Muse => {
                        panic!("reporting kind {kind:?} must declare its readiness")
                    }
                };
                assert_eq!(name, expected_name);
                assert_eq!(readiness, None);
                let reason = RestartOffer::NotCaptured
                    .unavailable_reason(
                        kind,
                        LaunchKind::Agent,
                        false,
                        false,
                        false,
                        &PersistentHookSetup::Installed,
                    )
                    .unwrap();
                assert!(!reason.contains("normally becomes available"), "{reason}");
                continue;
            }
            let (name, readiness) = (name.unwrap(), readiness.unwrap());
            let to_user = readiness.clause(ReadinessWording::ToTheUser);
            let neutral = readiness.clause(ReadinessWording::Neutral);
            assert!(!to_user.is_empty() && !neutral.is_empty(), "{kind:?}");
            assert!(
                !neutral
                    .split(' ')
                    .any(|word| matches!(word, "you" | "your")),
                "{kind:?}: {neutral}"
            );
            let reason = RestartOffer::NotCaptured
                .unavailable_reason(
                    kind,
                    LaunchKind::Agent,
                    false,
                    false,
                    false,
                    &PersistentHookSetup::Installed,
                )
                .unwrap();
            let ended = RestartOffer::NotCaptured
                .unavailable_reason(
                    kind,
                    LaunchKind::Agent,
                    false,
                    false,
                    true,
                    &PersistentHookSetup::Installed,
                )
                .unwrap();
            assert!(!reason.contains("feedback"), "{reason}");
            match kind.stream_kind() {
                // A directly integrated kind still declares its readiness, for the agent instructions, but its
                // refusal states none (`a_direct_agents_restart_refusal_names_no_timing`).
                StreamKind::DirectAgent => {
                    if kind.requires_confirmed_conversation() {
                        assert!(reason.contains("Start a new session"), "{reason}");
                        assert!(
                            !reason.contains("Replace") && !reason.contains("ID"),
                            "{reason}"
                        );
                    } else {
                        assert!(
                            reason.contains("To start over, use Replace in the app"),
                            "{reason}"
                        );
                    }
                    assert_eq!(reason, ended, "{kind:?}");
                    assert!(!reason.contains("becomes available"), "{reason}");
                    continue;
                }
                StreamKind::Grid => {}
            }
            // Grok Build 2.x reports its ID before the saved records Restart needs, so an ended session's ID may
            // have been captured.
            let ended_reason = if readiness == RestartReadiness::GrokBuild {
                format!("couldn't find a saved conversation to resume for this {name} session")
            } else {
                format!("never captured this {name} session's conversation")
            };
            assert_eq!(
                ended,
                format!(
                    "Restart needs this session's own conversation, and Farhelm {ended_reason}. \
                     In the app, use Restart with… to specify the conversation, or Replace to start over"
                ),
                "an ended session will not report again"
            );
            assert!(reason.contains("In the app, use Restart with…"), "{reason}");
            assert!(reason.contains("or Replace to start over"), "{reason}");
            assert!(
                reason.contains(&format!(
                    "For {name} sessions, Restart normally becomes available {neutral}"
                )),
                "{reason}"
            );
        }
        assert_eq!(
            AgentKind::Codex.restart_readiness(),
            Some(RestartReadiness::FirstPrompt)
        );
        assert_eq!(
            RestartReadiness::FirstPrompt.clause(ReadinessWording::ToTheUser),
            "once you submit your first prompt"
        );
    }

    /// R-C34JG: a directly integrated agent's `not_captured` refusal states no timing and no capture; it says
    /// Farhelm has no conversation it can resume for the session, names the agent, points to Restart with on a
    /// launch whose agent can continue the conversation, and names Replace, running or ended alike.
    ///
    /// Why: that offer can stand for a run whose agent can continue no conversation (the supervisor's `direct_agent`
    /// R-A6JEC), where "Restart normally becomes available as soon as it starts" never comes true, and for a session
    /// that kept an earlier run's capture, where "never captured" is false. Restart with is the way back to a
    /// conversation; an agent sent only to Replace would start the session over and lose it.
    #[farhelm_testtrace::test]
    fn a_direct_agents_restart_refusal_names_no_timing() {
        let expected = "Farhelm has no conversation it can resume for this Antigravity (Farhelm) session. \
                        In the app, use Restart with… to enter a conversation ID and choose a launch that can continue it. \
                        To start over, use Replace in the app";
        for ended in [false, true] {
            assert_eq!(
                RestartOffer::NotCaptured
                    .unavailable_reason(
                        AgentKind::AntigravityAcp,
                        LaunchKind::Agent,
                        false,
                        false,
                        ended,
                        &PersistentHookSetup::Installed,
                    )
                    .as_deref(),
                Some(expected),
                "ended: {ended}"
            );
        }
        assert_eq!(
            direct_not_captured_reason(None, LaunchKind::Agent),
            "Farhelm has no conversation it can resume for this session. In the app, use Restart with… to enter \
             a conversation ID and choose a launch that can continue it. To start over, use Replace in the app"
        );
    }

    /// `PROTOCOL_VERSION` is a load-bearing constant (see the version
    /// history linked from the const's own docs for the M2 bump to 3, the
    /// M2.5 bump to 4, the M3 bump to 5, the M4 bump to 6, the M5 bump to 7,
    /// the M6 bump to 8, the non-displacing attach's bump to 9, the M6.75
    /// bump to 10, M7's vocabulary bump to 11, and the bump to 12 for the
    /// agent-reported conversation identity pair). The bump to 13 adds the
    /// agent relay's `ControlMsg::AgentRequest`/`AgentResponse` pair — the
    /// first request shape that also travels supervisor→helm — plus two
    /// `ErrorKind` variants (`Unavailable`, `Timeout`) for its two
    /// relay-specific failures. New tagged variants either way, and so
    /// incompatible by this crate's own additive-discipline rule same as
    /// every prior bump. The bump to 14 removes session-list pagination
    /// from the wire (`ListSessions` lost `cursor`/`limit`, `SessionList`
    /// lost `total`/`next_cursor` and gained `truncated`) — field removals,
    /// the other non-additive case. The bump to 24 adds the GitHub-checkout
    /// messages and the optional `CreateSession::github_checkout` payload;
    /// version 25 adds the agent restart tag and its discovery capability;
    /// version 26 removes session archive state and operations. Version 27
    /// adds the Cursor harness variant; version 28 requires the conversation
    /// report's vendor discriminator; version 29 adds the Grok harness/kind
    /// pair. Version 81 adds Bash and Zsh launch types. Version 82 adds the
    /// Antigravity workspace-trust marker, which older supervisors cannot
    /// fill. Version 83 adds consent for persistent hook setup on a create
    /// or restart. Older supervisors would ignore that consent. Version 84
    /// makes a Claude launch's workspace-trust choice a pre-exec config edit.
    /// Older supervisors would accept the choice without applying it.
    /// Version 85 requires the supervisor to read the Claude recipe
    /// environment file now that the helm retires Claude settings delivery.
    /// Version 86 marks the unused last column of a wide wrap in the binary
    /// grid row.
    /// Version 87 requires supervisors that understand the Codex provider descriptor in the private recipe credentials
    /// file. An older supervisor would refuse a launch after the helm installed that descriptor.
    /// Version 88 adds custom agent launches and conversation reporting.
    /// Version 89 requires the agent relay to honor a named conversation on Create. An older helm would ignore it.
    /// Version 90 adds the Agents verb and reply. Older relays cannot decode their tags.
    /// Version 91 removes supervisor repository discovery. Suggestions use the helm's launch history.
    /// Version 92 adds the Tailscale request to agent host add. An older helm would ignore it and add the
    /// host as ordinary SSH.
    /// Version 93 adds the Notify verb and its Notified reply. Older relays cannot decode their tags.
    /// Version 94 adds launch-time extra instructions to CreateSession and RestartSession. An older supervisor would
    /// ignore them and start the agent without them.
    /// Version 95 makes the supervisor keep a change hint it could not queue owed and retry it, so the helm polls
    /// every thirty seconds instead of three. An older supervisor could drop a hint and leave a change unseen that long.
    /// Version 96 adds the SyncCredentialFile request and its CredentialFileSynced, CredentialFileBehind and
    /// CredentialFileReplaced replies, which deliver an ordinary SSH host's managed credential files over the helm
    /// connection in the helm's order. Older supervisors cannot decode their tags.
    /// Version 97 adds the experimental antigravity-acp agent kind, the required stream field on Attach and
    /// Attached, and the direct_agent messages of a directly integrated agent's terminal. An older peer cannot decode
    /// them and lacks the field.
    /// Version 98 adds the new_conversation direct-agent input, a viewer's request for a fresh conversation on the
    /// running agent (`/clear`). An older supervisor cannot decode its tag.
    /// Version 99 adds the direct-agent phase: a required phase field on the direct-agent snapshot and the live-only
    /// phase_changed event, so a viewer can tell a starting agent from a ready, failed or lost one. An older viewer
    /// cannot decode the event's tag and lacks the field.
    /// Version 100 makes `new_conversation` discard queued prompts even when the conversation stays open. The bytes
    /// are unchanged, but a version 99 supervisor would refuse the same input and keep the prompts (R-BHMV9).
    /// Version 101 adds the `grok-build` launch tag. Older peers cannot decode it
    /// and an older supervisor can start the retired `grok` choice.
    /// Version 102 guards a batch's Restart and both halves of its Replace.
    /// An older supervisor could ignore those fields and erase a session
    /// whose conversation became resumable after the batch started.
    /// Version 103 requires a Delete guard. An older supervisor could
    /// ignore it and close a tab the user never agreed to stop.
    /// Version 104 binds actions on a direct Error to that launch. An
    /// older supervisor could stop a replacement or seal its environment.
    /// Version 105 adds the run a direct-agent snapshot shows, required, so a
    /// viewer never sends prompts typed for one run to its replacement.
    /// Version 106 stops the helm compiling a Codex launch's reasoning effort
    /// and workspace trust into its command; the supervisor carries them in
    /// the launch's per-session profile, and, for a Guarded launch, the
    /// approval and sandbox settings that keep later conversations Guarded
    /// (the command's `--approve-for-me` covers only the first). An older
    /// supervisor would start Codex without these settings (R-AM8G7).
    /// Version 107 gives each prompt the supervisor holds a required id and
    /// adds the live-only queue_updated event and the retract_queued input.
    /// An older viewer cannot decode the event's tag and an older supervisor
    /// cannot decode the input's.
    /// Version 108 reports running shell children. A peer that omits the
    /// sample would otherwise let the helm suspend a busy shell.
    /// Version 109 marks the decision to count an open voice recording as
    /// activity. The recording report itself travels only on the UI channel.
    /// Version 110 lets a direct-agent turn finish without a known time.
    /// Older viewers require that time and cannot decode the live
    /// `turn_uncertain` event. Snapshots now require the same uncertainty
    /// information on an active turn even after the gap has trimmed away.
    /// Version 111 removes the shell child sample. A helm expecting the
    /// sample would read its absence as proof that the shell is idle.
    /// Version 112 counts recordings toward the prompt queue budget. An older
    /// peer would ignore them and disagree about whether the next prompt fits.
    /// Version 113 marks the `Unknown` of an agent host refused for good as
    /// authoritative. An older helm would ignore the mark and keep showing a
    /// cached `Exited`, whose Delete the supervisor then refuses.
    /// Version 114 requires an ID on every prompt sent to a direct agent and
    /// names a refused prompt with the live-only `prompt_refused` event,
    /// whose tag an older viewer cannot decode. A supervisor that ignored
    /// the ID would never return it, and the app settles its prompts by it
    /// (R-A70GF).
    /// Version 115 carries a direct agent's form questions: the snapshot's
    /// pending forms, three events whose tags an older viewer cannot decode
    /// and the answer an older supervisor cannot. A viewer that ignored the
    /// pending forms would show a stuck agent and no way to answer it.
    /// Version 116 raises `MAX_TCP_TUNNEL_CONNECTIONS` from 64 to 256. No
    /// message carries the number, but a helm still at 64 would refuse most
    /// of a burst that a supervisor at 256 accepts (R-8GDN4).
    /// Version 117 stops carrying which session started another one (R-WFSX2):
    /// a create, a listed session and a spawn's placement each lose `parent`,
    /// and removing a field earns a bump.
    /// Version 118 replaces a direct agent's `cancel_turn` input with `stop`,
    /// which names what it stops, and adds the live-only `pending_changed`
    /// event. An older supervisor cannot decode the input's tag and an older
    /// viewer cannot decode the event's.
    /// Version 119 adds the live-only `clear_refused` event, which an older
    /// viewer cannot decode. Before release, it also made stops and queue
    /// updates name a waiting prompt by its permanent prompt ID. A stop
    /// sent before the viewer learns whether a prompt queued can take it
    /// back if it did. The same version gained the prompt record and
    /// save acknowledgements, a conversation count and whether a pending
    /// clear has opened its conversation. A viewer needs all four to
    /// decide what to do with drafts across a reconnect.
    /// Version 120 adds `clear` to template edits. An older relay or helm
    /// would silently drop the removals and keep the settings.
    /// Version 121 adds the direct-agent stop reason `superseded`, which
    /// an older viewer cannot decode.
    /// Version 122 marks shortened edits in the direct-agent stream.
    /// An older viewer would ignore the mark and count only the lines
    /// left in the transcript as though it had the whole edit.
    /// Version 123 adds the cache clear request and reply. Older peers
    /// cannot decode either tag.
    /// Version 124 adds the oldest retained line to grid history batches,
    /// which a viewer can no longer work out from a row count.
    /// Version 125 keeps the alternate screen at its size at exit. An
    /// older supervisor could discard rows and columns on resize or
    /// reattach. An older viewer cannot pan to see the retained cells.
    /// Version 126 adds `input_failed`. A peer that knows only the
    /// earlier detach codes cannot decode this notice.
    /// Version 127 adds the two Delete refusal kinds an older helm
    /// cannot decode and the force flag an older supervisor would ignore.
    /// Version 128 requires the supervisor to honor Stop's work check.
    /// An older supervisor would ignore it and could kill an agent that
    /// started working since the user clicked Stop.
    /// Version 129 separates a permission choice from ordinary viewer
    /// input. An older supervisor accepts mode writes without checking
    /// which viewer saw the offer. Version 129 also adds the
    /// `RestartNeedsStopConsent` error kind, which older peers cannot decode.
    /// Version 130 adds the claude-direct agent kind. An older helm
    /// can't decode a session list containing it.
    /// Version 131 requires platform evidence before Claude approval
    /// and the origin of a reset before sending prompts held during Clear.
    /// An older helm would ask even on an unsupported host.
    /// Version 132 requires a launch number for terminal sessions too.
    /// Without it a delayed Rename can restore an older command.
    /// Version 133 adds a manual Compact request, stop target and refusal.
    /// An older viewer would also miss the pause in sending and display
    /// an estimate as an ordinary context reading.
    /// Version 134 says what each listed prompt waits for and which sent
    /// prompts are still unread. An older viewer would show a steer the
    /// agent already accepted as queued and offer to take it back. It also
    /// adds the end of a turn whose prompt one of the agent's hooks blocked.
    /// Version 135 carries the source, guard and any copied launch in
    /// both halves of an agent's Replace.
    /// An older supervisor could ignore them and start a second session
    /// even when it would refuse to delete the first. This version
    /// also distinguishes a failed launch that left a session behind.
    /// Version 136 adds in-place Replace. An older supervisor could
    /// silently apply a stale Stop to the replacement agent.
    /// Pinning the value here makes an accidental re-bump (or a forgotten
    /// one, if a later change needed it) a loud test failure rather than
    /// a silent drift discovered only by two builds refusing to talk to each other.
    ///
    /// The version-skew tests in the helm and the farhelm e2e suite are
    /// deliberately written against `PROTOCOL_VERSION ± 1` rather than
    /// against a literal, so they FOLLOW this constant instead of needing
    /// an edit per bump; this test and the literal-30 skew check below are
    /// the places the number itself is asserted.
    #[farhelm_testtrace::test]
    fn protocol_version_is_pinned_at_136() {
        assert_eq!(PROTOCOL_VERSION, 136);
    }

    /// An edit omits empty clears and carries only the requested removals.
    /// Ignoring even one unknown name could let a partial edit succeed.
    #[farhelm_testtrace::test]
    fn template_edit_round_trips_clears_and_refuses_unknown_fields() {
        let edit = |clear| AgentVerb::TemplateEdit {
            name: "dev".into(),
            fields: Default::default(),
            clear,
            host: None,
            shortcuts: Default::default(),
        };
        let empty = edit(TemplateFieldClear::default());
        let wire = serde_json::to_value(&empty).unwrap();
        assert!(wire.get("clear").is_none());
        assert_eq!(serde_json::from_value::<AgentVerb>(wire).unwrap(), empty);

        let removals = edit(TemplateFieldClear {
            model: true,
            permissions: true,
            ..Default::default()
        });
        let mut wire = serde_json::to_value(&removals).unwrap();
        assert_eq!(
            wire["clear"],
            serde_json::json!({"model": true, "permissions": true})
        );
        assert_eq!(
            serde_json::from_value::<AgentVerb>(wire.clone()).unwrap(),
            removals
        );
        wire["clear"]["command"] = serde_json::json!(true);
        assert!(serde_json::from_value::<AgentVerb>(wire).is_err());
    }

    /// Discovery is a read-only relay with a fixed reply tag and only the fields needed to choose
    /// an agent. An accidental command field would disclose a private registration to sessions.
    #[farhelm_testtrace::test]
    fn agent_discovery_relays_choices_without_commands_or_approval() {
        let verb = AgentVerb::Agents {};
        assert!(!verb.is_mutating());
        assert!(!verb.may_wait_for_user());
        assert!(!verb.may_launch_environment());
        assert_eq!(
            serde_json::to_value(verb).unwrap(),
            serde_json::json!({"verb": "agents"})
        );
        let reply = AgentReply::Agents {
            agents: vec![AgentListingEntry {
                id: "review-code".into(),
                kind: AgentListingKind::Custom,
                display_name: "Review Code".into(),
                supports_named_conversation: false,
                supports_initial_prompt: false,
                supports_model: true,
                supports_effort: true,
            }],
            caller_host_id: "fixture-entry".into(),
        };
        let wire = serde_json::json!({
            "reply": "agents",
            "caller_host_id": "fixture-entry",
            "agents": [{
                "id": "review-code", "kind": "custom", "display_name": "Review Code",
                "supports_named_conversation": false, "supports_initial_prompt": false,
                "supports_model": true, "supports_effort": true,
            }]
        });
        assert_eq!(serde_json::to_value(&reply).unwrap(), wire);
        assert_eq!(serde_json::from_value::<AgentReply>(wire).unwrap(), reply);
    }

    /// Spec: `farhelm agent create --recipe` travels as its own verb tag,
    /// carries the container host only when given, and is a mutation that
    /// may wait for the user and then for an environment launch; `create`
    /// and `clone` may launch one too, while lifecycle verbs and listings do
    /// not (R-VZRF9, R-J2P84).
    ///
    /// Why: the tag is what makes a helm from before it refuse the request
    /// instead of creating an ordinary session, and the launch classification
    /// is what keeps the relay from giving up on a launch the user allowed.
    #[farhelm_testtrace::test]
    fn create_environment_has_its_own_tag_and_the_launch_wait() {
        let tensorlake = AgentVerb::CreateEnvironment {
            recipe: "dev".into(),
            container_host: None,
            templates: Vec::new(),
            edits: crate::launcher::TemplateFields::default(),
        };
        let wire = serde_json::json!({"verb": "create_environment", "recipe": "dev", "edits": {}});
        assert_eq!(serde_json::to_value(&tensorlake).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<AgentVerb>(wire).unwrap(),
            tensorlake
        );
        let container = AgentVerb::CreateEnvironment {
            recipe: "dev".into(),
            container_host: Some("build-box".into()),
            templates: vec!["base".into()],
            edits: crate::launcher::TemplateFields::default(),
        };
        let wire = serde_json::to_value(&container).unwrap();
        assert_eq!(wire["container_host"], "build-box");
        assert_eq!(
            serde_json::from_value::<AgentVerb>(wire).unwrap(),
            container
        );
        for verb in [&tensorlake, &container] {
            assert!(verb.is_mutating(), "{verb:?}");
            assert!(verb.may_wait_for_user(), "{verb:?}");
            assert!(verb.may_launch_environment(), "{verb:?}");
        }
        // An ordinary create names no recipe, but a template it names can still
        // make it build an environment, so it gets the long wait too (R-VG710).
        assert!(
            AgentVerb::Create {
                host: None,
                templates: vec!["base".into()],
                edits: crate::launcher::TemplateFields::default(),
                conversation: None,
                intent_key: None,
                confirm_yolo: false,
                spawn: None,
            }
            .may_launch_environment()
        );
        assert!(
            AgentVerb::Clone {
                source_session_id: None,
                host: None,
                cwd: None,
                title: None,
                intent_key: None,
                confirm_yolo: false,
            }
            .may_launch_environment()
        );
        for verb in [
            AgentVerb::Hosts {},
            AgentVerb::Stop { session_id: None },
            AgentVerb::Delete {
                session_id: None,
                stop_if_running: false,
            },
        ] {
            assert!(!verb.may_launch_environment(), "{verb:?}");
        }
    }

    /// A follow-up is an approved mutation even though its success has no
    /// session row. The distinct reply prevents another empty acknowledgement
    /// from being mistaken for prompt delivery.
    #[farhelm_testtrace::test]
    fn agent_prompt_wire_shape_retains_fencing_and_approval() {
        let verb = AgentVerb::Prompt {
            session_id: Some("target".into()),
            prompt: "first\n\tlast".into(),
        };
        let wire =
            serde_json::json!({"verb":"prompt","session_id":"target","prompt":"first\n\tlast"});
        assert_eq!(serde_json::to_value(&verb).unwrap(), wire);
        assert_eq!(serde_json::from_value::<AgentVerb>(wire).unwrap(), verb);
        assert!(verb.is_mutating());
        assert!(verb.may_wait_for_user());
        let reply = AgentReply::Prompted {};
        let wire = serde_json::json!({"reply":"prompted"});
        assert_eq!(serde_json::to_value(&reply).unwrap(), wire);
        assert_eq!(serde_json::from_value::<AgentReply>(wire).unwrap(), reply);
    }

    /// The relay's open fixes the binary channel's bidirectional meaning.
    /// Admission is request-correlated, while byte credit and endings route
    /// by channel; keeping these distinct prevents a missing pending reply.
    #[farhelm_testtrace::test]
    fn tcp_relay_wire_preserves_literal_and_request_reply_classification() {
        let request = ControlMsg::BeginTcpRelay {
            req_id: 17,
            session_id: "session".into(),
            channel: 7,
            address: Some("::1".parse().unwrap()),
            port: 3000,
        };
        let wire = r#"{"type":"begin_tcp_relay","req_id":17,"session_id":"session","channel":7,"address":"::1","port":3000}"#;
        assert_eq!(serde_json::to_string(&request).unwrap(), wire);
        assert_eq!(serde_json::from_str::<ControlMsg>(wire).unwrap(), request);
        assert_eq!(request.request_req_id(), Some(17));
        assert_eq!(request.reply_req_id(), None);
        let started = ControlMsg::TcpRelayStarted {
            req_id: 17,
            channel: 7,
        };
        assert_eq!(started.reply_req_id(), Some(17));
        assert_eq!(started.request_req_id(), None);
        for event in [
            ControlMsg::TcpRelayAck {
                channel: 7,
                received: 23,
            },
            ControlMsg::CloseTcpRelay { channel: 7 },
            ControlMsg::TcpRelayEnded {
                channel: 7,
                reason: None,
            },
        ] {
            assert_eq!(event.reply_req_id(), None);
            assert_eq!(event.request_req_id(), None);
            let encoded = serde_json::to_string(&event).unwrap();
            assert_eq!(serde_json::from_str::<ControlMsg>(&encoded).unwrap(), event);
        }
    }

    /// Claims and accepted sockets introduce another direction of events but
    /// never another destination authority. Pin every new tag and correlate
    /// only admission requests and replies; EOF/refusal remain unsolicited.
    #[farhelm_testtrace::test]
    fn accepted_tcp_tunnel_messages_have_pinned_tags_and_classification() {
        let messages = [
            (
                ControlMsg::ClaimTcpTunnelPorts {
                    req_id: 3,
                    ports: vec![3000, 4000],
                },
                r#"{"type":"claim_tcp_tunnel_ports","req_id":3,"ports":[3000,4000]}"#,
                Some(3),
                None,
            ),
            (
                ControlMsg::TcpTunnelPortsClaimed { req_id: 3 },
                r#"{"type":"tcp_tunnel_ports_claimed","req_id":3}"#,
                None,
                Some(3),
            ),
            (
                ControlMsg::TcpTunnelAccepted {
                    accepted: 9,
                    port: 3000,
                },
                r#"{"type":"tcp_tunnel_accepted","accepted":9,"port":3000}"#,
                None,
                None,
            ),
            (
                ControlMsg::BeginAcceptedTcpRelay {
                    req_id: 4,
                    accepted: 9,
                    channel: 7,
                },
                r#"{"type":"begin_accepted_tcp_relay","req_id":4,"accepted":9,"channel":7}"#,
                Some(4),
                None,
            ),
            (
                ControlMsg::RejectTcpTunnel { accepted: 9 },
                r#"{"type":"reject_tcp_tunnel","accepted":9}"#,
                None,
                None,
            ),
            (
                ControlMsg::TcpRelayEof { channel: 7 },
                r#"{"type":"tcp_relay_eof","channel":7}"#,
                None,
                None,
            ),
        ];
        for (message, wire, request, reply) in messages {
            assert_eq!(serde_json::to_string(&message).unwrap(), wire);
            assert_eq!(serde_json::from_str::<ControlMsg>(wire).unwrap(), message);
            assert_eq!(message.request_req_id(), request);
            assert_eq!(message.reply_req_id(), reply);
        }
        assert_eq!(MAX_TCP_TUNNEL_CONNECTIONS, 256);
        assert_eq!(MAX_TCP_TUNNEL_PORTS, 32);
    }

    /// Replace can wait for approval but never for a new environment.
    /// Keep the stop consent and the cleanup notice across both hops,
    /// with a reply tag that can't be mistaken for a create alone.
    #[farhelm_testtrace::test]
    fn agent_replace_carries_consent_and_both_results() {
        let host_id = "00000000-0000-4000-8000-000000000001";
        let verb = AgentVerb::Replace {
            session_id: Some(format!("{host_id}:old")),
            stop_if_running: true,
            templates: vec!["setup".into()],
            edits: launcher::TemplateFields {
                prompt: Some("begin".into()),
                ..Default::default()
            },
        };
        assert!(verb.is_mutating());
        assert!(verb.may_wait_for_user());
        assert!(!verb.may_launch_environment());
        let wire = serde_json::to_value(&verb).unwrap();
        assert_eq!(
            wire,
            serde_json::json!({
                "verb": "replace", "session_id": format!("{host_id}:old"), "stop_if_running": true,
                "templates": ["setup"], "edits": {"prompt": "begin"}
            })
        );
        assert_eq!(serde_json::from_value::<AgentVerb>(wire).unwrap(), verb);
        let reply = AgentReply::Replaced {
            session: AgentSession {
                agent_instance: None,
                id: format!("{host_id}:new"),
                host_id: host_id.into(),
                host: Some("builder".into()),
                title: "fresh".into(),
                cwd: "/srv/work".into(),
                agent: "codex".into(),
                launch: None,
                status: "running".into(),
                current: false,
                restart_offer: Default::default(),
                stale: false,
            },
            outcome: SessionDeleteOutcome {
                notice: Some("cleanup pending".into()),
                ..Default::default()
            },
        };
        let wire = serde_json::to_value(&reply).unwrap();
        assert_eq!(wire["reply"], "replaced");
        assert_eq!(serde_json::from_value::<AgentReply>(wire).unwrap(), reply);
    }

    /// Delete must retain mutation fencing and approval time, with distinct
    /// reply and wire guard shapes. Dropping the busy-target guard recreates
    /// a cross-session lock cycle even when the lifecycle guard is unchanged.
    #[farhelm_testtrace::test]
    fn agent_delete_wire_shapes_and_authority_are_explicit() {
        let verb = AgentVerb::Delete {
            session_id: Some("target".into()),
            stop_if_running: true,
        };
        assert!(verb.is_mutating());
        assert!(verb.may_wait_for_user());
        assert_eq!(
            serde_json::to_value(&verb).unwrap(),
            serde_json::json!({
                "verb": "delete", "session_id": "target", "stop_if_running": true,
            })
        );
        let message = ControlMsg::DeleteSession {
            expected_agent_instance: None,
            bulk_replace: false,
            req_id: 3,
            session_id: "target".into(),
            guard: DeleteGuard::NothingAlive,
            force_damaged_records: false,
            refuse_if_agent_request_in_flight: true,
        };
        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(value["refuse_if_agent_request_in_flight"], true);
        assert_eq!(
            serde_json::from_value::<ControlMsg>(value).unwrap(),
            message
        );
        let reply = AgentReply::Deleted {
            outcome: SessionDeleteOutcome {
                notice: Some("checkout preserved".into()),
                notice_paths: vec![],
                archived: false,
                notice_id: None,
                environment_remaining: None,
            },
        };
        assert_eq!(
            serde_json::from_value::<AgentReply>(serde_json::to_value(&reply).unwrap()).unwrap(),
            reply
        );
    }

    /// Spec: the host verbs travel under their own `verb` tags with the alias
    /// as an explicit set-or-clear, omit fields they leave alone, and count
    /// as mutations that may wait for the user; their replies have tags of
    /// their own. Host add's Tailscale request is present on the wire only
    /// when asked for, and its accepted reply always says whether Tailscale
    /// was chosen.
    ///
    /// Why: an omitted alias, icon or color means "leave it as it is", so a
    /// field that appeared on the wire as `null` when unset would turn into
    /// a clear at a decoder that read it differently. Counting these verbs as
    /// mutations is what keeps a lost answer from being reported as a free
    /// retry, and the wait budget is what lets the user's card be answered.
    /// A Tailscale request that did not reach the helm would add an ordinary
    /// SSH host instead, so its encoding is pinned here alongside the rest.
    #[farhelm_testtrace::test]
    fn host_verbs_wire_shapes_and_authority_are_explicit() {
        use host_appearance::{HostColor, HostIcon};
        let edit = AgentVerb::HostEdit {
            host: "builder".into(),
            alias: Some(HostAliasEdit::Set("baz".into())),
            icon: Some(HostIcon::Rocket),
            color: None,
        };
        let wire = serde_json::json!({
            "verb": "host_edit", "host": "builder", "alias": {"set": "baz"}, "icon": "rocket",
        });
        assert_eq!(serde_json::to_value(&edit).unwrap(), wire);
        assert_eq!(serde_json::from_value::<AgentVerb>(wire).unwrap(), edit);
        let clear = AgentVerb::HostEdit {
            host: "builder".into(),
            alias: Some(HostAliasEdit::Clear),
            icon: None,
            color: Some(HostColor::Teal),
        };
        let wire = serde_json::json!({
            "verb": "host_edit", "host": "builder", "alias": "clear", "color": "teal",
        });
        assert_eq!(serde_json::to_value(&clear).unwrap(), wire);
        assert_eq!(serde_json::from_value::<AgentVerb>(wire).unwrap(), clear);
        let remove = AgentVerb::HostRemove {
            host: "builder".into(),
        };
        let wire = serde_json::json!({"verb": "host_remove", "host": "builder"});
        assert_eq!(serde_json::to_value(&remove).unwrap(), wire);
        assert_eq!(serde_json::from_value::<AgentVerb>(wire).unwrap(), remove);
        let add = AgentVerb::HostAdd {
            destination: "user@new".into(),
            alias: Some("new".into()),
            tailscale: false,
        };
        let wire = serde_json::json!({"verb":"host_add", "destination":"user@new", "alias":"new"});
        assert_eq!(serde_json::to_value(&add).unwrap(), wire);
        assert_eq!(serde_json::from_value::<AgentVerb>(wire).unwrap(), add);
        let tailscale_add = AgentVerb::HostAdd {
            destination: "dev".into(),
            alias: None,
            tailscale: true,
        };
        let wire = serde_json::json!({"verb":"host_add", "destination":"dev", "tailscale":true});
        assert_eq!(serde_json::to_value(&tailscale_add).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<AgentVerb>(wire).unwrap(),
            tailscale_add
        );
        for verb in [&add, &tailscale_add, &edit, &clear, &remove] {
            assert!(verb.is_mutating(), "{verb:?}");
            assert!(verb.may_wait_for_user(), "{verb:?}");
        }
        for reply in [
            AgentReply::HostAddAccepted {
                destination: "user@approved".into(),
                tailscale: false,
            },
            AgentReply::HostAddAccepted {
                destination: "approved".into(),
                tailscale: true,
            },
            AgentReply::HostEdited {
                host: AgentHost {
                    id: "entry".into(),
                    name: "baz".into(),
                    kind: "ssh".into(),
                    state: "connected".into(),
                    current: false,
                    tailscale: true,
                },
            },
            AgentReply::HostRemoved {},
        ] {
            let value = serde_json::to_value(&reply).unwrap();
            assert!(
                matches!(
                    value["reply"].as_str(),
                    Some("host_add_accepted" | "host_edited" | "host_removed")
                ),
                "{value}"
            );
            if let AgentReply::HostAddAccepted { tailscale, .. } = &reply {
                assert_eq!(value["tailscale"], *tailscale, "{value}");
            }
            assert_eq!(serde_json::from_value::<AgentReply>(value).unwrap(), reply);
        }
    }

    /// Placement setup has its own acknowledgement. Request echoes cannot settle it,
    /// and the acknowledgement is applied state rather than an uncorrelated hint.
    #[farhelm_testtrace::test]
    fn browser_forwarding_has_distinct_request_and_reply_wire_directions() {
        let request = ControlMsg::SetBrowserForwarding {
            req_id: 71,
            enabled: false,
        };
        let reply = ControlMsg::BrowserForwardingSet { req_id: 71 };
        assert_eq!(request.request_req_id(), Some(71));
        assert_eq!(request.reply_req_id(), None);
        assert_eq!(reply.request_req_id(), None);
        assert_eq!(reply.reply_req_id(), Some(71));
        for message in [request, reply] {
            assert_eq!(
                serde_json::from_str::<ControlMsg>(&serde_json::to_string(&message).unwrap())
                    .unwrap(),
                message
            );
        }
    }

    /// Credential delivery to an ordinary SSH host rides the helm connection, so its request and its replies must
    /// classify like every other request/reply pair: a peer echoing the request must never settle the helm's
    /// pending entry, and a restricted peer's refusal must be correlated with the request it refuses. The order and
    /// the Behind reply's `tried` are how one connection's late request is kept from undoing a newer one, and how a
    /// new owner learns where to resume (R-4FXJF), so their field names and number encoding are part of the wire.
    /// The Replaced reply is a variant of its own, not an error text, so that no wording is protocol.
    ///
    /// Specified: `SyncCredentialFile` is a request (`request_req_id` Some, `reply_req_id` None) and
    /// `CredentialFileSynced`, `CredentialFileBehind` and `CredentialFileReplaced` are replies (the reverse); all
    /// round-trip through JSON with snake_case tags, the slot as a snake_case string, the order and `tried` as
    /// plain numbers (a u64 above 2^53 included), and the content as a plain string or null.
    #[farhelm_testtrace::test]
    fn credential_file_sync_is_a_request_reply_pair_with_a_stable_wire_shape() {
        let write = ControlMsg::SyncCredentialFile {
            req_id: 81,
            slot: CredentialFileSlot::GithubToken,
            order: 1_765_000_000_000_001,
            content: Some(SecretText("fictional-token".into())),
        };
        let remove = ControlMsg::SyncCredentialFile {
            req_id: 82,
            slot: CredentialFileSlot::AgentCredentials,
            order: 7,
            content: None,
        };
        let reply = ControlMsg::CredentialFileSynced { req_id: 81 };
        let behind = ControlMsg::CredentialFileBehind {
            req_id: 82,
            tried: u64::MAX,
        };
        let replaced = ControlMsg::CredentialFileReplaced { req_id: 83 };
        assert_eq!(write.request_req_id(), Some(81));
        assert_eq!(write.reply_req_id(), None);
        assert_eq!(remove.request_req_id(), Some(82));
        assert_eq!(reply.request_req_id(), None);
        assert_eq!(reply.reply_req_id(), Some(81));
        assert_eq!(behind.request_req_id(), None);
        assert_eq!(behind.reply_req_id(), Some(82));
        assert_eq!(replaced.request_req_id(), None);
        assert_eq!(replaced.reply_req_id(), Some(83));
        assert_eq!(write.variant_name(), "SyncCredentialFile");
        assert_eq!(reply.variant_name(), "CredentialFileSynced");
        assert_eq!(behind.variant_name(), "CredentialFileBehind");
        assert_eq!(replaced.variant_name(), "CredentialFileReplaced");
        assert_eq!(
            serde_json::to_value(&write).unwrap(),
            serde_json::json!({
                "type": "sync_credential_file",
                "req_id": 81,
                "slot": "github_token",
                "order": 1_765_000_000_000_001_u64,
                "content": "fictional-token",
            })
        );
        assert_eq!(
            serde_json::to_value(&remove).unwrap(),
            serde_json::json!({
                "type": "sync_credential_file",
                "req_id": 82,
                "slot": "agent_credentials",
                "order": 7,
                "content": null,
            })
        );
        assert_eq!(
            serde_json::to_value(&reply).unwrap(),
            serde_json::json!({ "type": "credential_file_synced", "req_id": 81 })
        );
        assert_eq!(
            serde_json::to_value(&behind).unwrap(),
            serde_json::json!({ "type": "credential_file_behind", "req_id": 82, "tried": u64::MAX })
        );
        assert_eq!(
            serde_json::to_value(&replaced).unwrap(),
            serde_json::json!({ "type": "credential_file_replaced", "req_id": 83 })
        );
        for message in [write, remove, reply, behind, replaced] {
            assert_eq!(
                serde_json::from_str::<ControlMsg>(&serde_json::to_string(&message).unwrap())
                    .unwrap(),
                message
            );
        }
    }

    /// The supervisor logs a misrouted control message with `{:?}`, so a credential carried in one must not
    /// survive `Debug` (R-TD045). Specified: the request's `Debug` names the variant and slot but contains no
    /// part of the secret, and `SecretText` alone prints only a redaction marker.
    #[farhelm_testtrace::test]
    fn credential_file_sync_debug_never_prints_the_secret() {
        let secret = "fictional-private-credential-marker";
        let message = ControlMsg::SyncCredentialFile {
            req_id: 1,
            slot: CredentialFileSlot::AgentCredentials,
            order: 1,
            content: Some(SecretText(secret.into())),
        };
        let rendered = format!("{message:?}");
        assert!(!rendered.contains("fictional-private"), "{rendered}");
        assert!(rendered.contains("SyncCredentialFile"), "{rendered}");
        assert!(rendered.contains("AgentCredentials"), "{rendered}");
        assert_eq!(
            format!("{:?}", SecretText(secret.into())),
            "SecretText(<redacted>)"
        );
        assert_eq!(
            format!("{:#?}", SecretText(secret.into())),
            "SecretText(<redacted>)"
        );
    }

    /// The bounds are what both ends enforce, and the agent file's bound must match the supervisor reader's cap
    /// (asserted in the supervisor, which can see both). Specified: each slot reports its own constant.
    #[farhelm_testtrace::test]
    fn credential_file_slots_report_their_own_bounds() {
        assert_eq!(
            CredentialFileSlot::AgentCredentials.max_bytes(),
            MAX_SYNCED_AGENT_CREDENTIALS_BYTES
        );
        assert_eq!(
            CredentialFileSlot::GithubToken.max_bytes(),
            MAX_SYNCED_GITHUB_TOKEN_BYTES
        );
        assert_eq!(MAX_SYNCED_AGENT_CREDENTIALS_BYTES, 1024 * 1024);
        assert_eq!(MAX_SYNCED_GITHUB_TOKEN_BYTES, 4096);
    }

    /// `farhelm agent notify` must reach the user while the session's own change waits for an approval card, so it
    /// never takes the session's change fence, and it asks nobody, so it gets no approval budget; its wire spelling is
    /// what older and newer relays agree on. Specified: Notify is not mutating, does not wait for the user and launches
    /// no environment; it encodes as `{"verb":"notify","reason":...}` and its reply as `{"reply":"notified"}`, and both
    /// decode back.
    #[farhelm_testtrace::test]
    fn notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags() {
        let verb = AgentVerb::Notify {
            reason: "deploy: no credentials".into(),
        };
        assert!(!verb.is_mutating());
        assert!(!verb.may_wait_for_user());
        assert!(!verb.may_launch_environment());
        assert_eq!(
            serde_json::to_value(&verb).unwrap(),
            serde_json::json!({ "verb": "notify", "reason": "deploy: no credentials" })
        );
        assert_eq!(
            serde_json::from_value::<AgentVerb>(serde_json::to_value(&verb).unwrap()).unwrap(),
            verb
        );
        let reply = AgentReply::Notified {};
        assert_eq!(
            serde_json::to_value(&reply).unwrap(),
            serde_json::json!({ "reply": "notified" })
        );
        assert_eq!(
            serde_json::from_value::<AgentReply>(serde_json::json!({ "reply": "notified" }))
                .unwrap(),
            reply
        );
    }

    /// A browser wait must receive the approval budget without holding the session's change fence.
    /// Round-trip the new tags as well: Rust-only enum tests cannot catch a drifting wire spelling.
    #[farhelm_testtrace::test]
    fn browser_requests_wait_without_mutating_session_state() {
        let verb = AgentVerb::OpenUrl {
            url: "https://example.test/".into(),
        };
        assert!(!verb.is_mutating());
        assert!(verb.may_wait_for_user());
        let encoded = serde_json::to_string(&verb).unwrap();
        assert_eq!(serde_json::from_str::<AgentVerb>(&encoded).unwrap(), verb);
        let reply = AgentReply::UrlOpened {};
        let encoded = serde_json::to_string(&reply).unwrap();
        assert_eq!(serde_json::from_str::<AgentReply>(&encoded).unwrap(), reply);
    }

    /// Why this matters: a create the user makes must keep its
    /// resolved-launch fingerprint, so the field that switches an agent's
    /// create to its request fingerprint must vanish from the wire when unset
    /// and must never be invented on decode.
    ///
    /// Spec: `CreateSession::request_fingerprint` round-trips when present,
    /// is omitted from the JSON when `None`, and a create without the key
    /// decodes with it `None`.
    #[farhelm_testtrace::test]
    fn create_request_fingerprint_is_omitted_when_unset() {
        let create = |request_fingerprint: Option<String>| ControlMsg::CreateSession {
            bulk_replace: None,
            agent_replace: None,
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            goal_consent: None,
            req_id: 1,
            cwd: "/work".to_string(),
            launch: Some(SessionLaunch::plain_command("agent")),
            inherit_agent: false,
            title: None,
            cols: 80,
            rows: 24,
            intent_key: Some("key".to_string()),
            confirm_yolo: false,
            key_lives_with_session: false,
            request_fingerprint,
            github_checkout: None,
        };
        let with = create(Some("d".repeat(64)));
        let decoded: ControlMsg =
            serde_json::from_value(serde_json::to_value(&with).unwrap()).unwrap();
        assert_eq!(decoded, with);

        let without = serde_json::to_value(create(None)).unwrap();
        assert!(without.get("request_fingerprint").is_none(), "{without}");
        let decoded: ControlMsg = serde_json::from_value(without).unwrap();
        assert_eq!(decoded, create(None));
    }

    /// Spec: a listed template carries every field it sets except the text
    /// of a command line or resume command, which it reports only as set; a
    /// resume command the template clears (`null`, no text) stays listed.
    ///
    /// Why: R-W5QJT lists templates to agents "with their values except a
    /// command line or resume command"; a template's command can run on
    /// every host the helm manages, and the listing is the one place an
    /// agent reads a template, so the text must not leak through it.
    #[farhelm_testtrace::test]
    fn a_listed_template_withholds_its_command_texts() {
        let template = crate::launcher::LaunchTemplate {
            name: "runner".to_string(),
            fields: crate::launcher::TemplateFields {
                kind: Some(crate::launcher::LauncherKind::Command),
                command: Some("secret-tool --token x".to_string()),
                resume_command: Some(Some("secret-tool --resume {conversation}".to_string())),
                yolo: Some(false),
                ..Default::default()
            },
        };
        let listed = AgentTemplate::listed(&template, None);
        assert!(listed.sets_command && listed.sets_resume_command);
        let json = serde_json::to_string(&listed).unwrap();
        assert!(!json.contains("secret-tool"), "{json}");
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["quick_launch"], false);
        assert_eq!(value["key"], serde_json::Value::Null);
        assert_eq!(listed.fields.yolo, Some(false));

        let cleared = crate::launcher::LaunchTemplate {
            name: "no-resume".to_string(),
            fields: crate::launcher::TemplateFields {
                resume_command: Some(None),
                ..Default::default()
            },
        };
        let listed = AgentTemplate::listed(&cleared, None);
        assert!(!listed.sets_command && !listed.sets_resume_command);
        assert_eq!(listed.fields.resume_command, Some(None));
    }

    /// Pins the skew direction the detach-code bump exists to create, in
    /// BOTH directions, against the LITERAL previous version rather than the
    /// constant-relative ± 1 the `io.rs` skew test uses:
    ///
    /// - A peer still speaking v30 is refused by this build's handshake with
    ///   the explicit skew error and the connection torn down — never
    ///   tolerated into receiving a detach code or error kind it cannot decode.
    /// - A v31 hello is refused by a hand-rolled v30 receiver, which sees a
    ///   version it does not know and hangs up. This test models the old
    ///   receiver with its refusal rule: accept
    ///   exactly 30, refuse anything else. It is what keeps this test
    ///   honest about the old side instead of asserting only the new side's
    ///   opinion.
    ///
    /// The ± 1 skew tests in `io.rs` follow the constant, so they would keep
    /// passing if the constant were ever reverted without the accompanying
    /// rename; this test is the one that fails when the constant and the
    /// version history disagree. Each bump renames this test and moves both
    /// literals with it so both directions exercise the previous version.
    #[farhelm_testtrace::test]
    async fn v30_and_v31_peers_refuse_each_other() {
        let stale_hello = |protocol_version: u32| ControlMsg::Hello {
            database_schema: None,
            protocol_version,
            build_version: "9.9.9-test".to_string(),
            role: "helm".to_string(),
            host_identity: None,
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        };

        // A literal-v30 peer against THIS build's handshake.
        let (a, b) = tokio::io::duplex(64 * 1024);
        let (ar, aw) = tokio::io::split(a);
        let (br, bw) = tokio::io::split(b);
        let receiver = tokio::spawn(async move {
            let mut r = crate::io::FrameReader::new(ar);
            let mut w = crate::io::FrameWriter::new(aw);
            crate::io::handshake(&mut r, &mut w, "supervisor").await
        });
        let mut r = crate::io::FrameReader::new(br);
        let mut w = crate::io::FrameWriter::new(bw);
        w.write_control(&stale_hello(30)).await.unwrap();
        // Our hello crosses first (hellos cross on the wire), then the
        // refusal — the same shape `io.rs`'s own skew test pins.
        let _their_hello = r.read_frame().await.unwrap().unwrap();
        let refusal = crate::io::parse_control(&r.read_frame().await.unwrap().unwrap()).unwrap();
        assert!(matches!(
            refusal,
            ControlMsg::Error {
                req_id: 0,
                kind: ErrorKind::Internal,
                ..
            }
        ));
        let err = receiver.await.unwrap().unwrap_err();
        assert!(
            err.to_string().contains("protocol version mismatch"),
            "a literal v30 peer must be refused: {err}"
        );
        let skew = crate::io::VersionSkew::cause_of(&err)
            .expect("the refusal must carry its versions as a typed payload");
        assert_eq!(skew.peer_protocol, 30);
        // This build's own version, not a literal: the number itself is
        // pinned once, by `protocol_version_is_pinned_at_*`, and a second
        // literal here went stale at the 35 -> 36 bump and failed the
        // v0.22.0-rc.3 release gate.
        assert_eq!(skew.our_protocol, PROTOCOL_VERSION);

        // The reverse direction: a v30 receiver (the refusal rule itself,
        // modeled by its exact-version check) meets a v31 hello and hangs up.
        let (a, b) = tokio::io::duplex(64 * 1024);
        let (ar, aw) = tokio::io::split(a);
        let (br, bw) = tokio::io::split(b);
        let v30_receiver = tokio::spawn(async move {
            let mut r = crate::io::FrameReader::new(br);
            let mut w = crate::io::FrameWriter::new(bw);
            w.write_control(&stale_hello(30)).await.unwrap();
            let frame = r.read_frame().await.unwrap().unwrap();
            let their_hello = crate::io::parse_control(&frame).unwrap();
            let ControlMsg::Hello {
                protocol_version, ..
            } = their_hello
            else {
                panic!("expected a hello, got {their_hello:?}");
            };
            if protocol_version != 30 {
                // The old peer's refusal: an error, then the connection
                // closes (the writer is dropped at scope exit).
                w.write_control(&ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id: 0,
                    message: "protocol version mismatch".to_string(),
                    kind: ErrorKind::Internal,
                })
                .await
                .unwrap();
                Err("refused a v31 peer".to_string())
            } else {
                Ok(())
            }
        });
        let mut r = crate::io::FrameReader::new(ar);
        let mut w = crate::io::FrameWriter::new(aw);
        w.write_control(&stale_hello(PROTOCOL_VERSION))
            .await
            .unwrap();
        // Hellos cross first; the v30 peer's hello precedes its refusal.
        let _their_hello = r.read_frame().await.unwrap().unwrap();
        let refusal = crate::io::parse_control(&r.read_frame().await.unwrap().unwrap()).unwrap();
        assert!(matches!(refusal, ControlMsg::Error { req_id: 0, .. }));
        assert!(v30_receiver.await.unwrap().is_err());
    }

    /// Pins the decode half of the failure PLAN_M2_5.md's version bump
    /// exists because of: `parse_control` fed a syntactically valid
    /// control frame whose `type` tag is not one this build knows must
    /// error, not silently ignore the message or default it away. M2
    /// believed new `ControlMsg` variants could be additive within one
    /// protocol version; this pins the opposite so a future milestone
    /// cannot re-assume a tolerance that was never actually there.
    ///
    /// This is deliberately only the parse-layer half: that the
    /// supervisor's connection loop propagates this error and tears the
    /// connection down is pinned by an integration test in the farhelm
    /// crate's e2e suite (the helm's loop shares the same `?` shape), so
    /// a later refactor that catches and swallows the parse error cannot
    /// hide behind this unit test staying green.
    #[farhelm_testtrace::test]
    fn unknown_control_message_tag_fails_decode() {
        let frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: br#"{"type":"not_a_real_message"}"#.to_vec(),
        };
        crate::io::parse_control(&frame).expect_err(
            "an unrecognized ControlMsg tag must be a decode error, not a tolerated no-op",
        );
    }

    /// Pin the whole stall message, including the reason both emitters send.
    /// A wording change alone can make an older viewer display the stock reason
    /// as extra diagnostic detail.
    #[farhelm_testtrace::test]
    fn stall_detach_reason_json_shape_is_pinned() {
        let detached = ControlMsg::Detached {
            channel: 7,
            reason: DETACH_REASON_STALLED.to_string(),
            code: DetachCode::Stalled,
        };
        assert_eq!(
            serde_json::to_value(&detached).unwrap(),
            serde_json::json!({
                "type": "detached",
                "channel": 7,
                "reason": "terminal stopped consuming output (stalled)",
                "code": "stalled",
            })
        );
    }

    /// Why this matters: these spellings are the wire contract a client acts
    /// on (the desktop app holds a stalled view and hides a closed tab). The
    /// old browser client's `terminal.js` matched them as strings, with
    /// nothing in Rust compiling against that file.
    ///
    /// Specification: every `DetachCode` serializes to the snake_case word
    /// pinned here, and `ErrorKind::TakenOver` to `taken_over`.
    #[farhelm_testtrace::test]
    fn detach_code_spellings_are_pinned() {
        for (code, word) in [
            (DetachCode::TakenOver, "taken_over"),
            (DetachCode::Stalled, "stalled"),
            (DetachCode::TabClosed, "tab_closed"),
            (DetachCode::Replaced, "replaced"),
            (DetachCode::InputFailed, "input_failed"),
            (DetachCode::Other, "other"),
        ] {
            assert_eq!(serde_json::to_value(code).unwrap(), serde_json::json!(word));
        }
        assert_eq!(
            serde_json::to_value(ErrorKind::TakenOver).unwrap(),
            serde_json::json!("taken_over")
        );
    }

    /// A failed run crosses both the Delete query and JSON. The same
    /// bounded spelling must survive both, including leading zeroes.
    /// Malformed input must fail decoding before it can lose the check.
    #[farhelm_testtrace::test]
    fn failed_run_uses_one_strict_spelling_for_query_and_json() {
        let id = FailedRun::Id(std::array::from_fn(|i| i as u8));
        for (run, word) in [
            (id, "000102030405060708090a0b0c0d0e0f"),
            (FailedRun::Unknown, "unknown"),
        ] {
            assert_eq!(run.to_string(), word);
            assert_eq!(serde_json::to_value(run).unwrap(), word);
            assert_eq!(
                serde_json::from_value::<FailedRun>(serde_json::json!(word)).unwrap(),
                run
            );
        }
        for invalid in [
            "",
            "0",
            "000102030405060708090A0b0c0d0e0f",
            "000102030405060708090a0b0c0d0e0f0",
            "+00102030405060708090a0b0c0d0e0f",
            "unknown&x",
        ] {
            assert!(
                serde_json::from_value::<SessionStopRequest>(serde_json::json!({
                    "failed_run": invalid
                }))
                .is_err(),
                "{invalid:?}"
            );
        }
    }

    /// A missing Stop target must never silently waive the check. Even
    /// a first agent has a target, distinct from the explicit exception
    /// for a card that couldn't describe the session.
    #[farhelm_testtrace::test]
    fn stop_requires_an_explicit_target() {
        let mut wire = serde_json::json!({"type":"stop_session","req_id":1,"session_id":"s"});
        assert!(serde_json::from_value::<ControlMsg>(wire.clone()).is_err());
        for (target, expected) in [
            (serde_json::json!("unchecked"), AgentTarget::Unchecked),
            (serde_json::json!({"exact":null}), AgentTarget::Exact(None)),
            (
                serde_json::json!({"exact":"next"}),
                AgentTarget::Exact(Some("next".into())),
            ),
        ] {
            wire["expected_agent"] = target;
            let message: ControlMsg = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(serde_json::to_value(&message).unwrap(), wire);
            assert!(
                matches!(message, ControlMsg::StopSession { expected_agent, .. } if expected_agent == expected)
            );
        }
    }

    /// Pin the Stop and Delete requests and replies, including every
    /// spelling of the required Delete guard, the separate consent to
    /// skip unreadable records and the two refusals. A serde attribute change
    /// could pass a round trip while giving a peer on the same protocol
    /// bytes it cannot parse.
    #[farhelm_testtrace::test]
    fn stop_and_delete_json_shapes_are_pinned() {
        let stop = ControlMsg::StopSession {
            expected_agent: AgentTarget::Exact(None),
            req_id: 11,
            session_id: "s1".to_string(),
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
            failed_run: None,
        };
        assert_eq!(
            serde_json::to_value(&stop).unwrap(),
            serde_json::json!({
                "type": "stop_session", "expected_agent": {"exact": null},
                "req_id": 11,
                "session_id": "s1",
            })
        );

        let stopped = ControlMsg::SessionStopped {
            agent_instance: None,
            req_id: 11,
            notice: None,
        };
        assert_eq!(
            serde_json::to_value(&stopped).unwrap(),
            serde_json::json!({
                "type": "session_stopped",
                "req_id": 11,
            })
        );

        let guarded_stop = ControlMsg::StopSession {
            expected_agent: AgentTarget::Exact(None),
            req_id: 11,
            session_id: "s1".to_string(),
            refuse_if_tabs_open: true,
            refuse_if_agent_running: false,
            refuse_if_working: false,
            failed_run: None,
        };
        assert_eq!(
            serde_json::to_value(&guarded_stop).unwrap(),
            serde_json::json!({
                "type": "stop_session", "req_id": 11, "session_id": "s1",
                "expected_agent": {"exact": null}, "refuse_if_tabs_open": true,
            })
        );
        let guarded_agent_stop = ControlMsg::StopSession {
            expected_agent: AgentTarget::Exact(None),
            req_id: 11,
            session_id: "s1".to_string(),
            refuse_if_tabs_open: false,
            refuse_if_agent_running: true,
            refuse_if_working: false,
            failed_run: None,
        };
        let guarded_agent_wire = serde_json::json!({
            "type": "stop_session", "req_id": 11, "session_id": "s1",
            "expected_agent": {"exact": null}, "refuse_if_agent_running": true,
        });
        assert_eq!(
            serde_json::to_value(&guarded_agent_stop).unwrap(),
            guarded_agent_wire
        );
        assert_eq!(
            serde_json::from_value::<ControlMsg>(guarded_agent_wire).unwrap(),
            guarded_agent_stop
        );
        assert_eq!(
            serde_json::from_value::<ControlMsg>(serde_json::json!({
                "type": "stop_session", "expected_agent": {"exact": null}, "req_id": 11, "session_id": "s1",
            }))
            .unwrap(),
            stop
        );
        assert_eq!(
            serde_json::from_value::<ControlMsg>(serde_json::json!({
                "type": "session_stopped", "req_id": 11,
            }))
            .unwrap(),
            stopped
        );
        let partial = ControlMsg::SessionStopped {
            agent_instance: Some("second".into()),
            req_id: 11,
            notice: Some("tab t1 could not close".into()),
        };
        assert_eq!(
            serde_json::to_value(&partial).unwrap(),
            serde_json::json!({
                "type": "session_stopped", "req_id": 11, "notice": "tab t1 could not close",
                "agent_instance": "second",
            })
        );
        assert_eq!(
            serde_json::to_value(SessionStopOutcome::default()).unwrap(),
            serde_json::json!({})
        );
        assert_eq!(
            serde_json::from_value::<SessionStopOutcome>(serde_json::json!({})).unwrap(),
            SessionStopOutcome::default()
        );

        // Every Delete spells out what it can stop. An omitted guard
        // must never confer permission to stop everything.
        for (guard, name) in [
            (DeleteGuard::Unconditional, "unconditional"),
            (DeleteGuard::AgentEnded, "agent_ended"),
            (DeleteGuard::NoTabs, "no_tabs"),
            (DeleteGuard::NothingAlive, "nothing_alive"),
        ] {
            let delete = ControlMsg::DeleteSession {
                expected_agent_instance: None,
                bulk_replace: false,
                req_id: 12,
                session_id: "s1".to_string(),
                guard,
                force_damaged_records: false,
                refuse_if_agent_request_in_flight: false,
            };
            let mut value = serde_json::json!({
                "type": "delete_session",
                "req_id": 12,
                "session_id": "s1",
                "guard": name,
            });
            assert_eq!(serde_json::to_value(&delete).unwrap(), value);
            assert_eq!(
                serde_json::from_value::<ControlMsg>(value.clone()).unwrap(),
                delete
            );
            value.as_object_mut().unwrap().remove("guard");
            assert!(serde_json::from_value::<ControlMsg>(value).is_err());
        }

        for (kind, name) in [
            (
                ErrorKind::DeleteNeedsUnconditional,
                "delete_needs_unconditional",
            ),
            (ErrorKind::DeleteNeedsForce, "delete_needs_force"),
        ] {
            assert_eq!(serde_json::to_value(kind).unwrap(), name);
        }

        let run = FailedRun::Id([0xab; 16]);
        for (msg, wire) in [
            (
                ControlMsg::DeleteSession {
                    expected_agent_instance: None,
                    req_id: 12,
                    session_id: "s1".into(),
                    bulk_replace: false,
                    force_damaged_records: true,
                    refuse_if_agent_request_in_flight: false,
                    guard: DeleteGuard::Unconditional,
                },
                serde_json::json!({
                    "type": "delete_session", "req_id": 12, "session_id": "s1",
                    "guard": "unconditional", "force_damaged_records": true
                }),
            ),
            (
                ControlMsg::StopSession {
                    expected_agent: AgentTarget::Exact(None),
                    req_id: 11,
                    session_id: "s1".into(),
                    refuse_if_tabs_open: true,
                    refuse_if_agent_running: false,
                    refuse_if_working: true,
                    failed_run: Some(run),
                },
                serde_json::json!({
                    "type": "stop_session", "expected_agent": {"exact": null}, "req_id": 11, "session_id": "s1",
                    "refuse_if_tabs_open": true, "refuse_if_working": true,
                    "failed_run": "abababababababababababababababab"
                }),
            ),
            (
                ControlMsg::DeleteSession {
                    expected_agent_instance: None,
                    req_id: 12,
                    session_id: "s1".into(),
                    bulk_replace: false,
                    force_damaged_records: false,
                    refuse_if_agent_request_in_flight: false,
                    guard: DeleteGuard::FailedRun {
                        run,
                        refuse_if_tabs_open: true,
                    },
                },
                serde_json::json!({
                    "type": "delete_session", "req_id": 12, "session_id": "s1",
                    "guard": {"failed_run": {"run": "abababababababababababababababab", "refuse_if_tabs_open": true}}
                }),
            ),
            (
                ControlMsg::DeleteSessionOrSeal {
                    expected_agent_instance: None,
                    req_id: 13,
                    session_id: "s1".into(),
                    failed_run: Some(FailedRun::Unknown),
                },
                serde_json::json!({
                    "type": "delete_session_or_seal", "req_id": 13, "session_id": "s1", "failed_run": "unknown"
                }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&msg).unwrap(), wire);
            assert_eq!(serde_json::from_value::<ControlMsg>(wire).unwrap(), msg);
        }

        let deleted = ControlMsg::SessionDeleted {
            req_id: 12,
            archived: false,
            notice: None,
            notice_paths: vec![],
        };
        assert_eq!(
            serde_json::to_value(&deleted).unwrap(),
            serde_json::json!({
                "type": "session_deleted",
                "req_id": 12,
            })
        );
        // The notice is additive: present only when set, and an older
        // sender's bare reply still decodes, as a delete with no notice.
        let noticed = ControlMsg::SessionDeleted {
            req_id: 12,
            archived: false,
            notice: Some("left /work/bar-1 in place".to_string()),
            notice_paths: vec![],
        };
        assert_eq!(
            serde_json::to_value(&noticed).unwrap(),
            serde_json::json!({
                "type": "session_deleted",
                "req_id": 12,
                "notice": "left /work/bar-1 in place",
            })
        );
        assert_eq!(
            serde_json::from_value::<ControlMsg>(serde_json::json!({
                "type": "session_deleted",
                "req_id": 12,
            }))
            .unwrap(),
            deleted
        );
    }

    /// Older supervisors can report cleanup in prose alone. A newer one
    /// can also send both possible locations of a checkout. The app needs
    /// the exact paths even when there's no saved notice ID.
    #[farhelm_testtrace::test]
    fn delete_notice_paths_are_optional_and_preserve_both_locations() {
        use serde_json::json;
        let paths = json!(["/work/one two", "/work/trash/one two"]);
        for mut wire in [
            json!({"type":"session_deleted", "req_id":7, "notice":"move uncertain"}),
            json!({"type":"session_deleted_or_sealed", "req_id":8, "notice":"move uncertain",
                "outcome":{"kind":"deleted", "remaining":1}}),
        ] {
            let old: ControlMsg = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(serde_json::to_value(old).unwrap(), wire);
            wire["notice_paths"] = paths.clone();
            let current: ControlMsg = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(serde_json::to_value(current).unwrap(), wire);
        }
        let mut reply = json!({"notice":"move uncertain"});
        let old: SessionDeleteOutcome = serde_json::from_value(reply.clone()).unwrap();
        assert_eq!(serde_json::to_value(old).unwrap(), reply);
        reply["notice_paths"] = paths;
        let current: SessionDeleteOutcome = serde_json::from_value(reply.clone()).unwrap();
        assert_eq!(serde_json::to_value(current).unwrap(), reply);
    }

    /// The frame codec must preserve Stop and Delete consent and both
    /// refusal kinds. Losing a bit or a kind here could change which
    /// warning the user sees even if the JSON shapes above still match.
    #[farhelm_testtrace::test]
    fn stop_and_delete_roundtrip_through_frames() {
        for msg in [
            ControlMsg::StopSession {
                expected_agent: AgentTarget::Exact(None),
                req_id: 1,
                failed_run: None,
                session_id: "s1".to_string(),
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: true,
            },
            ControlMsg::SessionStopped {
                agent_instance: None,
                req_id: 1,
                notice: None,
            },
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                bulk_replace: false,
                force_damaged_records: false,
                req_id: 2,
                session_id: "s1".to_string(),
                guard: DeleteGuard::AgentEnded,
                refuse_if_agent_request_in_flight: false,
            },
            ControlMsg::Error {
                req_id: 2,
                kind: ErrorKind::DeleteNeedsUnconditional,
                message: "cannot verify the agent has ended".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            },
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                bulk_replace: false,
                force_damaged_records: false,
                req_id: 3,
                session_id: "s2".to_string(),
                guard: DeleteGuard::Unconditional,
                refuse_if_agent_request_in_flight: false,
            },
            ControlMsg::Error {
                req_id: 3,
                kind: ErrorKind::DeleteNeedsForce,
                message: "unreadable record".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            },
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                bulk_replace: false,
                force_damaged_records: true,
                req_id: 4,
                session_id: "s2".to_string(),
                guard: DeleteGuard::Unconditional,
                refuse_if_agent_request_in_flight: false,
            },
            ControlMsg::SessionDeleted {
                req_id: 4,
                archived: false,
                notice: None,
                notice_paths: vec![],
            },
        ] {
            let mut wire = Vec::new();
            Frame::control(&msg).encode(&mut wire).unwrap();
            let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(used, wire.len());
            assert_eq!(
                serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                msg
            );
        }
    }

    /// A switch-off must never turn into a full clear. Pin the two wire
    /// spellings and reject an unknown one. The reply must preserve counts
    /// and the complete UTF-8 prefix when the byte limit splits a character.
    #[farhelm_testtrace::test]
    fn checkout_cache_clear_roundtrips_and_correlates() {
        use CheckoutCacheClearScope::{All, ReadyCheckoutsOnly};
        let mut result = CheckoutCacheClearResult {
            cleared_repos: 2,
            skipped_busy: 3,
            failures: 1,
            first_error: Some(format!("{}é", "x".repeat(4095))),
        };
        result.cap_first_error();
        assert_eq!(result.first_error, Some("x".repeat(4095)));
        assert!(serde_json::from_str::<CheckoutCacheClearScope>(r#""other""#).is_err());
        for (scope, name) in [(ReadyCheckoutsOnly, "ready_checkouts_only"), (All, "all")] {
            let request = ControlMsg::ClearCheckoutCaches { req_id: 7, scope };
            assert_eq!(serde_json::to_value(&request).unwrap()["scope"], name);
            let reply = ControlMsg::CheckoutCachesCleared {
                req_id: 7,
                result: result.clone(),
            };
            assert_eq!(request.request_req_id(), Some(7));
            assert_eq!(reply.reply_req_id(), Some(7));
            for message in [request, reply] {
                let mut wire = Vec::new();
                Frame::control(&message).encode(&mut wire).unwrap();
                let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
                assert_eq!(used, wire.len());
                assert_eq!(
                    serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                    message
                );
            }
        }
    }

    /// Trash vocabulary must participate in correlation and actual framed
    /// decoding. A session Delete's archive fact remains optional on the wire.
    #[farhelm_testtrace::test]
    fn checkout_trash_roundtrips_and_correlates() {
        let messages = [
            ControlMsg::ListCheckoutTrash {
                req_id: 7,
                measure_sizes: true,
            },
            ControlMsg::CheckoutTrashListed {
                req_id: 7,
                listing: CheckoutTrashListing {
                    removing: true,
                    ..Default::default()
                },
            },
            ControlMsg::DeleteCheckoutTrash {
                req_id: 8,
                ids: vec!["recorded".into()],
            },
            ControlMsg::CheckoutTrashDeleted {
                req_id: 8,
                deleted: CheckoutTrashDeleted::default(),
            },
        ];
        for (index, message) in messages.into_iter().enumerate() {
            assert_eq!(
                message.request_req_id(),
                if index % 2 == 0 {
                    Some(7 + (index / 2) as u64)
                } else {
                    None
                }
            );
            assert_eq!(
                message.reply_req_id(),
                if index % 2 == 1 {
                    Some(7 + (index / 2) as u64)
                } else {
                    None
                }
            );
            let mut bytes = Vec::new();
            Frame::control(&message).encode(&mut bytes).unwrap();
            let (frame, consumed) = Frame::decode(&bytes).unwrap().unwrap();
            assert_eq!(consumed, bytes.len());
            assert_eq!(
                serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                message
            );
        }
        let old: CheckoutTrashListing =
            serde_json::from_value(serde_json::json!({"checkouts": [], "issues": []})).unwrap();
        assert!(
            !old.removing,
            "old supervisors do not report live background work"
        );
        assert!(!old.reports_retired);
        assert_eq!(
            serde_json::to_value(old).unwrap(),
            serde_json::json!({"checkouts": [], "issues": []})
        );
        let message = ControlMsg::SessionDeleted {
            req_id: 9,
            notice: None,
            notice_paths: vec![],
            archived: true,
        };
        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"type":"session_deleted","req_id":9,"archived":true})
        );
        assert_eq!(
            serde_json::from_value::<ControlMsg>(value).unwrap(),
            message
        );
    }

    /// Old hosts have neither per-entry removal state nor the capability that
    /// makes absence authoritative. New failure data survives real JSON too.
    #[farhelm_testtrace::test]
    fn checkout_trash_old_entries_default_and_stuck_entries_roundtrip() {
        let old = serde_json::json!({
            "checkouts": [{"id":"id", "name":"repo-20260101T000000Z",
                "repository":"fixture/repo", "path":"/checkouts/.farhelm-trash/repo",
                "archived_at":1767225600, "bytes":4096}], "issues":[]
        });
        let mut decoded: CheckoutTrashListing = serde_json::from_value(old.clone()).unwrap();
        assert!(!decoded.reports_retired && !decoded.removing);
        assert!(!decoded.checkouts[0].removing);
        assert!(decoded.checkouts[0].stuck.is_none());
        assert_eq!(serde_json::to_value(&decoded).unwrap(), old);
        decoded.reports_retired = true;
        decoded.checkouts[0].stuck = Some(CheckoutTrashStuck {
            reason: "permission denied".into(),
            at: 1767225601,
        });
        assert_eq!(
            serde_json::from_value::<CheckoutTrashListing>(serde_json::to_value(&decoded).unwrap())
                .unwrap(),
            decoded
        );
    }

    /// `PauseOutput`/`ResumeOutput` round-tripped through the real
    /// encode/decode path, matching how `stop_and_delete_roundtrip_through_frames`
    /// exercises the M2 additions above — this is what would catch a drift
    /// between the codec's framing and serde's JSON shape for the wire
    /// vocabulary PLAN_M2_5.md's version 4 bump exists for.
    #[farhelm_testtrace::test]
    fn pause_and_resume_output_roundtrip_through_frames() {
        for msg in [
            ControlMsg::PauseOutput { channel: 9 },
            ControlMsg::ResumeOutput { channel: 9 },
        ] {
            let mut wire = Vec::new();
            Frame::control(&msg).encode(&mut wire).unwrap();
            let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(used, wire.len());
            assert_eq!(
                serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                msg
            );
        }
    }

    /// Golden JSON for `PauseOutput`/`ResumeOutput`, pinned the same way as
    /// `stop_and_delete_json_shapes_are_pinned`: a serde attribute change
    /// here (dropping `rename_all`, renaming a field) would compile and
    /// round-trip cleanly while quietly producing bytes an unmodified peer
    /// cannot parse — and for these two variants specifically, "unmodified
    /// peer" now means a hard decode error rather than a silently ignored
    /// field, per `unknown_control_message_tag_is_connection_fatal` above.
    #[farhelm_testtrace::test]
    fn pause_and_resume_output_json_shapes_are_pinned() {
        let pause = ControlMsg::PauseOutput { channel: 4 };
        assert_eq!(
            serde_json::to_value(&pause).unwrap(),
            serde_json::json!({
                "type": "pause_output",
                "channel": 4,
            })
        );

        let resume = ControlMsg::ResumeOutput { channel: 4 };
        assert_eq!(
            serde_json::to_value(&resume).unwrap(),
            serde_json::json!({
                "type": "resume_output",
                "channel": 4,
            })
        );
    }

    /// Version 4's additive rule (see `PROTOCOL_VERSION`'s docs): later
    /// M2.5 wire growth must be new optional fields, which only works if
    /// today's decoder ignores fields it does not know. This is the
    /// baseline-v4-decoder-meets-future-sender direction, mirroring the
    /// `SessionList` old/new tolerance pair from M2; without it, someone
    /// could add `deny_unknown_fields` (or serde could change defaults)
    /// and mixed v4 builds would break with every test green.
    #[farhelm_testtrace::test]
    fn pause_and_resume_with_future_extra_fields_decode_through_parse_control() {
        for (tag, extra) in [("pause_output", "budget"), ("resume_output", "credit")] {
            let frame = Frame {
                kind: FrameKind::Control,
                channel: 0,
                body: format!(r#"{{"type":"{tag}","channel":6,"{extra}":123}}"#).into_bytes(),
            };
            let msg = crate::io::parse_control(&frame)
                .expect("a known tag with an unknown extra field must decode, not error");
            let channel = match msg {
                ControlMsg::PauseOutput { channel } | ControlMsg::ResumeOutput { channel } => {
                    channel
                }
                other => panic!("expected pause/resume, got {other:?}"),
            };
            assert_eq!(
                channel, 6,
                "known fields must survive alongside ignored ones"
            );
        }
    }

    /// Why this matters: builds that share a protocol version do connect (an
    /// older supervisor build shows as `old version` but stays usable), so a
    /// later build that adds an optional field within this version still
    /// reads today's messages. The extra-field tests beside this one cover
    /// the other direction.
    ///
    /// Specification: today's `PauseOutput` and `RenameSession` bytes, read
    /// by a decoder shaped like a later same-version build that grew an
    /// optional field, decode with that field defaulted rather than failing.
    #[farhelm_testtrace::test]
    fn todays_messages_decode_under_a_later_same_version_decoder() {
        /// Encode through the real framing and hand back the JSON a peer reads.
        fn wire_json(msg: &ControlMsg) -> serde_json::Value {
            let mut wire = Vec::new();
            Frame::control(msg).encode(&mut wire).unwrap();
            let (frame, _) = Frame::decode(&wire).unwrap().unwrap();
            serde_json::from_slice(&frame.body).unwrap()
        }

        #[derive(serde::Deserialize)]
        struct LaterPauseOutput {
            channel: u32,
            #[serde(default)]
            budget_bytes: Option<u64>,
        }
        let value = wire_json(&ControlMsg::PauseOutput { channel: 5 });
        assert_eq!(value["type"], "pause_output");
        let pause: LaterPauseOutput = serde_json::from_value(value).unwrap();
        assert_eq!(pause.channel, 5);
        assert_eq!(pause.budget_bytes, None);

        #[derive(serde::Deserialize)]
        struct LaterRenameSession {
            req_id: u64,
            session_id: String,
            title: String,
            #[serde(default)]
            expected_generation: Option<u64>,
        }
        let value = wire_json(&ControlMsg::RenameSession {
            req_id: 7,
            session_id: "s1".to_string(),
            title: "new title".to_string(),
            expected_title: None,
        });
        assert_eq!(value["type"], "rename_session");
        let rename: LaterRenameSession = serde_json::from_value(value).unwrap();
        assert_eq!(
            (
                rename.req_id,
                rename.session_id.as_str(),
                rename.title.as_str()
            ),
            (7, "s1", "new title")
        );
        assert_eq!(rename.expected_generation, None);
    }

    /// `SessionStatus`'s now SEVEN variants and EIGHT distinct JSON shapes
    /// (`Exited` alone has two: `exit_code` present vs. `null`) are
    /// PLAN_M2.md's, PLAN_M3.md's and PLAN_M6_75.md's "Proto growth" wire
    /// changes, pinned exactly like `ErrorKind`'s variants above: an
    /// `#[serde(tag = ...)]` or variant-naming change here would compile and
    /// round-trip cleanly while quietly producing bytes an unmodified peer
    /// cannot parse. All shapes matter individually because `Exited` and
    /// `Error` both have internally-tagged fields that flatten into the same
    /// object as the `state` tag — a detail `serde_json::to_value` equality
    /// alone makes visible, unlike a bare round-trip. `Error` and
    /// `Interrupted` are the PLAN_M3.md item 3/2 additions that forced
    /// `PROTOCOL_VERSION` to 5; `Running`/`Waiting`/`Idle` are version 10's
    /// live split, and `alive` is gone from this list entirely, which is the
    /// half of that change no round-trip test can show.
    ///
    /// Structured as ONE match per value whose arms ARE the golden
    /// assertions, the shape
    /// `agent_kind_restart_and_terminal_selector_vocabulary_json_shapes_are_pinned`
    /// settled on and for its reason: a separate fixture list plus a
    /// separate exhaustive match lets a new variant be "covered" by an empty
    /// arm with no golden value attached anywhere. Here the arm IS the
    /// pinning, so the compiler's demand for an arm is a demand for a wire
    /// shape.
    #[farhelm_testtrace::test]
    fn session_status_json_shapes_are_pinned() {
        for status in [
            SessionStatus::Unknown,
            SessionStatus::Running,
            SessionStatus::Waiting,
            SessionStatus::Idle,
            SessionStatus::Exited { exit_code: Some(3) },
            SessionStatus::Exited { exit_code: None },
            SessionStatus::Error {
                detail: "exec: no such file or directory".to_string(),
                failed_run: None,
                agent_ended: false,
            },
            SessionStatus::Interrupted,
        ] {
            let expected = match &status {
                SessionStatus::Unknown => serde_json::json!({ "state": "unknown" }),
                SessionStatus::Running => serde_json::json!({ "state": "running" }),
                SessionStatus::Waiting => serde_json::json!({ "state": "waiting" }),
                SessionStatus::Idle => serde_json::json!({ "state": "idle" }),
                SessionStatus::Exited { exit_code } => {
                    serde_json::json!({ "state": "exited", "exit_code": exit_code })
                }
                SessionStatus::Error { detail, .. } => {
                    serde_json::json!({ "state": "error", "detail": detail })
                }
                SessionStatus::Interrupted => serde_json::json!({ "state": "interrupted" }),
            };
            assert_eq!(serde_json::to_value(&status).unwrap(), expected);
            // Both directions against the golden value itself: encoding it
            // and decoding it are separate claims, and only the pair rules
            // out a coordinated drift that still agrees with itself.
            assert_eq!(
                serde_json::from_value::<SessionStatus>(expected).unwrap(),
                status
            );
        }
    }

    /// Every `SessionStatus` variant, once, with the answer both liveness
    /// predicates owe it: `(status, is_live, has_ended)`.
    ///
    /// A table rather than scattered asserts so that adding a status forces
    /// a row here. The compiler already forces the two `match`es to grow;
    /// this is what forces someone to say out loud what the new status
    /// MEANS rather than picking whichever arm compiles.
    fn status_truth_table() -> Vec<(SessionStatus, bool, bool)> {
        vec![
            // All three live statuses answer alike, which is the property
            // that matters: they differ in what the agent is DOING, never in
            // whether it is there, and a predicate that told them apart would
            // leak a cosmetic distinction into a destructive gate.
            (SessionStatus::Running, true, false),
            (SessionStatus::Waiting, true, false),
            (SessionStatus::Idle, true, false),
            (SessionStatus::Unknown, false, false),
            (SessionStatus::Exited { exit_code: Some(0) }, false, true),
            (SessionStatus::Exited { exit_code: None }, false, true),
            (SessionStatus::Interrupted, false, true),
            (
                SessionStatus::Error {
                    detail: "exec failed".to_string(),
                    failed_run: None,
                    agent_ended: false,
                },
                false,
                true,
            ),
            // `agent_ended` changes neither predicate: an Error is ended as a
            // status either way; only `SessionInfo::agent_known_ended` reads it.
            (
                SessionStatus::Error {
                    detail: "session closed".to_string(),
                    failed_run: Some(FailedRun::Id([7; 16])),
                    agent_ended: true,
                },
                false,
                true,
            ),
        ]
    }

    /// Why this matters: a WRONG answer from either predicate is silent
    /// everywhere else. The old browser client's restart gate read `is_live`,
    /// where a false negative restarts a running agent without asking; the
    /// desktop app's delete gate reads `has_ended`, where a false positive deletes a live session
    /// with no prompt. Neither shows up as a crash or a failed request.
    ///
    /// Specification: [`SessionStatus::is_live`] and
    /// [`SessionStatus::has_ended`] answer every variant as the truth table
    /// says.
    #[farhelm_testtrace::test]
    fn each_status_answers_both_liveness_predicates() {
        for (status, live, ended) in status_truth_table() {
            assert_eq!(
                status.is_live(),
                live,
                "{status:?} must{} be live",
                if live { "" } else { " not" }
            );
            assert_eq!(
                status.has_ended(),
                ended,
                "{status:?} must{} have ended",
                if ended { "" } else { " not" }
            );
        }
    }

    /// Why this matters: an unresolved status is uncertainty, shown as no
    /// status at all (R-NDD3T, R-A2A3P), not rounded toward either answer. A
    /// refactor that "simplifies" one predicate into `!other()` would erase
    /// that silently, since every other variant agrees.
    ///
    /// Specification: `Unknown` answers `false` to both predicates, and every
    /// resolved status answers `true` to exactly one.
    #[farhelm_testtrace::test]
    fn an_unresolved_status_is_neither_live_nor_ended() {
        assert!(!SessionStatus::Unknown.is_live());
        assert!(!SessionStatus::Unknown.has_ended());
        for (status, live, ended) in status_truth_table() {
            if status == SessionStatus::Unknown {
                continue;
            }
            assert!(
                live != ended,
                "{status:?} is resolved, so exactly one predicate must claim it"
            );
        }
    }

    /// Why this matters: the desktop app's Stop, Delete and Replace consent,
    /// the agent CLI's Delete guard and the uninstall running-sessions check
    /// all rest on [`SessionInfo::agent_known_ended`]. Each consumer's own
    /// tests reach it only through one row kind; this pins the whole answer
    /// in one place, so a change to it cannot pass by agreeing with whichever
    /// consumer it was tested through.
    ///
    /// Specification: for every agent kind and every status, the answer is
    /// [`SessionStatus::has_ended`], except that `Error` on an agent kind
    /// whose stream is `DirectAgent` is known to have ended only when it
    /// carries `agent_ended` (its process can outlive a failed protocol
    /// session, and only the supervisor's evidence of the exit settles it).
    #[farhelm_testtrace::test]
    fn an_agent_is_known_ended_by_status_except_a_direct_agents_error() {
        let info = |agent_kind: crate::AgentKind, status: SessionStatus| SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 0,
            last_activity_at: 0,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status,
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        let mut saw_direct_agent = false;
        for &kind in crate::AgentKind::ALL {
            let direct = kind.stream_kind() == crate::StreamKind::DirectAgent;
            saw_direct_agent |= direct;
            for (status, _, ended) in status_truth_table() {
                let expected = match &status {
                    SessionStatus::Error { agent_ended, .. } => !direct || *agent_ended,
                    _ => ended,
                };
                assert_eq!(
                    info(kind, status.clone()).agent_known_ended(),
                    expected,
                    "{kind:?} with {status:?}"
                );
            }
        }
        assert!(
            saw_direct_agent,
            "some agent kind must stream as a direct agent, or the exception goes untested"
        );
    }

    /// `SessionList`'s shape at `PROTOCOL_VERSION` 14: the whole list plus
    /// a required `truncated` flag, and nothing else — no `total`, no
    /// `next_cursor`. Golden-pinned in both the complete and the capped
    /// case so neither a paging field nor a count can come back as a
    /// quiet addition. `truncated` is deliberately REQUIRED rather than
    /// defaulted: a reply that omitted it would read as complete, and a
    /// silently complete-looking partial list is the one failure the flag
    /// exists to rule out.
    #[farhelm_testtrace::test]
    fn session_list_json_shape_is_pinned() {
        for (msg, expected) in [
            (
                ControlMsg::SessionList {
                    req_id: 5,
                    sessions: vec![],
                    truncated: false,
                    sealed: false,
                },
                serde_json::json!({
                    "type": "session_list",
                    "req_id": 5,
                    "sessions": [],
                    "truncated": false,
                }),
            ),
            (
                ControlMsg::SessionList {
                    req_id: 6,
                    sessions: vec![],
                    truncated: true,
                    sealed: false,
                },
                serde_json::json!({
                    "type": "session_list",
                    "req_id": 6,
                    "sessions": [],
                    "truncated": true,
                }),
            ),
            // A sealed supervisor's listing (protocol 76) carries the seal;
            // an unsealed one keeps the shape above.
            (
                ControlMsg::SessionList {
                    req_id: 8,
                    sessions: vec![],
                    truncated: false,
                    sealed: true,
                },
                serde_json::json!({
                    "type": "session_list",
                    "req_id": 8,
                    "sessions": [],
                    "truncated": false,
                    "sealed": true,
                }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
            let decoded: ControlMsg = serde_json::from_value(expected).unwrap();
            assert_eq!(decoded, msg);
        }
        serde_json::from_value::<ControlMsg>(serde_json::json!({
            "type": "session_list",
            "req_id": 7,
            "sessions": [],
        }))
        .expect_err("a session_list without its truncated flag must fail to decode");
    }

    /// The additive-decode half of PLAN_M2.md's "Proto growth" contract for
    /// the `SessionInfo` rows a `SessionList` carries: JSON shaped like a
    /// much older sender — no `state`, no `created_at`, no `archived` — must
    /// still decode, with every later field taking its
    /// documented default. The envelope around the rows is version 14's
    /// (`truncated` present), because the envelope is NOT tolerant — see
    /// `session_list_json_shape_is_pinned` — and this test is about the
    /// rows, not the envelope.
    ///
    /// Unlike wire messages, which never cross a protocol version (R-JS9B1),
    /// these rows also persist: the helm caches `SessionInfo` JSON in
    /// helm.db, and after an upgrade it decodes rows an older build wrote.
    /// That durable path is why this old-shape decode stays pinned. The one
    /// exception is `launch`, required since protocol 39: an older cached
    /// row never decodes without it, so the helm's schema migration writes
    /// one into every cached row (`SessionLaunch::from_pre_launch_kinds`)
    /// before anything reads them.
    #[farhelm_testtrace::test]
    fn old_shape_session_info_rows_decode_with_defaulted_new_fields() {
        let old_shape = serde_json::json!({
            "type": "session_list",
            "req_id": 9,
            "truncated": false,
            "sessions": [
                {
                    "id": "s1",
                    "title": "demo",
                    "cwd": "/tmp",
                    "invocation": "agent",
                    "launch": {"kind": "command", "command": "agent", "yolo": false, "agent": null, "resume": null},
                }
            ],
        });
        let decoded: ControlMsg = serde_json::from_value(old_shape).unwrap();
        let ControlMsg::SessionList {
            req_id,
            sessions,
            truncated,
            ..
        } = decoded
        else {
            panic!("expected ControlMsg::SessionList, got {decoded:?}");
        };
        assert_eq!(req_id, 9);
        assert!(!truncated);
        assert_eq!(sessions.len(), 1);
        assert_eq!(
            sessions[0].created_at, 0,
            "an old sender's SessionInfo predates created_at"
        );
        assert_eq!(
            sessions[0].status,
            SessionStatus::Unknown,
            "a SessionInfo with no state field must decode as Unknown, never a guess"
        );
        assert_eq!(
            sessions[0].creation_seq, None,
            "an older sender has no supervisor creation sequence"
        );
    }

    /// Ordinary browse requests keep their old meaning when the focused
    /// ownership selector is absent. The new selector must survive framing
    /// explicitly, so the supervisor does not enumerate unrelated children.
    #[farhelm_testtrace::test]
    fn directory_membership_mode_is_explicit_and_defaults_to_browsing() {
        let old =
            serde_json::json!({"type":"browse_directory","req_id":7,"cwd":"/workspace/project"});
        let mut request: ControlMsg = serde_json::from_value(old).unwrap();
        let ControlMsg::BrowseDirectory {
            membership_only, ..
        } = &mut request
        else {
            panic!("browse request changed variant");
        };
        assert!(!*membership_only);
        *membership_only = true;
        let encoded = serde_json::to_value(&request).unwrap();
        assert_eq!(encoded["membership_only"], true);
        assert_eq!(
            serde_json::from_value::<ControlMsg>(encoded).unwrap(),
            request
        );
    }

    /// Trust hints default off in old cached rows, and the neutral signal
    /// never implicitly enables the Claude-only compatibility flag. Omitting
    /// false values keeps ordinary session rows unchanged on the wire.
    #[farhelm_testtrace::test]
    fn workspace_trust_hint_defaults_off_and_roundtrips_independently() {
        let old = serde_json::json!({
            "id": "s1",
            "title": "demo",
            "cwd": "/workspace/project",
            "invocation": "agent",
            "launch": {"kind": "command", "command": "agent", "yolo": false, "agent": null, "resume": null}
        });
        let mut info: SessionInfo = serde_json::from_value(old).unwrap();
        assert!(!info.workspace_trust_prompt);
        assert!(!info.claude_trust_prompt);
        let absent = serde_json::to_value(&info).unwrap();
        assert!(absent.get("workspace_trust_prompt").is_none());
        assert!(absent.get("claude_trust_prompt").is_none());
        info.workspace_trust_prompt = true;
        let present = serde_json::to_value(&info).unwrap();
        assert_eq!(present["workspace_trust_prompt"], true);
        assert!(present.get("claude_trust_prompt").is_none());
        assert_eq!(
            serde_json::from_value::<SessionInfo>(present).unwrap(),
            info
        );
    }

    /// Spec: `SessionInfo::agent_kind` serializes as the kind's snake_case
    /// word, and a sender that predates the field (an older supervisor, or a
    /// row the helm cached before it existed) decodes as `generic`.
    ///
    /// For a legacy row this default determines the fallback label
    /// (R-Y95TV). A missing field must neither drop the row nor invent
    /// an integrated kind.
    #[farhelm_testtrace::test]
    fn session_info_agent_kind_decodes_absent_as_generic_and_roundtrips() {
        let info = SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 0,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "goose session".to_string(),
            launch: SessionLaunch::plain_command("goose session"),
            agent_kind: AgentKind::Goose,
            status: SessionStatus::default(),
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        let mut json = serde_json::to_value(&info).unwrap();
        assert_eq!(json["agent_kind"], "goose");
        assert_eq!(
            serde_json::from_value::<SessionInfo>(json.clone()).unwrap(),
            info
        );

        json.as_object_mut()
            .expect("a SessionInfo serializes as an object")
            .remove("agent_kind");
        let decoded: SessionInfo = serde_json::from_value(json).expect("decodes without it");
        assert_eq!(decoded.agent_kind, AgentKind::Generic);
    }

    /// `SessionInfo::annotation` and `restart_offer` are PLAN_M3.md's stop-
    /// annotation (item 4) and restart-offer (item 9) additions, both
    /// defaulting on absence for the same additive-within-5 reason
    /// `status` was — `restart_offer` via an explicit `#[serde(default)]`
    /// (it is a plain enum with a `#[default]` variant), `annotation` via
    /// serde's own built-in `Option` handling (see that field's doc
    /// comment). Pinning both the present and absent shapes catches a
    /// rename or a dropped default independently of the round-trip tests
    /// elsewhere in this file. `tabs` (PLAN_M4.md item 2, additive within
    /// 5's successor version 6 the same way) rides along in the absent-
    /// shape half below rather than earning its own test, since its
    /// present-shape golden (with actual `TabInfo` entries) is more
    /// informative pinned separately in
    /// `session_info_tabs_json_shape_is_pinned`.
    ///
    /// `last_activity_at` and `last_work_started_at` ride along in both
    /// halves rather than earning separate wire-shape tests. Their distinct
    /// values pin that output age and stable work ordering are independent.
    #[farhelm_testtrace::test]
    fn session_info_annotation_and_restart_offer_json_shapes_are_pinned() {
        let bare = SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: crate::AgentKind::Generic,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_600,
            last_work_started_at: 1_700_000_700_123,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status: SessionStatus::default(),
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        assert_eq!(
            serde_json::to_value(&bare).unwrap(),
            serde_json::json!({
                "id": "s1",
                "title": "demo",
                "created_at": 1_700_000_000,
                "last_activity_at": 1_700_000_600,
                "last_work_started_at": 1_700_000_700_123_i64,
                "creation_seq": null,
                "cwd": "/tmp",
                "invocation": "agent",
                "launch": {"kind": "command", "command": "agent", "yolo": false, "agent": null, "resume": null},
                "status": { "state": "unknown" },
                "annotation": null,
                "restart_offer": "not_captured",
                "tabs": [],
                "github_repo": null,
                "working_copy": null,
                "launch": {
                    "kind": "command",
                    "command": "agent",
                    "yolo": false,
                    "agent": null,
                    "resume": null,
                },
                "agent_kind": "generic",
            })
        );

        // Dropping ONE of the two timestamps must leave the other alone —
        // the half of the additive contract a whole-object golden cannot
        // express, and the case a real old sender produces.
        let mut without = serde_json::to_value(&bare).unwrap();
        without
            .as_object_mut()
            .expect("a SessionInfo serializes as an object")
            .remove("last_activity_at");
        let decoded: SessionInfo = serde_json::from_value(without).expect("decodes without it");
        assert_eq!(decoded.last_activity_at, 0);
        assert_eq!(decoded.last_work_started_at, 1_700_000_700_123);
        assert_eq!(
            decoded.created_at, 1_700_000_000,
            "dropping one timestamp must not disturb the other"
        );

        let stopped = SessionInfo {
            status: SessionStatus::Exited { exit_code: Some(0) },
            annotation: Some(STOP_ANNOTATION.to_string()),
            restart_offer: RestartOffer::Resume,
            ..bare
        };
        assert_eq!(
            serde_json::to_value(&stopped).unwrap()["annotation"],
            serde_json::json!("stopped by user")
        );
        assert_eq!(
            serde_json::to_value(&stopped).unwrap()["restart_offer"],
            serde_json::json!("resume")
        );
        let json = serde_json::to_value(&stopped).unwrap();
        assert_eq!(
            serde_json::from_value::<SessionInfo>(json).unwrap(),
            stopped
        );

        // JSON shaped as if none of `annotation`, `restart_offer`, `tabs`,
        // (version 8) `created_at`, (version 11) `last_activity_at`, or the
        // stable work-start key had been added YET — must still decode,
        // defaulting every one of them. This is intra-version additive
        // discipline, not real cross-build interop: an actual pre-M3 (v4)
        // peer is refused outright at the handshake (see
        // `PROTOCOL_VERSION`'s own docs) and never reaches this decode
        // path at all — `tabs` predates no real peer either, since it
        // shipped in the same version 6 bump as every other M4 addition,
        // and `created_at` likewise predates no real peer, having shipped
        // in version 8 alongside the rest of M6's vocabulary — but pinning
        // both here keeps the same "additive within one version" guarantee
        // `status` needed when THAT field was added within v3 (see
        // `old_shape_session_list_json_decodes_with_defaulted_new_fields`
        // above) explicit for every field this struct has ever grown.
        let old_shape = serde_json::json!({
            "id": "s1",
            "title": "demo",
            "cwd": "/tmp",
            "invocation": "agent",
            "launch": {"kind": "command", "command": "agent", "yolo": false, "agent": null, "resume": null},
            "status": { "state": "running" },
        });
        let decoded: SessionInfo = serde_json::from_value(old_shape).unwrap();
        assert_eq!(decoded.annotation, None);
        assert_eq!(decoded.creation_seq, None);
        assert_eq!(decoded.restart_offer, RestartOffer::NotCaptured);
        assert_eq!(
            decoded.tabs,
            Vec::new(),
            "a sender that predates tabs must decode to \"none known\", not an error"
        );
        assert_eq!(
            decoded.created_at, 0,
            "a sender that predates created_at must default to 0, not fail or guess a real time"
        );
        assert_eq!(
            decoded.last_activity_at, 0,
            "a sender that predates last_activity_at must default to 0, which readers take as \
             \"unknown, fall back to created_at\" rather than as an instant in 1970"
        );
        assert_eq!(
            decoded.last_work_started_at, 0,
            "an old sender leaves work ordering on the stable creation fallback"
        );
    }

    /// The activity fallback every reader is supposed to apply, pinned as
    /// one rule rather than left to each of them.
    ///
    /// It matters because two readers disagreeing about what `0` means do not
    /// merely render differently: the desktop app renders each row's age from
    /// this value and compares it against the seen stamp, so a second,
    /// subtly different fallback would show ages that disagree with the
    /// seen/unseen dots beside them. The `0` case is the whole point — a
    /// sender that predates the field must read as its creation time, not
    /// at the epoch.
    #[farhelm_testtrace::test]
    fn the_effective_activity_falls_back_to_creation_time_only_when_unknown() {
        let at = |created_at: i64, last_activity_at: i64| SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: crate::AgentKind::Generic,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at,
            last_activity_at,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status: SessionStatus::default(),
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };

        let sampled = at(1_700_000_000, 1_700_000_600);
        assert_eq!(sampled.effective_activity(), 1_700_000_600);

        let unknown = at(1_700_000_000, 0);
        assert_eq!(
            unknown.effective_activity(),
            1_700_000_000,
            "0 is the field's \"unknown\", so it reads as the session's creation time"
        );
        assert_eq!(
            unknown.last_activity_at, 0,
            "and the fallback is DERIVED, never written back — a stored guess would be \
             indistinguishable from an observation at the next merge"
        );
    }

    /// Work ordering uses a millisecond creation fallback and never the
    /// independently moving activity timestamp.
    #[farhelm_testtrace::test]
    fn effective_work_start_falls_back_stably_and_saturates() {
        let mut info = SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: crate::AgentKind::Generic,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 1_800_000_000,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status: SessionStatus::default(),
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        assert_eq!(info.effective_work_started_at(), 1_700_000_000_000);
        info.last_activity_at = i64::MAX;
        assert_eq!(
            info.effective_work_started_at(),
            1_700_000_000_000,
            "ordinary output age cannot move the stable burst order"
        );
        info.created_at = i64::MAX;
        assert_eq!(info.effective_work_started_at(), i64::MAX);
        info.last_work_started_at = 42;
        assert_eq!(info.effective_work_started_at(), 42);
    }

    /// The presence of a number on one tab must leave an older tab's
    /// wire shape alone. A round trip wouldn't catch a changed spelling.
    #[farhelm_testtrace::test]
    fn session_info_tabs_json_shape_is_pinned() {
        let info = SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: crate::AgentKind::Generic,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_000,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status: SessionStatus::Running,
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: vec![
                TabInfo {
                    id: "t1".to_string(),
                    number: None,
                },
                TabInfo {
                    id: "t2".to_string(),
                    number: Some(4),
                },
            ],
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        assert_eq!(
            serde_json::to_value(&info).unwrap()["tabs"],
            serde_json::json!([{"id": "t1"}, {"id": "t2", "number": 4}])
        );
    }

    /// Older supervisors and caches supply just the id. An open reply
    /// must preserve the same number as the next listing, since the helm
    /// already shows the new tab before that listing arrives.
    #[farhelm_testtrace::test]
    fn tab_numbers_round_trip_in_lists_and_open_replies() {
        let row: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "demo", "cwd": "/work", "invocation": "agent",
            "launch": SessionLaunch::plain_command("agent"),
            "tabs": [{"id": "old"}, {"id": "zero", "number": 0}, {"id": "new", "number": 7}]
        }))
        .unwrap();
        assert_eq!(row.tabs[0].number, None);
        assert_eq!(row.tabs[1].number, Some(0));
        assert_eq!(row.tabs[2].number, Some(7));
        for msg in [
            ControlMsg::TabOpened {
                req_id: 1,
                tab: row.tabs[2].clone(),
            },
            ControlMsg::SessionList {
                req_id: 2,
                sessions: vec![row],
                truncated: false,
                sealed: false,
            },
        ] {
            assert_eq!(
                crate::io::parse_control(&Frame::control(&msg)).unwrap(),
                msg
            );
        }
    }

    /// A placeholder can't take a later tab's number. A duplicate gives
    /// way to the first owner only as long as both tabs are present.
    /// Old listings without any numbers still show the positional names.
    #[farhelm_testtrace::test]
    fn tab_numbers_reserve_stored_numbers_before_filling_gaps() {
        let shown = |numbers: &[Option<u32>]| {
            let tabs: Vec<_> = numbers
                .iter()
                .enumerate()
                .map(|(i, &number)| TabInfo {
                    id: i.to_string(),
                    number,
                })
                .collect();
            tab_numbers(&tabs)
        };
        assert_eq!(shown(&[None, None, None]), [1, 2, 3]);
        assert_eq!(shown(&[Some(8), None]), [8, 2]);
        assert_eq!(shown(&[Some(2), None]), [2, 3]);
        assert_eq!(
            shown(&[None, Some(0), Some(1), Some(2), Some(u32::MAX)]),
            [3, 4, 1, 2, u32::MAX]
        );
        let duplicates = [Some(7), Some(7), Some(2)];
        assert_eq!(shown(&duplicates), [7, 3, 2]);
        assert_eq!(shown(&duplicates[1..]), [7, 2]);
    }

    /// Cached sessions keep their tabs across the removal of terminal kinds
    /// (protocol 77) and shell activity (111), and stay readable after the
    /// removal of a session's recorded parent (117). The helm reads the last listing
    /// from `helm.db` even when a host needs an update. Rejecting the old keys
    /// would hide those sessions until the host can list again.
    #[test]
    fn a_session_cached_with_terminal_kinds_still_decodes() {
        let info = SessionInfo {
            agent_instance: None,
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: crate::AgentKind::Generic,
            id: "s1".to_string(),
            title: "demo".to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_000,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: SessionLaunch::plain_command("agent"),
            status: SessionStatus::Running,
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: vec![
                TabInfo {
                    id: "t1".to_string(),
                    number: None,
                },
                TabInfo {
                    id: "t2".to_string(),
                    number: None,
                },
            ],
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        let json = serde_json::to_value(&info).unwrap();
        for removed in ["agent_terminal", "supervisor_creates_host_terminals"] {
            assert!(json.get(removed).is_none(), "{json}");
        }
        assert_eq!(
            json["tabs"],
            serde_json::json!([{"id": "t1"}, {"id": "t2"}])
        );

        let mut cached = json.clone();
        cached["agent_terminal"] = serde_json::json!("host");
        cached["supervisor_creates_host_terminals"] = serde_json::json!(true);
        cached["tabs"] =
            serde_json::json!([{"id": "t1", "kind": "tmux"}, {"id": "t2", "kind": "host"}]);
        let decoded: SessionInfo =
            serde_json::from_value(cached).expect("a cached session with terminal kinds decodes");
        assert_eq!(decoded, info);

        // Rows cached while listings included shell activity survive an
        // upgrade too. Neither value may change tab identity or order.
        let mut cached = json.clone();
        cached["tabs"][0]["has_running_children"] = serde_json::json!(true);
        cached["tabs"][1]["has_running_children"] = serde_json::json!(false);
        let decoded: SessionInfo =
            serde_json::from_value(cached).expect("a cached session with shell activity decodes");
        assert_eq!(decoded, info);

        // Nothing rewrites the helm's cache when a member goes away, so a row
        // cached with the session that started this one keeps it until the
        // host lists again.
        let mut cached = json;
        cached["parent"] = serde_json::json!("s0");
        let decoded: SessionInfo =
            serde_json::from_value(cached).expect("a cached session with a parent decodes");
        assert_eq!(decoded, info);
    }

    /// PLAN_M3 review batch item 23: a future field appearing INSIDE a
    /// nested `SessionInfo` — not just at the top level of a `ControlMsg`,
    /// which `pause_and_resume_with_future_extra_fields_decode_through_parse_control`
    /// already covers — must still decode through the REAL `parse_control`
    /// path (not a hand-rolled `serde_json::from_value::<SessionInfo>`,
    /// which would say nothing about whether `deny_unknown_fields` had
    /// crept in anywhere along the real decode chain from frame bytes to
    /// `ControlMsg`). Additivity within version 5 is only real if it holds
    /// at every nesting level a sender might grow, not just the outermost
    /// one; a `#[serde(deny_unknown_fields)]` added to `SessionInfo` alone
    /// (never touching `ControlMsg` itself) would break this specific case
    /// while every other test in this file stayed green.
    #[farhelm_testtrace::test]
    fn session_list_with_unknown_field_inside_session_decodes_through_parse_control() {
        let frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: serde_json::json!({
                "type": "session_list",
                "req_id": 11,
                "sessions": [
                    {
                        "id": "s1",
                        "title": "demo",
                        "cwd": "/tmp",
                        "invocation": "agent",
                        "launch": {"kind": "command", "command": "agent", "yolo": false, "agent": null, "resume": null},
                        "status": { "state": "running" },
                        "future_field_inside_session": "value from tomorrow",
                    }
                ],
                "truncated": false,
            })
            .to_string()
            .into_bytes(),
        };
        let msg = crate::io::parse_control(&frame)
            .expect("an unknown field nested inside a SessionInfo object must decode, not error");
        let ControlMsg::SessionList { sessions, .. } = msg else {
            panic!("expected ControlMsg::SessionList, got {msg:?}");
        };
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].id, "s1");
        assert_eq!(sessions[0].status, SessionStatus::Running);
    }

    /// PLAN_M4.md item 1's `TerminalSelector` is itself a nested object
    /// (tagged `kind`), so it needs the same nesting-depth additivity
    /// proof `session_list_with_unknown_field_inside_session_decodes_through_parse_control`
    /// gives `SessionInfo` above: a future field appearing inside the
    /// `terminal` object must still decode through the REAL
    /// `parse_control` path, not just a hand-rolled
    /// `serde_json::from_value::<TerminalSelector>`.
    #[farhelm_testtrace::test]
    fn attach_with_unknown_field_inside_terminal_selector_decodes_through_parse_control() {
        let frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: serde_json::json!({
                "type": "attach",
                "req_id": 13,
                "session_id": "s1",
                "channel": 5,
                "cols": 80,
                "rows": 24,
                "terminal": {
                    "kind": "tab",
                    "id": "t1",
                    "future_field_inside_selector": "value from tomorrow",
                },
                "lease": "client-abc",
                "stream": "grid",
            })
            .to_string()
            .into_bytes(),
        };
        let msg = crate::io::parse_control(&frame).expect(
            "an unknown field nested inside a TerminalSelector object must decode, not error",
        );
        let ControlMsg::Attach {
            terminal,
            if_unowned,
            ..
        } = msg
        else {
            panic!("expected ControlMsg::Attach, got {msg:?}");
        };
        assert_eq!(
            terminal,
            TerminalSelector::Tab {
                id: "t1".to_string()
            }
        );
        assert!(
            !if_unowned,
            "an attach from a sender that predates PLAN_M6.md item 7 must read as the DISPLACING \
             attach every caller has always sent — defaulting it the other way would turn every \
             legacy reattach into a refusal the moment anyone else held the session"
        );
    }

    /// The `TabInfo` sibling of the two nesting-additivity tests above:
    /// a future field inside a `TabInfo` object (here, the one
    /// `TabOpened` carries) must still decode through `parse_control`,
    /// keeping the tab id intact.
    #[farhelm_testtrace::test]
    fn tab_opened_with_unknown_field_inside_tab_info_decodes_through_parse_control() {
        let frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: serde_json::json!({
                "type": "tab_opened",
                "req_id": 20,
                "tab": {
                    "id": "t1",
                    "future_field_inside_tab_info": "value from tomorrow",
                },
            })
            .to_string()
            .into_bytes(),
        };
        let msg = crate::io::parse_control(&frame)
            .expect("an unknown field nested inside a TabInfo object must decode, not error");
        let ControlMsg::TabOpened { tab, .. } = msg else {
            panic!("expected ControlMsg::TabOpened, got {msg:?}");
        };
        assert_eq!(tab.id, "t1");
    }

    /// Unlike an unknown FIELD (tolerated at every nesting level pinned
    /// above), an unrecognized `TerminalSelector` `kind` tag is decode-
    /// fatal — the internally-tagged-enum analogue of
    /// `unknown_control_message_tag_fails_decode`. This is what would
    /// catch a future selector kind (a shared or observer terminal, say)
    /// shipping without its own protocol bump: today's decoder must
    /// refuse an unrecognized `kind` outright, never silently default to
    /// `Agent`, or a real version skew would attach the wrong terminal
    /// instead of failing loudly.
    ///
    /// The same body with a known kind must decode: otherwise the refusal
    /// could come from anything else in it, a required field added since
    /// included, and the unknown kind would go untested.
    #[farhelm_testtrace::test]
    fn unknown_terminal_selector_kind_fails_decode() {
        let attach = |kind: &str| Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: serde_json::json!({
                "type": "attach",
                "req_id": 14,
                "session_id": "s1",
                "channel": 6,
                "cols": 80,
                "rows": 24,
                "terminal": { "kind": kind },
                "stream": "grid",
            })
            .to_string()
            .into_bytes(),
        };
        crate::io::parse_control(&attach("agent"))
            .expect("premise: the body decodes with a known kind");
        crate::io::parse_control(&attach("holo")).expect_err(
            "an unrecognized TerminalSelector kind must be a decode error, not a tolerated \
             default",
        );
    }

    /// A listing from an older peer keeps its tab ids in creation order
    /// through the real decoder. The strip lists the tabs in that order,
    /// and a tab without a stored number takes its name from its place.
    #[farhelm_testtrace::test]
    fn session_list_tabs_decode_in_order_through_parse_control() {
        let frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: serde_json::json!({
                "type": "session_list",
                "req_id": 15,
                "sessions": [
                    {
                        "id": "s1",
                        "title": "demo",
                        "cwd": "/tmp",
                        "invocation": "agent",
                        "launch": {"kind": "command", "command": "agent", "yolo": false, "agent": null, "resume": null},
                        "status": { "state": "running" },
                        "tabs": [{"id": "t1"}, {"id": "t2"}, {"id": "t3"}],
                    }
                ],
                "truncated": false,
            })
            .to_string()
            .into_bytes(),
        };
        let msg = crate::io::parse_control(&frame).expect("a SessionInfo with tabs must decode");
        let ControlMsg::SessionList { sessions, .. } = msg else {
            panic!("expected ControlMsg::SessionList, got {msg:?}");
        };
        assert_eq!(
            sessions[0].tabs,
            vec![
                TabInfo {
                    id: "t1".to_string(),
                    number: None,
                },
                TabInfo {
                    id: "t2".to_string(),
                    number: None,
                },
                TabInfo {
                    id: "t3".to_string(),
                    number: None,
                },
            ],
            "tab identity and creation order must both survive the wire"
        );
    }

    /// `AgentKind` and `RestartOffer` are bare snake_case
    /// strings (see their doc comments for why, unlike `SessionStatus`);
    /// `TerminalSelector` (PLAN_M4.md item 1) is internally tagged instead
    /// (see its own doc comment for why — `Tab` carries an id) but is
    /// exactly the same kind of small, closed wire vocabulary, so it gets
    /// the same golden-per-variant treatment here rather than a fourth
    /// near-duplicate test.
    ///
    /// Each enum below is checked by a `match` with no wildcard arm whose
    /// arms ARE the golden assertions, not a separate exhaustive match
    /// paired with a separate `assert_eq!` list. That used to be two
    /// artifacts (an early version of this test, and this comment, both
    /// claimed the pairing was itself exhaustive proof): compilation only
    /// forces a new variant into the bare top-of-test match, which an
    /// empty `{}` arm satisfies with no golden value attached anywhere,
    /// so a variant could be "covered" there while its JSON shape was
    /// simply never pinned. Collapsing the two into one match per enum
    /// closes that gap the only way the type system can: the compiler
    /// still only forces an arm to exist for a new variant, but that arm
    /// is now the one place this test would ever assert its shape, so
    /// there is no separate golden list left to forget populating.
    #[farhelm_testtrace::test]
    fn agent_kind_restart_and_terminal_selector_vocabulary_json_shapes_are_pinned() {
        for &kind in AgentKind::ALL {
            let expected = match kind {
                AgentKind::Claude => "claude",
                AgentKind::Codex => "codex",
                AgentKind::Goose => "goose",
                AgentKind::Pi => "pi",
                AgentKind::Omp => "omp",
                AgentKind::Grok => "grok",
                AgentKind::Antigravity => "antigravity",
                AgentKind::AntigravityAcp => "antigravity-acp",
                AgentKind::CodexDirect => "codex-direct",
                AgentKind::ClaudeDirect => "claude-direct",
                AgentKind::Muse => "muse",
                AgentKind::Custom => "custom",
                AgentKind::Generic => "generic",
            };
            assert_eq!(
                serde_json::to_value(kind).unwrap(),
                serde_json::json!(expected)
            );
            // Without a recorded launch type the listing uses the integrated
            // kind's `word()` (R-7XYR0), which must match its serde spelling.
            assert_eq!(kind.word(), expected);
            assert_eq!(
                serde_json::from_value::<AgentKind>(serde_json::json!(expected)).unwrap(),
                kind
            );
        }

        // `resume` keeps its earlier spelling on purpose: agents in running
        // sessions were taught to read it (see `RestartOffer`'s docs).
        for offer in [
            RestartOffer::Resume,
            RestartOffer::NotCaptured,
            RestartOffer::NoConversationReporting,
            RestartOffer::NoResumeCommand,
        ] {
            let expected = match offer {
                RestartOffer::Resume => "resume",
                RestartOffer::NotCaptured => "not_captured",
                RestartOffer::NoConversationReporting => "no_conversation_reporting",
                RestartOffer::NoResumeCommand => "no_resume_command",
            };
            assert_eq!(
                serde_json::to_value(offer).unwrap(),
                serde_json::json!(expected)
            );
            assert_eq!(
                offer.can_restart(),
                offer
                    .unavailable_reason(
                        AgentKind::Codex,
                        LaunchKind::Agent,
                        false,
                        false,
                        false,
                        &PersistentHookSetup::Installed
                    )
                    .is_none(),
                "{offer:?}: an offer either restarts or says why it cannot"
            );
        }

        for selector in [
            TerminalSelector::Agent,
            TerminalSelector::Tab {
                id: "t1".to_string(),
            },
        ] {
            let expected = match &selector {
                TerminalSelector::Agent => serde_json::json!({"kind": "agent"}),
                TerminalSelector::Tab { id } => serde_json::json!({"kind": "tab", "id": id}),
            };
            assert_eq!(serde_json::to_value(&selector).unwrap(), expected);
        }
    }

    /// An agent launch create, golden-pinned in both directions: the
    /// helm-composed start and resume argv ride inside the tagged launch
    /// object with their placeholders still unexpanded, because the
    /// supervisor fills `{farhelm_args}` and `{conversation}` per run. A
    /// serde attribute change here would compile and round-trip while
    /// producing bytes an unmodified peer cannot parse.
    #[farhelm_testtrace::test]
    fn create_session_agent_launch_json_shape_is_pinned() {
        let msg = ControlMsg::CreateSession {
            bulk_replace: None,
            agent_replace: None,
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            goal_consent: None,
            req_id: 1,
            inherit_agent: false,
            cwd: "/some/dir".to_string(),
            launch: Some(SessionLaunch::Agent {
                custom_reporting: None,
                selection: crate::LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness: crate::LaunchHarness::Claude,
                    model: Some("opus".to_string()),
                    effort: None,
                    permissions: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                },
                start: vec![
                    "/opt/bin/claude".to_string(),
                    "--model".to_string(),
                    "opus".to_string(),
                    "{farhelm_args}".to_string(),
                ],
                resume: Some(vec![
                    "/opt/bin/claude".to_string(),
                    "--model".to_string(),
                    "opus".to_string(),
                    "--resume".to_string(),
                    "{conversation}".to_string(),
                    "{farhelm_args}".to_string(),
                ]),
            }),
            title: None,
            cols: 80,
            rows: 24,
            intent_key: Some("intent-abc".to_string()),
            confirm_yolo: false,
            github_checkout: None,
            key_lives_with_session: false,
            request_fingerprint: None,
        };
        let expected = serde_json::json!({
            "type": "create_session",
            "req_id": 1,
            "inherit_agent": false,
            "cwd": "/some/dir",
            "launch": {
                "kind": "agent",
                "selection": {
                    "harness": "claude",
                    "model": "opus",
                    "effort": null,
                    "permissions": null,
                },
                "start": ["/opt/bin/claude", "--model", "opus", "{farhelm_args}"],
                "resume": [
                    "/opt/bin/claude", "--model", "opus", "--resume", "{conversation}",
                    "{farhelm_args}",
                ],
            },
            "title": null,
            "cols": 80,
            "rows": 24,
            "intent_key": "intent-abc",
            "github_checkout": null,
        });
        assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
        assert_eq!(serde_json::from_value::<ControlMsg>(expected).unwrap(), msg);
    }

    /// A command launch create, golden-pinned in both directions and
    /// through the real frame parser: the user's command text, the YOLO
    /// assertion the user made about it, the declared agent type, and the
    /// resume command all travel verbatim, since the supervisor (not the
    /// helm) shell-splits and validates them. A marked Replace must also
    /// identify its source and guard before the supervisor starts the command.
    #[farhelm_testtrace::test]
    fn create_session_command_launch_json_shape_is_pinned() {
        let msg = ControlMsg::CreateSession {
            agent_replace: None,
            bulk_replace: Some(BulkReplace {
                session_id: "source".into(),
                guard: DeleteGuard::NothingAlive,
            }),
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            goal_consent: None,
            req_id: 2,
            inherit_agent: false,
            cwd: "/some/dir".to_string(),
            launch: Some(SessionLaunch::Command(CommandLaunch {
                custom_agent: None,
                command: "claude {farhelm_args}".to_string(),
                yolo: true,
                agent: Some(crate::LaunchHarness::Claude),
                resume: Some("claude --resume {conversation} {farhelm_args}".to_string()),
            })),
            title: Some("demo".to_string()),
            cols: 80,
            rows: 24,
            intent_key: Some("intent-abc".to_string()),
            confirm_yolo: false,
            github_checkout: None,
            key_lives_with_session: false,
            request_fingerprint: None,
        };
        let expected = serde_json::json!({
            "type": "create_session",
            "req_id": 2,
            "bulk_replace": {"session_id": "source", "guard": "nothing_alive"},
            "inherit_agent": false,
            "cwd": "/some/dir",
            "launch": {
                "kind": "command",
                "command": "claude {farhelm_args}",
                "yolo": true,
                "agent": "claude",
                "resume": "claude --resume {conversation} {farhelm_args}",
            },
            "title": "demo",
            "cols": 80,
            "rows": 24,
            "intent_key": "intent-abc",
            "github_checkout": null,
        });
        assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
        let golden_frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: expected.to_string().into_bytes(),
        };
        assert_eq!(crate::io::parse_control(&golden_frame).unwrap(), msg);
    }

    /// An agent's Replace must reach the supervisor with its own source
    /// and guard. Losing the guard could allow the create to go ahead
    /// despite a new tab. A bulk check would also refuse resumable sources.
    #[farhelm_testtrace::test]
    fn agent_replace_create_requires_its_source_and_guard() {
        let request = serde_json::json!({
            "type": "create_session",
            "req_id": 2,
            "cwd": "/some/dir",
            "launch": {
                "kind": "command",
                "command": "demo",
                "yolo": false,
                "agent": null,
                "resume": null,
            },
            "title": null,
            "cols": 80,
            "rows": 24,
            "agent_replace": {"session_id": "source", "guard": "no_tabs"},
        });
        let msg: ControlMsg = serde_json::from_value(request.clone()).unwrap();
        let ControlMsg::CreateSession {
            agent_replace: Some(source),
            bulk_replace: None,
            ..
        } = &msg
        else {
            panic!("expected an agent replacement, got {msg:?}");
        };
        assert_eq!(source.session_id, "source");
        assert_eq!(source.guard, DeleteGuard::NoTabs);
        assert_eq!(
            serde_json::to_value(msg).unwrap()["agent_replace"],
            request["agent_replace"]
        );

        for field in ["session_id", "guard"] {
            let mut incomplete = request.clone();
            incomplete["agent_replace"]
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert!(serde_json::from_value::<ControlMsg>(incomplete).is_err());
        }
    }

    /// A Restart with different settings can land between the two
    /// requests. Losing the original launch on removal would let a copy
    /// delete the changed session even though it copied the old settings.
    #[farhelm_testtrace::test]
    fn agent_replace_removal_preserves_the_copied_launch() {
        let message = ControlMsg::DeleteReplacedSession {
            req_id: 3,
            source: AgentReplace {
                session_id: "source".into(),
                guard: DeleteGuard::Unconditional,
                expected_launch: Some(Box::new(SessionLaunch::plain_command("original"))),
            },
        };
        let wire = serde_json::to_value(&message).unwrap();
        assert_eq!(wire["type"], "delete_replaced_session");
        assert_eq!(wire["source"]["expected_launch"]["command"], "original");
        assert_eq!(serde_json::from_value::<ControlMsg>(wire).unwrap(), message);
    }

    /// Explicit inherited spawn has its own literal wire golden because its
    /// selectors are null and `inherit_agent` carries the deliberate choice.
    ///
    /// Full-authority creates still refuse this shape in their handler. The
    /// codec cannot make that authority distinction, so it must preserve the
    /// request for the restricted dispatcher to interpret.
    #[farhelm_testtrace::test]
    fn create_session_inherited_spawn_json_shape_is_pinned() {
        let msg = ControlMsg::CreateSession {
            bulk_replace: None,
            agent_replace: None,
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            goal_consent: None,
            req_id: 4,
            cwd: "/some/dir".to_string(),
            launch: None,
            inherit_agent: true,
            title: Some("child".to_string()),
            cols: 80,
            rows: 24,
            intent_key: Some("spawn-copy".to_string()),
            confirm_yolo: false,
            github_checkout: None,
            key_lives_with_session: false,
            request_fingerprint: None,
        };
        let expected = serde_json::json!({
            "type": "create_session",
            "req_id": 4,
            "cwd": "/some/dir",
            "launch": null,
            "inherit_agent": true,
            "title": "child",
            "cols": 80,
            "rows": 24,
            "intent_key": "spawn-copy",
            "github_checkout": null,
        });
        assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
        assert_eq!(serde_json::from_value::<ControlMsg>(expected).unwrap(), msg);
    }

    /// The both-modes request EXISTS on the wire and decodes cleanly — it
    /// is refused by the supervisor's create handler, not by the codec
    /// (see `ControlMsg::CreateSession`'s own docs for why the exclusivity
    /// is a handler rule with a message rather than a type that cannot
    /// express the request).
    ///
    /// Worth pinning precisely because it is easy to "fix" in the wrong
    /// place: a decoder that rejected this shape would move the refusal
    /// from a correlated `InvalidRequest` a client can display into a
    /// decode error that tears down the whole connection, taking every
    /// unrelated session on it along. "Both" here is a launch together
    /// with `inherit_agent`; "neither" is a create with no launch and no
    /// inheritance. Both are handler refusals; the inherited-spawn golden
    /// above pins the explicit restricted form.
    #[farhelm_testtrace::test]
    fn a_create_naming_both_modes_or_neither_still_decodes_for_the_handler_to_refuse() {
        for (launch, inherit_agent) in [
            (Some(SessionLaunch::plain_command("agent")), true),
            (None, false),
        ] {
            let msg = ControlMsg::CreateSession {
                bulk_replace: None,
                agent_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id: 3,
                inherit_agent,
                cwd: "/some/dir".to_string(),
                launch,
                title: None,
                cols: 80,
                rows: 24,
                intent_key: None,
                confirm_yolo: false,
                github_checkout: None,
                key_lives_with_session: false,
                request_fingerprint: None,
            };
            let json = serde_json::to_value(&msg).unwrap();
            let decoded: ControlMsg = serde_json::from_value(json)
                .expect("an ambiguous create is a request to REFUSE, not a frame to reject");
            assert_eq!(decoded, msg);
        }
    }

    /// The additive-decode half of `CreateSession`'s contract: a create
    /// carrying only its long-standing required keys and a launch (no
    /// `intent_key`, `inherit_agent`, `confirm_yolo`, or `github_checkout`)
    /// still decodes, with each later field at its "not asked for" default.
    /// This is intra-version additive discipline, not a claim about
    /// interoperating with an older protocol, which the handshake refuses;
    /// what it protects is a raw API caller that never learned the
    /// optional fields exist getting no idempotency, no inheritance, and
    /// no checkout rather than a decode failure.
    #[farhelm_testtrace::test]
    fn minimal_create_session_json_decodes_with_defaulted_optional_fields() {
        let minimal = serde_json::json!({
            "type": "create_session",
            "req_id": 2,
            "cwd": "/some/dir",
            "launch": {
                "kind": "command",
                "command": "some-agent",
                "yolo": false,
                "agent": null,
                "resume": null,
            },
            "title": null,
            "cols": 80,
            "rows": 24,
        });
        let decoded: ControlMsg = serde_json::from_value(minimal).unwrap();
        let ControlMsg::CreateSession {
            bulk_replace: None,
            agent_replace: None,
            prompt: None,
            named_start: None,
            goal_consent: None,
            launch,
            intent_key,
            inherit_agent,
            confirm_yolo,
            github_checkout,
            ..
        } = decoded
        else {
            panic!("expected ControlMsg::CreateSession, got {decoded:?}");
        };
        assert_eq!(intent_key, None);
        assert!(!inherit_agent && !confirm_yolo);
        assert_eq!(github_checkout, None);
        assert_eq!(launch, Some(SessionLaunch::plain_command("some-agent")));
    }

    /// A protocol resume has no resume command. The wire and approval tests
    /// need the same kind of launch the user can actually resume.
    pub(super) fn goal_launch() -> SessionLaunch {
        SessionLaunch::Agent {
            selection: serde_json::from_str(
                r#"{"harness":"codex-direct","model":null,"effort":null,"permissions":"guarded"}"#,
            )
            .unwrap(),
            start: ["codex", "--no-daemon", "app-server", "--listen", "stdio://"]
                .map(String::from)
                .into(),
            resume: None,
            custom_reporting: None,
        }
    }

    /// A willingness to stop work doesn't authorize ending an unknown run.
    /// Keep both the refusal and the answer typed across the wire, even
    /// when two different failures have identical display text.
    #[farhelm_testtrace::test]
    fn replace_keeps_the_target_and_separate_unknown_consent() {
        let request = ControlMsg::ReplaceAgent {
            req_id: 17,
            request: Box::new(ReplaceAgentRequest {
                session_id: "s".into(),
                expected_generation: 9,
                expected_agent_instance: Some("second".into()),
                expected_launch: goal_launch(),
                launch: None,
                named_start: None,
                goal_consent: None,
                prompt: None,
                synthetic_prompt: false,
                title: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                consent: ReplaceConsent::Always,
                allow_unknown: false,
                failed_run: Some(FailedRun::Unknown),
                approved_cwd: None,
                source: ReplaceSource::App,
            }),
        };
        let mut wire = serde_json::to_value(&request).unwrap();
        assert_eq!(wire["type"], "replace_agent");
        assert_eq!(wire["request"]["consent"], "always");
        assert_eq!(wire["request"]["allow_unknown"], false);
        assert_eq!(wire["request"]["expected_agent_instance"], "second");
        assert_eq!(wire["request"]["expected_generation"], 9);
        assert_eq!(
            serde_json::from_value::<ControlMsg>(wire.clone()).unwrap(),
            request
        );
        assert_eq!(request.request_req_id(), Some(17));
        assert_eq!(request.reply_req_id(), None);
        wire["request"]
            .as_object_mut()
            .unwrap()
            .remove("allow_unknown");
        assert!(serde_json::from_value::<ControlMsg>(wire).is_err());

        for outcome in [
            ReplaceOutcome::Refused {
                kind: ErrorKind::Conflict,
                message: "failed".into(),
                needs_unknown_consent: true,
            },
            ReplaceOutcome::StopUnclear {
                message: "failed".into(),
            },
            ReplaceOutcome::Stopped {
                message: "failed".into(),
                deleted: false,
                restart_offered: true,
            },
            ReplaceOutcome::Restored {
                message: "failed".into(),
                restart_offered: false,
            },
            ReplaceOutcome::NotRestored {
                message: "failed".into(),
                deleted: true,
            },
            ReplaceOutcome::Unclear {
                message: "failed".into(),
                deleted: false,
            },
            ReplaceOutcome::RunningUnsaved {
                message: "failed".into(),
            },
            ReplaceOutcome::TaskFailed {
                message: "failed".into(),
            },
        ] {
            let reply = ControlMsg::AgentReplaced {
                req_id: 17,
                outcome,
            };
            let wire = serde_json::to_value(&reply).unwrap();
            assert_eq!(serde_json::from_value::<ControlMsg>(wire).unwrap(), reply);
            assert_eq!(reply.request_req_id(), None);
            assert_eq!(reply.reply_req_id(), Some(17));
        }
    }

    /// A post-launch failure is still a success with the new listing.
    /// An old cached row lacks an agent ID, so its first replacement
    /// must be distinguishable even when the launch settings are identical.
    #[farhelm_testtrace::test]
    fn replace_returns_the_new_agent_with_a_notice() {
        let mut session: SessionInfo = serde_json::from_value(serde_json::json!({
            "id": "s", "title":"demo", "cwd":"/workspace/project", "invocation":"agent",
            "launch": SessionLaunch::plain_command("agent")
        }))
        .unwrap();
        assert_eq!(session.agent_instance, None);
        session.agent_instance = Some("replacement".into());
        let reply = ControlMsg::AgentReplaced {
            req_id: 17,
            outcome: ReplaceOutcome::Started {
                session: Box::new(session),
                notice: Some("cleanup pending".into()),
            },
        };
        let wire = serde_json::to_value(&reply).unwrap();
        assert_eq!(wire["type"], "agent_replaced");
        assert_eq!(wire["outcome"]["result"], "started");
        assert_eq!(wire["outcome"]["session"]["agent_instance"], "replacement");
        assert_eq!(serde_json::from_value::<ControlMsg>(wire).unwrap(), reply);
    }

    /// An inspection is a read, not a restart. Route its answer only as a
    /// reply and keep the whole observation on the subsequent mutation.
    /// Losing even the fingerprint would let one active goal stand in for another.
    #[farhelm_testtrace::test]
    fn resume_goal_inspection_roundtrips() {
        assert!(!LaunchHarness::Codex.requires_goal_inspection());
        assert!(LaunchHarness::CodexDirect.requires_goal_inspection());
        let request = ControlMsg::InspectResumeGoal {
            req_id: 42,
            session_id: Some("s1".into()),
            cwd: None,
            named_start: None,
            with: Some(goal_launch()),
            use_authorized_launch: true,
        };
        let roundtrip = |msg: &ControlMsg| {
            let mut wire = Vec::new();
            Frame::control(msg).encode(&mut wire).unwrap();
            let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(used, wire.len());
            assert_eq!(
                &serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                msg
            );
        };
        roundtrip(&request);
        assert_eq!(request.request_req_id(), Some(42));
        assert_eq!(request.reply_req_id(), None);
        for (goal, asks) in [
            (ResumeGoal::Inactive, false),
            (ResumeGoal::Active([17; 32]), true),
            (ResumeGoal::Unknown, true),
        ] {
            assert_eq!(goal.requires_consent(), asks);
            let inspection = ResumeGoalConsent {
                thread_id: "thread".into(),
                goal,
                launch: goal_launch(),
                expected_launch: Some(goal_launch()),
            };
            let reply = ControlMsg::ResumeGoalInspected {
                req_id: 42,
                inspection: inspection.clone(),
            };
            roundtrip(&reply);
            assert_eq!(reply.request_req_id(), None);
            assert_eq!(reply.reply_req_id(), Some(42));
            roundtrip(&ControlMsg::RestartSession {
                expected_agent_instance: None,
                req_id: 43,
                session_id: "s1".into(),
                bulk: false,
                extra_instructions: None,
                setup_persistent_hooks: PersistentHookOptIns::default(),
                named_start: None,
                stop_if_running: false,
                with: None,
                expected_launch: None,
                goal_consent: Some(inspection),
            });
        }
    }

    /// `RestartSession`/`SessionRestarted` round-tripped through the real
    /// encode/decode path, matching `stop_and_delete_roundtrip_through_frames`'s
    /// treatment of the M2 additions — this is what would catch a drift
    /// between the codec's framing and serde's JSON shape for the restart
    /// vocabulary PLAN_M3.md item 9 needs (the create/error vocabulary
    /// above is exercised at the JSON layer only, like `Attach`'s golden
    /// test, since those are simpler unnested shapes).
    ///
    /// This test's only job is proving the codec/serde frame path itself
    /// does not drift; the JSON shape is pinned by
    /// `restart_session_json_shape_is_pinned`.
    #[farhelm_testtrace::test]
    fn restart_session_roundtrips_through_frames() {
        let msg = ControlMsg::RestartSession {
            expected_agent_instance: Some("second".into()),
            bulk: false,
            extra_instructions: None,
            setup_persistent_hooks: PersistentHookOptIns {
                grok: true,
                antigravity: false,
            },
            named_start: None,
            goal_consent: None,
            req_id: 42,
            session_id: "s1".to_string(),
            stop_if_running: true,
            with: None,
            expected_launch: None,
        };
        let mut wire = Vec::new();
        Frame::control(&msg).encode(&mut wire).unwrap();
        let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
        assert_eq!(used, wire.len());
        assert_eq!(
            serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
            msg
        );

        let reply = ControlMsg::SessionRestarted {
            req_id: 42,
            session: SessionInfo {
                agent_instance: Some("second".into()),
                tracking_skip: None,
                persistent_hook_setup: PersistentHookSetup::Failed {
                    reason: "cannot write the hook file".into(),
                },
                terminal_missing: false,
                unsaved_conversation: None,
                launch_order: Default::default(),
                screen_yolo: false,
                permission_summary: None,
                claude_trust_prompt: false,
                unknown_authoritative: false,
                workspace_trust_prompt: false,
                restart_settling: false,
                has_background_work: false,
                background_work_unknown: false,
                agent_kind: crate::AgentKind::Generic,
                id: "s1".to_string(),
                title: "demo".to_string(),
                created_at: 1_700_000_000,
                last_activity_at: 1_700_000_000,
                last_work_started_at: 0,
                creation_seq: None,
                cwd: "/tmp".to_string(),
                canonical_cwd: None,
                invocation: "claude".to_string(),
                launch: SessionLaunch::plain_command("claude"),
                status: SessionStatus::Running,
                annotation: None,
                restart_offer: RestartOffer::Resume,
                tabs: Vec::new(),
                github_repo: None,
                working_copy: None,
                notifications: Vec::new(),
            },
        };
        let mut wire = Vec::new();
        Frame::control(&reply).encode(&mut wire).unwrap();
        let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
        assert_eq!(used, wire.len());
        assert_eq!(
            serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
            reply
        );
    }

    /// Typed prompt requests must remain distinct from their acknowledgments:
    /// echoed requests cannot settle a pending delivery, and prompt whitespace
    /// must survive both JSON and the real frame codec unchanged.
    #[farhelm_testtrace::test]
    fn prompt_delivery_wire_shapes_and_directions_are_pinned() {
        let cases = [
            (
                ControlMsg::PromptTargetInfo {
                    req_id: 8,
                    session_id: "s1".into(),
                },
                serde_json::json!({"type":"prompt_target_info","req_id":8,"session_id":"s1"}),
                true,
            ),
            (
                ControlMsg::PromptSession {
                    expected_agent_instance: None,
                    req_id: 8,
                    session_id: "s1".into(),
                    prompt: "first\n\tlast".into(),
                },
                serde_json::json!({"type":"prompt_session","req_id":8,"session_id":"s1","prompt":"first\n\tlast"}),
                true,
            ),
            (
                ControlMsg::SessionPrompted { req_id: 8 },
                serde_json::json!({"type":"session_prompted","req_id":8}),
                false,
            ),
        ];
        for (message, golden, request) in cases {
            assert_eq!(serde_json::to_value(&message).unwrap(), golden);
            assert_eq!(
                serde_json::from_value::<ControlMsg>(golden).unwrap(),
                message
            );
            assert_eq!(message.request_req_id(), request.then_some(8));
            assert_eq!(message.reply_req_id(), (!request).then_some(8));
            let mut wire = Vec::new();
            Frame::control(&message).encode(&mut wire).unwrap();
            let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(used, wire.len());
            assert_eq!(
                serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                message
            );
        }
    }

    /// Approval metadata is a separate reply, not a new broad SessionInfo
    /// field. Its attachment notice is required even when false, and its
    /// session facts retain the existing full SessionInfo wire vocabulary.
    #[farhelm_testtrace::test]
    fn prompt_target_reply_json_shape_is_pinned() {
        let golden = serde_json::json!({
            "type": "prompt_target", "req_id": 8, "attached": false,
            "session": {
                "id": "s1", "title": "demo",
                "created_at": 1_700_000_000, "last_activity_at": 1_700_000_000,
                "last_work_started_at": 0, "creation_seq": null,
                "cwd": "/tmp", "invocation": "claude", "status": {"state": "running"},
                "annotation": null, "restart_offer": "resume", "tabs": [],
                "github_repo": null, "working_copy": null,
                "launch": {"kind":"command","command":"claude","yolo":false,"agent":null,"resume":null},
                "agent_kind": "generic"
            }
        });
        let message: ControlMsg = serde_json::from_value(golden.clone()).unwrap();
        assert_eq!(serde_json::to_value(&message).unwrap(), golden);
        assert_eq!(message.reply_req_id(), Some(8));
        assert_eq!(message.request_req_id(), None);
        assert_eq!(message.variant_name(), "PromptTarget");
    }

    /// Golden JSON for `RestartSession`, pinned the same way as
    /// `stop_and_delete_json_shapes_are_pinned`: a serde attribute change
    /// here would compile and round-trip cleanly while quietly producing
    /// bytes an unmodified peer cannot parse. `stop_if_running: true` is
    /// used here specifically (its OTHER value, absence-defaults-false, is
    /// its own separate pin below, since that direction is the safety
    /// property that actually matters).
    #[farhelm_testtrace::test]
    fn restart_session_json_shape_is_pinned() {
        let msg = ControlMsg::RestartSession {
            expected_agent_instance: None,
            bulk: false,
            extra_instructions: None,
            setup_persistent_hooks: Default::default(),
            named_start: None,
            goal_consent: None,
            req_id: 7,
            session_id: "s1".to_string(),
            stop_if_running: true,
            with: None,
            expected_launch: None,
        };
        assert_eq!(
            serde_json::to_value(&msg).unwrap(),
            serde_json::json!({
                "type": "restart_session",
                "req_id": 7,
                "session_id": "s1",
                "stop_if_running": true,
            })
        );
    }

    /// The safety-critical direction of `stop_if_running`'s default
    /// (PLAN_M3 review batch item 1): JSON with no `stop_if_running` key
    /// at all — an old-shaped or hand-crafted request — must decode to
    /// `false`, never `true`. Getting this backwards would mean an old or
    /// naive client's restart request kills a live agent's process tree
    /// with no consent ever expressed, which is exactly the authorization
    /// bug this field exists to prevent.
    #[farhelm_testtrace::test]
    fn restart_session_stop_if_running_defaults_false_when_absent() {
        let old_shape = serde_json::json!({
            "type": "restart_session",
            "req_id": 1,
            "session_id": "s1",
        });
        let decoded: ControlMsg = serde_json::from_value(old_shape).unwrap();
        let ControlMsg::RestartSession {
            expected_agent_instance: None,
            named_start: None,
            goal_consent: None,
            stop_if_running,
            ..
        } = decoded
        else {
            panic!("expected ControlMsg::RestartSession, got {decoded:?}");
        };
        assert!(
            !stop_if_running,
            "an absent consent flag must never be read as consent"
        );
    }

    /// Restart-with's replacement launch is omitted from a plain restart
    /// and decodes absent as `None` (a plain Restart, never a relaunch with
    /// some default), and a supplied one survives serde unchanged under
    /// the `with` key.
    #[farhelm_testtrace::test]
    fn restart_session_with_launch_roundtrips_and_absence_defaults() {
        let absent = serde_json::json!({
            "type": "restart_session",
            "req_id": 1,
            "session_id": "s1"
        });
        let decoded: ControlMsg = serde_json::from_value(absent).unwrap();
        let ControlMsg::RestartSession { with, .. } = decoded else {
            panic!("expected restart request");
        };
        assert!(with.is_none());

        let msg = ControlMsg::RestartSession {
            expected_agent_instance: None,
            bulk: false,
            extra_instructions: None,
            setup_persistent_hooks: Default::default(),
            named_start: None,
            goal_consent: None,
            req_id: 2,
            session_id: "s1".into(),
            stop_if_running: false,
            with: Some(SessionLaunch::Command(CommandLaunch {
                custom_agent: None,
                command: "claude --dangerously-skip-permissions {farhelm_args}".into(),
                yolo: true,
                agent: Some(LaunchHarness::Claude),
                resume: None,
            })),
            expected_launch: None,
        };
        let json = serde_json::to_value(&msg).unwrap();
        assert_eq!(json["with"]["kind"], "command");
        let roundtripped: ControlMsg = serde_json::from_value(json).unwrap();
        assert_eq!(roundtripped, msg);
    }

    /// Golden JSON for `SessionRestarted`'s FULL outer shape, including its
    /// nested `session` object (PLAN_M3 review batch item 6): a bare
    /// round-trip test, like `restart_session_roundtrips_through_frames`
    /// above, would still pass under a coordinated drift where BOTH the
    /// encode and decode sides of a field rename happen to agree with each
    /// other but not with an unmodified peer — the same reasoning
    /// `control_json_shape_is_pinned` and `error_kind_json_shape_is_pinned`
    /// document for why round-trips alone are not enough.
    #[farhelm_testtrace::test]
    fn session_restarted_json_shape_is_pinned() {
        let msg = ControlMsg::SessionRestarted {
            req_id: 8,
            session: SessionInfo {
                agent_instance: None,
                tracking_skip: None,
                persistent_hook_setup: Default::default(),
                terminal_missing: false,
                unsaved_conversation: None,
                launch_order: Default::default(),
                screen_yolo: false,
                permission_summary: None,
                claude_trust_prompt: false,
                unknown_authoritative: false,
                workspace_trust_prompt: false,
                restart_settling: false,
                has_background_work: false,
                background_work_unknown: false,
                agent_kind: crate::AgentKind::Generic,
                id: "s1".to_string(),
                title: "demo".to_string(),
                created_at: 1_700_000_000,
                last_activity_at: 1_700_000_000,
                last_work_started_at: 0,
                creation_seq: None,
                cwd: "/tmp".to_string(),
                canonical_cwd: None,
                invocation: "claude".to_string(),
                launch: SessionLaunch::plain_command("claude"),
                status: SessionStatus::Running,
                annotation: None,
                restart_offer: RestartOffer::Resume,
                tabs: Vec::new(),
                github_repo: None,
                working_copy: None,
                notifications: Vec::new(),
            },
        };
        assert_eq!(
            serde_json::to_value(&msg).unwrap(),
            serde_json::json!({
                "type": "session_restarted",
                "req_id": 8,
                "session": {
                    "id": "s1",
                    "title": "demo",
                    "created_at": 1_700_000_000,
                    "last_activity_at": 1_700_000_000,
                    "last_work_started_at": 0,
                    "creation_seq": null,
                    "cwd": "/tmp",
                    "invocation": "claude",
                    "status": { "state": "running" },
                    "annotation": null,
                    "restart_offer": "resume",
                    "tabs": [],
                    "github_repo": null,
                    "working_copy": null,
                    "launch": {
                        "kind": "command",
                        "command": "claude",
                        "yolo": false,
                        "agent": null,
                        "resume": null,
                    },
                    "agent_kind": "generic",
                },
            })
        );
    }

    /// Version 5's additive rule for FIELDS (see `PROTOCOL_VERSION`'s
    /// docs): the future-extra-field tolerance direction, mirroring
    /// `pause_and_resume_with_future_extra_fields_decode_through_parse_control`.
    /// `RestartSession` is the representative message here because it is
    /// the one new REQUEST-shaped variant this PR adds (`CreateSession`'s
    /// tolerance is already covered above by its own pair of tests). The
    /// reverse direction (today's bytes under a future decoder with
    /// defaults) is NOT a separate test here (PLAN_M3 review batch item
    /// 9): its only independent claim would be that a hand-rolled shadow
    /// struct's own `#[serde(default)]` works, which is serde's own
    /// well-tested behavior, not this crate's.
    #[farhelm_testtrace::test]
    fn restart_session_with_future_extra_field_decodes_through_parse_control() {
        let frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: br#"{"type":"restart_session","req_id":9,"session_id":"s1","stop_if_running":false,"priority":"high"}"#
                .to_vec(),
        };
        let msg = crate::io::parse_control(&frame)
            .expect("a known tag with an unknown extra field must decode, not error");
        assert_eq!(
            msg,
            ControlMsg::RestartSession {
                expected_agent_instance: None,
                bulk: false,
                extra_instructions: None,
                setup_persistent_hooks: Default::default(),
                named_start: None,
                goal_consent: None,
                req_id: 9,
                session_id: "s1".to_string(),
                stop_if_running: false,
                with: None,
                expected_launch: None,
            }
        );
    }

    /// PLAN_M5.md item 1's complete M5 wire vocabulary — `ReplayComplete`,
    /// `RenameSession`, `SessionRenamed` — golden-pinned the same way the
    /// M4 tab-lifecycle and upload families are below: a serde attribute
    /// drift on any one of them would compile and round-trip cleanly
    /// while quietly producing bytes an unmodified peer cannot parse. A
    /// (message, expected JSON) table rather than three separately-named
    /// locals, matching every other multi-variant golden test in this
    /// file. `SessionRenamed`'s nested `session` gets the same
    /// full-shape treatment `session_restarted_json_shape_is_pinned`
    /// gives its own nested `SessionInfo`, for the identical reason: a
    /// bare round-trip could hide a coordinated encode/decode drift that
    /// still agrees with itself but not with an unmodified peer.
    ///
    /// Each row is pinned in BOTH directions against the golden value
    /// itself — encode must produce it, and `parse_control` must decode
    /// it (the literal golden bytes, not a re-serialization) back to the
    /// original message — plus one pass through the real frame
    /// encode/decode path, so a drift between the codec's framing and
    /// serde's JSON shape cannot hide behind a value-level assertion.
    /// One test rather than a golden/roundtrip pair: the earlier split
    /// duplicated the three-variant fixture table and its "decode"
    /// direction only round-tripped bytes it had itself just produced,
    /// which proves self-agreement, not agreement with the pinned shape.
    #[farhelm_testtrace::test]
    fn replay_complete_and_rename_json_shapes_are_pinned() {
        for (msg, expected) in [
            (
                ControlMsg::ReplayComplete { channel: 4 },
                serde_json::json!({
                    "type": "replay_complete",
                    "channel": 4,
                }),
            ),
            (
                ControlMsg::RenameSession {
                    req_id: 50,
                    session_id: "s1".to_string(),
                    title: "renamed title".to_string(),
                    expected_title: None,
                },
                serde_json::json!({
                    "type": "rename_session",
                    "req_id": 50,
                    "session_id": "s1",
                    "expected_title": null,
                    "title": "renamed title",
                }),
            ),
            (
                ControlMsg::SessionRenamed {
                    req_id: 50,
                    session: SessionInfo {
                        agent_instance: None,
                        tracking_skip: None,
                        persistent_hook_setup: Default::default(),
                        terminal_missing: false,
                        unsaved_conversation: None,
                        launch_order: Default::default(),
                        screen_yolo: false,
                        permission_summary: None,
                        claude_trust_prompt: false,
                        unknown_authoritative: false,
                        workspace_trust_prompt: false,
                        restart_settling: false,
                        has_background_work: false,
                        background_work_unknown: false,
                        agent_kind: crate::AgentKind::Generic,
                        id: "s1".to_string(),
                        title: "renamed title".to_string(),
                        created_at: 1_700_000_000,
                        last_activity_at: 1_700_000_000,
                        last_work_started_at: 0,
                        creation_seq: None,
                        cwd: "/tmp".to_string(),
                        canonical_cwd: None,
                        invocation: "claude".to_string(),
                        launch: SessionLaunch::plain_command("claude"),
                        status: SessionStatus::Running,
                        annotation: None,
                        restart_offer: RestartOffer::Resume,
                        tabs: Vec::new(),
                        github_repo: None,
                        working_copy: None,
                        notifications: Vec::new(),
                    },
                },
                serde_json::json!({
                    "type": "session_renamed",
                    "req_id": 50,
                    "session": {
                        "id": "s1",
                        "title": "renamed title",
                        "created_at": 1_700_000_000,
                        "last_activity_at": 1_700_000_000,
                        "last_work_started_at": 0,
                        "creation_seq": null,
                        "cwd": "/tmp",
                        "invocation": "claude",
                        "status": { "state": "running" },
                        "annotation": null,
                        "restart_offer": "resume",
                        "tabs": [],
                        "github_repo": null,
                        "working_copy": null,
                        "launch": {
                            "kind": "command",
                            "command": "claude",
                            "yolo": false,
                            "agent": null,
                            "resume": null,
                        },
                        "agent_kind": "generic",
                    },
                }),
            ),
        ] {
            // Encode direction: the golden value, not just a round trip.
            assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
            // Decode direction: the LITERAL golden bytes back through the
            // real control-frame parser — a re-serialization here would
            // only prove self-agreement.
            let golden_frame = Frame {
                kind: FrameKind::Control,
                channel: 0,
                body: expected.to_string().into_bytes(),
            };
            assert_eq!(crate::io::parse_control(&golden_frame).unwrap(), msg);
            // And once through the real frame codec, where a framing
            // drift would hide from both value-level assertions above.
            let mut wire = Vec::new();
            Frame::control(&msg).encode(&mut wire).unwrap();
            let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(used, wire.len());
            assert_eq!(
                serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                msg
            );
        }
    }

    /// Version 7's additive rule for FIELDS (see `PROTOCOL_VERSION`'s
    /// docs), future-sender → current-decoder half, applied to the one
    /// new REQUEST-shaped M5 variant — mirroring
    /// `restart_session_with_future_extra_field_decodes_through_parse_control`'s
    /// treatment of version 5's own new request. One representative
    /// variant rather than all three, deliberately: every `ControlMsg`
    /// variant shares one `serde(tag = "type")` enum with no
    /// `deny_unknown_fields` anywhere, so unknown-field tolerance is a
    /// property of the enum's derive, not of any single variant — the
    /// generic mechanism is what this pins, on the variant whose decode
    /// path (a request a supervisor must not reject) carries the
    /// highest cost of getting it wrong. The golden test above already
    /// decodes all three variants' exact shapes through the same
    /// parser.
    #[farhelm_testtrace::test]
    fn rename_session_with_future_extra_field_decodes_through_parse_control() {
        let frame = Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: br#"{"type":"rename_session","req_id":2,"session_id":"s1","title":"new title","priority":"high"}"#
                .to_vec(),
        };
        let msg = crate::io::parse_control(&frame)
            .expect("a known tag with an unknown extra field must decode, not error");
        assert_eq!(
            msg,
            ControlMsg::RenameSession {
                req_id: 2,
                session_id: "s1".to_string(),
                title: "new title".to_string(),
                expected_title: None,
            }
        );
    }

    /// Version 15 rejects every profile-catalog control tag removed from the
    /// supervisor wire.
    ///
    /// This matters because accepting one as an ignored request would leave
    /// an old caller waiting forever instead of failing at the protocol
    /// boundary.
    #[farhelm_testtrace::test]
    fn removed_profile_control_tags_fail_decode() {
        for tag in [
            "list_profiles",
            "profile_list",
            "create_profile",
            "profile_created",
            "update_profile",
            "profile_updated",
            "delete_profile",
            "profile_deleted",
        ] {
            serde_json::from_value::<ControlMsg>(serde_json::json!({
                "type": tag,
                "req_id": 1,
            }))
            .expect_err("a removed profile-catalog tag must fail decoding");
        }
    }

    /// `OpenTab`/`TabOpened` and `CloseTab`/`TabClosed` are PLAN_M4.md item
    /// 1's tab-lifecycle wire additions, golden-pinned the same way
    /// `stop_and_delete_json_shapes_are_pinned` pins the M2 session-
    /// lifecycle pair: a serde attribute drift here would compile and
    /// round-trip clean while quietly producing bytes an unmodified peer
    /// cannot parse. A (message, expected JSON) table rather than four
    /// separately-named locals, since each is the identical
    /// construct-then-assert shape.
    #[farhelm_testtrace::test]
    fn tab_open_and_close_json_shapes_are_pinned() {
        for (msg, expected) in [
            (
                ControlMsg::OpenTab {
                    req_id: 20,
                    session_id: "s1".to_string(),
                },
                serde_json::json!({
                    "type": "open_tab",
                    "req_id": 20,
                    "session_id": "s1",
                }),
            ),
            (
                ControlMsg::TabOpened {
                    req_id: 20,
                    tab: TabInfo {
                        id: "t1".to_string(),
                        number: None,
                    },
                },
                serde_json::json!({
                    "type": "tab_opened",
                    "req_id": 20,
                    "tab": { "id": "t1" },
                }),
            ),
            (
                ControlMsg::CloseTab {
                    req_id: 21,
                    session_id: "s1".to_string(),
                    tab_id: "t1".to_string(),
                },
                serde_json::json!({
                    "type": "close_tab",
                    "req_id": 21,
                    "session_id": "s1",
                    "tab_id": "t1",
                }),
            ),
            (
                ControlMsg::TabClosed { req_id: 21 },
                serde_json::json!({
                    "type": "tab_closed",
                    "req_id": 21,
                }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
        }
    }

    /// Round-trip every tab-lifecycle variant through the real
    /// encode/decode path (not just `serde_json::to_value`), matching how
    /// `stop_and_delete_roundtrip_through_frames` exercises the M2
    /// session-lifecycle pair — this is what would catch a drift between
    /// the codec's framing and serde's JSON shape, which the pure-JSON
    /// test just above cannot see.
    #[farhelm_testtrace::test]
    fn tab_open_and_close_roundtrip_through_frames() {
        for msg in [
            ControlMsg::OpenTab {
                req_id: 1,
                session_id: "s1".to_string(),
            },
            ControlMsg::TabOpened {
                req_id: 1,
                tab: TabInfo {
                    id: "t1".to_string(),
                    number: None,
                },
            },
            ControlMsg::CloseTab {
                req_id: 2,
                session_id: "s1".to_string(),
                tab_id: "t1".to_string(),
            },
            ControlMsg::TabClosed { req_id: 2 },
        ] {
            let mut wire = Vec::new();
            Frame::control(&msg).encode(&mut wire).unwrap();
            let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(used, wire.len());
            assert_eq!(
                serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                msg
            );
        }
    }

    /// The full attachment-upload control vocabulary (PLAN_M4.md items 1
    /// and 4), golden-pinned the same way the tab-lifecycle pair above
    /// is: every variant's exact JSON shape, since a serde attribute
    /// drift on any one of them would compile and round-trip cleanly
    /// while quietly producing bytes an unmodified peer cannot parse. A
    /// (message, expected JSON) table rather than seven separately-named
    /// locals, since each is the identical construct-then-assert shape.
    /// `UploadAborted`'s `reason` uses [`UPLOAD_ABORT_REASON_STALLED`]
    /// itself rather than a hand-typed string, but the expected JSON below
    /// still spells the string out literally (mirroring
    /// `stall_detach_reason_json_shape_is_pinned`'s treatment of
    /// `DETACH_REASON_STALLED`) so an accidental edit to the constant
    /// fails this test instead of silently changing what ships.
    #[farhelm_testtrace::test]
    fn upload_control_json_shapes_are_pinned() {
        for (msg, expected) in [
            (
                ControlMsg::BeginUpload {
                    req_id: 30,
                    session_id: "s1".to_string(),
                    channel: 5,
                    filename: "screenshot.png".to_string(),
                    size: 12345,
                },
                serde_json::json!({
                    "type": "begin_upload",
                    "req_id": 30,
                    "session_id": "s1",
                    "channel": 5,
                    "filename": "screenshot.png",
                    "size": 12345,
                }),
            ),
            (
                ControlMsg::UploadStarted {
                    req_id: 30,
                    channel: 5,
                },
                serde_json::json!({
                    "type": "upload_started",
                    "req_id": 30,
                    "channel": 5,
                }),
            ),
            (
                ControlMsg::UploadAck {
                    channel: 5,
                    received: 4096,
                },
                serde_json::json!({
                    "type": "upload_ack",
                    "channel": 5,
                    "received": 4096,
                }),
            ),
            (
                ControlMsg::CommitUpload {
                    req_id: 31,
                    channel: 5,
                },
                serde_json::json!({
                    "type": "commit_upload",
                    "req_id": 31,
                    "channel": 5,
                }),
            ),
            (
                ControlMsg::UploadCommitted {
                    req_id: 31,
                    path: "/data/sessions/s1/attachments/screenshot.png".to_string(),
                },
                serde_json::json!({
                    "type": "upload_committed",
                    "req_id": 31,
                    "path": "/data/sessions/s1/attachments/screenshot.png",
                }),
            ),
            (
                ControlMsg::AbortUpload { channel: 5 },
                serde_json::json!({
                    "type": "abort_upload",
                    "channel": 5,
                }),
            ),
            (
                ControlMsg::UploadAborted {
                    channel: 5,
                    reason: UPLOAD_ABORT_REASON_STALLED.to_string(),
                },
                serde_json::json!({
                    "type": "upload_aborted",
                    "channel": 5,
                    "reason": "transfer stopped making progress (stalled)",
                }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&msg).unwrap(), expected);
        }
    }

    /// Round-trip every upload variant through the real encode/decode
    /// path, matching `tab_open_and_close_roundtrip_through_frames`'s
    /// treatment of the tab-lifecycle pair — the deserialize-direction
    /// half of the golden test above.
    #[farhelm_testtrace::test]
    fn upload_control_roundtrip_through_frames() {
        for msg in [
            ControlMsg::BeginUpload {
                req_id: 1,
                session_id: "s1".to_string(),
                channel: 1,
                filename: "a.txt".to_string(),
                size: 10,
            },
            ControlMsg::UploadStarted {
                req_id: 1,
                channel: 1,
            },
            ControlMsg::UploadAck {
                channel: 1,
                received: 5,
            },
            ControlMsg::CommitUpload {
                req_id: 2,
                channel: 1,
            },
            ControlMsg::UploadCommitted {
                req_id: 2,
                path: "/tmp/a.txt".to_string(),
            },
            ControlMsg::AbortUpload { channel: 1 },
            ControlMsg::UploadAborted {
                channel: 1,
                reason: UPLOAD_ABORT_REASON_STALLED.to_string(),
            },
        ] {
            let mut wire = Vec::new();
            Frame::control(&msg).encode(&mut wire).unwrap();
            let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
            assert_eq!(used, wire.len());
            assert_eq!(
                serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
                msg
            );
        }
    }

    /// `BeginUpload::size` and `UploadAck::received` are `u64` specifically
    /// so PLAN_M4.md's "no size cap in v1" promise is not secretly bounded
    /// by a 32-bit wire representation. A value that only fits inside a
    /// `u64` — here, one past `u32::MAX` — golden-pinned and round-tripped
    /// through the real frame codec is what would catch an accidental
    /// narrowing (a serde attribute, or a change to either field's type)
    /// that silently truncated a multi-gigabyte upload's declared or
    /// acknowledged size.
    #[farhelm_testtrace::test]
    fn upload_size_and_received_survive_values_above_u32_max() {
        let big: u64 = u32::MAX as u64 + 1;

        let begin = ControlMsg::BeginUpload {
            req_id: 40,
            session_id: "s1".to_string(),
            channel: 7,
            filename: "huge.bin".to_string(),
            size: big,
        };
        assert_eq!(
            serde_json::to_value(&begin).unwrap()["size"],
            serde_json::json!(big)
        );
        let mut wire = Vec::new();
        Frame::control(&begin).encode(&mut wire).unwrap();
        let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
        assert_eq!(used, wire.len());
        let ControlMsg::BeginUpload { size, .. } =
            serde_json::from_slice::<ControlMsg>(&frame.body).unwrap()
        else {
            panic!("expected ControlMsg::BeginUpload");
        };
        assert_eq!(
            size, big,
            "size must survive the wire exactly, not truncate"
        );

        let ack = ControlMsg::UploadAck {
            channel: 7,
            received: big,
        };
        assert_eq!(
            serde_json::to_value(&ack).unwrap()["received"],
            serde_json::json!(big)
        );
        let mut wire = Vec::new();
        Frame::control(&ack).encode(&mut wire).unwrap();
        let (frame, used) = Frame::decode(&wire).unwrap().unwrap();
        assert_eq!(used, wire.len());
        let ControlMsg::UploadAck { received, .. } =
            serde_json::from_slice::<ControlMsg>(&frame.body).unwrap()
        else {
            panic!("expected ControlMsg::UploadAck");
        };
        assert_eq!(
            received, big,
            "received must survive the wire exactly, not truncate"
        );
    }

    /// PLAN_M4.md item 1's three upload constants, pinned the same way
    /// `PROTOCOL_VERSION` is above: `UPLOAD_CHUNK_BYTES` and
    /// `UPLOAD_WINDOW_BYTES` are wire-visible sizing decisions every
    /// sender's framing math depends on, and `UPLOAD_ABORT_REASON_STALLED`
    /// is matched verbatim by client UI and by both of its emitters (see
    /// the constant's own doc comment) — an accidental edit to any of the
    /// three must fail loudly here rather than drift silently. The
    /// headroom assertion is the const's own reason to exist: a chunk
    /// size too close to `MAX_FRAME_LEN` would leave no room for the
    /// frame header before an upload chunk alone could violate the
    /// bounded-frame rule. It compares entirely in `usize` and adds the
    /// 5-byte per-frame header (`kind` plus `channel`, the same
    /// accounting `frame_size_boundary_accepts_the_maximum_and_rejects_one_more`
    /// uses) rather than casting `UPLOAD_CHUNK_BYTES` down to `u32` and
    /// comparing bare byte counts — an earlier version of this test did
    /// the cast, which would silently truncate and pass for a chunk
    /// constant large enough to overflow `u32`, and omitted the header,
    /// which understates how much of a frame a chunk actually occupies.
    #[farhelm_testtrace::test]
    fn upload_consts_are_pinned() {
        assert_eq!(UPLOAD_CHUNK_BYTES, 32 * 1024);
        assert!(
            UPLOAD_CHUNK_BYTES + 5 < MAX_FRAME_LEN as usize / 2,
            "a chunk plus its frame header must leave real headroom below MAX_FRAME_LEN, not \
             just technically fit"
        );
        assert_eq!(UPLOAD_WINDOW_BYTES, 4 * 1024 * 1024);
        assert_eq!(
            UPLOAD_ABORT_REASON_STALLED,
            "transfer stopped making progress (stalled)"
        );
    }

    /// [`ControlMsg::reply_req_id`] is what every demultiplexer routes
    /// replies by, and getting its answer wrong has two failure modes that
    /// are both silent at the call site: a reply variant it forgot returns
    /// `None` and the caller waits forever, while a request variant it
    /// admitted lets a peer's echo of a request be delivered as that
    /// request's answer.
    ///
    /// Deliberately a handful of representative cases rather than a value
    /// of every variant. COMPLETENESS is not this test's job and cannot be:
    /// any fixture list here would be a second copy of the enum, kept in
    /// step by the same discipline it claims to enforce. The accessor's own
    /// match is exhaustive with no wildcard, so a new variant is a compile
    /// error at the classification site — the guarantee is structural, and
    /// what is left to assert is that the classification MEANS what the
    /// docs say: the three groups map to Some/None as intended, and a
    /// request is not merely absent from the reply list but actively
    /// answered `None` while carrying a `req_id` of its own.
    #[farhelm_testtrace::test]
    fn reply_req_id_is_some_for_exactly_the_reply_variants() {
        // Replies: the `req_id` comes back verbatim, including `Error`'s.
        assert_eq!(
            ControlMsg::SessionStopped {
                agent_instance: None,
                req_id: 7,
                notice: None
            }
            .reply_req_id(),
            Some(7)
        );
        assert_eq!(ControlMsg::TabClosed { req_id: 9 }.reply_req_id(), Some(9));
        assert_eq!(
            ControlMsg::UploadStarted {
                req_id: 11,
                channel: 1
            }
            .reply_req_id(),
            Some(11)
        );
        assert_eq!(
            ControlMsg::Error {
                req_id: 13,
                create_unaccepted: false,
                lasting_refusal: false,
                message: "boom".to_string(),
                kind: ErrorKind::Internal,
            }
            .reply_req_id(),
            Some(13)
        );

        // Requests carry a `req_id` too, and must still answer `None` — a
        // peer echoing one back must never complete the pending request it
        // names.
        for echoed in [
            ControlMsg::StopSession {
                expected_agent: AgentTarget::Exact(None),
                req_id: 7,
                failed_run: None,
                session_id: "s1".to_string(),
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
            ControlMsg::CommitUpload {
                req_id: 11,
                channel: 1,
            },
            ControlMsg::RenameSession {
                req_id: 10,
                session_id: "s1".to_string(),
                title: "renamed".to_string(),
                expected_title: None,
            },
        ] {
            assert_eq!(
                echoed.reply_req_id(),
                None,
                "a request echoed back must never be routed as a reply: {echoed:?}"
            );
        }

        // Unsolicited, channel-correlated events have no request to answer.
        assert_eq!(ControlMsg::Detach { channel: 1 }.reply_req_id(), None);
        assert_eq!(
            ControlMsg::UploadAck {
                channel: 1,
                received: 3
            }
            .reply_req_id(),
            None
        );
        assert_eq!(ControlMsg::hello("supervisor").reply_req_id(), None);
    }

    /// The version-13 relay pair must sit in the RIGHT arms of both
    /// accessors, because a misplacement in either direction is silent, and
    /// for one reason this pair has on its own: it is the first shape that travels in BOTH directions,
    /// so each side is simultaneously a requester (of the leg it sends) and
    /// a responder (of the leg it receives). A misclassified `AgentRequest`
    /// would let a peer's echo complete the supervisor's own pending upcall
    /// with a request, and a misclassified `AgentResponse` would leave the
    /// asking `farhelm agent` process blocked on a frame the demultiplexer
    /// never routes.
    #[farhelm_testtrace::test]
    fn agent_relay_pair_is_classified_as_request_and_reply() {
        let request = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 31,
            session_id: "s1".to_string(),
            request: AgentVerb::Hosts {},
        };
        assert_eq!(request.request_req_id(), Some(31));
        assert_eq!(request.reply_req_id(), None);

        let reply = ControlMsg::AgentResponse {
            req_id: 31,
            outcome: AgentOutcome::Ok {
                reply: AgentReply::Hosts {
                    hosts: Vec::new(),
                    complete: true,
                    caller_host_id: "1".to_string(),
                },
            },
        };
        assert_eq!(reply.reply_req_id(), Some(31));
        assert_eq!(reply.request_req_id(), None);
    }

    /// Spec: [`ControlMsg::variant_name`] names the variant and leaks
    /// nothing else — no payload field, no matter how large the message.
    ///
    /// The property is a security and a robustness one at once, which is why
    /// it is pinned rather than left to the obvious-looking match. Its one
    /// caller stores the result in an error that is rendered into an agent's
    /// terminal and re-encoded into a reply frame, so a rendering that
    /// included payload would both leak fields the agent surfaces redact
    /// (a session's raw argv, its cwd) and be able to push that reply past
    /// [`MAX_FRAME_LEN`]. A fat `SessionList` is the shape that does both,
    /// so that is the fixture: its name must come back with none of it.
    #[farhelm_testtrace::test]
    fn a_variant_name_carries_no_payload() {
        let fat = ControlMsg::SessionList {
            req_id: 1,
            sealed: false,
            sessions: vec![SessionInfo {
                agent_instance: None,
                tracking_skip: None,
                persistent_hook_setup: Default::default(),
                terminal_missing: false,
                unsaved_conversation: None,
                launch_order: Default::default(),
                screen_yolo: false,
                permission_summary: None,
                claude_trust_prompt: false,
                unknown_authoritative: false,
                workspace_trust_prompt: false,
                restart_settling: false,
                has_background_work: false,
                background_work_unknown: false,
                agent_kind: crate::AgentKind::Generic,
                id: "s1".to_string(),
                title: "t".repeat(4096),
                created_at: 0,
                last_activity_at: 0,
                last_work_started_at: 0,
                creation_seq: None,
                cwd: "/secret".to_string(),
                canonical_cwd: None,
                invocation: "claude --dangerously-skip-permissions".to_string(),
                launch: SessionLaunch::plain_command("claude --dangerously-skip-permissions"),
                status: SessionStatus::default(),
                annotation: None,
                restart_offer: RestartOffer::default(),
                tabs: Vec::new(),
                github_repo: None,
                working_copy: None,
                notifications: Vec::new(),
            }],
            truncated: false,
        };
        let name = fat.variant_name();
        assert_eq!(name, "SessionList");
        assert!(
            name.len() < 64
                && !name.contains("secret")
                && !name.contains("claude")
                && !name.contains("cursor"),
            "the name must carry nothing from the payload: {name}"
        );
        // And the accessor is total: every variant answers, including the
        // ones that carry no `req_id` at all.
        assert_eq!(ControlMsg::hello("supervisor").variant_name(), "Hello");
        assert_eq!(
            ControlMsg::Detach { channel: 1 }.variant_name(),
            "Detach",
            "a channel-correlated event names itself like any other"
        );
    }

    /// Golden JSON for the relay pair, pinned because three independently
    /// built programs have to agree on it — the `farhelm agent` CLI encodes
    /// it, the supervisor decodes and re-encodes it, and the helm decodes
    /// it — and only one of those three is exercised by any single crate's
    /// tests. Two builds sharing protocol version 15 must interoperate, so
    /// the shape is frozen inside the version rather than only across
    /// bumps.
    ///
    /// The comparison is over `serde_json::Value`, which is a STRUCTURAL
    /// equality: it pins tag names, field names, nesting and value
    /// spellings, and deliberately says nothing about the order fields
    /// happen to be emitted in. Object key order is not part of this wire's
    /// contract (both ends decode with serde, which is order-insensitive),
    /// so freezing encoded bytes would only make the test fail for
    /// rearrangements no peer can observe.
    ///
    /// Every arm is here because each carries a name that can be renamed
    /// while everything still compiles: `verb`, `result` and `reply` are
    /// three different internal tags in one message, both verbs and both
    /// success shapes have their own tag values, and the two relay-specific
    /// error kinds (`unavailable`, `timeout`) are the words that tell a
    /// caller whether retrying is free.
    #[farhelm_testtrace::test]
    fn agent_relay_pair_has_pinned_json_tags() {
        let request = ControlMsg::AgentRequest {
            agent_instance: Some("second".into()),
            generation: 7,
            req_id: 1,
            session_id: "s1".to_string(),
            request: AgentVerb::Sessions {},
        };
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "agent_instance": "second",
                "req_id": 1,
                "session_id": "s1",
                "request": { "verb": "sessions" },
            })
        );

        let hosts_request = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 2,
            session_id: "s1".to_string(),
            request: AgentVerb::Hosts {},
        };
        assert_eq!(
            serde_json::to_value(&hosts_request).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 2,
                "session_id": "s1",
                "request": { "verb": "hosts" },
            })
        );

        let hosts_reply = ControlMsg::AgentResponse {
            req_id: 2,
            outcome: AgentOutcome::Ok {
                reply: AgentReply::Hosts {
                    hosts: vec![AgentHost {
                        id: "2".to_string(),
                        name: "builder".to_string(),
                        kind: "ssh".to_string(),
                        state: "connected".to_string(),
                        current: false,
                        tailscale: false,
                    }],
                    complete: true,
                    caller_host_id: "1".to_string(),
                },
            },
        };
        assert_eq!(
            serde_json::to_value(&hosts_reply).unwrap(),
            serde_json::json!({
                "type": "agent_response",
                "req_id": 2,
                "outcome": {
                    "result": "ok",
                    // Nested, not flattened: `AgentOutcome::Ok` carries the
                    // reply as a FIELD, so the inner `reply` tag sits one
                    // level down beside the payload it names.
                    "reply": {
                        "reply": "hosts",
                        "hosts": [{
                            "id": "2",
                            "name": "builder",
                            "kind": "ssh",
                            "state": "connected",
                            "current": false,
                            "tailscale": false,
                        }],
                        "complete": true,
                        "caller_host_id": "1",
                    },
                },
            })
        );

        let sessions_reply = ControlMsg::AgentResponse {
            req_id: 1,
            outcome: AgentOutcome::Ok {
                reply: AgentReply::Sessions {
                    sessions: vec![AgentSession {
                        agent_instance: None,
                        id: "s1".to_string(),
                        host_id: "1".to_string(),
                        host: Some("builder".to_string()),
                        title: "auth".to_string(),
                        cwd: "/w".to_string(),
                        agent: "claude".to_string(),
                        launch: None,
                        status: "running".to_string(),
                        current: true,
                        restart_offer: Default::default(),
                        stale: true,
                    }],
                    truncated: true,
                    caller_host_id: "1".to_string(),
                },
            },
        };
        assert_eq!(
            serde_json::to_value(&sessions_reply).unwrap(),
            serde_json::json!({
                "type": "agent_response",
                "req_id": 1,
                "outcome": {
                    "result": "ok",
                    "reply": {
                        "reply": "sessions",
                        "caller_host_id": "1",
                        "truncated": true,
                        "sessions": [{
                            "id": "s1",
                            "host_id": "1",
                            "host": "builder",
                            "title": "auth",
                            "cwd": "/w",
                            "agent": "claude",
                            "status": "running",
                            "current": true,
                            "restart_offer": "not_captured",
                            "stale": true,
                        }],
                    },
                },
            })
        );

        let refusal = ControlMsg::AgentResponse {
            req_id: 1,
            outcome: AgentOutcome::Err {
                kind: ErrorKind::Unavailable,
                message: "no helm".to_string(),
            },
        };
        assert_eq!(
            serde_json::to_value(&refusal).unwrap(),
            serde_json::json!({
                "type": "agent_response",
                "req_id": 1,
                "outcome": {
                    "result": "err",
                    "kind": "unavailable",
                    "message": "no helm",
                },
            })
        );

        let timed_out = ControlMsg::AgentResponse {
            req_id: 1,
            outcome: AgentOutcome::Err {
                kind: ErrorKind::Timeout,
                message: "the helm did not answer".to_string(),
            },
        };
        assert_eq!(
            serde_json::to_value(&timed_out).unwrap(),
            serde_json::json!({
                "type": "agent_response",
                "req_id": 1,
                "outcome": {
                    "result": "err",
                    "kind": "timeout",
                    "message": "the helm did not answer",
                },
            })
        );
    }

    /// Golden JSON for the four lifecycle verbs and their reply tags,
    /// pinned for the same three-independent-programs reason
    /// `agent_relay_pair_has_pinned_json_tags` documents: the CLI encodes a
    /// request, the supervisor decodes and re-encodes it unchanged, and the
    /// helm decodes it, so a tag rename in only one of those builds is
    /// invisible to every other test that constructs `AgentVerb` in Rust and
    /// round-trips it through the SAME crate's own serializer.
    ///
    /// Also confirms, directly rather than by inference, the requirement
    /// this addition is easiest to get wrong: adding tagged fields to
    /// `AgentVerb` must not perturb `ControlMsg::request_req_id`/
    /// `reply_req_id`, which classify by the OUTER `ControlMsg` variant
    /// (`AgentRequest`/`AgentResponse`) and never look inside `AgentVerb` at
    /// all — the same accessors `agent_relay_pair_is_classified_as_request_
    /// and_reply` already pins for the read-only pair.
    #[farhelm_testtrace::test]
    fn lifecycle_agent_verbs_have_pinned_json_tags() {
        let rename = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 5,
            session_id: "s1".to_string(),
            request: AgentVerb::Rename {
                session_id: Some("s1".to_string()),
                expected_title: Some("old title".to_string()),
                title: "new title".to_string(),
            },
        };
        assert_eq!(rename.request_req_id(), Some(5));
        assert_eq!(rename.reply_req_id(), None);
        assert_eq!(
            serde_json::to_value(&rename).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 5,
                "session_id": "s1",
                "request": {
                    "verb": "rename",
                    "session_id": "s1",
                    "expected_title": "old title",
                    "title": "new title"
                },
            })
        );

        let rename_named = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 6,
            session_id: "s1".to_string(),
            request: AgentVerb::Rename {
                session_id: Some("s2".to_string()),
                expected_title: Some("old title".to_string()),
                title: "new title".to_string(),
            },
        };
        assert_eq!(
            serde_json::to_value(&rename_named).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 6,
                "session_id": "s1",
                "request": {
                    "verb": "rename",
                    "session_id": "s2",
                    "expected_title": "old title",
                    "title": "new title"
                },
            })
        );

        let stop = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 7,
            session_id: "s1".to_string(),
            request: AgentVerb::Stop {
                session_id: Some("s1".to_string()),
            },
        };
        assert_eq!(stop.request_req_id(), Some(7));
        assert_eq!(stop.reply_req_id(), None);
        assert_eq!(
            serde_json::to_value(&stop).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 7,
                "session_id": "s1",
                "request": { "verb": "stop", "session_id": "s1" },
            })
        );

        // Restart is a new tagged mutation, not a stop/create composition:
        // the live-stop consent must cross the relay so the target can
        // revalidate it, and the resume offer, under its lifecycle claim.
        let restart = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 9,
            session_id: "s1".to_string(),
            request: AgentVerb::Restart {
                session_id: Some("s2".to_string()),
                stop_if_running: true,
            },
        };
        assert_eq!(restart.request_req_id(), Some(9));
        assert_eq!(restart.reply_req_id(), None);
        assert!(matches!(
            &restart,
            ControlMsg::AgentRequest { request, .. } if request.is_mutating()
        ));
        assert_eq!(
            serde_json::to_value(&restart).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 9,
                "session_id": "s1",
                "request": {
                    "verb": "restart",
                    "session_id": "s2",
                    "stop_if_running": true,
                },
            })
        );

        let session_reply = ControlMsg::AgentResponse {
            req_id: 5,
            outcome: AgentOutcome::Ok {
                reply: AgentReply::Session {
                    session: AgentSession {
                        agent_instance: None,
                        id: "s1".to_string(),
                        host_id: "1".to_string(),
                        host: Some("this machine".to_string()),
                        title: "new title".to_string(),
                        cwd: "/w".to_string(),
                        agent: "claude".to_string(),
                        launch: None,
                        status: "running".to_string(),
                        current: true,
                        restart_offer: Default::default(),
                        stale: false,
                    },
                },
            },
        };
        assert_eq!(session_reply.reply_req_id(), Some(5));
        assert_eq!(session_reply.request_req_id(), None);
        assert_eq!(
            serde_json::to_value(&session_reply).unwrap(),
            serde_json::json!({
                "type": "agent_response",
                "req_id": 5,
                "outcome": {
                    "result": "ok",
                    "reply": {
                        "reply": "session",
                        "session": {
                            "id": "s1",
                            "host_id": "1",
                            "host": "this machine",
                            "title": "new title",
                            "cwd": "/w",
                            "agent": "claude",
                            "status": "running",
                            "current": true,
                            "restart_offer": "not_captured",
                            "stale": false,
                        },
                    },
                },
            })
        );

        let stopped_reply = ControlMsg::AgentResponse {
            req_id: 7,
            outcome: AgentOutcome::Ok {
                reply: AgentReply::Stopped {},
            },
        };
        assert_eq!(stopped_reply.reply_req_id(), Some(7));
        assert_eq!(stopped_reply.request_req_id(), None);
        assert_eq!(
            serde_json::to_value(&stopped_reply).unwrap(),
            serde_json::json!({
                "type": "agent_response",
                "req_id": 7,
                "outcome": {
                    "result": "ok",
                    "reply": { "reply": "stopped" },
                },
            })
        );
    }

    /// Golden JSON for the two CREATING verbs and the `created` reply tag,
    /// pinned for the reason [`lifecycle_agent_verbs_have_pinned_json_tags`]
    /// gives: three independently built programs encode and decode these
    /// bytes, so a field or tag renamed in one of them is invisible to any
    /// test that round-trips through a single crate's own serializer.
    ///
    /// Two clauses here are not merely shape-pinning and are worth stating
    /// as the spec they are.
    ///
    /// **`host` is a NAME and it is nullable.** Null means "the asking
    /// session's own host", which is the ONLY way an agent can say "here" —
    /// it has never been told what its own host is called. A serde change
    /// that made the field required would turn every `--host`-less create
    /// into a decode failure at the helm.
    ///
    /// **This crate's encoder writes an absent `Option` as an explicit
    /// null.** That is a guarantee about the BYTES this encoder produces,
    /// not a rule the decoder enforces: an omitted key decodes to the same
    /// `None`, as `an_agent_verb_body_omitting_its_optionals_decodes_to_
    /// none` proves directly. Pinning it anyway is worth the line, because
    /// these bytes are read by peers this repository does not build, and a
    /// `skip_serializing_if` quietly added to a selector would change what
    /// an old or third-party decoder sees while every round trip inside
    /// this crate stayed green. The DECODER's leniency is pinned separately,
    /// by [`unknown_agent_verb_fails_decode`]'s second case.
    #[farhelm_testtrace::test]
    fn creating_agent_verbs_have_pinned_json_tags() {
        let create = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 9,
            session_id: "s1".to_string(),
            request: AgentVerb::Create {
                conversation: None,
                host: Some("builder".to_string()),
                templates: vec!["my-codex".to_string()],
                edits: crate::launcher::TemplateFields {
                    model: Some(Some("gpt-6-luna".to_string())),
                    destination: Some(crate::launcher::TemplateDestination::Folder(
                        "/srv/work".to_string(),
                    )),
                    name: Some("a title".to_string()),
                    ..Default::default()
                },
                intent_key: Some("key-1".to_string()),
                confirm_yolo: false,
                spawn: None,
            },
        };
        assert_eq!(create.request_req_id(), Some(9));
        assert_eq!(create.reply_req_id(), None);
        assert_eq!(
            serde_json::to_value(&create).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 9,
                "session_id": "s1",
                "request": {
                    "verb": "create",
                    "host": "builder",
                    "templates": ["my-codex"],
                    "edits": {
                        "model": "gpt-6-luna",
                        "destination": {"folder": "/srv/work"},
                        "name": "a title",
                    },
                    "intent_key": "key-1",
                },
            })
        );

        // A spawn names no host and carries its placement; a request with
        // no templates leaves the key out.
        let spawn = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 10,
            session_id: "s1".to_string(),
            request: AgentVerb::Create {
                conversation: None,
                host: None,
                templates: Vec::new(),
                edits: crate::launcher::TemplateFields {
                    kind: Some(crate::launcher::LauncherKind::Command),
                    command: Some("sh".to_string()),
                    yolo: Some(false),
                    ..Default::default()
                },
                intent_key: None,
                confirm_yolo: true,
                spawn: Some(SpawnPlacement::default()),
            },
        };
        assert_eq!(
            serde_json::to_value(&spawn).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 10,
                "session_id": "s1",
                "request": {
                    "verb": "create",
                    "host": null,
                    "edits": {"kind": "command", "command": "sh", "yolo": false},
                    "intent_key": null,
                    "confirm_yolo": true,
                    "spawn": {},
                },
            })
        );

        let clone = ControlMsg::AgentRequest {
            agent_instance: None,
            generation: 7,
            req_id: 11,
            session_id: "s1".to_string(),
            request: AgentVerb::Clone {
                source_session_id: Some("s1".to_string()),
                host: Some("builder".to_string()),
                cwd: None,
                title: None,
                intent_key: None,
                confirm_yolo: false,
            },
        };
        assert_eq!(clone.request_req_id(), Some(11));
        assert_eq!(clone.reply_req_id(), None);
        assert_eq!(
            serde_json::to_value(&clone).unwrap(),
            serde_json::json!({
                "type": "agent_request",
                "generation": 7,
                "req_id": 11,
                "session_id": "s1",
                "request": {
                    "verb": "clone",
                    "source_session_id": "s1",
                    "host": "builder",
                    "cwd": null,
                    "title": null,
                    "intent_key": null,
                },
            })
        );

        let created = ControlMsg::AgentResponse {
            req_id: 9,
            outcome: AgentOutcome::Ok {
                reply: AgentReply::Created {
                    session: AgentSession {
                        agent_instance: None,
                        id: "s2".to_string(),
                        host_id: "1".to_string(),
                        host: Some("builder".to_string()),
                        title: "a title".to_string(),
                        cwd: "/srv/work".to_string(),
                        agent: "Claude Code".to_string(),
                        launch: None,
                        status: "running".to_string(),
                        current: false,
                        restart_offer: Default::default(),
                        stale: false,
                    },
                },
            },
        };
        assert_eq!(created.reply_req_id(), Some(9));
        assert_eq!(created.request_req_id(), None);
        assert_eq!(
            serde_json::to_value(&created).unwrap(),
            serde_json::json!({
                "type": "agent_response",
                "req_id": 9,
                "outcome": {
                    "result": "ok",
                    "reply": {
                        // `created`, NOT `session` — the distinct tag is the
                        // only thing that tells a caller "this is what your
                        // creating verb produced" apart from "this is the row
                        // you changed". It claims nothing about novelty: a
                        // keyed replay answers with an existing session under
                        // this same tag (see `AgentReply::Created`).
                        "reply": "created",
                        "session": {
                            "id": "s2",
                            "host_id": "1",
                            "host": "builder",
                            "title": "a title",
                            "cwd": "/srv/work",
                            "agent": "Claude Code",
                            "status": "running",
                            "current": false,
                            "restart_offer": "not_captured",
                            "stale": false,
                        },
                    },
                },
            })
        );
    }

    /// Builds sharing a protocol version can relay a listing in either
    /// direction. A missing launch must stay missing, and unknown fields
    /// on the row or its launch must leave known settings intact. A shell
    /// without a wrapper needs only its agent word.
    #[farhelm_testtrace::test]
    fn agent_session_launch_is_additive() {
        let mut wire = serde_json::json!({
            "reply": "sessions", "caller_host_id": "1", "truncated": false,
            "sessions": [{
                "id": "s1", "host_id": "1", "host": "builder", "title": "shell",
                "cwd": "/work", "agent": "bash", "status": "running", "current": true,
                "restart_offer": "not_captured", "stale": false
            }]
        });
        let reply: AgentReply = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(reply).unwrap(), wire);

        wire["sessions"][0]["launch"] = serde_json::json!({"agent": "bash"});
        let reply: AgentReply = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(reply).unwrap(), wire);

        wire["sessions"][0]["launch"]["wrapper"] = serde_json::json!(true);
        let mut newer = wire.clone();
        newer["sessions"][0]["future_field"] = serde_json::json!(true);
        newer["sessions"][0]["launch"]["future_setting"] = serde_json::json!(42);
        let reply: AgentReply = serde_json::from_value(newer).unwrap();
        assert_eq!(serde_json::to_value(reply).unwrap(), wire);
    }

    /// Both listing replies round-trip with every field intact, including
    /// the booleans a decoder could plausibly default away.
    ///
    /// `current` is the field this test is really about: it is the one
    /// value neither endpoint can recompute (the CLI does not know which
    /// host it is on, the helm knows only because the upcall arrived on
    /// that host's connection), so a serde change that dropped or defaulted
    /// it would silently mark every row as not-current with nothing else
    /// looking wrong. `truncated`, `archived`, `stale` and a host's
    /// `tailscale` are here for the same reason in weaker form: each
    /// defaults to `false`, which is the reassuring answer, so a field lost
    /// in serde would read as "complete listing, live row, not archived"
    /// rather than as an error.
    #[farhelm_testtrace::test]
    fn agent_listing_replies_roundtrip() {
        for reply in [
            AgentReply::Hosts {
                hosts: vec![
                    AgentHost {
                        id: "1".to_string(),
                        name: "this machine".to_string(),
                        kind: "local".to_string(),
                        state: "connected".to_string(),
                        current: true,
                        tailscale: false,
                    },
                    AgentHost {
                        id: "2".to_string(),
                        name: "builder".to_string(),
                        kind: "ssh".to_string(),
                        state: "unreachable-reprobing".to_string(),
                        current: false,
                        tailscale: true,
                    },
                ],
                complete: true,
                caller_host_id: "1".to_string(),
            },
            AgentReply::Sessions {
                sessions: vec![AgentSession {
                    agent_instance: None,
                    id: "s1".to_string(),
                    host_id: "1".to_string(),
                    host: Some("this machine".to_string()),
                    title: "auth-followup".to_string(),
                    cwd: "/home/u/ws".to_string(),
                    agent: "claude".to_string(),
                    launch: None,
                    status: "running".to_string(),
                    current: true,
                    restart_offer: Default::default(),
                    stale: true,
                }],
                truncated: true,
                caller_host_id: "1".to_string(),
            },
        ] {
            let msg = ControlMsg::AgentResponse {
                req_id: 4,
                outcome: AgentOutcome::Ok {
                    reply: reply.clone(),
                },
            };
            let json = serde_json::to_vec(&msg).unwrap();
            assert_eq!(serde_json::from_slice::<ControlMsg>(&json).unwrap(), msg);
        }
    }

    /// The lifecycle reply shapes round-trip with every field intact —
    /// `agent_listing_replies_roundtrip`'s twin, for `Session`, `Restarted`,
    /// and `Stopped`.
    ///
    /// `Session` gets the same `current`/`archived`/`stale` treatment as a
    /// listing row, for the identical reason: each defaults to `false` on a
    /// decode, so a field a serde change dropped would silently read as the
    /// reassuring answer rather than as a decode failure. `Stopped` is here
    /// mainly to pin that an EMPTY struct variant still needs its `reply`
    /// tag on the wire to decode back to itself — nothing else about it
    /// could regress silently, but a tag typo would.
    #[farhelm_testtrace::test]
    fn agent_lifecycle_replies_roundtrip() {
        for reply in [
            AgentReply::Session {
                session: AgentSession {
                    agent_instance: None,
                    id: "s1".to_string(),
                    host_id: "1".to_string(),
                    host: Some("builder".to_string()),
                    title: "renamed".to_string(),
                    cwd: "/home/u/ws".to_string(),
                    agent: "codex".to_string(),
                    launch: None,
                    status: "idle".to_string(),
                    current: true,
                    restart_offer: Default::default(),
                    stale: true,
                },
            },
            // `Restarted` carries the same row payload as `Session`, but a
            // caller may acknowledge it only when this distinct tag proves
            // that the requested relaunch, rather than another lifecycle
            // operation, was observed.
            AgentReply::Restarted {
                session: AgentSession {
                    agent_instance: None,
                    id: "s1".to_string(),
                    host_id: "1".to_string(),
                    host: Some("builder".to_string()),
                    title: "resumed".to_string(),
                    cwd: "/home/u/ws".to_string(),
                    agent: "codex".to_string(),
                    launch: None,
                    status: "running".to_string(),
                    current: true,
                    restart_offer: RestartOffer::Resume,
                    stale: false,
                },
            },
            AgentReply::Stopped {},
            // The created row carries `current: false` and nothing else
            // distinguishing it from a `Session` payload, so the TAG is the
            // whole difference — round-tripping it is what proves the tag
            // survives a decode rather than collapsing into `session`.
            AgentReply::Created {
                session: AgentSession {
                    agent_instance: None,
                    id: "created".to_string(),
                    host_id: "1".to_string(),
                    host: Some("builder".to_string()),
                    title: "fresh".to_string(),
                    cwd: "/srv/work".to_string(),
                    agent: "Claude Code".to_string(),
                    launch: None,
                    status: String::new(),
                    current: false,
                    restart_offer: Default::default(),
                    stale: false,
                },
            },
        ] {
            let msg = ControlMsg::AgentResponse {
                req_id: 9,
                outcome: AgentOutcome::Ok {
                    reply: reply.clone(),
                },
            };
            let json = serde_json::to_vec(&msg).unwrap();
            assert_eq!(serde_json::from_slice::<ControlMsg>(&json).unwrap(), msg);
        }
    }

    /// A verb this build does not know must fail to decode rather than
    /// defaulting to some other verb.
    ///
    /// The same rule `unknown_control_message_tag_fails_decode` pins one
    /// level up, restated for the inner enum because the outer message tag
    /// (`agent_request`) IS one this build knows: a lenient inner decode
    /// would turn a verb a newer CLI sends into whatever arm happened to be
    /// first, which is the one class of wire error the version-skew
    /// handshake cannot catch on its own.
    ///
    /// The verb name is an INVENTED one rather than a real-but-unreleased
    /// one, and that is now a permanent property of this test rather than a
    /// style choice. Version 13 shipped every verb the design calls for, so
    /// there is no longer a genuine "next verb" to borrow; any name picked
    /// from a roadmap would silently stop testing anything the day that
    /// verb landed — which is exactly what happened to the `clone` this
    /// test used to name.
    ///
    /// The second case is the complement, and it is the reason the first
    /// one needs an unknown NAME rather than a known name with missing
    /// fields: every field of `create`/`clone` past `cwd` is optional, so a
    /// body naming a real verb and omitting them decodes to all-`None`.
    /// That leniency is deliberate — a peer that omits nulls is speaking
    /// the same protocol — and pinning it here keeps a future
    /// `deny_unknown_fields`-style tightening from breaking such a peer
    /// without anyone noticing.
    #[farhelm_testtrace::test]
    fn unknown_agent_verb_fails_decode() {
        let body = br#"{"type":"agent_request","generation":7,"req_id":1,"session_id":"s1",
                        "request":{"verb":"teleport"}}"#;
        serde_json::from_slice::<ControlMsg>(body)
            .expect_err("a verb this build has no arm for must not decode");

        let omitted = br#"{"type":"agent_request","generation":7,"req_id":1,"session_id":"s1",
                          "request":{"verb":"clone"}}"#;
        assert!(matches!(
            serde_json::from_slice::<ControlMsg>(omitted).unwrap(),
            ControlMsg::AgentRequest {
                agent_instance: None,
                generation: 7,
                request: AgentVerb::Clone {
                    source_session_id: None,
                    host: None,
                    ..
                },
                ..
            }
        ));
    }

    /// The attention route's two kinds do different things (only a switch clears a blocked mark), so a body must name
    /// one exactly, and the desktop app and the helm must spell them alike. Specified: `switch` and `interaction`
    /// round-trip with no extra fields. A switch to a replacement must keep its agent ID and a delayed interaction
    /// must keep its age. An unknown kind, missing kind or unrecognized field is refused.
    #[farhelm_testtrace::test]
    fn session_attention_request_names_one_known_kind() {
        for (wire, kind) in [
            ("switch", SessionAttention::Switch),
            ("interaction", SessionAttention::Interaction),
        ] {
            let json = serde_json::json!({"kind": wire});
            let request: SessionAttentionRequest = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(request.kind, kind);
            assert_eq!(request.agent_instance, None);
            assert_eq!(request.age_ms, None);
            assert_eq!(serde_json::to_value(request).unwrap(), json);
        }
        let switch = serde_json::json!({"kind": "switch", "agent_instance": "second"});
        let request: SessionAttentionRequest = serde_json::from_value(switch.clone()).unwrap();
        assert_eq!(request.agent_instance.as_deref(), Some("second"));
        assert_eq!(serde_json::to_value(request).unwrap(), switch);
        let aged = serde_json::json!({"kind": "interaction", "age_ms": 1500});
        let request: SessionAttentionRequest = serde_json::from_value(aged.clone()).unwrap();
        assert_eq!(request.age_ms, Some(1500));
        assert_eq!(serde_json::to_value(request).unwrap(), aged);
        for refused in [
            serde_json::json!({"kind": "glance"}),
            serde_json::json!({}),
            serde_json::json!({"kind": "switch", "clear": true}),
        ] {
            assert!(
                serde_json::from_value::<SessionAttentionRequest>(refused.clone()).is_err(),
                "{refused}"
            );
        }
    }

    /// A blocked mark makes a live session read as waiting everywhere the helm and the app read status, so the one
    /// definition must be exact: never Running or Idle while blocked, and never waiting once the agent has ended.
    /// Specified: every live and unclassified status is effectively waiting exactly when blocked (Waiting always is),
    /// and every ended status never is.
    #[farhelm_testtrace::test]
    fn a_blocked_mark_makes_every_live_status_waiting_and_no_ended_one() {
        for status in [
            SessionStatus::Running,
            SessionStatus::Idle,
            SessionStatus::Unknown,
        ] {
            assert!(status.effectively_waiting(true), "{status:?}");
            assert!(!status.effectively_waiting(false), "{status:?}");
        }
        assert!(SessionStatus::Waiting.effectively_waiting(false));
        for status in [
            SessionStatus::Exited { exit_code: Some(0) },
            SessionStatus::Error {
                detail: "exec failed".into(),
                failed_run: None,
                agent_ended: false,
            },
            SessionStatus::Interrupted,
        ] {
            assert!(!status.effectively_waiting(true), "{status:?}");
        }
    }

    /// The GUI and the helm share the seen route's request type, and a body that leaves its key out must never decode as
    /// a Mark unread, which would wipe the session's seen state on a malformed request. Specified: `{}` does not decode;
    /// `null` decodes as `None` and an integer as `Some`; both encode back to the same JSON, `None` as an explicit
    /// `null` rather than an absent key (which the helm would refuse).
    #[farhelm_testtrace::test]
    fn session_seen_request_requires_its_key_and_round_trips_null_and_a_stamp() {
        assert!(serde_json::from_value::<SessionSeenRequest>(serde_json::json!({})).is_err());
        for (wire, stamp) in [
            (serde_json::json!({"seen_activity_at": null}), None),
            (
                serde_json::json!({"seen_activity_at": 1_700_000_000}),
                Some(1_700_000_000),
            ),
        ] {
            let request: SessionSeenRequest = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(request.seen_activity_at, stamp);
            assert_eq!(serde_json::to_value(request).unwrap(), wire);
        }
    }

    /// The GUI and the helm share the Stop request's type, and an omitted field must keep refusing open tabs: older
    /// callers never warned about closing them. Specified: `{}` decodes as refusing open tabs and not refusing a running
    /// agent, even if busy. All three flags round-trip under their wire names.
    #[farhelm_testtrace::test]
    fn session_stop_request_defaults_to_refusing_open_tabs_and_round_trips() {
        assert_eq!(
            serde_json::from_value::<SessionStopRequest>(serde_json::json!({})).unwrap(),
            SessionStopRequest {
                expected_agent_instance: None,
                refuse_if_tabs_open: true,
                refuse_if_agent_running: false,
                refuse_if_working: false,
                failed_run: None,
            }
        );
        let wire = serde_json::json!({
            "refuse_if_tabs_open": false, "refuse_if_agent_running": true, "refuse_if_working": true
        });
        let request: SessionStopRequest = serde_json::from_value(wire.clone()).unwrap();
        assert!(
            !request.refuse_if_tabs_open
                && request.refuse_if_agent_running
                && request.refuse_if_working
        );
        assert_eq!(serde_json::to_value(request).unwrap(), wire);
    }

    /// A Replace reply must still decode as a bare session, even when the
    /// source Delete supplied copyable paths but the helm couldn't save its notice.
    #[farhelm_testtrace::test]
    fn session_replace_reply_is_the_session_plus_an_optional_delete_notice() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../farhelm-helm/http-contract/session-list.json"
        ))
        .unwrap();
        let session: SessionInfo = serde_json::from_value(fixture["sessions"][0].clone()).unwrap();
        let bare = SessionReplaceReply {
            session: session.clone(),
            delete_notice_id: None,
            delete_notice: None,
            delete_notice_paths: vec![],
        };
        let mut wire = serde_json::to_value(&session).unwrap();
        assert_eq!(serde_json::to_value(&bare).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<SessionReplaceReply>(wire.clone()).unwrap(),
            bare
        );
        let noted = SessionReplaceReply {
            delete_notice: Some("left /work/bar in place".into()),
            delete_notice_paths: vec!["/work/bar".into()],
            ..bare
        };
        wire["delete_notice"] = serde_json::json!("left /work/bar in place");
        wire["delete_notice_paths"] = serde_json::json!(["/work/bar"]);
        assert_eq!(serde_json::to_value(&noted).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<SessionInfo>(wire.clone()).unwrap(),
            session
        );
        assert_eq!(
            serde_json::from_value::<SessionReplaceReply>(wire).unwrap(),
            noted
        );
    }

    /// Why: the stream kind decides which surface a session gets and which runtime the supervisor runs it under, so
    /// a terminal agent that streamed as a direct agent would lose its real terminal (R-B9WN9 keeps raw terminal mode
    /// primary), and a direct agent that streamed as a grid would show nothing. Specified: exactly the directly
    /// integrated kinds stream as direct agents, every other kind streams as a grid,
    /// and the wire words are `grid` and `direct_agent`. The direct kinds are named here rather than derived from
    /// another property (such as being experimental), so that adding one is a deliberate edit of this list.
    #[test]
    fn only_directly_integrated_kinds_stream_as_direct_agents() {
        const DIRECT: &[AgentKind] = &[
            AgentKind::AntigravityAcp,
            AgentKind::ClaudeDirect,
            AgentKind::CodexDirect,
        ];
        for &kind in AgentKind::ALL {
            let expected = if DIRECT.contains(&kind) {
                StreamKind::DirectAgent
            } else {
                StreamKind::Grid
            };
            assert_eq!(kind.stream_kind(), expected, "{kind:?}");
        }
        for (stream, word) in [
            (StreamKind::Grid, "grid"),
            (StreamKind::DirectAgent, "direct_agent"),
        ] {
            assert_eq!(stream.word(), word);
            assert_eq!(
                serde_json::to_value(stream).unwrap(),
                serde_json::json!(word)
            );
        }
    }
}
