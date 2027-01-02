//! Structured launch intent shared by the helm and supervisor.
//!
//! The helm fills the permission and workspace-trust choices for a new
//! launch. An omitted model or effort lets the harness choose its default.
//! Plain shells have neither agent options nor an agent permission mode.
//! The supervisor stores the resolved choices beside argv so plain Restart
//! and Replace can reuse the command. A saved agent launch with no recorded
//! permission is treated as YOLO because its safety mode is unknown.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// A resolved one-time start, separate from the session's durable launch.
///
/// The helm fills an existing resume command or composes a named start for a
/// harness without conversation reporting. The supervisor runs this argv for
/// this request only; captured identity still comes solely from agent reports.
/// Keeping the selector beside argv binds both into create retry identity and
/// lets admission validate it before any process can be stopped or started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedConversationStart {
    pub conversation: String,
    pub argv: Vec<String>,
}

crate::enum_with_all! {
    /// The command-line harness selected for a structured launch.
    ///
    /// This is distinct from [`crate::AgentKind`]. `AgentKind` describes the
    /// supervisor features available after a process starts; this enum preserves
    /// the harness the user selected. Cursor, OpenCode and the plain shells
    /// share the generic runtime. The launch type still carries their
    /// distinct choices and permissions.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum LaunchHarness {
        /// Saved Cursor launches keep their Generic runtime and their original permissions.
        /// The wire word also keeps `cursor` reserved against new custom registrations.
        Cursor,
        /// Earlier sessions and templates retain the original Grok choice. A stored
        /// `grok` must never silently select the unified CLI.
        Grok,
        Codex,
        /// The app-server integration has its own wire identity. A stored `codex` always opens a terminal.
        #[serde(rename = "codex-direct")]
        CodexDirect,
        Claude,
        /// Explicit SDK choice. Existing Claude selections and model-only
        /// requests still open the terminal.
        #[serde(rename = "claude-direct")]
        ClaudeDirect,
        Muse,
        /// Goose's OpenRouter-backed terminal session command.
        Goose,
        /// Pi's OpenRouter-backed terminal command.
        Pi,
        /// OMP's OpenRouter-backed terminal command — the Pi fork's launch
        /// surface, compiled beside Pi's with OMP's own approval-mode and
        /// thinking flags. Like Pi, an OMP launch is a report-only integration:
        /// the structured choice records intent, while conversation capture and
        /// resume stay the supervisor's `AgentKind::Omp` behavior.
        Omp,
        /// OpenCode's terminal UI, intentionally kept on the generic runtime
        /// integration because Farhelm does not capture or resume its sessions.
        OpenCode,
        /// Unified Grok Build 2.x. The hook file and integration kind are shared
        /// with old Grok. The launch tag distinguishes the two on disk and on the wire.
        #[serde(rename = "grok-build")]
        GrokBuild,
        /// Antigravity CLI. Launch choices work with or without its manual hooks.
        Antigravity,
        /// Experimental: Antigravity driven over the Agent Client Protocol (`agy acp`) instead of its terminal UI.
        /// The session's main surface is a direct-agent stream rather than a terminal
        /// ([`crate::AgentKind::stream_kind`]); the supervisor applies its model, effort and Guarded mode over the
        /// protocol, so its compiled command carries none of them. Its user-typed and wire word is `antigravity-acp`,
        /// which `custom_agents::validate_id` reserves against new custom agent IDs by trying this enum's decoder; a
        /// custom agent registered under that ID before the reservation is covered by R-7K330.
        #[serde(rename = "antigravity-acp")]
        AntigravityAcp,
        /// An interactive Bash shell on the host's PATH.
        Bash,
        /// An interactive Zsh shell on the host's PATH.
        Zsh,
        /// A user-provided integration whose catalog ID travels beside the harness.
        Custom,
    }
}

/// What the saved launch tells us about compatibility across CLI upgrades.
/// This is derived from the original choice. The integration kind alone
/// cannot distinguish the two Grok contracts.
#[derive(Debug, Clone, Copy)]
pub(crate) enum LaunchCompatibility {
    Ordinary,
    /// Hidden from new launches, but an already composed request can still start.
    Retired,
    /// A completed request can replay. Starting the old command is unsafe.
    OldGrok,
    /// The 2.x CLI requires a version check and reports identity before saving.
    UnifiedGrok,
}

#[warn(clippy::wildcard_enum_match_arm)]
impl LaunchCompatibility {
    /// Vendor-specific code still needs to distinguish the stored record formats.
    pub(crate) const fn is_old_grok(self) -> bool {
        match self {
            Self::OldGrok => true,
            Self::Ordinary | Self::Retired | Self::UnifiedGrok => false,
        }
    }

    /// A missing or older choice must never admit unified records.
    pub(crate) const fn is_grok_build(self) -> bool {
        match self {
            Self::UnifiedGrok => true,
            Self::Ordinary | Self::Retired | Self::OldGrok => false,
        }
    }

    /// The `--agent` word of the agent type to choose instead of one that is
    /// no longer offered, or `None` when it is offered or has no successor.
    const fn replacement_flag_value(self) -> Option<&'static str> {
        match self {
            Self::OldGrok => Some("grok-build"),
            Self::Ordinary | Self::Retired | Self::UnifiedGrok => None,
        }
    }
}

/// How a named start on this harness can produce a replacement capture. The selector is never itself a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedConversationCapture {
    /// Farhelm has an ordinary report path on a named start. An accepted report still determines the capture.
    Always,
    /// The named conversation can report only if it carries a reporter from an earlier Farhelm launch.
    ExistingReporter,
    /// The named start offers no capture, even when the harness supports a one-time selector.
    Never,
}

