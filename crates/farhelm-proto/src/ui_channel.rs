//! The UI channel's wire types: one ordered WebSocket per UI, carrying the
//! GUI's commands, the helm's replies, and the state the helm pushes.
//!
//! `crates/farhelm-proto/src/gui_api/CONTRACT.md` is the rulebook this module
//! implements the wire for; R-E2H8W and R-PT9X1 (losing the connection to the
//! helm) are the product behavior it exists to make simple. The short version:
//!
//! - The GUI sends [`ClientMessage::Command`]s, each an `{id, method, path,
//!   body, lane}` envelope that the helm runs through its ordinary HTTP router in
//!   process. There is no second, typed command API: a command is the HTTP
//!   request it names, with the same handlers, validation and authentication.
//! - The helm answers each command with one [`ServerMessage::Reply`]. Ordered
//!   commands answer in arrival order. Commands marked unordered can run and
//!   answer independently. Session queries keep an order of their own
//!   ([`SESSION_QUERY_PATH`]). Remaining changes are pushed before each reply,
//!   so a GUI that sees "done" already shows the result.
//!   A reply carries the routed response's status and body, and the helm-only
//!   headers among its headers as [`HelmMarker`]s; no other header crosses.
//! - State arrives as collections keyed by id: a [`ServerMessage::Snapshot`]
//!   when the channel opens, then [`ServerMessage::Changes`] per collection
//!   ([`ServerMessage::SshQuestionsExpired`] when an answer timed out),
//!   each entry replaced whole. Every entry travels with its key
//!   ([`KeyedEntry`]), the one the helm diffs by, and the GUI applies both
//!   with one generic piece of code under that key, never per kind.
//! - A command's path is an [`ApiPath`], never a plain string: the one type
//!   that both builds canonical paths for the GUI and refuses non-canonical
//!   ones on the helm (R-D243J, R-6QE7B).
//!
//! Entries travel as JSON values inside the envelope and are decoded with the
//! entry types below ([`SessionRow`], [`HostView`], [`Preferences`]) and the
//! domain modules' ([`crate::approvals::PendingApproval`],
//! [`crate::launcher::LaunchTemplate`], [`crate::notices::Notice`],
//! [`crate::announcements::AnnouncementQueue`],
//! [`crate::provisioning::ProvisioningView`]). Those are the SAME types the helm's
//! GET handlers serialize, so the helm and the GUI cannot drift into two
//! copies of one shape (the old GUI hand-mirrored the helm's private types,
//! and the copies drifted).
//!
//! What this module deliberately does not carry: terminal output and file
//! transfers. Each terminal keeps its own stream and each transfer its own
//! HTTP request, so bulk data never delays a click.

use crate::SessionInfo;
use serde::{Deserialize, Serialize};

mod path;
pub use path::{ApiPath, PathError};

/// The path of the UI channel's WebSocket upgrade.
pub const UI_CHANNEL_PATH: &str = "/api/ui";

/// The channel-local command that sets this channel's session-list query.
///
/// Outside `/api/` on purpose: the helm handles it in the channel itself
/// rather than routing it, because the query is state of THIS channel (the
/// helm keeps serving the filtered, sorted view, its counts and the open
/// session after every change), not something any HTTP route owns.
///
/// It waits for no other command, whatever lane the GUI names, so a filter
/// changes the list while a slow Restart is still out. Queries are still answered
/// in the order they were sent, because the GUI tells by that order which
/// choice a reply serves (R-RQCY2).
pub const SESSION_QUERY_PATH: &str = "/ui/session-query";

/// A message from the GUI to the helm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// Run one command; answered by exactly one [`ServerMessage::Reply`].
    Command(Command),
    /// A heartbeat, answered at once by [`ServerMessage::Pong`] with the same
    /// number. It bypasses the command queue, so a long command never makes a
    /// live channel look dead to the GUI's watchdog.
    Ping { n: u64 },
    /// Report the target host of the open recording, or `None` when it ends.
    /// No reply (R-59V36). See R-2P4J5 for when to report a recording and
    /// R-RVNEP for the lifetime of the helm's idle suspension hold.
    VoiceRecording { host: Option<i64> },
}

/// One command: the HTTP request the helm should run on the GUI's behalf.
///
/// `path` is an absolute `/api/...` path, optionally with a `?query`, or the
/// channel-local [`SESSION_QUERY_PATH`]. Its type is the trust boundary: the
/// GUI can only build it by percent-encoding every segment, and a command
/// whose path is not canonical (empty, `.` or `..` segments, also
/// percent-encoded, a fragment) does not decode on the helm, so it never
/// reaches the router. A segment holding an encoded `/` or `\` does decode
/// (a host's id may contain one); the helm refuses that command with an
/// ordinary reply instead, and the channel continues.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Command {
    /// Chosen by the GUI, echoed in the reply. Unique within one channel.
    pub id: u64,
    pub method: Method,
    pub path: ApiPath,
    /// The JSON request body, if the route takes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,
    /// The GUI's scheduling choice. Older and default commands stay ordered.
    #[serde(default, skip_serializing_if = "Lane::is_ordered")]
    pub lane: Lane,
}

impl std::fmt::Debug for Command {
    /// Keep the channel ID and route visible in diagnostics while protecting credentials in the HTTP request body.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Command")
            .field("id", &self.id)
            .field("method", &self.method)
            .field("path", &self.path)
            .field("lane", &self.lane)
            .finish_non_exhaustive()
    }
}

/// Whether this command needs its place in the GUI's sequence of requests.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lane {
    /// Preserve arrival order among commands that can depend on each other.
    #[default]
    Ordered,
    /// Run independently of commands still waiting for a reply.
    Unordered,
}

impl Lane {
    fn is_ordered(&self) -> bool {
        *self == Self::Ordered
    }

    /// The lane a command for `path` really takes when the GUI asked for this
    /// one. The session query is never in the ordered sequence (R-RQCY2).
    ///
    /// The client decides by this, so it matches a query's reply by ID and
    /// counts its time from when it was sent. The helm answers a query as it
    /// arrives, whatever its lane.
    pub fn for_path(self, path: &ApiPath) -> Self {
        if path.as_str() == SESSION_QUERY_PATH {
            Self::Unordered
        } else {
            self
        }
    }
}

/// A command's HTTP method: the closed set of methods the helm's routes
/// take, so a typo in the GUI cannot reach the wire.
///
/// On the wire it is the method's usual uppercase spelling (`"GET"`,
/// `"POST"`, ...), the same strings the field carried when it was a plain
/// string. Decoding is exact: `"get"` or `"OPTIONS"` is not a method, so a
/// command carrying one does not decode as a [`ClientMessage`], and the helm
/// closes the channel as for any message it cannot read, the same as for a
/// non-canonical [`ApiPath`]. No GUI built from this tree can send one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
    Patch,
}

impl Method {
    /// The wire spelling, for messages and logs. Always equal to what serde
    /// writes for this method.
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
            Method::Patch => "PATCH",
        }
    }
}

/// A message from the helm to the GUI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// Every pushed collection as it stands, sent once, first, when the
    /// channel opens. A collection whose read failed is listed as
    /// unavailable with no entries, never as empty.
    Snapshot { collections: Vec<CollectionState> },
    /// What changed in one collection since the last message about it.
    Changes(CollectionChanges),
    /// The same change as [`Self::Changes`], with the nonempty subset of SSH question removals
    /// that expired. The window needs the cause in the same message as the removal. Otherwise it
    /// could give the keyboard back to a terminal before learning it must keep the question open.
    SshQuestionsExpired {
        changes: CollectionChanges,
        expired: Vec<String>,
    },
    /// The answer to one command. Ordered replies keep their relative order.
    Reply(Reply),
    /// The answer to a [`ClientMessage::Ping`].
    Pong { n: u64 },
    /// Another UI took this helm's seat (R-JF0J0). The
    /// helm closes the channel right after sending it. Only this message
    /// counts as a takeover; a channel that merely drops is a reset.
    Displaced,
}

/// A stored failure has no raw ID to render. The recipe row can omit this
/// exact notice when it also has the live conflict with the ID and holder.
pub const DUPLICATE_NOTICE: &str = "This host reported a Farhelm ID that matched another entry's ID. Resolve the conflict in the Hosts panel in the main window.";

/// A duplicate Farhelm ID as established by the helm. The values are raw
/// so the GUI can isolate each name and spell the ID exactly once. A match
/// says nothing about whether the entries reach the same machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DuplicateIdentityRefusal {
    /// The ID reported by the refused entry, which may differ from its saved ID.
    pub identity: String,
    /// The other entry's display name only if the helm confirmed it still
    /// held this ID. Absence says nothing about what happened to that entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_name: Option<String>,
    pub surface: DuplicateIdentitySurface,
}

/// Select the explanation without interpreting a potentially hostile body.
/// Only a session or checkout-cache action needs to name the refused host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DuplicateIdentitySurface {
    Uninstall,
    HostAction { host_name: String },
    ContainerCheck,
}

/// The helm's answer to one command.
///
/// Debug omits the body and structured refusal. Both can name private host data.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Reply {
    /// The [`Command::id`] this answers.
    pub id: u64,
    /// The HTTP status the routed request answered with. 202 means the helm
    /// accepted long work: the watchdog is settled, the outcome arrives as
    /// pushed state, and success is not implied.
    pub status: u16,
    /// The helm-only markers the routed response carried, in
    /// [`HelmMarker::ALL`]'s order; empty for a reply the channel answered
    /// itself and for one whose response set none.
    ///
    /// A refusal's words cannot tell the GUI what to do next: they are prose,
    /// and they can quote a supervisor verbatim. The headers these come from
    /// are what the helm's own code sets to say "ask for confirmation", "wait
    /// and retry" and the like, so they travel beside the status rather than
    /// being guessed from the body. Left out of the JSON when empty, and
    /// absent decodes as empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<HelmMarker>,
    /// Only a typed in-process response extension can supply this. A header
    /// or body that looks like a duplicate refusal carries no such evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_identity: Option<DuplicateIdentityRefusal>,
    /// The response body: its JSON when it was JSON, its text as a JSON
    /// string otherwise, absent when it was empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,
}

impl std::fmt::Debug for Reply {
    /// Host edits can return a whole host. Once encoded as JSON its private
    /// connection failure no longer has the typed value's Debug protection.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reply")
            .field("id", &self.id)
            .field("status", &self.status)
            .field("markers", &self.markers)
            .finish_non_exhaustive()
    }
}

/// A fact about a command's outcome that only the helm's own code can state:
/// one of the machine-read response headers in [`crate::http`] that the helm
/// sets from its typed refusals, never from a supervisor's or provider's text.
///
/// The UI channel relays every routed response's status and body, but a
/// header has nowhere to go in a [`Reply`] unless it is named here. The helm
/// sets these from the response's headers with one generic lookup over
/// [`HelmMarker::ALL`], never per route, so a route that starts setting one of
/// these headers reaches the GUI with no change to the channel.
///
/// Each marker is exactly one header with its one value
/// ([`HelmMarker::header`]). A header carrying any other value is not the
/// marker and is not carried. A new helm-only header gets a variant here, an
/// arm in [`HelmMarker::header`] and an entry in [`HelmMarker::ALL`]; the
/// last is what the helm iterates, so a variant missing from it is never set.
///
/// On the wire each is its snake_case name. Decoding is strict, like
/// [`Collection`]'s: an unknown word does not decode. That is safe only
/// because the desktop app attaches to the helm it embeds, never to another
/// build (R-B9WN9, the non-goals: a remote helm); a remote helm would need
/// unknown markers ignored instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelmMarker {
    /// [`crate::http::PRECONDITION_HEADER`]: the request named a connection
    /// the host is no longer on; re-read and ask again.
    Precondition,
    /// [`crate::http::CREATE_OUTCOME_HEADER`]: a failed create that provably
    /// was never accepted. Its absence on a failed create proves nothing: the
    /// session may still start, or exist already ([`Self::ReplacementExists`]).
    CreateUnaccepted,
    /// [`crate::http::YOLO_CONFIRMATION_HEADER`]: a YOLO launch on a host that
    /// asks first; the launch may be sent again only after the user confirms.
    YoloConfirmation,
    /// [`crate::http::UNINSTALL_REMEDY_HEADER`]: an uninstall plan refused
    /// because removing the host from the list is the safe next step.
    RemoveHostInstead,
    /// [`crate::http::REMOVE_REMEDY_HEADER`]: a host removal refused for the
    /// containers or recipe images that need the host. The client may ask
    /// whether the host can be forgotten with them.
    CheckForgetHost,
    /// [`crate::http::REMOVAL_TIMEOUT_HEADER`]. The host row takes over
    /// reporting this attempt after the question closes.
    RemovalContinues,
    /// [`crate::http::HOST_BUSY_HEADER`]: refused only because another
    /// operation still holds the host; waiting can clear it.
    HostBusy,
    /// [`crate::http::ENVIRONMENT_UNASKED_HEADER`]: an environment session
    /// Delete on which nothing was decided, because the environment's own
    /// Farhelm could not be asked.
    EnvironmentUnasked,
    /// [`crate::http::DELETE_CONFIRM_UNCONDITIONAL_HEADER`] (R-R013M).
    DeleteConfirmUnconditional,
    /// [`crate::http::DELETE_CONFIRM_FORCE_HEADER`] (R-R013M).
    DeleteConfirmForce,
    /// [`crate::http::RECIPE_CAPTURE_CONFIRMATION_HEADER`]: recipe Delete
    /// can continue if the user accepts forgetting an unanswered capture.
    RecipeCaptureConfirmation,
    /// [`crate::http::RECIPE_IN_USE_HEADER`]: recipe Delete refused because
    /// hosts use the recipe. The body lists them.
    RecipeInUse,
    /// [`crate::http::TENSORLAKE_FORGET_HEADER`]: a Delete no saved
    /// Tensorlake key can confirm. The app may offer to forget the entry.
    TensorlakeForget,
    /// [`crate::http::STOP_AND_SUSPEND_TIMEOUT_HEADER`]: the helm's wait for
    /// Stop and suspend elapsed. The host state can still change.
    StopAndSuspendReplyBound,
    /// A clean Stop followed by a failed Suspend. Only Suspend needs retrying.
    StopAndSuspendSuspendFailed,
    /// Stop left cleanup unfinished. The helm skipped Suspend altogether.
    StopAndSuspendCleanupIncomplete,
    /// [`crate::http::REPLACEMENT_HEADER`]: a Replace that failed after its
    /// new session was created, so a client must not say that nothing started.
    ReplacementExists,
    /// [`crate::http::HOST_REPLY_BOUND_HEADER`] means the helm answered
    /// at its own deadline and is still waiting for the host (R-JEEEJ).
    HostReplyBound,
    /// [`crate::http::RESTART_OUTCOME_HEADER`] means the host may have
    /// restarted the agent. No further reply is coming (R-N3XXK).
    RestartUnconfirmed,
    /// [`crate::http::RESTART_REGISTRATION_HEADER`]. The launcher knows the
    /// ID it submitted and can offer to add that agent in Settings.
    RestartRegistrationMissing,
}

