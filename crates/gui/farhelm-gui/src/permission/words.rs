//! Farhelm's names and help for permission and effort choices, shared by every surface that shows a launch's choices:
//! the session launcher's controls and footer, a session row's permission shield, a template's summary and fields, and
//! an approval card. One copy, so a mode never reads differently on the row than in the launcher that chose it.
//!
//! Ported from the old app's `launch_composer.rs` at reference commit `24bc0580` (`effort_label`,
//! `permission_display_value`, `permission_tooltip`, `permission_help`). The launcher built these first, in its own
//! words module, and they moved here once three other surfaces read them. The rules about which choices an agent type
//! offers are not here: they are `farhelm_proto`'s, shared with the helm, and this module only names what those rules
//! allow. The launcher's escalation banner keeps its own names (the launcher draft's `permission_name`), which differ
//! in two words, as the old app's did; the launcher's chip order, docs link and agent notes stay in the launcher.

use farhelm_proto::{LaunchEffort, LaunchEffortValue, LaunchHarness, LaunchPermission};

/// An effort's name as the launcher shows it (old `effort_label`); `None` is the model's default. "xhigh" stays lower
/// case, as the agents spell it.
pub(crate) const fn effort_label(effort: Option<LaunchEffort>) -> &'static str {
    match effort {
        Some(LaunchEffort::Off) => "Off",
        Some(LaunchEffort::Minimal) => "Minimal",
        Some(LaunchEffort::Low) => "Low",
        Some(LaunchEffort::Medium) => "Medium",
        Some(LaunchEffort::High) => "High",
        Some(LaunchEffort::Xhigh) => "xhigh",
        Some(LaunchEffort::Max) => "Max",
        Some(LaunchEffort::Ultra) => "Ultra",
        None => "Default",
    }
}

/// Built-in labels retain their established capitalization. A custom effort keeps the supplied spelling.
pub(crate) fn launch_effort_label(effort: Option<&LaunchEffortValue>) -> &str {
    match effort {
        Some(LaunchEffortValue::Custom(value)) => value,
        Some(LaunchEffortValue::Known(value)) => effort_label(Some(*value)),
        None => effort_label(None),
    }
}

/// The default effort's query word is part of the `effort:default` syntax.
pub(crate) const DEFAULT_EFFORT_WORD: &str = "default";

/// Lowercase the displayed effort for searches and the previous-setting marker. The explicit labels are ASCII,
/// including `xhigh`. The default uses its fixed search word.
pub(crate) fn effort_word(effort: Option<LaunchEffort>) -> String {
    match effort {
        Some(_) => effort_label(effort).to_ascii_lowercase(),
        None => DEFAULT_EFFORT_WORD.to_owned(),
    }
}

/// Default means the agent decides the effort. Keep that explanation the same in search, the select and the radio.
pub(crate) const DEFAULT_EFFORT_HELP: &str = "Use the agent's default reasoning effort";

/// A permission's name in the footer and on its segment (old `permission_display_value`), with no choice as
/// "Default". The escalation banner spells out "Custom flags".
pub(crate) const fn permission_display(permission: Option<LaunchPermission>) -> &'static str {
    match permission {
        None => "Default",
        Some(LaunchPermission::Guarded) => "Guarded",
        Some(LaunchPermission::Yolo) => "YOLO",
        Some(LaunchPermission::Custom) => "Custom",
        Some(LaunchPermission::Approve) => "Approve",
        Some(LaunchPermission::SmartApprove) => "Smart approve",
        Some(LaunchPermission::Chat) => "Chat",
    }
}

/// Hover help for an explicit permission choice (old `permission_tooltip`): what the agent does under it, which the
/// mode's name alone leaves to the reader. Guarded's is the agent's own mechanism, from [`permission_help`].
pub(crate) const fn permission_tooltip(permission: LaunchPermission) -> &'static str {
    match permission {
        LaunchPermission::Guarded => {
            "Guarded: the agent uses its built-in safety checks and may refuse actions or ask you"
        }
        LaunchPermission::Yolo => "YOLO: the agent bypasses its approval and sandbox safety checks",
        LaunchPermission::Custom => {
            "Custom permission flags: replaces Farhelm's permission flags with yours. Farhelm doesn't inspect them \
             and treats the launch as YOLO."
        }
        LaunchPermission::Approve => "Approve: the agent asks before every tool action",
        LaunchPermission::SmartApprove => {
            "Smart approve: the agent asks only before actions it judges risky"
        }
        LaunchPermission::Chat => "Chat: the agent only talks and uses no tools",
    }
}