#[warn(clippy::wildcard_enum_match_arm)]
impl LaunchHarness {
    /// The fixed choices for new launches, including the shells. Declaration order also determines
    /// discovery order. Keep each experimental variant beside its terminal agent.
    pub const BUILT_INS: &'static [Self] = match Self::ALL {
        [Self::Cursor, Self::Grok, built_ins @ .., Self::Custom] => built_ins,
        _ => panic!(
            "the built-in choices must sit between unavailable types and the custom catalog marker"
        ),
    };

    /// Keep selections and command declarations under the same upgrade rules.
    /// A legacy session has only its stored kind ([`crate::SessionLaunch`]).
    pub(crate) const fn compatibility(self) -> LaunchCompatibility {
        match self {
            Self::Cursor => LaunchCompatibility::Retired,
            Self::Grok => LaunchCompatibility::OldGrok,
            Self::GrokBuild => LaunchCompatibility::UnifiedGrok,
            Self::Codex
            | Self::ClaudeDirect
            | Self::CodexDirect
            | Self::Claude
            | Self::Muse
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::OpenCode
            | Self::Antigravity
            | Self::AntigravityAcp
            | Self::Bash
            | Self::Zsh
            | Self::Custom => LaunchCompatibility::Ordinary,
        }
    }

    /// The helm refuses this agent type on a new launch, including a command declaration.
    /// Recovering an existing result still needs the original shape and permissions.
    pub const fn is_retired(self) -> bool {
        match self.compatibility() {
            LaunchCompatibility::Retired | LaunchCompatibility::OldGrok => true,
            LaunchCompatibility::Ordinary | LaunchCompatibility::UnifiedGrok => false,
        }
    }

    /// The two Grok versions have the same executable name. Only an unwrapped
    /// structured launch can check it without speculatively running user code.
    pub const fn requires_unified_version_check(self) -> bool {
        match self.compatibility() {
            LaunchCompatibility::UnifiedGrok => true,
            LaunchCompatibility::Ordinary
            | LaunchCompatibility::Retired
            | LaunchCompatibility::OldGrok => false,
        }
    }

    /// Which stored Grok invocation a vendor-specific reader is handling.
    pub const fn is_old_grok(self) -> bool {
        self.compatibility().is_old_grok()
    }

    /// Only an explicitly selected or declared 2.x invocation uses the unified records.
    pub const fn is_grok_build(self) -> bool {
        self.compatibility().is_grok_build()
    }

    /// A refusal without advice, for callers that know which field to change.
    pub fn unoffered_reason(self) -> Option<String> {
        self.is_retired()
            .then(|| format!("{} is no longer offered", self.display_name()))
    }

    /// The same refusal applies to a new agent choice and to a declaration on an authored
    /// command. The caller names the field or flag that supplied the choice.
    ///
    /// The app shows these words too, so they name no command-line option. A caller that answers flags adds the
    /// option from [`Self::replacement_flag_value`].
    pub fn require_offered(self) -> Result<(), String> {
        let Some(reason) = self.unoffered_reason() else {
            return Ok(());
        };
        let remedy = if self.compatibility().is_old_grok() {
            " Choose Grok Build 2.x instead."
        } else {
            ""
        };
        Err(format!(
            "{reason}. Change or remove the agent type.{remedy}"
        ))
    }

    /// What to pass to `--agent` instead of this agent type when [`Self::require_offered`] refuses it and it has a
    /// successor. For refusals of flags only: elsewhere the user has no `--agent` to pass.
    pub const fn replacement_flag_value(self) -> Option<&'static str> {
        self.compatibility().replacement_flag_value()
    }

    /// The product name for an agent type in listings and launch descriptions. The custom
    /// catalog marker names the type only. A registered entry supplies its own display name.
    /// This is the full product name ("Claude Code"); `AgentKind::display_name` keeps the short
    /// agent name ("Claude") that session-level wording uses, so the two deliberately differ.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Cursor => "Cursor",
            Self::Codex => "Codex",
            Self::ClaudeDirect => "Claude (Farhelm)",
            Self::CodexDirect => "Codex (Farhelm)",
            Self::Claude => "Claude Code",
            Self::Muse => "Muse Code",
            Self::Goose => "Goose",
            Self::Pi => "Pi",
            Self::Omp => "OMP",
            Self::OpenCode => "OpenCode",
            Self::Grok => "Grok (old)",
            Self::GrokBuild => "Grok Build 2.x",
            Self::Antigravity => "Antigravity",
            Self::AntigravityAcp => "Antigravity (Farhelm)",
            Self::Bash => "Bash",
            Self::Zsh => "Zsh",
            Self::Custom => "Custom agent",
        }
    }

    /// Custom launches resolve an ID in the helm's user catalog and use that entry's separate literal command.
    pub const fn uses_custom_catalog(self) -> bool {
        match self {
            Self::Custom => true,
            Self::Cursor
            | Self::Codex
            | Self::Claude
            | Self::Muse
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::OpenCode
            | Self::Grok
            | Self::GrokBuild
            | Self::Antigravity
            | Self::ClaudeDirect
            | Self::CodexDirect
            | Self::AntigravityAcp
            | Self::Bash
            | Self::Zsh => false,
        }
    }

    /// Plain shells use the same structured launch path as agents, but have
    /// no agent permission mode or conversation to resume.
    pub const fn is_shell(self) -> bool {
        match self {
            Self::Bash | Self::Zsh => true,
            Self::Cursor
            | Self::Codex
            | Self::Claude
            | Self::Muse
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::OpenCode
            | Self::Grok
            | Self::GrokBuild
            | Self::Antigravity
            | Self::ClaudeDirect
            | Self::CodexDirect
            | Self::AntigravityAcp
            | Self::Custom => false,
        }
    }

    /// Whether this harness is an experimental integration. What each surface does with that is R-X7A0R's
    /// (part `direct-agents`); this answer is the one place an integration is marked experimental.
    pub const fn is_experimental(self) -> bool {
        match self {
            Self::ClaudeDirect | Self::CodexDirect | Self::AntigravityAcp => true,
            Self::Cursor
            | Self::Codex
            | Self::Claude
            | Self::Muse
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::OpenCode
            | Self::Grok
            | Self::GrokBuild
            | Self::Antigravity
            | Self::Bash
            | Self::Zsh
            | Self::Custom => false,
        }
    }

    /// Whose release-catalog rows supply this harness's model and effort choices.
    ///
    /// Every harness owns its own rows except an experimental direct-integration variant, which offers exactly the
    /// models and efforts of the harness it drives (Antigravity (Farhelm) offers Antigravity's Gemini rows). The rows
    /// keep naming that primary harness, so it stays the single owner of each model ID and family: a bare
    /// `--model gemini-4-neon` or a family word still picks Antigravity (TUI), never the experimental variant
    /// (R-CYK8Y). Wherever the question is "does this harness offer this model or effort", ask the row
    /// ([`crate::launcher::LaunchCatalogModel::offered_by`]) rather than comparing its `harness` with this one.
    pub const fn model_catalog(self) -> LaunchHarness {
        match self {
            Self::ClaudeDirect => Self::Claude,
            Self::CodexDirect => Self::Codex,
            Self::AntigravityAcp => Self::Antigravity,
            Self::Cursor
            | Self::Codex
            | Self::Claude
            | Self::Muse
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::OpenCode
            | Self::Grok
            | Self::GrokBuild
            | Self::Antigravity
            | Self::Bash
            | Self::Zsh
            | Self::Custom => self,
        }
    }

    /// Whether a resolved command launch may carry this declaration. For a new choice
    /// the helm also checks [`Self::is_retired`].
    ///
    /// A declared type buys that type's status reading, reporting and Restart for a command the user wrote. Shells
    /// are refused because they are launch types of their own (R-8TXJ4), and a directly integrated harness because
    /// its integration is a protocol Farhelm cannot speak to an arbitrary command line (R-YHNGN).
    pub const fn declarable_by_command(self) -> bool {
        match self {
            Self::Bash
            | Self::Zsh
            | Self::ClaudeDirect
            | Self::CodexDirect
            | Self::AntigravityAcp => false,
            Self::Cursor
            | Self::Codex
            | Self::Claude
            | Self::Muse
            | Self::Goose
            | Self::Pi
            | Self::Omp
            | Self::OpenCode
            | Self::Grok
            | Self::GrokBuild
            | Self::Antigravity
            | Self::Custom => true,
        }
    }

    /// Whether a command-line prompt leaves this harness interactive.
    /// Muse accepts one on a fresh start, but its resume subcommand accepts
    /// only a session reference. Goose's interactive session has no prompt
    /// argument. Pi treats a leading `@` as a file attachment even after `--`,
    /// so it cannot preserve arbitrary literal messages. These are launch-harness
    /// facts, independent of reporting kind.
    pub const fn supports_initial_prompt(self, named: bool) -> bool {
        match self {
            LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => false,
            LaunchHarness::Muse | LaunchHarness::ClaudeDirect => !named,
            LaunchHarness::Cursor
            | LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp => true,
        }
    }

    /// Literal arguments appended after Farhelm expands its own placeholders.
    /// Positional prompts follow an option terminator, so leading hyphens
    /// cannot become agent options. OpenCode and Antigravity attach the
    /// value to a dedicated flag, so even a prompt of `--help` stays data.
    /// This must never be added to the session's reusable launch or resume argv.
    ///
    /// A direct-integration harness accepts an initial prompt ([`Self::supports_initial_prompt`]) but takes it as
    /// the first protocol turn, never as an argument, so it is refused here: a caller that reaches this for one has
    /// skipped the stream-kind dispatch and must not silently run the agent without the user's message.
    pub fn initial_prompt_arguments(self, prompt: &str) -> Result<Vec<String>, String> {
        match self {
            LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp => Err(format!(
                "{} takes its initial prompt as the first protocol turn, not as an argument",
                self.display_name()
            )),
            LaunchHarness::Goose => Err("Goose does not accept an initial prompt".into()),
            LaunchHarness::Pi => Err("Pi cannot accept an arbitrary literal initial prompt".into()),
            LaunchHarness::Custom => Err("a custom agent does not accept an initial prompt".into()),
            LaunchHarness::Bash | LaunchHarness::Zsh => {
                Err("a shell session does not accept an initial prompt".into())
            }
            LaunchHarness::OpenCode => Ok(vec![format!("--prompt={prompt}")]),
            LaunchHarness::Antigravity => Ok(vec![format!("--prompt-interactive={prompt}")]),
            LaunchHarness::Cursor
            | LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Omp
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild => Ok(vec!["--".into(), prompt.into()]),
        }
    }

    /// Whether `order` lists every harness exactly once: the check behind a
    /// UI display order that differs from declaration order.
    ///
    /// A `const fn` so a display order can assert it at compile time
    /// (`const _: () = assert!(LaunchHarness::is_ordering_of_all(&ORDER));`).
    /// That turns "a new harness is missing from this picker" into a build
    /// failure at the list that needs a decision about where it goes.
    pub const fn is_ordering_of_all(order: &[LaunchHarness]) -> bool {
        Self::is_ordering(order, Self::ALL)
    }

    /// The fixed part of a picker is exhaustive over built-in harnesses. The custom choices are data.
    pub const fn is_ordering_of_built_ins(order: &[LaunchHarness]) -> bool {
        Self::is_ordering(order, Self::BUILT_INS)
    }

    const fn is_ordering(order: &[LaunchHarness], expected: &[LaunchHarness]) -> bool {
        if order.len() != expected.len() {
            return false;
        }
        let mut i = 0;
        while i < expected.len() {
            let mut seen = 0;
            let mut j = 0;
            while j < order.len() {
                if order[j] as usize == expected[i] as usize {
                    seen += 1;
                }
                j += 1;
            }
            if seen != 1 {
                return false;
            }
            i += 1;
        }
        true
    }

    /// Which prompts Settings can list for this agent (R-GY219). The supervisor's
    /// `agent_kind::screen_fixtures` tests compare this answer with captured waits
    /// so the list keeps up when a reader learns a new prompt.
    ///
    /// Asked of the launch harness, not the integration kind, because Grok Build
    /// and the retired Grok share a kind and only Grok Build's screens are read.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub const fn waiting_alert_support(self) -> crate::WaitingAlertSupport {
        use crate::WaitingAlertSupport;
        match self {
            // Direct agents report waiting requests over their protocol.
            Self::Claude
            | Self::Codex
            | Self::Muse
            | Self::GrokBuild
            | Self::CodexDirect
            | Self::ClaudeDirect
            | Self::AntigravityAcp => WaitingAlertSupport::QuestionsAndApprovals,
            Self::Antigravity => WaitingAlertSupport::WorkspaceTrustOnly,
            Self::Goose
            | Self::Grok
            | Self::Pi
            | Self::Omp
            | Self::Cursor
            | Self::OpenCode
            | Self::Bash
            | Self::Zsh
            | Self::Custom => WaitingAlertSupport::None,
        }
    }

    /// The supervisor integration a structured launch of this harness runs
    /// under.
    ///
    /// The one place the pairing is stated: the helm compiles a launch with
    /// it, the supervisor refuses a create whose harness and kind disagree,
    /// and its store refuses a row that recorded a mismatched pair, so a copy
    /// that drifted would make a valid create look invalid on one side only.
    /// Exhaustive so a new harness has to choose its integration here.
    pub fn agent_kind(self) -> crate::AgentKind {
        use crate::AgentKind;
        match self {
            LaunchHarness::Codex => AgentKind::Codex,
            LaunchHarness::ClaudeDirect => AgentKind::ClaudeDirect,
            LaunchHarness::CodexDirect => AgentKind::CodexDirect,
            LaunchHarness::Claude => AgentKind::Claude,
            LaunchHarness::Muse => AgentKind::Muse,
            LaunchHarness::Cursor
            | LaunchHarness::OpenCode
            | LaunchHarness::Bash
            | LaunchHarness::Zsh => AgentKind::Generic,
            LaunchHarness::Goose => AgentKind::Goose,
            LaunchHarness::Pi => AgentKind::Pi,
            LaunchHarness::Omp => AgentKind::Omp,
            LaunchHarness::Grok | LaunchHarness::GrokBuild => AgentKind::Grok,
            LaunchHarness::Antigravity => AgentKind::Antigravity,
            LaunchHarness::AntigravityAcp => AgentKind::AntigravityAcp,
            LaunchHarness::Custom => AgentKind::Custom,
        }
    }

    /// A named start in the launcher has no session yet. Ask the same
    /// question about autonomous work as Restart asks of a stored session.
    pub fn requires_goal_inspection(self) -> bool {
        self.agent_kind().requires_goal_inspection()
    }

    /// The kind a structured row stored before launch kinds existed.
    ///
    /// Conversion validates historical data against its original vocabulary:
    /// Muse was Generic then. Using today's mapping would discard a valid saved
    /// Muse selection when it gains an integration. This does not backfill a
    /// resume command or change the kind derived from a current launch.
    pub(crate) fn pre_launch_agent_kind(self) -> crate::AgentKind {
        use crate::AgentKind;
        match self {
            LaunchHarness::Muse | LaunchHarness::Cursor | LaunchHarness::OpenCode => {
                AgentKind::Generic
            }
            LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => self.agent_kind(),
        }
    }

    /// Claude's SDK needs separate consent on this helm. Sharing the
    /// terminal agent's catalog or folder trust does not confer it.
    pub const fn requires_claude_consent(self) -> bool {
        match self {
            Self::ClaudeDirect => true,
            Self::Claude
            | Self::CodexDirect
            | Self::Codex
            | Self::Muse
            | Self::Pi
            | Self::Antigravity
            | Self::Cursor
            | Self::Goose
            | Self::OpenCode
            | Self::Omp
            | Self::Grok
            | Self::GrokBuild
            | Self::AntigravityAcp
            | Self::Bash
            | Self::Zsh
            | Self::Custom => false,
        }
    }

    /// Whether a structured launch can carry a workspace-trust choice.
    /// Settings supplies it for new compositions. A saved launch carries
    /// the choice used by plain Restart and Replace.
    ///
    /// Exhaustive, like every per-harness capability here, so a new harness
    /// is a compile error until it answers.
    pub const fn offers_workspace_trust(self) -> bool {
        match self {
            LaunchHarness::Claude
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::Codex
            | LaunchHarness::Muse
            | LaunchHarness::Pi
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity => true,
            LaunchHarness::Cursor
            | LaunchHarness::Goose
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Grok
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => false,
        }
    }

    /// The names of the agent's own option that makes it trust the launch
    /// folder for good, beyond this run and outside Farhelm. Empty when its
    /// trust option lasts for one run or it has none.
    ///
    /// Approving such a launch changes more than one session, so its card says
    /// so and its folder is fixed before the user is asked, whether Farhelm
    /// passes the option for the Settings switch or the user wrote it in
    /// Custom permission flags (R-HMFAM, R-FEC0R).
    ///
    /// Claude has no such option. Farhelm edits Claude's trust list itself, and
    /// that is disclosed beside its switch.
    pub const fn lasting_trust_options(self) -> &'static [&'static str] {
        match self {
            // The second is an alias that Grok 2.0.31 leaves out of its help.
            LaunchHarness::GrokBuild => &["--trust", "--trust-folder"],
            LaunchHarness::Claude
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::Codex
            | LaunchHarness::Muse
            | LaunchHarness::Pi
            | LaunchHarness::Antigravity
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Cursor
            | LaunchHarness::Goose
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Grok
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => &[],
        }
    }

    /// The option that moves the agent out of the folder Farhelm starts it in,
    /// if it must not be in Custom permission flags (R-QTED7).
    ///
    /// Only Grok Build's is refused. Its `--trust` trusts the folder this
    /// option names, for good, so a user could allow trust for one folder and
    /// give it to another. `--worktree` is left alone: it works on a copy of
    /// the repository Farhelm shows. Other agents' options of this kind were
    /// not examined.
    pub const fn own_folder_option(self) -> Option<&'static str> {
        match self {
            LaunchHarness::GrokBuild => Some("--cwd"),
            LaunchHarness::Claude
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::Codex
            | LaunchHarness::Muse
            | LaunchHarness::Pi
            | LaunchHarness::Antigravity
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Cursor
            | LaunchHarness::Goose
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Grok
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => None,
        }
    }

    /// Whether this harness offers a model choice
    /// ([`LaunchSelection::model`]).
    ///
    /// A harness without one (Grok, whose CLI model contract this release
    /// does not carry) takes neither a model nor an effort: the launcher hides
    /// its model control, lists no models for it, clears both fields when the
    /// user switches to it, and treats a selection carrying either as
    /// incompatible. The helm validates the final request on its own.
    pub const fn offers_model(self) -> bool {
        match self {
            LaunchHarness::Cursor
            | LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Custom => true,
            LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh => false,
        }
    }

    /// Check a built-in model before looking up its owner. In particular, a foreign provider is
    /// never usable with OpenCode, even if the catalog lists the ID for some other agent.
    /// Callers check `offers_model` first and use the registered agent's own rules for custom agents.
    /// The launcher shows these errors directly, so keep the supplied text out of them.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn validate_builtin_model_id(self, model: &str) -> Result<(), String> {
        validate_model_id_shape(model)?;
        match self {
            LaunchHarness::OpenCode => match model.split_once('/') {
                None => Ok(()),
                Some(("opencode", name)) if !name.is_empty() => Ok(()),
                Some(("opencode", "")) => Err("Enter a model name after the OpenCode provider prefix. To use the model from your OpenCode configuration, leave Model blank (Agent default).".into()),
                Some(_) => Err("Farhelm can only choose OpenCode's own models. To use the model from your OpenCode configuration, leave Model blank (Agent default).".into()),
            },
            LaunchHarness::Cursor
            | LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => Ok(()),
        }
    }

    /// The release catalog's spelling of a model typed for this harness: the
    /// form every catalog lookup (ownership, effort offering) must compare,
    /// while the selection keeps the text the user typed.
    ///
    /// OpenCode accepts a bare Zen model name as well as its `opencode/`
    /// spelling (R-DZD9X), but its catalog entries are listed only under the
    /// provider-qualified form. Several bare Zen names (`gpt-6-luna`, for
    /// one) are also catalog entries of another harness, so comparing the
    /// typed text read an OpenCode launch of `gpt-6-luna` as a Codex model:
    /// the helm refused it and the browser switched the harness to Codex. A
    /// value that already names a provider is returned unchanged; whether
    /// that provider is allowed is decided by [`Self::validate_builtin_model_id`].
    /// A harness that borrows another's catalog rows
    /// ([`Self::model_catalog`]) spells models the way its lender does, so the
    /// borrower's text always meets the rows it is checked against. Every
    /// other harness's catalog ids are exactly what the user types.
    pub fn catalog_model_id(self, model: &str) -> Cow<'_, str> {
        match self {
            LaunchHarness::OpenCode if !model.contains('/') => {
                Cow::Owned(format!("opencode/{model}"))
            }
            LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp => self.model_catalog().catalog_model_id(model),
            LaunchHarness::OpenCode
            | LaunchHarness::Cursor
            | LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => Cow::Borrowed(model),
        }
    }

    /// Whether this harness has an effort vocabulary
    /// ([`LaunchSelection::effort`]), which decides whether the launcher shows
    /// an effort control at all.
    ///
    /// Which efforts a harness accepts is release catalog data the helm owns
    /// and serves; this only says whether there is any such choice, which the
    /// launcher needs before (and regardless of whether) a catalog arrived.
    pub const fn offers_effort(self) -> bool {
        match self {
            LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Custom => true,
            LaunchHarness::Cursor
            | LaunchHarness::OpenCode
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh => false,
        }
    }

    /// The permission selected for a new request that omits its permission.
    ///
    /// Harnesses that offer Guarded start there. Pi, OpenCode, Goose and custom agents
    /// default to YOLO. A saved Cursor draft keeps that default too, so switching away
    /// drops it like any other default. Shells have no permission mode. Use
    /// [`Self::stored_permission`] to classify argv already saved in a session.
    pub const fn omitted_permission(self) -> Option<LaunchPermission> {
        match self {
            LaunchHarness::Cursor
            | LaunchHarness::Pi
            | LaunchHarness::OpenCode
            | LaunchHarness::Custom
            | LaunchHarness::Goose => Some(LaunchPermission::Yolo),
            LaunchHarness::Bash | LaunchHarness::Zsh => None,
            LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Omp
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp => Some(LaunchPermission::Guarded),
        }
    }

    /// Whether YOLO is the only approval mode this harness offers.
    ///
    /// This is derived from the exhaustive permission table rather than kept
    /// as another per-harness list, so the composer and confirmation cannot
    /// drift when a mode is added or removed.
    pub const fn offers_only_yolo(self) -> bool {
        if !matches!(self.omitted_permission(), Some(LaunchPermission::Yolo)) {
            return false;
        }
        let mut index = 0;
        while index < LaunchPermission::ALL.len() {
            let permission = LaunchPermission::ALL[index];
            if !matches!(permission, LaunchPermission::Yolo) && self.offers_permission(permission) {
                return false;
            }
            index += 1;
        }
        self.offers_permission(LaunchPermission::Yolo)
    }

    /// Whether a different choice can keep a permission check or limit what
    /// the agent does. Custom remains available on some YOLO-only harnesses,
    /// but its flags cannot establish any safety guarantee for Farhelm.
    pub fn offers_non_yolo_mode(self) -> bool {
        LaunchPermission::ALL.into_iter().any(|permission| {
            !matches!(
                permission,
                LaunchPermission::Yolo | LaunchPermission::Custom
            ) && self.offers_permission(permission)
        })
    }

    /// Resolve a draft request against the harness's current offered modes.
    ///
    /// Unsupported older values fall back to the omitted mode. The helm uses
    /// stricter admission: it fills omissions but rejects unsupported explicit
    /// values instead of silently accepting this display fallback.
    pub const fn request_permission(
        self,
        permission: Option<LaunchPermission>,
    ) -> Option<LaunchPermission> {
        match permission {
            Some(value) if self.offers_permission(value) => Some(value),
            _ => self.omitted_permission(),
        }
    }

    /// Classify a stored launch using the permission it recorded.
    ///
    /// A stored command with no supported permission is treated as YOLO.
    /// Restart, Replace and agent copies can reuse the original argv, so the
    /// current default for a newly composed launch cannot establish its safety
    /// mode. Shells always have no permission mode.
    pub const fn stored_permission(
        self,
        permission: Option<LaunchPermission>,
    ) -> Option<LaunchPermission> {
        match permission {
            Some(value) if self.offers_permission(value) => Some(value),
            _ if self.is_shell() => None,
            _ => Some(LaunchPermission::Yolo),
        }
    }

    /// The guarded argv shared by launch compilation and pre-launch help.
    ///
    /// These flags select the vendor's automatic guarded mode over a bypass
    /// default. They do not override allow rules, plugins or later mode
    /// switches. Direct integrations negotiate Guarded over their protocol,
    /// so they return the same empty slice as agents without Guarded.
    /// Check the requested permission separately before compiling.
    pub const fn guarded_flags(self) -> &'static [&'static str] {
        match self {
            LaunchHarness::Claude | LaunchHarness::Grok | LaunchHarness::GrokBuild => {
                &["--permission-mode", "auto"]
            }
            LaunchHarness::Antigravity => &["--mode", "auto"],
            // One flag selects both halves Farhelm wants, automatic review of
            // approval requests and the workspace-write sandbox, but only for
            // the conversation the launch opens. The supervisor writes the
            // same settings into the session's per-launch Codex profile, so a
            // later conversation in that process (`/new`, `/clear`) keeps
            // them (R-ANTM3). The flag replaced `-a on-request -s
            // workspace-write -c approvals_reviewer=...` when Codex
            // deprecated `-c`; saved launches keep the old words.
            LaunchHarness::Codex => &["--approve-for-me"],
            LaunchHarness::Muse => &["--permission-profile", ":auto-review"],
            LaunchHarness::Omp => &["--approval-mode", "write"],
            LaunchHarness::Cursor
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::OpenCode
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => &[],
        }
    }

    /// Whether a resolved launch can carry a one-time conversation selector.
    ///
    /// A named OpenCode start, or a Cursor start composed by an older helm, has
    /// no conversation reporting or stored resume command. See [`Self::named_conversation_capture`].
    /// Keep the match exhaustive when adding a harness.
    pub const fn offers_named_conversation(self) -> bool {
        match self {
            LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Muse
            | LaunchHarness::Cursor
            | LaunchHarness::OpenCode
            | LaunchHarness::Custom => true,
            LaunchHarness::ClaudeDirect | LaunchHarness::Bash | LaunchHarness::Zsh => false,
        }
    }

    /// The selector's name in a sentence. Capitalize it for the launcher label and
    /// add "path" in refusals for files. Ask [`Self::offers_named_conversation`]
    /// separately since even a shell has an answer here.
    pub const fn conversation_field_name(self) -> &'static str {
        match self {
            LaunchHarness::Pi | LaunchHarness::Omp => "session file",
            LaunchHarness::Goose | LaunchHarness::OpenCode => "session ID",
            LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::Muse
            | LaunchHarness::Antigravity
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Custom
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Cursor
            | LaunchHarness::Bash
            | LaunchHarness::Zsh => "conversation ID",
        }
    }

    /// Whether the named selector is a file interpreted in the session's folder.
    ///
    /// File selectors keep the strict argument grammar and accept relative
    /// paths, but must refuse tilde because no shell expands this argument.
    pub const fn named_conversation_is_file(self) -> bool {
        match self {
            LaunchHarness::Pi | LaunchHarness::Omp => true,
            LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Goose
            | LaunchHarness::Muse
            | LaunchHarness::Cursor
            | LaunchHarness::OpenCode
            | LaunchHarness::Custom
            | LaunchHarness::Bash
            | LaunchHarness::Zsh => false,
        }
    }

    /// Which reporting path a named start can use to replace the session's captured conversation.
    ///
    /// Goose can reuse a reporter saved with the selected conversation. The supervisor still clears its previous
    /// capture when changing conversations because the selected one may have been created outside Farhelm.
    pub const fn named_conversation_capture(self) -> NamedConversationCapture {
        match self {
            LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Muse
            | LaunchHarness::Custom => NamedConversationCapture::Always,
            LaunchHarness::Goose => NamedConversationCapture::ExistingReporter,
            LaunchHarness::Cursor
            | LaunchHarness::OpenCode
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::Bash
            | LaunchHarness::Zsh => NamedConversationCapture::Never,
        }
    }

    /// Whether this harness offers `permission` as an explicit choice
    /// ([`LaunchSelection::permissions`]).
    ///
    /// The one statement of the per-harness permission sets: the helm refuses
    /// any other explicit permission, and the launcher only offers, keeps, and
    /// considers compatible the ones this allows. Before it existed each of
    /// those kept its own table, and adding OMP's Approve had to touch every
    /// one. Exhaustive over harnesses so a new one has to decide here rather
    /// than inheriting a catch-all.
    ///
    /// The harness default (`None`) is not a question for this function: every
    /// harness accepts it. Harnesses whose omitted mode means YOLO are listed
    /// separately by [`Self::omitted_permission`]; this table only describes
    /// explicit permission buttons.
    pub const fn offers_permission(self, permission: LaunchPermission) -> bool {
        match self {
            LaunchHarness::Goose => matches!(
                permission,
                LaunchPermission::Yolo
                    | LaunchPermission::Approve
                    | LaunchPermission::SmartApprove
                    | LaunchPermission::Chat
            ),
            LaunchHarness::Omp => {
                matches!(
                    permission,
                    LaunchPermission::Yolo
                        | LaunchPermission::Approve
                        | LaunchPermission::Guarded
                        | LaunchPermission::Custom
                )
            }
            LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity => matches!(
                permission,
                LaunchPermission::Yolo | LaunchPermission::Guarded | LaunchPermission::Custom
            ),
            LaunchHarness::Cursor => matches!(
                permission,
                LaunchPermission::Yolo | LaunchPermission::Custom
            ),
            // The supervisor negotiates the protocol mode. Arbitrary permission flags could contradict it.
            LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp => {
                matches!(
                    permission,
                    LaunchPermission::Yolo | LaunchPermission::Guarded
                )
            }
            LaunchHarness::Pi | LaunchHarness::OpenCode | LaunchHarness::Custom => {
                matches!(permission, LaunchPermission::Yolo)
            }
            LaunchHarness::Bash | LaunchHarness::Zsh => false,
        }
    }
}

