//! What a session runs, as one resolved value carried end to end.
//!
//! R-QH23V and R-M92Q2 give every launch one of two launch kinds, and this
//! module is those rules as a type. The helm resolves the user's choices
//! into a [`SessionLaunch`] before it contacts a supervisor; the
//! supervisor validates it once, stores it with the session, and every later
//! operation (restart, Restart with, clone, replace, inherit, the YOLO guard)
//! reads that stored value rather than re-deriving anything from a command
//! line. Farhelm never parses a command to decide what it runs, whether it is
//! YOLO, or how to resume it.
//!
//! The third variant, [`SessionLaunch::Legacy`], exists only for sessions
//! created before launch kinds: the upgrade migrates them in, and nothing
//! creates one afterwards ([`SessionLaunch::validate_new`] refuses it).
//!
//! Placeholders are whole argv elements, filled at spawn by the supervisor:
//! [`CWD_PLACEHOLDER`](crate::session_launch::CWD_PLACEHOLDER), [`CONVERSATION_PLACEHOLDER`](crate::session_launch::CONVERSATION_PLACEHOLDER) and
//! [`FARHELM_ARGS_PLACEHOLDER`](crate::session_launch::FARHELM_ARGS_PLACEHOLDER). They live here because both sides check
//! them: the helm composes them into agent launches and validates command
//! launches before sending, and the supervisor fills them.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;

use crate::{AgentKind, LaunchHarness, LaunchSelection, launch::LaunchCompatibility};

/// Stands for the session's working directory, as a whole argument, in a
/// start or resume command.
pub const CWD_PLACEHOLDER: &str = "{cwd}";

/// Stands for the captured conversation a resume command continues, as a
/// whole argument. Refused in a start command: there is nothing to fill it
/// with before a conversation exists.
pub const CONVERSATION_PLACEHOLDER: &str = "{conversation}";

/// Marks where Farhelm places a declared agent type's own launch arguments
/// (its conversation-reporting hook and the instructions pointer), as a
/// whole argument exactly once. Replaced by nothing for an agent type that
/// takes no such arguments, so the rule never depends on which type it is.
pub const FARHELM_ARGS_PLACEHOLDER: &str = "{farhelm_args}";

/// The supervisor fills these whole-argument Codex project-trust markers only
/// after the destination directory is known. Editors must refuse them in a
/// wrapper prefix for the same reason they refuse the general launch markers.
pub const CODEX_TRUSTED_CWD_PLACEHOLDER: &str = "{codex:trusted-cwd}";
pub const CODEX_UNTRUSTED_CWD_PLACEHOLDER: &str = "{codex:untrusted-cwd}";

/// The entire Antigravity `--settings` argument. The supervisor encodes
/// the destination's canonical directory once it knows where the launch runs.
pub const ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER: &str = "{antigravity:trusted-cwd}";

/// Every whole-argument marker that a later launch pass may substitute.
/// Keep validation and substitution tied to one list: a user-supplied word
/// equal to a marker must never acquire Farhelm-owned meaning at spawn.
/// Saved Claude (Farhelm) model IDs also pass through this list. A new
/// marker must leave previously valid IDs readable on reload (R-A2BX8).
pub const RESERVED_PLACEHOLDERS: &[&str] = &[
    CWD_PLACEHOLDER,
    CONVERSATION_PLACEHOLDER,
    FARHELM_ARGS_PLACEHOLDER,
    CODEX_TRUSTED_CWD_PLACEHOLDER,
    CODEX_UNTRUSTED_CWD_PLACEHOLDER,
    ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER,
];

/// Match reserved markers as whole argv words; embedded text stays literal.
pub fn is_reserved_placeholder(value: &str) -> bool {
    RESERVED_PLACEHOLDERS.contains(&value)
}

/// Only these markers are interpreted in user-written shell source. The
/// Antigravity slot belongs to the structured compiler's trust argument;
/// treating it as a shell marker would reinterpret commands saved before it existed.
pub fn shell_placeholders() -> impl Iterator<Item = &'static str> {
    RESERVED_PLACEHOLDERS
        .iter()
        .copied()
        .filter(|&marker| marker != ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER)
}

/// One session's launch, resolved: what it runs and how it resumes.
///
/// Serialized with an internal `kind` tag because the value is stored in the
/// supervisor's database and carried on the wire and in the helm's session
/// cache; the tag makes each stored row say which kind it is without a
/// reader having to guess from which fields are present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SessionLaunch {
    /// An agent type plus its own choices, with the commands Farhelm composed
    /// from them. Replace in the app, agent clone and an agent's Replace
    /// that describes no launch copy `start` and `resume` as stored; Clone,
    /// Replace with and Restart with compose anew from `selection`, and an
    /// agent's Replace that describes a launch composes from that one.
    Agent {
        selection: LaunchSelection,
        /// The start projection, with [`FARHELM_ARGS_PLACEHOLDER`] exactly once,
        /// or not at all for a directly integrated agent
        /// ([`SessionLaunch::resumable_without_cli_template`]).
        /// An optional wrapper occupies the first selection-prefix-count words
        /// with raw shell spelling; every word after that boundary is literal argv.
        start: Vec<String>,
        /// The resume argv, with [`CONVERSATION_PLACEHOLDER`] and
        /// [`FARHELM_ARGS_PLACEHOLDER`] exactly once each, or `None` for an
        /// agent type without conversation reporting and always for a directly
        /// integrated agent, which resumes through its protocol instead. It has
        /// the same raw-prefix boundary as `start`, so Restart never re-splits
        /// stored wrapper text.
        resume: Option<Vec<String>>,
        /// The registered custom agent's reporting capability at launch time.
        /// A later catalog edit or deletion cannot change a running session's contract.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        custom_reporting: Option<bool>,
    },
    /// A command line the user wrote, with their own YOLO assertion.
    Command(CommandLaunch),
    /// A session created before launch kinds existed (R-H7DBX, R-XAK2B): its
    /// stored command, integration and resume command, untouched. Restart
    /// needs a usable stored resume command, including compatibility for old
    /// Grok. Plain Replace, an agent's Replace that describes no launch, agent
    /// clone, inheritance and Restart with refuse it.
    Legacy {
        invocation: String,
        agent_kind: AgentKind,
        resume_template: Option<Vec<String>>,
    },
}

/// A command launch's fields: what the user wrote and asserted, carried
/// verbatim from the launcher or the agent CLI to the supervisor.
///
/// Its own struct, rather than fields on the variant, because two values
/// carry it: a resolved [`SessionLaunch`] and an agent's [`LaunchRequest`],
/// which differ only in how an agent launch is expressed. One struct keeps
/// the command-launch rules (R-4Y697, R-2XND9) in one [`CommandLaunch::validate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandLaunch {
    pub command: String,
    /// The user's statement of whether the command (and its resume
    /// command) bypasses its safety checks. Farhelm believes it.
    pub yolo: bool,
    /// The agent type the command runs, when declared. Buys that type's
    /// status reading, conversation reporting and, with `resume`, Restart.
    pub agent: Option<LaunchHarness>,
    /// Optional catalog identity for a command declaring the custom integration.
    /// An anonymous custom command uses the same reporter and its own resume text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_agent: Option<String>,
    /// The user's own resume command; only with a declared agent type.
    pub resume: Option<String>,
}

/// What an agent asks the helm to launch (`farhelm agent create`): an
/// structured agent or shell choice, which the helm composes into commands
/// exactly as it does for the launcher, or a command launch as written.
///
/// Not a [`SessionLaunch`], because an agent never supplies composed argv:
/// accepting one would let a request smuggle arbitrary start and resume
/// commands under an agent launch's YOLO verdict and kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LaunchRequest {
    Agent { selection: LaunchSelection },
    Command(CommandLaunch),
}

impl CommandLaunch {
    /// Refuse a command that cannot be safely started with its stored shell text.
    /// Admission checks literal shape and placeholder source positions; the
    /// receiving helm and supervisor own the authoritative shell check.
    pub fn validate(&self) -> Result<(), String> {
        if self.agent.is_some_and(LaunchHarness::is_shell) {
            return Err("command: choose Bash or Zsh as a shell session instead of declaring it as an agent type".into());
        }
        // A directly integrated agent is driven over its protocol, which a
        // command line cannot declare: Farhelm would have to speak the
        // protocol to whatever the user's command starts (R-YHNGN). The
        // refusal also names the launcher's Agent tab, because the same text
        // reaches the launcher, the agent CLI and a template, and only the
        // launcher's reader knows the tab.
        if let Some(agent) = self.agent.filter(|agent| !agent.declarable_by_command()) {
            return Err(format!(
                "command: {} cannot be declared on a command launch; choose it as an agent \
                 launch (the launcher's Agent tab) instead",
                agent.display_name()
            ));
        }
        self.validate_stored()?;
        crate::command_shell::validate_command_placeholders("command", &self.command)?;
        if let Some(resume) = &self.resume {
            crate::command_shell::validate_command_placeholders("resume command", resume)?;
        }
        Ok(())
    }