impl HelmMarker {
    /// Every marker, in the order a [`Reply`] lists them: what the helm
    /// checks a response's headers against.
    pub const ALL: [HelmMarker; 20] = [
        HelmMarker::Precondition,
        HelmMarker::CreateUnaccepted,
        HelmMarker::YoloConfirmation,
        HelmMarker::RemoveHostInstead,
        HelmMarker::CheckForgetHost,
        HelmMarker::RemovalContinues,
        HelmMarker::HostBusy,
        HelmMarker::EnvironmentUnasked,
        HelmMarker::DeleteConfirmUnconditional,
        HelmMarker::DeleteConfirmForce,
        HelmMarker::RecipeCaptureConfirmation,
        HelmMarker::RecipeInUse,
        HelmMarker::TensorlakeForget,
        HelmMarker::StopAndSuspendReplyBound,
        HelmMarker::StopAndSuspendSuspendFailed,
        HelmMarker::StopAndSuspendCleanupIncomplete,
        HelmMarker::ReplacementExists,
        HelmMarker::HostReplyBound,
        HelmMarker::RestartUnconfirmed,
        HelmMarker::RestartRegistrationMissing,
    ];

    /// The response header that states this marker, and the one value it
    /// carries: `(name, value)`, both as [`crate::http`] spells them.
    pub fn header(self) -> (&'static str, &'static str) {
        use crate::http;
        match self {
            HelmMarker::Precondition => (http::PRECONDITION_HEADER, http::PRECONDITION_INCARNATION),
            HelmMarker::CreateUnaccepted => (
                http::CREATE_OUTCOME_HEADER,
                http::CREATE_OUTCOME_DEFINITELY_UNACCEPTED,
            ),
            HelmMarker::YoloConfirmation => (
                http::YOLO_CONFIRMATION_HEADER,
                http::YOLO_CONFIRMATION_REQUIRED,
            ),
            HelmMarker::RemoveHostInstead => {
                (http::UNINSTALL_REMEDY_HEADER, http::UNINSTALL_REMEDY_REMOVE)
            }
            HelmMarker::CheckForgetHost => {
                (http::REMOVE_REMEDY_HEADER, http::REMOVE_REMEDY_CHECK_FORGET)
            }
            HelmMarker::RemovalContinues => {
                (http::REMOVAL_TIMEOUT_HEADER, http::REMOVAL_REPLY_BOUND)
            }
            HelmMarker::HostBusy => (http::HOST_BUSY_HEADER, http::HOST_BUSY_OPERATION),
            HelmMarker::EnvironmentUnasked => {
                (http::ENVIRONMENT_UNASKED_HEADER, http::ENVIRONMENT_UNASKED)
            }
            HelmMarker::DeleteConfirmUnconditional => (
                http::DELETE_CONFIRM_UNCONDITIONAL_HEADER,
                http::DELETE_CONFIRMATION_REQUIRED,
            ),
            HelmMarker::DeleteConfirmForce => (
                http::DELETE_CONFIRM_FORCE_HEADER,
                http::DELETE_CONFIRMATION_REQUIRED,
            ),
            HelmMarker::RecipeCaptureConfirmation => (
                http::RECIPE_CAPTURE_CONFIRMATION_HEADER,
                http::RECIPE_CAPTURE_CONFIRMATION_REQUIRED,
            ),
            HelmMarker::RecipeInUse => (http::RECIPE_IN_USE_HEADER, http::RECIPE_IN_USE),
            HelmMarker::TensorlakeForget => (
                http::TENSORLAKE_FORGET_HEADER,
                http::TENSORLAKE_FORGET_OFFERED,
            ),
            HelmMarker::StopAndSuspendReplyBound => (
                http::STOP_AND_SUSPEND_TIMEOUT_HEADER,
                http::STOP_AND_SUSPEND_REPLY_BOUND,
            ),
            HelmMarker::StopAndSuspendSuspendFailed => (
                http::STOP_AND_SUSPEND_SUSPEND_FAILED_HEADER,
                http::STOP_AND_SUSPEND_SUSPEND_FAILED,
            ),
            HelmMarker::StopAndSuspendCleanupIncomplete => (
                http::STOP_AND_SUSPEND_CLEANUP_INCOMPLETE_HEADER,
                http::STOP_AND_SUSPEND_CLEANUP_INCOMPLETE,
            ),
            HelmMarker::ReplacementExists => (http::REPLACEMENT_HEADER, http::REPLACEMENT_EXISTS),
            HelmMarker::HostReplyBound => (http::HOST_REPLY_BOUND_HEADER, http::HOST_REPLY_BOUND),
            HelmMarker::RestartUnconfirmed => {
                (http::RESTART_OUTCOME_HEADER, http::RESTART_UNCONFIRMED)
            }
            HelmMarker::RestartRegistrationMissing => (
                http::RESTART_REGISTRATION_HEADER,
                http::RESTART_REGISTRATION_MISSING,
            ),
        }
    }
}

/// The pushed collections, by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Collection {
    /// The session list, as this channel's [`SessionQuery`] selects it.
    Sessions,
    /// The registered hosts, as `GET /api/hosts` serves them.
    Hosts,
    /// The helm's shared preferences, as one entry keyed
    /// [`PREFERENCES_KEY`].
    Preferences,
    /// Agent requests waiting for the user's answer.
    Approvals,
    /// Open SSH sign-in questions. Answers never enter the pushed collections.
    SshQuestions,
    /// Terminal results of setup preflights that returned a pending reply.
    SshSignInCompletions,
    /// Launch templates, as `GET /api/templates` serves them, keyed by name.
    Templates,
    /// The helm's user-registered agent catalog, keyed by its immutable launch IDs.
    CustomAgents,
    /// Shared notices about hosts, as `GET /api/notices` serves them, keyed
    /// by notice id.
    Notices,
    /// The announcement queue (pending and shown), as one entry keyed
    /// [`ANNOUNCEMENTS_KEY`]: the queue is small and its two lists are one
    /// consistent read, so it travels whole, like the preferences row.
    Announcements,
    /// Provisioning progress for every host with a run this helm retains, as
    /// `GET /api/provisioning` serves it, keyed by host id. A host without a
    /// run is absent, not listed as idle.
    HostProgress,
    /// The recipe catalog, as `GET /api/tensorlake/recipes` serves its
    /// `recipes`, keyed by recipe name: each definition with its Tensorlake
    /// snapshot, build and preparation progress, so a running build's step
    /// arrives as it moves. Like [`Self::RecipePlaces`], it does not follow
    /// the clock (see there).
    Recipes,
    /// Each recipe's readiness at each place, as `GET /api/recipe-places`
    /// serves it, keyed by [`crate::RecipePlaceView::key`]: a Podman place's
    /// image build or preparation, with its current step, arrives as it moves.
    /// Time alone pushes nothing: a prepared artifact that outlives its
    /// freshness window reads stale only at the next re-read, which any
    /// later feed bump or command brings.
    RecipePlaces,
}

/// The one key the [`Collection::Preferences`] collection uses: the helm has
/// one preferences row, and modelling it as a one-entry collection keeps it
/// inside the generic apply rather than giving it a code path of its own.
pub const PREFERENCES_KEY: &str = "preferences";

/// The one key the [`Collection::Announcements`] collection uses.
pub const ANNOUNCEMENTS_KEY: &str = "announcements";

/// One entry of a pushed collection, with the key it is filed under.
///
/// The key travels beside the entry rather than being derived from it on
/// each side: the helm diffs by this key and the GUI applies by it, so there
/// is exactly one definition of what identifies an entry, and a GUI never has
/// to know which field of which type carries it. Keys are what
/// [`CollectionMeta::order`] and [`CollectionChanges::remove`] name.
/// Debug omits values for every collection because a host entry can
/// contain private command output and the entry has no collection tag.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyedEntry {
    pub key: String,
    /// The entry as the collection's GET route serves it; it decodes as the
    /// collection's entry type (see [`Collection`]'s variants).
    pub value: serde_json::Value,
}

impl std::fmt::Debug for KeyedEntry {
    /// Snapshots and changes carry the same private host JSON as [`Reply`].
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyedEntry")
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

/// One collection as a whole, in a [`ServerMessage::Snapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionState {
    pub collection: Collection,
    pub meta: CollectionMeta,
    /// The entries, in the order the helm serves them.
    pub entries: Vec<KeyedEntry>,
}

/// A change to one collection.
///
/// `upsert` entries replace any entry with the same key whole; `remove` names
/// keys that are gone. Both are empty when only the metadata moved (an order
/// change, a count, or the collection becoming unavailable). While a
/// collection is unavailable the GUI keeps the entries it has: a failed read
/// is never evidence that something was deleted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionChanges {
    pub collection: Collection,
    pub meta: CollectionMeta,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub upsert: Vec<KeyedEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remove: Vec<String>,
}

/// The Rename editor needs to distinguish two Saves of the same title.
/// The command ID belongs to this channel alone (R-W9HNJ).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LateRename {
    pub request: u64,
    /// A bounded refusal or unconfirmed outcome. Absent on success.
    pub problem: Option<String>,
}

/// What a collection says about itself beside its entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionMeta {
    pub availability: Availability,
    /// Every key, in the order the helm serves the collection, except
    /// [`Self::selected_outside_query`]'s. The GUI draws in this order;
    /// entries arrive keyed, not positioned.
    pub order: Vec<String>,
    /// The session list's counts, which describe more than the entries do
    /// (the whole view, the filter's matches, whether a cap cut the list).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<ListCounts>,
    /// The complete group roster on the Sessions collection, even when its
    /// query hides all members of a group. Move menus use the roster while
    /// the list draws headers only for groups with displayed members.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub session_groups: Vec<SessionGroup>,
    /// A filter can hide the session while the editor still needs the reason
    /// its Save failed. Only the Sessions collection carries this answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub late_rename: Option<LateRename>,
    /// The key of the one entry the session list carries only because the
    /// channel's [`SessionQuery::selected`] names it: the session the GUI has
    /// open, which the query's filter or the listing cap left out. `None`
    /// when the query selects nothing, when the selected session is listed
    /// anyway, and when the helm knows no such session.
    ///
    /// The open session's pane, header and Rename need its current state
    /// even while the list does not show it, and pushed state is never
    /// fetched, so the helm pushes it here rather than leaving the GUI a read
    /// that goes stale. It is deliberately outside the list: its key is not
    /// in [`Self::order`], so a reader that draws the order skips it while a
    /// lookup by key finds it, and [`Self::counts`] stay exactly the query's
    /// (the selected session is in `total` only as a member of the view,
    /// never added for being carried). Omitted from the wire when `None`, so
    /// a collection without one is sent exactly as before the field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_outside_query: Option<String>,
    /// The session [`SessionQuery::selected`] names is in neither the list
    /// nor its own read, and that read was cut at its host's cap: each
    /// supervisor lists only its newest sessions, so an old session can exist
    /// unlisted. Its absence is then no evidence that it was deleted.
    ///
    /// A fact about the open session, not the list: the list itself may have
    /// been read whole, so [`ListCounts::truncated`] stays the query's own
    /// and the list says nothing about a cut it did not suffer. Always
    /// `false` when [`Self::selected_outside_query`] is `Some`, when the
    /// query selects nothing, when the selected session is listed, and when
    /// its host's list was not cut (an absence then is a deletion). Omitted
    /// from the wire when `false`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub selected_cut: bool,
}

