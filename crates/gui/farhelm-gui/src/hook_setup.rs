//! The two agents whose settings allow Farhelm to install persistent conversation hooks. The settings page and
//! launch prompt describe the same write and the same effect on sessions outside Farhelm.

use farhelm_helm_client::{ApiPath, PathError};
use farhelm_proto::ui_channel::Preferences;
use farhelm_proto::{AgentKind, LaunchHarness};

/// The GUI wording and setting identity for a supported vendor. The protocol owns the capability predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum HookAgent {
    Grok,
    Antigravity,
}

impl HookAgent {
    pub(crate) const ALL: [Self; 2] = [Self::Grok, Self::Antigravity];

    pub(crate) const fn index(self) -> usize {
        self as usize
    }

    /// Find a settings page from a launch's declared kind or the supervisor's session fact.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) const fn for_kind(kind: AgentKind) -> Option<Self> {
        match kind {
            AgentKind::Grok => Some(Self::Grok),
            AgentKind::Antigravity => Some(Self::Antigravity),
            AgentKind::Claude
            | AgentKind::AntigravityAcp
            | AgentKind::Codex
            | AgentKind::ClaudeDirect
            | AgentKind::CodexDirect
            | AgentKind::Goose
            | AgentKind::Pi
            | AgentKind::Omp
            | AgentKind::Muse
            | AgentKind::Custom
            | AgentKind::Generic => None,
        }
    }

    /// The launcher can still hold an old Grok choice during repair. Sharing the hook file with
    /// Grok Build doesn't make that choice eligible for a setup offer.
    pub(crate) fn for_harness(harness: LaunchHarness) -> Option<Self> {
        if harness.is_retired() {
            return None;
        }
        Self::for_kind(harness.agent_kind())
    }

    /// Settings has one page per offered agent. Both generations of Grok use the same route and dismissal.
    pub(crate) const fn harness(self) -> LaunchHarness {
        match self {
            Self::Grok => LaunchHarness::GrokBuild,
            Self::Antigravity => LaunchHarness::Antigravity,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        crate::harness::name(self.harness())
    }

    pub(crate) fn route(self) -> Result<ApiPath, PathError> {
        let kind = match self {
            Self::Grok => "grok",
            Self::Antigravity => "antigravity",
        };
        ApiPath::api(&["agent-hook-setup", kind])
    }

    /// This setting's focus target is independent of the agent's trust and hint switches.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Grok => "settings-grok-hook-setup",
            Self::Antigravity => "settings-antigravity-hook-setup",
        }
    }

    pub(crate) const fn error_id(self) -> &'static str {
        match self {
            Self::Grok => "settings-grok-hook-setup-error",
            Self::Antigravity => "settings-antigravity-hook-setup-error",
        }
    }

    pub(crate) const fn dismissal_id(self) -> &'static str {
        match self {
            Self::Grok => "settings-grok-hook-setup-hint",
            Self::Antigravity => "settings-antigravity-hook-setup-hint",
        }
    }

    pub(crate) const fn dismissal_field(self) -> &'static str {
        match self {
            Self::Grok => "grok_hook_hint_dismissed",
            Self::Antigravity => "antigravity_hook_hint_dismissed",
        }
    }

    /// The launcher and session band read the same pushed dismissal as the settings switch.
    pub(crate) const fn dismissal(self, prefs: &Preferences) -> Option<bool> {
        match self {
            Self::Grok => prefs.grok_hook_hint_dismissed,
            Self::Antigravity => prefs.antigravity_hook_hint_dismissed,
        }
    }

    /// The launcher and Settings share this wording so both distinguish tracking from the setup choice (R-0WHNW).
    pub(crate) fn consent(self) -> String {
        let agent = self.name();
        format!(
            "Without conversation tracking, Restart isn't available because Farhelm doesn't know which {agent} conversation to resume. Setting it up installs Farhelm's hooks in {agent}'s configuration on every host where you start it, and they stay installed afterward. Outside Farhelm, {agent} still invokes them, and they quietly do nothing."
        )
    }

    /// Say which only file or directory to remove if the user wants to undo prior installations after turning it off.
    pub(crate) const fn removal(self) -> &'static str {
        match self {
            Self::Grok => {
                "Turning this off leaves the hooks in place. To remove them, delete ~/.grok/hooks/farhelm.json (or $GROK_HOME/hooks/farhelm.json if the supervisor has GROK_HOME set)."
            }
            Self::Antigravity => {
                "Turning this off leaves the hooks in place. To remove them, delete ~/.gemini/config/plugins/farhelm/."
            }
        }
    }
}