    /// Preserve readable old sessions while enforcing their original field shape.
    /// Loading a row must not try to execute it or apply a new shell-placement
    /// rule: a previously accepted quoted marker is refused at its next spawn,
    /// rather than preventing the supervisor from loading every session.
    ///
    /// The command splits and names a program, `{conversation}` is refused in it,
    /// `{farhelm_args}` appears exactly once when an agent type is declared
    /// and not at all otherwise, and a resume command needs a declared type
    /// and then holds `{conversation}` and `{farhelm_args}` once each. The
    /// refusal names the field, so a client can show it beside the right
    /// control.
    pub fn validate_stored(&self) -> Result<(), String> {
        let custom = self.agent.is_some_and(LaunchHarness::uses_custom_catalog);
        if custom && !self.yolo {
            return Err("command: a custom agent launch must be declared YOLO".into());
        }
        if let Some(id) = &self.custom_agent {
            if !custom {
                return Err("custom agent: an ID needs the custom agent type".into());
            }
            // Shape only: the supervisor re-runs this on every stored row, and an ID a later release reserved
            // must not make the session unloadable (`custom_agents::validate_id`).
            crate::custom_agents::validate_id_shape(id).map_err(str::to_owned)?;
        }
        let start = split("command", &self.command)?;
        check_argv("command", &start)?;
        refuse_present("command", &start, CONVERSATION_PLACEHOLDER)?;
        if self.agent.is_some() {
            require_exactly_once("command", &start, FARHELM_ARGS_PLACEHOLDER)?;
        } else if start
            .iter()
            .any(|element| element == FARHELM_ARGS_PLACEHOLDER)
        {
            return Err(format!(
                "command: {FARHELM_ARGS_PLACEHOLDER} needs a declared agent type; declare the \
                 agent type the command runs, or remove {FARHELM_ARGS_PLACEHOLDER}"
            ));
        }
        if let Some(resume) = &self.resume {
            if self.agent.is_none() {
                return Err(
                    "resume command: Resume needs a declared agent type; declare the agent type \
                     the command runs, or remove the resume command"
                        .to_string(),
                );
            }
            let resume = split("resume command", resume)?;
            check_argv("resume command", &resume)?;
            require_exactly_once("resume command", &resume, CONVERSATION_PLACEHOLDER)?;
            require_exactly_once("resume command", &resume, FARHELM_ARGS_PLACEHOLDER)?;
        }
        Ok(())
    }
}

/// Which of the launch kinds a [`SessionLaunch`] is, for messages and for
/// the "same kind" check Restart with makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchKind {
    Agent,
    Command,
    Legacy,
}

impl LaunchKind {
    /// The word a user reads for this kind.
    pub fn word(self) -> &'static str {
        match self {
            LaunchKind::Agent => "agent",
            LaunchKind::Command => "command",
            LaunchKind::Legacy => "legacy",
        }
    }
}

impl SessionLaunch {
    /// Return the reporting choice captured from the catalog by a structured custom launch.
    /// A Command launch declares its own integration and does not consult the catalog for reporting.
    pub fn custom_reporting(&self) -> Option<bool> {
        match self {
            Self::Agent {
                custom_reporting, ..
            } => *custom_reporting,
            Self::Command(_) | Self::Legacy { .. } => None,
        }
    }

    /// Whether this was launched as a first-class shell. A command that
    /// happens to run Bash or Zsh keeps the command launch's own semantics.
    pub fn is_shell(&self) -> bool {
        self.agent_selection()
            .is_some_and(|selection| selection.harness.is_shell())
    }

    /// A command's declaration is the only evidence of its agent type.
    /// OpenCode and an undeclared command share the generic agent kind.
    pub fn is_undeclared_command(&self) -> bool {
        match self {
            Self::Command(_) => self.agent_type().is_none(),
            Self::Agent { .. } | Self::Legacy { .. } => false,
        }
    }

    /// Check the one-time message independently of reusable launch settings.
    /// Both the helm and supervisor enforce this before any create side effect;
    /// declaring an agent on a custom command does not grant prompt support.
    pub fn validate_initial_prompt(&self, prompt: Option<&str>, named: bool) -> Result<(), String> {
        let Some(prompt) = prompt else {
            return Ok(());
        };
        crate::launcher::check_initial_prompt(prompt)?;
        match self {
            Self::Agent { selection, .. } if selection.harness.supports_initial_prompt(named) => {
                Ok(())
            }
            Self::Agent { selection, .. } if selection.harness.is_shell() => {
                Err("a shell session does not accept an initial prompt".into())
            }
            Self::Agent { .. } => {
                Err("this agent does not accept an initial prompt for this start".into())
            }
            Self::Command(_) | Self::Legacy { .. } => Err(
                "an initial prompt is supported only for an agent launch, not a custom command"
                    .into(),
            ),
        }
    }