/// Whether the helm could read a collection the last time it tried.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Availability {
    Available,
    /// The read failed. `error` is the helm's own description, for display.
    /// The order and counts are the last ones that were available.
    Unavailable {
        error: String,
    },
}

/// The session list's counts, as `GET /api/sessions` reports them beside its
/// rows ([`SessionList`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListCounts {
    pub total: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matching: Option<u64>,
    pub truncated: bool,
}

/// The body of the channel-local [`SESSION_QUERY_PATH`] command: which
/// sessions this channel's [`Collection::Sessions`] holds, and in what order.
///
/// The same filters and orders `GET /api/sessions` accepts, with the same
/// spellings; the helm validates them by serving the list with them, so an
/// unknown status or sort word is refused rather than silently ignored. The
/// list's cap is the helm's own fixed listing cap. Every field absent means
/// every session, in creation order.
///
/// Fields added later are optional and left off the wire when unset, so a
/// query that uses none of them is sent exactly as before they existed. A
/// query that sets one is refused by a helm older than the field (unknown
/// fields are refused), which is acceptable only because the desktop app
/// attaches to the helm it embeds, from the same build, and a standalone helm
/// serves no UI (R-RH35H). A UI attaching to a remote helm would
/// need a version check first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// The key the session list files the GUI's open session under (its
    /// served id), so that the list carries that session even when the
    /// filters above or the listing cap leave it out
    /// ([`CollectionMeta::selected_outside_query`]). Not a filter: it never
    /// changes which sessions are listed, their order or the counts.
    ///
    /// Not validated: a key that names no session the helm knows (one deleted
    /// since, say) is simply not carried, and the query is still accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected: Option<String>,
}

// ---------------------------------------------------------------------------
// Entry types the helm serves over HTTP too. Moved here from the helm so that
// one definition serializes on one side and deserializes on the other.
// ---------------------------------------------------------------------------

/// One row of `GET /api/sessions` and of the UI channel's sessions collection: a
/// session as its supervisor reports it, plus the helm's facts about its host.
///
/// `SessionInfo` is FLATTENED rather than nested, which is the whole
/// compatibility story for the UI that predates this PR: every field it
/// already reads (`id`, `title`, `status`, `tabs`, …) stays at the top
/// level of each row, and the host fields are additive siblings. A nested
/// `{"session": {...}, "host": ...}` would have been tidier and would have
/// broken every existing reader.
///
/// The flattening is also why new `SessionInfo` timestamps need nothing here
/// to reach a client: activity age and stable work ordering arrive as raw
/// sibling fields without a second request or a row shape of their own.
///
/// Session references stay bare while filtering and sorting; REST and agent
/// projections add this row's captured entry prefix only when building output.
/// Other fields retain what the supervisor reported, zeroes included.
/// `?sort=activity` groups by connected Running/Waiting (Waiting including a
/// blocked row, [`SessionRow::effectively_waiting`]) first and then
/// applies `effective_work_started_at`, whose zero fallback is creation in
/// milliseconds; row age applies `effective_activity`, whose zero fallback
/// is creation in seconds. Neither derived value is written back, because a
/// synthesized timestamp would be indistinguishable from an authoritative
/// observation at the next monotonic cache merge. The displayed age and the
/// seen/unseen comparison play no part in the grouping or the work-start
/// order — they describe output recency, a separate fact.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionRow {
    #[serde(flatten)]
    pub info: SessionInfo,
    /// The registry id of the host this session lives on — the value a
    /// client hands back to `POST /api/sessions` to create alongside it,
    /// and the join key into `GET /api/hosts`.
    pub host: i64,
    /// Boundary projections use the entry from this same snapshot. Keeping it
    /// private to serialization avoids a second lookup after removal or retarget.
    ///
    /// Helm-side only and never on the wire: the GUI sees an empty string.
    #[serde(skip)]
    pub entry_uuid: String,
    /// The install identity the REGISTRY held for that host when the reply
    /// was being built (`HostView::identity`'s value), denormalized onto
    /// the row so a client can bind "the session the user is looking at"
    /// to the INSTALL behind it rather than to the row id alone. "Was
    /// being built" is deliberate: the identity is sampled beside the
    /// session content, not atomically with it, and can be one write stale
    /// by the time the reply lands — the assembly orders its reads so that
    /// such skew mismatches (and the client falls back safely) rather than
    /// falsely matching; see the identity join in `session_list_staged`. A
    /// `HostId` outlives retargets and adoptions while the machine behind
    /// it changes; this field is what lets the create dialog's host default
    /// notice that the install it was derived from is no longer the one
    /// the row id now names (the #156-review residual).
    ///
    /// `None` means the registry records no identity for the host (never
    /// reached, or it reports none) — and the key is ALWAYS serialized, so
    /// a client can tell "this helm says no identity" (`null`) from "this
    /// helm predates the field" (key absent) and degrade to the old
    /// row-id-only behavior only in the latter case.
    pub host_identity: Option<String>,
    /// The helm's display-name rendering of that host, denormalized onto
    /// the row so a list can be drawn without a second request.
    pub host_name: String,
    /// Whether this row is last-known knowledge rather than a live report:
    /// true for every row of a host that is not currently connected, in
    /// ANY of the non-connected states. R-MYHGM requires such rows to stay
    /// listed and be clearly marked, and R-5Z5D9 requires operations against
    /// them to be refused — this flag is the first half, and
    /// `crate::route_session` is the second.
    pub stale: bool,
    /// The activity stamp that was current the last time some client had
    /// this session open or its mute ended, or a timed mute's deadline if
    /// that is earlier (R-E3168; `store::HelmStore::seen_activity`'s
    /// per-session answer), or `None` when nothing is currently recorded — either
    /// because no client has ever opened the session, or because a client
    /// manually marked it unread (`store::HelmStore::clear_seen` DELETES
    /// the row rather than writing a sentinel, so the two cases are
    /// indistinguishable here on purpose: R-ZYMSN defines "unseen"
    /// from the absence of a stamp either way). Compared against
    /// `SessionInfo::effective_activity` on the CLIENT to decide whether
    /// the idle dot draws grey (seen) or blue (unseen output).
    ///
    /// ALWAYS serialized, `host_identity`'s shape and reason exactly: a
    /// client must be able to tell "this helm says never seen" (`null`) from
    /// "this helm predates the field" (key absent), because only the former
    /// may draw the unseen-blue dot and offer the read/unread toggle — an
    /// old helm's idle rows draw the SAME grey every other idle row does;
    /// what they lose is only the toggle and the possibility of the blue
    /// variant, never a distinct legacy colour.
    pub seen_activity_at: Option<i64>,
    /// The helm's wall-clock time (Unix seconds) of the latest seen mark
    /// taken while the session's host was connected with a current session
    /// list (R-S6QD9, R-E3168), or `None` when nothing is recorded, the record predates the helm
    /// keeping it, or no mark was taken in that state. A session whose latest activity
    /// is no newer than this reads as seen even when it is newer than
    /// `seen_activity_at` (R-ZYMSN): a supervisor publishes a working
    /// session's held activity late, dated by when it was sampled (R-QRGDS, R-3YG7J), and a
    /// stamp from before the mark must not light the unseen dot.
    ///
    /// Omitted when absent, unlike `seen_activity_at`: a record with no mark
    /// time compares on the activity stamp alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen_marked_at: Option<i64>,
    /// Shared helm pin membership. The sidebar partitions on this flag;
    /// the served sort stays intact for clients such as the quick switcher.
    pub pinned: bool,
    /// Shared manual position, absent for an unpinned row. Positions can tie
    /// while Replace keeps both source and replacement; clients break ties
    /// by host number, then bare session ID. The served sort ignores it.
    pub pin_position: Option<i64>,
    /// The helm-owned group this session belongs to. The listing's roster
    /// carries the group's name, order and collapse state once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<i64>,
    /// Helm-owned active mute. Older helms omit the field and read as unmuted.
    #[serde(default)]
    pub mute: Option<crate::SessionMute>,
    /// Helm-side activity key while the row is held in the second group.
    /// Clients use the served order and have no use for the frozen key.
    #[serde(skip)]
    pub activity_order_hold: Option<i64>,
    /// How far through this session's notifications every client of this
    /// helm has read (`store::HelmStore::notification_marks`): a
    /// notification whose sequence number is above it is unread, which
    /// decides whether the row's bell shouts and which entries its list sets
    /// apart (R-22CEA). Cleared notifications never reach the row at
    /// all: the helm's row builder drops them from `info.notifications`, so a row with
    /// none left shows no bell.
    #[serde(default)]
    pub notifications_read_through: u64,
    /// Whether the session's agent said it is blocked (`farhelm agent notify`) and nothing has cleared that since:
    /// the user switching to the session or typing into it, or the session ending, disappearing, stopping, restarting,
    /// being replaced or being deleted (R-KAMR0). A helm-owned fact beside the supervisor's report, never
    /// written into `info.status`, so lifecycle guards keep reading the raw status; the waiting presentation, the
    /// Activity order and the Waiting filter read the two together through
    /// [`SessionStatus::effectively_waiting`](crate::SessionStatus::effectively_waiting) ([`Self::effectively_waiting`]).
    /// Older helms omit the field and read as not blocked.
    #[serde(default)]
    pub blocked: bool,
    /// The most recent late success number per action (R-CN3XF).
    /// Even a successful Restart can leave the row otherwise unchanged.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub late_successes: std::collections::BTreeMap<crate::notices::LateAction, u64>,
}

impl SessionRow {
    /// Whether this row reads as waiting on the user: a waiting status from the supervisor, or a live or unclassified
    /// session whose agent said it is blocked ([`Self::blocked`]). Staleness is the caller's to weigh, as it is for the
    /// raw status.
    pub fn effectively_waiting(&self) -> bool {
        self.info.status.effectively_waiting(self.blocked)
    }
}

/// A helm-owned session group, shared across filtered lists and clients.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionGroup {
    pub id: i64,
    pub name: String,
    pub position: i64,
    pub collapsed: bool,
    pub members: u64,
}

/// The whole merged list, in the JSON shape `GET /api/sessions` answers
/// with: one array, its two counts, and whether a cap cut it.
///
/// `sessions`/`total`/`truncated` are the keys the UI has read since the
/// list first existed; `matching` arrived with filtering. There is no
/// cursor and no page size, by contract (R-BC26T).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionList {
    /// Every row of the view that satisfies the filter, in the requested
    /// order — cut at [`crate::LIST_SESSIONS_CAP`] only when `truncated` says so.
    pub sessions: Vec<SessionRow>,
    /// Eligible move destinations, in manual order regardless of the filter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<SessionGroup>,
    /// How many sessions the VIEW holds, filter or no filter — the
    /// denominator the UI's "N matching of M sessions" prints.
    ///
    /// Deliberately does not move when the user types: a denominator that
    /// tracked the filter would compare a number against itself. A cached row whose
    /// payload no longer decodes is in neither the rows nor this count: it
    /// is dropped at the read with a warning (`store::CachedRow`), so the
    /// counts always describe rows a client can see.
    pub total: u64,
    /// How many rows of the view satisfy the caller's filter, present
    /// exactly when a predicate is active (`!filter.is_empty()`).
    ///
    /// Equal to `sessions.len()` unless the cap cut the reply — the count
    /// is over the whole view, the array is what fits — so a client that
    /// prints "showing N of M matching" has both numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matching: Option<u64>,
    /// Whether the client is NOT looking at the whole view: some host's
    /// list was cut at the wire's cap (a fact kept with that host's cache,
    /// so it holds for a host that has since gone down and across a helm
    /// restart), or the merged, filtered, sorted array hit the cap. This is
    /// the one signal behind the cut-list notice (R-39S32);
    /// nothing else produces it.
    pub truncated: bool,
}

