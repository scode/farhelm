//! Session requests and replies shared by the desktop app and the helm.
//! Grouped Stop and suspend uses the same types at both ends.
//!
//! The launcher sends bodies for create
//! (`POST /api/sessions`), a create in a new disposable environment
//! (`POST /api/environment-sessions`), Restart with
//! (`POST /api/sessions/{id}/restart`) and Replace and Replace with
//! (`POST /api/sessions/{id}/replace`), plus the
//! launcher's reads and their replies: the folder read
//! (`POST /api/browse-directory`), the launch history
//! (`GET /api/launch-history`), and the managed-checkout destination's
//! repository history (`GET /api/github-repositories`) and checkout
//! preview (`POST /api/github-checkout-preview`).
//!
//! The helm decodes each launch route into a request type of its own (`CreateReq`,
//! `EnvironmentCreateRequest`, `RestartReq` and `ReplaceReq` in its sessions
//! module), which also carries
//! fields only helm-internal callers set. These are the client's half: the
//! fields the GUI sends, built from the same launch types the helm reads
//! ([`LaunchSelection`], [`CommandLaunch`], [`GithubCheckoutRequest`]). The
//! launcher's bodies are large, and a hand-built JSON value would drift from
//! the helm's decoder without anything noticing, which is the copy-drift bug
//! class the UI channel's no-mirror rule exists to stop (R-5MTN3). The helm's
//! tests serialize each body here and decode it into its own type, so a field
//! renamed on one side fails there.
//!
//! What the GUI deliberately never sends: launch request keys
//! (`intent_key`). R-2DHS2: the command line's and agents'
//! idempotency keys are the create's retry keys, and "the GUI sends none";
//! duplicates around a lost connection are accepted instead. Nor a terminal
//! size: the first attach resizes the terminal to its viewer, so the helm's
//! 80x24 default only decides how the agent's first lines wrap, as in the old
//! app.

use serde::{Deserialize, Serialize};

#[cfg(doc)]
use crate::AcceptedGithubPreview;
use crate::ResumeGoalInspection;
use crate::SessionLaunch;
use crate::SessionStopRequest;
use crate::launcher::TemplateNameKind;
use crate::recipes::RecipeSize;
use crate::{
    CommandLaunch, GithubCheckoutRequest, GithubRepo, LaunchSelection, LaunchTarget, Place,
};

/// `POST /api/sessions`: one create.
///
/// Exactly one of `launch` (an agent launch's choices, which the helm composes
/// into commands) and `command` (a command launch, sent as written) is set;
/// the helm refuses a body with both or neither rather than guessing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreateSessionBody {
    /// A named start may resume autonomous work before the first prompt.
    /// The helm checks this answer separately from the YOLO answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal_consent: Option<Box<ResumeGoalInspection>>,
    /// The registry id of the host to create on. Absent means the helm's own
    /// host, which is also R-8X97J's fallback when no session is open.
    pub host: Option<i64>,
    /// The host connection this request was built for
    /// (`HostView::incarnation`). A host retargeted or adopted onto another
    /// installation after that refuses the create rather than launching
    /// elsewhere. An earlier change is not caught here; R-EJQPF says which
    /// folders are guarded against it.
    pub expected_incarnation: Option<u64>,
    /// The folder, as typed: absolute, `~` or `~/path`. For a managed
    /// checkout, empty or exactly the accepted preview's `binding.cwd`; the
    /// helm refuses anything else.
    pub cwd: String,
    /// A resolved folder shown in the launcher for Claude (Farhelm). A
    /// mismatch can only refuse a launch. The host still resolves `cwd`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_cwd: Option<String>,
    /// The session name; absent means auto-generated.
    pub title: Option<String>,
    pub launch: Option<LaunchSelection>,
    pub command: Option<CommandLaunch>,
    /// The initial prompt, sent once with this create and never stored.
    pub prompt: Option<String>,
    /// The one-time conversation selector, passed to the agent literally.
    pub conversation: Option<String>,
    /// The user answered the host's YOLO question for this launch (R-YA7TT);
    /// without it the helm refuses a YOLO launch on a host that asks first.
    pub confirm_yolo: bool,
    /// A fresh managed checkout of a GitHub repository, with the preview the
    /// user accepted.
    pub github_checkout: Option<GithubCheckoutRequest>,
}