/// An explicit reasoning-effort value requested from a structured harness.
///
/// The release-owned catalog and built-in controls use this closed vocabulary.
/// Wire and stored selections accept custom values through [`LaunchEffortValue`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchEffort {
    Off,
    Minimal,
    Low,
    Medium,
    High,
    Xhigh,
    Max,
    Ultra,
}

impl LaunchEffort {
    /// Every effort, in the order the launcher offers them, for places that
    /// name the whole vocabulary to a person (the CLI's refusal of an
    /// unknown `--effort`).
    pub const ALL: [LaunchEffort; 8] = [
        LaunchEffort::Off,
        LaunchEffort::Minimal,
        LaunchEffort::Low,
        LaunchEffort::Medium,
        LaunchEffort::High,
        LaunchEffort::Xhigh,
        LaunchEffort::Max,
        LaunchEffort::Ultra,
    ];

    /// Return the spelling accepted by the harness command-line interfaces.
    ///
    /// Serde uses snake case for wire stability, while the CLI spelling is a
    /// stable literal argument. These happen to agree today; spelling it here
    /// keeps command generation from depending on serde's representation.
    pub const fn as_cli_arg(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
            Self::Ultra => "ultra",
        }
    }
}

/// The launch and template wire shape is one string for both built-in and custom efforts.
///
/// Match the known vocabulary first so existing selections round-trip in their old spelling.
/// A built-in harness still needs a known, compatible effort before argv can be composed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LaunchEffortValue {
    Known(LaunchEffort),
    Custom(String),
}