/// The client preference this helm remembers for every client at once
/// (R-0D2WF, R-QSAZ4): the chosen list order, session the user last
/// selected, compact-row choice, and structured-launch defaults. The live
/// reply adds a read-only history reset to the stored row.
///
/// Choice fields are `Option` because "never set" is a real state: the
/// client's default applies. `list_sort` is the bare `?sort=` word
/// (the helm's `parse_sort_key`), stored as the word rather than the enum so an
/// unset value has an honest representation; `last_selected` is a full
/// entry-bound session reference, valid for this helm's fleet only, which is
/// why the helm's own database and not client storage is where it belongs. A `PUT` sends a
/// `PreferencePatch` (helm), not this type: a patch has to tell "leave alone"
/// from "clear", and a plain `Option` cannot.
///
/// The remembered permission is a server-observed fact, unlike the
/// client-declared list fields. The helm writes them as side effects of
/// successful structured launches
/// (`record_create_history_with_destination`) — see that function's doc for why
/// origin-gating them to user-initiated launches matters. The wire route still
/// accepts them on `PUT` like the others (kept uniform with the rest of this
/// type rather than carved into a read-only exception), but no shipped
/// client sends it. Workspace-trust memory is retired: old wire writes are
/// accepted and ignored, and its retained database column is never read.
/// Host setup and removal confirmation choices are
/// helm-wide opt-outs: an explicit permanent answer is shared by every
/// client, while an unset field keeps asking. Feedback contact is a client
/// choice recorded only after a successful send, and explicit null forgets it.
/// Terminal link ownership is also helm-wide; an unset or unknown word selects
/// interception without changing file transfers or program URL forwarding.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    /// Minutes of inactivity before suspending a billed environment.
    /// Unset means 30 minutes. Zero turns it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_auto_suspend_minutes: Option<u32>,
    /// Where the user last created an environment of each provider that has
    /// several places to choose from, at most one per provider: the place the
    /// next one starts at. A provider with a single place has no entry, as
    /// there is nothing to remember.
    ///
    /// Maintained from the captured launch intent of admitted creates,
    /// including raw commands. A place whose host is gone stays listed until
    /// another launch replaces it, so a reader checks it against the places it
    /// offers. Forgetting that host's recent setups removes it (R-505C2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_places: Vec<crate::Place>,
    /// Changes when the helm forgets a container host's setups, even when
    /// another host is last used. Compare only within one running helm
    /// (R-28N2Z).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment_history_reset: Option<u64>,
    /// Only a saved `false` prevents the helm from updating eligible remote hosts without a window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_update_remote_hosts: Option<bool>,
    /// Only true authorizes desktop loopback tunnels; unset and false both disable them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tunnel_consent: Option<bool>,
    /// Missing on older preferences. Keep absence distinct from an explicit false (R-XAMK5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_claude_direct: Option<bool>,
    /// Shared dismissal of Claude's workspace-trust hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claude_trust_hint_dismissed: Option<bool>,
    /// Shared dismissals of each agent's workspace-trust hint. Unset
    /// and false both allow the hint, independently of the trust switch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex_trust_hint_dismissed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muse_trust_hint_dismissed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pi_trust_hint_dismissed: Option<bool>,
    /// Shared dismissal of the Antigravity trust hint, including for plain folders.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub antigravity_trust_hint_dismissed: Option<bool>,
    /// Shared dismissal of the Grok trust hint, separate from Grok's hook hint below.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grok_trust_hint_dismissed: Option<bool>,
    /// One dismissal per agent covers both the launcher prompt and the session hint. Unset means show them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grok_hook_hint_dismissed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub antigravity_hook_hint_dismissed: Option<bool>,
    /// Legacy dismissal value for the former startup Welcome card. Retained for wire compatibility after the
    /// desktop GUI stopped using it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_seen: Option<bool>,
    /// The newest build whose upgrade highlights this helm has shown or skipped.
    /// An existing helm without a record can show the running release on its first upgrade.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_whats_new_release: Option<String>,
    /// Shared choice for the upgrade highlights dialog. Unset uses the enabled default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_whats_new: Option<bool>,
    /// An explicit false opts this helm out of checking the signed announcement feed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_announcements: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_sort: Option<String>,
    /// Full entry-bound reference. A deleted entry or session may leave this
    /// stale; readers choose a fallback rather than treating it as routing authority.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_selected: Option<String>,
    /// Most recently visited full references, newest first and without duplicates.
    /// The helm maintains this from selection writes; clients cannot replace it.
    /// An upgrade starts empty even when a legacy last selection survives.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visit_history: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact: Option<bool>,
    /// The wire word for the permissions mode of the last successful
    /// structured launch (a `LaunchPermission` wire word, see
    /// the helm's `is_known_remembered_permissions_word`), or `None` when nothing is
    /// remembered. A word this build does not recognize reads back as
    /// `None` (see the helm store's `preferences` read) rather than being forwarded
    /// to a client that could not act on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remembered_permissions: Option<String>,
    /// Last explicitly launched prefix for each built-in agent type. An absent
    /// key means New should start without a wrapper for that type. Custom
    /// agents never appear here: one key cannot say which registration a
    /// prefix belongs to, so they use
    /// [`Self::remembered_custom_wrapper_prefixes`] instead, and the helm
    /// drops a legacy shared custom entry when it reads this map.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub remembered_wrapper_prefixes: std::collections::BTreeMap<crate::LaunchHarness, Vec<String>>,
    /// Last explicitly launched prefix for each registered custom agent, keyed
    /// by its catalog ID. An absent key means that registration starts without
    /// a wrapper. The helm keeps each prefix with its registration, so a
    /// deleted agent's entry disappears with it and a new registration under
    /// the same ID starts empty. Read both maps through
    /// [`Self::remembered_wrapper`] rather than picking one by hand.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub remembered_custom_wrapper_prefixes: std::collections::BTreeMap<String, Vec<String>>,
    /// Retired wire field. Reads are always unset; the historical database
    /// column is retained, but trust now comes from managed-checkout Settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remembered_workspace_trust: Option<bool>,
    /// Whether host removal skips its confirmation dialog for this helm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_host_remove_confirmation: Option<bool>,
    /// Whether host setup skips its confirmation dialog for this helm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_host_setup_confirmation: Option<bool>,
    /// Everyday session prompts may be skipped, but their guards still apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_session_confirmations: Option<bool>,
    /// Whether quick launches offer naming while the agent starts. Unset is enabled,
    /// so upgrading an existing helm has the same default as a fresh installation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_session_on_quick_launch: Option<bool>,
    /// Color each session's terminal frame with its host identity color.
    /// Unset stays off for fresh and upgraded helms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_terminal_frames: Option<bool>,
    /// Final extensions the desktop helm may open after saving a download.
    /// NULL uses the default policy; an empty string disables opening.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_extensions: Option<String>,
    /// One key or chord in the spelling accepted by [`crate::voice::VoiceShortcut`].
    /// Unset selects Right Option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_shortcut: Option<String>,
    /// Text to send with each recording. Unset uses [`crate::voice::DEFAULT_VOICE_PREAMBLE`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_preamble: Option<String>,
    /// A pinned CoreAudio input stays pinned while disconnected. Only an unset UID
    /// follows the system default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_input_device_uid: Option<String>,
    /// One shared template name, independent of any editor's saved fields.
    /// A missing or deleted name is handled as no quick launch by clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quick_launch_template: Option<String>,
    /// Shared physical digit bindings, independent of the quick-launch mark.
    /// Missing names are allowed so a stale binding can be repaired in Templates.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub template_shortcuts: std::collections::BTreeMap<String, String>,
    /// Contact from the last successful feedback send that opted into reuse.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_contact: Option<String>,
    /// Which terminal web-link clicks the client owns. None means intercept;
    /// file downloads and program-initiated URL forwarding are independent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_link_click: Option<String>,
    // The seven fields below hold the settings the old app kept per device.
    // The maintainer decided on 2026-11-13 that they become shared helm
    // preferences with the new desktop app, starting unset: nothing is
    // carried over from the old app's per-device storage.
    /// The window's appearance word: `system`, `dark` or `light`, the old
    /// app's words. Unset (and any word the helm does not know, which it
    /// reads back as unset) means `system`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appearance: Option<String>,
    /// The sidebar's resize width in whole logical pixels, within
    /// [`SIDEBAR_WIDTH_RANGE`] (R-VJJZA): the width with the
    /// 56px collapsed rail included, which keeps its meaning whether or not
    /// the rail is expanded (expanding adds 164px on screen, not here). Unset
    /// means the 396px default; the helm reads a stored value outside the
    /// range back as unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidebar_width: Option<u32>,
    /// Whether the host rail is expanded. Unset means collapsed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_rail_open: Option<bool>,
    /// The waiting sound switch (R-5SAXR). Unset means on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_waiting: Option<bool>,
    /// The approval-request sound switch. Unset means on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_approval: Option<bool>,
    /// The turn-finished sound switch. Unset means off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_turn_finished: Option<bool>,
    /// Terminal text size in points, within [`TERMINAL_TEXT_SIZE_RANGE`].
    /// Unset means 14; the helm reads a
    /// stored value outside the range back as unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_text_size: Option<u32>,
    /// Play a sound when a host asks for SSH sign-in. Unset means on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_ssh_sign_in: Option<bool>,
}

impl Preferences {
    /// The wrapper prefix New loads for an agent choice: the built-in type's
    /// entry, or, for a custom agent, the entry of the registration
    /// `custom_agent` names. A custom choice with no registration selected
    /// has no remembered prefix, because nothing says whose it would be.
    pub fn remembered_wrapper(
        &self,
        harness: crate::LaunchHarness,
        custom_agent: Option<&str>,
    ) -> Option<&[String]> {
        if harness.uses_custom_catalog() {
            custom_agent
                .and_then(|id| self.remembered_custom_wrapper_prefixes.get(id))
                .map(Vec::as_slice)
        } else {
            self.remembered_wrapper_prefixes
                .get(&harness)
                .map(Vec::as_slice)
        }
    }
}

/// The widths [`Preferences::sidebar_width`] may hold, in logical pixels
/// (R-VJJZA: the drag range of the sidebar's right edge).
/// The helm refuses a write outside it rather than clamping, so a client bug
/// shows up as a refused save instead of a silently different width.
pub const SIDEBAR_WIDTH_RANGE: std::ops::RangeInclusive<u32> = 296..=656;

/// The sizes [`Preferences::terminal_text_size`] may hold, in points: the
/// existing steps, every whole point size from 9 to 28 (R-WNZFC, the glyph
/// atlas; R-1G35Z says only "a fixed range").
/// Refused outside, like [`SIDEBAR_WIDTH_RANGE`].
pub const TERMINAL_TEXT_SIZE_RANGE: std::ops::RangeInclusive<u32> = 9..=28;

/// Valid enabled timeouts. The separate value zero disables idle suspension.
pub const IDLE_AUTO_SUSPEND_MINUTES_RANGE: std::ops::RangeInclusive<u32> = 5..=1440;

/// The helm and the Settings picker must agree when the preference is unset.
pub const DEFAULT_IDLE_AUTO_SUSPEND_MINUTES: u32 = 30;

// Host entries.

/// What the running helm can say about an unsuccessful sign-in. A refusal
/// doesn't establish which answer was wrong, or even that any was wrong.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SignInOutcome {
    Rejected,
    Cancelled,
    Expired,
}

/// Evidence from a completed connection attempt for the local GUI. An SSH
/// error can include an echoed answer (R-9AFPY), so Debug omits the payload.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConnectionFailure {
    /// Bounded, untrusted display text. Never interpret it as a command.
    pub detail: String,
    /// For the unavailable session card after sign-in. The command
    /// arguments belong only in host details (R-SD8RV).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_in: Option<String>,
    /// Only the wait for Retry survives a restart. Leave the outcome absent
    /// then and whenever SSH didn't give us enough evidence (R-K0SBY).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_in_outcome: Option<SignInOutcome>,
    /// For a lost connection, its incarnation at the time it was lost.
    /// Several reconnects can carry that one loss (R-FNM4N), and two
    /// different losses can have identical display text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loss_incarnation: Option<u64>,
}

impl std::fmt::Debug for ConnectionFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectionFailure").finish_non_exhaustive()
    }
}

/// The user's latest Retry while the host remains unreachable. Read this
/// separately from background activity (R-N2MWH).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RetryProbe {
    Running,
    Failed,
}

