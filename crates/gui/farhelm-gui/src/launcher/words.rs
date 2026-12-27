//! The launcher's own words for agent choices: the order its harness chips come in, the permission docs link, Guarded's
//! help before an agent is chosen, and the notes an agent type's choices carry. The names and help for permission and
//! effort choices that other surfaces show too are [`crate::permission::words`].
//!
//! Ported from the old app's `launch_composer.rs` at reference commit `24bc0580` (`HARNESS_PICKER_ORDER`,
//! `guarded_permission_help`).

use farhelm_proto::{LaunchHarness, LaunchPermission};

use crate::permission::words::permission_help;

/// The order the launcher's harness chips appear in. The compile-time check covers every offered built-in once.
/// A retired agent can still be present in a saved launch, but has no chip to pick.
/// Keep the two terminal and direct pairs together. Putting Claude between them would push the longer pair
/// onto the next line and the shells onto a third at minimum width. Welcome uses this order too,
/// omitting the experimental choices.
pub(crate) const HARNESS_PICKER_ORDER: [LaunchHarness; 13] = [
    LaunchHarness::Codex,
    LaunchHarness::CodexDirect,
    LaunchHarness::Antigravity,
    LaunchHarness::AntigravityAcp,
    LaunchHarness::Claude,
    LaunchHarness::Muse,
    LaunchHarness::GrokBuild,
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
        .unwrap_or_else(|| "Choose an agent to see how its guarded mode works".to_owned())
}

/// The word of the amber badge an experimental integration's chip, search rows, recent setups and Restart with's held
/// agent draw after its name (R-X7A0R: the badge marks every place "where the user chooses the agent"). Their
/// accessible names add it after the name, " · Experimental", so a screen reader hears the warning the badge shows; the
/// chip keeps its plain label as its identity, so focus, tests and the docs' captures that find it by
/// `launcher-harness-<label>` are unaffected.
pub(crate) const EXPERIMENTAL_BADGE: &str = "Experimental";

/// The sentence every badged choice adds to its hover help (R-4J7VJ): what the badge means for the user, without
/// naming the integration, since only `LaunchHarness::is_experimental` decides it. It says "agent integration" rather
/// than "it" because it also follows a sentence about a model or a template, and a model an experimental integration
/// borrows is not itself experimental under its ordinary agent.
pub(crate) const EXPERIMENTAL_HINT: &str = "This agent integration is experimental — it's still rough and may change or break between releases.";

/// The amber callout under the agent choices once an experimental integration is chosen (R-X7A0R). It names no agent:
/// `LaunchHarness::is_experimental` is the one place an integration is marked experimental (R-48XTJ), so the words must
/// fit whichever integration carries the mark.
pub(super) const EXPERIMENTAL_NOTE: &str = "Experimental: Farhelm draws this session itself instead of showing the \
     agent's terminal UI. It's still rough and may change or break between releases — for everyday work, use a \
     terminal agent.";

/// The order the launcher lists agent types in its searches and its model list (the old `HARNESS_SEARCH_ORDER`).
/// Search keeps Claude ahead of Antigravity and Grok after OpenCode. Chip widths need not affect search ranking.
pub(super) const HARNESS_SEARCH_ORDER: [LaunchHarness; 13] = [
    LaunchHarness::Codex,
    LaunchHarness::CodexDirect,
    LaunchHarness::Claude,
    LaunchHarness::Antigravity,
    LaunchHarness::AntigravityAcp,
    LaunchHarness::Muse,
    LaunchHarness::Goose,
    LaunchHarness::Pi,
    LaunchHarness::Omp,
    LaunchHarness::OpenCode,
    LaunchHarness::GrokBuild,
    LaunchHarness::Bash,
    LaunchHarness::Zsh,
];
const _: () = assert!(LaunchHarness::is_ordering_of_built_ins(
    &HARNESS_SEARCH_ORDER
));