impl LaunchEffortValue {
    /// A release-catalog value, if the string belongs to the built-in effort vocabulary.
    pub fn known(&self) -> Option<LaunchEffort> {
        match self {
            Self::Known(effort) => Some(*effort),
            Self::Custom(_) => None,
        }
    }

    /// The exact spelling carried through the wire and supplied to a custom wrapper.
    pub fn as_cli_arg(&self) -> &str {
        match self {
            Self::Known(effort) => effort.as_cli_arg(),
            Self::Custom(effort) => effort,
        }
    }
}

impl From<LaunchEffort> for LaunchEffortValue {
    fn from(effort: LaunchEffort) -> Self {
        Self::Known(effort)
    }
}

impl From<String> for LaunchEffortValue {
    /// Keep the canonical stored representation when a free-text value has a built-in spelling.
    fn from(effort: String) -> Self {
        LaunchEffort::ALL
            .into_iter()
            .find(|known| known.as_cli_arg() == effort)
            .map_or_else(|| Self::Custom(effort), Self::Known)
    }
}

/// A permission choice that adds a deliberate harness flag.
///
/// `Guarded` records explicit flags, rather than inferring safety from an
/// omitted field. A stored launch with omitted permissions counts as YOLO
/// because Farhelm has no explicit mode to rely on. No value promises that vendor
/// rules or a later in-session mode switch cannot loosen the launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchPermission {
    Guarded,
    Yolo,
    /// User-supplied words replace Farhelm's permission flags. Their meaning is
    /// deliberately unchecked, so every custom launch is classified as YOLO.
    Custom,
    Approve,
    SmartApprove,
    Chat,
}

impl LaunchPermission {
    /// Every permission, for places that name the whole vocabulary to a
    /// person, like the helm's refusal of an
    /// unknown remembered-permissions word, so the list they print grows with
    /// the enum instead of being retyped.
    pub const ALL: [LaunchPermission; 6] = [
        LaunchPermission::Guarded,
        LaunchPermission::Yolo,
        LaunchPermission::Custom,
        LaunchPermission::Approve,
        LaunchPermission::SmartApprove,
        LaunchPermission::Chat,
    ];

    /// The wire spelling (the serde `snake_case` name), for places that store
    /// or compare the choice as text, like the helm's remembered-permissions
    /// preference.
    pub fn wire_word(self) -> &'static str {
        match self {
            LaunchPermission::Guarded => "guarded",
            LaunchPermission::Yolo => "yolo",
            LaunchPermission::Custom => "custom",
            LaunchPermission::Approve => "approve",
            LaunchPermission::SmartApprove => "smart_approve",
            LaunchPermission::Chat => "chat",
        }
    }
}

/// Who reviews requests that need approval under Guarded. This choice is local to one launch.
/// Keeping an unavailable choice distinct lets admission refuse it instead of silently changing reviewers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuardedReviewer {
    AutoReview,
    User,
}

/// The full structured intent for one launch, before catalog compilation.
///
/// `model` remains a literal identifier so a release catalog can recognize
/// supported IDs while still allowing the explicit custom-model escape hatch.
/// It is never a shell fragment or a sequence of command-line arguments.
/// The wire shape permits an absent model for every harness default. Provider
/// qualification belongs only to compiled argv, so persisted intent retains
/// the identifier the user entered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaunchSelection {
    pub harness: LaunchHarness,
    /// A required catalog ID for custom agent launches. Omission preserves existing launch fingerprints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_agent: Option<String>,
    pub model: Option<String>,
    pub effort: Option<LaunchEffortValue>,
    pub permissions: Option<LaunchPermission>,
    /// Omitted for earlier selections so their serialized create fingerprints stay byte-for-byte identical.
    /// For Codex (Farhelm) in Guarded mode, omission selects automatic review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guarded_reviewer: Option<GuardedReviewer>,
    /// Literal permission arguments, present exactly for a Custom choice.
    /// Stored as words so clones and resumes preserve argument boundaries;
    /// quoting style and shell expansion have no part in the persisted intent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_flags: Option<Vec<String>>,
    /// Raw shell words prepended to the composed start and resume commands.
    /// Quotes and escapes remain exactly as typed; joining with spaces recovers the
    /// wrapper source that Bash interprets before Farhelm's quoted agent arguments.
    /// Absence preserves old launch fingerprints. A wrapper is the user's assertion
    /// that the prefixed command still runs this agent; Farhelm does not inspect or
    /// trust the wrapper's own behavior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrapper_prefix: Option<Vec<String>>,
    /// Decode-only choice from retired supervisor-outside containers. Presence
    /// identifies a Delete-only session; it must never start a new launch.
    /// Keep its bytes for stored fingerprints and old session decoding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<ContainerConfig>,
    /// The launch's resolved trust for project-local settings and extensions.
    ///
    /// This is separate from tool approval and from Farhelm's hook-trust
    /// bypass. New requests carry no authority in this field: the helm
    /// overwrites it from Settings. Stored
    /// values, including false, remain meaningful for exact Restart/Replace
    /// and compiler reproduction. Older selections lack the field and retain the vendor's
    /// ordinary startup behavior. An unset value stays absent in serialized
    /// JSON because that encoding also serves as a durable launch fingerprint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_trust: Option<bool>,
}

/// Both Claude launch types offer these efforts even without a model.
/// The supervisor needs the same list because the SDK gets the choice separately from argv.
/// If the picker ever drops a level, keep accepting it on saved launches (R-A2BX8).
pub const CLAUDE_EFFORTS: &[LaunchEffort] = &[
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Xhigh,
    LaunchEffort::Max,
];

/// A model occupies one literal argument. Stored launches also need this check, independently
/// of today's catalog and provider choices. Check the supplied bytes as-is.
/// For input normalization see R-BFTM7 and R-V8RAK.
fn validate_model_id_shape(model: &str) -> Result<(), String> {
    const MAX_MODEL_ID_BYTES: usize = 256;
    if model.is_empty() {
        return Err("Model ID is empty. Enter a model ID or choose Agent default.".into());
    }
    if model.len() > MAX_MODEL_ID_BYTES {
        return Err(format!(
            "Model ID is too long. Use at most {MAX_MODEL_ID_BYTES} bytes."
        ));
    }
    if model.starts_with('-') {
        return Err("Model ID cannot start with a hyphen.".into());
    }
    if model.contains(char::is_control) || model.contains(char::is_whitespace) {
        return Err("Model ID cannot contain whitespace or control characters.".into());
    }
    if crate::session_launch::is_reserved_placeholder(model) {
        return Err("Model ID is a reserved Farhelm placeholder. Choose another model.".into());
    }
    Ok(())
}

impl LaunchSelection {
    /// Whether the user's own Custom permission flags tell the agent to trust
    /// the folder for good ([`LaunchHarness::lasting_trust_options`]).
    ///
    /// [`Self::workspace_trust`] is only Farhelm's own choice and can be unset
    /// while such a flag still does its work. Words after a bare `--` are
    /// prompt text to the agent. A wrapper, or a flag a script adds, can't be
    /// seen here.
    pub fn brings_lasting_trust(&self) -> bool {
        let options = self.harness.lasting_trust_options();
        self.permissions == Some(LaunchPermission::Custom)
            && self
                .permission_flags
                .iter()
                .flatten()
                .take_while(|word| *word != "--")
                .any(|word| options.contains(&word.as_str()))
    }

    /// Whether the Custom permission flags name a working directory for the agent
    /// ([`LaunchHarness::own_folder_option`]), before any bare `--`. Farhelm shows
    /// the session's folder, so an approval card uses this to tell the two apart
    /// (R-QTED7, R-HMFAM).
    pub fn names_its_own_folder(&self) -> bool {
        self.harness.own_folder_option().is_some_and(|option| {
            self.permissions == Some(LaunchPermission::Custom)
                && self
                    .permission_flags
                    .iter()
                    .flatten()
                    .take_while(|word| *word != "--")
                    .any(|word| word.split('=').next() == Some(option))
        })
    }

    /// Claude's command alone cannot tell us what the SDK will run. Check
    /// the inputs the supervisor takes from the selection as well as the
    /// wrapper boundary it uses to fill the host-owned slot (R-CDEEH).
    /// This is also a stored-row check. It cannot authorize a new start.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn validate_direct_launch(&self, start: &[String]) -> Result<(), String> {
        match self.harness {
            LaunchHarness::ClaudeDirect => {
                if self.container.is_some() {
                    return Err("Claude (Farhelm) can't run in a container.".into());
                }
                if start != claude_adapter_command(self.wrapper_prefix.as_deref())? {
                    return Err(
                        "The Claude (Farhelm) launch command doesn't match the selected settings."
                            .into(),
                    );
                }
                if self.permissions.is_none() {
                    return Err("Choose Guarded or YOLO for Claude (Farhelm).".into());
                }
                if let Some(model) = &self.model {
                    validate_model_id_shape(model)?;
                }
                if let Some(effort) = &self.effort
                    && !effort
                        .known()
                        .is_some_and(|value| CLAUDE_EFFORTS.contains(&value))
                {
                    return Err("Claude (Farhelm) doesn't support this effort.".into());
                }
                Ok(())
            }
            LaunchHarness::AntigravityAcp
            | LaunchHarness::CodexDirect
            | LaunchHarness::Cursor
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::Muse
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Antigravity
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => Ok(()),
        }
    }

    /// The helm checks the resolved mode before compiling. The supervisor checks again on the stored launch.
    /// A human review request needs the complete set of permissions and decisions to present to the user.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn validate_guarded_reviewer(&self) -> Result<(), String> {
        let Some(reviewer) = self.guarded_reviewer else {
            return Ok(());
        };
        match self.harness {
            LaunchHarness::CodexDirect => {
                if self.permissions != Some(LaunchPermission::Guarded) {
                    return Err("A reviewer can only be selected with Guarded permissions.".into());
                }
                match reviewer {
                    GuardedReviewer::AutoReview => Ok(()),
                    GuardedReviewer::User => Err(
                        "Human review is unavailable because Farhelm cannot verify that Codex reports every \
                         requested permission and decision. Choose automatic review.".into(),
                    ),
                }
            }
            LaunchHarness::Cursor
            | LaunchHarness::Grok
            | LaunchHarness::Codex
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => Err(format!(
                "{} does not support choosing a reviewer.",
                self.harness.display_name()
            )),
        }
    }
}