/// One registered host as `GET /api/hosts` reports it.
///
/// Flat rather than nested under a `registry`/`connection` split: every
/// consumer of this shape renders one row per host, and a split would only
/// make the common case — "name it and chip its state" — reach through two
/// objects.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HostView {
    pub id: i64,
    /// Agent discovery uses this captured entry identity; ordinary host JSON keeps
    /// its existing integer IDs and display labels.
    ///
    /// Helm-side only and never on the wire: the GUI sees an empty string.
    #[serde(skip)]
    pub entry_uuid: String,
    /// `"local"` for the one reserved row, `"ssh"` for a registered
    /// destination, `"tensorlake"` for a sandbox, or `"podman"` for a
    /// session-owned container Farhelm created. The
    /// distinction is not cosmetic: it is what tells a client which rows
    /// offer edit and remove at all, and what removing one does.
    pub kind: String,
    /// An ordinary SSH host whose route and host-key verification come from Tailscale.
    #[serde(default)]
    pub tailscale: bool,
    /// Session launch ownership changes the resource's lifecycle, not its
    /// inclusion in Hosts or its ordinary diagnostics and update eligibility.
    #[serde(default)]
    pub is_session_owned: bool,
    /// Public ownership/placement facts, without execution coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<crate::EnvironmentHostView>,
    /// This helm's cached Podman check of a host that can hold containers
    /// (the local row and ssh rows), so Settings → Containers follows a check
    /// through the hosts collection instead of polling. Left out of the JSON
    /// for hosts that cannot hold containers (a sandbox or a container).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_check: Option<ContainerCheckView>,
    /// `None` for the local row, always `Some` for an ssh row.
    pub destination: Option<String>,
    /// The stored optional alias, kept distinct from `name` so clients can
    /// edit it without trying to reverse the derived display label.
    pub alias: Option<String>,
    /// The helm's display-name rendering — the same string session rows
    /// carry in `host_name`, so a row and its host chip never disagree.
    pub name: String,
    /// The identity the REGISTRY holds for this host: the one recorded at
    /// first contact, or accepted by an adoption. `None` if the host has
    /// never been reached, or reports none at all.
    ///
    /// Deliberately not "what the host is reporting". During an
    /// identity-mismatch those are two different values, and the difference
    /// is the whole decision the user is being asked to make — the reported
    /// one rides `state` (as `identity-mismatch`'s `reported`), where it is
    /// paired with the `recorded` value it contradicts. A renderer that
    /// took this field for "what is out there" would show the dead install's
    /// identity beside a prompt about the new one.
    pub identity: Option<String>,
    pub remote_farhelm: Option<String>,
    pub remote_state_dir: Option<String>,
    /// Whether the host starts YOLO sessions without asking; `false` (ask first) until the
    /// user changes it. A row missing from the registry read reports that confirmation is
    /// required.
    pub yolo_without_asking: bool,
    /// Whether the helm carries out acting `farhelm` commands from this host's sessions
    /// without asking the user; `false` (ask first) until the user changes it. A row missing
    /// from the registry read reports that asking is required, like the YOLO setting.
    pub commands_without_asking: bool,
    /// Default-off authority for session actions confined to the requesting host.
    pub own_sessions_without_asking: bool,
    /// Browser permissions are independent of command authority and each other.
    pub links_without_asking: bool,
    pub local_links_without_asking: bool,
    /// Helm-owned identity choices, independent of the actor's connection.
    pub icon: crate::host_appearance::HostIcon,
    /// Identity tint only; connection and permission colors stay separate.
    pub color: crate::host_appearance::HostColor,
    pub state: HostStateView,
    /// Evidence for the previous attempt. Even `SignInNeeded` can arrive
    /// without it (R-K0SBY), so consumers need a fallback based on the phase alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_failure: Option<ConnectionFailure>,
    /// No report means nothing about reachability. An interrupted Retry
    /// leaves no result, and a successful one changes the phase instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_probe: Option<RetryProbe>,
    /// Which CONNECTION this host is on — an opaque, monotonic token that
    /// changes whenever the host's client does, including when it goes away.
    /// An older supervisor can establish a new incarnation by refusing our
    /// protocol, before a usable client exists.
    ///
    /// Served so a client can tell one connection to a host from the next
    /// without interpreting the state payload — the UI's provisioning panel
    /// binds a displayed plan to it, so a plan prepared against one
    /// connection is not left actionable on another. Opaque as a USAGE
    /// convention: compare it, never interpret it — the number is a counter
    /// over this helm's own connections and means nothing across a restart,
    /// which is exactly why a client must not persist one.
    ///
    /// `0` means the actor has yet to publish an incarnation.
    pub incarnation: u64,
    /// This helm's last observed Trash change, independent of session status.
    pub trash_epoch: u64,
    /// How the latest Resume of this host that carried a request tag
    /// ([`ResumeHostBody::request`]) ended, or `None` when no tagged Resume
    /// of it has ended since the helm started.
    ///
    /// It exists so that the client that sent a Resume can learn that
    /// Resume's own result after the reply bound has cut the reply short:
    /// past 20 seconds the route answers only that the change carries on,
    /// and `state` then shows where the host stands afterwards, not whether
    /// that Resume failed or why. A client matches the tag against the one
    /// it sent and ignores any other, so this says nothing to a client that
    /// sent none.
    ///
    /// Latest per host, kept only in the helm's memory: the next tagged
    /// Resume of the host replaces it, and a helm restart forgets it. A
    /// busy refusal is never recorded, since the sender sees that one in its
    /// reply and may retry it. Left out of the JSON when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wake_outcome: Option<WakeOutcome>,
    /// An SSH Remove or confirmed Forget that outlasted the helm's reply.
    /// Both actions share the slot so a retry can supersede either one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removal_outcome: Option<RemovalOutcome>,
    /// The named credentials this host's own settings select, for an ordinary
    /// SSH host only: `Some` for every such host (all-`None` choices included,
    /// which is what a host nobody has configured reads as), `None` for the
    /// local host and for environment hosts, whose credentials come from their
    /// recipe. Names only; no value ever rides this shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials: Option<HostCredentialsView>,
    /// Why the latest credential delivery to this host failed, while it stays
    /// failed: a nonfatal warning for any host with Farhelm-managed
    /// credentials (an ordinary SSH host's own choices or an environment's
    /// recipe). Setup can fail to deliver credentials before a connection exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_warning: Option<String>,
    /// The last successful setup or Update's warnings survive the run itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provisioning_warning: Option<crate::provisioning::ProvisioningWarning>,
    /// Saved mappings on an ordinary SSH host, including an empty list when
    /// none are configured. Environment hosts use their recipe instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outbound_tunnels: Option<Vec<crate::recipes::Tunnel>>,
    /// Status for the current SSH connection only. The saved list above
    /// stays available offline. Recipe status stays in the environment view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunnels: Option<crate::TunnelView>,
}

/// `PUT /api/hosts/{id}/tunnels` replaces an ordinary SSH host's entire list.
/// A missing list can't clear the mappings. Send `[]` to clear them.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct SaveHostTunnels {
    /// The installation the user edited. Explicit null matches only a host
    /// whose identity is still unknown at commit, just as for credentials.
    pub expected_identity: Option<String>,
    /// The helm checks the decoded list with [`crate::recipes::check_tunnels`].
    pub tunnels: Vec<crate::recipes::Tunnel>,
}

impl<'de> Deserialize<'de> for SaveHostTunnels {
    /// Require both field names even for a host awaiting first contact.
    /// Serde otherwise accepts positional arrays such as `[null, []]`.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Save {
            #[serde(deserialize_with = "Deserialize::deserialize")]
            expected_identity: Option<String>,
            #[serde(deserialize_with = "crate::recipes::host_tunnels")]
            tunnels: Vec<crate::recipes::Tunnel>,
        }
        let Save {
            expected_identity,
            tunnels,
        } = crate::object_only(deserializer)?;
        Ok(Self {
            expected_identity,
            tunnels,
        })
    }
}

/// An ordinary SSH host's credential choices as the helm reports them: the
/// same `None | API endpoint` per agent and optional GitHub token a recipe
/// offers, by catalog name.
///
/// Reuses the recipe's [`crate::recipes::EndpointView`], so a client renders
/// and edits a host's choices with the same pieces it uses for a recipe.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct HostCredentialsView {
    pub claude: Option<crate::recipes::EndpointView>,
    pub codex: Option<crate::recipes::EndpointView>,
    pub github_token_credential: Option<String>,
}

/// The body of `PUT /api/hosts/{id}/credentials`: an ordinary SSH host's
/// complete credential choices, replacing whatever it had.
///
/// A complete selection, like a recipe save: an absent or `null` choice is
/// `None` (no endpoint, no GitHub token), never "keep". Unknown fields are
/// refused, at the top level here and inside each endpoint by
/// [`crate::recipes::EndpointSave`], so a field a newer client sets is a
/// clear refusal rather than silently dropped. Validated with
/// [`crate::credentials::check_credential_selections`], the check recipes use.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SaveHostCredentials {
    /// The registry's [`HostView::identity`] when choosing credentials (R-KRECB).
    /// An explicit deserializer keeps serde from treating a missing field
    /// as `None`, which would let it match a host before first contact.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub expected_identity: Option<String>,
    pub claude: Option<crate::recipes::EndpointSave>,
    pub codex: Option<crate::recipes::EndpointSave>,
    pub github_token_credential: Option<String>,
}

/// The reply to a committed `PUT /api/hosts/{id}/credentials`.
///
/// The host view can already describe a later connection. Only `delivery`
/// says what happened to the choices this request saved (R-KRECB).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedHostCredentials {
    pub host: HostView,
    pub delivery: HostCredentialDelivery,
}

/// What the helm could establish about this save's delivery by the time it replied.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HostCredentialDelivery {
    /// The host received this selection, including any withdrawals.
    Confirmed,
    /// No live connection when the helm published the saved choices for delivery.
    /// This save sent nothing. The next connection picks up the stored choices
    /// for that installation (R-KRECB).
    Offline,
    /// No receipt for this selection (R-KRECB). The connection may have ended
    /// mid-delivery, a later save may have superseded these choices, or no file
    /// may have needed updating.
    Unconfirmed,
    /// Why the attempt failed to confirm delivery. Work still in progress at the reply bound can finish later
    /// (R-MBSGY), so the reason can describe a wait that expired.
    Failed(String),
}

impl HostView {
    /// The key the UI channel files the host with registry id `id` under in its hosts collection: the id in decimal,
    /// as the helm spells a numeric key. A session row names its host by that id (`SessionRow::host`), so this is how a
    /// client finds the row's host without parsing keys itself.
    pub fn key(id: i64) -> String {
        id.to_string()
    }

    /// Whether this is the helm's own machine: the one reserved row whose
    /// `kind` is `"local"`. One place for that spelling, so a client does not
    /// compare the wire's kind words itself.
    pub fn is_local(&self) -> bool {
        self.kind == "local"
    }
}

/// A reconnect has the host list but no command reply. It still needs
/// to name what is running, including a confirmed Forget after Remove.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RemovalAction {
    Remove,
    Forget,
}

impl RemovalAction {
    /// The deadline reply and a later snapshot describe the same work.
    pub fn progress(self) -> &'static str {
        match self {
            Self::Remove => "Removing this host is still in progress.",
            Self::Forget => "Forgetting this host is still in progress.",
        }
    }
}

/// The latest tagged removal to reach the reply deadline for this host.
/// Success removes the row. The helm keeps no history across restarts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemovalOutcome {
    pub action: RemovalAction,
    /// The sender picks a fresh `request` query value for every attempt.
    /// The host ID alone cannot distinguish two tries on the same row.
    pub request: String,
    /// Absent while work continues. A failure can reach the hosts list
    /// before the command reply, so clients must check both arrival orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The optional body of `POST /api/hosts/{id}/resume`.
///
/// It lives here, beside [`HostView`] and [`WakeOutcome`], rather than with
/// the launch bodies in [`crate::session_requests`], because its one field
/// is only meaningful as the key of [`HostView::wake_outcome`]: the two
/// halves of that contract change together. Suspend takes no body.
///
/// Every field defaults, so an absent body and `{}` both mean an untagged
/// Resume, which is what the hosts panel and the session controls send.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ResumeHostBody {
    /// A tag the sender chooses for this one Resume. When present, the helm
    /// publishes the Resume's terminal outcome under it in the host's
    /// [`HostView::wake_outcome`], whether or not the sender was still
    /// waiting for the reply. The helm treats it as opaque text and never
    /// checks it for uniqueness: a sender that wants to recognize its own
    /// outcome must pick a tag no other sender would.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
}

/// The terminal outcome of one tagged Resume, as [`HostView::wake_outcome`]
/// carries it: `{"request": "...", "result": "ready"}` or
/// `{"request": "...", "result": "failed", "reason": "..."}`.
///
/// Shaped like [`SshSignInCompletion`] (a tag plus a flattened, internally
/// tagged result), the other place the helm publishes a finished operation's
/// outcome for a client that may have stopped waiting for it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WakeOutcome {
    /// The [`ResumeHostBody::request`] the Resume carried, verbatim.
    pub request: String,
    #[serde(flatten)]
    pub outcome: WakeResult,
}

/// How a tagged Resume ended.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "result", rename_all = "kebab-case")]
pub enum WakeResult {
    /// The provider confirmed the host resumed (or found it already
    /// running). This says nothing about the host's connection, which
    /// follows separately in [`HostView::state`].
    Ready,
    /// The Resume failed or was refused. `reason` is the same text the
    /// route's error reply would have carried, meant for display.
    Failed { reason: String },
}

/// Only the opaque target that came with the displayed warning authorizes a
/// change. The same host id in the path can now reach a different account.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnableLingeringRequest {
    pub target: String,
}

