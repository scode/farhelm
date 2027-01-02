//! The helm's pending approvals: acting `farhelm` commands from inside a
//! session that wait for the user's answer in the GUI
//! (`CONTRACT/agent-cli-approvals.md`).
//!
//! These types are the REST contract between the helm, which holds the
//! requests and decides, and the GUI, which shows one card per request and
//! sends the user's answer back. They live here rather than in either crate
//! so the two cannot drift: a card that misread what an agent is about to do
//! is the one failure this feature exists to prevent.
//!
//! Every string in an [`ApprovalAction`] other than the helm's own host names
//! is agent-controlled (titles, folders, command lines, template names). The
//! GUI renders them as labelled data and never as its own wording; nothing in
//! these types marks which is which beyond that rule, so a renderer that
//! interpolates a field into a sentence is a bug.

use serde::{Deserialize, Serialize};

use crate::SessionLaunch;
use crate::host_appearance::{HostColor, HostIcon};
use crate::launcher::TemplateFields;

/// How long a request waits for the user's answer before the helm refuses it
/// as not answered.
///
/// Nine minutes rather than ten so that an agent whose shell commands are
/// cut off at ten minutes (Claude Code's tool timeout) still sees the answer
/// rather than a killed command (R-DKHMF). Both ends of the agent relay read
/// this one value: the helm expires the request at this bound, and the
/// supervisor's relay budget for a verb that may wait is this plus its
/// ordinary answer budget, so the helm's own expiry answer always arrives
/// before the relay gives up.
pub const APPROVAL_WAIT: std::time::Duration = std::time::Duration::from_secs(9 * 60);

/// How much longer than [`APPROVAL_WAIT`] the relay waits for a request that
/// may launch a new disposable environment once allowed
/// ([`crate::AgentVerb::may_launch_environment`]).
///
/// Building and starting an environment can take minutes (a container
/// recipe's first launch on a host builds its image). The relay's budget
/// starts when it forwards the request, so approval time and launch time come
/// out of one span; a launch still running when it ends is reported as an
/// unknown outcome while the helm's launch task carries on (R-J2P84).
pub const ENVIRONMENT_LAUNCH_WAIT: std::time::Duration = std::time::Duration::from_secs(30 * 60);

/// `GET /api/approvals`: every request waiting for the user, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingApprovals {
    pub approvals: Vec<PendingApproval>,
}

/// One request waiting for the user's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingApproval {
    /// Opaque, unique for the helm process's life; what an answer names.
    pub id: String,
    /// The registry id of the host whose connection carried the request. This
    /// is the host "Always allow" turns the setting on for.
    pub host_id: i64,
    /// That host's display name, as the helm renders it.
    pub host_name: String,
    /// The session that asked.
    pub session: ApprovalSession,
    /// What it asked for.
    pub action: ApprovalAction,
    /// The helm resolved this request entirely within the asking host's
    /// session authority. Direct-Allow and browser requests never carry this offer.
    /// Older helms omit it, so absence must not offer a new persistent grant.
    #[serde(default)]
    pub own_host_session_action: bool,
    /// Unix milliseconds, on the HELM's clock, at which the helm refuses the
    /// request as not answered. A GUI on another machine may disagree about
    /// the time by its clock skew, so this is for display, never a deadline
    /// a client acts on.
    pub expires_at_ms: i64,
}

/// A session named on a card: the asking session, or the target of a
/// lifecycle action. The reference is the identity the helm resolved. The
/// other fields describe that session when the helm has the information.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalSession {
    /// Agent shown on the card. A Stop without target details has
    /// no agent to check, even though this field also reads None.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_instance: Option<String>,
    pub id: String,
    pub title: Option<String>,
    pub host_name: Option<String>,
    /// What the target runs, when known. Older helms omit it, so a card
    /// must be able to describe the main program without naming its kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_kind: Option<ApprovalLaunchKind>,
}

/// The target's program category, derived by the helm from its saved launch.
/// Cards need this fact without the launch's command or settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalLaunchKind {
    Agent,
    Shell,
    Command,
    Legacy,
    #[serde(other)]
    Unknown,
}

impl ApprovalLaunchKind {
    /// Classify what Farhelm knows about the program. A command with a
    /// declared agent is an agent session for lifecycle purposes.
    pub fn of(launch: &SessionLaunch) -> Self {
        match launch {
            SessionLaunch::Agent { .. } if launch.is_shell() => Self::Shell,
            SessionLaunch::Agent { .. } => Self::Agent,
            SessionLaunch::Command(_) if launch.agent_type().is_some() => Self::Agent,
            SessionLaunch::Command(_) => Self::Command,
            SessionLaunch::Legacy { .. } => Self::Legacy,
        }
    }
}

/// Shortcut effects shown by the card for a template write.
///
/// These are the differences from the bindings read before approval. The
/// helm retains the full snapshot separately and checks it in the write
/// transaction; the card carries only the changes a person must see.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateShortcutCard {
    pub quick_launch: Option<QuickLaunchCard>,
    pub key: Option<TemplateKeyCard>,
}

/// How the ⚡ mark changes when a template write is approved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "change", rename_all = "snake_case")]
pub enum QuickLaunchCard {
    /// Mark this template, possibly taking the mark from another template.
    Set { moved_from: Option<String> },
    /// Remove the mark that this template currently holds.
    Clear,
}