/// `POST /api/environment-sessions`: a create in a new disposable environment
/// (a sandbox or a container) that the helm makes from `recipe` at `place` for
/// this launch alone (`CONTRACT/environments-sandbox-sessions.md` and
/// `CONTRACT/environments-containers.md`).
///
/// A route of its own, not a target on [`CreateSessionBody`]: the ordinary
/// create ignores fields it does not know and makes its session on an existing
/// host (the helm's own when none is named), so a recipe launch sent there
/// would run on the wrong machine instead of being refused (R-55JHY). The
/// ordinary body rides inside this one as [`EnvironmentCreateBody::request`].
///
/// The helm answers 202 with the launch's `{host_id, run_id}` once it has
/// admitted it, and the outcome arrives in the pushed host progress
/// (R-74FT7). A refusal before admission (an
/// unconfirmed billed create, a missing recipe or place) is an ordinary error
/// reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvironmentCreateBody {
    /// The recipe the environment is made from, by name.
    pub recipe: String,
    /// Where the environment is made: the Tensorlake account, or a container
    /// host.
    pub place: Place,
    /// The user answered "Create a sandbox for this session?" with Create and
    /// launch. Without it the helm refuses a place that asks before creating
    /// (a billed sandbox), unless the Tensorlake setting "Create Tensorlake
    /// sandboxes without asking" is on.
    pub confirmed: bool,
    /// Required with `confirmed`: the CPU, memory and disk the answered
    /// question showed, which the helm compares with the recipe before
    /// creating anything. Unconfirmed launches omit it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed_size: Option<RecipeSize>,
    /// The answer covers the displayed placement and permitted work as well
    /// as size. A skipped question sends neither field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed_scope: Option<crate::environment::CreationScope>,
    /// Whether a template's name is a base the managed checkout numbers or an
    /// exact name; absent for a launch that no template named.
    pub name_kind: Option<TemplateNameKind>,
    /// The create itself. `host` and `expected_incarnation` stay absent, since
    /// the environment does not exist yet (the helm refuses either), and a
    /// managed checkout carries no preview, which the helm obtains once the new
    /// environment's Farhelm connects.
    pub request: CreateSessionBody,
}

/// `POST /api/sessions/{id}/restart`: a plain Restart, or Restart with.
///
/// Restart with sets one of `with` (an agent launch's edited choices) and
/// `with_command` (a command launch's edited command, resume command and YOLO
/// assertion); a plain Restart sets neither.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RestartSessionBody {
    /// The agent the user saw, absent for the session's first agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_agent_instance: Option<String>,
    /// Consent to resume autonomous work, independent of consent to stop
    /// the current agent. A marked restart cannot grant it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal_consent: Option<Box<ResumeGoalInspection>>,
    /// Identifies a Restart from the marked bar even when the queued row
    /// has since left the list (R-M429Y, R-3V5KZ).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bulk: bool,
    /// Restart with pins each dispatch to the connection it was prepared against. A plain Restart omits this guard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_incarnation: Option<u64>,
    /// A one-time conversation to resume instead of the captured one, offered
    /// only with an agent launch.
    pub conversation: Option<String>,
    /// The user confirmed stopping an agent that reads working. Without it
    /// the supervisor refuses rather than stopping a working agent unasked.
    pub stop_if_running: bool,
    pub with: Option<LaunchSelection>,
    pub with_command: Option<CommandLaunch>,
    /// As [`CreateSessionBody::confirm_yolo`].
    pub confirm_yolo: bool,
}