/// The supervisor-outside container model remains readable for deletion only.
/// New recipe-backed environments use an ordinary supervisor launch instead.
pub const RETIRED_CONTAINER_REASON: &str = "Containerized sessions are retired and support Delete only. Create a new container session from a recipe.";

/// The engine spelling retained by historical launch records. Unknown values
/// still fail decoding rather than changing the meaning of stored work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerEngine {
    Podman,
}

/// Decode-only configuration for retired supervisor-outside containers.
/// Preserve old rows and fingerprints for confirmed deletion; new environments
/// carry their container identity in the helm host registry instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "ContainerConfigWire")]
pub struct ContainerConfig {
    pub engine: ContainerEngine,
    pub image: String,
    pub api_proxy_port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github_token_file: Option<String>,
}

/// Read retired archive choices without interpreting or retaining their paths.
/// All stored surfaces use this decoder. An explicit current image wins if both
/// keys occur; old-only data retains the retired choice without recreating its
/// archive path. Other unknown fields still refuse.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContainerConfigWire {
    engine: ContainerEngine,
    #[serde(default)]
    image: String,
    #[serde(default, rename = "image_file")]
    _retired_image_file: Option<serde::de::IgnoredAny>,
    api_proxy_port: u16,
    #[serde(default)]
    github_token_file: Option<String>,
}

impl From<ContainerConfigWire> for ContainerConfig {
    fn from(wire: ContainerConfigWire) -> Self {
        Self {
            engine: wire.engine,
            image: wire.image,
            api_proxy_port: wire.api_proxy_port,
            github_token_file: wire.github_token_file,
        }
    }
}

impl ContainerConfig {
    /// Validate historical shape without authorizing a new container launch.
    /// Stored compiler fingerprints still need this structural check; callers
    /// admitting work must separately refuse any present legacy choice.
    pub fn validate(&self) -> Result<(), String> {
        if self.image.starts_with('-')
            || self
                .image
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
        {
            return Err("container image must have no whitespace or control characters and cannot start with '-'".into());
        }
        // Podman also accepts sources outside its local storage. Refuse those
        // explicitly, including transports whose details look like a valid tag.
        if [
            "containers-storage:",
            "dir:",
            "docker-archive:",
            "docker-daemon:",
            "oci:",
            "oci-archive:",
            "ostree:",
            "sif:",
        ]
        .iter()
        .any(|prefix| self.image.starts_with(prefix))
            || self.image.contains("://")
        {
            return Err("container image must name an image in Podman's local storage, without a transport prefix".into());
        }
        if let Some(path) = self.github_token_file.as_deref()
            && (!path.starts_with('/') || path.contains('\0'))
        {
            return Err("container GitHub token file must be an absolute host path".into());
        }
        if self.api_proxy_port == 0 {
            return Err("container API proxy port must be between 1 and 65535".into());
        }
        Ok(())
    }
}

/// Split editable wrapper source without removing its quotes or escapes.
///
/// Only word boundaries are interpreted here. Each stored word retains its original
/// spelling so joining with spaces gives Bash the user's shell syntax at execution and
/// gives editors the same spelling on redisplay. Interword space/tab/newline and comments
/// are discarded; quoted whitespace and physical continuations within a word survive.
/// Literal shape validation still uses `shell_words`, including its acceptance of a
/// trailing unquoted backslash. That spelling acquires Bash meaning when later joined
/// to the agent command; it is not converted back into a literal backslash argument.
pub fn split_wrapper_prefix(text: &str) -> Result<Vec<String>, String> {
    validate_wrapper_source(text)?;
    let words = raw_wrapper_words(text);
    check_wrapper_prefix(Some(&words))?;
    Ok(words)
}

/// The most a newly saved or composed wrapper prefix may hold, as the UTF-8 bytes of its raw
/// words together. A prefix is repeated in templates, remembered choices and custom agents,
/// all of which the helm pushes to the app and a configuration bundle carries.
pub const WRAPPER_PREFIX_MAX_BYTES: usize = 16 * 1024;

/// The most raw words a newly saved or composed wrapper prefix may hold. The byte limit alone
/// would not bound them: a JSON word costs more than its own bytes.
pub const WRAPPER_PREFIX_MAX_WORDS: usize = 256;

/// Admit a wrapper prefix that is about to be saved or launched: its shape
/// ([`check_wrapper_prefix_shape`]) and its size.
///
/// Every helm write path, template application and configuration bundle uses this one check,
/// so a helm never saves a prefix its own export would refuse (R-YDKKK). The supervisor must
/// not use it when it prepares a launch: a session stored before these limits existed has to
/// keep restarting (R-75ND8). The refusals name the limit and leave out the value.
pub fn check_wrapper_prefix(words: Option<&[String]>) -> Result<(), String> {
    check_wrapper_prefix_shape(words)?;
    let Some(words) = words else { return Ok(()) };
    if words.len() > WRAPPER_PREFIX_MAX_WORDS {
        return Err(format!(
            "wrapper prefix has more than {WRAPPER_PREFIX_MAX_WORDS} words"
        ));
    }
    if words.iter().map(String::len).sum::<usize>() > WRAPPER_PREFIX_MAX_BYTES {
        return Err(format!(
            "wrapper prefix is longer than {} KiB",
            WRAPPER_PREFIX_MAX_BYTES / 1024
        ));
    }
    Ok(())
}

/// Check a wrapper vector's shape without limiting its size or reinterpreting its spelling.
///
/// This is the stored-data boundary: a launch stored before the size limits, or sent by a helm
/// of the same protocol that lacks them, must still start and restart (R-75ND8, R-BHMV9,
/// R-JS9B1). Words saved with literal argv semantics may also contain unmatched quote bytes.
/// Their joined source now has Bash meaning at execution, but they must remain readable.
/// Syntax and dequoted-marker checks belong to the editor splitter. Only exact raw placeholder
/// elements can participate in Farhelm's later composed-argument filling, and those remain
/// forbidden.
pub fn check_wrapper_prefix_shape(words: Option<&[String]>) -> Result<(), String> {
    let Some(words) = words else { return Ok(()) };
    if words.first().is_none_or(String::is_empty) {
        return Err("wrapper prefix needs a program".into());
    }
    if words.iter().any(|word| word.contains('\0')) {
        return Err("wrapper prefix cannot contain NUL".into());
    }
    if words
        .iter()
        .any(|word| crate::session_launch::shell_placeholders().any(|marker| marker == word))
    {
        return Err("wrapper prefix cannot contain Farhelm placeholders".into());
    }
    Ok(())
}

/// Said by both the helm and the supervisor, which each check the session
/// host's platform. Farhelm has no build for an Intel Mac.
pub const CLAUDE_PLATFORM_REQUIRED: &str =
    "Claude (Farhelm) requires a Linux x86-64 or Apple silicon Mac host. Use terminal Claude here.";

/// The literal command the helm can show for approval and the supervisor
/// can reconstruct before filling the last word (R-9GVWJ). Model, effort
/// and permissions travel over the adapter protocol.
///
/// Saved launches are checked against these words on reload. A new
/// command must leave the old spelling readable (R-A2BX8).
///
/// Only this command reserves the adapter slot. Reserving it in the
/// general wrapper check could break an unrelated saved launch. Callers
/// composing a new launch still apply [`check_wrapper_prefix`]'s limits.
pub fn claude_adapter_command(prefix: Option<&[String]>) -> Result<Vec<String>, String> {
    const SLOT: &str = "{claude_adapter}";
    check_wrapper_prefix_shape(prefix)?;
    let words = prefix.unwrap_or_default();
    if words.iter().any(|word| word == SLOT) {
        return Err("wrapper prefix cannot contain {claude_adapter}".into());
    }
    let mut argv = words.to_vec();
    argv.extend(["node", "--", SLOT].map(String::from));
    Ok(argv)
}

/// Keep the editor's literal shape oracle separate from raw spelling recovery.
///
/// NUL must be checked before parsing: a comment can remove it from the literal words.
/// Decoding also catches quoted/escaped spellings of reserved markers without teaching
/// the span scan about them. Vectors that arrive without editor source never pass through
/// here, so their quoted markers stay ordinary words. The size limits apply to the raw words
/// that get stored, which the splitter checks next, not to these decoded ones.
fn validate_wrapper_source(text: &str) -> Result<(), String> {
    if text.contains('\0') {
        return Err("wrapper prefix cannot contain NUL".into());
    }
    let words =
        shell_words::split(text).map_err(|error| format!("invalid wrapper prefix: {error}"))?;
    check_wrapper_prefix_shape(Some(&words))
}

/// Recover original word slices after the independent literal parser accepted the source.
///
/// This deliberately has only the quote, escape and comment states used by `shell_words`.
/// Operators, substitutions and expansions remain source bytes for Bash, not syntax for
/// this splitter. A continuation before a word is whitespace; within a word it belongs
/// to that word's raw spelling. Byte indices keep non-ASCII text intact.
fn raw_wrapper_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut start = None;
    let mut quote = None;
    let mut chars = text.char_indices();
    while let Some((at, ch)) = chars.next() {
        match quote {
            Some('\'') => {
                if ch == '\'' {
                    quote = None;
                }
            }
            Some('"') => match ch {
                '"' => quote = None,
                '\\' => {
                    chars.next();
                }
                _ => {}
            },
            Some(_) => unreachable!("only single and double quotes establish quote state"),
            None => match ch {
                ' ' | '\t' | '\n' => {
                    if let Some(begin) = start.take() {
                        words.push(text[begin..at].to_owned());
                    }
                }
                '#' if start.is_none() => {
                    for (_, comment_ch) in chars.by_ref() {
                        if comment_ch == '\n' {
                            break;
                        }
                    }
                }
                '\\' => {
                    // shell_words does not start an empty word for a bare continuation.
                    // Keeping it outside the slice also avoids manufacturing a stored word.
                    let next = chars.next();
                    if start.is_some() || !matches!(next, Some((_, '\n'))) {
                        start.get_or_insert(at);
                    }
                }
                '\'' | '"' => {
                    start.get_or_insert(at);
                    quote = Some(ch);
                }
                _ => {
                    start.get_or_insert(at);
                }
            },
        }
    }
    if let Some(begin) = start {
        words.push(text[begin..].to_owned());
    }
    words
}

/// Split editable permission text without evaluating expansions or commands.
/// Shell-style quotes and escapes only determine word boundaries; a `#` at
/// the start of a word begins a comment. Empty/comment-only input is refused
/// so every custom permission choice supplies literal flags.
pub fn split_permission_flags(text: &str) -> Result<Vec<String>, String> {
    let words =
        shell_words::split(text).map_err(|error| format!("invalid permission flags: {error}"))?;
    if words.is_empty() {
        return Err("custom permission flags must contain at least one word".into());
    }
    if words.iter().any(|word| word.contains('\0')) {
        return Err("permission flags cannot contain NUL".into());
    }
    Ok(words)
}

/// Custom permission flags as their editor shows them: the literal words quoted back into one line that
/// [`split_permission_flags`] reads as the same words. The launcher seeds its flags editor with this when it opens on a
/// stored launch (Clone, Replace with, Restart with), so an untouched editor sends back exactly the stored words.
pub fn join_permission_flags(words: &[String]) -> String {
    shell_words::join(words)
}