/// The full number-key effect an approval must display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "change", rename_all = "snake_case")]
pub enum TemplateKeyCard {
    /// Replace this template's old key and possibly take the new key from
    /// another template.
    Set {
        key: String,
        replaced_key: Option<String>,
        moved_from: Option<String>,
    },
    /// Remove the key currently held by this template.
    Clear { key: String },
}

/// A snapshot for the answering window, never the identity of the approved run (R-1K60C).
/// The row can have a count before its status is known. Missing data mustn't turn into
/// a claim that no tabs are open, even when the last known row is stale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopFacts {
    pub status: Option<StopStatus>,
    pub open_tabs: Option<u32>,
    pub stale: bool,
}

/// Only the classification needed to describe the target belongs on the card.
/// In particular an Error carries neither the host's diagnostic nor a run identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StopStatus {
    Running,
    Waiting,
    Idle,
    Exited {
        exit_code: Option<i32>,
        annotation: Option<String>,
    },
    Interrupted,
    Error,
}

/// What a waiting request would do once approved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ApprovalAction {
    /// An agent asks to open the ordinary add dialog. Only its edited Allow
    /// starts discovery; this tag makes older clients fail closed.
    HostAdd {
        destination: String,
        alias: Option<String>,
        /// The agent asked for the Tailscale host option. The card shows it
        /// and the add dialog starts with it checked; the user's own choice
        /// in the dialog is what [`HostAddAnswer::tailscale`] carries back.
        tailscale: bool,
    },
    /// A browser request, shown as exact peer-controlled URL data. A preapproved request
    /// needed an Open click in the old web client; the desktop opens through the helm's native sink.
    OpenUrl {
        url: String,
        local_network: bool,
        preapproved: bool,
        /// Helm-computed offer, independent of consent. Older cards omit it.
        #[serde(default)]
        tunnel_available: bool,
    },
    /// A new session: `farhelm spawn`, `farhelm agent create`, or
    /// `farhelm agent clone`.
    Launch {
        verb: LaunchVerb,
        /// The target host's display name.
        host_name: String,
        cwd: String,
        /// GitHub repository spelling for a fresh managed checkout; the UI
        /// names that source explicitly. An older UI ignores this field and
        /// still shows the exact destination, while new UIs accept old cards.
        #[serde(default)]
        repo: Option<String>,
        /// The requested title; `None` lets the supervisor generate one.
        title: Option<String>,
        /// The whole launch the new session will run, as resolved. Whether
        /// it is YOLO is [`SessionLaunch::yolo`] of it, which a card reads
        /// itself rather than from a copy here that could drift, and which
        /// can be unknown (a launch from before launch kinds).
        launch: SessionLaunch,
        /// The session a clone copies.
        source: Option<ApprovalSession>,
    },
    /// A distinct tag makes older UIs refuse a prompt-bearing request rather
    /// than silently hide the first message while still offering Allow.
    LaunchWithPrompt {
        verb: LaunchVerb,
        host_name: String,
        cwd: String,
        repo: Option<String>,
        title: Option<String>,
        launch: SessionLaunch,
        source: Option<ApprovalSession>,
        prompt: String,
    },
    /// An agent-supplied wrapper needs this particular user's answer on a
    /// host that asks before YOLO. Its separate tag makes older clients fail
    /// closed instead of showing an ordinary launch card with Always allow.
    LaunchWithAgentWrapper {
        verb: LaunchVerb,
        host_name: String,
        cwd: String,
        repo: Option<String>,
        title: Option<String>,
        launch: SessionLaunch,
        source: Option<ApprovalSession>,
        prompt: Option<String>,
    },
    /// A named start without a goal warning uses this tag, even with a first message
    /// or a wrapper. A direct agent's start command alone looks just like
    /// a fresh start. See R-Q6W9B and R-PQBQ7 for compatibility with older
    /// windows.
    LaunchWithConversation {
        verb: LaunchVerb,
        host_name: String,
        cwd: String,
        repo: Option<String>,
        title: Option<String>,
        /// The command for this start, including any one-time arguments.
        launch: SessionLaunch,
        source: Option<ApprovalSession>,
        /// Show the full selector separately even when it also appears in argv.
        conversation: String,
        prompt: Option<String>,
        /// True when the agent's wrapper needs its own Allow on this host.
        /// The presence of a wrapper in the command alone can't tell us that.
        agent_wrapper: bool,
    },
    /// A window that knows only LaunchWithConversation would silently
    /// leave out the spending warning if the goal were an extra field there.
    /// Keep the prompt and wrapper disclosures on this card too.
    LaunchWithGoal {
        verb: LaunchVerb,
        host_name: String,
        cwd: String,
        repo: Option<String>,
        title: Option<String>,
        launch: SessionLaunch,
        source: Option<ApprovalSession>,
        conversation: String,
        prompt: Option<String>,
        agent_wrapper: bool,
        goal: crate::ResumeGoal,
    },
    /// A new session in a NEW disposable environment: `farhelm agent create
    /// --recipe`, a create applying a recipe template, or `farhelm agent clone`
    /// of a sandbox or container session (`CONTRACT/agent-cli-environments.md`).
    ///
    /// Its Allow is also the creation confirmation the launcher would show,
    /// so it always needs the user's own Allow ([`Self::requires_direct_allow`])
    /// and its own tag makes an older UI fail to decode the whole approval
    /// list rather than offer Allow on a card it cannot show as a new machine.
    /// The tag is `launch_environment_v2` because UIs that know
    /// `launch_environment` can't show the machine size or the billed
    /// preparation that Allow covers. A new tag makes them refuse the card
    /// whatever fields the two shapes share (R-YKJJ5).
    /// The UI words the provider-specific parts (size, billing, what Suspend
    /// keeps) from `scope`, never from text the helm sends.
    #[serde(rename = "launch_environment_v2")]
    LaunchEnvironment {
        verb: LaunchVerb,
        /// Exactly what Allow authorizes: the recipe, the place, the machine
        /// size and the billed work. The helm admits the launch against this
        /// same value, so the card can't describe anything else (R-6CE4M).
        scope: crate::environment::CreationScope,
        /// The display name of a container place's host, which `scope` names
        /// only by the helm's registry ID.
        place_name: Option<String>,
        /// The folder inside the new environment, or the folder a managed
        /// checkout will be cloned to once it exists (named by `repo`).
        cwd: String,
        repo: Option<String>,
        title: Option<String>,
        launch: SessionLaunch,
        /// The session a clone copies.
        source: Option<ApprovalSession>,
        /// The first message, shown in full like [`Self::LaunchWithPrompt`]'s.
        prompt: Option<String>,
    },
    /// `farhelm agent rename`.
    Rename {
        target: ApprovalSession,
        title: String,
    },
    /// `farhelm agent stop`.
    Stop {
        target: ApprovalSession,
        /// Absent on older helms and when the target row is unavailable.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        facts: Option<StopFacts>,
    },
    /// A message typed into an existing agent. Its own tag keeps an older UI
    /// from approving text it cannot show. Launch and observed bypass are
    /// display evidence for the target's shield, not instructions to relaunch it.
    Prompt {
        target: ApprovalSession,
        launch: SessionLaunch,
        screen_yolo: bool,
        /// Evidence from the same target read as the launch. An older
        /// card without it cannot attest to a direct agent's restrictions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        permission_summary: Option<crate::direct_agent::permissions::PermissionSummary>,
        /// Informational snapshot: a client may attach or leave during the wait.
        attached: bool,
        prompt: String,
    },
    /// The guard describes the same snapshot shown to the user; it is never
    /// recomputed after approval, when more processes might be running.
    Delete {
        target: ApprovalSession,
        guard: crate::DeleteGuard,
        /// Whether the session uses a managed checkout, from the snapshot the
        /// guard describes. The card then says what happens to the checkout
        /// (R-WEFWM). Older helms omit it, and `None` is said on the card
        /// rather than read as "no checkout". It informs the user only:
        /// deletion is not held to it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        managed_checkout: Option<bool>,
    },
    /// One answer covers both starting the new session and deleting the old.
    /// A distinct tag keeps a window that can show only one half from offering Allow.
    Replace {
        target: ApprovalSession,
        guard: crate::DeleteGuard,
        /// Some(false) means the session has no managed checkout, even if it has
        /// no recorded directory. For a managed checkout, Some(true) means the
        /// directory matched and None means the helm couldn't verify it.
        managed_checkout: Option<bool>,
        /// From the same reading as the guard. The window's filtered session
        /// list might not include the target at all.
        resumable: bool,
        host_name: String,
        cwd: String,
        title: Option<String>,
        launch: SessionLaunch,
        prompt: Option<String>,
        /// Whether this prefix needs its own Allow, as on a named launch.
        agent_wrapper: bool,
    },
    /// `farhelm agent restart`: resumes the target's own conversation with its
    /// stored launch.
    Restart {
        target: ApprovalSession,
        /// The session's bound folder when Restart requires current
        /// folder trust. Older cards and other agents omit it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
        /// Whether the request consents to stopping a working agent.
        stop_if_running: bool,
        /// The stored launch the restart will use, as the helm's cache knows
        /// it, so the card can show the commands that may run (R-6CE4M);
        /// `None` when the cache does not know the session.
        launch: Option<SessionLaunch>,
    },
    /// Like LaunchWithGoal, this tag requires a window that can show both
    /// the target conversation and the risk of work before the first prompt.
    RestartWithGoal {
        target: ApprovalSession,
        stop_if_running: bool,
        launch: Option<SessionLaunch>,
        conversation: String,
        goal: crate::ResumeGoal,
    },
    /// `farhelm agent template create` or `edit`: the whole template as it
    /// will be stored, command text included.
    TemplateWrite {
        name: String,
        /// Whether a template of that name exists now (an edit).
        replaces_existing: bool,
        fields: TemplateFields,
        /// The display name of the host `fields.host` names, when one does.
        host_name: Option<String>,
    },
    /// A template write that also changes ⚡ or a number key. A separate kind
    /// keeps older UIs from approving a binding move they cannot display.
    TemplateWriteWithShortcuts {
        name: String,
        replaces_existing: bool,
        fields: TemplateFields,
        host_name: Option<String>,
        shortcuts: TemplateShortcutCard,
    },
    /// `farhelm agent template delete`, with the template as it is now.
    TemplateDelete {
        name: String,
        fields: TemplateFields,
        /// The display name of the host `fields.host` names, when one does.
        host_name: Option<String>,
    },
    /// `farhelm agent host edit`: each field the request changes, with its
    /// value now and the value approval writes. A field the request leaves
    /// alone, or sets to the value it already has, is `None` and is not
    /// written. The kind always needs a direct Allow
    /// ([`Self::requires_direct_allow`]), and its own tag makes a UI from
    /// before host edits fail to decode the card instead of offering Allow
    /// on one it cannot show.
    HostEdit {
        /// The host's display name now, before any alias change.
        host_name: String,
        /// The host's ssh destination; `None` for this machine.
        destination: Option<String>,
        /// `None` inside a change means no alias: the host is named by its
        /// destination (or as this machine).
        alias: Option<HostFieldChange<Option<String>>>,
        icon: Option<HostFieldChange<HostIcon>>,
        color: Option<HostFieldChange<HostColor>>,
    },
    /// `farhelm agent host remove`: the host approval forgets, as the GUI's
    /// remove does. Always needs a direct Allow, under its own tag for the
    /// reason [`Self::HostEdit`] gives. Only an ssh host is ever carded: the
    /// helm refuses this machine and the asking session's own host first.
    HostRemove {
        /// The host's display name.
        host_name: String,
        /// The ssh destination it is reached at, which the GUI's remove
        /// dialog also shows beside the name.
        destination: String,
    },
}

