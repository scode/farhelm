//! The launcher's own words for agent choices: the order its harness chips come in, the permission docs link, Guarded's
//! help before an agent is chosen, and the notes an agent type's choices carry. The names and help for permission and
//! effort choices that other surfaces show too are [`crate::permission::words`].
//!
//! Ported from the old app's `launch_composer.rs` at reference commit `24bc0580` (`HARNESS_PICKER_ORDER`,
//! `guarded_permission_help`).

use farhelm_proto::{LaunchHarness, LaunchPermission};

use crate::permission::words::permission_help;

/// The order the launcher's harness chips appear in, as the old launcher drew them. Checked at compile time to name
/// every agent type exactly once, so a new agent type fails the build here until someone decides where its chip goes.
pub(crate) const HARNESS_PICKER_ORDER: [LaunchHarness; 13] = [
    LaunchHarness::Codex,
    LaunchHarness::Claude,
    LaunchHarness::Antigravity,
    LaunchHarness::AntigravityAcp,
    LaunchHarness::Muse,
    LaunchHarness::Cursor,
    LaunchHarness::Grok,
    LaunchHarness::Goose,
    LaunchHarness::Pi,
    LaunchHarness::Omp,
    LaunchHarness::OpenCode,
    LaunchHarness::Bash,
    LaunchHarness::Zsh,
];
const _: () = assert!(LaunchHarness::is_ordering_of_built_ins(
    &HARNESS_PICKER_ORDER
));

/// The page the permission help button opens: the docs' explanation of every agent's permission modes, as the old
/// launcher's "?" did.
pub(super) const PERMISSION_DOCS: &str = "https://farhelm.io/docs/agents/#permission-modes";

/// Guarded's segment help before and after an agent type is chosen (old `guarded_permission_help`). Guarded can be
/// chosen first, but which mechanism it means depends on the agent, so until one is chosen the help says so rather
/// than naming any.
pub(super) fn guarded_permission_help(harness: Option<LaunchHarness>) -> String {
    harness
        .map(|harness| permission_help(harness, Some(LaunchPermission::Guarded)))
        .unwrap_or_else(|| "Guarded: choose an agent to see its automatic safety mode".to_owned())
}

/// A note the Agent tab shows under an agent type's choices, for one whose sessions lack something the others have:
/// Cursor runs without Farhelm's session tracking and has no Resume (the old launcher's `cursor_launch` note).
/// OpenCode shares Cursor's runtime but the old launcher said nothing for it, so neither does this.
pub(super) const fn agent_note(harness: LaunchHarness) -> Option<&'static str> {
    match harness {
        LaunchHarness::Cursor => Some("Cursor session tracking and Resume are not supported."),
        LaunchHarness::Codex
        | LaunchHarness::Claude
        | LaunchHarness::Antigravity
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Muse
        | LaunchHarness::Grok
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// What an experimental integration's harness chip and search row say after its name (R-X7A0R: "the launcher"
/// marks it). Only the drawn words change: the chip keeps its plain label as its identity, so focus, tests and the
/// docs' captures that find it by `launcher-harness-<label>` are unaffected.
pub(crate) const EXPERIMENTAL_SUFFIX: &str = " · experimental";

/// The word of the amber badge an experimental integration's chip, search rows and recent setups draw after its name
/// (R-X7A0R: "an amber Experimental badge wherever the harness appears"), and which their accessible names add after
/// the name, " · Experimental", so a screen reader hears the warning the badge shows.
pub(crate) const EXPERIMENTAL_BADGE: &str = "Experimental";

/// The sentence an experimental integration's chip and harness search row add to their hover help (R-4J7VJ): what the
/// badge means for the user, without naming the integration, since only `LaunchHarness::is_experimental` decides it.
pub(crate) const EXPERIMENTAL_HINT: &str = "It is experimental: not yet expected to give a good experience, and it may change or break between releases.";

/// The note under an experimental integration's choices once it is chosen (R-X7A0R's selection notice), drawn where
/// [`agent_note`] draws Cursor's. It is decided by `LaunchHarness::is_experimental`, the one place an integration is
/// marked experimental, never by naming the harness.
pub(super) const EXPERIMENTAL_NOTE: &str = "Experimental: Farhelm runs this agent through its protocol and draws \
     the session itself instead of showing the agent's own terminal. It may still change.";

/// A harness's name as its chip and search row draw it: [`harness_label`](super::draft::harness_label), with
/// [`EXPERIMENTAL_SUFFIX`] for an experimental integration.
pub(crate) fn choice_label(harness: LaunchHarness) -> String {
    let label = super::draft::harness_label(harness);
    if harness.is_experimental() {
        format!("{label}{EXPERIMENTAL_SUFFIX}")
    } else {
        label.to_owned()
    }
}

/// The order the launcher lists agent types in its searches and its model list (the old `HARNESS_SEARCH_ORDER`).
/// It differs from [`HARNESS_PICKER_ORDER`] only in where Grok sits; both orders predate the GPUI app and are kept.
pub(super) const HARNESS_SEARCH_ORDER: [LaunchHarness; 13] = [
    LaunchHarness::Codex,
    LaunchHarness::Claude,
    LaunchHarness::Antigravity,
    LaunchHarness::AntigravityAcp,
    LaunchHarness::Muse,
    LaunchHarness::Cursor,
    LaunchHarness::Goose,
    LaunchHarness::Pi,
    LaunchHarness::Omp,
    LaunchHarness::OpenCode,
    LaunchHarness::Grok,
    LaunchHarness::Bash,
    LaunchHarness::Zsh,
];
const _: () = assert!(LaunchHarness::is_ordering_of_built_ins(
    &HARNESS_SEARCH_ORDER
));
