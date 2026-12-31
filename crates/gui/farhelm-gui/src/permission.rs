//! What a session's launch says about permission checks: the permission shield, one classification shared by every
//! surface that shows it.
//!
//! R-B7Q33 defines the shield a session row draws; R-AWCHE has launch and restart approval cards show "one Permissions
//! row using the session list's classification", and prompt cards the same chip presentation (R-04TZ5). Keeping the
//! classification here lets those cards draw the shield a session's row draws for the same launch. Ported from the old
//! app's `list/row.rs` (`session_permission`, `observed_yolo_mode`) and `icons.rs` (`PermissionIcon`) at the reference
//! commit, where the list and the approval cards also shared one classifier.
//!
//! The sidebar-and-session-view area built this first, in the session list's row marks; it moved here unchanged so
//! that the approval cards, its second consumer, need not reach into the session list's private modules. It stays
//! that area's code. What a surface says about the shield (the row's description, a card's chip words) is that
//! surface's own. The classification and its drawings live here.
//!
//! [`words`] is the permission and effort choices' shared names and help (the launcher area's code, moved out of the
//! launcher once other surfaces read them); it sits here because the same surfaces show both.

pub(crate) mod words;

use farhelm_proto::direct_agent::permissions::{
    PermissionEvidence, PermissionRisk, PermissionSummary,
};
use farhelm_proto::{SessionLaunch, StreamKind};

use crate::assets::Icon;
use crate::harness;
use crate::host_text::HostText;
use crate::theme::{Palette, Token};

/// The shield and command help describe the risk without claiming an observation (R-XK5ZE).
/// A missing launch number alone does not signal a dispute (R-86HKJ).
pub(crate) fn launch_dispute(info: &farhelm_proto::SessionInfo) -> Option<&'static str> {
    matches!(info.launch_order, farhelm_proto::LaunchOrder::Disputed(_))
        .then_some("Farhelm received conflicting launch settings. Permission checks may be off.")
}

/// The launcher needs confirmed defaults even when the user intends to change them (R-YXP5M).
/// The conflict blocks these actions regardless of the permission mode.
pub(crate) fn launch_dispute_wait(info: &farhelm_proto::SessionInfo) -> Option<&'static str> {
    launch_dispute(info)
        .map(|_| "Farhelm received conflicting launch settings. Wait for the host to confirm them.")
}

/// A directly integrated agent's launch choices that its command line does not carry (R-X68AF, R-SEM24): Farhelm
/// requests the model, the effort and the permission mode through the agent's protocol once it starts (Antigravity
/// (Farhelm) runs as a bare `agy acp`), so the recorded command alone would under-describe the launch. The session
/// details bar's command field names them in its hover help, which costs the bar no width, and the row's
/// permission hover names them after its stored command. It lives here because both surfaces read it, as both read
/// the shield.
///
/// These are the launch's stored requests, not what the agent ended up using: an unavailable model or effort leaves
/// the agent on its own model or effort, with a warning (R-A6JEC, R-ZE9PQ), and a later `/model` or `/effort` shows
/// only on the session's prompt strip (R-QHC43). So both surfaces word them as requested, never as set or applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProtocolSettings {
    /// The model as the launch chose it, host text (a custom model is whatever the user typed); `None` for the agent's
    /// default.
    pub(crate) model: Option<HostText>,
    /// The effort's name, the launcher's own words (a custom effort is the user's, drawn as host text).
    pub(crate) effort: HostText,
    /// The permission mode's name, the launcher's own words.
    pub(crate) permission: &'static str,
}