/// One host setting an approved [`ApprovalAction::HostEdit`] changes: what
/// the card showed as the value now, and what approval writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostFieldChange<T> {
    pub old: T,
    pub new: T,
}

impl ApprovalAction {
    /// Whether this request needs one visible Allow on its own card, which
    /// neither the requesting host's "run farhelm commands from this host
    /// without asking" setting nor an Always allow answer can stand in for.
    ///
    /// A goal that may resume work and spending needs its own answer even
    /// if the user already trusts the launch. For a new disposable environment
    /// the card is the creation confirmation. A host's ordinary command
    /// permission cannot vouch for a wrapper the agent chose, and a template
    /// carrying one becomes trusted by later launches only after this card.
    /// Host changes always ask (R-P0GA9). A UI must offer only Allow and
    /// Deny for these cards, and the helm refuses an Always allow answer.
    pub fn requires_direct_allow(&self) -> bool {
        match self {
            Self::LaunchWithGoal { .. } | Self::RestartWithGoal { .. } => true,
            Self::LaunchWithAgentWrapper { .. } => true,
            Self::LaunchWithConversation { agent_wrapper, .. }
            | Self::Replace { agent_wrapper, .. } => *agent_wrapper,
            // A new machine, and for Tensorlake a bill: the user's own
            // creation confirmation, which no host setting stands in for.
            Self::LaunchEnvironment { .. } => true,
            Self::HostAdd { .. } | Self::HostEdit { .. } | Self::HostRemove { .. } => true,
            Self::TemplateWrite { fields, .. }
            | Self::TemplateWriteWithShortcuts { fields, .. } => {
                matches!(&fields.wrapper_prefix, Some(Some(_)))
            }
            // Listed rather than caught by a wildcard: a new card kind that
            // can carry a wrapper prefix must decide here whether it forces
            // the visible Allow, instead of silently inheriting `false`.
            Self::OpenUrl { .. }
            | Self::Launch { .. }
            | Self::LaunchWithPrompt { .. }
            | Self::Rename { .. }
            | Self::Stop { .. }
            | Self::Prompt { .. }
            | Self::Delete { .. }
            | Self::Restart { .. }
            | Self::TemplateDelete { .. } => false,
        }
    }
}