    /// A command launch with no declared agent type and no resume command,
    /// asserted not YOLO: the plainest launch there is, and what a caller
    /// that only has a command line to run (a test fixture, a scripted
    /// create that never asks about YOLO) builds.
    pub fn plain_command(command: impl Into<String>) -> SessionLaunch {
        SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: command.into(),
            yolo: false,
            agent: None,
            resume: None,
        })
    }

    /// What a session stored before launch kinds becomes (R-H7DBX, R-XAK2B):
    /// a structured row becomes an agent launch, and every other row stays
    /// legacy, untouched.
    ///
    /// The previous release appended Farhelm's own arguments after the
    /// stored start and resume commands at spawn, so the conversion puts
    /// [`FARHELM_ARGS_PLACEHOLDER`] at the end of each; the session keeps
    /// launching exactly as it did. (The environment-variable prefix some
    /// agent types used to receive moves into the launch's environment,
    /// which changes how, not what.) A structured row that would not make
    /// a valid agent launch (a selection naming a different kind than the
    /// row, a command that no longer splits, a resume command without its
    /// `{conversation}`) stays legacy rather than being repaired by a
    /// guess. Shared by the supervisor's row migration and the helm's
    /// session-cache migration, so a cached row and its host's own row
    /// convert alike.
    pub fn from_pre_launch_kinds(
        invocation: &str,
        agent_kind: AgentKind,
        resume_template: Option<Vec<String>>,
        selection: Option<LaunchSelection>,
    ) -> SessionLaunch {
        let legacy = |resume_template| SessionLaunch::Legacy {
            invocation: invocation.to_string(),
            agent_kind,
            resume_template,
        };
        let Some(selection) = selection else {
            return legacy(resume_template);
        };
        if selection.harness.pre_launch_agent_kind() != agent_kind {
            return legacy(resume_template);
        }
        let Ok(mut start) = shell_words::split(invocation) else {
            return legacy(resume_template);
        };
        start.push(FARHELM_ARGS_PLACEHOLDER.to_string());
        let candidate = SessionLaunch::Agent {
            custom_reporting: None,
            selection,
            start,
            resume: resume_template.clone().map(|mut resume| {
                resume.push(FARHELM_ARGS_PLACEHOLDER.to_string());
                resume
            }),
        };
        match candidate.validate_new() {
            Ok(()) => candidate,
            Err(_) => legacy(resume_template),
        }
    }

    /// This launch's kind.
    pub fn launch_kind(&self) -> LaunchKind {
        match self {
            SessionLaunch::Agent { .. } => LaunchKind::Agent,
            SessionLaunch::Command(_) => LaunchKind::Command,
            SessionLaunch::Legacy { .. } => LaunchKind::Legacy,
        }
    }

    /// Refuse `argv`, a command composed for this launch, when it has more than
    /// [`RESUME_TEMPLATE_ELEMENT_CAP`](crate::RESUME_TEMPLATE_ELEMENT_CAP)
    /// words besides the launch's wrapper prefix; `what` names it in the
    /// refusal.
    ///
    /// The wrapper's words are left out because they have their own, larger
    /// limit (R-NQHRB): counted here, a wrapper every editor accepts made each
    /// launch that used it fail over a resume command the user never wrote.
    /// They are left out only where `argv` really starts with them, so a
    /// prefix that a peer declares but does not run buys no extra room. A
    /// written command has no declared prefix, and all of it counts.
    pub fn check_command_length(&self, what: &str, argv: &[String]) -> Result<(), String> {
        let prefix = self
            .agent_selection()
            .and_then(|selection| selection.wrapper_prefix.as_deref())
            .unwrap_or_default();
        let (words, excluding) = match argv.strip_prefix(prefix) {
            Some(rest) if !prefix.is_empty() => (rest.len(), " excluding its wrapper"),
            _ => (argv.len(), ""),
        };
        let cap = crate::RESUME_TEMPLATE_ELEMENT_CAP;
        if words > cap {
            return Err(format!(
                "{what} has {words} words{excluding}, exceeding the {cap}-word limit"
            ));
        }
        Ok(())
    }

    /// An agent launch's choices, or `None` for any other kind: what
    /// remembered defaults, recent setups, Clone and Restart with read for
    /// an agent launch, and what nothing may guess for a command.
    pub fn agent_selection(&self) -> Option<&LaunchSelection> {
        match self {
            SessionLaunch::Agent { selection, .. } => Some(selection),
            SessionLaunch::Command(_) | SessionLaunch::Legacy { .. } => None,
        }
    }

    /// Whether this is a retired containerized session's launch, which
    /// supports Delete only (R-6BR2C, with
    /// [`crate::RETIRED_CONTAINER_REASON`] as the reason): an agent launch
    /// whose selection still names the old supervisor-outside container. Only
    /// that model stored the choice; a session in a new recipe-backed
    /// container runs an ordinary launch on a host the helm's registry marks
    /// as the environment's, so this is never a question
    /// about the host or its provider. A command can declare a retired agent
    /// type, but that leaves its terminal and session controls available.
    pub fn is_retired_container(&self) -> bool {
        self.agent_selection()
            .is_some_and(|selection| selection.container.is_some())
    }

    /// The agent type this launch runs, when it has one: an agent launch's
    /// harness or a command launch's declared type. A legacy session has a
    /// stored integration kind but no agent type in this sense.
    pub fn agent_type(&self) -> Option<LaunchHarness> {
        match self {
            SessionLaunch::Agent { selection, .. } => Some(selection.harness),
            SessionLaunch::Command(command) => command.agent,
            SessionLaunch::Legacy { .. } => None,
        }
    }

    /// Only the original choice or declaration can select a version-specific
    /// contract. Neither a command's program nor a custom agent's ID can do so.
    fn compatibility(&self) -> LaunchCompatibility {
        match self {
            Self::Agent { .. } | Self::Command(_) => self
                .agent_type()
                .map_or(LaunchCompatibility::Ordinary, LaunchHarness::compatibility),
            Self::Legacy { agent_kind, .. } => agent_kind.legacy_compatibility(),
        }
    }

    /// Session labels must distinguish launch choices that share an integration.
    /// Legacy Grok sessions keep their original identity too.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn integration_display_name(&self) -> Option<&'static str> {
        match self.compatibility() {
            LaunchCompatibility::OldGrok => Some(LaunchHarness::Grok.display_name()),
            LaunchCompatibility::Ordinary
            | LaunchCompatibility::Retired
            | LaunchCompatibility::UnifiedGrok => self.agent_kind().display_name(),
        }
    }

    /// Check an interrupted create before starting a process. Replaying a
    /// completed result needs no such check. A retired Cursor request can
    /// still finish, but starting old Grok could run the wrong CLI.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn require_start_supported(&self) -> Result<(), String> {
        match self.compatibility() {
            LaunchCompatibility::OldGrok => LaunchHarness::Grok.require_offered(),
            LaunchCompatibility::Ordinary
            | LaunchCompatibility::Retired
            | LaunchCompatibility::UnifiedGrok => Ok(()),
        }
    }

    /// A missing command takes precedence over a compatibility failure. No old
    /// Grok invocation has been verified to reopen the same conversation with
    /// the same permissions under 2.x. Other launches still need the ordinary
    /// Restart checks.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn restart_compatibility_refusal(&self) -> Option<&'static str> {
        match self.compatibility() {
            LaunchCompatibility::OldGrok if !self.has_resume() => {
                Some("Restart unavailable. This session has no stored resume command.")
            }
            LaunchCompatibility::OldGrok => Some(crate::OLD_GROK_RESTART_UNAVAILABLE),
            LaunchCompatibility::Ordinary
            | LaunchCompatibility::Retired
            | LaunchCompatibility::UnifiedGrok => None,
        }
    }

    /// An ID can arrive before the records needed for Restart. This matters
    /// for hook warnings during a long first turn and for the Restart explanation.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn reports_before_records(&self) -> bool {
        match self.compatibility() {
            LaunchCompatibility::UnifiedGrok => true,
            LaunchCompatibility::Ordinary
            | LaunchCompatibility::Retired
            | LaunchCompatibility::OldGrok => false,
        }
    }

    /// Old Grok callbacks must keep the original process and record checks.
    pub fn is_old_grok(&self) -> bool {
        self.compatibility().is_old_grok()
    }

    /// The unified Grok callback has its own process and record formats.
    pub fn is_grok_build(&self) -> bool {
        self.compatibility().is_grok_build()
    }

    /// The stable catalog ID distinguishes custom agents that have separate conversation stores.
    /// A Command launch may declare an unnamed custom integration.
    pub fn custom_agent(&self) -> Option<&str> {
        match self {
            Self::Agent { selection, .. } => selection.custom_agent.as_deref(),
            Self::Command(command) => command.custom_agent.as_deref(),
            Self::Legacy { .. } => None,
        }
    }

    /// The supervisor integration this launch runs under: the agent type's,
    /// generic for a command launch with no declared type, and the stored
    /// kind for a legacy session.
    pub fn agent_kind(&self) -> AgentKind {
        match self {
            SessionLaunch::Agent { .. } | SessionLaunch::Command(_) => self
                .agent_type()
                .map_or(AgentKind::Generic, LaunchHarness::agent_kind),
            SessionLaunch::Legacy { agent_kind, .. } => *agent_kind,
        }
    }

    /// Whether admission must treat this launch as YOLO: an agent launch by
    /// its stored permission, a command launch by the user's assertion, and
    /// `None` for a legacy session, which carries no assertion and is shown
    /// as unclassified.
    pub fn yolo(&self) -> Option<bool> {
        match self {
            SessionLaunch::Agent { selection, .. } => {
                Some(crate::yolo::selection_is_yolo(selection))
            }
            SessionLaunch::Command(command) => Some(command.yolo),
            SessionLaunch::Legacy { .. } => None,
        }
    }

    /// Show user-authored shell spelling while quoting the composed agent words.
    ///
    /// A wrapper prefix already contains its quotes and escapes. Quoting it
    /// again would display a different program from the one Bash executes.
    /// Farhelm's internal hook marker is omitted from the composed suffix.
    /// Malformed peer data can have a shorter vector than its recorded prefix;
    /// display remains bounded rather than treating that data as executable.
    pub fn display_command(&self) -> String {
        match self {
            SessionLaunch::Agent {
                selection, start, ..
            } => display_argv(start, selection.wrapper_prefix.as_ref().map_or(0, Vec::len)),
            SessionLaunch::Command(command) => command.command.clone(),
            SessionLaunch::Legacy { invocation, .. } => invocation.clone(),
        }
    }

    /// The resume command a Restart runs, spelled the way [`Self::display_command`] spells the start command, or
    /// `None` when the launch has no resume command at all.
    ///
    /// An agent launch's resume argv shares its start's raw wrapper-prefix boundary, so the prefix keeps its own
    /// shell spelling and only the composed words after it are quoted; a legacy launch's stored template has no prefix.
    /// Approval cards show this beside the start command because a later plain Restart runs it without another check
    /// against the agent YOLO rule (R-PSRNR).
    pub fn display_resume(&self) -> Option<String> {
        match self {
            SessionLaunch::Agent {
                selection, resume, ..
            } => resume.as_ref().map(|resume| {
                display_argv(
                    resume,
                    selection.wrapper_prefix.as_ref().map_or(0, Vec::len),
                )
            }),
            SessionLaunch::Command(command) => command.resume.clone(),
            SessionLaunch::Legacy {
                resume_template, ..
            } => resume_template
                .as_ref()
                .map(|resume| display_argv(resume, 0)),
        }
    }

    /// Whether this launch can resume a conversation at all: through a resume
    /// command, or through a directly integrated agent's own protocol. Restart
    /// still needs a captured conversation; this answers only whether one
    /// could ever be resumed.
    pub fn has_resume(&self) -> bool {
        match self {
            SessionLaunch::Agent { resume, .. } => {
                resume.is_some() || self.resumable_without_cli_template()
            }
            SessionLaunch::Command(command) => command.resume.is_some(),
            SessionLaunch::Legacy {
                resume_template, ..
            } => resume_template.is_some(),
        }
    }

    /// Whether this launch resumes its conversation through the agent's
    /// protocol rather than a CLI resume command: true exactly for an agent
    /// launch whose agent kind streams as [`crate::StreamKind::DirectAgent`].
    ///
    /// Such a launch stores no resume argv and no `{farhelm_args}`: the
    /// supervisor hands the agent its conversation ID, instructions and
    /// reporting in protocol messages. Nothing about it is serialized, so
    /// every existing launch keeps its exact JSON, and with it its create
    /// fingerprint (R-MD34X, R-W1XCE). A PTY agent's launch is always
    /// false here, so its resume still needs a command (R-AB6EZ).
    pub fn resumable_without_cli_template(&self) -> bool {
        match self {
            SessionLaunch::Agent { selection, .. } => {
                match selection.harness.agent_kind().stream_kind() {
                    crate::StreamKind::DirectAgent => true,
                    crate::StreamKind::Grid => false,
                }
            }
            SessionLaunch::Command(_) | SessionLaunch::Legacy { .. } => false,
        }
    }

    /// Check a launch a create, Restart with, or inheritance is about to
    /// use, by shape alone: the refusal names the field, so a client can
    /// show it beside the right control.
    ///
    /// Legacy is refused outright, because nothing creates one. An agent
    /// launch's argv is the helm's own composition, so its checks catch a
    /// compiler bug rather than a user mistake; a command launch's are
    /// the command-launch rules (R-4Y697, R-2XND9). Validity that needs more
    /// than shape (a model the catalog offers, a directory that exists) is
    /// checked where that knowledge lives. The helm checks [`LaunchHarness::is_retired`]
    /// before composing a new launch. Running that check here would also reject
    /// a launch an older helm already composed, including the original request
    /// a checkout reservation needs for replay. The supervisor separately refuses
    /// to start old Grok and agents whose wire identity is reserved before launch support ships.
    pub fn validate_new(&self) -> Result<(), String> {
        match self {
            SessionLaunch::Agent {
                selection,
                start,
                resume,
                custom_reporting,
            } => {
                if selection.harness.uses_custom_catalog() {
                    let id = selection
                        .custom_agent
                        .as_deref()
                        .ok_or("custom agent: select a catalog entry")?;
                    // Shape only, as in `CommandLaunch::validate_stored`: the supervisor's load re-runs this.
                    crate::custom_agents::validate_id_shape(id).map_err(str::to_owned)?;
                    if custom_reporting.is_none() {
                        return Err(
                            "custom agent: the compiled launch needs a reporting capability".into(),
                        );
                    }
                    if selection.permissions != Some(crate::LaunchPermission::Yolo) {
                        return Err("custom agent: the compiled launch must use YOLO".into());
                    }
                } else if selection.custom_agent.is_some() || custom_reporting.is_some() {
                    return Err("custom agent: these fields need the custom agent type".into());
                }
                selection.validate_guarded_reviewer()?;
                crate::check_permission_flags(
                    selection.permissions,
                    selection.permission_flags.as_deref(),
                )?;
                if let Some(container) = &selection.container {
                    container.validate()?;
                }
                if self.resumable_without_cli_template() {
                    // Direct agents take permissions over their protocol. A caller must not override them
                    // with Custom flags, even if the flags and the permission agree with each other.
                    if let Some(permission) = selection.permissions
                        && !selection.harness.offers_permission(permission)
                    {
                        return Err(format!(
                            "{} does not support {} permissions",
                            selection.harness.display_name(),
                            permission.wire_word()
                        ));
                    }
                    selection.validate_direct_launch(start)?;
                    // Trust arguments may name the working directory, but there is no hook expansion or CLI resume.
                    check_argv("the agent launch's start command", start)?;
                    refuse_present(
                        "the agent launch's start command",
                        start,
                        FARHELM_ARGS_PLACEHOLDER,
                    )?;
                    refuse_present(
                        "the agent launch's start command",
                        start,
                        CONVERSATION_PLACEHOLDER,
                    )?;
                    if resume.is_some() {
                        return Err(
                            "the agent launch resumes through its protocol and takes no \
                                    resume command"
                                .into(),
                        );
                    }
                    return Ok(());
                }
                Self::validate_start_argv("the agent launch's start command", start)?;
                if let Some(resume) = resume {
                    check_argv("the agent launch's resume command", resume)?;
                    require_exactly_once(
                        "the agent launch's resume command",
                        resume,
                        FARHELM_ARGS_PLACEHOLDER,
                    )?;
                    require_exactly_once(
                        "the agent launch's resume command",
                        resume,
                        CONVERSATION_PLACEHOLDER,
                    )?;
                }
                Ok(())
            }
            SessionLaunch::Command(command) => command.validate(),
            SessionLaunch::Legacy { .. } => Err(
                "a launch from before launch kinds cannot be used to start a session; start a new \
                 agent or command launch instead"
                    .to_string(),
            ),
        }
    }

    /// Check executable agent argv after any conversation selector is filled.
    ///
    /// Ordinary and one-time starts share this shape: the reporter expansion
    /// has one slot, the conversation has none left, and the program cannot
    /// be a placeholder. Admission must check this before stopping an old run.
    pub fn validate_start_argv(field: &str, argv: &[String]) -> Result<(), String> {
        check_argv(field, argv)?;
        require_exactly_once(field, argv, FARHELM_ARGS_PLACEHOLDER)?;
        refuse_present(field, argv, CONVERSATION_PLACEHOLDER)
    }

    /// The literal start arguments, still holding their placeholders.
    ///
    /// An agent launch's composed argv as stored, a command launch's command
    /// shell-split, or a legacy invocation shell-split. Metadata and integration
    /// decisions retain this projection; command execution separately preserves
    /// the original text for Bash. A command that does
    /// not split is an error here only if it slipped past
    /// [`SessionLaunch::validate_new`], which refuses it.
    pub fn start_argv(&self) -> Result<Vec<String>, String> {
        match self {
            SessionLaunch::Agent { start, .. } => Ok(start.clone()),
            SessionLaunch::Command(command) => split("command", &command.command),
            SessionLaunch::Legacy { invocation, .. } => split("invocation", invocation),
        }
    }

    /// The literal resume arguments, still holding their placeholders, or `None`
    /// when this launch has no resume command.
    pub fn resume_argv(&self) -> Result<Option<Vec<String>>, String> {
        match self {
            SessionLaunch::Agent { resume, .. } => Ok(resume.clone()),
            SessionLaunch::Command(command) => command
                .resume
                .as_deref()
                .map(|resume| split("resume command", resume))
                .transpose(),
            SessionLaunch::Legacy {
                resume_template, ..
            } => Ok(resume_template.clone()),
        }
    }

    /// The combined byte size of the user-chosen text in this launch: what
    /// counts toward R-34SJ0's 64 KiB create bound beside the working
    /// directory and title. The JSON a launch serializes to is what the
    /// fingerprint and the wire carry, so that is what is counted.
    pub fn field_bytes(&self) -> usize {
        serde_json::to_string(self).map_or(usize::MAX, |json| json.len())
    }
}