impl ProtocolSettings {
    /// The choices `launch` requested through the agent's protocol, or `None` when its agent is not directly integrated
    /// (`AgentKind::stream_kind`, the one answer to whether a session's main surface is a stream of the agent's
    /// protocol) or the session was not an agent launch. The details bar's command field and the row's permission
    /// hover both name them (R-X68AF).
    pub(crate) fn of(launch: &SessionLaunch) -> Option<Self> {
        let SessionLaunch::Agent { selection, .. } = launch else {
            return None;
        };
        if selection.harness.agent_kind().stream_kind() != farhelm_proto::StreamKind::DirectAgent {
            return None;
        }
        let stored = selection.harness.stored_permission(selection.permissions);
        Some(ProtocolSettings {
            model: selection.model.as_deref().map(HostText::from_host),
            effort: HostText::from_host(words::launch_effort_label(selection.effort.as_ref())),
            permission: words::permission_display(stored),
        })
    }
}

/// Drawings shared by launch modes with the same permission classification.
/// Each surface can explain the specific mode in its description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shield {
    /// The slashed shield in amber covers YOLO, custom flags, agents with no
    /// recorded permission, commands asserted YOLO, and observed bypass modes.
    Yolo,
    /// The plain shield, in green: an agent launch in guarded or an approval mode, or a command asserted not YOLO.
    Shielded,
    /// The amber question mark covers unclassified commands and conflicting launch records.
    Unknown,
}

impl Shield {
    /// The bundled drawing.
    pub(crate) const fn icon(self) -> Icon {
        match self {
            Shield::Yolo => Icon::PermissionYolo,
            Shield::Shielded => Icon::PermissionShielded,
            Shield::Unknown => Icon::PermissionUnknown,
        }
    }

    /// Amber signals YOLO or a launch whose permission is unknown.
    /// A selected session row uses its selection foreground for either mark.
    pub(crate) const fn ink(self, palette: &Palette) -> Token {
        match self {
            Shield::Yolo | Shield::Unknown => palette.warn,
            Shield::Shielded => palette.ok,
        }
    }
}

/// Use the stored permission for agent launches and the assertion for commands.
/// The caller handles shells. Legacy records carry no permission assertion.
fn launched(launch: &SessionLaunch) -> Shield {
    match launch.yolo() {
        Some(true) => Shield::Yolo,
        Some(false) => Shield::Shielded,
        None => Shield::Unknown,
    }
}

/// What the supervisor's run-scoped YOLO latch (`screen_yolo`) rests on, which decides how the row's hover and
/// screen-reader text name the evidence (R-X3YRS). The supervisor publishes one flag for both kinds of agent, so the
/// flag alone cannot say whether a status line was read or a protocol gave the evidence; the launch's agent type can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObservedYolo {
    /// A terminal agent's status line showed a mode without checks, named in the agent's own words
    /// ([`harness::screen_yolo_mode`]).
    StatusLine(&'static str),
    /// A directly integrated agent reported over its protocol that it switched to a mode that runs without asking, or
    /// the user asked it to switch to one and lost output left the switch unanswered, which the supervisor counts as
    /// made (R-2G0T3). The row has no mode name to quote: the session listing carries only the flag, and the mode
    /// itself is in the agent's own session stream.
    Protocol,
}

/// The observation behind `screen_yolo` for `launch`, or `None` when the flag is unset or the launch's agent is one
/// the supervisor never latches for. A terminal agent counts only when the supervisor reads its status line
/// ([`harness::screen_yolo_mode`]); a directly integrated agent has no status line, and its protocol is what latches.
/// Which of the two an agent is comes from `AgentKind::stream_kind`, the one answer to whether a session is a direct
/// agent (the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs`), so no harness is named here. A legacy
/// launch has no agent type, so it never has an observation, whatever an inconsistent peer sent.
pub(crate) fn observed_yolo(launch: &SessionLaunch, screen_yolo: bool) -> Option<ObservedYolo> {
    if !screen_yolo {
        return None;
    }
    let harness = launch.agent_type()?;
    match harness.agent_kind().stream_kind() {
        StreamKind::Grid => harness::screen_yolo_mode(harness).map(ObservedYolo::StatusLine),
        StreamKind::DirectAgent => Some(ObservedYolo::Protocol),
    }
}