/// Which command a [`ApprovalAction::Launch`] came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchVerb {
    /// `farhelm spawn` with launch flags.
    Spawn,
    /// `farhelm spawn --inherit-agent`: the asking session's own launch.
    SpawnInherited,
    Create,
    Clone,
}

/// The body of `POST /api/approvals/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalAnswerRequest {
    pub answer: ApprovalAnswer,
    /// Only the answering window knows what count the user saw. Never infer this
    /// condition from the helm's latest row or retry without it (R-98CDX).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_guard: Option<StopGuard>,
    /// Required only for HostAdd Allow: the destination and Tailscale choice
    /// actually approved in the editable dialog. Alias stays with the
    /// ordinary add flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_add: Option<HostAddAnswer>,
}

/// The one condition a Stop card can put on session-wide consent (R-1K60C).
/// Omitting the field makes no claim about how many tabs are open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopGuard {
    NoOpenTabs,
}

/// Approved destination text, not authority to provision a host. Discovery
/// and setup keep their ordinary validation and confirmation routes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostAddAnswer {
    pub destination: String,
    /// Whether the dialog's Tailscale host option was checked when the user
    /// clicked Add. It may differ from the card's request in either
    /// direction; the agent's reply reports this value, not the request.
    pub tailscale: bool,
}

/// Bound destination text before displaying it or carrying an edited answer.
/// SSH syntax, duplicates and reachability remain the ordinary probe's job.
pub fn validate_host_add_destination(destination: &str) -> Result<(), String> {
    if destination.trim().is_empty()
        || destination.len() > 4096
        || destination.chars().any(char::is_control)
    {
        Err("the ssh destination must be nonempty, at most 4096 bytes and contain no control characters".into())
    } else {
        Ok(())
    }
}

/// The user's answer to one card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalAnswer {
    Allow,
    /// Open this remote loopback URL through a consented native tunnel.
    /// This grants no persistent host permission and never opens the raw URL.
    TunnelAndOpen,
    /// Turn on the requesting host's "run farhelm commands from this host
    /// without asking" setting, then allow this request.
    AlwaysAllow,
    /// Grant only session management on the requesting host, then allow this
    /// request. A distinct variant makes older helms reject this choice rather
    /// than interpret an ignored payload field as the fleet-wide grant.
    AlwaysAllowOwnHost,
    Deny,
}