// ---------------------------------------------------------------------------
// The combined create bound (R-34SJ0), shared by the helm and the supervisor
// ---------------------------------------------------------------------------

/// The 64 KiB that every caller-supplied field of one create shares
/// (R-34SJ0): directory, launch, named start, initial prompt,
/// checkout fields and title together.
///
/// The supervisor enforces it at create admission, where it exists so that
/// the `SessionCreated` reply (the same fields again, plus the id and the
/// frame wrapper) can never outgrow the frame limit and leave a created
/// session its caller was told failed, and so that the stored fingerprint
/// copy stays bounded. The helm checks the same sum before it starts a
/// billed sandbox or container, or shows an agent's approval card, for a
/// create that host's supervisor would refuse anyway. Both count through
/// [`CreateFields`], so the two cannot drift apart (R-D11RG).
pub const CREATE_FIELD_CAP: usize = 64 * 1024;

/// Whether `launch` carries the YOLO permission the supervisor's schema 39
/// writes in place of an omitted agent permission: an explicit YOLO equal to
/// the harness's own stored default. Such a launch spells `"yolo"` where it
/// used to spell `null` (R-DC0AK), which [`create_launch_field_bytes`] does not charge.
pub fn has_legacy_yolo_stamp(launch: &SessionLaunch) -> bool {
    launch.agent_selection().is_some_and(|selection| {
        selection.permissions == Some(crate::LaunchPermission::Yolo)
            && selection.harness.stored_permission(None) == selection.permissions
    })
}

/// The bytes `launch` counts toward [`CREATE_FIELD_CAP`]: its JSON size
/// ([`SessionLaunch::field_bytes`]), less the fixed two bytes a schema 39
/// classification adds (R-DC0AK). A saved command that fit before that
/// migration still fits after it; the overhead is nothing the caller sized.
pub fn create_launch_field_bytes(launch: &SessionLaunch) -> usize {
    const CLASSIFICATION_BYTES: usize = r#""yolo""#.len() - "null".len();
    launch.field_bytes() - usize::from(has_legacy_yolo_stamp(launch)) * CLASSIFICATION_BYTES
}

/// Every caller-supplied field of one create that counts toward
/// [`CREATE_FIELD_CAP`], plus the launch whose resume command
/// [`SessionLaunch::check_command_length`] bounds.
///
/// The supervisor fills it from the create it was sent. The helm fills it
/// before a new environment exists, when the checkout's resolved fields are
/// not known yet, so it passes a lower bound for `checkout_bytes`: a create
/// the helm refuses would be refused by the supervisor too, never the other
/// way round (R-D11RG).
#[derive(Debug, Clone, Copy)]
pub struct CreateFields<'a> {
    /// The working directory as sent (empty for a fresh managed checkout,
    /// whose directory travels in the checkout fields).
    pub cwd: &'a str,
    /// The launch as the create stores it, counted through
    /// [`create_launch_field_bytes`]; its resume command's length is checked
    /// too.
    pub launch: &'a SessionLaunch,
    /// A named conversation start, counted at its JSON size.
    pub named_start: Option<&'a crate::NamedConversationStart>,
    /// The initial prompt, counted at its UTF-8 length.
    pub prompt: Option<&'a str>,
    /// The serialized size of the resolved managed-checkout fields; zero
    /// without a managed checkout.
    pub checkout_bytes: usize,
    /// The session title the create sends. The helm, which fills this before
    /// a launch's naming policy runs, passes the requested title (or the
    /// managed checkout's), which the policy can only lengthen.
    pub title: Option<&'a str>,
}

impl CreateFields<'_> {
    /// The combined size R-34SJ0 bounds. A named start counts at its JSON
    /// size, the form it travels and is stored in.
    pub fn bytes(&self) -> usize {
        self.cwd.len()
            + create_launch_field_bytes(self.launch)
            + self.named_start.map_or(0, |named| {
                serde_json::to_vec(named)
                    .expect("named start serializes")
                    .len()
            })
            + self.prompt.map_or(0, str::len)
            + self.checkout_bytes
            + self.title.map_or(0, str::len)
    }

    /// Refuse a create over [`CREATE_FIELD_CAP`], or whose resume command is
    /// too long for [`SessionLaunch::check_command_length`]. The element count
    /// is bounded apart from the bytes: ten thousand EMPTY elements cost
    /// almost nothing and are still nothing a resume command could
    /// legitimately be. The message names only fields and sizes, never their
    /// text.
    pub fn check(&self) -> Result<(), String> {
        let bytes = self.bytes();
        if bytes > CREATE_FIELD_CAP {
            return Err(format!(
                "The folder, launch settings, title, initial prompt, and managed checkout fields \
                 together are {bytes} bytes, exceeding the {CREATE_FIELD_CAP}-byte limit"
            ));
        }
        match self.launch.resume_argv() {
            Ok(Some(resume)) => self.launch.check_command_length("resume command", &resume),
            // A command that does not split is `validate_new`'s to refuse.
            Ok(None) | Err(_) => Ok(()),
        }
    }
}

/// A resume command with a user-entered conversation selector in its
/// [`CONVERSATION_PLACEHOLDER`] slots: the argv a named conversation start
/// runs.
///
/// `template` is the launch's resume command as [`SessionLaunch::resume_argv`]
/// gives it, or `None` when the launch has none. The selector is checked first
/// ([`validate_selector_for_any_agent`](crate::conversation::validate_selector_for_any_agent)),
/// so a selector that could read as an option or a placeholder is refused
/// whatever the launch; a missing resume command is refused after that. The
/// agent is not known here, so an ID over its own limit passes: the caller
/// applies the agent's exact rule first, with
/// [`validate_launch_conversation`](crate::conversation::validate_launch_conversation).
///
/// An entered id or session file is only a launch argument: unlike a captured
/// conversation, it carries no reporting provenance, so nothing here parses it
/// as a vendor locator or checks that it exists. The helm composes a named
/// start with it; the supervisor's `IntegrationSnapshot::filled_named_resume_argv`
/// wraps it, so both name the same argv for the same launch.
pub fn fill_named_resume_argv(
    template: Option<&[String]>,
    value: &str,
) -> Result<Vec<String>, String> {
    crate::conversation::validate_selector_for_any_agent(value)?;
    let mut argv = template
        .ok_or_else(|| "this agent launch has no resume command".to_string())?
        .to_vec();
    fill_slots(&mut argv, CONVERSATION_PLACEHOLDER, value);
    Ok(argv)
}

/// Replace every argv element equal to `placeholder` with `value`, in
/// place, leaving `argv[0]` alone. The shared body of every whole-element
/// placeholder substitution ([`CONVERSATION_PLACEHOLDER`] for a resume,
/// [`CWD_PLACEHOLDER`] at spawn), so the whole-element rule has exactly one
/// implementation for any of them to drift away from. It lives beside the
/// placeholders because the helm fills named starts with it and the
/// supervisor fills everything else.
///
/// Skipping slot 0 here is a backstop, not the rule: every boundary that
/// accepts an unfilled vector already refuses a placeholder in the program
/// slot (the supervisor's `ensure_no_cwd_program`, and the `{conversation}`
/// check in its `ensure_resume_template`), so this function should never
/// actually see one there in practice. If a vector somehow arrives with one
/// anyway — a build with looser validation wrote the row and a decode check
/// was bypassed — skipping it means the eventual exec fails loudly on a
/// program literally named `{cwd}` or `{conversation}`, rather than quietly
/// running a directory or a UUID.
pub fn fill_slots(argv: &mut [String], placeholder: &str, value: &str) {
    for element in argv.iter_mut().skip(1) {
        if element == placeholder {
            *element = value.to_string();
        }
    }
}