/// `POST /api/sessions/{id}/replace`: a plain Replace, or Replace with.
///
/// Replace creates a new session and then deletes the source. A plain
/// Replace copies the source's stored launch (`with` absent); Replace with
/// sends the launcher's edited create in `with`, on the source's own host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReplaceSessionBody {
    /// Preserve the original target through a follow-up question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_agent_instance: Option<String>,
    /// Identifies a Replace from the marked bar. A guarded YOLO answer
    /// also supplies `with`, so its presence cannot tell us this (R-M429Y).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bulk: bool,
    /// As [`CreateSessionBody::confirm_yolo`]. For Replace with the helm also
    /// counts `with.confirm_yolo` (either place confirms), so a builder sets
    /// this one and leaves the inner one false.
    pub confirm_yolo: bool,
    /// Replace with's create, which keeps the source's destination; Clone is
    /// the way to start a session anywhere else. Its `host` is absent or the
    /// source's own host, and its `cwd` is the source's `cwd` exactly as
    /// listed, with no path normalization: the helm refuses another host or
    /// folder with a 409. Its `github_checkout` is `None`: the helm refuses a
    /// new managed checkout with a 400 before routing.
    pub with: Option<CreateSessionBody>,
    /// `with`'s settings were copied from the source's listed row, not chosen
    /// by the user, so the helm remembers none of them as defaults or as a
    /// recent setup (R-2ET33).
    ///
    /// True only for the guarded answer to plain Replace's YOLO question. The
    /// launcher's Replace with, where the user reviews the settings and
    /// presses Launch, sends the same shape of `with`, so the helm cannot tell
    /// the two apart by itself. Without `with` the flag changes nothing: a
    /// plain Replace always copies.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub settings_from_source: bool,
    /// The user saw nothing alive (R-9BG71). Take all conditions from
    /// the same [`crate::DeleteGuard`] even if the listing changes.
    pub only_if_nothing_alive: bool,
    /// The user saw an ended agent and open terminal tabs.
    pub only_if_agent_ended: bool,
    /// The source agent may be stopped, but the user saw no tabs to close.
    /// Omit false to preserve the existing Replace request when it needs no new check.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub refuse_if_tabs_open: bool,
    /// Keep the failed run from the source warning through a YOLO answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_run: Option<crate::FailedRun>,
    /// The launch that plain Replace's YOLO question showed, sent by the two
    /// answers that approve it. The helm refuses with a 409 and creates
    /// nothing if the session's launch on its host is now another one: the
    /// listing the question was drawn from can lag behind the host, and the
    /// user agreed to these settings only (R-WCVME, R-QT4W7). Absent when no
    /// question showed a launch, and for the guarded answer, which sends its
    /// own in `with`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_launch: Option<SessionLaunch>,
}

/// `POST /api/browse-directory`: one bounded level of a folder on a host, for the launcher's folder check and its Browse
/// picker. The helm decodes it into its own `BrowseDirectoryReq`.
///
/// `expected_incarnation` is the host connection the launcher is looking at, so a reply never describes a connection
/// the user did not see. `membership_only` asks only whether the path is a usable directory, without listing it or
/// refining the folder history: the automatic folder check sets it; an ordinary Browse does not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowseDirectoryBody {
    pub host: i64,
    pub cwd: String,
    pub expected_incarnation: Option<u64>,
    pub membership_only: bool,
}

/// The helm's answer to [`BrowseDirectoryBody`]: the directory as the host resolved it, its parent, and its children,
/// at most a bounded number of them (`truncated` says when more were left out). A refusal (a missing folder, a path that
/// is not a directory) is an error reply in the supervisor's words, not a body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseDirectoryReply {
    pub cwd: String,
    pub parent: Option<String>,
    pub children: Vec<String>,
    pub truncated: bool,
    /// Display only. Older hosts may skip folders without reporting them.
    /// A membership check never lists children or carries this warning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invalid_utf8: Option<crate::InvalidFolderNames>,
}