/// Enforce the stored permission/argument relationship at every admission path.
/// The same splitter used by editors validates a joined wire vector, preserving
/// even quoted spaces and literal expansion syntax. Semantic flag meanings and
/// supervisor placeholders remain the compiler's responsibility.
pub fn check_permission_flags(
    permission: Option<LaunchPermission>,
    flags: Option<&[String]>,
) -> Result<(), String> {
    match (permission, flags) {
        (Some(LaunchPermission::Custom), Some(words)) => {
            split_permission_flags(&shell_words::join(words)).map(|_| ())
        }
        (Some(LaunchPermission::Custom), None) => {
            Err("custom permissions need permission flags".into())
        }
        (_, Some(_)) => Err("permission flags are only allowed with custom permissions".into()),
        (_, None) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    /// Unknown models can still launch. Refuse only unsafe argument shapes and providers
    /// OpenCode cannot use, even when a different agent accepts the same spelling.
    #[test]
    fn builtin_model_ids_reject_bad_arguments_before_catalog_lookup() {
        use LaunchHarness::{Goose, OpenCode, Pi};

        for harness in [OpenCode, Pi, Goose] {
            // The launcher displays the reason as its own words, including for a model from a saved template.
            for (invalid, reason) in [
                ("", "empty"),
                ("-private", "hyphen"),
                ("two words", "whitespace"),
                ("x\n", "control"),
                ("a\0b", "control"),
                (" leading", "whitespace"),
                ("trailing ", "whitespace"),
            ]
            .into_iter()
            .chain(
                crate::session_launch::RESERVED_PLACEHOLDERS
                    .iter()
                    .map(|&id| (id, "placeholder")),
            ) {
                let error = harness.validate_builtin_model_id(invalid).unwrap_err();
                assert!(error.contains(reason), "{invalid:?} gave {error:?}");
                assert!(invalid.is_empty() || !error.contains(invalid));
            }
            assert!(harness.validate_builtin_model_id(&"é".repeat(128)).is_ok());
            let long = "é".repeat(129);
            let error = harness.validate_builtin_model_id(&long).unwrap_err();
            assert!(error.contains("256") && !error.contains(&long));
            for valid in ["custom", "x{cwd}", "opencode/name", "opencode/a/b"] {
                harness.validate_builtin_model_id(valid).unwrap();
            }
        }
        for model in ["opencode/", "OpenCode/name", "foreign/name", "/name"] {
            let error = OpenCode.validate_builtin_model_id(model).unwrap_err();
            assert!(error.contains("Agent default"));
            assert_eq!(error.contains("Enter a model name"), model == "opencode/");
            assert!(!error.contains(model));
            Pi.validate_builtin_model_id(model).unwrap();
            Goose.validate_builtin_model_id(model).unwrap();
        }
    }

    /// Reserve the new word for explicit SDK launches without making an
    /// old custom registration with the same spelling unreadable.
    #[test]
    fn claude_direct_has_its_own_launch_word() {
        let harness = LaunchHarness::ClaudeDirect;
        assert!(LaunchHarness::BUILT_INS.contains(&harness));
        harness.require_offered().unwrap();
        assert_eq!(
            serde_json::from_str::<LaunchHarness>(r#""claude-direct""#).unwrap(),
            harness
        );
        assert!(crate::custom_agents::validate_id("claude-direct").is_err());
        assert_eq!(
            crate::custom_agents::validate_id_shape("claude-direct"),
            Ok(())
        );
        assert!(!harness.declarable_by_command());
        assert_eq!(harness.agent_kind(), crate::AgentKind::ClaudeDirect);
        assert!(harness.guarded_flags().is_empty());
        assert!(harness.supports_initial_prompt(false));
        assert!(!harness.supports_initial_prompt(true));
        assert!(!harness.offers_named_conversation());
        assert_eq!(
            harness.named_conversation_capture(),
            super::NamedConversationCapture::Never
        );
    }

    /// Literal messages must remain positional data, even when they look like
    /// options or Farhelm placeholders. None of these argv shapes opts into
    /// a harness's noninteractive print/exec mode.
    #[test]
    fn initial_prompt_arguments_preserve_literal_text_for_each_harness() {
        for harness in super::LaunchHarness::ALL {
            for text in [
                "-p",
                "@notes.txt",
                "{farhelm_args}",
                "{cwd}",
                "resume",
                "first\n\tsecond",
            ] {
                let args = harness.initial_prompt_arguments(text);
                if !harness.supports_initial_prompt(false)
                    || harness.agent_kind().stream_kind() == crate::StreamKind::DirectAgent
                {
                    // Unsupported, or delivered as the first protocol turn: either way never argv.
                    assert!(args.is_err());
                    continue;
                }
                let args = args.unwrap();
                match harness {
                    super::LaunchHarness::OpenCode => {
                        assert_eq!(args, [format!("--prompt={text}")])
                    }
                    super::LaunchHarness::Antigravity => {
                        assert_eq!(args, [format!("--prompt-interactive={text}")])
                    }
                    super::LaunchHarness::ClaudeDirect
                    | super::LaunchHarness::CodexDirect
                    | super::LaunchHarness::AntigravityAcp => {
                        unreachable!()
                    }
                    super::LaunchHarness::Goose
                    | super::LaunchHarness::Pi
                    | super::LaunchHarness::Bash
                    | super::LaunchHarness::Zsh
                    | super::LaunchHarness::Custom => unreachable!(),
                    super::LaunchHarness::Cursor
                    | super::LaunchHarness::Codex
                    | super::LaunchHarness::Claude
                    | super::LaunchHarness::Muse
                    | super::LaunchHarness::Omp
                    | super::LaunchHarness::Grok
                    | super::LaunchHarness::GrokBuild => assert_eq!(args, ["--", text]),
                }
            }
        }
        assert!(!super::LaunchHarness::Muse.supports_initial_prompt(true));
        assert!(super::LaunchHarness::Codex.supports_initial_prompt(true));
        assert!(super::LaunchHarness::Antigravity.supports_initial_prompt(true));
        assert_eq!(
            super::LaunchHarness::Antigravity
                .initial_prompt_arguments("--help")
                .unwrap(),
            ["--prompt-interactive=--help"]
        );
    }

    use super::{LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection};

    /// Quoting chooses argv boundaries, never execution. Comments and malformed
    /// quotes cannot turn an empty custom draft into an accepted launch.
    #[test]
    fn custom_flags_preserve_literal_words_and_require_a_complete_choice() {
        let words =
            super::split_permission_flags(r#"--mode 'ask me' "$HOME" '$(touch x)' # ignored"#)
                .unwrap();
        assert_eq!(words, ["--mode", "ask me", "$HOME", "$(touch x)"]);
        assert_eq!(
            super::split_permission_flags(&shell_words::join(&words)).unwrap(),
            words
        );
        for text in ["", "  ", "# comment", "--mode '", "--mode \0"] {
            assert!(super::split_permission_flags(text).is_err(), "{text:?}");
        }
        assert!(
            super::check_permission_flags(Some(LaunchPermission::Custom), Some(&words)).is_ok()
        );
        for (mode, flags) in [
            (Some(LaunchPermission::Custom), None),
            (Some(LaunchPermission::Custom), Some(&[][..])),
            (Some(LaunchPermission::Guarded), Some(words.as_slice())),
            (None, Some(words.as_slice())),
        ] {
            assert!(super::check_permission_flags(mode, flags).is_err());
        }
    }

    /// New request defaults must not rewrite the meaning of an older stored
    /// launch. Its argv stays the same even after retirement, so only a new
    /// compilation may establish guarded intent.
    #[test]
    fn stored_omissions_remain_distinct_from_request_defaults() {
        for harness in [
            LaunchHarness::Claude,
            LaunchHarness::Codex,
            LaunchHarness::ClaudeDirect,
            LaunchHarness::CodexDirect,
            LaunchHarness::Muse,
            LaunchHarness::Grok,
            LaunchHarness::GrokBuild,
            LaunchHarness::Antigravity,
        ] {
            assert_eq!(
                harness.request_permission(None),
                Some(LaunchPermission::Guarded)
            );
            assert_eq!(
                harness.stored_permission(None),
                Some(LaunchPermission::Yolo)
            );
            assert_eq!(
                harness.stored_permission(Some(LaunchPermission::Guarded)),
                Some(LaunchPermission::Guarded)
            );
        }
        assert_eq!(
            LaunchHarness::Cursor.request_permission(None),
            Some(LaunchPermission::Yolo)
        );
        assert_eq!(
            LaunchHarness::Cursor.stored_permission(None),
            Some(LaunchPermission::Yolo)
        );
        assert_eq!(
            LaunchHarness::Omp.request_permission(None),
            Some(LaunchPermission::Guarded)
        );
        assert_eq!(
            LaunchHarness::Omp.stored_permission(None),
            Some(LaunchPermission::Yolo)
        );
        assert!(!LaunchHarness::Goose.offers_permission(LaunchPermission::Guarded));
    }

    /// Adding Guarded to an agent must also make it the new-request default.
    /// Stored launches are deliberately outside this rule: their argv already
    /// records what ran, and a new default must not reclassify an old session.
    #[test]
    fn every_harness_offering_guarded_defaults_to_guarded() {
        for harness in LaunchHarness::ALL {
            if harness.offers_permission(LaunchPermission::Guarded) {
                assert_eq!(
                    harness.omitted_permission(),
                    Some(LaunchPermission::Guarded)
                );
            }
        }
    }

    /// Spec: `LaunchPermission::ALL` lists every variant exactly once.
    ///
    /// Why: callers print it as "the words this helm accepts"; a variant
    /// missing from it would be accepted but never mentioned. The exhaustive
    /// match below fails to compile when a variant is added, which is the
    /// reminder to extend `ALL` as well; it cannot check that on its own.
    #[test]
    fn all_permissions_lists_every_variant_once() {
        for permission in LaunchPermission::ALL {
            match permission {
                LaunchPermission::Guarded
                | LaunchPermission::Yolo
                | LaunchPermission::Custom
                | LaunchPermission::Approve
                | LaunchPermission::SmartApprove
                | LaunchPermission::Chat => {}
            }
            assert_eq!(
                LaunchPermission::ALL
                    .iter()
                    .filter(|other| **other == permission)
                    .count(),
                1,
                "{permission:?}"
            );
        }
    }

    /// Spec: `LaunchHarness::ALL` lists every harness once, in declaration
    /// order, and `is_ordering_of_all` accepts exactly the permutations of it.
    ///
    /// UI display orders use the same check over the built-ins at compile
    /// time to catch a new harness left out of a picker. A
    /// check that accepted a duplicate in place of a missing harness, or a
    /// short list, would let exactly that drift through.
    #[test]
    fn all_harnesses_and_ordering_check() {
        assert_eq!(
            LaunchHarness::ALL
                .iter()
                .map(|harness| *harness as usize)
                .collect::<Vec<_>>(),
            (0..LaunchHarness::ALL.len()).collect::<Vec<_>>()
        );
        assert!(LaunchHarness::is_ordering_of_all(LaunchHarness::ALL));
        let mut reversed = LaunchHarness::ALL.to_vec();
        reversed.reverse();
        assert!(LaunchHarness::is_ordering_of_all(&reversed));
        assert!(!LaunchHarness::is_ordering_of_all(&LaunchHarness::ALL[1..]));
        let mut duplicated = LaunchHarness::ALL.to_vec();
        duplicated[0] = duplicated[1];
        assert!(!LaunchHarness::is_ordering_of_all(&duplicated));
        let mut extended = LaunchHarness::ALL.to_vec();
        extended.push(LaunchHarness::Codex);
        assert!(!LaunchHarness::is_ordering_of_all(&extended));
    }

    /// Removing a picker choice must keep the saved identity decodable and its CLI word
    /// reserved. Conversely, a new active harness must reach the built-in picker checks.
    #[test]
    fn cursor_stays_reserved_but_is_absent_from_built_in_choices() {
        let cursor: LaunchHarness = serde_json::from_str(r#""cursor""#).unwrap();
        assert_eq!(cursor, LaunchHarness::Cursor);
        assert!(cursor.is_retired());
        assert!(crate::custom_agents::validate_id("cursor").is_err());
        assert_eq!(crate::custom_agents::validate_id_shape("cursor"), Ok(()));
        assert!(!LaunchHarness::BUILT_INS.contains(&cursor));
        let offered = LaunchHarness::ALL
            .iter()
            .copied()
            .filter(|agent| !agent.is_retired() && !agent.uses_custom_catalog())
            .collect::<Vec<_>>();
        assert_eq!(LaunchHarness::BUILT_INS, offered);
    }

    /// Why: the app shows this refusal in the launcher and in Templates, where nobody can pass a flag, so telling
    /// the user to "use --agent grok-build" there sends them looking for something that does not exist.
    /// Specified: no agent type's refusal names a flag, old Grok's names Grok Build 2.x, and an agent type has a
    /// replacement for `--agent` only when it is refused, spelled as the CLI accepts it.
    #[test]
    fn refusals_of_retired_agents_leave_the_flag_to_the_command_line() {
        for &agent in LaunchHarness::ALL {
            let refusal = agent.require_offered();
            if let Err(words) = &refusal {
                assert!(!words.contains("--"), "{words}");
            }
            if let Some(word) = agent.replacement_flag_value() {
                assert!(refusal.is_err(), "{agent:?} is offered");
                let successor: LaunchHarness =
                    serde_json::from_value(serde_json::json!(word)).expect("an agent type");
                successor
                    .require_offered()
                    .expect("the successor is offered");
            }
        }
        assert_eq!(
            LaunchHarness::Grok.require_offered().unwrap_err(),
            "Grok (old) is no longer offered. Change or remove the agent type. Choose Grok Build 2.x instead."
        );
        assert_eq!(
            LaunchHarness::Grok.replacement_flag_value(),
            Some("grok-build")
        );
        assert_eq!(LaunchHarness::Cursor.replacement_flag_value(), None);
    }

    /// Spec: the launcher hides unsupported choices, including the model,
    /// effort and permission fields of both shells.
    ///
    /// Why: these predicates replaced per-harness checks scattered through
    /// the browser and the helm, so a slip here changes what the composer
    /// shows, what it clears on a harness switch, and what the helm fills in,
    /// all at once. The matrix is spelled out rather than derived so the test
    /// states the rule independently of the implementation.
    #[test]
    fn each_harness_offers_exactly_its_launch_choices() {
        use LaunchHarness::*;
        // (harness, offers model, offers effort, omitted permission, only YOLO)
        let expected = [
            (Cursor, true, false, Some(LaunchPermission::Yolo), false),
            (Codex, true, true, Some(LaunchPermission::Guarded), false),
            (
                CodexDirect,
                true,
                true,
                Some(LaunchPermission::Guarded),
                false,
            ),
            (Claude, true, true, Some(LaunchPermission::Guarded), false),
            (
                ClaudeDirect,
                true,
                true,
                Some(LaunchPermission::Guarded),
                false,
            ),
            (Muse, true, true, Some(LaunchPermission::Guarded), false),
            (Goose, true, true, Some(LaunchPermission::Yolo), false),
            (Pi, true, true, Some(LaunchPermission::Yolo), true),
            (Omp, true, true, Some(LaunchPermission::Guarded), false),
            (OpenCode, true, false, Some(LaunchPermission::Yolo), true),
            (Grok, false, false, Some(LaunchPermission::Guarded), false),
            (
                GrokBuild,
                false,
                false,
                Some(LaunchPermission::Guarded),
                false,
            ),
            (
                Antigravity,
                true,
                true,
                Some(LaunchPermission::Guarded),
                false,
            ),
            (
                AntigravityAcp,
                true,
                true,
                Some(LaunchPermission::Guarded),
                false,
            ),
            (Bash, false, false, None, false),
            (Zsh, false, false, None, false),
            (Custom, true, true, Some(LaunchPermission::Yolo), true),
        ];
        assert_eq!(expected.len(), LaunchHarness::ALL.len());
        for (harness, model, effort, omitted, only_yolo) in expected {
            assert_eq!(harness.offers_model(), model, "{harness:?} model");
            assert_eq!(harness.offers_effort(), effort, "{harness:?} effort");
            assert_eq!(harness.omitted_permission(), omitted, "{harness:?} default");
            assert_eq!(
                harness.offers_only_yolo(),
                only_yolo,
                "{harness:?} only YOLO"
            );
        }
    }

    /// Spec: each agent offers its own explicit permission modes, and
    /// Bash and Zsh offer none.
    ///
    /// Why: this is the table both the helm's validation and the launcher's
    /// buttons and normalization read, so a slip here changes what users can
    /// pick and what the helm accepts at once. The matrix is spelled out
    /// rather than derived so the test states the rule independently, and an
    /// exhaustive match makes a new harness a compile error here until it has
    /// a row.
    #[test]
    fn each_harness_offers_exactly_its_permissions() {
        use LaunchPermission::{Approve, Chat, Custom, Guarded, SmartApprove, Yolo};
        // Exhaustive on purpose: add the new harness to the matrix below.
        match LaunchHarness::Goose {
            LaunchHarness::Codex
            | LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Cursor
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => {}
        }
        let all = [Guarded, Yolo, Custom, Approve, SmartApprove, Chat];
        for (harness, offered) in [
            (
                LaunchHarness::Goose,
                &[Yolo, Approve, SmartApprove, Chat][..],
            ),
            (LaunchHarness::Omp, &[Guarded, Yolo, Custom, Approve][..]),
            (LaunchHarness::Codex, &[Guarded, Yolo, Custom][..]),
            (LaunchHarness::ClaudeDirect, &[Guarded, Yolo][..]),
            (LaunchHarness::CodexDirect, &[Guarded, Yolo][..]),
            (LaunchHarness::Claude, &[Guarded, Yolo, Custom][..]),
            (LaunchHarness::Muse, &[Guarded, Yolo, Custom][..]),
            (LaunchHarness::Cursor, &[Yolo, Custom][..]),
            (LaunchHarness::Pi, &[Yolo][..]),
            (LaunchHarness::OpenCode, &[Yolo][..]),
            (LaunchHarness::Grok, &[Guarded, Yolo, Custom][..]),
            (LaunchHarness::GrokBuild, &[Guarded, Yolo, Custom][..]),
            (LaunchHarness::Antigravity, &[Guarded, Yolo, Custom][..]),
            (LaunchHarness::AntigravityAcp, &[Guarded, Yolo][..]),
            (LaunchHarness::Bash, &[][..]),
            (LaunchHarness::Zsh, &[][..]),
            (LaunchHarness::Custom, &[Yolo][..]),
        ] {
            for permission in all {
                assert_eq!(
                    harness.offers_permission(permission),
                    offered.contains(&permission),
                    "{harness:?} / {permission:?}"
                );
            }
        }
    }

    /// The persisted JSON preserves absence as absence, so later catalog
    /// changes cannot turn a harness default into an invented explicit choice.
    #[test]
    fn omitted_optional_choices_round_trip_as_none() {
        let selection = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::OpenCode,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };

        let json = serde_json::to_value(&selection).expect("serialize launch selection");
        assert_eq!(json["harness"], "open_code");
        assert!(json["model"].is_null());
        assert!(json["effort"].is_null());
        assert!(json["permissions"].is_null());
        assert!(json.get("workspace_trust").is_none());
        assert!(json.get("wrapper_prefix").is_none());
        assert!(json.get("container").is_none());
        assert_eq!(
            serde_json::from_value::<LaunchSelection>(json).expect("deserialize launch selection"),
            selection
        );
    }

    /// Existing launch history predates workspace trust; decoding it must
    /// retain the harness default rather than inventing consent.
    #[test]
    fn older_selection_without_workspace_trust_decodes_as_unset() {
        let selection: LaunchSelection = serde_json::from_value(serde_json::json!({
            "harness": "muse",
            "model": null,
            "effort": null,
            "permissions": null
        }))
        .expect("decode an older stored selection");
        assert_eq!(selection.workspace_trust, None);
        assert_eq!(selection.wrapper_prefix, None);
    }

    /// Container intent must fail closed before it reaches a host: engine and
    /// field typos cannot silently remove isolation, and images/ports must retain
    /// their host-local meaning without consulting the helm's filesystem.
    #[test]
    fn container_configuration_rejects_unknown_authority_and_invalid_inputs() {
        let valid = serde_json::json!({
            "engine": "podman", "image": "localhost/agent:latest", "api_proxy_port": 65535
        });
        let config: super::ContainerConfig = serde_json::from_value(valid.clone()).unwrap();
        config.validate().unwrap();
        for (field, value) in [
            ("engine", serde_json::json!("other")),
            ("mounts", serde_json::json!(["/host"])),
            ("api_proxy_port", serde_json::json!(65536)),
            ("api_proxy_port", serde_json::json!(-1)),
        ] {
            let mut input = valid.clone();
            input[field] = value;
            assert!(serde_json::from_value::<super::ContainerConfig>(input).is_err());
        }
        for (field, value) in [
            ("image", serde_json::json!("agent with spaces")),
            ("image", serde_json::json!("agent\0")),
            ("image", serde_json::json!("-option")),
            ("image", serde_json::json!("docker://example.invalid/agent")),
            ("image", serde_json::json!("oci-archive:agent.tar")),
            ("github_token_file", serde_json::json!("relative-token")),
            ("github_token_file", serde_json::json!("")),
            ("api_proxy_port", serde_json::json!(0)),
        ] {
            let mut input = valid.clone();
            input[field] = value;
            let config: super::ContainerConfig = serde_json::from_value(input).unwrap();
            assert!(config.validate().is_err());
        }
    }

    /// Retired archive data stays readable on every shared stored surface without
    /// silently turning isolation off or preserving a path as an image name.
    #[test]
    fn container_archive_settings_decode_as_an_empty_local_image() {
        let mut old = serde_json::json!({
            "engine": "podman", "image_file": "/images/old.oci", "api_proxy_port": 42000
        });
        let config: super::ContainerConfig = serde_json::from_value(old.clone()).unwrap();
        config.validate().unwrap();
        assert!(config.image.is_empty());
        let encoded = serde_json::to_value(&config).unwrap();
        assert_eq!(encoded["image"], "");
        assert!(encoded.get("image_file").is_none());
        old["image"] = serde_json::json!("localhost/agent:latest");
        let config: super::ContainerConfig = serde_json::from_value(old).unwrap();
        assert_eq!(config.image, "localhost/agent:latest");
        for image in [
            "",
            "agent",
            "docker:latest",
            "localhost:5000/team/agent:latest",
            "sha256:abc123",
        ] {
            let mut config = config.clone();
            config.image = image.into();
            config.validate().unwrap();
        }
    }

    /// Wrapper storage must preserve shell spelling rather than literal argv. Redisplay
    /// and launch both join these raw words, so quoting them again changes their meaning.
    #[test]
    fn wrapper_prefix_preserves_raw_spelling_and_join_roundtrips() {
        assert_eq!(
            super::split_wrapper_prefix("with-endpoint --profile 'work space' --").unwrap(),
            vec!["with-endpoint", "--profile", "'work space'", "--"]
        );
        for (source, expected) in [
            (
                r#"wrap "$HOME" '$()' work\ space pre'quoted'post ''"#,
                vec![
                    "wrap",
                    r#""$HOME""#,
                    "'$()'",
                    r"work\ space",
                    "pre'quoted'post",
                    "''",
                ],
            ),
            (
                r#"wrap "say \"hi\"" "\$HOME" "\q""#,
                vec!["wrap", r#""say \"hi\"""#, r#""\$HOME""#, r#""\q""#],
            ),
            (
                "écho\u{a0}name \t\"line\nbreak\" \\#literal word#tail # ignored\n next",
                vec![
                    "écho\u{a0}name",
                    "\"line\nbreak\"",
                    "\\#literal",
                    "word#tail",
                    "next",
                ],
            ),
            (
                "\\\nwrap arg\\\nument \\\n tail",
                vec!["wrap", "arg\\\nument", "tail"],
            ),
            ("wrap\\", vec!["wrap\\"]),
        ] {
            let raw = super::split_wrapper_prefix(source).unwrap();
            assert_eq!(raw, expected, "{source:?}");
            let joined = raw.join(" ");
            assert_eq!(
                super::split_wrapper_prefix(&joined).unwrap(),
                raw,
                "{source:?}"
            );
            assert_eq!(
                shell_words::split(&joined).unwrap(),
                shell_words::split(source).unwrap(),
                "{source:?}"
            );
            super::check_wrapper_prefix(Some(&raw)).unwrap();
        }
    }

    /// The wrapper is raw shell source. Only the final argument belongs
    /// to the supervisor, even when the wrapper mentions the same text.
    #[test]
    fn claude_adapter_command_reserves_one_whole_argument() {
        use super::claude_adapter_command;

        let prefix = ["LABEL='{claude_adapter}'".into(), "wrap".into()];
        assert_eq!(
            claude_adapter_command(Some(&prefix)).unwrap(),
            [
                "LABEL='{claude_adapter}'",
                "wrap",
                "node",
                "--",
                "{claude_adapter}"
            ]
        );
        assert_eq!(
            claude_adapter_command(None).unwrap(),
            ["node", "--", "{claude_adapter}"]
        );
        let ambiguous = ["wrap".into(), "{claude_adapter}".into()];
        super::check_wrapper_prefix(Some(&ambiguous)).unwrap();
        assert!(claude_adapter_command(Some(&ambiguous)).is_err());
        assert!(claude_adapter_command(Some(&[])).is_err());
    }

    /// Why: an oversized prefix saved by a live helm would make its own configuration export
    /// refuse, while a session stored with one before the limits must still restart.
    /// Specifies: a prefix of exactly 16 KiB or exactly 256 words passes, one byte or word more
    /// is refused by the vector check and by the editor's splitter, the refusal names the limit
    /// without repeating the value, multi-byte text counts as bytes, and the shape check that
    /// replay uses accepts all of them.
    #[test]
    fn wrapper_prefix_limits_apply_to_new_values_but_not_to_the_shape_check() {
        let bytes = |len: usize| vec!["run".to_string(), "x".repeat(len - 3)];
        let count = |len: usize| vec!["w".to_string(); len];
        for accepted in [
            bytes(super::WRAPPER_PREFIX_MAX_BYTES),
            count(super::WRAPPER_PREFIX_MAX_WORDS),
        ] {
            super::check_wrapper_prefix(Some(&accepted)).unwrap();
            assert_eq!(
                super::split_wrapper_prefix(&accepted.join(" ")).unwrap(),
                accepted
            );
        }
        let accented = vec!["é".repeat(super::WRAPPER_PREFIX_MAX_BYTES / 2 + 1)];
        for (refused, reason) in [
            (
                bytes(super::WRAPPER_PREFIX_MAX_BYTES + 1),
                "wrapper prefix is longer than 16 KiB",
            ),
            (accented, "wrapper prefix is longer than 16 KiB"),
            (
                count(super::WRAPPER_PREFIX_MAX_WORDS + 1),
                "wrapper prefix has more than 256 words",
            ),
        ] {
            assert_eq!(
                super::check_wrapper_prefix(Some(&refused)).unwrap_err(),
                reason
            );
            assert_eq!(
                super::split_wrapper_prefix(&refused.join(" ")).unwrap_err(),
                reason
            );
            super::check_wrapper_prefix_shape(Some(&refused)).unwrap();
        }
    }

    /// Editors refuse syntax and dequoted markers, while vectors that arrive without editor
    /// source are checked only as raw words. Re-parsing stored literal quote bytes would make old rows
    /// unreadable; Bash still interprets their raw joined source without a compatibility path.
    #[test]
    fn wrapper_prefix_refuses_invalid_shape_nul_and_dequoted_placeholders() {
        for text in [
            "",
            "# comment only",
            "'' arg",
            "'unfinished",
            "\"unfinished\\",
            "{cwd}",
            "run {conversation}",
            "run {farhelm_args}",
            "run {codex:trusted-cwd}",
            "run {codex:untrusted-cwd}",
            "run '{cwd}'",
            "run \\{cwd\\}",
            "run '{c'wd'}'",
            "run # hidden\0",
        ] {
            assert!(super::split_wrapper_prefix(text).is_err(), "{text:?}");
        }
        for marker in crate::session_launch::shell_placeholders() {
            for spelling in [
                marker.to_string(),
                format!("'{marker}'"),
                format!("\"{marker}\""),
                format!("\\{marker}"),
            ] {
                assert!(super::split_wrapper_prefix(&format!("run {spelling}")).is_err());
            }
            assert!(
                super::check_wrapper_prefix(Some(&["run".into(), marker.to_string()])).is_err()
            );
        }
        assert!(super::check_wrapper_prefix(Some(&["run\0bad".into()])).is_err());
        assert!(super::check_wrapper_prefix(Some(&["run".into(), "# hidden\0".into()])).is_err());
        assert!(super::check_wrapper_prefix(Some(&["".into(), "run".into()])).is_err());
        assert!(super::check_wrapper_prefix(Some(&[])).is_err());
        assert!(super::check_wrapper_prefix(None).is_ok());
        assert!(super::check_wrapper_prefix(Some(&["''".into()])).is_ok());
        for word in ["a'b", "'{cwd}'", "\\{cwd\\}", "''"] {
            super::check_wrapper_prefix(Some(&["run".into(), word.into()])).unwrap();
        }
    }

    /// Explicit consent and refusal must remain distinct in saved intent and
    /// keyed-create fingerprints even though an unset choice is omitted.
    #[test]
    fn explicit_workspace_trust_values_serialize() {
        let mut selection = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Muse,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        for choice in [true, false] {
            selection.workspace_trust = Some(choice);
            let json = serde_json::to_value(&selection).expect("serialize explicit trust choice");
            assert_eq!(json["workspace_trust"], choice);
            assert_eq!(
                serde_json::from_value::<LaunchSelection>(json)
                    .expect("decode explicit trust choice"),
                selection
            );
        }
    }

    /// A structured choice must reject unknown keys rather than silently
    /// dropping a misspelled command-affecting field.
    #[test]
    fn structured_selection_rejects_unknown_fields() {
        let error = serde_json::from_value::<LaunchSelection>(serde_json::json!({
            "harness": "codex",
            "model": "gpt-5.6-terra",
            "effrot": "high",
        }))
        .expect_err("misspelled effort must not be ignored");

        assert!(error.to_string().contains("effrot"));
    }

    /// CLI spellings are independent of serde names because argv generation
    /// is an execution boundary, not a JSON presentation detail.
    #[test]
    fn effort_cli_spellings_are_stable() {
        assert_eq!(LaunchEffort::Xhigh.as_cli_arg(), "xhigh");
        assert_eq!(LaunchEffort::Ultra.as_cli_arg(), "ultra");
        assert_eq!(LaunchEffort::Minimal.as_cli_arg(), "minimal");
        assert_eq!(
            serde_json::to_value(LaunchPermission::Yolo).expect("serialize permission"),
            "yolo"
        );
        assert_eq!(
            serde_json::to_value(LaunchPermission::SmartApprove)
                .expect("serialize Goose permission"),
            "smart_approve"
        );
    }

    /// A saved choice keeps its own permissions and Restart policy across upgrades.
    /// Only the hyphenated word selects unified Grok. Both words are reserved for
    /// new registrations but still valid as IDs of pre-existing custom agents.
    #[test]
    fn grok_harness_serializes_with_its_exact_wire_name() {
        for (word, harness, name, retired) in [
            ("grok", LaunchHarness::Grok, "Grok (old)", true),
            (
                "grok-build",
                LaunchHarness::GrokBuild,
                "Grok Build 2.x",
                false,
            ),
        ] {
            let wire = serde_json::json!(word);
            assert_eq!(serde_json::to_value(harness).unwrap(), wire);
            assert_eq!(
                serde_json::from_value::<LaunchHarness>(wire).unwrap(),
                harness
            );
            assert_eq!(harness.display_name(), name);
            assert_eq!(harness.agent_kind(), crate::AgentKind::Grok);
            assert_eq!(harness.is_retired(), retired);
            assert_eq!(harness.requires_unified_version_check(), !retired);
            assert_eq!(LaunchHarness::BUILT_INS.contains(&harness), !retired);
            assert!(crate::custom_agents::validate_id(word).is_err());
            assert_eq!(crate::custom_agents::validate_id_shape(word), Ok(()));
        }
        assert!(serde_json::from_str::<LaunchHarness>(r#""grok_build""#).is_err());
        assert_eq!(LaunchHarness::GrokBuild.require_offered(), Ok(()));
    }

    /// Why this matters: `wire_word` stands in for serde's spelling wherever
    /// the choice is stored as text; if they differed, a remembered choice
    /// would no longer match what a launch records.
    ///
    /// Specification: for every permission (R-BCYZQ), `wire_word` equals its
    /// serialized JSON string. A new permission joins this through
    /// [`LaunchPermission::ALL`], which
    /// `all_permissions_lists_every_variant_once` reminds its author to extend.
    #[farhelm_testtrace::test]
    fn permission_wire_words_match_serde() {
        for permission in LaunchPermission::ALL {
            assert_eq!(
                serde_json::to_value(permission).unwrap(),
                serde_json::json!(permission.wire_word())
            );
        }
    }

    /// Why this matters: `antigravity-acp` is the word `farhelm agent --agent` takes and the
    /// word a stored launch records, and it is reserved against custom agent IDs because that
    /// reservation tries this very deserializer (R-8TTK1). A drift to serde's default
    /// `antigravity_acp` would break every documented command line and free the documented
    /// word for a custom agent to claim.
    ///
    /// Specification: Antigravity (Farhelm) serializes as `antigravity-acp`, decodes from it, is
    /// refused as a custom agent ID, and displays as `Antigravity (Farhelm)`.
    #[test]
    fn antigravity_acp_has_its_hyphenated_wire_word() {
        assert_eq!(
            serde_json::to_value(LaunchHarness::AntigravityAcp).unwrap(),
            serde_json::json!("antigravity-acp")
        );
        assert_eq!(
            serde_json::from_value::<LaunchHarness>(serde_json::json!("antigravity-acp")).unwrap(),
            LaunchHarness::AntigravityAcp
        );
        assert!(crate::custom_agents::validate_id("antigravity-acp").is_err());
        assert_eq!(
            LaunchHarness::AntigravityAcp.display_name(),
            "Antigravity (Farhelm)"
        );
    }

    /// Why this matters: the experimental direct integration must offer exactly the models and
    /// efforts of the agent it drives, without becoming a second owner of them; a second owner
    /// would make a bare `--model gemini-4-neon` ambiguous (R-CYK8Y).
    ///
    /// Each direct variant borrows its terminal counterpart's rows, is experimental
    /// and cannot be declared on a command launch.
    #[test]
    fn antigravity_acp_borrows_antigravity_models_and_is_experimental() {
        for &harness in LaunchHarness::ALL {
            let borrowed = [
                LaunchHarness::ClaudeDirect,
                LaunchHarness::CodexDirect,
                LaunchHarness::AntigravityAcp,
            ]
            .contains(&harness);
            assert_eq!(harness.model_catalog() != harness, borrowed, "{harness:?}");
            assert_eq!(harness.is_experimental(), borrowed, "{harness:?}");
            assert_eq!(
                harness.declarable_by_command(),
                !(borrowed || harness.is_shell()),
                "{harness:?}"
            );
        }
        assert_eq!(
            LaunchHarness::ClaudeDirect.model_catalog(),
            LaunchHarness::Claude
        );
        assert_eq!(
            LaunchHarness::CodexDirect.model_catalog(),
            LaunchHarness::Codex
        );
        assert_eq!(
            LaunchHarness::AntigravityAcp.model_catalog(),
            LaunchHarness::Antigravity
        );
    }
}