/// One host's Podman check as `GET /api/hosts` reports it: the readiness part
/// of the helm's cached observation, never its executable path or proxy
/// values. A duplicate Farhelm ID adds raw fields for the GUI alongside the
/// plain reason. Other checks omit `duplicate_identity`.
///
/// The cache is process-local, so a helm that has not checked the host since
/// it started reports `checked_at: null` with `usable: false`. The connection
/// state can already rule out new work even without a completed check.
/// Reading this never schedules a check. Asking for one does, as
/// `POST /api/hosts/{id}/podman-probe` does, and so does work that finds no
/// fresh check in the cache: a launch or a reconnect to a container session,
/// a recipe's Rebuild or preparation at the place, and container lifecycle
/// work.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContainerCheckView {
    /// Identifies the last finished check within this helm. Two checks can
    /// finish in one second and the UI can miss the intervening busy state.
    #[serde(default)]
    pub check_id: Option<u64>,
    /// When the latest finished check for the host's current address ended,
    /// in Unix seconds. A retargeted host has no result until checked again.
    pub checked_at: Option<u64>,
    /// A check of this host is running now. The previous result, if any,
    /// stays in the other fields until the running one finishes.
    pub refreshing: bool,
    /// The latest finished check and current host state allow new work.
    pub usable: bool,
    /// Why the check or current host state prevents new work.
    pub reason: Option<String>,
    /// Only for the Farhelm ID conflict. Leave this absent for Podman account checks (R-PD32Z).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_identity: Option<DuplicateIdentityRefusal>,
    /// The command an administrator can run on the host to turn lingering on
    /// for the account there. Present only for a usable host whose last known
    /// setting was off, where sessions may end when the account's last login
    /// ends (R-8A4M7), so its presence is the warning. The helm builds
    /// it, and an account name that is not a plain one shows as `<account>`.
    pub lingering_command: Option<String>,
    /// Present with the command. Send this exact value on a press, even if
    /// another check has replaced the host's entry since the last frame.
    pub lingering_target: Option<String>,
    /// The warning comes from an earlier check of the same machine and account.
    #[serde(default)]
    pub lingering_unverified: bool,
}

/// How one host's `HostState` (the helm's connection state) crosses the REST boundary.
///
/// Internally tagged by `phase`, whose values are exactly
/// the helm's `HostState::phase`'s stable labels — the same strings the diagnostic
/// trail logs. That equality is deliberate and load-bearing: a UI chip, a
/// log line, and this JSON must key off ONE vocabulary, or a state that
/// gains a payload field starts reading as a different phase somewhere.
///
/// Every variant carries its own evidence rather than a shared error
/// string, because R-0GZCQ requires errors to be actionable: "unreachable"
/// and "the host runs an older farhelm" call for opposite responses, and a
/// renderer cannot invent the difference from prose.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "phase")]
pub enum HostStateView {
    /// Inside the active-retry window, including the wait between attempts.
    #[serde(rename = "connecting")]
    Connecting {
        attempt: u32,
        /// Closed vocabulary for the currently observed boundary; no live SSH output.
        stage: ConnectionStage,
        last_error: Option<String>,
    },
    /// Read the cause to choose a remedy independently of the retry phase (R-HJNNB).
    #[serde(rename = "unreachable-reprobing")]
    Unreachable {
        /// The UI offers different remedies for `crate::http::LOCAL_SUPERVISOR_NOT_RUNNING`
        /// and `crate::http::REMOTE_SUPERVISOR_STOPPED`. Other failures carry the transport error.
        cause: String,
        last_error: String,
    },
    #[serde(rename = "connected")]
    Connected {
        identity: Option<String>,
        build_version: String,
        /// Whether the peer's parseable build is older than this helm's
        /// build. `false` also represents an unknown age when either side
        /// does not publish a valid semantic version.
        old_version: bool,
        /// Whether the peer's parseable build is NEWER than this helm's: the
        /// host list labels such a host "too new" (R-15A3P) and Update
        /// refuses it, since an Update would install
        /// this helm's older build over it. `false` also represents an
        /// unknown age, as for `old_version`.
        newer_version: bool,
        refresh: RefreshView,
    },
    /// Refused at the hello: both versions are named so the user can see
    /// WHICH side is behind, and `remediation` is the sentence to act on.
    #[serde(rename = "version-skew")]
    VersionSkew {
        peer_protocol: u32,
        peer_build: String,
        our_protocol: u32,
        our_build: String,
        remediation: String,
        /// The tag of another Farhelm that manages this host, as far as the
        /// helm knows. `remediation` names it too; this is for the places
        /// that word their own sentence (R-B6TC1).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        other_manager: Option<String>,
    },
    /// Frozen awaiting a user decision: adopt the reported identity
    /// (`POST /api/hosts/{id}/adopt`) or fix the destination. Nothing is
    /// connected and nothing is written while this holds.
    #[serde(rename = "identity-mismatch")]
    IdentityMismatch { recorded: String, reported: String },
    /// SSH asked a question and sign-in ended. Retry starts a new sign-in.
    #[serde(rename = "sign-in-needed")]
    SignInNeeded,
    /// Frozen at an ownership refusal. The identity scopes a Take over
    /// answer to this supervisor even if the host is reached by an alias.
    #[serde(rename = "owned-elsewhere")]
    OwnedElsewhere {
        host_identity: String,
        owner: crate::HelmOwnerRefusal,
        /// When this helm first observed the current suspension in progress,
        /// in Unix milliseconds. Retry can discover it while the ownership
        /// refusal still applies. It says nothing about who asked or whether
        /// the suspension has finished.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        suspending_observed_at: Option<i64>,
    },
    /// Frozen because the destination answered without an identity at all
    /// while this entry has one on record — so there is nothing to compare
    /// and, deliberately, nothing to adopt.
    ///
    /// A renderer must NOT offer the adopt verb here (it would be refused,
    /// and the offer itself would be a lie about what is on the table): the
    /// remedies are fixing the host so it reports its identity, retargeting
    /// the entry, or removing it. Re-probed automatically, so a host that
    /// starts identifying itself again recovers unaided.
    #[serde(rename = "identity-unverified")]
    IdentityUnverified { recorded: String },
    /// The reported Farhelm ID matched the one recorded for `twin` at the
    /// failed attempt. Cloned machines can share an ID, and the holder can
    /// change before Retry. Check the current readable host list for the ID
    /// before naming a holder or suggesting a removal (R-JWFRY).
    #[serde(rename = "duplicate")]
    Duplicate { twin: i64, identity: String },
    /// A transition, including a suspension first observed at the provider.
    /// Exactly one unix-ms timestamp is set (R-43KJ4). Only a request time means
    /// Farhelm initiated the change. Neither timestamp confirms completion.
    #[serde(rename = "environment-changing")]
    EnvironmentChanging {
        starting: bool,
        direction: crate::LifecycleDirection,
        requested_at: Option<i64>,
        observed_at: Option<i64>,
    },
    /// A disposable environment whose reported suspension prevents a supervisor
    /// dial. This includes paused Podman containers and Tensorlake sandboxes
    /// that are suspended or failed to resume.
    /// `observed_at` records when the helm noticed the current suspension, in
    /// Unix milliseconds. `suspended_by_farhelm_at` is the confirmed completion
    /// time of Farhelm's own Suspend, when known, in the same units. A saved
    /// time can outlive a restart even when its cause is unknown.
    /// `resume_failed` describes a provider-reported failed resume. Farhelm
    /// supplies a fallback message when Tensorlake gives no reason.
    #[serde(rename = "suspended")]
    Suspended {
        observed_at: i64,
        suspended_by_farhelm_at: Option<i64>,
        #[serde(default)]
        suspend_cause: crate::SuspendCause,
        resume_failed: Option<String>,
    },
    /// Stopped retains files without pretending paused processes survive.
    /// Resume can always be offered (R-JXX48): only a provider that answered reports it.
    #[serde(rename = "stopped")]
    Stopped { start_failed: Option<String> },
    /// No actor is running for this row — it retired with its registry row,
    /// or its task panicked. Reported rather than hidden so an operation
    /// refused against it has something honest to name.
    #[serde(rename = "retired")]
    Retired { reason: String },
    /// The host's sandbox or container is being destroyed; `failure` is the
    /// provider's reason when that failed and waits for Retry.
    #[serde(rename = "deleting")]
    Deleting { failure: Option<String> },
}

impl HostStateView {
    /// This state's stable phase label — the same strings
    /// the helm's `HostState::phase` produces and the same strings the `#[serde(
    /// rename)]`s above put on the wire.
    ///
    /// A third spelling of one vocabulary, which this type's own docs warn
    /// against, and it earns the exception by being the only way a
    /// non-serializing consumer can reach the word. The agent relay needs
    /// the label as a Rust string (`crate::agent_requests`), and the
    /// alternatives were worse: re-deriving it from the manager's snapshot
    /// would bypass the view every other surface renders from, and
    /// round-tripping through `serde_json` to read a tag back out is a
    /// vocabulary coupling expressed as an allocation. What keeps the copy
    /// honest is `phase_matches_the_serialized_tag`, which compares this
    /// function's answer to the encoder's for every variant.
    pub fn phase(&self) -> &'static str {
        match self {
            HostStateView::Connecting { .. } => "connecting",
            HostStateView::Unreachable { .. } => "unreachable-reprobing",
            HostStateView::Connected { .. } => "connected",
            HostStateView::VersionSkew { .. } => "version-skew",
            HostStateView::IdentityMismatch { .. } => "identity-mismatch",
            HostStateView::SignInNeeded => "sign-in-needed",
            HostStateView::OwnedElsewhere { .. } => "owned-elsewhere",
            HostStateView::IdentityUnverified { .. } => "identity-unverified",
            HostStateView::Duplicate { .. } => "duplicate",
            HostStateView::EnvironmentChanging { .. } => "environment-changing",
            HostStateView::Suspended { .. } => "suspended",
            HostStateView::Stopped { .. } => "stopped",
            HostStateView::Retired { .. } => "retired",
            HostStateView::Deleting { .. } => "deleting",
        }
    }
}

/// How a connected host's most recent cache refresh went.
///
/// Beside the connection rather than inside it, mirroring
/// the manager's `RefreshHealth`: a failed refresh does not disconnect a host, and
/// collapsing the two would make a host that is answering perfectly well
/// read as unreachable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status")]
pub enum RefreshView {
    /// Connected, but the helm has not kept a refresh of this connection yet.
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "ok")]
    Ok { sessions: usize },
    /// A refresh failed, and the helm has kept none since; the PREVIOUS cache
    /// is still in place, so this host's rows are still listed.
    #[serde(rename = "failed")]
    Failed { error: String },
}

/// The last connection boundary actually observed during one attempt.
///
/// These are stable REST vocabulary, not inferred diagnoses: opening SSH's
/// pipes alone cannot establish that a remote supervisor is listening.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConnectionStage {
    /// No attempt is running yet, or the retry's backoff has not elapsed.
    WaitingToConnect,
    /// SSH has started, but no evidence yet establishes a remote supervisor connection.
    ConnectingToHost,
    /// An SSH sign-in question is open. Only the Questions collection carries its text.
    WaitingForSignIn,
    /// The local supervisor socket has not accepted the connection yet.
    ConnectingToSupervisor,
    /// A supervisor socket accepted the connection; its hello is still outstanding.
    WaitingForHello,
    /// Hello succeeded; identity recording and browser-link setup share this final stage.
    SettingUp,
}

/// The desktop uses distinct wording for the two shared connections.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum SshConnectionPurpose {
    Sessions,
    Setup,
}

/// A registered host can announce its question on a row. An Add host question instead belongs to one checking
/// attempt in the dialog that requested it. Flattening keeps the registered host's existing wire field.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum SshQuestionTarget {
    Host { host: i64 },
    Draft { draft: String },
}

impl SshQuestionTarget {
    /// The registry id only when the question already has a host that can draw an attention row.
    pub fn host(&self) -> Option<i64> {
        match self {
            Self::Host { host } => Some(*host),
            Self::Draft { .. } => None,
        }
    }
}

/// One outstanding question from SSH. A fresh id on each request prevents an old answer reaching a later question.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SshQuestion {
    pub id: String,
    /// Shared by the successive questions of this SSH process. Only the question id accepts a reply.
    pub attempt: String,
    #[serde(flatten)]
    pub target: SshQuestionTarget,
    pub purpose: SshConnectionPurpose,
    /// This question comes from the first dial of a host registered when the helm started.
    /// The desktop also requires an untouched window before it can focus the answer field.
    #[serde(default)]
    pub startup: bool,
    /// The address being signed in to, when it is one the user typed for a registered host and Farhelm has not
    /// saved. Absent for every question about a host's stored address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_address: Option<String>,
    /// Host-supplied text, with original line breaks. The view escapes it before presenting it. With a `link`, this is
    /// Farhelm's own explanation instead.
    pub prompt: String,
    /// First question taking an answer in this attempt. Notices don't count.
    #[serde(default)]
    pub first_prompt: bool,
    /// SSH has already asked this exact question and received an answer
    /// in this attempt. A jump host and the target can ask alike.
    #[serde(default)]
    pub repeated_prompt: bool,
    /// A notice has no answer, only Cancel, and goes once SSH no longer waits for what it names. There are two kinds: a
    /// security-key touch, and with a `link`, Tailscale's browser check.
    pub notice: bool,
    /// The address of a browser check that Tailscale wants before it lets the user in (R-REZPK). It was sent by the
    /// host, so it is untrusted text like `prompt` and vouches for nothing. It has a field of its own because the view
    /// must never look for links in `prompt`, where a host could put any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Display time in Unix milliseconds. The helm owns the actual monotonic expiry.
    pub expires_at: i64,
}