/// `POST /api/github-checkout-preview`: the exact folder a managed checkout of `repo` would get on a host, before
/// anything is created. The helm decodes it into its own `GithubCheckoutPreviewReq` and answers an
/// [`AcceptedGithubPreview`], which the create then carries back unchanged in its [`GithubCheckoutRequest`].
///
/// `repo` is the `owner/repo` pair as selected and `title` the name the checkout's folder is derived from: the
/// session name the create will send, or empty for an unnamed checkout, which gets the lowest free `<repo>-N`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GithubCheckoutPreviewBody {
    pub host: i64,
    pub expected_incarnation: Option<u64>,
    pub repo: String,
    pub title: Option<String>,
}

/// The helm's answer to `GET /api/launch-history?host=<id>`: what launched successfully before on that host's current
/// installation, which the launcher offers again as recent folders and recent setups, and the checkout configuration's
/// revision when it was read.
///
/// The helm answers only for a connected host, from the history its live connection claims (never a registry row
/// alone), so a retargeted row never offers the replaced installation's folders; a host that reports no identity has no
/// history. Both lists come newest first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LaunchHistoryReply {
    pub launches: Vec<LaunchHistoryEntry>,
    pub folders: Vec<FolderHistoryEntry>,
    /// The checkout configuration's revision as of this read. A higher revision than any seen means the checkout
    /// folders may have moved, so a checkout preview taken before it is stale.
    pub checkout_config_revision: i64,
    /// Whether this verified host lacks an effective checkout folder. Session-owned hosts have a home fallback.
    #[serde(default)]
    pub needs_checkout_root: bool,
}

/// One earlier successful agent launch: its destination and the choices it was made with, without its title or
/// conversation, which belong to that session only.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LaunchHistoryEntry {
    pub host: i64,
    /// A disposable environment's recipe and place, for a launch that created one.
    pub target: Option<LaunchTarget>,
    /// The repository of a launch into a fresh managed checkout; reusing it asks for a new checkout preview.
    pub github_repo: Option<GithubRepo>,
    /// The folder's identity as the launch accepted it; `None` for an older entry, whose `cwd` spelling is all there is.
    pub canonical_cwd: Option<String>,
    pub cwd: String,
    pub selection: LaunchSelection,
    pub created_at: i64,
    pub creation_seq: Option<u64>,
}

/// One folder a launch on this host started in, as the user typed it (`display_cwd`), with the identity the host
/// resolved it to for telling two spellings of one folder apart.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FolderHistoryEntry {
    pub host: i64,
    pub canonical_cwd: String,
    /// Whether a successful launch proved `canonical_cwd`; `false` for an older spelling the helm may refine later.
    pub canonical_proven: bool,
    pub display_cwd: String,
    pub created_at: i64,
    pub creation_seq: Option<u64>,
}

/// One explicit destination for a session move or a pin drop.
/// The ungrouped area has its own wire value so an omitted destination
/// cannot accidentally remove membership.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionGroupTarget {
    Ungrouped,
    Group(i64),
}

impl SessionGroupTarget {
    /// Membership as stored on the session row. The global pins have no group.
    pub fn group(self) -> Option<i64> {
        match self {
            Self::Ungrouped => None,
            Self::Group(id) => Some(id),
        }
    }
}

impl From<Option<i64>> for SessionGroupTarget {
    fn from(group: Option<i64>) -> Self {
        group.map_or(Self::Ungrouped, Self::Group)
    }
}

/// Before a neighbor move the helm checks both areas under the write lock.
/// This distinguishes a deliberate cross-area drag from a stale menu move.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct PinMoveAreas {
    pub source: SessionGroupTarget,
    pub destination: SessionGroupTarget,
}