/// What `permission` means for `harness`, for the permission help button and Guarded's segment (old `permission_help`):
/// the mode's heading and explanation, Guarded's flags from the same definition the helm uses (left out for an agent
/// put in Guarded without flags), and the caveat that Farhelm starts the agent this way but cannot guarantee how it
/// behaves, naming everything R-X68AF lists that can loosen it. YOLO's explanation says how Farhelm classifies the
/// launch, not what the agent does (R-PE5YE). Paragraphs are separated by blank lines, a heading from its explanation
/// by a line break.
///
/// A session row's permission shield describes an agent launch with this same help for its stored permission
/// (`session_list/row_marks.rs`), as the old row did, so the launcher's explanation and the row's never drift apart.
pub(crate) fn permission_help(
    harness: LaunchHarness,
    permission: Option<LaunchPermission>,
) -> String {
    let explanation = match permission {
        Some(LaunchPermission::Guarded) => {
            guarded_mode(harness).unwrap_or(permission_tooltip(LaunchPermission::Guarded))
        }
        Some(LaunchPermission::Yolo) => {
            "YOLO: Farhelm treats this launch as bypassing approval and sandbox checks"
        }
        Some(value) => permission_tooltip(value),
        None => "Default permission mode",
    };
    let mut help = explanation.to_owned();
    // An agent with no Guarded flags (R-50PZM) gets no "Flags:" paragraph; an empty one would read as if Farhelm had
    // dropped them.
    let flags = harness.guarded_flags();
    if permission == Some(LaunchPermission::Guarded) && !flags.is_empty() {
        help.push_str("\n\nFlags: ");
        help.push_str(&flags.join(" "));
    }
    help.push_str(
        "\n\nFarhelm starts the agent with this mode, but can't guarantee what it allows once it's running. Your own \
         allow rules, hooks, plugins, always-allow answers, sandbox settings or switching modes inside the session can \
         loosen it, and agents change between versions. See \"Permission modes\" in the docs.",
    );
    help
}