/// The attempt ID links this pending reply to its eventual completion (R-X5NMP).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingSshSignIn {
    pub attempt: String,
}

/// A bounded, ephemeral result of an SSH preflight that returned pending to its UI command. A success means the
/// setup socket answered after authentication, so the normal batch planning route can now be used.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SshSignInCompletion {
    pub attempt: String,
    #[serde(flatten)]
    pub outcome: SshSignInOutcome,
}

/// Omit the failure reason from Debug, including through the enclosing completion,
/// because SSH can echo an answer there (R-9AFPY).
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "result", rename_all = "kebab-case")]
pub enum SshSignInOutcome {
    Ready,
    /// The user cancelled a registered host's planning check and SSH stopped without
    /// connecting (R-1AZV3). Keep the reason for an address editor sharing the check
    /// (R-17698). Expiry has its own diagnostic in Failed.
    Cancelled {
        reason: String,
    },
    Failed {
        reason: String,
    },
}

impl std::fmt::Debug for SshSignInOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ready => f.write_str("Ready"),
            Self::Cancelled { .. } => f.debug_struct("Cancelled").finish_non_exhaustive(),
            Self::Failed { .. } => f.debug_struct("Failed").finish_non_exhaustive(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window must be able to discard exactly this wait without looking for
    /// cancellation in a failed attempt's diagnostic, which can include host text.
    #[test]
    fn cancelled_setup_sign_in_round_trips_in_a_push() {
        use serde_json::{from_value, json, to_value};
        let completion = SshSignInCompletion {
            attempt: "attempt-1".into(),
            outcome: SshSignInOutcome::Cancelled {
                reason: "fixture echo".into(),
            },
        };
        let value = to_value(&completion).unwrap();
        assert_eq!(
            value,
            json!({"attempt":"attempt-1", "result":"cancelled", "reason":"fixture echo"})
        );
        let push = json!({
            "type": "changes", "collection": "ssh_sign_in_completions",
            "meta": {"availability":{"state":"available"}, "order":["attempt-1"]},
            "upsert": [{"key":"attempt-1", "value":value}],
        });
        let message: ServerMessage = from_value(push.clone()).unwrap();
        assert_eq!(to_value(&message).unwrap(), push);
        let ServerMessage::Changes(changes) = message else {
            panic!("expected a collection change");
        };
        assert_eq!(changes.collection, Collection::SshSignInCompletions);
        assert_eq!(
            from_value::<SshSignInCompletion>(changes.upsert[0].value.clone()).unwrap(),
            completion
        );
        assert!(!format!("{completion:?}").contains("fixture echo"));
    }

    /// An older saved timestamp says nothing about who asked for the
    /// suspension. Keep the distinction when reading and writing a host.
    #[test]
    fn suspended_host_preserves_unknown_cause() {
        use serde_json::{from_value, json, to_value};
        let mut host = json!({
            "phase": "suspended", "observed_at": 12, "suspended_by_farhelm_at": 10
        });
        for cause in [None, Some("user"), Some("stop-and-suspend"), Some("idle")] {
            if let Some(word) = cause {
                host["suspend_cause"] = json!(word);
            }
            let view: HostStateView = from_value(host.clone()).unwrap();
            let sent = to_value(view).unwrap();
            assert_eq!(sent["suspended_by_farhelm_at"], 10);
            assert_eq!(sent["suspend_cause"], cause.unwrap_or("unknown"));
        }
    }

    /// A partial or misunderstood save must never grant access or clear
    /// mappings. Both an explicit unknown identity and an empty list are valid.
    #[test]
    fn host_tunnel_saves_require_identity_and_a_complete_strict_list() {
        use serde_json::{from_value, json, to_value};
        let tunnel = json!({"sandbox_port": 8080, "host": "localhost", "port": 80});
        for body in [
            json!({"expected_identity": null, "tunnels": []}),
            json!({"expected_identity": "install", "tunnels": [tunnel]}),
        ] {
            let save: SaveHostTunnels = from_value(body.clone()).unwrap();
            assert_eq!(to_value(save).unwrap(), body);
        }
        for body in [
            json!({"tunnels": []}),
            json!({"expected_identity": null}),
            json!({"expected_identity": null, "tunnels": [], "extra": true}),
            json!({"expected_identity": null, "tunnels": [
                {"sandbox_port": 8080, "host": "localhost", "port": 80, "extra": true}
            ]}),
            json!([null, []]),
            json!({"expected_identity": null, "tunnels": [[8080, "localhost", 80]]}),
        ] {
            assert!(
                from_value::<SaveHostTunnels>(body.clone()).is_err(),
                "{body}"
            );
        }
    }

    /// A host may have no installation on record yet. That choice of target must survive a round trip, and a
    /// client that supplies no target at all must never be taken to have made it (R-KRECB).
    #[test]
    fn host_credential_saves_require_an_explicit_identity_even_when_unknown() {
        for identity in [serde_json::Value::Null, serde_json::json!("install")] {
            let body = serde_json::json!({ "expected_identity": identity });
            let save: SaveHostCredentials = serde_json::from_value(body).unwrap();
            let encoded = serde_json::to_value(save).unwrap();
            assert_eq!(encoded.get("expected_identity"), Some(&identity));
        }
        assert!(serde_json::from_value::<SaveHostCredentials>(serde_json::json!({})).is_err());
    }

    /// A recording report carries only the host or an explicit release.
    /// The audio belongs to the attachment upload and the channel owes no command reply.
    #[test]
    fn voice_recording_reports_only_the_host_or_null() {
        for host in [Some(42), None] {
            let message = ClientMessage::VoiceRecording { host };
            let wire = serde_json::json!({"type": "voice_recording", "host": host});
            assert_eq!(serde_json::to_value(&message).unwrap(), wire);
            assert_eq!(
                serde_json::from_value::<ClientMessage>(wire).unwrap(),
                message
            );
        }
    }

    /// A command with the original envelope keeps ordered scheduling and its original wire shape.
    /// Only an explicitly unordered command adds a field.
    #[test]
    fn ordered_commands_keep_the_original_envelope() {
        let original = serde_json::json!({ "id": 1, "method": "GET", "path": "/api/hosts" });
        let mut command: Command = serde_json::from_value(original.clone()).unwrap();
        assert_eq!(command.lane, Lane::Ordered);
        assert_eq!(serde_json::to_value(&command).unwrap(), original);

        command.lane = Lane::Unordered;
        let wire = serde_json::to_value(&command).unwrap();
        assert_eq!(wire["lane"], "unordered");
        assert_eq!(serde_json::from_value::<Command>(wire).unwrap(), command);
    }

    /// Debugging the whole channel message must keep the request ID and route without printing a credential body.
    /// The helm still receives the body through serde.
    #[test]
    fn command_debug_omits_the_request_body() {
        let body = serde_json::json!({ "token": "sample-private-token" });
        let command = Command {
            id: 42,
            method: Method::Post,
            path: ApiPath::api(&["credentials"]).unwrap(),
            body: Some(body.clone()),
            lane: Lane::Ordered,
        };
        let serialized = serde_json::to_value(&command).unwrap();
        assert_eq!(serialized["body"], body);

        let debug = format!("{:?}", ClientMessage::Command(command));
        assert!(debug.contains("id: 42") && debug.contains("/api/credentials"));
        assert!(!debug.contains("sample-private-token") && !debug.contains("body:"));
    }

    /// An older snapshot carries no evidence of a refusal. In particular
    /// it can't justify showing the retry notice above a question.
    #[test]
    fn missing_sign_in_evidence_does_not_invent_a_refusal_or_repeat() {
        let failure: ConnectionFailure = serde_json::from_value(serde_json::json!({
            "detail": "SSH sign-in",
            "sign_in": "Permission denied"
        }))
        .unwrap();
        assert_eq!(failure.sign_in_outcome, None);
        let question: SshQuestion = serde_json::from_value(serde_json::json!({
            "id": "q", "attempt": "a", "host": 1, "purpose": "sessions",
            "prompt": "Code:", "notice": false, "expires_at": 1
        }))
        .unwrap();
        assert!(!question.first_prompt && !question.repeated_prompt);
    }

    /// The GUI must receive SSH's error even if it echoes an answer. Debug
    /// must omit it both before and after the channel turns it into JSON.
    #[test]
    fn connection_failure_is_private_in_debug_including_channel_payloads() {
        let failure = ConnectionFailure {
            detail: "private-ssh-error".into(),
            sign_in: Some("private-ssh-error".into()),
            sign_in_outcome: Some(SignInOutcome::Rejected),
            loss_incarnation: None,
        };
        let value = serde_json::json!({ "connection_failure": failure });
        assert_eq!(value["connection_failure"]["sign_in_outcome"], "rejected");
        assert_eq!(value["connection_failure"]["detail"], failure.detail);
        assert!(!format!("{failure:?}").contains(&failure.detail));
        let entry = KeyedEntry {
            key: "1".into(),
            value: value.clone(),
        };
        let reply = ServerMessage::Reply(Reply {
            id: 1,
            status: 200,
            markers: vec![],
            duplicate_identity: None,
            body: Some(value),
        });
        assert!(!format!("{entry:?} {reply:?}").contains(&failure.detail));
    }

    /// The method's JSON spelling is wire format: the helm shipped before it
    /// was an enum and decoded these exact strings, so a renamed variant or a
    /// different `rename_all` would silently break every command. Pins each
    /// method's spelling both ways, that `as_str` agrees with serde, and that
    /// decoding is case-sensitive and closed: anything else must fail to
    /// decode, which is what makes the helm close the channel on it.
    #[test]
    fn each_method_round_trips_through_its_uppercase_spelling() {
        for (method, spelling) in [
            (Method::Get, "GET"),
            (Method::Post, "POST"),
            (Method::Put, "PUT"),
            (Method::Delete, "DELETE"),
            (Method::Patch, "PATCH"),
        ] {
            let json = serde_json::Value::String(spelling.to_string());
            assert_eq!(serde_json::to_value(method).unwrap(), json);
            assert_eq!(serde_json::from_value::<Method>(json).unwrap(), method);
            assert_eq!(method.as_str(), spelling);
        }
        for foreign in ["get", "Put", "OPTIONS", ""] {
            assert!(
                serde_json::from_value::<Method>(serde_json::Value::String(foreign.into()))
                    .is_err(),
                "{foreign:?} is not a method"
            );
        }
    }

    /// The open session rides the session list outside its query, and both
    /// halves of that are wire format: the GUI names the session in its query
    /// as `selected`, and the helm names the entry it carries for that reason
    /// as `selected_outside_query` in the collection's metadata, or says it
    /// could not because its host's cut list left it out (`selected_cut`).
    /// Pins those spellings, that each round-trips, and that each is left off
    /// the wire when unset, so a query or a collection without one is exactly
    /// what it was before the fields existed and a message from before them
    /// decodes.
    #[test]
    fn the_selected_session_fields_round_trip_and_are_omitted_when_unset() {
        let query = SessionQuery {
            status: Some("idle".into()),
            selected: Some("entry:fh-1".into()),
            ..SessionQuery::default()
        };
        let json = serde_json::json!({ "status": "idle", "selected": "entry:fh-1" });
        assert_eq!(serde_json::to_value(&query).unwrap(), json);
        assert_eq!(serde_json::from_value::<SessionQuery>(json).unwrap(), query);
        assert_eq!(
            serde_json::to_value(SessionQuery::default()).unwrap(),
            serde_json::json!({})
        );

        let meta = CollectionMeta {
            availability: Availability::Available,
            order: vec!["listed".into()],
            counts: Some(ListCounts {
                total: 2,
                matching: Some(1),
                truncated: false,
            }),
            selected_outside_query: Some("carried".into()),
            session_groups: Vec::new(),
            late_rename: None,
            selected_cut: false,
        };
        let json = serde_json::json!({
            "availability": { "state": "available" },
            "order": ["listed"],
            "counts": { "total": 2, "matching": 1, "truncated": false },
            "selected_outside_query": "carried",
        });
        assert_eq!(serde_json::to_value(&meta).unwrap(), json);
        assert_eq!(
            serde_json::from_value::<CollectionMeta>(json).unwrap(),
            meta
        );

        let unflagged = CollectionMeta {
            selected_outside_query: None,
            ..meta
        };
        let json = serde_json::json!({
            "availability": { "state": "available" },
            "order": ["listed"],
            "counts": { "total": 2, "matching": 1, "truncated": false },
        });
        assert_eq!(serde_json::to_value(&unflagged).unwrap(), json);
        assert_eq!(
            serde_json::from_value::<CollectionMeta>(json).unwrap(),
            unflagged
        );

        let cut = CollectionMeta {
            selected_cut: true,
            ..unflagged
        };
        let json = serde_json::json!({
            "availability": { "state": "available" },
            "order": ["listed"],
            "counts": { "total": 2, "matching": 1, "truncated": false },
            "selected_cut": true,
        });
        assert_eq!(serde_json::to_value(&cut).unwrap(), json);
        assert_eq!(serde_json::from_value::<CollectionMeta>(json).unwrap(), cut);
    }

    /// Each marker stands for one helm header with one value, and the GUI
    /// branches on the marker (the launcher asks its YOLO question on
    /// [`HelmMarker::YoloConfirmation`]), so a marker paired with the wrong
    /// header would make the GUI act on the wrong refusal or miss the right
    /// one. Pins, in literal bytes as `crate::http`'s module docs ask, each
    /// marker's header and value, its wire word, and that [`HelmMarker::ALL`]
    /// lists every one of them once, in the order a reply carries them.
    #[test]
    fn each_marker_is_one_helm_header_and_value_with_its_own_wire_word() {
        let expected = [
            (
                HelmMarker::Precondition,
                "x-farhelm-precondition",
                "incarnation",
                "precondition",
            ),
            (
                HelmMarker::CreateUnaccepted,
                "x-farhelm-create-outcome",
                "definitely-unaccepted",
                "create_unaccepted",
            ),
            (
                HelmMarker::YoloConfirmation,
                "x-farhelm-yolo-confirmation",
                "confirmation-required",
                "yolo_confirmation",
            ),
            (
                HelmMarker::RemoveHostInstead,
                "x-farhelm-uninstall-remedy",
                "remove-host",
                "remove_host_instead",
            ),
            (
                HelmMarker::CheckForgetHost,
                "x-farhelm-remove-remedy",
                "check-forget",
                "check_forget_host",
            ),
            (
                HelmMarker::RemovalContinues,
                "x-farhelm-removal-timeout",
                "helm-reply-bound",
                "removal_continues",
            ),
            (
                HelmMarker::HostBusy,
                "x-farhelm-host-busy",
                "operation-in-progress",
                "host_busy",
            ),
            (
                HelmMarker::EnvironmentUnasked,
                "x-farhelm-environment-unasked",
                "nothing-decided",
                "environment_unasked",
            ),
            (
                HelmMarker::DeleteConfirmUnconditional,
                "x-farhelm-delete-confirm-unconditional",
                "confirmation-required",
                "delete_confirm_unconditional",
            ),
            (
                HelmMarker::DeleteConfirmForce,
                "x-farhelm-delete-confirm-force",
                "confirmation-required",
                "delete_confirm_force",
            ),
            (
                HelmMarker::RecipeCaptureConfirmation,
                "x-farhelm-recipe-capture-confirmation",
                "confirmation-required",
                "recipe_capture_confirmation",
            ),
            (
                HelmMarker::RecipeInUse,
                "x-farhelm-recipe-in-use",
                "hosts-listed",
                "recipe_in_use",
            ),
            (
                HelmMarker::TensorlakeForget,
                "x-farhelm-tensorlake-forget",
                "deletion-unconfirmed",
                "tensorlake_forget",
            ),
            (
                HelmMarker::StopAndSuspendReplyBound,
                "x-farhelm-stop-and-suspend-timeout",
                "helm-reply-bound",
                "stop_and_suspend_reply_bound",
            ),
            (
                HelmMarker::StopAndSuspendSuspendFailed,
                "x-farhelm-stop-and-suspend-suspend-failed",
                "stop-complete",
                "stop_and_suspend_suspend_failed",
            ),
            (
                HelmMarker::StopAndSuspendCleanupIncomplete,
                "x-farhelm-stop-and-suspend-cleanup-incomplete",
                "suspension-skipped",
                "stop_and_suspend_cleanup_incomplete",
            ),
            (
                HelmMarker::ReplacementExists,
                "x-farhelm-replacement",
                "exists",
                "replacement_exists",
            ),
            (
                HelmMarker::HostReplyBound,
                "x-farhelm-reply-bound",
                "helm-reply-bound",
                "host_reply_bound",
            ),
            (
                HelmMarker::RestartUnconfirmed,
                "x-farhelm-restart",
                "unconfirmed",
                "restart_unconfirmed",
            ),
            (
                HelmMarker::RestartRegistrationMissing,
                "x-farhelm-restart-registration",
                "missing",
                "restart_registration_missing",
            ),
        ];
        assert_eq!(
            HelmMarker::ALL.to_vec(),
            expected
                .iter()
                .map(|(marker, ..)| *marker)
                .collect::<Vec<_>>(),
            "ALL lists every marker once, in reply order"
        );
        for (marker, name, value, word) in expected {
            assert_eq!(marker.header(), (name, value), "{marker:?}");
            let json = serde_json::Value::String(word.to_string());
            assert_eq!(serde_json::to_value(marker).unwrap(), json);
            assert_eq!(serde_json::from_value::<HelmMarker>(json).unwrap(), marker);
        }
    }

    /// The GUI needs the original ID and names to escape each value once.
    /// The channel preserves them separately from the plain refusal, while
    /// diagnostics disclose neither source of host text.
    #[test]
    fn a_duplicate_refusal_survives_the_channel_but_stays_out_of_debug() {
        use serde_json::{from_value, json, to_value};
        let frame = ServerMessage::Reply(Reply {
            id: 7,
            status: 409,
            markers: vec![],
            duplicate_identity: Some(DuplicateIdentityRefusal {
                identity: "prod 1".into(),
                holder_name: Some("holder\nname".into()),
                surface: DuplicateIdentitySurface::HostAction {
                    host_name: "refused".into(),
                },
            }),
            body: Some(json!("prod<U+0020>1")),
        });
        let wire = to_value(&frame).unwrap();
        assert_eq!(wire["body"], "prod<U+0020>1");
        assert_eq!(
            wire["duplicate_identity"],
            json!({
                "identity": "prod 1",
                "holder_name": "holder\nname",
                "surface": {"host_action": {"host_name": "refused"}}
            })
        );
        assert_eq!(from_value::<ServerMessage>(wire).unwrap(), frame);
        let debug = format!("{frame:?}");
        for private in ["duplicate_identity", "prod", "holder", "refused"] {
            assert!(!debug.contains(private), "{debug}");
        }
    }

    /// Container readiness reaches the GUI in three places. All must read
    /// earlier payloads unchanged and distinguish a missing refusal from a
    /// duplicate whose current holder the helm could not confirm.
    #[test]
    fn container_views_omit_absent_duplicates_and_keep_unconfirmed_ones() {
        use crate::environment::{CreationOwnership, CreationScope, Place, RecipePlaceView};
        use serde_json::{from_value, json, to_value};

        let place = Place::PodmanHost(1);
        let mut check = json!({"refreshing": false, "usable": false});
        let mut view = json!({
            "recipe": "build", "place": place,
            "details": {"provider": "podman"},
            "ready": false, "building": false, "cleanup_pending": false,
            "creation": [{
                "scope": CreationScope::new("build", place, CreationOwnership::Session, None),
                "skip_authorized": false, "needs_build": true, "needs_prepare": true
            }]
        });
        let bare_check = from_value::<ContainerCheckView>(check.clone()).unwrap();
        let bare_view = from_value::<RecipePlaceView>(view.clone()).unwrap();
        assert_eq!(bare_check.duplicate_identity, None);
        assert_eq!(bare_view.duplicate_identity, None);
        assert_eq!(bare_view.creation[0].duplicate_identity, None);
        let encoded = to_value(&bare_view).unwrap();
        for value in [
            &to_value(bare_check).unwrap(),
            &encoded,
            &encoded["creation"][0],
        ] {
            assert!(value.get("duplicate_identity").is_none());
        }

        let wire = json!({"identity": "prod 1", "surface": "container_check"});
        check["duplicate_identity"] = wire.clone();
        view["duplicate_identity"] = wire.clone();
        view["creation"][0]["duplicate_identity"] = wire;
        let check = from_value::<ContainerCheckView>(check).unwrap();
        let view = from_value::<RecipePlaceView>(view).unwrap();
        let duplicate = Some(DuplicateIdentityRefusal {
            identity: "prod 1".into(),
            holder_name: None,
            surface: DuplicateIdentitySurface::ContainerCheck,
        });
        assert_eq!(check.duplicate_identity, duplicate);
        assert_eq!(view.duplicate_identity, duplicate);
        assert_eq!(view.creation[0].duplicate_identity, duplicate);
        assert_eq!(
            from_value::<ContainerCheckView>(to_value(&check).unwrap()).unwrap(),
            check
        );
        assert_eq!(
            from_value::<RecipePlaceView>(to_value(&view).unwrap()).unwrap(),
            view
        );
    }

    /// A reply's markers are additive on the wire: a reply that carries none
    /// keeps the exact JSON it had before markers existed, and a reply
    /// without the key decodes as carrying none, so the GUI reads every
    /// marker-less reply the same way it always did. Pins both directions,
    /// that markers present survive a round trip in order, and that the GUI's
    /// decode of a whole channel frame (what the helm client reads off the
    /// socket) hands them over, while a frame naming a marker this build does
    /// not know fails to decode, as the strict policy the enum documents.
    #[test]
    fn a_replys_markers_are_left_out_when_empty_and_round_trip_when_present() {
        let frame = r#"{"type":"reply","id":9,"status":409,"markers":["host_busy"],"body":"wait"}"#;
        assert_eq!(
            serde_json::from_str::<ServerMessage>(frame).unwrap(),
            ServerMessage::Reply(Reply {
                id: 9,
                status: 409,
                markers: vec![HelmMarker::HostBusy],
                duplicate_identity: None,
                body: Some(serde_json::json!("wait")),
            })
        );

        let bare = Reply {
            id: 3,
            status: 409,
            markers: Vec::new(),
            duplicate_identity: None,
            body: Some(serde_json::json!("busy")),
        };
        let json = serde_json::json!({ "id": 3, "status": 409, "body": "busy" });
        assert_eq!(serde_json::to_value(&bare).unwrap(), json);
        assert_eq!(serde_json::from_value::<Reply>(json).unwrap(), bare);

        let marked = Reply {
            markers: vec![HelmMarker::CreateUnaccepted, HelmMarker::YoloConfirmation],
            ..bare
        };
        let json = serde_json::to_value(&marked).unwrap();
        assert_eq!(
            json["markers"],
            serde_json::json!(["create_unaccepted", "yolo_confirmation"])
        );
        assert_eq!(serde_json::from_value::<Reply>(json).unwrap(), marked);

        // Strict on purpose (`HelmMarker`'s docs): an unknown marker fails the whole frame rather than being dropped.
        let unknown = r#"{"type":"reply","id":1,"status":409,"markers":["nope"]}"#;
        assert!(
            serde_json::from_str::<ServerMessage>(unknown).is_err(),
            "an unknown marker does not decode"
        );
    }

    /// The command can time out before a failure reaches the host row. Both
    /// updates must identify the same attempt, even when the first carries
    /// no reason yet.
    #[test]
    fn a_removal_keeps_its_request_when_the_reason_arrives() {
        for (reason, json) in [
            (
                None,
                serde_json::json!({"action": "forget", "request": "try-2"}),
            ),
            (
                Some("host is busy".to_owned()),
                serde_json::json!({"action": "forget", "request": "try-2", "reason": "host is busy"}),
            ),
        ] {
            let outcome = RemovalOutcome {
                action: RemovalAction::Forget,
                request: "try-2".into(),
                reason,
            };
            assert_eq!(serde_json::to_value(&outcome).unwrap(), json);
            assert_eq!(
                serde_json::from_value::<RemovalOutcome>(json).unwrap(),
                outcome
            );
        }
    }

    /// The resume route's body and the outcome it keys are a contract between
    /// the launcher and the helm, so their spelling is pinned here: an empty
    /// body (`{}`, which existing callers send) decodes as untagged, the tag
    /// is left out of the JSON when unset, and an outcome is the tag beside a
    /// kebab-case `result` with the failure's `reason` flattened in, the same
    /// shape as an SSH sign-in completion.
    #[test]
    fn a_resume_tag_is_optional_and_its_outcome_is_flat_and_kebab_case() {
        assert_eq!(
            serde_json::from_str::<ResumeHostBody>("{}").unwrap(),
            ResumeHostBody { request: None }
        );
        assert_eq!(
            serde_json::to_value(ResumeHostBody::default()).unwrap(),
            serde_json::json!({})
        );
        let tagged = ResumeHostBody {
            request: Some("wake-1".into()),
        };
        let json = serde_json::json!({ "request": "wake-1" });
        assert_eq!(serde_json::to_value(&tagged).unwrap(), json);
        assert_eq!(
            serde_json::from_value::<ResumeHostBody>(json).unwrap(),
            tagged
        );

        for (outcome, json) in [
            (
                WakeOutcome {
                    request: "wake-1".into(),
                    outcome: WakeResult::Ready,
                },
                serde_json::json!({ "request": "wake-1", "result": "ready" }),
            ),
            (
                WakeOutcome {
                    request: "wake-2".into(),
                    outcome: WakeResult::Failed {
                        reason: "the sandbox is gone".into(),
                    },
                },
                serde_json::json!({
                    "request": "wake-2",
                    "result": "failed",
                    "reason": "the sandbox is gone",
                }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&outcome).unwrap(), json);
            assert_eq!(
                serde_json::from_value::<WakeOutcome>(json).unwrap(),
                outcome
            );
        }
    }
}