/// A membership edit can also serve a pin drop that has no visible
/// neighbor. Such a drop verifies the pin and its source before appending.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SessionGroupMembership {
    pub target: SessionGroupTarget,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin_source: Option<SessionGroupTarget>,
}

/// Create one group for all named session references, including a marked set.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewSessionGroup {
    pub name: String,
    pub sessions: Vec<String>,
}

/// Change either attribute of a group. An omitted value keeps its stored choice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateSessionGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapsed: Option<bool>,
}

/// The selected sessions on one host for `POST /api/hosts/{id}/stop-and-suspend`.
/// See R-H0WDZ for admission and R-9BG71 for the liveness checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostStopAndSuspendRequest {
    /// Request order pairs each target with its result.
    pub sessions: Vec<HostStopSessionTarget>,
}

/// Each marked session keeps the guards from its own row at confirmation.
/// The full session reference includes the host entry even though the path
/// already identifies the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostStopSessionTarget {
    /// Canonical reference, including the host entry UUID.
    pub id: String,
    /// Only the guards shown for this session authorize its Stop.
    #[serde(deserialize_with = "GroupedStop::deserialize")]
    pub request: SessionStopRequest,
}

/// HTTP 200 reports the outcome of an admitted group. Every selected Stop
/// gets a result in request order, even when an earlier Stop failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostStopAndSuspendOutcome {
    /// One reply per submitted session, in the same order.
    pub sessions: Vec<HostStopSessionResult>,
    /// Whether the environment froze after processing those replies.
    pub suspend: HostSuspendOutcome,
}

/// A cleanup notice in `Stopped` means the agent stopped. Keep it even when
/// another session's Stop failed and determined the host outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostStopSessionResult {
    /// Echo the full reference so the client can check the set before offering recovery.
    pub id: String,
    pub result: HostStopResult,
}

/// Incomplete cleanup still counts as a successful Stop, but it withholds Suspend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum HostStopResult {
    Stopped {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        notice: Option<String>,
    },
    /// The supervisor refused the Stop or the helm couldn't establish its outcome.
    Failed {
        error: String,
        /// Each Stop routes afresh. Only the session whose route failed
        /// gets the raw conflict, even when several share a host.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duplicate_identity: Option<crate::ui_channel::DuplicateIdentityRefusal>,
    },
}

/// The host result summarizes only the submitted Stops. Individual notices stay
/// on the session results even when a sibling failed (R-H0WDZ).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum HostSuspendOutcome {
    /// Every Stop finished cleanly and the provider suspended the environment.
    #[serde(deserialize_with = "no_fields")]
    Suspended,
    /// At least one selected Stop failed or remains unresolved.
    #[serde(deserialize_with = "no_fields")]
    SkippedStopFailed,
    /// Every selected Stop succeeded, but at least one reported incomplete cleanup.
    #[serde(deserialize_with = "no_fields")]
    SkippedCleanupIncomplete,
    /// All Stops finished cleanly but Suspend itself failed.
    Failed { error: String },
}

/// Serde ignores extra fields on internally tagged unit variants even with
/// `deny_unknown_fields`. Require an empty object after removing the tag.
fn no_fields<'de, D: serde::Deserializer<'de>>(decoder: D) -> Result<(), D::Error> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Empty {}
    Empty::deserialize(decoder).map(|_| ())
}