#[cfg(test)]
mod tests {
    /// An older window can already show a named conversation or a Restart.
    /// Neither card can show the spending warning. Both new tags must fail
    /// that decoder and require direct Allow even without a wrapper.
    #[test]
    fn goal_cards_require_a_window_that_can_warn() {
        use super::{ApprovalAction, ApprovalSession, LaunchVerb};
        use crate::{ResumeGoal, tests::goal_launch};

        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            LaunchWithConversation {},
            Restart {},
        }

        let launch = ApprovalAction::LaunchWithGoal {
            verb: LaunchVerb::Create,
            host_name: "host".into(),
            cwd: "/work".into(),
            repo: None,
            title: None,
            launch: goal_launch(),
            source: None,
            conversation: "thread".into(),
            prompt: Some("continue".into()),
            agent_wrapper: false,
            goal: ResumeGoal::Active([7; 32]),
        };
        let restart = ApprovalAction::RestartWithGoal {
            target: ApprovalSession {
                agent_instance: None,
                id: "s1".into(),
                title: None,
                host_name: Some("host".into()),
                launch_kind: None,
            },
            stop_if_running: false,
            launch: Some(goal_launch()),
            conversation: "thread".into(),
            goal: ResumeGoal::Unknown,
        };
        for (card, old_tag) in [(launch, "launch_with_conversation"), (restart, "restart")] {
            assert!(card.requires_direct_allow());
            let mut value = serde_json::to_value(&card).unwrap();
            assert_eq!(
                serde_json::from_value::<ApprovalAction>(value.clone()).unwrap(),
                card
            );
            assert!(serde_json::from_value::<OlderAction>(value.clone()).is_err());
            value["kind"] = old_tag.into();
            assert!(
                serde_json::from_value::<OlderAction>(value).is_ok(),
                "the old tag would have silently discarded the goal"
            );
        }
    }

    /// A Stop card remains readable in both upgrade directions. A newer kind
    /// still allows the current GUI to describe the target as a main program.
    #[test]
    fn target_program_kind_is_optional_and_forward_compatible() {
        use super::{ApprovalLaunchKind, ApprovalSession};
        use serde_json::json;

        #[derive(serde::Deserialize)]
        struct OlderSession {
            id: String,
        }

        let mut wire = json!({"id": "target", "title": null, "host_name": null});
        let older: ApprovalSession = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(older.launch_kind, None);
        assert_eq!(serde_json::to_value(older).unwrap(), wire);

        wire["launch_kind"] = json!("shell");
        let shell: ApprovalSession = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(shell.launch_kind, Some(ApprovalLaunchKind::Shell));
        assert_eq!(serde_json::to_value(shell).unwrap(), wire);
        let older_reader: OlderSession = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(older_reader.id, "target");

        let future = serde_json::from_value::<super::ApprovalAction>(json!({
            "kind": "stop",
            "target": { "id": "target", "title": null, "host_name": null, "launch_kind": "future_kind" },
        }))
        .unwrap();
        assert!(
            matches!(future, super::ApprovalAction::Stop { target, facts: None }
            if target.launch_kind == Some(ApprovalLaunchKind::Unknown))
        );
    }

    /// A stale zero still warrants a guard, even if no status was available.
    /// An older helm must reject the guarded answer instead of closing a newly opened tab.
    #[test]
    fn stop_facts_are_optional_but_a_supplied_guard_cannot_be_ignored() {
        use super::{ApprovalAction, ApprovalAnswerRequest, StopGuard};
        use serde_json::json;

        let card = json!({
            "kind": "stop",
            "target": {"id": "target", "title": null, "host_name": null},
            "facts": {"status": null, "open_tabs": 0, "stale": true}
        });
        let decoded: ApprovalAction = serde_json::from_value(card.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), card);

        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct OlderAnswer {
            answer: super::ApprovalAnswer,
            #[serde(rename = "host_add")]
            _host_add: Option<super::HostAddAnswer>,
        }

        let mut wire = json!({"answer": "allow"});
        let older: OlderAnswer = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(older.answer, super::ApprovalAnswer::Allow);
        let mut request: ApprovalAnswerRequest = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(request.stop_guard, None);
        assert_eq!(serde_json::to_value(&request).unwrap(), wire);
        request.stop_guard = Some(StopGuard::NoOpenTabs);
        wire["stop_guard"] = json!("no_open_tabs");
        assert_eq!(serde_json::to_value(&request).unwrap(), wire);
        assert!(serde_json::from_value::<OlderAnswer>(wire.clone()).is_err());
        assert_eq!(
            serde_json::from_value::<ApprovalAnswerRequest>(wire.clone()).unwrap(),
            request
        );
        wire["stop_guard"] = json!("unknown");
        assert!(serde_json::from_value::<ApprovalAnswerRequest>(wire).is_err());
    }

    /// A Delete from a helm that predates the checkout field still decodes,
    /// and reads as "not said" rather than as "no checkout": the card has to
    /// tell the two apart (R-WEFWM). Both answers survive the round trip, and
    /// an absent one is not written.
    #[test]
    fn a_deletes_managed_checkout_is_optional() {
        use super::ApprovalAction;
        use serde_json::json;

        let mut wire = json!({
            "kind": "delete",
            "target": { "id": "target", "title": null, "host_name": null },
            "guard": "nothing_alive",
        });
        let older: ApprovalAction = serde_json::from_value(wire.clone()).unwrap();
        assert!(matches!(
            older,
            ApprovalAction::Delete {
                managed_checkout: None,
                ..
            }
        ));
        assert_eq!(serde_json::to_value(older).unwrap(), wire);

        for said in [true, false] {
            wire["managed_checkout"] = json!(said);
            let action: ApprovalAction = serde_json::from_value(wire.clone()).unwrap();
            assert!(
                matches!(action, ApprovalAction::Delete { managed_checkout, .. }
                    if managed_checkout == Some(said))
            );
            assert_eq!(serde_json::to_value(action).unwrap(), wire);
        }
    }

    /// A window that can show a launch or a deletion separately can't approve both.
    /// Even a replacement carrying a prompt must keep its own tag across the UI channel.
    #[test]
    fn replace_requires_a_window_that_can_show_both_halves() {
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            Delete {},
            LaunchWithPrompt {},
        }

        let wire = serde_json::json!({
            "kind": "replace",
            "target": {"id": "target", "title": "old", "host_name": "box"},
            "guard": "nothing_alive",
            "managed_checkout": true,
            "resumable": true,
            "host_name": "box",
            "cwd": "/work",
            "title": "new",
            "launch": {"kind": "agent", "selection": {"harness": "codex"}, "start": ["codex"]},
            "prompt": "first message",
            "agent_wrapper": false,
        });
        let action: super::ApprovalAction = serde_json::from_value(wire).unwrap();
        let encoded = serde_json::to_value(&action).unwrap();
        assert!(serde_json::from_value::<OlderAction>(encoded.clone()).is_err());
        assert_eq!(
            serde_json::from_value::<super::ApprovalAction>(encoded).unwrap(),
            action
        );
    }

    /// Categorize the stored launch without guessing from a command line.
    /// A declared agent keeps its program name even on the Command tab.
    #[test]
    fn lifecycle_program_kind_comes_from_the_saved_launch() {
        use super::ApprovalLaunchKind::{self, Agent, Command, Legacy, Shell};
        use crate::SessionLaunch;
        use serde_json::json;

        for (saved, kind) in [
            (
                json!({"kind": "agent", "selection": {"harness": "bash"}, "start": ["bash"]}),
                Shell,
            ),
            (
                json!({"kind": "agent", "selection": {"harness": "zsh"}, "start": ["zsh"]}),
                Shell,
            ),
            (
                json!({"kind": "agent", "selection": {"harness": "codex"}, "start": ["codex"]}),
                Agent,
            ),
            (
                json!({"kind": "command", "command": "wrapped", "agent": "codex", "yolo": false}),
                Agent,
            ),
            (
                json!({"kind": "command", "command": "codex", "yolo": false}),
                Command,
            ),
            (
                json!({"kind": "legacy", "invocation": "bash", "agent_kind": "generic"}),
                Legacy,
            ),
        ] {
            let launch: SessionLaunch = serde_json::from_value(saved.clone())
                .unwrap_or_else(|err| panic!("{saved}: {err}"));
            assert_eq!(ApprovalLaunchKind::of(&launch), kind, "{launch:?}");
        }
    }

    /// A card from an older helm offers no host-local grant. New metadata must
    /// also remain ignorable by an older UI that already understands its action.
    #[test]
    fn own_host_card_metadata_is_optional_and_compatible() {
        let mut wire = serde_json::json!({
            "id": "approval",
            "host_id": 1,
            "host_name": "host",
            "session": { "id": "asking", "title": null, "host_name": "host" },
            "action": {
                "kind": "stop",
                "target": { "id": "target", "title": null, "host_name": "host" }
            },
            "expires_at_ms": 1
        });
        let older_card: super::PendingApproval = serde_json::from_value(wire.clone()).unwrap();
        assert!(!older_card.own_host_session_action);
        wire["own_host_session_action"] = serde_json::json!(true);
        let new_card: super::PendingApproval = serde_json::from_value(wire.clone()).unwrap();
        assert!(new_card.own_host_session_action);
        assert_eq!(
            serde_json::to_value(&new_card).unwrap()["own_host_session_action"],
            true
        );

        #[derive(serde::Deserialize)]
        struct OlderCard {
            action: super::ApprovalAction,
        }
        let old_ui: OlderCard = serde_json::from_value(wire).unwrap();
        assert_eq!(old_ui.action, new_card.action);
    }

    /// The host-local grant cannot be a flag on AlwaysAllow: old helms ignore
    /// unknown fields, which would turn that spelling into fleet-wide trust.
    /// A new enum variant instead fails an older answer decoder closed.
    #[test]
    fn own_host_answer_is_distinct_and_rejected_by_older_helms() {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum OlderAnswer {
            Allow,
            TunnelAndOpen,
            AlwaysAllow,
            Deny,
        }
        let own = serde_json::to_value(super::ApprovalAnswer::AlwaysAllowOwnHost).unwrap();
        assert_eq!(own, "always_allow_own_host");
        assert_eq!(
            serde_json::to_value(super::ApprovalAnswer::AlwaysAllow).unwrap(),
            "always_allow"
        );
        assert!(serde_json::from_value::<OlderAnswer>(own.clone()).is_err());
        assert_eq!(
            serde_json::from_value::<super::ApprovalAnswerRequest>(
                serde_json::json!({ "answer": own })
            )
            .unwrap()
            .answer,
            super::ApprovalAnswer::AlwaysAllowOwnHost
        );
    }

    /// A direct wrapper answer must survive as a distinct card kind. Older
    /// clients cannot render its trust warning, so they must fail decoding.
    #[test]
    fn agent_wrapper_cards_fail_an_older_decoder_and_force_allow() {
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            Launch {},
        }
        let card = super::ApprovalAction::LaunchWithAgentWrapper {
            verb: super::LaunchVerb::Create,
            host_name: "host".into(),
            cwd: "/work".into(),
            repo: None,
            title: None,
            source: None,
            prompt: Some("go".into()),
            launch: crate::SessionLaunch::Command(crate::CommandLaunch {
                custom_agent: None,
                command: "with-endpoint codex".into(),
                agent: Some(crate::LaunchHarness::Codex),
                yolo: false,
                resume: None,
            }),
        };
        let value = serde_json::to_value(&card).unwrap();
        assert_eq!(value["kind"], "launch_with_agent_wrapper");
        assert_eq!(
            serde_json::from_value::<super::ApprovalAction>(value.clone()).unwrap(),
            card
        );
        assert!(serde_json::from_value::<OlderAction>(value).is_err());
        assert!(card.requires_direct_allow());

        let fields = crate::launcher::TemplateFields {
            wrapper_prefix: Some(Some(vec!["with-endpoint".into()])),
            container: None,
            ..Default::default()
        };
        assert!(
            super::ApprovalAction::TemplateWrite {
                name: "wrapped".into(),
                replaces_existing: false,
                fields,
                host_name: None,
            }
            .requires_direct_allow()
        );
    }

    /// Spec: an agent's request for a new sandbox or container travels under
    /// its own kind tag, which a UI from before it cannot decode, and always
    /// needs a direct Allow (R-YKJJ5, R-4DZPF). That includes a UI that knows
    /// the first new-environment tag, for sandboxes and containers alike.
    ///
    /// Why: the card is the creation confirmation for a new machine, and for
    /// Tensorlake a bill. An older UI that decoded it as an ordinary launch
    /// card would offer Allow and Always allow on a card that never says a
    /// machine will be created, and no host setting may approve it. One that
    /// decoded it as the first new-environment card would drop the machine
    /// size and the billed preparation without a word. The card is checked
    /// with the first card's own fields added, so the tag alone has to stop
    /// that UI, not a field that happens to be missing.
    #[test]
    fn environment_launch_cards_fail_an_older_decoder_and_force_allow() {
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            Launch {},
            LaunchWithPrompt {},
            LaunchWithAgentWrapper {},
            #[expect(dead_code, reason = "only whether they decode matters")]
            LaunchEnvironment {
                recipe: String,
                place: crate::Place,
            },
        }
        let size = crate::recipes::RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        };
        for place in [crate::Place::TensorlakeAccount, crate::Place::PodmanHost(3)] {
            let card = super::ApprovalAction::LaunchEnvironment {
                verb: super::LaunchVerb::Create,
                scope: crate::environment::CreationScope::new(
                    "dev",
                    place,
                    crate::environment::CreationOwnership::Session,
                    Some(size),
                ),
                place_name: place.host().map(|_| "build-box".into()),
                cwd: "~".into(),
                repo: None,
                title: None,
                source: None,
                prompt: None,
                launch: crate::SessionLaunch::Command(crate::CommandLaunch {
                    custom_agent: None,
                    command: "true".into(),
                    agent: None,
                    yolo: false,
                    resume: None,
                }),
            };
            let value = serde_json::to_value(&card).unwrap();
            assert_eq!(value["kind"], "launch_environment_v2");
            assert_eq!(
                serde_json::from_value::<super::ApprovalAction>(value.clone()).unwrap(),
                card
            );
            let mut with_old_fields = value;
            with_old_fields["recipe"] = "dev".into();
            with_old_fields["place"] = serde_json::to_value(place).unwrap();
            let mut under_old_tag = with_old_fields.clone();
            under_old_tag["kind"] = "launch_environment".into();
            assert!(
                serde_json::from_value::<OlderAction>(under_old_tag).is_ok(),
                "premise: under its own tag the older UI ignores the scope"
            );
            assert!(serde_json::from_value::<OlderAction>(with_old_fields).is_err());
            assert!(card.requires_direct_allow());
        }
    }

    /// Spec: host add, edit and remove cards travel under their own kind tags,
    /// which a UI from before them cannot decode, and all always need a
    /// direct Allow.
    ///
    /// Why: an older UI that decoded one as some card it knows would offer
    /// Allow (and Always allow) on a card that does not show the host change,
    /// and a host change must never be approved by the requesting host's
    /// "without asking" setting.
    #[test]
    fn host_cards_fail_an_older_decoder_and_force_allow() {
        use crate::host_appearance::{HostColor, HostIcon};
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            TemplateDelete {},
        }
        let edit = super::ApprovalAction::HostEdit {
            host_name: "builder".into(),
            destination: Some("user@builder".into()),
            alias: Some(super::HostFieldChange {
                old: None,
                new: Some("baz".into()),
            }),
            icon: Some(super::HostFieldChange {
                old: HostIcon::Cloud,
                new: HostIcon::Rocket,
            }),
            color: Some(super::HostFieldChange {
                old: HostColor::Default,
                new: HostColor::Teal,
            }),
        };
        let remove = super::ApprovalAction::HostRemove {
            host_name: "builder".into(),
            destination: "user@builder".into(),
        };
        let add = super::ApprovalAction::HostAdd {
            destination: "user@new".into(),
            alias: Some("new".into()),
            tailscale: true,
        };
        for (card, kind) in [
            (add, "host_add"),
            (edit, "host_edit"),
            (remove, "host_remove"),
        ] {
            let value = serde_json::to_value(&card).unwrap();
            assert_eq!(value["kind"], kind);
            assert_eq!(
                serde_json::from_value::<super::ApprovalAction>(value.clone()).unwrap(),
                card
            );
            assert!(serde_json::from_value::<OlderAction>(value).is_err());
            assert!(card.requires_direct_allow(), "{kind}");
        }
    }

    /// Existing-agent messages need a distinct card tag: an older UI must
    /// fail closed instead of offering approval while omitting the message.
    #[test]
    fn running_prompt_cards_fail_an_older_action_decoder() {
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            Stop {},
        }
        let card = super::ApprovalAction::Prompt {
            target: super::ApprovalSession {
                agent_instance: None,
                id: "target".into(),
                title: Some("title".into()),
                host_name: Some("host".into()),
                launch_kind: None,
            },
            launch: crate::SessionLaunch::Command(crate::CommandLaunch {
                custom_agent: None,
                command: "codex".into(),
                agent: Some(crate::LaunchHarness::Codex),
                yolo: false,
                resume: None,
            }),
            screen_yolo: true,
            permission_summary: None,
            attached: true,
            prompt: "first\nsecond\t<script>".into(),
        };
        let value = serde_json::to_value(&card).unwrap();
        assert_eq!(value["kind"], "prompt");
        assert_eq!(
            serde_json::from_value::<super::ApprovalAction>(value.clone()).unwrap(),
            card
        );
        assert!(serde_json::from_value::<OlderAction>(value).is_err());
    }

    /// A separate kind prevents an older UI from offering Allow on a card
    /// that omits a shortcut move. Wrapper-bearing writes still need a
    /// visible Allow even on a host that normally skips cards.
    #[test]
    fn shortcut_template_cards_fail_an_older_action_decoder() {
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            TemplateWrite {},
        }
        let card = super::ApprovalAction::TemplateWriteWithShortcuts {
            name: "fast".into(),
            replaces_existing: true,
            fields: crate::launcher::TemplateFields {
                wrapper_prefix: Some(Some(vec!["with-endpoint".into()])),
                container: None,
                ..Default::default()
            },
            host_name: None,
            shortcuts: super::TemplateShortcutCard {
                quick_launch: Some(super::QuickLaunchCard::Set {
                    moved_from: Some("old".into()),
                }),
                key: Some(super::TemplateKeyCard::Set {
                    key: "1".into(),
                    replaced_key: None,
                    moved_from: None,
                }),
            },
        };
        let value = serde_json::to_value(&card).unwrap();
        assert_eq!(value["kind"], "template_write_with_shortcuts");
        assert_eq!(
            serde_json::from_value::<super::ApprovalAction>(value.clone()).unwrap(),
            card
        );
        assert!(serde_json::from_value::<OlderAction>(value).is_err());
        assert!(card.requires_direct_allow());
    }

    /// Old card payloads must not advertise a new native capability, while the
    /// new answer needs its own wire tag so it cannot be mistaken for raw Allow.
    #[test]
    fn tunnel_offer_defaults_off_and_answer_has_a_distinct_wire_tag() {
        let action = serde_json::from_value::<super::ApprovalAction>(serde_json::json!({
            "kind": "open_url", "url": "http://localhost/", "local_network": true, "preapproved": false
        })).unwrap();
        assert!(matches!(
            action,
            super::ApprovalAction::OpenUrl {
                tunnel_available: false,
                ..
            }
        ));
        assert_eq!(
            serde_json::to_value(super::ApprovalAnswer::TunnelAndOpen).unwrap(),
            "tunnel_and_open"
        );
    }

    /// A page loaded before prompt support must fail to decode this card;
    /// a silently ignored optional field would let it approve unseen text.
    #[test]
    fn initial_prompt_cards_fail_an_older_action_decoder() {
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            Launch {},
        }
        let card = super::ApprovalAction::LaunchWithPrompt {
            verb: super::LaunchVerb::Create,
            host_name: "host".into(),
            cwd: "/work".into(),
            repo: None,
            title: None,
            source: None,
            launch: crate::SessionLaunch::Agent {
                custom_reporting: None,
                selection: crate::LaunchSelection {
                    custom_agent: None,
                    harness: crate::LaunchHarness::Codex,
                    model: None,
                    effort: None,
                    permissions: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                },
                start: vec![
                    "codex".into(),
                    crate::session_launch::FARHELM_ARGS_PLACEHOLDER.into(),
                ],
                resume: None,
            },
            prompt: "first\nsecond".into(),
        };
        let value = serde_json::to_value(&card).unwrap();
        assert_eq!(
            serde_json::from_value::<super::ApprovalAction>(value.clone()).unwrap(),
            card
        );
        assert!(serde_json::from_value::<OlderAction>(value).is_err());
    }
}