/// The agent's own name for its guarded mode, with what it does; `None` for an agent type that offers no guarded mode
/// (the old app's `unreachable!` arms, which the permission controls never reached because they offer Guarded only
/// where `offers_permission` says so).
#[warn(clippy::wildcard_enum_match_arm)]
const fn guarded_mode(harness: LaunchHarness) -> Option<&'static str> {
    match harness {
        LaunchHarness::Claude => Some(
            "Guarded · Claude auto mode\nClaude's classifier approves or blocks actions instead of asking about every \
             action.",
        ),
        // The heading alone also labels saved launches that predate the reviewer flag, and those that predate
        // `--approve-for-me`. The two sentences before the policy one are Codex 0.177.1's own scope for that flag
        // ("Applies to the initial conversation only") and what carries Guarded past it: the supervisor writes the same
        // settings into the session's per-launch Codex profile, which a trusted project's `.codex/config.toml` can
        // override (R-ANTM3, R-T7RS3).
        LaunchHarness::Codex => Some(
            "Guarded · Codex workspace sandbox\nCodex runs in its workspace sandbox and automatically reviews \
             approval requests for you (even if your Codex default is manual review), though it can still refuse \
             or ask. For later conversations in the same session, a trusted project's own Codex settings can \
             override this, and managed policy can limit automatic review.",
        ),
        LaunchHarness::ClaudeDirect => Some(
            "Guarded · Claude auto mode\nClaude can approve actions automatically, refuse them or ask you.",
        ),
        LaunchHarness::CodexDirect => Some(
            "Guarded · Codex workspace sandbox\nCodex can write in the workspace and automatically reviews \
             requests to act outside its sandbox. Human review is unavailable because Farhelm can't verify \
             that Codex shows all the permissions you'd grant.",
        ),
        LaunchHarness::Grok => Some(
            "Guarded · Grok auto-review\nGrok's auto-review classifier approves or blocks actions instead of asking \
             about every action.",
        ),
        LaunchHarness::GrokBuild => Some(
            "Guarded · Grok Build 2.x auto-review\nGrok reviews actions automatically and can refuse them or ask \
             for approval, even if your default is always-approve.",
        ),
        LaunchHarness::Antigravity => Some(
            "Guarded · Antigravity auto mode\nAntigravity runs commands in its sandbox and evaluates requests to run \
             outside it. Where auto mode is unavailable on your account or host, it uses its default mode.",
        ),
        LaunchHarness::Muse => Some(
            "Guarded · Muse auto-review\nMuse's AI reviewer handles routine approvals, runs workspace commands in \
             its sandbox, and may still ask before restricted actions.",
        ),
        LaunchHarness::Omp => Some(
            "Guarded · OMP write mode\nOMP approves workspace edits on its own and asks before other actions.",
        ),
        // Antigravity (Farhelm)'s Guarded is the same auto mode as the TUI's (falling back to the default mode), but
        // set over the protocol once the agent starts rather than by a flag (R-X38P6). Approval cards and template
        // summaries name a guarded choice for every harness that offers one, so it needs words even before the
        // direct surface exists.
        LaunchHarness::AntigravityAcp => Some(
            "Guarded · Antigravity auto mode\nFarhelm turns on Antigravity's auto mode when the session starts, \
             running commands in its sandbox and evaluating requests outside it. If auto mode isn't available on \
             your account or host, it falls back to its default mode.",
        ),
        LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// The heading of [`guarded_mode`] alone ("Guarded · Claude auto mode"): the name a short label uses for a guarded
/// choice, such as a template's summary in the Templates list. Taken from the same text as the help, so a label can
/// never name a different vendor mode than the help beside it.
pub(crate) fn guarded_mode_name(harness: LaunchHarness) -> Option<&'static str> {
    guarded_mode(harness).and_then(|help| help.lines().next())
}

#[cfg(test)]
mod tests {
    use farhelm_proto::{LaunchHarness, LaunchPermission};

    use super::permission_help;

    /// A user choosing Guarded needs to know who reviews requests outside the sandbox and why they can't
    /// take over that review. Codex (Farhelm) gets its policy over the protocol, so there are no flags to show.
    #[test]
    fn codex_direct_explains_automatic_review() {
        let help = permission_help(LaunchHarness::CodexDirect, Some(LaunchPermission::Guarded));
        assert!(help.contains("automatically reviews"), "{help}");
        assert!(
            help.contains("Human review is unavailable because"),
            "{help}"
        );
        assert!(!help.contains("Flags:"), "{help}");
    }

    /// Why: Antigravity (Farhelm) is put in Guarded over its protocol rather than by flags, and its Guarded help used
    /// to carry an empty "Flags:" line in the launcher's hover and the session row's shield description, as if Farhelm
    /// had lost them. Specified: Guarded help for an agent with no Guarded flags has no "Flags:" paragraph but keeps
    /// its mode explanation and the caveat; an agent whose Guarded mode is flags still lists them.
    #[test]
    fn guarded_help_lists_flags_only_when_the_agent_has_them() {
        assert!(
            LaunchHarness::AntigravityAcp.guarded_flags().is_empty(),
            "premise: Antigravity (Farhelm) sets Guarded without flags"
        );
        let acp = permission_help(
            LaunchHarness::AntigravityAcp,
            Some(LaunchPermission::Guarded),
        );
        assert!(!acp.contains("Flags:"), "{acp}");
        assert!(
            acp.starts_with("Guarded · Antigravity auto mode\n"),
            "{acp}"
        );
        assert!(acp.contains("\n\nFarhelm starts the agent"), "{acp}");
        // No blank paragraph is left where the flags were: the explanation, then the caveat.
        assert_eq!(acp.split("\n\n").count(), 2, "{acp}");

        let claude = permission_help(LaunchHarness::Claude, Some(LaunchPermission::Guarded));
        assert!(
            claude.contains("\n\nFlags: --permission-mode auto\n\n"),
            "{claude}"
        );
    }
}