// The single-session routes tolerate unknown fields. Use Serde's remote
// derive to decode directly into the same types with stricter checks here.
// In particular a misspelled guard must never silently take its default.
#[derive(Deserialize)]
#[serde(
    remote = "SessionStopRequest",
    default = "SessionStopRequest::default",
    deny_unknown_fields
)]
struct GroupedStop {
    expected_agent_instance: Option<String>,
    refuse_if_tabs_open: bool,
    refuse_if_agent_running: bool,
    refuse_if_working: bool,
    failed_run: Option<crate::FailedRun>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_value, json, to_value};

    const FIRST: &str = "00000000-0000-4000-8000-000000000001:a";
    const SECOND: &str = "00000000-0000-4000-8000-000000000001:b";

    /// Stop authority is per row. A typo even inside the last row must refuse
    /// the entire group instead of silently dropping a liveness check.
    #[test]
    fn grouped_stop_request_is_strict() {
        let wire = json!({"sessions": [
            {"id": FIRST, "request": {
                "expected_agent_instance": "second",
                "refuse_if_tabs_open": true, "refuse_if_agent_running": false, "refuse_if_working": true,
                "failed_run": "0123456789abcdef0123456789abcdef"
            }},
            {"id": SECOND, "request": {
                "refuse_if_tabs_open": false, "refuse_if_agent_running": true, "refuse_if_working": false
            }}
        ]});
        let request = from_value::<HostStopAndSuspendRequest>(wire.clone()).unwrap();
        assert_eq!(to_value(request).unwrap(), wire);

        for path in ["", "/sessions/1", "/sessions/1/request"] {
            let mut bad = wire.clone();
            bad.pointer_mut(path).unwrap()["unexpected"] = json!(true);
            from_value::<HostStopAndSuspendRequest>(bad).unwrap_err();
        }
        let mut missing = wire;
        missing["sessions"][1] = json!({"id": SECOND});
        from_value::<HostStopAndSuspendRequest>(missing).unwrap_err();

        let defaults = json!({"sessions": [{"id": FIRST, "request": {}}]});
        let decoded = from_value::<HostStopAndSuspendRequest>(defaults).unwrap();
        assert_eq!(decoded.sessions[0].request, SessionStopRequest::default());
    }

    /// A host failure must leave each Stop attributable, including cleanup
    /// notices on siblings. The GUI uses the state to decide whether it can
    /// offer Suspend by itself.
    #[test]
    fn grouped_stop_outcomes_round_trip() {
        let clean = json!({"id": FIRST, "result": {"state":"stopped"}});
        let notice = json!({"id": FIRST, "result": {"state":"stopped","notice":"tab still open"}});
        let error = json!({"id": SECOND, "result": {"state":"failed","error":"agent running"}});
        for (sessions, suspend) in [
            (json!([clean]), json!({"state": "suspended"})),
            (
                json!([{"id": FIRST, "result": {"state": "failed", "error": "duplicate",
                "duplicate_identity": {"identity":"prod 1", "surface":{"host_action":{"host_name":"build"}}}}}]),
                json!({"state": "skipped_stop_failed"}),
            ),
            (
                json!([notice, error]),
                json!({"state": "skipped_stop_failed"}),
            ),
            (
                json!([notice]),
                json!({"state": "skipped_cleanup_incomplete"}),
            ),
            (
                json!([clean]),
                json!({"state": "failed", "error": "host busy"}),
            ),
        ] {
            let wire = json!({"sessions": sessions, "suspend": suspend});
            let reply = from_value::<HostStopAndSuspendOutcome>(wire.clone()).unwrap();
            assert_eq!(to_value(reply).unwrap(), wire);
            // The optional conflict and its host-action variant are part
            // of the same strict result, even though other replies reuse them.
            if wire
                .pointer("/sessions/0/result/duplicate_identity")
                .is_some()
            {
                for path in [
                    "/sessions/0/result/duplicate_identity",
                    "/sessions/0/result/duplicate_identity/surface/host_action",
                ] {
                    let mut bad = wire.clone();
                    bad.pointer_mut(path).unwrap()["unexpected"] = json!(true);
                    from_value::<HostStopAndSuspendOutcome>(bad).unwrap_err();
                }
            }
            for path in ["", "/sessions/0", "/sessions/0/result", "/suspend"] {
                let mut bad = wire.clone();
                bad.pointer_mut(path).unwrap()["unexpected"] = json!(true);
                from_value::<HostStopAndSuspendOutcome>(bad).unwrap_err();
            }
        }
    }
}