/// One stored argv as a shell command line: the first `prefix_words` words are a wrapper prefix already in its own
/// shell spelling (quotes and escapes kept), joined as written; the rest are literal argv, quoted, with Farhelm's
/// internal [`FARHELM_ARGS_PLACEHOLDER`] left out. The literal suffix quotes braces, `!` and `^` because the plain
/// shell-word formatter leaves those bare; a reserved placeholder ([`is_reserved_placeholder`]) is a marker Farhelm
/// substitutes rather than a literal word, so it stays bare as the user wrote it. Malformed peer data can record a
/// prefix longer than the vector; the split stays bounded rather than trusting it.
fn display_argv(argv: &[String], prefix_words: usize) -> String {
    let (prefix, suffix) = argv.split_at(prefix_words.min(argv.len()));
    let suffix = suffix
        .iter()
        .filter(|element| element.as_str() != FARHELM_ARGS_PLACEHOLDER)
        .map(|element| {
            if element.contains(['{', '}', '!', '^']) && !is_reserved_placeholder(element) {
                Cow::Owned(crate::text::shell_quote(element))
            } else {
                shell_words::quote(element)
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    [prefix.join(" "), suffix]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Shell-split one command field, naming it in the refusal.
fn split(field: &str, text: &str) -> Result<Vec<String>, String> {
    shell_words::split(text).map_err(|error| format!("{field}: {error}"))
}

/// The argv rules every launch shares: a program that names something, and
/// no placeholder standing as the program.
fn check_argv(field: &str, argv: &[String]) -> Result<(), String> {
    let Some(program) = argv.first() else {
        return Err(format!("{field} is empty"));
    };
    if program.is_empty() {
        return Err(format!("{field} names no program"));
    }
    for placeholder in [
        CWD_PLACEHOLDER,
        CONVERSATION_PLACEHOLDER,
        FARHELM_ARGS_PLACEHOLDER,
    ] {
        if program == placeholder {
            return Err(format!(
                "{field}: {placeholder} cannot be the program; it belongs in an argument slot"
            ));
        }
    }
    Ok(())
}

/// Require `placeholder` as a whole argument exactly once.
fn require_exactly_once(field: &str, argv: &[String], placeholder: &str) -> Result<(), String> {
    match argv
        .iter()
        .filter(|element| element.as_str() == placeholder)
        .count()
    {
        1 => Ok(()),
        0 => Err(format!(
            "{field} must contain {placeholder} as a whole argument"
        )),
        _ => Err(format!("{field} must contain {placeholder} only once")),
    }
}

/// Refuse `placeholder` anywhere as a whole argument.
fn refuse_present(field: &str, argv: &[String], placeholder: &str) -> Result<(), String> {
    if argv.iter().any(|element| element == placeholder) {
        return Err(format!("{field} must not contain {placeholder}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LaunchPermission, LaunchSelection};

    fn command(command: &str, agent: Option<LaunchHarness>, resume: Option<&str>) -> SessionLaunch {
        SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: command.to_string(),
            yolo: false,
            agent,
            resume: resume.map(str::to_string),
        })
    }

    /// Old reservations must still match their launches when replayed. Even identical
    /// commands and integration kinds cannot make one Grok choice stand for the other.
    /// Only the unified choice can start again and report its ID before its records.
    #[test]
    fn the_stored_grok_choice_survives_on_both_launch_kinds() {
        for (word, old) in [("grok", true), ("grok-build", false)] {
            let agent = serde_json::json!({
                "kind": "agent",
                "selection": {"harness": word, "model": null, "effort": null, "permissions": "guarded"},
                "start": ["grok", "--no-leader", "--permission-mode", "auto", "{farhelm_args}"],
                "resume": ["grok", "--no-leader", "--permission-mode", "auto", "--resume", "{conversation}", "{farhelm_args}"],
            });
            let command = serde_json::json!({
                "kind": "command", "agent": word, "command": "run {farhelm_args}",
                "yolo": false, "resume": "run --resume {conversation} {farhelm_args}",
            });
            for json in [agent, command] {
                let launch: SessionLaunch = serde_json::from_value(json.clone()).unwrap();
                assert_eq!(launch.agent_kind(), AgentKind::Grok);
                assert_eq!(launch.is_old_grok(), old);
                assert_eq!(launch.is_grok_build(), !old);
                assert_eq!(launch.yolo(), Some(false));
                assert!(launch.has_resume());
                assert_eq!(launch.require_start_supported().is_err(), old);
                assert_eq!(
                    launch.restart_compatibility_refusal(),
                    old.then_some(crate::OLD_GROK_RESTART_UNAVAILABLE)
                );
                assert_eq!(launch.reports_before_records(), !old);
                assert_eq!(
                    launch.integration_display_name(),
                    Some(if old { "Grok (old)" } else { "Grok Build 2.x" })
                );
                launch.validate_new().unwrap();
                assert_eq!(serde_json::to_value(launch).unwrap(), json);
            }
        }
        let legacy = SessionLaunch::Legacy {
            invocation: "run".into(),
            agent_kind: AgentKind::Grok,
            resume_template: None,
        };
        assert!(legacy.is_old_grok());
        assert!(!legacy.is_grok_build());
        assert_eq!(legacy.integration_display_name(), Some("Grok (old)"));
        assert_eq!(
            legacy.require_start_supported(),
            LaunchHarness::Grok.require_offered()
        );
        assert_eq!(
            legacy.restart_compatibility_refusal(),
            Some("Restart unavailable. This session has no stored resume command.")
        );
        assert!(!legacy.reports_before_records());
        let plain = SessionLaunch::plain_command("grok");
        assert!(!plain.is_old_grok());
        assert!(!plain.is_grok_build());
        assert_eq!(plain.require_start_supported(), Ok(()));
        assert_eq!(plain.restart_compatibility_refusal(), None);
        assert!(!plain.reports_before_records());
    }

    /// A supervisor must still accept either form of Cursor launch from a same-protocol
    /// helm. The omitted agent permission counts as YOLO, while a command keeps the
    /// user's assertion even when its program happens to be the old launcher binary.
    #[test]
    fn resolved_cursor_launches_keep_their_wire_shape_and_permissions() {
        let agent = serde_json::json!({
            "kind": "agent",
            "selection": {"harness": "cursor", "model": "auto", "effort": null, "permissions": null},
            "start": ["cursor-agent", "--model", "auto", "{farhelm_args}"],
            "resume": null,
        });
        let command = serde_json::json!({
            "kind": "command", "agent": "cursor", "command": "cursor-agent {farhelm_args}",
            "yolo": false, "resume": null,
        });
        for (json, yolo) in [(agent, true), (command, false)] {
            let launch: SessionLaunch = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(launch.agent_type(), Some(LaunchHarness::Cursor));
            assert_eq!(launch.require_start_supported(), Ok(()));
            assert_eq!(launch.agent_kind(), AgentKind::Generic);
            assert!(!launch.has_resume());
            assert!(!launch.is_retired_container());
            assert_eq!(launch.yolo(), Some(yolo));
            launch.validate_new().unwrap();
            if let Some(selection) = launch.agent_selection() {
                for named in [false, true] {
                    launch
                        .validate_initial_prompt(Some("--help"), named)
                        .unwrap();
                }
                assert_eq!(
                    selection
                        .harness
                        .initial_prompt_arguments("--help")
                        .unwrap(),
                    ["--", "--help"]
                );
            }
            assert_eq!(serde_json::to_value(&launch).unwrap(), json);
        }
    }

    /// Spec: the command-launch rules (R-4Y697, R-2XND9), as one table —
    /// `{farhelm_args}` exactly once iff an agent type is declared,
    /// `{conversation}` refused in the start command, a resume command only
    /// with a declared type and then with `{conversation}` and
    /// `{farhelm_args}` exactly once each.
    ///
    /// Why: these are the rules a user meets in the launcher and the agent
    /// CLI, and both sides (helm before sending, supervisor before storing)
    /// call this one function; a rule that drifted here would be refused in
    /// one place and accepted in the other.
    #[test]
    fn command_launch_rules_hold() {
        let ok = [
            command("sh -c 'sleep 1'", None, None),
            command("claude {farhelm_args}", Some(LaunchHarness::Claude), None),
            command(
                "wrapper run {cwd} claude {farhelm_args}",
                Some(LaunchHarness::Claude),
                Some("claude {farhelm_args} --resume {conversation}"),
            ),
        ];
        for launch in ok {
            assert_eq!(launch.validate_new(), Ok(()), "{launch:?}");
        }
        let refused = [
            (
                command("bash {farhelm_args}", Some(LaunchHarness::Bash), None),
                "as a shell session",
            ),
            (command("", None, None), "command is empty"),
            (command("'unterminated", None, None), "command:"),
            (command("{cwd} x", None, None), "cannot be the program"),
            (
                command("claude {farhelm_args}", None, None),
                "needs a declared agent type",
            ),
            (
                command("claude", Some(LaunchHarness::Claude), None),
                "{farhelm_args} as a whole",
            ),
            (
                command(
                    "claude {farhelm_args} {farhelm_args}",
                    Some(LaunchHarness::Claude),
                    None,
                ),
                "only once",
            ),
            (
                command(
                    "claude {farhelm_args} {conversation}",
                    Some(LaunchHarness::Claude),
                    None,
                ),
                "must not contain {conversation}",
            ),
            (
                command("sh", None, Some("sh {conversation}")),
                "Resume needs a declared",
            ),
            (
                command(
                    "claude {farhelm_args}",
                    Some(LaunchHarness::Claude),
                    Some("claude --resume {conversation}"),
                ),
                "resume command must contain {farhelm_args}",
            ),
            (
                command(
                    "claude {farhelm_args}",
                    Some(LaunchHarness::Claude),
                    Some("claude {farhelm_args}"),
                ),
                "resume command must contain {conversation}",
            ),
        ];
        for (launch, expected) in refused {
            let error = launch.validate_new().expect_err("refused");
            assert!(error.contains(expected), "{launch:?}: {error}");
        }
    }

    /// Spec: a legacy launch is never accepted for a new session, and an
    /// agent launch's composed commands are held to the same placeholder
    /// counts.
    ///
    /// Why: legacy sessions only arrive by migration (R-XAK2B), so a create
    /// carrying one is a bug or a forged request; an agent launch missing
    /// its `{farhelm_args}` would silently launch without its hook.
    #[test]
    fn legacy_is_refused_and_agent_commands_are_checked() {
        let legacy = SessionLaunch::Legacy {
            invocation: "claude".into(),
            agent_kind: AgentKind::Claude,
            resume_template: None,
        };
        assert!(
            legacy
                .validate_new()
                .unwrap_err()
                .contains("before launch kinds")
        );
        let selection = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let agent = |start: &[&str], resume: Option<&[&str]>| SessionLaunch::Agent {
            custom_reporting: None,
            selection: selection.clone(),
            start: start.iter().map(|s| s.to_string()).collect(),
            resume: resume.map(|r| r.iter().map(|s| s.to_string()).collect()),
        };
        assert_eq!(
            agent(
                &["claude", "{farhelm_args}"],
                Some(&["claude", "--resume", "{conversation}", "{farhelm_args}"])
            )
            .validate_new(),
            Ok(())
        );
        assert_eq!(
            agent(&["claude"], None).validate_new(),
            Err(
                "the agent launch's start command must contain {farhelm_args} as a whole argument"
                    .to_string()
            )
        );
        assert_eq!(
            agent(
                &["claude", "{farhelm_args}"],
                Some(&["claude", "{farhelm_args}"])
            )
            .validate_new(),
            Err(
                "the agent launch's resume command must contain {conversation} as a whole argument"
                    .to_string()
            )
        );
    }

    /// Spec: the YOLO verdict comes from the launch itself — an agent
    /// launch's effective permission, a command launch's assertion, none for
    /// a legacy session — and the integration kind from the agent type.
    ///
    /// Why: R-Z3TQ4 forbids reading a command line to second-guess the
    /// assertion, and the guard, the sidebar mark and the confirmation
    /// reason must all agree; they all read these two methods.
    #[test]
    fn yolo_and_kind_come_from_the_launch() {
        let yolo_agent = SessionLaunch::Agent {
            custom_reporting: None,
            selection: LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: LaunchHarness::Claude,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Yolo),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: vec!["claude".into(), "{farhelm_args}".into()],
            resume: None,
        };
        assert_eq!(yolo_agent.yolo(), Some(true));
        assert_eq!(yolo_agent.agent_kind(), AgentKind::Claude);
        let asserted = SessionLaunch::plain_command("claude --dangerously-skip-permissions");
        assert_eq!(asserted.yolo(), Some(false), "the assertion is believed");
        assert_eq!(asserted.agent_kind(), AgentKind::Generic);
        let legacy = SessionLaunch::Legacy {
            invocation: "codex".into(),
            agent_kind: AgentKind::Codex,
            resume_template: None,
        };
        assert_eq!(legacy.yolo(), None);
        assert_eq!(legacy.agent_kind(), AgentKind::Codex);
    }

    /// Spec: a launch is retired exactly when it is an agent launch whose
    /// selection names the old container, decoded from the stored form the
    /// old model wrote (its legacy `image_file` included); the same agent
    /// launch without the choice, a command launch and a legacy launch are
    /// not.
    ///
    /// Why: R-6BR2C leaves such sessions Delete only, and the GUI withdraws
    /// every other action and the terminal on this one answer. Calling an
    /// ordinary session retired would strand it with Delete alone; missing a
    /// retired one would offer actions the helm refuses and open a terminal
    /// nothing serves.
    #[test]
    fn only_a_stored_container_choice_marks_a_launch_retired() {
        let retired: SessionLaunch = serde_json::from_value(serde_json::json!({
            "kind": "agent",
            "selection": {"harness": "codex", "model": null, "effort": null, "permissions": null,
                "container": {"engine": "podman", "image_file": "old.tar", "api_proxy_port": 42000}},
            "start": ["codex", "{farhelm_args}"],
            "resume": null,
        }))
        .unwrap();
        assert!(retired.is_retired_container());
        let SessionLaunch::Agent {
            mut selection,
            start,
            resume,
            custom_reporting,
        } = retired
        else {
            panic!("premise: an agent launch");
        };
        selection.container = None;
        let ordinary = SessionLaunch::Agent {
            custom_reporting,
            selection,
            start,
            resume,
        };
        assert!(!ordinary.is_retired_container());
        assert!(!SessionLaunch::plain_command("codex").is_retired_container());
        let legacy = SessionLaunch::Legacy {
            invocation: "codex".into(),
            agent_kind: AgentKind::Codex,
            resume_template: None,
        };
        assert!(!legacy.is_retired_container());
    }

    /// Spec: a structured row from before launch kinds becomes an agent
    /// launch with `{farhelm_args}` appended to its stored start and resume
    /// commands; an unstructured row, or a structured one that would not
    /// make a valid agent launch, stays legacy with its fields untouched.
    ///
    /// Why: R-H7DBX promises upgraded structured sessions keep resuming
    /// and launching as before. The previous release appended Farhelm's
    /// arguments after the stored commands, so appending the placeholder
    /// reproduces the old argv; a guess at "repairing" an odd row would
    /// launch something the session never ran.
    #[test]
    fn pre_launch_kind_rows_convert_by_shape() {
        let selection = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let template = vec![
            "claude".to_string(),
            "--resume".to_string(),
            CONVERSATION_PLACEHOLDER.to_string(),
        ];
        assert_eq!(
            SessionLaunch::from_pre_launch_kinds(
                "claude --model 'a b'",
                AgentKind::Claude,
                Some(template.clone()),
                Some(selection.clone()),
            ),
            SessionLaunch::Agent {
                custom_reporting: None,
                selection: selection.clone(),
                start: vec![
                    "claude".into(),
                    "--model".into(),
                    "a b".into(),
                    FARHELM_ARGS_PLACEHOLDER.into()
                ],
                resume: Some(vec![
                    "claude".into(),
                    "--resume".into(),
                    CONVERSATION_PLACEHOLDER.into(),
                    FARHELM_ARGS_PLACEHOLDER.into()
                ]),
            }
        );
        let legacy =
            |invocation: &str, kind, template: Option<Vec<String>>| SessionLaunch::Legacy {
                invocation: invocation.to_string(),
                agent_kind: kind,
                resume_template: template,
            };
        // No selection: a typed or profile command stays legacy.
        assert_eq!(
            SessionLaunch::from_pre_launch_kinds(
                "claude",
                AgentKind::Claude,
                Some(template.clone()),
                None
            ),
            legacy("claude", AgentKind::Claude, Some(template.clone()))
        );
        // A selection disagreeing with the row's kind.
        assert_eq!(
            SessionLaunch::from_pre_launch_kinds(
                "claude",
                AgentKind::Codex,
                None,
                Some(selection.clone())
            ),
            legacy("claude", AgentKind::Codex, None)
        );
        // A stored resume command without its conversation slot.
        let broken = vec!["claude".to_string()];
        assert_eq!(
            SessionLaunch::from_pre_launch_kinds(
                "claude",
                AgentKind::Claude,
                Some(broken.clone()),
                Some(selection)
            ),
            legacy("claude", AgentKind::Claude, Some(broken))
        );
        // Muse originally stored Generic. Its historical mapping must still
        // validate so conversion retains its saved choices without inventing
        // a resume command; the converted launch derives today's Muse kind.
        let muse = selection_for_muse();
        let converted = SessionLaunch::from_pre_launch_kinds(
            "muse --yolo",
            AgentKind::Generic,
            None,
            Some(muse.clone()),
        );
        assert_eq!(
            converted,
            SessionLaunch::Agent {
                custom_reporting: None,
                selection: muse,
                start: vec![
                    "muse".into(),
                    "--yolo".into(),
                    FARHELM_ARGS_PLACEHOLDER.into()
                ],
                resume: None,
            }
        );
        assert_eq!(converted.agent_kind(), AgentKind::Muse);
    }

    /// Spec: a named start fills every whole-element `{conversation}` slot of
    /// the resume command with the entered selector, leaves the program slot
    /// and embedded text alone, refuses a selector that could act as an option
    /// or a placeholder before it looks at the template, and refuses a launch
    /// with no resume command.
    ///
    /// Why: the helm composes named starts with this function and the
    /// supervisor's integration snapshot wraps it, so the two crates fill a
    /// selector identically only while this one implementation holds; the
    /// refusal order is what a caller sees for a bad selector on a launch
    /// that also lacks a resume command.
    #[test]
    fn a_named_selector_fills_whole_conversation_slots_only() {
        let template: Vec<String> = [
            CONVERSATION_PLACEHOLDER,
            "--resume",
            CONVERSATION_PLACEHOLDER,
            "x{conversation}",
            FARHELM_ARGS_PLACEHOLDER,
        ]
        .map(String::from)
        .into();
        assert_eq!(
            fill_named_resume_argv(Some(&template), "saved-id"),
            Ok([
                CONVERSATION_PLACEHOLDER,
                "--resume",
                "saved-id",
                "x{conversation}",
                FARHELM_ARGS_PLACEHOLDER,
            ]
            .map(String::from)
            .into())
        );
        for refused in ["--flag", CWD_PLACEHOLDER, "two words"] {
            let reason = fill_named_resume_argv(Some(&template), refused).unwrap_err();
            assert!(reason.starts_with("conversation ID"), "{refused}: {reason}");
            let reason = fill_named_resume_argv(None, refused).unwrap_err();
            assert!(reason.starts_with("conversation ID"), "{refused}: {reason}");
        }
        assert_eq!(
            fill_named_resume_argv(None, "saved-id"),
            Err("this agent launch has no resume command".to_string())
        );
    }

    /// Muse's integration identity comes from the stored harness or declared
    /// type. Giving the harness a distinct kind must not synthesize a missing
    /// resume command on an existing structured launch.
    #[test]
    fn muse_launches_derive_their_kind_without_backfilling_resume() {
        let launch = SessionLaunch::Agent {
            custom_reporting: None,
            selection: selection_for_muse(),
            start: vec!["muse".into(), FARHELM_ARGS_PLACEHOLDER.into()],
            resume: None,
        };
        assert_eq!(launch.agent_kind(), AgentKind::Muse);
        assert!(!launch.has_resume());
        let command = SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: "wrapper muse {farhelm_args}".into(),
            yolo: false,
            agent: Some(LaunchHarness::Muse),
            resume: None,
        });
        assert_eq!(command.agent_kind(), AgentKind::Muse);
        assert!(!command.has_resume());
    }

    /// A wrapper of up to 256 words passes every editor (R-NQHRB), so a create must not refuse it over the 64-word
    /// limit on the resume command after it. Specified, for a create's shared check: a launch with 100 wrapper words
    /// passes with exactly 64 other words; 65 are refused with and without a wrapper, naming that count and not the
    /// wrapper's; and a prefix the resume command does not start with excuses nothing.
    #[test]
    fn wrapper_words_do_not_count_toward_the_resume_commands_length() {
        let words = |count: usize| vec!["word".to_string(); count];
        let check = |declared: Option<Vec<String>>, resume: Vec<String>| {
            let launch = SessionLaunch::Agent {
                custom_reporting: None,
                selection: LaunchSelection {
                    wrapper_prefix: declared,
                    ..selection_for_muse()
                },
                start: vec!["muse".into(), FARHELM_ARGS_PLACEHOLDER.into()],
                resume: Some(resume),
            };
            CreateFields {
                cwd: "/",
                launch: &launch,
                named_start: None,
                prompt: None,
                checkout_bytes: 0,
                title: None,
            }
            .check()
        };
        let cap = crate::RESUME_TEMPLATE_ELEMENT_CAP;
        let wrapper = vec!["wrap".to_string(); 100];
        let wrapped = |others| [wrapper.clone(), words(others)].concat();
        assert_eq!(check(Some(wrapper.clone()), wrapped(cap)), Ok(()));
        assert_eq!(check(None, words(cap)), Ok(()));
        assert_eq!(
            check(Some(wrapper.clone()), wrapped(cap + 1)).unwrap_err(),
            "resume command has 65 words excluding its wrapper, exceeding the 64-word limit"
        );
        assert_eq!(
            check(None, words(cap + 1)).unwrap_err(),
            "resume command has 65 words, exceeding the 64-word limit"
        );
        assert_eq!(
            check(Some(wrapper.clone()), words(cap + 1)).unwrap_err(),
            "resume command has 65 words, exceeding the 64-word limit"
        );
    }

    /// Spec: a launch's resume command is displayed the way its start command is: an agent launch's wrapper prefix
    /// keeps its own shell spelling while the composed words after it are quoted and the internal placeholder is left
    /// out, a command launch shows the user's text, a legacy template joins its words, and a launch without a resume
    /// command has none.
    ///
    /// Why: approval cards show what a later plain Restart runs without another YOLO check. The prefix carries the
    /// user's Bash spelling, and quoting a composed brace expression keeps it one literal argument, while Farhelm's
    /// own placeholders stay bare markers (a quoted one reads as a literal word the user typed).
    #[test]
    fn resume_commands_display_like_start_commands() {
        let prefix = vec!["with-endpoint".to_string(), "\"${PROFILE}\"".to_string()];
        let agent = SessionLaunch::Agent {
            custom_reporting: None,
            selection: LaunchSelection {
                wrapper_prefix: Some(prefix.clone()),
                ..selection_for_muse()
            },
            start: [
                prefix.clone(),
                vec![
                    "muse".into(),
                    "flag{".into(),
                    CODEX_TRUSTED_CWD_PLACEHOLDER.into(),
                    FARHELM_ARGS_PLACEHOLDER.into(),
                ],
            ]
            .concat(),
            resume: Some(
                [
                    prefix,
                    vec![
                        "muse".into(),
                        "--resume".into(),
                        "two words".into(),
                        "x{a,b}".into(),
                        "right}".into(),
                        "bang!".into(),
                        "caret^".into(),
                        CONVERSATION_PLACEHOLDER.into(),
                        FARHELM_ARGS_PLACEHOLDER.into(),
                    ],
                ]
                .concat(),
            ),
        };
        assert_eq!(
            agent.display_command(),
            "with-endpoint \"${PROFILE}\" muse 'flag{' {codex:trusted-cwd}"
        );
        assert_eq!(
            agent.display_resume().as_deref(),
            Some(
                "with-endpoint \"${PROFILE}\" muse --resume 'two words' 'x{a,b}' 'right}' 'bang!' 'caret^' {conversation}"
            )
        );
        let command = command(
            "agent {farhelm_args}",
            Some(LaunchHarness::Claude),
            Some("agent --resume {conversation} {farhelm_args}"),
        );
        assert_eq!(
            command.display_resume().as_deref(),
            Some("agent --resume {conversation} {farhelm_args}")
        );
        let legacy = SessionLaunch::Legacy {
            invocation: "agent --start".into(),
            agent_kind: crate::AgentKind::Generic,
            resume_template: Some(vec!["agent".into(), "--resume".into()]),
        };
        assert_eq!(legacy.display_resume().as_deref(), Some("agent --resume"));
        let without = SessionLaunch::Agent {
            custom_reporting: None,
            selection: selection_for_muse(),
            start: vec!["muse".into()],
            resume: None,
        };
        assert_eq!(without.display_resume(), None);
    }

    /// A Muse selection with every choice at its default.
    fn selection_for_muse() -> LaunchSelection {
        LaunchSelection {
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
        }
    }

    /// Spec: a stored or transmitted launch names its kind in a `kind` tag,
    /// a command launch's fields sit beside the tag, and an unknown field is
    /// refused in every kind, including inside a command launch and an
    /// agent's launch request.
    ///
    /// Why: the value is stored in the supervisor's database and the helm's
    /// cache, so its JSON is a format; a misspelled field silently dropped
    /// (say `yolo` sent as `YOLO`) would otherwise decode as a refusal-free
    /// launch missing the user's assertion.
    #[test]
    fn launch_json_is_tagged_and_strict() {
        let command = SessionLaunch::plain_command("sh");
        let json = serde_json::to_value(&command).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "kind": "command",
                "command": "sh",
                "yolo": false,
                "agent": null,
                "resume": null,
            })
        );
        assert_eq!(
            serde_json::from_value::<SessionLaunch>(json).unwrap(),
            command
        );
        // The assertion has no default: a command without `yolo` must fail
        // to decode rather than read as "not YOLO", the unsafe direction.
        let mut unasserted = serde_json::to_value(&command).unwrap();
        unasserted.as_object_mut().unwrap().remove("yolo");
        assert!(serde_json::from_value::<SessionLaunch>(unasserted.clone()).is_err());
        assert!(serde_json::from_value::<LaunchRequest>(unasserted).is_err());
        let mut extra = serde_json::to_value(&command).unwrap();
        extra["YOLO"] = serde_json::json!(true);
        assert!(serde_json::from_value::<SessionLaunch>(extra.clone()).is_err());
        assert!(serde_json::from_value::<LaunchRequest>(extra).is_err());
        let request = serde_json::json!({
            "kind": "agent",
            "selection": {"harness": "codex", "model": null, "effort": null, "permissions": null},
        });
        assert!(matches!(
            serde_json::from_value::<LaunchRequest>(request.clone()).unwrap(),
            LaunchRequest::Agent { .. }
        ));
        let mut smuggled = request;
        smuggled["start"] = serde_json::json!(["sh"]);
        assert!(
            serde_json::from_value::<LaunchRequest>(smuggled).is_err(),
            "an agent's request never carries composed commands"
        );
    }

    /// An Antigravity (Farhelm) agent launch as the helm composes it: `agy acp`, YOLO adding
    /// `--dangerously-skip-permissions`, no markers and no resume command.
    fn direct_launch(start: &[&str], resume: Option<&[&str]>) -> SessionLaunch {
        SessionLaunch::Agent {
            selection: LaunchSelection {
                harness: LaunchHarness::AntigravityAcp,
                permissions: Some(LaunchPermission::Yolo),
                ..selection_for_muse()
            },
            start: start.iter().map(|word| word.to_string()).collect(),
            resume: resume.map(|resume| resume.iter().map(|word| word.to_string()).collect()),
            custom_reporting: None,
        }
    }

    /// Spec: a directly integrated agent's launch carries no `{farhelm_args}`, no
    /// `{conversation}` and no resume command, and still counts as resumable, because it
    /// resumes through its protocol (direct-agents; R-AB6EZ stays for PTY agents).
    ///
    /// Why: the ordinary agent-launch shape requires `{farhelm_args}` and a CLI resume
    /// command for Restart. Without this exemption every Antigravity (Farhelm) launch would be
    /// refused at create, or `Restart with` would refuse it for lacking a resume command;
    /// with a looser one, a PTY agent's launch could lose its hook marker unnoticed.
    #[test]
    fn direct_agent_launches_resume_over_their_protocol() {
        let launch = direct_launch(&["agy", "acp", "--dangerously-skip-permissions"], None);
        assert_eq!(launch.validate_new(), Ok(()));
        assert!(launch.resumable_without_cli_template());
        assert!(launch.has_resume());
        assert_eq!(launch.resume_argv(), Ok(None));

        for (start, resume, refusal) in [
            (
                &["agy", "acp", "{farhelm_args}"][..],
                None,
                "must not contain {farhelm_args}",
            ),
            (
                &["agy", "acp", "{conversation}"][..],
                None,
                "must not contain {conversation}",
            ),
            (
                &["agy", "acp"][..],
                Some(&["agy", "acp", "{conversation}"][..]),
                "takes no resume command",
            ),
        ] {
            let error = direct_launch(start, resume).validate_new().unwrap_err();
            assert!(error.contains(refusal), "{error}");
        }

        // A PTY agent's launch is untouched: no protocol resume, and a missing
        // `{farhelm_args}` is still refused.
        let pty = SessionLaunch::Agent {
            selection: LaunchSelection {
                harness: LaunchHarness::Antigravity,
                ..selection_for_muse()
            },
            start: vec!["agy".into()],
            resume: None,
            custom_reporting: None,
        };
        assert!(!pty.resumable_without_cli_template());
        assert!(!pty.has_resume());
        assert!(pty.validate_new().is_err());
    }

    /// An existing custom agent keeps its ID when that word becomes a built-in.
    /// Both launch forms must still validate on reload. A malformed ID fails
    /// both checks. A single unreadable row would fail the whole session load,
    /// so only new registrations are subject to the reservation.
    #[test]
    fn a_stored_custom_launch_keeps_an_id_a_later_built_in_reserved() {
        let agent = |id: &str| SessionLaunch::Agent {
            selection: LaunchSelection {
                harness: LaunchHarness::Custom,
                custom_agent: Some(id.into()),
                permissions: Some(LaunchPermission::Yolo),
                ..selection_for_muse()
            },
            start: vec!["acme-code".into(), FARHELM_ARGS_PLACEHOLDER.into()],
            resume: None,
            custom_reporting: Some(false),
        };
        let command = |id: &str| CommandLaunch {
            custom_agent: Some(id.into()),
            command: format!("acme-code {FARHELM_ARGS_PLACEHOLDER}"),
            yolo: true,
            agent: Some(LaunchHarness::Custom),
            resume: None,
        };
        for reserved in ["antigravity-acp", "codex-direct", "grok-build"] {
            assert!(
                crate::custom_agents::validate_id(reserved).is_err(),
                "premise: the word is reserved for catalog writes"
            );
            assert_eq!(agent(reserved).validate_new(), Ok(()));
            assert_eq!(command(reserved).validate_stored(), Ok(()));
            for launch in [agent(reserved), SessionLaunch::Command(command(reserved))] {
                assert_eq!(launch.agent_kind(), AgentKind::Custom);
                assert!(!launch.is_grok_build());
                assert!(!launch.is_old_grok());
            }
        }
        assert!(agent("Not-An-Id").validate_new().is_err());
        assert!(command("Not-An-Id").validate_stored().is_err());
    }

    /// The SDK takes settings outside argv. Neither a valid command with
    /// unsupported choices nor a different command with valid choices may
    /// reach the host. Check one disagreement at a time against a valid launch.
    #[test]
    fn claude_checks_the_adapter_command_and_the_choices_it_cannot_show() {
        use crate::launch::LaunchEffort;

        let choice = LaunchSelection {
            harness: LaunchHarness::ClaudeDirect,
            model: Some("claude-opus-5-6".into()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Guarded),
            wrapper_prefix: Some(vec!["wrap".into()]),
            workspace_trust: Some(true),
            ..selection_for_muse()
        };
        let check = |selection| {
            SessionLaunch::Agent {
                selection,
                start: ["wrap", "node", "--", "{claude_adapter}"]
                    .map(String::from)
                    .to_vec(),
                resume: None,
                custom_reporting: None,
            }
            .validate_new()
        };
        check(choice.clone()).unwrap();
        check(LaunchSelection {
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Yolo),
            ..choice.clone()
        })
        .unwrap();
        for invalid in [
            LaunchSelection {
                wrapper_prefix: None,
                ..choice.clone()
            },
            LaunchSelection {
                permissions: None,
                ..choice.clone()
            },
            LaunchSelection {
                permissions: Some(LaunchPermission::Approve),
                ..choice.clone()
            },
            LaunchSelection {
                model: Some("--help".into()),
                ..choice.clone()
            },
            LaunchSelection {
                effort: Some(LaunchEffort::Minimal.into()),
                ..choice.clone()
            },
            LaunchSelection {
                effort: Some(String::from("unknown").into()),
                ..choice
            },
        ] {
            check(invalid).unwrap_err();
        }
    }

    /// Keep the compiled command fixed so the tests isolate admission of the structured choices.
    fn direct_codex_launch(selection: LaunchSelection) -> SessionLaunch {
        SessionLaunch::Agent {
            selection,
            start: vec![
                "codex".into(),
                "--no-daemon".into(),
                "app-server".into(),
                "--listen".into(),
                "stdio://".into(),
            ],
            resume: None,
            custom_reporting: None,
        }
    }

    /// The terminal launch is part of existing create fingerprints. Its exact bytes must keep decoding
    /// as terminal Codex, even though the direct launch borrows its models and folder-trust switch.
    /// The new selector must independently pass both launch and Restart admission.
    #[test]
    fn codex_direct_has_a_separate_launch_identity() {
        let terminal = r#"{"harness":"codex","model":null,"effort":null,"permissions":"guarded"}"#;
        let selection: LaunchSelection = serde_json::from_str(terminal).unwrap();
        assert_eq!(selection.harness.agent_kind(), AgentKind::Codex);
        assert_eq!(selection.guarded_reviewer, None);
        assert_eq!(serde_json::to_string(&selection).unwrap(), terminal);
        assert_eq!(AgentKind::Codex.validate_codex_endpoint(true), Ok(()));

        let direct = LaunchHarness::CodexDirect;
        assert_eq!(direct.require_offered(), Ok(()));
        assert!(LaunchHarness::BUILT_INS.contains(&direct));
        assert!(direct.offers_workspace_trust());
        assert!(direct.guarded_flags().is_empty());
        assert_eq!(direct.agent_kind(), AgentKind::CodexDirect);
        assert_eq!(direct.display_name(), "Codex (Farhelm)");
        assert_eq!(direct.agent_kind().validate_codex_endpoint(false), Ok(()));
        assert!(direct.agent_kind().validate_codex_endpoint(true).is_err());
        let direct_json = terminal.replace("codex", "codex-direct");
        let direct_selection: LaunchSelection = serde_json::from_str(&direct_json).unwrap();
        assert_eq!(direct_selection.harness, direct);
        assert_eq!(
            serde_json::to_string(&direct_selection).unwrap(),
            direct_json
        );
        let launch = direct_codex_launch(direct_selection);
        assert_eq!(launch.validate_new(), Ok(()));
        assert_eq!(launch.require_start_supported(), Ok(()));
        assert_eq!(launch.restart_compatibility_refusal(), None);
    }

    /// A reviewer cannot follow a switch to another agent. A forged selection must fail admission
    /// instead of accepting human review and silently letting Codex decide.
    #[test]
    fn guarded_reviewer_is_specific_to_direct_codex() {
        use crate::GuardedReviewer;
        let mut selection = LaunchSelection {
            harness: LaunchHarness::CodexDirect,
            permissions: Some(LaunchPermission::Guarded),
            ..selection_for_muse()
        };
        let validate =
            |selection: &LaunchSelection| direct_codex_launch(selection.clone()).validate_new();
        for (reviewer, word) in [
            (GuardedReviewer::AutoReview, "auto_review"),
            (GuardedReviewer::User, "user"),
        ] {
            selection.guarded_reviewer = Some(reviewer);
            let json = serde_json::to_value(&selection).unwrap();
            assert_eq!(json["guarded_reviewer"], word);
            assert_eq!(
                serde_json::from_value::<LaunchSelection>(json).unwrap(),
                selection
            );
        }
        selection.guarded_reviewer = Some(GuardedReviewer::User);
        assert!(validate(&selection).unwrap_err().contains("Human review"));
        selection.guarded_reviewer = Some(GuardedReviewer::AutoReview);
        assert_eq!(validate(&selection), Ok(()));
        let (mut terminal, _) = crate::launcher::reconcile_harness_selection(
            selection.clone(),
            None,
            LaunchHarness::Codex,
            &[],
        );
        assert_eq!(terminal.guarded_reviewer, None);
        terminal.guarded_reviewer = selection.guarded_reviewer;
        assert!(terminal.validate_guarded_reviewer().is_err());
        selection.permissions = Some(LaunchPermission::Yolo);
        assert!(validate(&selection).is_err());
        selection.guarded_reviewer = None;
        assert_eq!(validate(&selection), Ok(()));
        selection.permissions = Some(LaunchPermission::Custom);
        selection.permission_flags = Some(vec!["--approve-for-me".into()]);
        assert!(validate(&selection).unwrap_err().contains("custom"));
    }

    /// Spec: a command launch cannot declare a direct integration as its agent type, in the
    /// launcher, the agent CLI and the supervisor alike, because all three call
    /// [`CommandLaunch::validate`].
    ///
    /// Why: a declared agent type promises the type's integration, and a directly
    /// integrated agent's integration is its protocol, which Farhelm cannot speak to an
    /// arbitrary command line.
    #[test]
    fn command_launches_refuse_direct_agents() {
        for harness in [
            LaunchHarness::AntigravityAcp,
            LaunchHarness::CodexDirect,
            LaunchHarness::ClaudeDirect,
        ] {
            let error = command("program {farhelm_args}", Some(harness), None)
                .validate_new()
                .unwrap_err();
            assert!(
                error.contains(&format!(
                    "{} cannot be declared on a command launch",
                    harness.display_name()
                )),
                "{error}"
            );
            assert!(
                error.contains("as an agent launch (the launcher's Agent tab)"),
                "{error}"
            );
        }
    }

    /// Spec: existing launches decode and re-encode to exactly the bytes they were stored
    /// as, so adding protocol resume changed no create fingerprint (R-MD34X, R-W1XCE).
    ///
    /// Why: a create's fingerprint is the launch's JSON. Protocol resume is derived from
    /// the agent kind rather than stored, and this pins that choice: a new serialized field,
    /// even a defaulted one, would change these bytes and make a retried create from the
    /// previous build read as a different request.
    #[test]
    fn existing_launch_json_is_byte_stable() {
        for json in [
            r#"{"kind":"command","command":"claude {farhelm_args}","yolo":true,"agent":"claude","resume":"claude --resume {conversation} {farhelm_args}"}"#,
            r#"{"kind":"agent","selection":{"harness":"codex","model":"gpt-6-astra","effort":"high","permissions":"yolo"},"start":["codex","--yolo","{farhelm_args}"],"resume":["codex","--yolo","resume","{conversation}","{farhelm_args}"]}"#,
            r#"{"kind":"command","command":"sh","yolo":false,"agent":null,"resume":null}"#,
            r#"{"kind":"legacy","invocation":"claude","agent_kind":"claude","resume_template":["claude","--resume","{conversation}"]}"#,
        ] {
            let launch: SessionLaunch = serde_json::from_str(json).unwrap();
            assert_eq!(serde_json::to_string(&launch).unwrap(), json);
            assert!(!launch.resumable_without_cli_template());
        }
    }
}