/// Evidence about a running session never changes the proposed settings
/// on a launch or restart card. A disconnected row retains its warnings
/// but can no longer establish that the agent checks before acting.
pub(crate) fn session_shield(
    launch: &SessionLaunch,
    screen_yolo: bool,
    summary: Option<PermissionSummary>,
    stale: bool,
) -> Option<Shield> {
    let original = permission(launch, screen_yolo)?;
    if direct_launch(launch)
        && (stale || !summary.is_some_and(|s| s.guarded(launch.yolo() != Some(false))))
    {
        return Some(Shield::Yolo);
    }
    Some(original)
}

/// A command can name an agent without using its direct protocol.
fn direct_launch(launch: &SessionLaunch) -> bool {
    launch.agent_selection().is_some_and(|selection| {
        selection.harness.agent_kind().stream_kind() == StreamKind::DirectAgent
    })
}

/// Both menus and the shield explain the strongest warning first.
/// A restrictive mode today cannot undo earlier unrestricted access.
pub(crate) fn permission_warning(
    evidence: PermissionSummary,
    screen_yolo: bool,
) -> Option<&'static str> {
    Some(
        if evidence.launch_bypass && evidence.observed_unrestricted {
            "Skip permissions is on for this session. YOLO observed"
        } else if evidence.launch_bypass {
            "Skip permissions is on for this session"
        } else if evidence.observed_unrestricted {
            "YOLO observed"
        } else if evidence.accepted_unrestricted {
            "The agent accepted unrestricted access"
        } else if evidence.possible_bypass || screen_yolo {
            "The agent may have run without permission checks"
        } else if evidence.pending_elevation {
            "A request for broader access is pending"
        } else {
            return None;
        },
    )
}

/// Explain the strongest evidence first. Older supervisors combined
/// inferred switches and observations in one flag. Only a separate
/// root report warrants calling a bypass observed. A run-long warning
/// can outlive the last reliable reading of the current permissions.
pub(crate) fn direct_evidence(
    launch: &SessionLaunch,
    screen_yolo: bool,
    summary: Option<PermissionSummary>,
    stale: bool,
) -> Option<String> {
    if !direct_launch(launch) {
        return None;
    }
    let evidence = summary.unwrap_or_default();
    let unknown = stale
        || evidence.source == PermissionEvidence::Unknown
        || evidence.risk == PermissionRisk::Unknown;
    if let Some(reason) = permission_warning(evidence, screen_yolo) {
        return Some(if unknown {
            format!("{reason}. Current permissions are unknown")
        } else {
            reason.to_owned()
        });
    }
    Some(
        if unknown {
            "Current permissions are unknown"
        } else {
            match (evidence.risk, evidence.source) {
                (PermissionRisk::Restricted, PermissionEvidence::Reported) => {
                    "The agent reports restricted access"
                }
                (PermissionRisk::Restricted, PermissionEvidence::Accepted) => {
                    "The agent accepted restricted access"
                }
                (PermissionRisk::Unrestricted, _) => "The agent has unrestricted access",
                _ => "Current permissions are unknown",
            }
        }
        .to_owned(),
    )
}

/// The shield for a launch or terminal session. The YOLO shield when the supervisor observed the agent in a mode without checks (its
/// status line, or a direct agent's reported switch), else what the launch earns. R-X3YRS and R-P951M: a definite
/// reading turns "any shield other than YOLO or asserted-YOLO into the YOLO shield", and "never makes a shield safer",
/// which holds by construction, since an observation only ever yields the loudest shield. Display only (R-9K96Q): the
/// stored launch is what every decision reads. A shell has no shield, even if an old or inconsistent peer sends a
/// screen observation.
pub(crate) fn permission(launch: &SessionLaunch, screen_yolo: bool) -> Option<Shield> {
    if launch.is_shell() {
        return None;
    }
    Some(if observed_yolo(launch, screen_yolo).is_some() {
        Shield::Yolo
    } else {
        launched(launch)
    })
}
