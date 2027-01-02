//! Agent-kind integrations: everything the supervisor knows about the
//! SPECIFIC agents it launches, behind one seam so that knowledge cannot
//! leak into the rest of the process.
//!
//! `AgentKind` (farhelm-proto's enum) merely NAMES a kind.
//! [`AgentIntegration`] is what knowing the kind buys, and by M6.75 it
//! buys three different things:
//!
//! 1. **The kind seam and its per-session snapshot** (PLAN_M3.md item 7).
//!    A session's kind and resume command come from its launch
//!    ([`farhelm_proto::SessionLaunch`]), never from reading its command:
//!    an agent launch's agent type, a command launch's DECLARED type (none
//!    means [`AgentKind::Generic`]), or a legacy session's stored kind.
//!    [`IntegrationSnapshot::of`] derives the snapshot from the launch, so
//!    it cannot drift from what the session was created with. A resume
//!    command carries [`CONVERSATION_PLACEHOLDER`] and, for a new launch,
//!    [`FARHELM_ARGS_PLACEHOLDER`]; a start command never carries
//!    [`CONVERSATION_PLACEHOLDER`], which nothing would fill. Every
//!    placeholder obeys the same whole-element rule and is filled at its own
//!    moment: [`CONVERSATION_PLACEHOLDER`] when the resume argv is built
//!    ([`IntegrationSnapshot::filled_resume_argv`]), and [`CWD_PLACEHOLDER`]
//!    and [`FARHELM_ARGS_PLACEHOLDER`] at spawn time in
//!    `Supervisor::prepare_launch`, the only place the launch's working
//!    directory and this launch's hook policy are known on every path.
//! 2. **Conversation identity from reports.** Each integrated agent names its
//!    own conversation through a hook, plugin, or extension. Exact-file checks
//!    verify a reported target; they never discover an identity. Locator
//!    vocabularies stay vendor-specific. Reporter artifacts normally stay in Farhelm's state. Goose retains its
//!    credential-free reporter declaration in conversation metadata. Grok and Antigravity discover dedicated hook
//!    files in their configuration, which an opted-in launch can install.
//!    Custom agents call the public reporter from their own process tree. Their
//!    contract lives in `website/src/content/docs/docs/agents/custom-agent-contract.md`.
//!    Changes to the public flags, reporter or admission rules update that page's
//!    Contract changelog alongside the implementation.
//! 3. **Activity interpretation** (PLAN_M6_75.md item 2). The generic
//!    classifier can compare successive screens, but it cannot know which
//!    redraws are vendor-owned decoration or which still screen proves a
//!    current question or work indicator. Those narrow interpretations
//!    live here; unfamiliar screen shapes keep the generic behavior.
//!
//! ## Where each agent's behavior lives
//!
//! Everything Farhelm does differently per agent is answered per kind, in a
//! small number of predictable places, so that "all the Codex-specific
//! behavior" is a short list of files and a new kind is a compile error at
//! every decision it needs. The map, by layer:
//!
//! - **Naming the agents.** `farhelm-proto` declares both enums with a
//!   generated `ALL`: `LaunchHarness` (what the user picked; `launch.rs`) and
//!   `AgentKind` (the integration that runs; the crate root). `LaunchHarness::ALL`
//!   includes retired choices and integrations not offered yet. Use
//!   `LaunchHarness::BUILT_INS` for the choices Farhelm offers and
//!   `LaunchHarness::require_offered` to check new requests. Existing Cursor
//!   sessions, OpenCode, Bash and Zsh all run as `AgentKind::Generic`.
//!   Grok Build 2.x and old Grok share `AgentKind::Grok`. The stored
//!   launch distinguishes the two for report admission, Restart, the
//!   silent-hook warning and the screen reader (`reader_for_launch`): only
//!   Grok Build's work, rest, folder trust, approvals, questions and plan
//!   approvals are recognized. See the helm's `agent_requests::agent_label`
//!   (R-Y95TV) for how a listing distinguishes launches that share an
//!   integration.
//!   Muse shares Claude's positional capture and has its own screen reader
//!   for work, rest, workspace trust, questions, shell approvals and the
//!   model picker. `LaunchHarness::waiting_alert_support` in the proto crate
//!   tells Settings which waits each agent can report.
//! - **When Restart becomes available.** `AgentKind::display_name` and
//!   `AgentKind::restart_readiness` in the `farhelm-proto` crate root: the
//!   agent's name for people and the moment it normally reports a
//!   conversation Restart can resume. The supervisor's `not_captured`
//!   refusal (`RestartOffer::unavailable_reason`), the agent instructions,
//!   the silent-hook notification, and the desktop app's Restart explanations
//!   all word that one fact; a new kind that reports conversations needs an entry there, or every surface
//!   falls back to wording that names no agent. The GUI asks
//!   `SessionLaunch::reports_before_records` when it needs to distinguish
//!   the first report from the saved records required for Restart.
//!   `SessionLaunch::restart_compatibility_refusal` in proto covers a stored
//!   launch that cannot resume even with a verified capture. The supervisor
//!   carries that decision in [`IntegrationSnapshot`] for listings and Restart.
//!   [`unsaved_conversation_check`] decides whether a Restart runs the start
//!   command instead, and `AgentKind::restart_can_start_fresh` in proto names
//!   the agents it can do that for, so that approval cards show both commands.
//! - **Starting a stored launch.** `SessionLaunch::require_start_supported`
//!   applies at create, interrupted-create recovery and Restart with. A
//!   retired choice can still be readable for replay. For a structured
//!   launch, the supervisor's `launch::requires_grok_build` combines
//!   `LaunchHarness::requires_unified_version_check` with the absence of a
//!   wrapper. Restart checks the executable before stopping the agent,
//!   and the launch shim checks it before execution.
//! - **What a launch can choose.** Exhaustive `LaunchHarness` methods in
//!   `farhelm-proto/src/launch.rs` (`agent_kind`, `display_name`, `offers_model`,
//!   `validate_builtin_model_id`, `offers_effort`, `offers_permission`, `offers_workspace_trust`,
//!   `offers_only_yolo`, `supports_initial_prompt`). Literal prompt arguments
//!   come from `LaunchHarness::initial_prompt_arguments` in proto and are
//!   appended by `Supervisor::prepare_launch` only after placeholder and hook
//!   expansion. The helm's release catalog and argv compiler stay
//!   in
//!   `farhelm-helm/src/launches.rs`: exhaustive matches for the program
//!   name and the model, effort, and YOLO flags; guarded flags are shared with
//!   pre-launch help through `LaunchHarness::guarded_flags` in proto. New
//!   requests use `request_permission`. `stored_permission` treats old agent
//!   launches with no recorded mode as YOLO. `program_arguments` supplies
//!   fixed words such as Goose's subcommand and Grok Build's `--no-leader`.
//!   A declared Grok command gets that option from [`GrokIntegration`]'s
//!   `{farhelm_args}` instead. Farhelm's own instructions always come from
//!   there, for agents that read them from their command line (Pi and OMP's
//!   `--append-system-prompt`, Grok's `--rules`).
//!   Claude (Farhelm) gets its complete command from `claude_adapter_command`
//!   in `farhelm-proto/src/launch.rs` so the supervisor can check it too.
//!   That file also owns `CLAUDE_EFFORTS`, shared by the helm's catalog
//!   and `LaunchSelection::validate_direct_launch` on the supervisor.
//!   `launches::validate_custom_options` checks the custom permission words
//!   against the selected harness's requirements.
//!   Check Goose's environment, OMP's approval mode and the workspace-trust
//!   flags by hand when adding a harness.
//! - **How the GUI shows it.** The GPUI app's harness marks are plain
//!   geometry in `crates/gui/farhelm-gui/src/marks.rs`, with provenance in
//!   `docs/harness-marks.md`. The launcher's harness names and permission
//!   names are `harness_label` and `permission_name` in
//!   `crates/gui/farhelm-gui/src/launcher/draft.rs`; its harness chip order
//!   (checked against `LaunchHarness::BUILT_INS`) and Guarded's help before
//!   an agent is chosen are in `crates/gui/farhelm-gui/src/launcher/words.rs`.
//!   The permission and effort names and help every surface shares are in
//!   `crates/gui/farhelm-gui/src/permission/words.rs`.
//!   `LaunchHarness::conversation_field_name` in `farhelm-proto/src/launch.rs`
//!   names the conversation selector in labels, sentences and refusals.
//!   The desktop, helm and supervisor check one-time
//!   selectors with `farhelm_proto::conversation::validate_launch_conversation`.
//!   The built-in agent pages in Settings come from `LaunchHarness::BUILT_INS`. Their workspace trust controls use
//!   `TrustAgent` in `crates/gui/farhelm-gui/src/settings/agent_trust.rs`
//!   (a harness with no workspace-trust setting has no variant there,
//!   as the helm's `trust_column` refuses it), whose exhaustive methods hold
//!   each trust agent's route, wording, caution, hint switch and hint band
//!   words, and which launch harness's workspace-trust question names which
//!   agent (`TrustAgent::asking`, for the session view's trust hint band).
//!   The session row's marks read theirs from
//!   `crates/gui/farhelm-gui/src/harness.rs`:
//!   which mark an agent type and a legacy session's stored kind draw, each
//!   mark's bundled picture and identity color (the agent's product name now comes from
//!   `LaunchHarness::display_name` in `farhelm-proto`), and
//!   the status-line words for a mode without checks. The launcher reads the
//!   same mark and identity ink for its harness chips. The Command tab
//!   and template editor share `command_hint` in that file so both
//!   explain the same agent-specific constraints. The row's
//!   permission shield describes an agent launch with the launcher's
//!   permission help. The copy instruction the terminal's "this drag did not
//!   copy" notice offers is `copy_hint` in
//!   `crates/gui/farhelm-gui/src/terminal/drag_notice.rs`, by the session's
//!   recorded kind, so it covers command and legacy launches too. Any other
//!   per-agent-KIND fact the GUI comes to need is an exhaustive per-harness
//!   or per-kind function in the GUI crates. The Dioxus versions are readable
//!   at the GPUI
//!   port's reference commit `24bc0580` (`crates/farhelm-ui/src/launch_composer.rs`,
//!   `list/row.rs`, `icons.rs`, `list/create_form.rs`, `assets/app.css`, and
//!   `SessionAgentKind` in `lib.rs`).
//! - **What an agent launch runs and resumes with.** The helm's compiler
//!   (`farhelm-helm/src/launches.rs`): the start command from the choices,
//!   and `resume_arguments`, the per-harness resume selector the resume
//!   command adds (none for OpenCode).
//! - **Directly integrated agents** (an agent driven over its own protocol,
//!   such as Antigravity (Farhelm), rather than through a terminal). Whether a
//!   kind is one is `AgentKind::stream_kind` in the `farhelm-proto` crate
//!   root (`StreamKind::Grid` or `StreamKind::DirectAgent`); code that
//!   treats the two kinds of session differently matches on that, never on
//!   named kinds. The launch side's questions are `LaunchHarness` methods in
//!   `farhelm-proto/src/launch.rs`: `is_experimental` (whether the GUI
//!   labels the type experimental), `model_catalog` (whose release-catalog
//!   rows the type offers, so a borrowing variant is never a second owner)
//!   and `declarable_by_command` (whether a command launch may declare the
//!   type). The helm compiles such a launch in `compile_direct`, with
//!   `program_arguments` (the words that make the program speak its
//!   protocol) and the shared `yolo_flag`, in `farhelm-helm/src/launches.rs`.
//!   In this module, `DirectAgentIntegration` is the [`AgentIntegration`]
//!   such a kind uses (no `{farhelm_args}`, hooks or record parsing) and
//!   [`PromptDelivery::Direct`] its prompt route. The session lifecycle
//!   (`crate::service`'s `core::direct_agents`) starts it in an agent host
//!   and drives it through [`direct_driver`]'s driver. It asks
//!   `stream_kind` for the host and [`crate::direct_agent::needs_claude_adapter`]
//!   for readiness. A new direct harness answers each of those methods and
//!   matches, and gets its `stream_kind` arm.
//! - **Pure per-agent decisions in the supervisor.** This module: one
//!   [`prompt_delivery`] strategy for supported running-agent prompts (today
//!   bracketed paste plus a kind-specific submit key),
//!   [`IntegrationSnapshot::stage_endpoint`] for the selected API endpoint at spawn,
//!   `AgentKind::validate_codex_endpoint` in proto for whether the helm and supervisor
//!   may start a direct agent with that endpoint,
//!   [`direct_driver`] for the protocol driver and adapter a directly
//!   integrated agent runs with (`crate::direct_agent`, whose
//!   `antigravity.rs` holds the ACP adapter, `codex.rs` the Codex app-server
//!   driver and `claude/` the driver for the Claude SDK adapter),
//!   [`AgentIntegration`] impl per kind (record parsing, hook argv,
//!   [`AgentIntegration::farhelm_args`] for what an integrated launch's
//!   `{farhelm_args}` expands to on start and on resume, including any
//!   per-launch configuration file it asks the shim to write
//!   ([`FarhelmArgs::profile`], fed by the exhaustive [`config_overrides`])
//!   and how to ask the agent which home to write it into
//!   ([`FarhelmArgs::home_probe`]), and the legacy
//!   [`AgentIntegration::inject_hooks`]), `FarhelmArgs::without_integration`
//!   for launch arguments that distinguish harnesses sharing the generic
//!   kind (OpenCode's `--standalone`), the exhaustive
//!   per-kind functions below (workspace trust, ownership, locators, resume verification,
//!   report vocabularies, stored-conversation acceptance, the ID to show after a Replace
//!   ([`replaced_conversation_id`]), the Restart start-or-resume check,
//!   executable names, [`settings_flag_conflict`] before slot expansion and
//!   [`custom_command_hook_advice`] after a missing report), and one file per kind
//!   (`antigravity.rs`, `claude.rs`, `codex.rs`, `goose.rs`, `grok.rs`, `muse.rs`, `omp.rs`, `pi.rs`) for
//!   that kind's own helpers: argv grammar, record and locator parsing, and
//!   the vendor-file verification some locators need. The
//!   `delivers_instructions` test seam reads the start expansion to
//!   determine which integrations need a live instructions-delivery case,
//!   and `types_prompts_for_test` reads [`prompt_delivery`] to
//!   determine which need a live prompt-delivery case. For direct agents,
//!   `crate::takes_prompt_mid_turn_for_test` asks the selected adapter
//!   which ones need a live mid-turn prompt case.
//!   Screen readers:
//!   `screen_reader.rs`, including exhaustive launch-harness permission-footer
//!   and workspace-trust readers. These dispatch on the launch harness.
//!   A saved Cursor session has a permission footer even though it shares
//!   its activity kind with OpenCode. The `test-seams` functions
//!   (`read_screen_for_test`, `has_screen_rules_for_test`,
//!   `recognizes_trust_prompt_for_test`, and the footer ones) are how the live
//!   drift tests read a real agent's screen the way the sampler does. The
//!   live tests cover offered agents. `status_line_fixtures.rs` also checks
//!   the permission footers of retired agents.
//! - **Stateful per-kind behavior in the supervisor** (report admission,
//!   resume verification, launch provenance):
//!   `service/core/vendor/<kind>.rs`, dispatched from `service/core.rs` by
//!   exhaustive matches. Claude, Muse, Antigravity and custom agents share `vendor/positional.rs`
//!   with explicit per-kind event, record-verification, stored-value and correction-notice policies; every
//!   pinned kind (those plus Codex and Grok) judges its process pin through `judge_report_pin`
//!   in `vendor/mod.rs`.
//! - **Process-tree attribution:** `procs/positional.rs` and the durable `ReportPin`
//!   are the default for a new agent. Grok adds a backend check specific to
//!   the saved launch. OMP keeps
//!   its launch-shape proof in `procs/omp.rs`. See R-VRGQ8 for the evidence
//!   required for an exception.
//!   Custom agents use the same process pin with a separate reporter invocation grammar.
//!   Changes to their wrapper and reporter behavior belong in the contract changelog in
//!   `website/src/content/docs/docs/agents/custom-agent-contract.md`.
//! - **Reporter assets and hook entry points:** `pi_extension.rs` chooses and
//!   materializes which extension a kind loads; the extensions themselves
//!   (`assets/pi-conversation-v1.ts`, `assets/omp-conversation-v1.ts`) own
//!   those agents' event subscriptions, report payloads, and ordering. `persistent_hooks.rs` writes the files Grok
//!   and Antigravity discover, with the contents answered in their respective modules. Their default places are
//!   `AgentKind::persistent_hook_place` in `farhelm-proto`, which both uninstalls also use to name the files they
//!   leave; only `grok.rs` knows where `GROK_HOME` moves Grok's, and `persistent_hooks::existing_places` asks it. The
//!   helm and GUI use `AgentKind::offers_persistent_hooks` for the shared capability. Those files live in the user's own vendor
//!   configuration, so the real-agent drift tests give such an agent a private copy of it
//!   (`crates/farhelm/tests/e2e/real_agent_capture/drift/private_config.rs`); their paths must lie under the
//!   supervisor's `user_home` or `grok_home`, the two directories that copy can stand in for. In
//!   the `farhelm` crate, `hook.rs` (parsing
//!   each vendor's hook callback payload, and `write_response`, what each
//!   vendor's hook answers) and `goose_hook.rs` (Goose's MCP
//!   reporter endpoint, which builds Goose's report itself). The Mac
//!   forwarder, a shell script written by `write_forwarder` in
//!   `scripts/install.sh`, answers for a hook when it cannot start any
//!   version of Farhelm. It repeats Antigravity's answer from
//!   `write_response` without `--announce`; a test in the `farhelm` crate's
//!   `main.rs` compares the two for every vendor.
//!
//! A new per-agent capability follows the same shape: a required
//! [`AgentIntegration`] method, an exhaustive per-kind function here or on
//! `LaunchHarness`, or a per-kind file, with call sites asking that named
//! question. Not `kind == X`, `matches!(kind, X | Y)`, or a `_` arm over
//! kinds in shared code: each of those silently hands a new kind whatever
//! the branch does for the kinds it does not name.
//!
//! The per-kind decision functions this map points at carry
//! `#[warn(clippy::wildcard_enum_match_arm)]`, so a `_` arm added to one fails
//! the Clippy gate: the free functions and `LocatorVendor`'s methods here,
//! the resume methods on [`IntegrationSnapshot`], the dispatching methods in
//! `service/core.rs`, `LaunchHarness`'s impl, and the UI's per-harness
//! vocabulary. Other exhaustive matches over kinds (the helm's argv compiler
//! and host transport, display names, hook payload parsing) do not carry it
//! and stay exhaustive by review. Give a new per-kind decision its own small
//! function with the attribute rather than burying the match in a larger one.
//!
//! ## Shared record readers
//!
//! `records` owns bounded, regular-file-only reads and timestamp parsing.
//! Vendor modules decide what an exact reported record means. Reading a file
//! verifies a report, never identifies a conversation from nearby files.
//!
//! ## Screen reading is allowed to be wrong; capture is not
//!
//! The two halves have OPPOSITE failure economics, and reading one with the
//! other's instincts is the mistake this section exists to prevent.
//!
//! Capture's uncertainty is unrecoverable (resuming the wrong conversation
//! is silent and permanent), so it accepts only explicit reports. A screen
//! reading is heuristic (R-HSP22). R-4MQ7F limits which decisions may use it.
//!
//! The reader itself must remain independent of request I/O and admission.
//! Prompt delivery consumes its stored observation. The properties that guarantee
//! that separation are worth stating exactly rather than loosely. A
//! [`screen_reader::ScreenReader`] takes plain strings and returns a
//! reading: it performs no I/O, awaits nothing, acquires no admission
//! permit, and cannot block on anything a request needs. The sampler calls
//! it while its session's `activity` cell is locked, so the honest claim is
//! "holds one per-entry leaf mutex for a substring search", not "holds no
//! lock at all". What the leaf-lock property guarantees is the part that
//! matters — the mutex is held across no await and alongside no other
//! lock, so the wait is bounded by one screen read or one sample fold and
//! can never participate in a deadlock. Replies never run a reader; they
//! read the stored result.

use farhelm_proto::{AgentKind, LaunchHarness, RestartOffer, SessionLaunch};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Locate the executable behind the launcher's simple `env NAME=value` prefix.
/// Option-bearing `env` commands have different parsing rules and are deliberately
/// left unsupported. Injection and resume must agree on this boundary, and so
/// must the helm's YOLO guard, which is why the one copy of the rule lives in
/// `farhelm-proto` beside the YOLO classifier.
pub(crate) use farhelm_proto::yolo::effective_program_index;

/// How a supported running agent accepts a complete follow-up prompt.
/// Keeping the route per kind allows a future native transport to replace
/// typing for one integration without changing the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PromptDelivery {
    /// One bracketed paste followed by this key, sent the same way at idle and
    /// while busy; what the agent then does with a busy prompt is on
    /// `prompt_delivery`.
    Typed { submit: &'static [u8] },
    /// A prompt turn in the agent's own protocol: a directly integrated agent
    /// has no terminal composer to type into. Delivery hands the prompt to
    /// the session's direct agent runtime (`crate::direct_agent`), which
    /// sends it as the agent's next turn, or queues it behind the running
    /// one.
    Direct,
}

/// Which protocol driver and harness adapter run a directly integrated
/// agent (`crate::direct_agent`, layers 2 and 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirectDriver {
    /// The Agent Client Protocol with Antigravity's adapter.
    AntigravityAcp,
    /// Claude Code through the host's Agent SDK adapter.
    ClaudeDirect,
    /// Codex's app server.
    CodexDirect,
}

/// The driver identity for each direct stream, including reserved kinds.
/// [`crate::direct_agent::new_driver`] decides which ones can actually run.
/// Terminal agents have none.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn direct_driver(kind: AgentKind) -> Option<DirectDriver> {
    match kind {
        AgentKind::AntigravityAcp => Some(DirectDriver::AntigravityAcp),
        AgentKind::CodexDirect => Some(DirectDriver::CodexDirect),
        AgentKind::ClaudeDirect => Some(DirectDriver::ClaudeDirect),
        AgentKind::Claude
        | AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => None,
    }
}

#[cfg(test)]
mod direct_driver_tests {
    /// Why: the session's stream kind decides that its viewer speaks the
    /// direct-agent stream, and the driver is what serves it; a kind with
    /// one and not the other would either stream nothing or run a protocol
    /// nobody views.
    ///
    /// Specified: a kind has a direct driver exactly when it streams as a
    /// direct agent.
    #[test]
    fn exactly_the_direct_agent_kinds_have_a_driver() {
        for kind in farhelm_proto::AgentKind::ALL {
            assert_eq!(
                super::direct_driver(*kind).is_some(),
                kind.stream_kind() == farhelm_proto::StreamKind::DirectAgent,
                "{kind:?}"
            );
        }
    }
}

/// The submit key per kind, the same at idle and while busy (R-D8ZF7). Codex's
/// Enter steers the current turn, so Codex gets Tab, which queues behind a
/// running turn and also submits at idle. Claude gets Enter, which submits at
/// idle. While Claude is working, Claude Code 2.1.341 shows the prompt as
/// queued but hands it to the model inside the running turn at its next step
/// rather than after the turn, so it can replace that turn's reply; whether to
/// accept that is open (TODO.md, **Decide how a follow-up prompt reaches a
/// working Claude.**). The live `prompt_delivery` drift category checks both.
/// A directly integrated agent has no composer to type into: its prompts are
/// protocol turns (`PromptDelivery::Direct`). Unsupported kinds must stay
/// explicit so adding a kind requires deciding its delivery contract.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn prompt_delivery(kind: AgentKind) -> Option<PromptDelivery> {
    match kind {
        AgentKind::Claude => Some(PromptDelivery::Typed { submit: b"\r" }),
        AgentKind::Codex => Some(PromptDelivery::Typed { submit: b"\t" }),
        AgentKind::ClaudeDirect | AgentKind::CodexDirect | AgentKind::AntigravityAcp => {
            Some(PromptDelivery::Direct)
        }
        AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => None,
    }
}

/// Test seam: whether running-agent prompt delivery types into `kind`'s terminal, so the live drift suite can check
/// that it runs a prompt-delivery case for exactly the kinds the supervisor would type to.
///
/// The drift suite's prompt-delivery category keeps its own list of harnesses with a live case, and a guard test there
/// compares that list with this answer for every built-in launch harness. A built-in kind that gains a typed route
/// here therefore fails the guard until it also gets a live case. A directly integrated agent's route is a protocol
/// turn with no terminal composer to paste into, which is not what that category checks, so it answers false. It
/// answers only whether a typed route exists; which submit key the route types stays private to [`prompt_delivery`].
#[cfg(feature = "test-seams")]
pub fn types_prompts_for_test(kind: AgentKind) -> bool {
    match prompt_delivery(kind) {
        Some(PromptDelivery::Typed { .. }) => true,
        Some(PromptDelivery::Direct) | None => false,
    }
}

#[cfg(test)]
mod prompt_delivery_tests {
    /// A single submit key per kind must cover idle and busy composers;
    /// selecting Enter for busy Codex would steer its current turn instead.
    /// Direct agents take prompts as protocol turns. Every other kind
    /// is checked to have no route, so a kind added to `AgentKind` cannot gain
    /// prompt delivery without this test naming it.
    #[test]
    fn prompt_strategies_pin_the_verified_submit_keys_and_supported_kinds() {
        use super::{AgentKind, PromptDelivery, prompt_delivery};
        for &kind in AgentKind::ALL {
            let expected = match kind {
                AgentKind::Claude => Some(PromptDelivery::Typed { submit: b"\r" }),
                AgentKind::Codex => Some(PromptDelivery::Typed { submit: b"\t" }),
                AgentKind::ClaudeDirect | AgentKind::CodexDirect | AgentKind::AntigravityAcp => {
                    Some(PromptDelivery::Direct)
                }
                _ => None,
            };
            assert_eq!(prompt_delivery(kind), expected, "{kind:?}");
        }
    }
}

pub(crate) mod antigravity;
pub(crate) mod claude;
pub(crate) mod codex;
pub(crate) mod goose;
pub(crate) mod grok;
mod muse;
pub(crate) mod omp;
pub(crate) mod persistent_hooks;
/// The hook files the local uninstall names as left behind (R-S2GM6).
pub use persistent_hooks::existing_places as existing_persistent_hooks;
/// The drift tests' view of persistent hook setup; see the function's own docs.
#[cfg(feature = "test-seams")]
pub use persistent_hooks::planned_paths_for_test as persistent_hook_paths_for_test;
pub(crate) mod pi;
mod records;
pub(crate) mod report_pin;
#[cfg(test)]
mod screen_fixtures;
pub(crate) mod screen_reader;
/// The drift tests' view of the screen readers: what a live screen reads as, whether that reading rests on recognized
/// content, and which kinds and harnesses have screen and workspace-trust rules to check; see the items' own docs.
#[cfg(feature = "test-seams")]
pub use screen_reader::{
    Reading, ScreenState, has_screen_rules_for_test, read_screen_for_test,
    recognizes_trust_prompt_for_test,
};
/// The drift tests' view of the permission-footer readers: which footers each harness has a reader for, and the reading
/// the sampler takes from a screen; see the items' own docs.
#[cfg(feature = "test-seams")]
pub use screen_reader::{
    StatusLineYoloSupport, status_line_yolo_for_test, status_line_yolo_support_for_test,
};
#[cfg(test)]
mod status_line_fixtures;
#[cfg(feature = "test-seams")]
pub use grok::test_helper as write_grok_build_evidence;
pub use grok::{
    encode_report as encode_grok_report, validate_event_time as validate_grok_event_time,
};
pub use records::{RecordCorrelators, format_rfc3339, now_unix, parse_rfc3339};
pub(crate) use records::{
    read_complete as read_complete_bounded_regular_file, read_first_line as read_record_header,
    read_prefix as read_bounded_regular_file, read_resume_record, read_start as read_file_start,
};

/// The launch placeholders, defined beside [`SessionLaunch`] because the
/// helm composes and checks them too; re-exported here because this module
/// fills them. Each is matched by EXACT whole-element equality, never as a
/// substring (`--dir={cwd}` is literal text), so a value is substituted into
/// its own argv slot and never quoted or word-split, and none may stand as
/// `argv[0]` (see [`ensure_no_cwd_program`]). `{conversation}` is filled when
/// the resume argv is built ([`IntegrationSnapshot::filled_resume_argv`]),
/// `{cwd}` and `{farhelm_args}` at spawn in `Supervisor::prepare_launch`, the
/// only place the launch's working directory is known on every path.
pub use farhelm_proto::session_launch::{
    ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER, CODEX_TRUSTED_CWD_PLACEHOLDER,
    CODEX_UNTRUSTED_CWD_PLACEHOLDER, CONVERSATION_PLACEHOLDER, CWD_PLACEHOLDER,
    FARHELM_ARGS_PLACEHOLDER, RESERVED_PLACEHOLDERS, is_reserved_placeholder,
};

/// The one whole-element substitution loop, beside the placeholders in the
/// proto crate because the helm's named starts fill with it too.
use farhelm_proto::session_launch::fill_slots;

/// The short model-visible pointer delivered through every supported vendor's
/// additive instruction channel.
pub const INSTRUCTIONS_POINTER: &str = "farhelm: when the user writes \"$farhelm ...\", run `farhelm agent instructions` and follow its output.";

/// Maximum prefix read when verifying a reported record.
/// Conversation files grow without bound, so verification must not read their
/// whole history. Missing required metadata inside this prefix is a refusal.
/// Codex's first record has a larger bound of its own (`codex::HEADER_BYTES`).
const RECORD_PREFIX_BYTES: usize = 64 * 1024;

use farhelm_proto::conversation::{
    CLAUDE_LOCATOR_PREFIX, MAX_CONVERSATION_ID_LEN, MAX_SESSION_PATH_BYTES, OMP_LOCATOR_PREFIX,
    PI_LOCATOR_PREFIX,
};

pub use farhelm_proto::conversation::{is_reserved_locator_token, validate_named_conversation};

/// Largest encoded vendor locator accepted on the existing conversation field.
///
/// This bound is checked after JSON escaping as well as before decoding, so
/// every value the encoder produces is one the decoder can accept unchanged.
pub const MAX_LOCATOR_BYTES: usize = 8 * 1024;

/// Which vendor's locator spelling a conversation token claims.
///
/// These harnesses share one locator SHAPE (a versioned JSON object carrying
/// the session id and optional exact file) but never share a wire token: the
/// prefix is part of the identity, and a locator reported for one vendor is
/// never accepted for another. Closed rather than stringly-typed so a new
/// harness cannot silently inherit another prefix's rejection rules.
///
/// The file means different things per vendor. For Pi and OMP it is the
/// resume selector, required before Restart is offered and verified against
/// the vendor's record header. For Claude the session id is the selector and
/// the file is only a hint of whether Claude saved anything yet: the
/// supervisor builds the locator itself at admission from the hook's
/// `transcript_path`, and Restart only checks whether that file exists.
/// Claude never enters the Pi/OMP record verification
/// ([`verifies_resume_target`] stays false for it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocatorVendor {
    Pi,
    Omp,
    Claude,
}

#[warn(clippy::wildcard_enum_match_arm)]
impl LocatorVendor {
    /// The exact wire prefix this vendor's locators carry. Pi's bytes are
    /// frozen by every database already holding them; OMP's mirror the shape.
    pub(crate) fn prefix(self) -> &'static str {
        match self {
            LocatorVendor::Pi => PI_LOCATOR_PREFIX,
            LocatorVendor::Omp => OMP_LOCATOR_PREFIX,
            LocatorVendor::Claude => CLAUDE_LOCATOR_PREFIX,
        }
    }

    /// This module's stable spelling of the vendor for human-facing messages —
    /// deliberately not a protocol surface (see [`kind_name`]).
    pub(crate) fn name(self) -> &'static str {
        match self {
            LocatorVendor::Pi => "Pi",
            LocatorVendor::Omp => "OMP",
            LocatorVendor::Claude => "Claude",
        }
    }
}

/// A vendor's exact durable resume target, carried inside the existing
/// conversation column because the vendor needs both values to resume without
/// a scan. One shape for every locator-reporting vendor; the vendor lives in
/// the token's prefix, never in the JSON body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionLocator {
    pub version: u8,
    pub session_id: String,
    pub session_file: Option<String>,
}

/// Encode a validated locator with an unmistakable versioned vendor prefix.
pub fn encode_locator(vendor: LocatorVendor, locator: SessionLocator) -> anyhow::Result<String> {
    validate_locator(vendor, &locator)?;
    let encoded = format!("{}{}", vendor.prefix(), serde_json::to_string(&locator)?);
    if encoded.len() > MAX_LOCATOR_BYTES {
        anyhow::bail!("{} locator exceeds its encoded byte bound", vendor.name());
    }
    Ok(encoded)
}

/// Decode the only conversation-token form accepted for `vendor`'s sessions.
pub fn parse_locator(vendor: LocatorVendor, value: &str) -> anyhow::Result<SessionLocator> {
    if value.len() > MAX_LOCATOR_BYTES {
        anyhow::bail!("{} locator exceeds its encoded byte bound", vendor.name());
    }
    let json = value
        .strip_prefix(vendor.prefix())
        .ok_or_else(|| anyhow::anyhow!("not a {} locator", vendor.name()))?;
    // JSON allows whitespace such as a newline between tokens, but the
    // accepted string itself is stored and logged, so a raw control
    // character would split supervisor log lines. Genuine reports are
    // compact JSON (as `encode_locator` produces) and never contain one.
    if json.chars().any(char::is_control) {
        anyhow::bail!("{} locator contains control characters", vendor.name());
    }
    let locator: SessionLocator = serde_json::from_str(json)?;
    validate_locator(vendor, &locator)?;
    Ok(locator)
}

/// Enforce the parts of a vendor locator that are safe to store before touching
/// the exact file named by it at restart time.
fn validate_locator(vendor: LocatorVendor, locator: &SessionLocator) -> anyhow::Result<()> {
    if locator.version != 1 {
        anyhow::bail!("{} locator version is not supported", vendor.name());
    }
    if !is_plausible_conversation_id(&locator.session_id) {
        anyhow::bail!("{} session id is not plausible", vendor.name());
    }
    if let Some(path) = &locator.session_file
        && (path.len() > MAX_SESSION_PATH_BYTES
            || !Path::new(path).is_absolute()
            || path.chars().any(char::is_control))
    {
        anyhow::bail!(
            "{} session file is not a bounded absolute text path",
            vendor.name()
        );
    }
    Ok(())
}

/// One agent's knowledge of itself: where its conversation records live,
/// how to read them, how a resume is invoked, and what its screen looks
/// like when it is waiting for a human — the kind seam of this module's
/// `INTERNALS.md`.
///
/// Object-safe and implemented by unit structs with `'static` instances
/// ([`integration_for`]) because there is nothing per-session to carry: a
/// session's own state (cwd, captured identity, sampled
/// tail) lives with the session, and what remains here is pure per-KIND
/// knowledge.
///
/// Every method is required so each kind makes its capture and resume
/// policy explicit. Status recognition is
/// not part of this trait; a kind's screen reader lives in
/// [`screen_reader`], so a kind can have one without an integration and the
/// reverse.
pub trait AgentIntegration: Send + Sync {
    /// Parse the bounded header of an exact reported record.
    ///
    /// Pi and OMP use this seam to verify their file locators; kinds without that
    /// verification return no record. Invalid required metadata is an error. The
    /// prefix can end mid-line, so parsers must tolerate an incomplete final line.
    fn parse_record(&self, text: &str) -> anyhow::Result<Option<RecordCorrelators>>;

    /// Whether the first complete record is a supported prelude to the header.
    ///
    /// Only the integration may authorize reading a second line: OMP permits
    /// one validated title slot, while Pi requires the session header first.
    /// This is pure format recognition, not proof of a conversation identity.
    fn record_header_has_prelude(&self, first_line: &str) -> bool;

    /// Command-line elements that make THIS launch report its conversation
    /// identity through `farhelm internal hook`, supplied in `{farhelm_args}`
    /// or appended by `legacy_hook_injection` for older sessions. Empty
    /// means "this kind does not use this hook form". Some such kinds use a
    /// different exact reporter; only integrations with a record root may
    /// fall back to scanning.
    ///
    /// Must be PURE: no I/O, no environment reads, and in particular no
    /// consulting the `FARHELM_AGENT_HOOKS` opt-out ([`AgentHooks`]) — the
    /// caller applies that policy before ever calling this method, so an
    /// implementation cannot be asked twice whether its kind is allowed to
    /// be hooked.
    ///
    /// `hook_exe` is the ALREADY-RESOLVED absolute path of the farhelm
    /// binary, as a `str` rather than a [`Path`]: every implementation
    /// embeds it in a vendor's own quoting syntax via `shell_words::quote`,
    /// which only accepts `&str`, so the caller resolves the path to a
    /// `String` once (where the supervisor is constructed) rather than
    /// making every implementation repeat the same fallible
    /// `Path`-to-`str` conversion. Fallible, not lossy: `Path::to_str`
    /// returns `None` for a non-UTF-8 path rather than substituting
    /// replacement characters, so nothing here ever embeds a mangled path
    /// in a vendor's config. A non-UTF-8 `farhelm_exe` is therefore not
    /// this method's problem at all: a supervisor refuses to start on one
    /// (R-039HR), and the hook policy's
    /// `exe` being `None` makes the caller skip this method and log why.
    ///
    /// The policy selects whether the embedded command gets
    /// `--announce`, which makes the hook print one pointer line the agent
    /// reads (`farhelm`'s `hook::POINTER_LINE`). It is a parameter for the
    /// same reason `hook_exe` is one — the policy is resolved once at
    /// supervisor startup and handed down — and it rides INSIDE the
    /// vendor's own quoting rather than beside it, so it cannot be
    /// appended by a caller after the fact. A kind whose hook needs launch
    /// inputs it cannot represent returns a reason to log instead of a tail.
    fn hook_argv(
        &self,
        _hook_exe: &str,
        _policy: &HookPolicy<'_>,
    ) -> Result<Vec<String>, &'static str> {
        Ok(Vec::new())
    }

    /// This kind's whole launch-time hook decision: whether and how to
    /// rewrite `argv` so the launch reports its conversation identity, and
    /// what to log about it.
    ///
    /// Pure, like [`AgentIntegration::hook_argv`]: every policy input
    /// (the `FARHELM_AGENT_HOOKS` verdict, the executable path, the vendor
    /// extension artifact, the instructions setting) arrives resolved in
    /// `policy`, and the log line is returned rather than written, so the
    /// caller (`service::core`'s `legacy_hook_injection`) owns the one place
    /// that traces it. Each kind keeps its own check order: Goose, Pi, and
    /// OMP check the invocation's shape before the opt-out, and Goose
    /// rewrites a resume even with hooks off; Claude, Codex, Muse, and Grok share
    /// [`inject_hook_argv_tail`]. Required so a new kind states its
    /// decision rather than inheriting another kind's.
    fn inject_hooks(&self, argv: Vec<String>, policy: &HookPolicy<'_>) -> HookInjection;

    /// What `{farhelm_args}` expands to for a launch of this kind: the
    /// launch integration arguments, including conversation reporting and
    /// the instructions pointer, plus the settings its reporter reads from
    /// the environment once an argument has turned it on. Codex also gets
    /// `--no-daemon`, and a declared Grok command `--no-leader`, when hooks
    /// are off: process ownership is independent of reporting.
    ///
    /// The launch says where the arguments go, by where it put the
    /// placeholder, and `phase` says which of its commands is starting.
    /// The caller checks [`settings_flag_conflict`] separately (R-ESR6G).
    /// Environment variables never turn integration on
    /// (R-SRHNS: every process the agent starts inherits them, nested
    /// agents included); the one exception is Goose, whose reporter
    /// extension is persisted in its own session and can only be switched
    /// off on resume through the environment. Pure like
    /// [`AgentIntegration::inject_hooks`]: the caller logs and applies the
    /// result. Legacy sessions never reach this; they keep
    /// [`AgentIntegration::inject_hooks`].
    fn farhelm_args(&self, phase: LaunchPhase, policy: &HookPolicy<'_>) -> FarhelmArgs;
}

/// Which of a launch's two commands a spawn runs. Only Goose's arguments
/// differ between them: its reporter extension, once added, persists in the
/// resumed session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchPhase {
    Start,
    Resume,
}

/// One spawn's expansion of `{farhelm_args}`. The arguments can include
/// process ownership flags even when the launch gets no reporter. Only
/// `hooked` tells the caller whether this expansion arms the hook tripwire.
pub struct FarhelmArgs {
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub hooked: bool,
    pub log: HookLog,
    /// The per-launch configuration file `args` names, which the launch
    /// shim must write before exec (`LaunchSpec::profile`), or `None` when the
    /// arguments name none. Only Codex has one today, and only when it has
    /// something to carry (R-ZW5KV's `--no-daemon` alone needs none).
    pub profile: Option<crate::launch::LaunchProfile>,
    /// How to ask the agent where its configuration home is, so the shim
    /// writes `profile` where the agent will read it ([`HomeProbeRecipe`]).
    /// Meaningful only beside a `profile`; `None` writes it into the login
    /// shell's home without asking. With one, a probe that gets no answer
    /// fails the launch rather than guessing that home.
    pub home_probe: Option<HomeProbeRecipe>,
}

/// The integration's half of a launch's home probe (`launch::HomeProbe`):
/// what to run after the program and what to say to it. The supervisor's
/// launch composition supplies the other half, the program itself (with the
/// launch's raw wrapper prefix, when it has one), because only it knows the
/// composed command (`service::core`'s `home_probe_argv`). Only a structured
/// launch uses the recipe. A command launch declares no executable (R-V7NRR),
/// so it has no known program to probe and gets none (R-3E2NR).
///
/// Plain data so shared code never asks which harness it is probing
/// (R-48XTJ). Codex's recipe, and why it is safe to run, is
/// `codex::home_probe`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeProbeRecipe {
    /// The words after the program, in place of every argument the launch
    /// itself passes: the probe never gets the agent's flags, prompt or
    /// `{farhelm_args}`.
    pub arguments: Vec<String>,
    /// The one request line written to the probe's stdin.
    pub request: String,
    /// The JSON pointer naming the home in the response line.
    pub home_pointer: String,
    /// The agent's name for people, for the launch failure the shim reports
    /// when the probe gives no answer (`launch::HomeProbe::agent_name`).
    pub agent_name: String,
    /// What a person can do when the probe gives no answer, which ends that
    /// launch failure (`launch::HomeProbe::advice`): the integration knows
    /// what its program has to pass through, the shim does not.
    pub advice: String,
}

impl FarhelmArgs {
    /// Without an integration, the declaration alone decides what goes
    /// in the slot. OpenCode 2.x defaults to a shared service that can run
    /// a tool command under a different session. Keep it in this session
    /// even when hooks are off.
    ///
    /// An active integration supplies its own arguments and never gets
    /// here. A registered custom agent with reporting off does.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn without_integration(harness: Option<LaunchHarness>) -> Self {
        let Some(harness) = harness else {
            return Self::none();
        };
        match harness {
            LaunchHarness::OpenCode => Self {
                args: vec!["--standalone".into()],
                ..Self::none()
            },
            LaunchHarness::Antigravity
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Bash
            | LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::Cursor
            | LaunchHarness::Goose
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Muse
            | LaunchHarness::Omp
            | LaunchHarness::Pi
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => Self::none(),
        }
    }

    /// An empty slot with no reporter settings or skip to log.
    pub(crate) fn none() -> Self {
        FarhelmArgs {
            args: Vec::new(),
            env: Vec::new(),
            hooked: false,
            log: HookLog::Silent,
            profile: None,
            home_probe: None,
        }
    }

    /// Nothing added, with the reason logged: a skip that silently degrades
    /// identity capture.
    pub(crate) fn skipped(reason: HookRefusal) -> Self {
        FarhelmArgs {
            log: HookLog::Skipped(reason),
            ..FarhelmArgs::none()
        }
    }
}

/// Whether adding the hook would compete with the user's `--settings`
/// (R-ESR6G). A refusal selects the notice about Claude keeping only the
/// last such flag. The caller supplies literal words after any structured
/// wrapper prefix. Legacy launches have separate refusal rules (R-KRQ5X).
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn settings_flag_conflict(kind: AgentKind, argv: &[String]) -> Option<HookRefusal> {
    match kind {
        AgentKind::Claude => claude::hook_refusal(argv),
        AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Codex
        | AgentKind::Custom
        | AgentKind::Generic
        | AgentKind::Goose
        | AgentKind::Grok
        | AgentKind::Muse
        | AgentKind::Omp
        | AgentKind::Pi => None,
    }
}

/// Grok's option for a backend of its own.
const GROK_PRIVATE_BACKEND: &str = "--no-leader";

/// Whether a declared command gets Farhelm's `--no-leader`. It goes without in
/// two cases, and then runs as it did before Farhelm passed the option, with
/// Restart only if its Grok has a private backend anyway (R-SJG9F):
///
/// - It already tells its Grok which backend to use, with `--no-leader` or its
///   opposite, `--leader`. Grok refuses to start with both, and someone who
///   asked for the shared backend keeps a command that works.
/// - The slot comes after Grok's bare `--`, so the option would become part of
///   the prompt.
///
/// Only that Grok's own words count ([`grok_command_options`]). A program with
/// another name, such as a script that runs Grok, can't be read, so Farhelm
/// adds its option there and a `--leader` inside makes Grok refuse to start.
fn grok_command_needs_a_backend(source: &str) -> bool {
    grok_command_options(source).is_none_or(|options| {
        let picks_one = options.iter().any(|word| {
            word == GROK_PRIVATE_BACKEND || word == "--leader" || word.starts_with("--leader=")
        });
        !picks_one && options.iter().any(|word| word == FARHELM_ARGS_PLACEHOLDER)
    })
}

/// The options that may be for the Grok that gets Farhelm's arguments in a
/// declared command: the words after any word before Farhelm's slot that names
/// `grok`, each time up to a bare `--`. `None` when none does.
///
/// The slot is one of these words unless it comes after that `--`, where Grok
/// would read whatever fills it as prompt text.
///
/// Any such word, because Farhelm can't always tell which one is the program.
/// An earlier one can be a wrapper's value (`wrap --cd /work/grok grok --leader …`)
/// and a later one the value of Grok's own option (`grok --leader --rules grok …`).
///
/// So this can read too much, such as the wrapper's `--leader` in
/// `wrap --label grok --leader grok …`. The worst that does is leave the
/// command without Restart or Farhelm's instructions, as before. Reading too
/// little would keep Grok from starting or replace the user's own rules.
///
/// Where the program is known ([`grok_program`]), its own `--` ends the
/// search, and a later `grok` is a word of the prompt. Options of a wrapper
/// before the first such word, and words elsewhere in the script, are left out.
/// So are the values of a leading `env`, whatever program it runs.
fn grok_command_options(source: &str) -> Option<Vec<String>> {
    let words = farhelm_proto::command_shell::command_holding(source, FARHELM_ARGS_PLACEHOLDER)
        .unwrap_or_default();
    let start = program_start(&words);
    let program = start.and_then(|start| grok_program(&words, start));
    let mut options: Option<Vec<String>> = None;
    let mut before_slot = true;
    let mut after_grok = false;
    for (index, word) in words.into_iter().enumerate() {
        // A folder such as `/work/grok` that `env` is told to start in is no
        // Grok, whether `env` then runs Grok itself or a script.
        if start.is_some_and(|start| index < start) {
            continue;
        }
        if word == "--" {
            if program.is_some_and(|program| program < index) {
                break;
            }
            after_grok = false;
            continue;
        }
        before_slot &= word != FARHELM_ARGS_PLACEHOLDER;
        let maybe_grok = before_slot && names_grok(&word);
        if after_grok || maybe_grok {
            let options = options.get_or_insert_default();
            if after_grok {
                options.push(word);
            }
        }
        after_grok |= maybe_grok;
    }
    options
}

/// Whether a word of a command is a path or name of the `grok` program.
fn names_grok(word: &str) -> bool {
    word.rsplit('/').next() == Some("grok")
}

/// Which word of a declared command is the program it starts, looking past a
/// leading `env`. It can still be a wrapper. `None` when `env` has an option
/// that isn't known ([`env_program`]).
fn program_start(words: &[String]) -> Option<usize> {
    if farhelm_proto::yolo::is_env_program(words.first()?) {
        env_program(words)
    } else {
        Some(0)
    }
}

/// Which word of a declared command is the Grok it runs, where that is
/// certain enough to treat the next bare `--` as Grok's own: the program at
/// `start` ([`program_start`]), or else a `grok` directly after a `--`, which
/// is how wrappers mark where the command they run starts.
///
/// The second kind is a guess, so the words before it still count as possible
/// options: in `nice grok --leader -- grok` the first one runs.
fn grok_program(words: &[String], start: usize) -> Option<usize> {
    if names_grok(words.get(start)?) {
        return Some(start);
    }
    (start + 1..words.len()).find(|&index| words[index - 1] == "--" && names_grok(&words[index]))
}

/// Which word is the program that a leading `env` runs, past its options and
/// assignments. `None` for an option not listed here, since whether the next
/// word is its value isn't known then.
fn env_program(words: &[String]) -> Option<usize> {
    let mut next = 1;
    loop {
        match words.get(next)?.as_str() {
            "--" | "-" => {
                next += 1;
                break;
            }
            "-i" | "--ignore-environment" | "-v" | "--debug" => next += 1,
            "-u" | "-C" | "--unset" | "--chdir" => next += 2,
            word if ["--unset=", "--chdir=", "-u", "-C"]
                .iter()
                .any(|option| word.starts_with(option)) =>
            {
                next += 1;
            }
            word if word.starts_with('-') => return None,
            _ => break,
        }
    }
    while words.get(next)?.contains('=') {
        next += 1;
    }
    // Some versions read more options after a lone `-`.
    (!words[next].starts_with('-')).then_some(next)
}

/// Grok's option for text added to the system prompt of a conversation it
/// creates. Grok saves that text with the conversation and ignores the
/// option when resuming it. `--append-system-prompt` is another name for it.
const GROK_RULES: &str = "--rules";

/// Whether the launch's own words leave no place for Farhelm's instructions
/// argument, so that it goes without them (R-ANJE2).
///
/// Only Grok is checked. Its argument can do harm in two ways:
///
/// - It keeps only the last `--rules` it is given, and Farhelm's usually comes
///   last. New Custom flags can't hold that option (R-QTED7), but a declared
///   command can, and so can a launch saved before Farhelm passed any. Those
///   rules are the user's, and Farhelm's would silently replace them.
/// - After a bare `--` the option is prompt text. The helm now puts the slot
///   before a `--` in Custom flags (R-DHX8N), but a launch saved before that
///   has it after the user's own words, and a declared command can too. The
///   stored command stays as it is, and the slot stays empty, as it was before
///   Farhelm passed Grok anything.
///
/// `agent_words` is the command after any structured wrapper prefix.
/// `declared_command` is the user's own Bash source, where only the words of
/// its Grok count ([`grok_command_options`]).
///
/// OMP and Pi take the text in an option too. Their launches get it without a
/// check, as they always have.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn leaves_out_instructions(
    kind: AgentKind,
    agent_words: &[String],
    declared_command: Option<&str>,
) -> bool {
    match kind {
        AgentKind::Grok => {
            let is_rules = |word: &String| {
                matches!(
                    word.split('=').next(),
                    Some(GROK_RULES | "--append-system-prompt")
                )
            };
            let is_slot = |word: &String| word == FARHELM_ARGS_PLACEHOLDER;
            match declared_command {
                Some(source) => grok_command_options(source).is_some_and(|options| {
                    options.iter().any(is_rules) || !options.iter().any(is_slot)
                }),
                None => {
                    let end = agent_words.iter().position(|word| word == "--");
                    let (options, operands) =
                        agent_words.split_at(end.unwrap_or(agent_words.len()));
                    options.iter().any(is_rules) || operands.iter().any(is_slot)
                }
            }
        }
        AgentKind::Antigravity
        | AgentKind::Claude
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Codex
        | AgentKind::Custom
        | AgentKind::Generic
        | AgentKind::Goose
        | AgentKind::Muse
        | AgentKind::Omp
        | AgentKind::Pi => false,
    }
}

/// What to check when a launch-argument hook stayed silent. A wrapper
/// can add a flag that was invisible at spawn (R-TPNTJ). Grok Build's warning
/// has words of its own (`hook_silent_text`).
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn custom_command_hook_advice(kind: AgentKind) -> &'static str {
    match kind {
        AgentKind::Claude => {
            "check that it passes on {farhelm_args} and doesn’t include its own --settings"
        }
        AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Codex
        | AgentKind::Custom
        | AgentKind::Generic
        | AgentKind::Goose
        | AgentKind::Grok
        | AgentKind::Muse
        | AgentKind::Omp
        | AgentKind::Pi => "check that it passes on `{farhelm_args}`",
    }
}

/// The hook portion of `{farhelm_args}` for kinds with a tail from
/// [`AgentIntegration::hook_argv`] (Claude, Muse, Grok; Codex carries its hooks in a profile instead): the
/// opt-out, then the executable path, then the tail. The caller checks
/// [`settings_flag_conflict`] before requesting the expansion. Only
/// `legacy_hook_injection` needs to find a safe place to append it (R-KRQ5X).
fn hook_tail_args(
    integration: &dyn AgentIntegration,
    kind: AgentKind,
    policy: &HookPolicy<'_>,
) -> FarhelmArgs {
    if !policy.hooks.allows(kind) {
        return FarhelmArgs::skipped(HOOKS_DISABLED_REASON);
    }
    let Some(exe) = policy.exe else {
        return FarhelmArgs::skipped(EXE_NOT_UTF8_REASON);
    };
    let tail = match integration.hook_argv(exe, policy) {
        Ok(tail) => tail,
        Err(reason) => return FarhelmArgs::skipped(HookRefusal::Other(reason)),
    };
    // Grok reports through its own configured callbacks and has no tail;
    // claiming it hooked would arm the tripwire against nothing. Its
    // integration adds its other arguments to this result.
    if tail.is_empty() {
        return FarhelmArgs::none();
    }
    FarhelmArgs {
        args: tail,
        env: Vec::new(),
        hooked: true,
        log: HookLog::Injected,
        profile: None,
        home_probe: None,
    }
}

/// The one `--append-system-prompt` value Pi and OMP get when the launch announces instructions, and the one `--rules`
/// value Grok gets: the pointer, then the launch's extra instructions after a blank line. One value because OMP and Grok
/// keep only the last such flag. Shared by the
/// new launches' expansion and the legacy injections, so a session created before launch kinds gets the same text.
pub(crate) fn appended_instructions(policy: &HookPolicy<'_>) -> String {
    instructions_with(policy.extra_instructions)
}

/// The instructions pointer followed, after a blank line, by `extra` when
/// there is any: the text every agent that takes appended instructions gets,
/// whether through its command line ([`appended_instructions`]) or, for a
/// directly integrated agent, through its protocol
/// (`service::core::direct_agents`). One function so the two never drift.
pub(crate) fn instructions_with(extra: Option<&str>) -> String {
    match extra {
        Some(extra) => format!("{INSTRUCTIONS_POINTER}\n\n{extra}"),
        None => INSTRUCTIONS_POINTER.to_string(),
    }
}

/// `{farhelm_args}` for the kinds that load Farhelm's reporter extension
/// (Pi, OMP): the extension and, when announcing, the instructions pointer
/// (with any extra instructions, [`appended_instructions`]) as arguments, and the executable the reporter calls in `exe_env_var`.
/// The same for start and resume, because these agents load extensions per
/// process.
pub(crate) fn reporter_extension_args(
    kind: AgentKind,
    policy: &HookPolicy<'_>,
    unavailable: HookRefusal,
    exe_env_var: &str,
) -> FarhelmArgs {
    if !policy.hooks.allows(kind) {
        return FarhelmArgs::skipped(HOOKS_DISABLED_REASON);
    }
    let Some(exe) = policy.exe else {
        return FarhelmArgs::skipped(EXE_NOT_UTF8_REASON);
    };
    let Some(extension) = policy.vendor_extension else {
        return FarhelmArgs::skipped(unavailable);
    };
    let mut args = vec!["-e".to_string(), extension.to_string()];
    if policy.instructions.announces() {
        args.extend([
            "--append-system-prompt".to_string(),
            appended_instructions(policy),
        ]);
    }
    FarhelmArgs {
        args,
        env: vec![(exe_env_var.to_string(), exe.to_string())],
        hooked: true,
        log: HookLog::Silent,
        profile: None,
        home_probe: None,
    }
}

/// The resolved launch-time inputs a hook decision works within (see
/// [`AgentIntegration::inject_hooks`]).
pub struct HookPolicy<'a> {
    /// The `FARHELM_AGENT_HOOKS` setting. Carried whole rather than as a
    /// precomputed verdict so each kind consults it at the same point in its
    /// own check order as it always has (Goose, Pi, and OMP only after their
    /// shape checks).
    pub hooks: &'a AgentHooks,
    /// Whether an injected hook should announce the instructions pointer.
    pub instructions: AgentInstructions,
    /// The farhelm executable path, or `None` when there is none as text to
    /// embed in a vendor's configuration. A supervisor refuses to start on a
    /// path that is not valid UTF-8, so it always passes one; `None` is this
    /// layer's own contract (inject no hook), kept for callers and tests.
    pub exe: Option<&'a str>,
    /// The materialized reporter extension for kinds that load one (Pi,
    /// OMP), or `None` when it is unavailable or the kind has none.
    pub vendor_extension: Option<&'a str>,
    /// The managed Codex provider descriptor from the same snapshot as the child environment.
    pub codex_endpoint: Option<&'a crate::recipe_credentials::CodexEndpoint>,
    /// The Farhelm session id, which can be named on a per-launch hook command.
    pub session_id: &'a str,
    /// The supervisor socket from the launch spec, if it can be represented in vendor configuration.
    /// Muse needs its parent directory even when the agent scrubs the hook's environment.
    pub supervisor_socket: Option<&'a str>,
    /// Instructions the helm sent with this launch, delivered after the instructions pointer, or `None`. Given only
    /// where the pointer is ([`AgentInstructions::announces`]), so `FARHELM_AGENT_INSTRUCTIONS=off` withholds both, and
    /// only at the start of a session's conversation, never by a turn-end hook. Each kind delivers them inline in its
    /// own launch (a hook flag, an environment variable, or the system prompt it already appends), so no separate
    /// instructions file is ever written and a repeated or delayed start hook still prints them. Codex's hook flag
    /// sits in its start hook's command, which lives in the launch's profile file in `$CODEX_HOME` until a Restart or
    /// Delete unlinks it (R-T7RS3).
    pub extra_instructions: Option<&'a str>,
    /// The launch generation this spawn starts, which names any per-launch file the integration asks the shim to
    /// write ([`FarhelmArgs::profile`]): a Restart's new file then never shares a path with the one its predecessor
    /// wrote, which the Restart unlinks.
    pub generation: i64,
    /// The selection's settings this kind carries in its per-launch configuration ([`config_overrides`]): effort and
    /// trust instead of on its command line, Guarded in addition to its flag. Empty for a command launch and for
    /// every kind without such a file.
    pub overrides: &'a ConfigOverrides,
    /// The Bash text of the command being started, when the user wrote it (a launch that declares its agent type),
    /// with its placeholders still in place. `None` for a launch the helm composed. It tells an integration that the
    /// helm had no chance to put a required option into the command, and lets it see one the user put there.
    pub declared_command: Option<&'a str>,
}

/// Settings a structured launch selected that its integration delivers through its per-launch configuration file
/// (today Codex's `--profile`), straight from the stored selection.
///
/// A setting is absent only when the selection did not choose it. Nothing here looks at the command line: a launch an
/// earlier helm stored may also carry a setting there, as a `-c` override for effort or trust, or as the old Guarded
/// flags (`-a on-request -s workspace-write`, plus `-c approvals_reviewer=…` from 0.47.0-rc.6). Codex ranks those
/// command-line words above the profile, and they hold the same values, because the helm compiled both from one
/// selection (`codex::config_overrides`). The one gap is the reviewer of a Guarded launch saved before 0.47.0-rc.6,
/// which the profile then supplies (R-ANTM3). A command launch has no selection, so it gets none (R-V7NRR).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfigOverrides {
    /// The reasoning effort, spelled as the selection stores it.
    pub effort: Option<String>,
    /// The workspace trust choice (`true` trusted, `false` untrusted) and the working directory it applies to,
    /// resolved on the target host as Codex's trust markers are (R-B4ZCE).
    pub workspace_trust: Option<(bool, String)>,
    /// Whether the selection chose Guarded, whose approval and sandbox settings the configuration carries for every
    /// conversation in the agent's process. This is in addition to the Guarded flag on the command line, which for
    /// Codex covers only the conversation the launch opens (R-ANTM3, `codex::GUARDED_LINES`).
    pub guarded: bool,
}

impl ConfigOverrides {
    /// No overrides: the value for a command launch, a non-Codex kind, and legacy injection. A constant so a policy
    /// can borrow it for `'static`.
    pub const NONE: Self = Self {
        effort: None,
        workspace_trust: None,
        guarded: false,
    };
}

/// What a structured launch's selection asks its integration to carry in configuration rather than in argv, for a
/// spawn in `cwd` ([`ConfigOverrides`]). Exhaustive per harness so a new harness decides whether it has such settings.
///
/// Reads only the stored selection, never the command (R-V7NRR, R-7PZ55). Resolving the trusted directory touches the
/// filesystem, so this runs at spawn, on the target host.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn config_overrides(
    selection: Option<&farhelm_proto::LaunchSelection>,
    cwd: &str,
) -> ConfigOverrides {
    let Some(selection) = selection else {
        return ConfigOverrides::NONE;
    };
    match selection.harness {
        LaunchHarness::Codex => codex::config_overrides(selection, cwd),
        // No other harness has a per-launch configuration file, so none carries effort, trust or Guarded settings in
        // one. Their Guarded is a command-line flag set or a protocol mode alone (R-ANTM3).
        LaunchHarness::Antigravity
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Bash
        | LaunchHarness::Claude
        | LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Muse
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Pi
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => ConfigOverrides::NONE,
    }
}

/// Disabling hooks never warrants a notice. Whether that also silenced
/// tracking is a separate question for [`AgentHooks::silences`].
pub(crate) const HOOKS_DISABLED_REASON: HookRefusal =
    HookRefusal::Quiet("disabled by FARHELM_AGENT_HOOKS");

/// The skip reason for a farhelm executable path that is not UTF-8. A
/// supervisor refuses to start on such a path, so a live launch never hits
/// it; named so that it, too, stays out of session notifications.
pub(crate) const EXE_NOT_UTF8_REASON: HookRefusal =
    HookRefusal::Quiet("farhelm executable path is not utf-8");

// The legacy injector and slot expansion have different argv rules but
// need the same extension, so either can explain the same missing file.
const PI_UNAVAILABLE: HookRefusal = HookRefusal::Tracking(
    farhelm_proto::TrackingSkip::ReporterUnavailable,
    "Pi extension artifact is unavailable",
);
const OMP_UNAVAILABLE: HookRefusal = HookRefusal::Tracking(
    farhelm_proto::TrackingSkip::ReporterUnavailable,
    "OMP extension artifact is unavailable",
);

/// A refusal at the point of injection. Keep log text separate from what
/// Restart can explain. A legacy command's shape can warrant a notice
/// without establishing any of the causes Restart knows about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookRefusal {
    /// Log only. A host opt-out can still explain a missing capture.
    Quiet(&'static str),
    /// Eligible for a notification, with no specific Restart explanation.
    Other(&'static str),
    /// The launch decision identifies a cause independently of notice delivery.
    Tracking(farhelm_proto::TrackingSkip, &'static str),
}

impl HookRefusal {
    /// Diagnostic text for logs, legacy notices and persistent setup failures.
    /// Restart gets its explanation from the typed cause, independent of these words.
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Self::Quiet(reason) | Self::Other(reason) | Self::Tracking(_, reason) => reason,
        }
    }
}

/// A launch may be silent whether it got a hook or went without one.
/// Only a refusal carries evidence about why injection was skipped.
pub enum HookLog {
    /// Nothing: an un-hookable kind or launch shape that is not worth a
    /// line on every launch.
    Silent,
    /// Log the refusal even when no notification is due.
    Skipped(HookRefusal),
    /// "conversation hook flags injected". Only the hook-tail kinds
    /// (Claude, Codex, Muse) log this.
    Injected,
}

/// A hook decision's result: the argv to launch, whether it was HOOKED
/// (what the caller's tripwire records), and what to log.
pub struct HookInjection {
    pub argv: Vec<String>,
    pub hooked: bool,
    pub log: HookLog,
}

impl HookInjection {
    /// The unchanged argv, not hooked, with a skip reason to log.
    pub(crate) fn skipped(argv: Vec<String>, reason: HookRefusal) -> Self {
        HookInjection {
            argv,
            hooked: false,
            log: HookLog::Skipped(reason),
        }
    }

    /// A hooked argv, logged as injected.
    pub(crate) fn injected(argv: Vec<String>) -> Self {
        HookInjection {
            argv,
            hooked: true,
            log: HookLog::Injected,
        }
    }

    /// A hooked argv with no log line: the reporter-extension kinds (Pi,
    /// OMP) have never logged their successful injection, only their skips.
    pub(crate) fn hooked_silently(argv: Vec<String>) -> Self {
        HookInjection {
            argv,
            hooked: true,
            log: HookLog::Silent,
        }
    }
}

/// The hook decision shared by the kinds whose hook is a tail of argv
/// elements from [`AgentIntegration::hook_argv`] (Claude, Codex, Muse, Grok),
/// with `vendor_refusal` as the one kind-specific check.
///
/// The order is the contract: the opt-out, then the executable path, then
/// whether the kind has a tail at all, then a bare `--`, then the vendor's
/// own refusal. A kind whose tail is empty (Grok, which reports through its
/// own configured callbacks) returns silently before the shape checks, so
/// its command is never reported as one Farhelm could not add a hook to.
fn inject_hook_argv_tail(
    integration: &dyn AgentIntegration,
    kind: AgentKind,
    mut argv: Vec<String>,
    policy: &HookPolicy<'_>,
    vendor_refusal: fn(&[String]) -> Option<HookRefusal>,
) -> HookInjection {
    if !policy.hooks.allows(kind) {
        return HookInjection::skipped(argv, HOOKS_DISABLED_REASON);
    }
    let Some(exe) = policy.exe else {
        return HookInjection::skipped(argv, EXE_NOT_UTF8_REASON);
    };
    let tail = match integration.hook_argv(exe, policy) {
        Ok(tail) => tail,
        Err(reason) => return HookInjection::skipped(argv, HookRefusal::Other(reason)),
    };
    // An integration that offers no tail does not use this hook form.
    // Silently, and WITHOUT the injected line: claiming flags were injected
    // when none were would arm the caller's tripwire against a launch that
    // never had this hook to begin with, and every reader of that log line
    // would be chasing a vendor bug that does not exist. Decided BEFORE the
    // shape checks below, so a command those checks would refuse is not
    // reported as a hook Farhelm "could not add" when it never adds one
    // (Grok, which reports through hooks the user installed): that report is
    // a session notification now, and it must be true.
    if tail.is_empty() {
        return HookInjection {
            argv,
            hooked: false,
            log: HookLog::Silent,
        };
    }
    // Plan D4: both vendors take a trailing positional prompt, and a bare
    // `--` turns everything after it into that prompt's text. Appending
    // past one would not configure a hook, it would type our flags at the
    // agent.
    if argv.iter().any(|element| element == "--") {
        return HookInjection::skipped(argv, HookRefusal::Other("invocation contains a bare --"));
    }
    if let Some(reason) = vendor_refusal(&argv) {
        return HookInjection::skipped(argv, reason);
    }
    argv.extend(tail);
    HookInjection::injected(argv)
}

/// Add launch-local reporter controls without persisting them in vendor metadata.
pub(crate) fn with_launch_environment(argv: Vec<String>, assignments: &[String]) -> Vec<String> {
    if argv
        .first()
        .is_some_and(|program| farhelm_proto::yolo::is_env_program(program))
    {
        let mut wrapped = Vec::with_capacity(argv.len() + assignments.len());
        wrapped.push(argv[0].clone());
        wrapped.extend(assignments.iter().cloned());
        wrapped.extend(argv.into_iter().skip(1));
        wrapped
    } else {
        let mut wrapped = Vec::with_capacity(argv.len() + assignments.len() + 1);
        wrapped.push("env".to_string());
        wrapped.extend(assignments.iter().cloned());
        wrapped.extend(argv);
        wrapped
    }
}

/// The shared base command for a vendor callback: Farhelm's own binary, shell-quoted, running `internal hook`.
///
/// This owns the common flags and shell quoting. A vendor can append launch-local inputs, as Muse does for its
/// destination, before serializing the complete command into its own configuration format. `extra` is this launch's
/// extra instructions ([`HookPolicy::extra_instructions`]), carried as `--extra-instructions` only beside
/// `--announce`, so the hook prints them after the pointer; a turn-end hook passes neither. Carried on the command
/// rather than in the environment because Muse scrubs its hooks' environment.
#[warn(clippy::wildcard_enum_match_arm)]
fn hook_command(
    hook_exe: &str,
    instructions: AgentInstructions,
    extra: Option<&str>,
    vendor: farhelm_proto::ReportVendor,
) -> String {
    let vendor = match vendor {
        farhelm_proto::ReportVendor::Claude => "claude",
        farhelm_proto::ReportVendor::Codex => "codex",
        farhelm_proto::ReportVendor::Goose => "goose",
        farhelm_proto::ReportVendor::Pi => "pi",
        farhelm_proto::ReportVendor::Omp => "omp",
        farhelm_proto::ReportVendor::Grok => "grok",
        farhelm_proto::ReportVendor::Antigravity => "antigravity",
        farhelm_proto::ReportVendor::Muse => "muse",
        farhelm_proto::ReportVendor::Custom => "custom",
    };
    // The `--vendor` flag is the report envelope's discriminator, sourced
    // from the vendor-specific entry point rather than inferred from the
    // payload: the hook process proves nothing by carrying it (a child can
    // copy argv), but without it the supervisor cannot tell a Claude
    // report from a Codex one before spending vendor I/O. It rides the
    // injected command line so every private entry point declares its
    // adapter; the Goose helper supplies its value internally instead.
    let mut command = format!(
        "{} internal hook --vendor {vendor}",
        farhelm_proto::text::shell_quote(hook_exe)
    );
    if instructions.announces() {
        command.push_str(" --announce");
        if let Some(extra) = extra {
            command.push_str(" --extra-instructions ");
            command.push_str(&farhelm_proto::text::shell_quote(extra));
        }
    }
    command
}

/// The integration for a kind, or `None` when it has no conversation reporter.
/// Generic deliberately never captures. Each integrated kind explicitly supplies
/// its reporter; naming a kind alone must not advertise capture.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn integration_for(kind: AgentKind) -> Option<&'static dyn AgentIntegration> {
    match kind {
        AgentKind::Claude => Some(&ClaudeIntegration),
        AgentKind::Codex => Some(&CodexIntegration),
        AgentKind::Goose => Some(&GooseIntegration),
        AgentKind::Pi => Some(&PiIntegration),
        AgentKind::Omp => Some(&OmpIntegration),
        AgentKind::Grok => Some(&GrokIntegration),
        AgentKind::Antigravity => Some(&AntigravityIntegration),
        AgentKind::ClaudeDirect | AgentKind::CodexDirect | AgentKind::AntigravityAcp => {
            Some(&DirectAgentIntegration)
        }
        AgentKind::Muse => Some(&MuseIntegration),
        AgentKind::Custom => Some(&CustomIntegration),
        AgentKind::Generic => None,
    }
}

/// Test seam that detects an instructions pointer in a supported start's argv, environment or per-launch profile.
///
/// Both expansions use the same hook inputs so the drift inventory
/// follows the launcher's behavior. Goose carries the setting in its
/// environment, Codex in its profile's start hook. A skipped expansion fails the check because these inputs
/// no longer describe a valid launch for that kind.
#[cfg(any(test, feature = "test-seams"))]
pub fn delivers_instructions(kind: AgentKind) -> bool {
    let Some(integration) = integration_for(kind) else {
        return false;
    };
    let start = |instructions| {
        let expansion = integration.farhelm_args(
            LaunchPhase::Start,
            &HookPolicy {
                hooks: &AgentHooks::All,
                instructions,
                exe: Some("/opt/farhelm"),
                vendor_extension: Some("/state/reporter.ts"),
                codex_endpoint: None,
                session_id: "session-1",
                supervisor_socket: Some("/state/supervisor.sock"),
                extra_instructions: None,
                generation: 1,
                overrides: &crate::agent_kind::ConfigOverrides::NONE,
                declared_command: None,
            },
        );
        if let HookLog::Skipped(reason) = &expansion.log {
            panic!("{kind:?} refused the instructions fixture with {instructions:?}: {reason:?}");
        }
        expansion
    };
    let enabled = start(AgentInstructions::On);
    let disabled = start(AgentInstructions::Off);
    (enabled.args, enabled.env, enabled.profile) != (disabled.args, disabled.env, disabled.profile)
}

/// Whether `kind`'s screen reader reads `screen` (one visible grid, bottom
/// last) as its agent waiting on the user.
///
/// A cross-crate seam for the fake agent fixture (`farhelm-fixtures`),
/// whose replay mode must draw a menu that the real readers classify as
/// waiting; its test pins that contract against the production reader
/// rather than a copy of it. The supervisor itself classifies through the
/// sampler and never calls this.
pub fn reads_as_waiting(kind: AgentKind, screen: &str) -> bool {
    use screen_reader::{SampleCounts, Screen, ScreenState, reader_for};
    let screen = Screen {
        text: screen,
        title: "",
    };
    reader_for(kind)
        .read(SampleCounts::default(), &screen)
        .state
        == ScreenState::Waiting
}

/// Claude reports through injected SessionStart and Stop hooks; the integration
/// supplies the settings argument and the conversation-specific Resume template.
struct ClaudeIntegration;
/// Muse supplies launch-local callbacks; its plain identity is admitted under
/// the shared positional pin rather than verified against vendor records.
struct MuseIntegration;

/// Codex binds an attributed foreground report to its exact root rollout.
/// Directory proximity cannot establish ownership when nested invocations exist.
struct CodexIntegration;

/// Goose reports exact identities; it has no record tree Farhelm may scan.
struct GooseIntegration;

/// Pi reports an exact file locator; it has no record tree Farhelm may scan.
struct PiIntegration;

/// OMP reports an exact file locator; it has no record tree Farhelm may scan.
/// Its session files may open with a rewritable title-slot record before the
/// session header, which is the one header-shape difference from Pi.
struct OmpIntegration;

/// Grok discovers the hook from its configuration and resumes only from an exact verified UUID.
struct GrokIntegration;

/// Antigravity reports from user-installed hooks, independent of launch flags.
struct AntigravityIntegration;

/// A directly integrated agent reports its conversation over its own protocol, which the supervisor speaks, so it
/// takes no launch arguments, no hooks and no record parsing. Its capture lands with the protocol driver.
///
/// [`integration_for`] returns this for such a kind, so every caller that asks only whether a kind is integrated
/// counts it in. That is deliberate (the kind does capture a conversation), and the callers that need a hook-reported
/// record tell it apart by more than that question: the report-only capture refresh passes over its sessions because
/// their conversation is stored with the source `protocol`, never `hook`.
struct DirectAgentIntegration;

impl AgentIntegration for DirectAgentIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    fn farhelm_args(&self, _phase: LaunchPhase, _policy: &HookPolicy<'_>) -> FarhelmArgs {
        FarhelmArgs::none()
    }

    fn inject_hooks(&self, argv: Vec<String>, _policy: &HookPolicy<'_>) -> HookInjection {
        HookInjection {
            argv,
            hooked: false,
            log: HookLog::Silent,
        }
    }

    fn parse_record(&self, _text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        Ok(None)
    }
}

/// Custom agents supply their own reporter. Injecting hooks or expecting a report on a timer
/// would let Farhelm's assumptions about an unfamiliar program affect its terminal.
struct CustomIntegration;

impl AgentIntegration for CustomIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    fn farhelm_args(&self, _phase: LaunchPhase, _policy: &HookPolicy<'_>) -> FarhelmArgs {
        FarhelmArgs::none()
    }

    fn inject_hooks(&self, argv: Vec<String>, _policy: &HookPolicy<'_>) -> HookInjection {
        HookInjection {
            argv,
            hooked: false,
            log: HookLog::Silent,
        }
    }

    fn parse_record(&self, _text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        Ok(None)
    }
}

impl AgentIntegration for GooseIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    fn farhelm_args(&self, phase: LaunchPhase, policy: &HookPolicy<'_>) -> FarhelmArgs {
        goose::farhelm_args(phase, policy)
    }

    fn inject_hooks(&self, argv: Vec<String>, policy: &HookPolicy<'_>) -> HookInjection {
        goose::inject_hooks(argv, policy)
    }

    fn parse_record(&self, _text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        Ok(None)
    }
}

impl AgentIntegration for PiIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    fn farhelm_args(&self, _phase: LaunchPhase, policy: &HookPolicy<'_>) -> FarhelmArgs {
        reporter_extension_args(
            AgentKind::Pi,
            policy,
            PI_UNAVAILABLE,
            crate::launch::PI_REPORTER_EXE_ENV_VAR,
        )
    }

    fn inject_hooks(&self, argv: Vec<String>, policy: &HookPolicy<'_>) -> HookInjection {
        pi::inject_hooks(argv, policy)
    }

    fn parse_record(&self, text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        let first = text
            .lines()
            .next()
            .ok_or_else(|| anyhow::anyhow!("Pi session file has no header"))?;
        let header: serde_json::Value = serde_json::from_str(first)
            .map_err(|_| anyhow::anyhow!("Pi session header is not JSON"))?;
        let object = header
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("Pi session header is not an object"))?;
        if object.get("type").and_then(serde_json::Value::as_str) != Some("session") {
            anyhow::bail!("Pi session header has the wrong record type");
        }
        let conversation = object
            .get("id")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("Pi session header has no string id"))?;
        if !is_plausible_conversation_id(conversation) {
            anyhow::bail!("Pi session header id is not plausible");
        }
        Ok(Some(RecordCorrelators {
            conversation: conversation.to_string(),
            cwd: String::new(),
            created_at: 0,
        }))
    }
}

impl AgentIntegration for GrokIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    /// A command the user wrote gets `--no-leader` here, on start and on
    /// resume, whatever the hook and instruction settings. Without it Grok
    /// hands the work to a backend shared with other sessions, whose commands
    /// and hook reports come from outside this session (R-SJG9F, R-ZWC3B).
    ///
    /// A launch the helm composed gets nothing, because its stored command has
    /// the option already. It can't move here: the stored commands of an
    /// unchanged launch must stay what earlier releases stored
    /// (`grok_build_composes_what_earlier_releases_stored` in the helm).
    ///
    /// Every launch, composed or declared, gets the instructions pointer and
    /// any blocked-agent instruction in `--rules`, because Grok discards what
    /// its hooks print. That follows the instructions setting alone, since it
    /// needs no hook. Grok ignores it when resuming a conversation and keeps
    /// the text that conversation began with. A resume passes it all the same:
    /// a conversation the user then starts with `/new` takes it from the
    /// running process (R-ANJE2). Only Grok Build 2.x gets here, since old
    /// Grok can no longer start.
    ///
    /// Hooks live in a file Grok finds itself, so nothing here counts as
    /// hooked; the hook policy only decides what gets logged.
    fn farhelm_args(&self, _phase: LaunchPhase, policy: &HookPolicy<'_>) -> FarhelmArgs {
        let mut expansion = hook_tail_args(self, AgentKind::Grok, policy);
        if policy
            .declared_command
            .is_some_and(grok_command_needs_a_backend)
        {
            expansion.args.insert(0, GROK_PRIVATE_BACKEND.to_string());
        }
        if policy.instructions.announces() {
            expansion
                .args
                .extend([GROK_RULES.to_string(), appended_instructions(policy)]);
        }
        expansion
    }

    fn inject_hooks(&self, argv: Vec<String>, policy: &HookPolicy<'_>) -> HookInjection {
        inject_hook_argv_tail(self, AgentKind::Grok, argv, policy, |_| None)
    }

    fn parse_record(&self, _text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        Ok(None)
    }
}

impl AgentIntegration for AntigravityIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    fn farhelm_args(&self, _phase: LaunchPhase, _policy: &HookPolicy<'_>) -> FarhelmArgs {
        FarhelmArgs::none()
    }

    fn inject_hooks(&self, argv: Vec<String>, _policy: &HookPolicy<'_>) -> HookInjection {
        HookInjection {
            argv,
            hooked: false,
            log: HookLog::Silent,
        }
    }

    fn parse_record(&self, _text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        Ok(None)
    }
}

/// OMP's known string flags — each consumes the NEXT argv token as its value
/// unconditionally, even a flag-looking one (`OMP/cli/flag-tables.ts`
/// STRING_SETTERS plus the `--profile`/`--alias` profile surface). ONE table
/// backs everything that walks an OMP argv: the resume-template stripper, the
/// create-time delimiter check, and injection's classifier. Three readers of
/// one vendor grammar that must never drift apart — a consumption rule one
/// walker missed would misplace exactly the tokens the others preserved.
pub(crate) const OMP_STRING_FLAGS: &[&str] = &[
    "--cwd",
    "--config",
    "--add-dir",
    "--mode",
    "--provider",
    "--model",
    "--smol",
    "--slow",
    "--plan",
    "--prewalk-into",
    "--plan-yolo-into",
    "--max-time",
    "--service-tier",
    "--api-key",
    "--system-prompt",
    "--append-system-prompt",
    "--provider-session-id",
    "--prompt-cache-key",
    "--session-dir",
    "--models",
    "--tools",
    "--thinking",
    "--export",
    "--fork",
    "--hook",
    "--extension",
    "-e",
    "--trusted-extension",
    "--plugin-dir",
    "--skills",
    "--approval-mode",
    "--profile",
    "--alias",
];

/// OMP's optional-value flags: the next token is consumed only when it looks
/// like a value — not `-`-prefixed, and not empty, because OMP rejects an
/// empty value for these (`OMP/cli/flag-tables.ts` OPTIONAL_FLAGS).
pub(crate) const OMP_OPTIONAL_FLAGS: &[&str] = &["--resume", "-r", "--session"];

/// OMP's known valueless flags: `VALUELESS_FLAGS` plus the short
/// help/version/print/continue aliases.
pub(crate) const OMP_VALUELESS_FLAGS: &[&str] = &[
    "--help",
    "--version",
    "--allow-home",
    "--continue",
    "--from-claude",
    "--from-codex",
    "--no-session",
    "--no-tools",
    "--no-lsp",
    "--no-pty",
    "--hide-thinking",
    "--advisor",
    "--external-thinking",
    "--prewalk",
    "--no-prewalk",
    "--plan-yolo",
    "--print",
    "--print-thoughts",
    "--no-extensions",
    "--no-skills",
    "--no-rules",
    "--no-title",
    "--auto-approve",
    "--yolo",
    "-h",
    "-v",
    "-c",
    "-p",
];

/// How OMP reads one flag's value from the argv that follows it — the arity
/// half of `flagConsumesValue`, with the unknown-flag cases OMP's bootstrap
/// spells out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OmpFlagArity {
    /// Consumes the next token unconditionally, even a flag-looking one.
    String,
    /// Consumes the next token only when it looks like a value.
    Optional,
    /// Consumes nothing.
    Valueless,
    /// A bare long flag the built-in tables do not know: OMP's bootstrap
    /// reads it as a possible extension string flag that consumes a
    /// value-like successor.
    UnknownLong,
    /// An unknown short flag, which consumes nothing.
    UnknownShort,
}

/// One OMP flag occurrence, named the way OMP's own parsers read it.
pub(crate) struct OmpFlagOccurrence<'a> {
    /// The flag's name: for a long option, everything before an inline
    /// `=value`; short flags stay whole (`-r=x` is its own unknown token,
    /// exactly as OMP's restart rewrite leaves it).
    pub name: &'a str,
    /// Whether the token carries its own inline value (`--model=x`).
    pub inline_value: bool,
    pub arity: OmpFlagArity,
}

/// Classify one argv token as an OMP flag occurrence, or `None` when it is a
/// positional or the end-of-options `--` delimiter.
pub(crate) fn omp_flag_occurrence(argument: &str) -> Option<OmpFlagOccurrence<'_>> {
    if argument == "--" || !argument.starts_with('-') {
        return None;
    }
    let (name, inline_value) = if argument.starts_with("--") {
        match argument.find('=') {
            Some(at) => (&argument[..at], true),
            None => (argument, false),
        }
    } else {
        (argument, false)
    };
    let arity = if OMP_STRING_FLAGS.contains(&name) {
        OmpFlagArity::String
    } else if OMP_OPTIONAL_FLAGS.contains(&name) {
        OmpFlagArity::Optional
    } else if OMP_VALUELESS_FLAGS.contains(&name) {
        OmpFlagArity::Valueless
    } else if name.starts_with("--") {
        OmpFlagArity::UnknownLong
    } else {
        OmpFlagArity::UnknownShort
    };
    Some(OmpFlagOccurrence {
        name,
        inline_value,
        arity,
    })
}

/// Whether `flag` consumes the following token, under OMP's own
/// `flagConsumesValue`: an inline `=value` belongs to the token itself and
/// never consumes a successor; string flags consume any successor;
/// optional-value flags consume only a non-empty value-looking successor; an
/// unknown long flag may be an extension string flag consuming a value-like
/// successor; an unknown short flag consumes nothing.
pub(crate) fn omp_flag_consumes_next(flag: &OmpFlagOccurrence<'_>, next: Option<&str>) -> bool {
    if flag.inline_value {
        return false;
    }
    let value_like = next.is_some_and(|value| !value.starts_with('-'));
    match flag.arity {
        OmpFlagArity::String => next.is_some(),
        OmpFlagArity::Optional => value_like && next != Some(""),
        OmpFlagArity::Valueless => false,
        OmpFlagArity::UnknownLong => value_like,
        OmpFlagArity::UnknownShort => false,
    }
}

/// The one record shape a leading title slot may take, checked field by
/// field (type, v, title, updatedAt, pad, and the optional `source`)
/// rather than by its type tag alone — a record that merely CLAIMS to be
/// the title slot is not one. `source` mirrors OMP's own
/// `parseTitleSlotObject`: it must be absent or exactly `auto`/`user`,
/// because any other value makes OMP decline the record as a title slot
/// and reject the whole file as an invalid session header — so a file
/// Farhelm accepted here would fail inside OMP after the resume launched.
fn is_omp_title_slot(record: &serde_json::Value) -> bool {
    let Some(object) = record.as_object() else {
        return false;
    };
    object.get("type").and_then(serde_json::Value::as_str) == Some("title")
        && object.get("v").and_then(serde_json::Value::as_u64) == Some(1)
        && object
            .get("title")
            .and_then(serde_json::Value::as_str)
            .is_some()
        && object
            .get("updatedAt")
            .and_then(serde_json::Value::as_str)
            .is_some()
        && object
            .get("pad")
            .and_then(serde_json::Value::as_str)
            .is_some()
        && match object.get("source") {
            None => true,
            Some(source) => matches!(source.as_str(), Some("auto") | Some("user")),
        }
}

/// Read an OMP session file's header id out of its bounded prefix.
///
/// OMP's own parser, deliberately separate from Pi's first-record rule: an
/// OMP session file may open with ONE rewritable title-slot record —
/// `{"type":"title","v":1,"title":...,"updatedAt":...,"pad":"..."}`, a fixed
/// 256-byte line OMP overwrites in place (`OMP/session/session-title-slot.ts`)
/// — before the real session header. The header reader hands this function a
/// bounded, possibly mid-line-truncated text, so every malformed or truncated
/// shape refuses (fail closed) rather than being skipped: verification must
/// never accept a file it cannot fully parse as exactly the session it was
/// told the agent is in.
///
/// Refused: a missing first line, unparseable JSON, a leading title slot with
/// the wrong shape (which is NOT skipped — only a well-formed slot may be),
/// a second title-shaped record, any record whose type is not `session`, a
/// missing or non-3 `version`, a missing/non-string/implausible id, and —
/// implicitly — compressed bytes, which are not JSON at all.
fn parse_omp_session_header(text: &str) -> anyhow::Result<String> {
    let mut lines = text.lines().map(str::trim_start);
    let first = lines
        .next()
        .ok_or_else(|| anyhow::anyhow!("OMP session file has no header"))?;
    let first: serde_json::Value = serde_json::from_str(first)
        .map_err(|_| anyhow::anyhow!("OMP session prefix is not JSONL"))?;
    let header = if is_omp_title_slot(&first) {
        let second = lines
            .next()
            .ok_or_else(|| anyhow::anyhow!("OMP session file ends after its title slot"))?;
        let second: serde_json::Value = serde_json::from_str(second)
            .map_err(|_| anyhow::anyhow!("the record after OMP's title slot is not JSONL"))?;
        second
    } else {
        first
    };
    let object = header
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("OMP session header is not an object"))?;
    if object.get("type").and_then(serde_json::Value::as_str) != Some("session") {
        anyhow::bail!("OMP session header has the wrong record type");
    }
    if object.get("version").and_then(serde_json::Value::as_u64) != Some(3) {
        anyhow::bail!("OMP session header is not session-record version 3");
    }
    let conversation = object
        .get("id")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("OMP session header has no string id"))?;
    if !is_plausible_conversation_id(conversation) {
        anyhow::bail!("OMP session header id is not plausible");
    }
    Ok(conversation.to_string())
}

impl AgentIntegration for OmpIntegration {
    fn record_header_has_prelude(&self, first_line: &str) -> bool {
        serde_json::from_str(first_line.trim_start()).is_ok_and(|record| is_omp_title_slot(&record))
    }

    fn farhelm_args(&self, _phase: LaunchPhase, policy: &HookPolicy<'_>) -> FarhelmArgs {
        reporter_extension_args(
            AgentKind::Omp,
            policy,
            OMP_UNAVAILABLE,
            crate::launch::OMP_REPORTER_EXE_ENV_VAR,
        )
    }

    fn inject_hooks(&self, argv: Vec<String>, policy: &HookPolicy<'_>) -> HookInjection {
        omp::inject_hooks(argv, policy)
    }

    fn parse_record(&self, text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        let conversation = parse_omp_session_header(text)?;
        Ok(Some(RecordCorrelators {
            conversation,
            cwd: String::new(),
            created_at: 0,
        }))
    }
}

impl AgentIntegration for ClaudeIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    fn farhelm_args(&self, _phase: LaunchPhase, policy: &HookPolicy<'_>) -> FarhelmArgs {
        hook_tail_args(self, AgentKind::Claude, policy)
    }

    fn inject_hooks(&self, argv: Vec<String>, policy: &HookPolicy<'_>) -> HookInjection {
        inject_hook_argv_tail(self, AgentKind::Claude, argv, policy, claude::hook_refusal)
    }

    fn parse_record(&self, _text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        Ok(None)
    }

    /// `--settings <json>` carrying SessionStart and Stop hooks. Claude Code
    /// MERGES an inline `--settings` JSON's hooks with whatever the user's
    /// own settings files already declare — both fire — so this never
    /// displaces a hook the user configured for themselves, and nothing
    /// under `~/.claude` is ever written: the JSON lives only in this
    /// process's argv and is gone the moment the launch ends (verified
    /// against Claude Code 2.1.241, R-YD5T9). Of two `--settings` flags
    /// on the command line, only the last survives. Both
    /// [`settings_flag_conflict`] and `legacy_hook_injection` therefore defer
    /// to the user's flag (R-ESR6G, R-KRQ5X) before using this tail.
    ///
    /// SessionStart follows the launch's instructions policy. Stop reports
    /// the current conversation at end of turn so an ancestor can correct a
    /// child-first capture; it never announces instructions again. Both
    /// command strings come from [`hook_command`], which owns the shell
    /// quoting and the `--announce` decision. The JSON is
    /// built with `serde_json::json!` rather than string formatting so a
    /// path that happens to need JSON escaping (a quote, a backslash) can
    /// never produce malformed JSON, only a correctly escaped string. The
    /// `timeout` of 60 seconds is the OUTER bound Claude itself enforces
    /// on the hook process; `farhelm internal hook` budgets 30 seconds
    /// internally (`hook.rs`), leaving scheduling margin before the vendor's
    /// own timer can make a busy-supervisor report look lost.
    fn hook_argv(
        &self,
        hook_exe: &str,
        policy: &HookPolicy<'_>,
    ) -> Result<Vec<String>, &'static str> {
        let command = hook_command(
            hook_exe,
            policy.instructions,
            policy.extra_instructions,
            farhelm_proto::ReportVendor::Claude,
        );
        let stop_command = hook_command(
            hook_exe,
            AgentInstructions::Off,
            None,
            farhelm_proto::ReportVendor::Claude,
        );
        let settings = serde_json::json!({
            "hooks": {
                "SessionStart": [{
                    "hooks": [{
                        "type": "command",
                        "command": command,
                        "timeout": 60
                    }]
                }],
                "Stop": [{
                    "hooks": [{
                        "type": "command",
                        "command": stop_command,
                        "timeout": 60
                    }]
                }]
            }
        });
        Ok(vec!["--settings".to_string(), settings.to_string()])
    }
}

impl AgentIntegration for CodexIntegration {
    fn record_header_has_prelude(&self, _first_line: &str) -> bool {
        false
    }

    /// `--no-daemon`, then the hook flags when hooks are on, then `--profile` naming this launch's profile file when
    /// it has anything to carry.
    ///
    /// Codex 0.177 deprecated the `-c` overrides the legacy tail ([`Self::hook_argv`]) still uses, so a new launch's
    /// settings go into a per-launch profile the shim writes (`codex::profile`): the hook declarations, the
    /// selection's effort, workspace trust and Guarded settings ([`HookPolicy::overrides`]) and a recipe's custom
    /// endpoint. Only flags Codex has no profile key for stay on argv; Guarded's `--approve-for-me` is compiled into
    /// the stored command by the helm, not added here. `--no-daemon` keeps commands in this session's process tree and
    /// environment even without hooks (R-ZW5KV). `--dangerously-bypass-hook-trust` is Codex's only per-launch way
    /// past its hook review dialog, and `--enable hooks` turns on the feature gate the whole hooks subsystem sits
    /// behind; see [`Self::hook_argv`] for what accepting the bypass costs.
    fn farhelm_args(&self, _phase: LaunchPhase, policy: &HookPolicy<'_>) -> FarhelmArgs {
        let mut expansion = FarhelmArgs {
            args: vec!["--no-daemon".to_string()],
            ..FarhelmArgs::none()
        };
        let mut lines = Vec::new();
        if !policy.hooks.allows(AgentKind::Codex) {
            expansion.log = HookLog::Skipped(HOOKS_DISABLED_REASON);
        } else if let Some(exe) = policy.exe {
            expansion.args.extend([
                "--dangerously-bypass-hook-trust".to_string(),
                "--enable".to_string(),
                "hooks".to_string(),
            ]);
            lines.extend(codex::hook_lines(exe, policy));
            expansion.hooked = true;
            expansion.log = HookLog::Injected;
        } else {
            expansion.log = HookLog::Skipped(EXE_NOT_UTF8_REASON);
        }
        lines.extend(codex::override_lines(policy.overrides));
        if let Some(endpoint) = policy.codex_endpoint {
            lines.extend(codex::endpoint_lines(endpoint));
        }
        if let Some((name, profile)) = codex::profile(policy.session_id, policy.generation, &lines)
        {
            expansion.args.extend(["--profile".to_string(), name]);
            expansion.profile = Some(profile);
            // Codex finds the file only in the home it resolves itself, which
            // the launch's own command can change (`codex::home_probe`).
            expansion.home_probe = Some(codex::home_probe());
        }
        expansion
    }

    fn inject_hooks(&self, argv: Vec<String>, policy: &HookPolicy<'_>) -> HookInjection {
        inject_hook_argv_tail(self, AgentKind::Codex, argv, policy, |argv| {
            codex::hook_refusal(argv).map(HookRefusal::Other)
        })
    }

    fn parse_record(&self, text: &str) -> anyhow::Result<Option<RecordCorrelators>> {
        Ok(codex::parse_record(text)?.map(|(record, _)| record))
    }

    /// The `-c` hook tail. In a session's own launch only frozen legacy
    /// injection uses it ([`Self::inject_hooks`], R-K84W7): a new launch's
    /// `{farhelm_args}` carries its hooks in a per-launch profile instead
    /// ([`Self::farhelm_args`]). Outside a session's launch, the real-agent
    /// drift tests use it to hook a child `codex exec` they start themselves.
    ///
    /// Seven argv elements: the per-launch hook-trust bypass, then three `-c`
    /// overrides that all land in Codex's `SessionFlags` config layer
    /// (`codex-rs/config/src/config_layer_source.rs`, audited in plan §1)
    /// — one turning on the hooks feature gate, then the SessionStart and
    /// Stop hooks themselves.
    ///
    /// `--dangerously-bypass-hook-trust` is the ONLY per-launch trust
    /// bypass Codex offers (plan D2): without it, an untrusted hook
    /// triggers a startup review dialog the TUI cannot get past
    /// unattended. Accepting it costs two things, both documented
    /// user-facing rather than hidden here: Codex prints a warning line
    /// above the composer on every launch (the one line this plan accepts
    /// onto the agent's own terminal), and any hook already sitting
    /// untrusted in the user's own `~/.codex/config.toml` runs during a
    /// farhelm-launched session too, not just ours. `features.hooks=true`
    /// is required because Codex gates the entire hooks subsystem behind
    /// it; passing it again when the user's own config already sets it is
    /// harmless.
    ///
    /// Unlike Claude, Codex's `SessionStart` fires at FIRST PROMPT
    /// SUBMISSION in the TUI, not at process start (verified against
    /// 0.149.1) — so a freshly created session's identity report lags
    /// behind Claude's by however long the user takes to type, and a
    /// session that is created but never prompted never reports at all.
    /// Nothing here compensates for that; it is a property of the
    /// resulting report's TIMING that the supervisor-side handler (a
    /// later step) has to tolerate, not something this argv can fix. The
    /// same lag applies to the `--announce` pointer: on Codex the agent
    /// reads it as developer context alongside the user's first prompt,
    /// not before it.
    ///
    /// The command is rendered as a TOML basic string
    /// ([`toml_basic_string`]) because Codex's `-c` value is TOML, not
    /// JSON, and Codex runs a hook's `command` through a shell exactly as
    /// Claude does — so [`hook_command`]'s shell quoting comes first and
    /// the RESULT of that quoting is what gets TOML-escaped.
    fn hook_argv(
        &self,
        hook_exe: &str,
        policy: &HookPolicy<'_>,
    ) -> Result<Vec<String>, &'static str> {
        let command = toml_basic_string(&hook_command(
            hook_exe,
            policy.instructions,
            policy.extra_instructions,
            farhelm_proto::ReportVendor::Codex,
        ));
        // Only the selecting hook announces instructions. Stop runs every turn
        // and exists solely to confirm a clear whose record was not ready yet.
        let stop_command = toml_basic_string(&hook_command(
            hook_exe,
            AgentInstructions::Off,
            None,
            farhelm_proto::ReportVendor::Codex,
        ));
        Ok(vec![
            "--dangerously-bypass-hook-trust".to_string(),
            "-c".to_string(),
            "features.hooks=true".to_string(),
            "-c".to_string(),
            format!(
                "hooks.SessionStart=[{{hooks=[{{type=\"command\",command={command},timeout=60}}]}}]"
            ),
            "-c".to_string(),
            format!(
                "hooks.Stop=[{{hooks=[{{type=\"command\",command={stop_command},timeout=60}}]}}]"
            ),
        ])
    }
}

// ---------------------------------------------------------------------
// Hook-argv support (plan §2.2): TOML-string rendering for Codex's `-c`.
//
// A crate-local helper rather than a `toml` runtime dependency, because
// the only thing this crate ever needs to PRODUCE in TOML is one quoted
// string, and pulling in a whole TOML writer for that would be a dependency
// the rest of the crate never touches. The `toml` crate is still used, as a
// DEV-dependency only, to round-trip-test the output below.
// ---------------------------------------------------------------------

/// Render `s` as a TOML basic string — the quoted literal that embeds the
/// hook command inside Codex's `-c hooks.SessionStart=...` value
/// ([`CodexIntegration::hook_argv`]).
///
/// ## Why `serde_json::to_string` does almost all the work
///
/// A TOML basic string accepts nearly the exact same escapes JSON does:
/// `\"`, `\\`, `\n`, `\t`, and `\uXXXX` for the other control characters
/// below 0x20. `serde_json::to_string` already produces exactly that
/// escaping, plus the surrounding quotes, for any Rust `&str` — so this
/// function is mostly just reusing a JSON encoder as a TOML encoder for the
/// (large) subset of syntax the two formats happen to share.
///
/// Non-ASCII text is where that reuse could have gone wrong and does not:
/// both formats leave non-ASCII characters as raw UTF-8 bytes rather than
/// escaping them, and TOML allows that unescaped. TOML would also accept
/// an escaped spelling of its own — `\u` with four hex digits for the BMP,
/// `\U` with eight for anything above it, so `😀` may legally be written
/// `\U0001F600` — so raw UTF-8 is a choice between two valid encodings
/// rather than the only one there is. What TOML does NOT accept is the
/// JSON-style SURROGATE PAIR — that same emoji written as two `\u`
/// escapes in the `D800`–`DFFF` range, the way UTF-16 encodes it — since
/// neither half is a Unicode scalar value. That is the one spelling that
/// would break the launch, and it is why this function deliberately does
/// not ASCII-escape non-ASCII characters (some JSON encoders can be
/// configured to do that). `serde_json::to_string` never emits surrogate
/// pairs for a `&str` anyway, so the raw-UTF-8 path is both the simpler
/// and the safer of the two.
///
/// ## The one gap, found by testing rather than by reading a spec
///
/// TOML forbids a raw DEL byte (U+007F) inside a basic string; JSON does
/// not require DEL to be escaped (it is not one of the mandatory
/// below-0x20 control characters), so `serde_json::to_string` emits it
/// raw. This function therefore does one more pass after the JSON
/// encoding: every raw DEL is replaced with the six-character escape
/// `\u007F`. See `toml_basic_string_round_trips_through_escaping` for the
/// exact character set this was verified against, including DEL and a
/// multi-byte emoji.
pub(crate) fn toml_basic_string(s: &str) -> String {
    serde_json::to_string(s)
        .expect("serializing a &str to JSON cannot fail: no float, no map key, no cycle")
        .replace('\u{7f}', "\\u007F")
}

// ---------------------------------------------------------------------
// Codex working-widget recognition, used by `screen_reader`'s Codex reader
//
// The `Working (elapsed • esc to interrupt)` widget counts only where Codex
// draws its CURRENT status: directly above the bottom composer. A copy of
// the same text anywhere else — scrolled history, quoted output — says
// nothing about now. Recognizing "directly above the composer" needs the
// composer's exact geometry, sparkle animation and wrapped drafts
// included, which is what the helpers below establish.
//
// Deliberately not regular expressions, and not a dependency: plain `str`
// methods do exact substring and character-wise prefix work without adding
// a crate to a supervisor whose dependency set is kept small enough to
// cross-compile to musl, and without byte-offset arithmetic that could
// panic on a lossily decoded screen.
// ---------------------------------------------------------------------

/// The only Braille cells Codex's audited sparkle renderer draws.
///
/// These are deliberately individual characters rather than the Braille
/// block. Terminal output, progress spinners, and user text may legitimately
/// contain other Braille, and treating it as composer padding is only valid
/// inside a proven Codex composer.
const CODEX_SPARKLE_DOTS: [char; 8] = [
    '\u{2801}', '\u{2802}', '\u{2804}', '\u{2808}', '\u{2810}', '\u{2820}', '\u{2840}', '\u{2880}',
];

/// Whether a Codex capture shows its current `Working (…)` widget adjoining a
/// recognized bottom composer. A widget anywhere else on the screen is
/// history or quoted text, not the current state.
fn codex_working(raw: &str) -> bool {
    let lines: Vec<&str> = raw.lines().collect();
    codex_composer_top(&lines)
        .is_some_and(|upper_padding| codex_status_region_start(&lines, upper_padding).is_some())
}

/// Locate a current Codex status widget directly above the composer.
///
/// The widget renders its header first, followed by an optional hook row
/// and up to three detail rows. All continuation rows carry the audited
/// four-column branch indent. Capping that region matters: an unbounded
/// reverse search could turn a status line retained in output history into
/// evidence about the current task.
fn codex_status_region_start(lines: &[&str], upper_padding: usize) -> Option<usize> {
    let mut header = upper_padding.checked_sub(1)?;
    let mut continuations = 0;
    while is_codex_status_continuation(lines[header]) {
        continuations += 1;
        if continuations > 4 {
            return None;
        }
        header = header.checked_sub(1)?;
    }
    is_codex_running_status(lines[header]).then_some(header)
}

/// Match the indentation shared by wrapped details and hook overflow.
fn is_codex_status_continuation(line: &str) -> bool {
    line.strip_prefix("  └ ")
        .is_some_and(|text| !text.is_empty())
        || line
            .strip_prefix("    ")
            .is_some_and(|text| !text.is_empty())
}

/// How many padding rows may separate the status widget from the composer's
/// prompt row. The captured 0.159.0 and 0.166.0 working screens show two; one is the
/// layout the synthetic tests below use. Each extra row widens the window in
/// which a status line left in history above an idle composer's blank rows
/// would count as current, so the cap is the smallest the captures need.
const CODEX_MAX_PADDING_ABOVE_PROMPT: usize = 2;

/// Find the topmost padding row above a bottom Codex composer.
///
/// The composer is the last prompt row (`›` at column zero) with a padding
/// row right above it and nothing below it down to the last row but rows in
/// Codex's two-column indent: wrapped draft lines, padding, and the footer
/// rows (on 0.159.0 a status line such as the model and context use, then
/// the key hints). The last row must not be padding, which ties the match
/// to the bottom of the screen; it may be unindented only because the
/// synthetic layouts in the tests use an unindented footer, while real
/// 0.159.0 footers are always indented.
///
/// This geometry alone does not keep dialogs out: Codex's numbered menus
/// (`› 1. Yes, proceed`) can match it. They are kept out by the reader's
/// dialog checks, which run before the working check, and by
/// [`codex_status_region_start`] finding no status row above them.
///
/// `screen_reader::codex_has_composer` answers the neighbouring question
/// for the idle reading with a looser rule (any `›` row, anything indented
/// or padding below it, no padding required above). The two differ on
/// purpose: this one has to find the padding above the prompt to locate the
/// widget, and it may be stricter because a false "working" pins a finished
/// task. A Codex layout change likely needs both updated.
///
/// An earlier version required exactly one footer row with a padding row
/// right above it, which no real 0.159.0 screen has (they end in two footer
/// rows), so the status backstop this feeds never fired.
fn codex_composer_top(lines: &[&str]) -> Option<usize> {
    if lines.len() < 4 || is_codex_composer_padding(lines.last()?) {
        return None;
    }
    let last = lines.len() - 1;
    let prompt = lines.iter().rposition(|line| is_codex_prompt_row(line))?;
    if prompt == last
        || !lines[prompt + 1..last]
            .iter()
            .all(|line| is_codex_wrapped_row(line))
    {
        return None;
    }
    let mut top = prompt.checked_sub(1)?;
    if !is_codex_composer_padding(lines[top]) {
        return None;
    }
    while prompt - top < CODEX_MAX_PADDING_ABOVE_PROMPT
        && top > 0
        && is_codex_composer_padding(lines[top - 1])
    {
        top -= 1;
    }
    Some(top)
}

/// Whether a row is either blank or contains only the known Codex particles.
fn is_codex_composer_padding(line: &str) -> bool {
    line.chars()
        .all(|character| character.is_whitespace() || CODEX_SPARKLE_DOTS.contains(&character))
}

/// Whether a row has Codex's left-edge composer prompt.
///
/// No ASCII space is required after the prompt: a sparkle is allowed in its
/// column-one blank cell, and requiring a space would reject the observed
/// idle frame this normalization exists to handle. An empty first draft row
/// reads as the bare prompt because screen text drops trailing blank cells
/// (Farhelm's screen-text format, `farhelm_terminal_emulator`'s `screen`
/// module).
fn is_codex_prompt_row(line: &str) -> bool {
    let Some(rest) = line.strip_prefix('›') else {
        return false;
    };
    rest.chars().next().is_none_or(|character| {
        character.is_whitespace() || CODEX_SPARKLE_DOTS.contains(&character)
    })
}

/// Whether a wrapped textarea row has only blank/sparkle cells in its indent.
///
/// Screen text drops trailing blanks: a blank draft row can therefore contain
/// zero characters, or just one sparkle. Missing captured cells are blank here;
/// a present non-padding character in either indent cell still rejects it.
fn is_codex_wrapped_row(line: &str) -> bool {
    line.chars()
        .take(2)
        .all(|character| character.is_whitespace() || CODEX_SPARKLE_DOTS.contains(&character))
}

/// Match the pinned Codex status header, including its reduced-motion form.
///
/// The audited source defaults to `Working` and permits either no activity
/// indicator or `•`/`◦` before it. Unknown labels and symbols deliberately
/// do not count as work: without that bound arbitrary prose would be
/// indistinguishable from the widget.
fn is_codex_running_status(line: &str) -> bool {
    let Some(header) = line
        .strip_prefix("Working ")
        .or_else(|| strip_codex_spinner(line))
    else {
        return false;
    };
    let Some(rest) = header.strip_prefix('(') else {
        return false;
    };
    let Some((elapsed, suffix)) = rest.split_once(')') else {
        return false;
    };
    let Some(elapsed) = elapsed.strip_suffix(" • esc to interrupt") else {
        return false;
    };
    is_codex_elapsed(elapsed)
        && (suffix.is_empty()
            || suffix
                .strip_prefix(" · ")
                .is_some_and(|context| !context.is_empty()))
}

/// Remove one animated activity cell before the fixed status header.
fn strip_codex_spinner(line: &str) -> Option<&str> {
    line.strip_prefix("• ")
        .or_else(|| line.strip_prefix("◦ "))?
        .strip_prefix("Working ")
}

/// Validate the exact compact elapsed forms emitted by `fmt_elapsed_compact`.
fn is_codex_elapsed(elapsed: &str) -> bool {
    fn unpadded(value: &str) -> Option<u64> {
        let parsed = value.parse::<u64>().ok()?;
        (parsed.to_string() == value).then_some(parsed)
    }

    fn two_digits_below_sixty(value: &str) -> bool {
        value.len() == 2
            && value.bytes().all(|byte| byte.is_ascii_digit())
            && value.parse::<u8>().is_ok_and(|parsed| parsed < 60)
    }

    let Some(without_seconds_unit) = elapsed.strip_suffix('s') else {
        return false;
    };
    if let Some((hours, rest)) = without_seconds_unit.split_once("h ") {
        let Some((minutes, seconds)) = rest.split_once("m ") else {
            return false;
        };
        return unpadded(hours).is_some_and(|hours| hours > 0)
            && two_digits_below_sixty(minutes)
            && two_digits_below_sixty(seconds);
    }
    if let Some((minutes, seconds)) = without_seconds_unit.split_once("m ") {
        return unpadded(minutes).is_some_and(|minutes| (1..60).contains(&minutes))
            && two_digits_below_sixty(seconds);
    }
    unpadded(without_seconds_unit).is_some_and(|seconds| seconds < 60)
}

/// Assemble validated correlators, refusing anything this module is not
/// willing to retain.
///
/// A reported file is accepted only when its identity and timestamp are
/// representable under this contract. Refuse malformed metadata instead of
/// treating a partially parsed record as evidence for the reported binding.
fn correlators_from(
    conversation: &str,
    cwd: &str,
    timestamp: &str,
) -> anyhow::Result<RecordCorrelators> {
    if !is_plausible_conversation_id(conversation) {
        anyhow::bail!(
            "a conversation record carries an identifier this build will not retain \
             ({} bytes; must be 1..={MAX_CONVERSATION_ID_LEN} printable ASCII characters \
             without spaces or quotes)",
            conversation.len()
        );
    }
    let created_at = parse_rfc3339(timestamp).ok_or_else(|| {
        anyhow::anyhow!("a conversation record's timestamp is not an RFC 3339 instant")
    })?;
    Ok(RecordCorrelators {
        conversation: conversation.to_string(),
        cwd: cwd.to_string(),
        created_at,
    })
}

/// Whether a conversation identifier is something this crate is willing
/// to store, log, and eventually place on an agent's command line.
///
/// TWO untrusted sources, and TWO downstream re-checks, all sharing this
/// one predicate. The launcher checks a typed selector at the same boundary.
///
/// The sources are where a value first arrives from outside: the record
/// parse above, which reads ids out of files the supervisor did not write,
/// and the supervisor's report-file checks (`service::report_files`),
/// which take an agent-REPORTED id out of a file a hook wrote before
/// anything is retained. The re-checks are the two
/// points where a stored value becomes user-facing again:
/// [`IntegrationSnapshot::restart_offer`], so an id this build would refuse
/// to substitute is never OFFERED, and
/// [`IntegrationSnapshot::filled_resume_argv`], the last point before the
/// value becomes an argv element. The re-checks are not redundant with the
/// sources: a column written by an older build, or edited by hand, reaches
/// them without ever passing a source check.
///
/// Slot substitution is the defence that lets this stay a SHAPE check
/// rather than a sanitizer. `filled_resume_argv` replaces a whole argv
/// ELEMENT, so an id is never quoted, escaped, or word-split on its way
/// into a command line, and shell metacharacters in one are inert. What
/// that does not buy is the paragraph below.
///
/// ## Option injection is the threat, not exotic characters
///
/// This value comes off DISK — out of a file the supervisor did not write,
/// in a directory any process running as this user can create files in —
/// or off a session-authenticated connection, which every process in the
/// agent's tree can open. Either way it ends up as an argv element in
/// `<agent> --resume <id>`. An id
/// beginning with `-` is therefore not a weird id: it is a FLAG. A record
/// whose id reads `--last` turns a resume of one conversation into a
/// resume of whichever the vendor calls last; one reading
/// `--dangerously-bypass-approvals-and-sandbox` turns it into a permission
/// escalation. Neither needs a quote, a space, or a control character, so
/// the shape check alone (below) never sees them coming — which is why the
/// leading dash is refused outright and unconditionally.
///
/// Slot substitution is not a defence against this and never was, which is
/// exactly the limit of the guarantee described above: keeping the id in
/// ONE argument says nothing about whether that argument is a flag. `--`
/// separators are not one either, since neither vendor's CLI is documented
/// to accept one where the template puts the id.
///
/// ## Shape
///
/// Both vendors use UUIDs, so a UUID is what a valid id looks like today.
/// The check stays SHAPE-based rather than UUID-exact — a vendor is free to
/// change its id format, and rejecting a valid new one would break capture
/// silently — but everything a legitimate identifier has no business
/// containing is refused: whitespace, control characters, quotes,
/// backslashes, and anything past a bounded length.
///
/// ## The placeholders themselves
///
/// An id equal to any of [`RESERVED_PLACEHOLDERS`] is refused even though
/// it is graphic ASCII. Substitution runs in two passes — identity first,
/// the working directory later in `prepare_launch` — and an id spelled `{cwd}`
/// (or one of the Codex trust markers, which that later pass turns into a
/// Codex project-trust setting) would be written into the template by the
/// first pass and then rewritten by the second, so a record file (which any
/// local process can write) could steer what the resume argv carries.
/// Refusing the literals keeps the passes from reinterpreting each other's
/// output; asking the shared set means a marker added later is covered too.
pub(crate) use farhelm_proto::conversation::is_plausible_conversation_id;

/// Claude interprets the saved choice as a pre-exec config edit. The shim
/// runs it after shell startup to use the config directory Claude will see.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn edits_config_for_workspace_trust(harness: LaunchHarness) -> bool {
    match harness {
        LaunchHarness::Claude => true,
        LaunchHarness::Antigravity
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Bash
        | LaunchHarness::Codex
        | LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Muse
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Pi
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => false,
    }
}

/// Whether the agent itself saves the folder when a launch tells it to trust it, so that the trust outlives a managed
/// checkout unless Farhelm takes it back (R-7WKQ4). True also for an option the user wrote in Custom permission flags,
/// which does the same.
///
/// Claude isn't one: Farhelm makes that edit ([`edits_config_for_workspace_trust`]) and keeps its own record of it.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn saves_launch_trust(selection: &farhelm_proto::LaunchSelection) -> bool {
    match selection.harness {
        LaunchHarness::GrokBuild => {
            selection.workspace_trust == Some(true) || selection.brings_lasting_trust()
        }
        LaunchHarness::Antigravity
        | LaunchHarness::Claude
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Bash
        | LaunchHarness::Codex
        | LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Grok
        | LaunchHarness::Muse
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Pi
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => false,
    }
}

/// Only nonsecret launch instructions cross into command composition. Claude
/// needs the shim to restore two environment variables. Codex needs a profile.
pub(crate) enum LaunchEndpoint<'a> {
    Claude,
    Codex(&'a crate::recipe_credentials::CodexEndpoint),
}

/// What capture and restart need from a session's launch: its integration
/// kind and the resume command a Restart fills, still holding its
/// placeholders.
///
/// Derived from the stored [`SessionLaunch`] by [`IntegrationSnapshot::of`]
/// and never decided any other way: Farhelm does not read a command line to
/// guess a kind or derive a resume command (R-Z3TQ4), so an agent launch's
/// composed resume command, a command launch's own, or a legacy session's
/// stored one is the only resume there is. Restart with replaces the whole
/// launch, and this is derived again from the new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrationSnapshot {
    pub kind: AgentKind,
    /// The integration kind alone cannot establish compatibility. Old Grok
    /// keeps reporting, but no saved 1.x invocation is known to reopen the
    /// exact conversation with its original permissions under 2.x.
    pub restart_compatibility_refusal: Option<&'static str>,
    /// The reporting capability belongs to the stored launch, so catalog changes cannot grant or revoke it.
    pub custom_reporting: Option<bool>,
    /// Stored selection words before the composed program. OMP's launch
    /// provenance must classify the agent command behind this prefix, while
    /// its runtime process corridor remains as strict as before. The same count
    /// separates raw wrapper shell spelling from the composed literal suffix
    /// at execution; never re-split the prefix after placeholder or hook fills.
    pub wrapper_prefix_words: usize,
    /// The resume argv, so a path with spaces survives without quoting.
    /// `None` means the launch has no resume command at all: an agent type
    /// without conversation reporting, a command launch that did not opt
    /// into Resume, or a generic command.
    pub resume_template: Option<Vec<String>>,
}

impl IntegrationSnapshot {
    /// Prepare the endpoint for this spawn, even with hooks off. A declared
    /// command gets its agent's behavior. A shell or an undeclared command
    /// keeps whatever its startup files did with the ordinary environment.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn stage_endpoint<'a>(
        &self,
        credentials: &'a mut crate::recipe_credentials::RecipeCredentials,
    ) -> Option<LaunchEndpoint<'a>> {
        match self.kind {
            // The adapter starts behind the same login shell as terminal
            // Claude. Either needs the pair restored together (R-8SJ0X).
            AgentKind::Claude | AgentKind::ClaudeDirect => {
                crate::launch::stage_claude_endpoint(credentials).then_some(LaunchEndpoint::Claude)
            }
            AgentKind::Codex => credentials
                .codex_endpoint
                .as_ref()
                .map(LaunchEndpoint::Codex),
            AgentKind::Antigravity
            | AgentKind::CodexDirect
            | AgentKind::AntigravityAcp
            | AgentKind::Goose
            | AgentKind::Grok
            | AgentKind::Muse
            | AgentKind::Omp
            | AgentKind::Pi
            | AgentKind::Custom
            | AgentKind::Generic => None,
        }
    }

    /// The snapshot of one launch. A command launch's resume command was
    /// shell-split once at create ([`SessionLaunch::validate_new`]); one
    /// that no longer splits (a hand-edited row) has no resume, so Restart
    /// is unavailable rather than garbled.
    pub fn of(launch: &SessionLaunch) -> IntegrationSnapshot {
        IntegrationSnapshot {
            kind: launch.agent_kind(),
            restart_compatibility_refusal: launch.restart_compatibility_refusal(),
            custom_reporting: launch.custom_reporting(),
            wrapper_prefix_words: match launch {
                SessionLaunch::Agent { selection, .. } => {
                    selection.wrapper_prefix.as_ref().map_or(0, Vec::len)
                }
                SessionLaunch::Command(_) | SessionLaunch::Legacy { .. } => 0,
            },
            resume_template: launch.resume_argv().ok().flatten(),
        }
    }

    /// This session's integration, or `None` when it has none — the one
    /// gate every capture path passes through.
    pub fn integration(&self) -> Option<&'static dyn AgentIntegration> {
        if self.custom_reporting == Some(false) {
            None
        } else {
            integration_for(self.kind)
        }
    }

    /// Whether the stored launch and durable capture support a resume
    /// attempt. The offer can't guarantee a successful vendor lookup
    /// (see R-X7AK4 for Grok Build).
    ///
    /// R-75ND8: the only available offer is [`RestartOffer::Resume`]. A
    /// Claude session that saved nothing still offers Resume here. Restart
    /// checks for that case after stopping the agent. A session with no integration
    /// has nothing to resume and offers
    /// [`RestartOffer::NoConversationReporting`]; any explicit resume
    /// template it carries is stored but never run. An integrated session
    /// without a usable identity offers [`RestartOffer::NotCaptured`]:
    /// R-BPK4S forbids running a `{conversation}` invocation unfilled, and
    /// offering it would be offering a garbled command line.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn restart_offer(&self, captured: Option<&str>, ownership_version: i64) -> RestartOffer {
        if self.integration().is_none() {
            return RestartOffer::NoConversationReporting;
        }
        // A directly integrated agent resumes over its protocol, so its
        // launch carries no resume command (R-CWSC0): the conversation its
        // protocol reported is the whole offer (R-H4XZZ). A stored value is
        // still read back through the kind's own check (R-V4QDG), so a
        // locator or a reserved token never becomes a Resume offer whose
        // conversation the Restart would then hand the agent (R-HN4DH).
        match self.kind.stream_kind() {
            farhelm_proto::StreamKind::DirectAgent => {
                return match captured {
                    Some(value) if accepts_stored_conversation(self.kind, value) => {
                        RestartOffer::Resume
                    }
                    Some(_) | None => RestartOffer::NotCaptured,
                };
            }
            farhelm_proto::StreamKind::Grid => {}
        }
        if self.resume_template.is_none() {
            return RestartOffer::NoResumeCommand;
        }
        if self.restart_compatibility_refusal.is_some() {
            return RestartOffer::NotCaptured;
        }
        // Provenance gate: kinds with an implemented ownership proof offer
        // exact Resume only for bindings admitted under this contract
        // (version 1). The deliberate Codex exception keeps existing valid
        // `codex:` v1 tokens — produced under the two-proof contract long
        // before the version column existed — resumable at version 0;
        // bare IDs stay excluded exactly as before, and no row is ever
        // backfilled. Unknown or future versions preserve their data but
        // refuse exact Resume and readiness promotion, and a later
        // attributed report may replace them under the usual CAS. Kinds
        // without an implemented proof keep today's offer behavior until
        // their PR flips the predicate above; the gate shape does not
        // change when they do.
        if ownership_proof_implemented(self.kind)
            && ownership_version != 1
            && !(ownership_version == 0 && accepts_unversioned_ownership(self.kind))
        {
            return RestartOffer::NotCaptured;
        }
        // Each kind reads its captured identity in its own vocabulary, the
        // same one `filled_resume_argv` substitutes from, so an offer and the
        // command it promises cannot disagree.
        match self.kind {
            AgentKind::Codex => {
                match captured.and_then(|value| codex::CodexLocator::parse(value).ok()) {
                    Some(locator)
                        if locator.resume_id().is_some() && self.resume_template.is_some() =>
                    {
                        RestartOffer::Resume
                    }
                    _ => RestartOffer::NotCaptured,
                }
            }
            AgentKind::Grok => {
                match captured.and_then(|value| grok::GrokLocator::parse(value).ok()) {
                    Some(locator)
                        if locator.is_unified()
                            && locator.resume_id().is_some()
                            && locator.selected_at.is_some()
                            && self.resume_template.is_some() =>
                    {
                        RestartOffer::Resume
                    }
                    _ => RestartOffer::NotCaptured,
                }
            }
            AgentKind::Pi => self.typed_locator_offer(LocatorVendor::Pi, captured),
            AgentKind::Omp => self.typed_locator_offer(LocatorVendor::Omp, captured),
            // The id is the selector whether or not a transcript came with it: a `claude:` locator resumes its id,
            // and so does a bare id (R-D91AD).
            AgentKind::Claude => {
                self.plain_id_offer(captured.and_then(claude::session_id).as_deref())
            }
            AgentKind::Goose
            | AgentKind::Muse
            | AgentKind::Antigravity
            | AgentKind::ClaudeDirect
            | AgentKind::CodexDirect
            | AgentKind::AntigravityAcp
            | AgentKind::Custom
            | AgentKind::Generic => self.plain_id_offer(captured),
        }
    }

    /// The offer for a kind whose identity is a typed locator (Pi, OMP):
    /// Resume only when the locator names its exact saved file.
    fn typed_locator_offer(&self, vendor: LocatorVendor, captured: Option<&str>) -> RestartOffer {
        match captured
            .and_then(|value| parse_locator(vendor, value).ok())
            .and_then(|locator| locator.session_file)
        {
            Some(_) if self.resume_template.is_some() => RestartOffer::Resume,
            _ => RestartOffer::NotCaptured,
        }
    }

    /// The offer for an integrated kind whose identity is a plain
    /// conversation id (Goose, Muse, and Claude's id read out of its locator). Unintegrated kinds never reach here,
    /// but stay in the caller's arm so the match names every
    /// kind rather than hiding one behind a wildcard.
    fn plain_id_offer(&self, captured: Option<&str>) -> RestartOffer {
        // An identity this build would refuse to substitute
        // (`is_plausible_conversation_id` — an option-shaped id being the
        // case that matters) is not something to OFFER a resume for either:
        // the offer would be one `filled_resume_argv` then declines to
        // honor, which is a confusing refusal at the worst moment. Judged
        // here so the offer and the command it promises can never disagree.
        let captured = captured
            .filter(|id| is_plausible_conversation_id(id) && !is_reserved_locator_token(id));
        match (&self.resume_template, captured) {
            (Some(_), Some(_)) => RestartOffer::Resume,
            _ => RestartOffer::NotCaptured,
        }
    }

    /// The literal resume argv with `{conversation}` replaced by `conversation`, or
    /// `None` when this session has no template to fill.
    ///
    /// Substitutes into the element's own slot rather than into a command
    /// STRING — an id is never quoted, escaped, or word-split on its way
    /// in, which is why a resume can never be turned into a different
    /// command by an id that happens to contain shell metacharacters (and
    /// why [`is_plausible_conversation_id`] can afford to be a shape check
    /// rather than a sanitizer).
    /// Command execution separately quotes this decoded slot into the stored
    /// shell source at spawn. This method remains the literal projection used
    /// by Restart and attribution, never a renderer for Bash syntax.
    ///
    /// The substitution LOOP itself now lives in [`fill_slots`], shared
    /// with [`fill_cwd`]'s `{cwd}` handling, so both placeholders have
    /// exactly one implementation of the whole-element rule. `fill_slots`
    /// skips slot 0 as a backstop only; the actual refusal of a
    /// `{conversation}`-first template is [`ensure_resume_template`]'s job,
    /// enforced long before a template can reach this method.
    ///
    /// PLAN_M3.md item 9 is what RUNS this; it exists here so the capture
    /// tests can assert the end-to-end promise ("resume this exact
    #[warn(clippy::wildcard_enum_match_arm)]
    /// conversation") rather than only the id in isolation.
    pub fn filled_resume_argv(&self, conversation: &str) -> Option<Vec<String>> {
        let replacement = match self.kind {
            AgentKind::Codex => codex::CodexLocator::parse(conversation)
                .ok()?
                .resume_id()?
                .to_string(),
            AgentKind::Pi => {
                parse_locator(LocatorVendor::Pi, conversation)
                    .ok()?
                    .session_file?
            }
            AgentKind::Omp => {
                parse_locator(LocatorVendor::Omp, conversation)
                    .ok()?
                    .session_file?
            }
            AgentKind::Grok => grok::GrokLocator::parse(conversation)
                .ok()
                .filter(|locator| {
                    self.restart_compatibility_refusal.is_none() && locator.is_unified()
                })?
                .resume_id()?
                .to_string(),
            AgentKind::Claude => claude::session_id(conversation)?,
            AgentKind::Goose
            | AgentKind::Muse
            | AgentKind::Antigravity
            | AgentKind::ClaudeDirect
            | AgentKind::CodexDirect
            | AgentKind::AntigravityAcp
            | AgentKind::Custom
            | AgentKind::Generic => {
                if is_reserved_locator_token(conversation)
                    || !is_plausible_conversation_id(conversation)
                {
                    return None;
                }
                conversation.to_string()
            }
        };
        // Re-validated at the boundary it actually matters at, not only
        // where the value was captured: a durable column written by an
        // older build (or edited by hand) reaches this function too, and
        // this is the last point before the value becomes an argv element.
        // See `is_plausible_conversation_id` for why a leading dash is the
        // case worth being paranoid about.
        let mut filled = self.resume_template.clone()?;
        fill_slots(&mut filled, CONVERSATION_PLACEHOLDER, &replacement);
        Some(filled)
    }

    /// Fill a resume command with a user-entered selector, without parsing a captured locator.
    ///
    /// Captured Codex, Pi, OMP and Grok identities carry reporting provenance;
    /// an entered id or file path is only a launch argument. The same token
    /// checks still prevent it becoming an option or a later cwd substitution.
    /// No existence or ownership check belongs on this path.
    ///
    /// The fill itself is [`farhelm_proto::session_launch::fill_named_resume_argv`].
    /// The production caller is the helm, which calls that function directly
    /// when it composes a named start; this wrapper serves this crate's tests
    /// and the end-to-end tests, which check the snapshot's view of a launch
    /// against the same fill.
    pub fn filled_named_resume_argv(&self, value: &str) -> Result<Vec<String>, String> {
        farhelm_proto::session_launch::fill_named_resume_argv(
            self.resume_template.as_deref(),
            value,
        )
    }
}

/// Whether this kind's ownership proofs (foreground attribution plus its own
/// kind-specific record check) are implemented, so its admissions write
/// versioned ownership provenance and its exact-resume offers require it.
///
/// Codex, Grok, and OMP have complete proofs. Claude attributes by position
/// and pins the admitted process, without a vendor record proof or versioned
/// provenance. Muse shares that positional contract without a record check.
/// Antigravity adds a bounded first-record check at report admission and keeps
/// its plain ID and version-0 Restart contract for existing captures.
/// Claude's policy deliberately stays false: flipping it would withdraw every
/// existing Claude Restart offer. Goose and Pi retain their legacy behavior.
///
/// This is the provenance/offer policy, not the report-dispatch policy. Each
/// kind's admission chooses its checks and replacement version explicitly;
/// refresh mirrors and every offer surface carry that committed version.
/// A new versioned proof requires a deliberate flip here alongside its writer,
/// rather than inheriting another kind's admission through this predicate.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn ownership_proof_implemented(kind: AgentKind) -> bool {
    match kind {
        AgentKind::Codex | AgentKind::Grok | AgentKind::Omp => true,
        AgentKind::Claude | AgentKind::Goose | AgentKind::Pi => false,
        AgentKind::Muse
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Custom
        | AgentKind::Generic => false,
    }
}

/// Whether this kind's exact-resume offers also accept an ownership binding
/// written before the ownership version column existed (version 0).
///
/// Only Codex: its `codex:` tokens were already produced under the two-proof
/// contract long before the column existed, so they stay resumable. Every
/// other kind with an implemented proof requires version 1. Exhaustive so a
/// kind that flips [`ownership_proof_implemented`] answers this too.
#[warn(clippy::wildcard_enum_match_arm)]
fn accepts_unversioned_ownership(kind: AgentKind) -> bool {
    match kind {
        AgentKind::Codex => true,
        AgentKind::Claude
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => false,
    }
}

/// The typed-locator vocabulary a kind's REPORTED identity uses, whose saved
/// file Restart verifies against the vendor's record (`verify_report_only_resume`),
/// or `None` for a kind whose identity is not such a locator (a plain id,
/// Codex's and Grok's own locators, or no identity at all).
///
/// Claude is `None` although Farhelm may store a `claude:` locator for it: its
/// hook reports a plain id, the supervisor adds the transcript itself, and that
/// file is only checked for existence at Restart, never verified as a record.
/// Answering `Some` here would send Claude into the Pi/OMP verification, which
/// would refuse every Claude Restart (Claude has no record header to parse).
#[warn(clippy::wildcard_enum_match_arm)]
pub fn locator_vendor(kind: AgentKind) -> Option<LocatorVendor> {
    match kind {
        AgentKind::Pi => Some(LocatorVendor::Pi),
        AgentKind::Omp => Some(LocatorVendor::Omp),
        AgentKind::Claude
        | AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => None,
    }
}

/// The transcript a Restart of this kind checks for once the old agent has
/// stopped, to choose between resuming and starting fresh, or `None` when
/// Restart resumes without such a check.
///
/// Only Claude has one: it reports its session id as it starts but saves the
/// conversation only once a prompt is submitted, so a Restart before that would
/// run `claude --resume` for a conversation that does not exist. The path
/// returned is judged by [`conversation_saved`]: when it finds no file,
/// Restart runs the session's start command instead (R-KFY26), and that
/// fresh start clears the captured conversation as it relaunches, so the
/// session offers no Restart until the new run reports (R-XV9Y4). A kind added
/// here inherits both: the same existence rule and the clear on a "start"
/// answer. The notification that names the dropped conversation (R-NEB0H) is
/// worded for Claude and has to be written for a new kind. Unlike
/// [`verifies_resume_target`] the check itself never refuses a Restart and
/// never rewrites the capture before the relaunch; a "resume" answer keeps the
/// capture as it is. A bare id skips the check, which is how a finished turn
/// makes Restart leave finding the conversation to Claude (R-D91AD).
#[warn(clippy::wildcard_enum_match_arm)]
pub fn unsaved_conversation_check(
    kind: AgentKind,
    captured: Option<&str>,
) -> Option<std::path::PathBuf> {
    match kind {
        AgentKind::Claude => claude::transcript(captured?),
        AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => None,
    }
}

/// Whether `now` stores the same conversation as `was`, for a kind whose
/// capture can change form while the conversation stays the same.
///
/// Restart reads the capture before it stops the agent and opens the new
/// launch only if the capture is still the one it read, so that it never
/// relaunches into a conversation nobody was offered. Claude's capture is
/// rewritten when a turn finishes (R-MY1TD), which can happen while the agent
/// is being stopped, and that is no such change. For every other kind a
/// different stored value counts as a different offer.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn restates_conversation(kind: AgentKind, was: Option<&str>, now: Option<&str>) -> bool {
    match kind {
        AgentKind::Claude => {
            let id = |stored: Option<&str>| stored.and_then(claude::session_id);
            id(was).is_some() && id(was) == id(now)
        }
        AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => false,
    }
}

/// Whether Farhelm finds the conversation file at `path`, as
/// [`unsaved_conversation_check`] uses it: `false` only when nothing exists
/// there.
///
/// Claude writes the transcript once the first prompt is submitted, before the
/// first turn completes. A missing file is therefore the sign that there is
/// nothing `claude --resume` could reopen, though not proof: the file may have
/// moved, or a wrapper may hide it. The check is only asked while no finished
/// turn is recorded, and the fresh start it leads to names the conversation it
/// gives up (R-KFY26). A regular file resumes. Any other answer (a permission
/// error, a directory or a symlink where the file should be) also resumes, as
/// Restart did before this check existed: the check picks between two commands
/// and must never be the reason a Restart that worked before now starts over.
/// Only existence is checked; the file is never read or parsed. Opened without
/// following a symlink and without blocking on a FIFO
/// (`records::open_regular_file`).
pub async fn conversation_saved(path: &Path) -> bool {
    !matches!(records::open_regular_file(path).await, Ok(None))
}

/// Whether a Resume restart of this kind verifies its captured target on
/// disk (the exact saved file or record pair) before relaunching.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn verifies_resume_target(kind: AgentKind) -> bool {
    match kind {
        AgentKind::Codex | AgentKind::Pi | AgentKind::Omp | AgentKind::Grok => true,
        AgentKind::Claude
        | AgentKind::Goose
        | AgentKind::Muse
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Custom
        | AgentKind::Generic => false,
    }
}

/// The refusal a Resume restart of this kind gets when its offer is not
/// Resume, for a kind that must never resume without a verified target;
/// `None` for kinds whose unverified resume is left to the offer alone.
///
/// A legacy Codex ID and a newer one whose transcript changed can both
/// reach this check. Neither proves the user deleted a transcript. The
/// caller has the launch and appends the recovery actions it supports.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn unverified_resume_refusal(kind: AgentKind) -> Option<&'static str> {
    match kind {
        AgentKind::Codex => Some(
            "Farhelm couldn't verify which Codex conversation to resume. Nothing was stopped or restarted.",
        ),
        AgentKind::Claude
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => None,
    }
}

/// Preserve selecting reports across an outage while later events enrich them.
/// Codex and Grok both require selection before enrichment; the remaining
/// integrations publish complete, independently usable identities in one slot.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn conversation_report_slot(
    vendor: farhelm_proto::ReportVendor,
    event: Option<&str>,
) -> crate::hook_report::Slot {
    use crate::hook_report::Slot;
    use farhelm_proto::ReportVendor;
    match vendor {
        ReportVendor::Codex | ReportVendor::Grok => match event {
            Some("SessionStart") => Slot::Selection,
            _ => Slot::Enrichment,
        },
        ReportVendor::Claude
        | ReportVendor::Goose
        | ReportVendor::Pi
        | ReportVendor::Omp
        | ReportVendor::Muse
        | ReportVendor::Custom
        | ReportVendor::Antigravity => Slot::Latest,
    }
}

/// The full runtime conversation ID a report's hook log acknowledgment carries as `id=`, for the harnesses whose report
/// field can hold more than that ID.
///
/// Grok reports its file evidence in the same field as the conversation ID, so the log can shorten the field past the
/// ID; the acknowledgment then names the ID in full for the drift check's committed witness. Every other harness's
/// report field is the ID itself, so it gets `None` and the acknowledgment adds nothing.
pub(crate) fn acknowledgment_runtime_id(
    vendor: farhelm_proto::ReportVendor,
    conversation: &str,
) -> Option<String> {
    use farhelm_proto::ReportVendor;
    match vendor {
        ReportVendor::Grok => grok::GrokLocator::parse(conversation)
            .ok()
            .map(|locator| locator.session_id),
        ReportVendor::Claude
        | ReportVendor::Codex
        | ReportVendor::Goose
        | ReportVendor::Pi
        | ReportVendor::Omp
        | ReportVendor::Muse
        | ReportVendor::Antigravity
        | ReportVendor::Custom => None,
    }
}

/// The doorway refusal for a report whose foreground-transition `source` is
/// outside its vendor's vocabulary, or `None` when it is inside it (or the
/// vendor has no such vocabulary).
///
/// Codex and OMP report named transitions (OMP's four subscribed event
/// tags, `session_switch` carrying its opaque upstream reason); admission
/// re-checks the same allowlists.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn foreground_source_refusal(
    vendor: farhelm_proto::ReportVendor,
    source: &str,
    event: Option<&str>,
) -> Option<&'static str> {
    use farhelm_proto::ReportVendor;
    match vendor {
        ReportVendor::Codex => (!codex::is_foreground_report(source, event))
            .then_some("Codex reported an unsupported foreground transition"),
        ReportVendor::Omp => (!omp::is_omp_foreground_source(source))
            .then_some("OMP reported an unsupported foreground transition"),
        ReportVendor::Claude
        | ReportVendor::Goose
        | ReportVendor::Pi
        | ReportVendor::Grok
        | ReportVendor::Antigravity
        | ReportVendor::Custom
        | ReportVendor::Muse => None,
    }
}

/// The durable kind a report discriminator must name. The destination
/// row's kind stays authoritative; this is the comparison the doorway
/// applies before any vendor I/O.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn agent_kind_of_vendor(vendor: farhelm_proto::ReportVendor) -> AgentKind {
    match vendor {
        farhelm_proto::ReportVendor::Claude => AgentKind::Claude,
        farhelm_proto::ReportVendor::Codex => AgentKind::Codex,
        farhelm_proto::ReportVendor::Goose => AgentKind::Goose,
        farhelm_proto::ReportVendor::Pi => AgentKind::Pi,
        farhelm_proto::ReportVendor::Omp => AgentKind::Omp,
        farhelm_proto::ReportVendor::Grok => AgentKind::Grok,
        farhelm_proto::ReportVendor::Antigravity => AgentKind::Antigravity,
        farhelm_proto::ReportVendor::Muse => AgentKind::Muse,
        farhelm_proto::ReportVendor::Custom => AgentKind::Custom,
    }
}

/// The conversation ID to leave with the user when Replace gives up the old capture.
///
/// Knowing an ID is weaker than being able to resume. Pi and OMP can report an
/// ID without a file, and a verified Codex thread can lose its transcript.
/// Codex's runtime ID alone, though, doesn't identify a persistent thread.
/// Never offer it in place of the thread ID, even on a historical bare capture.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn replaced_conversation_id(kind: AgentKind, stored: &str) -> Option<String> {
    match kind {
        AgentKind::Claude => claude::session_id(stored),
        AgentKind::Codex => codex::CodexLocator::parse(stored).ok()?.thread_id,
        AgentKind::Grok => Some(grok::GrokLocator::parse(stored).ok()?.session_id),
        AgentKind::Pi => Some(parse_locator(LocatorVendor::Pi, stored).ok()?.session_id),
        AgentKind::Omp => Some(parse_locator(LocatorVendor::Omp, stored).ok()?.session_id),
        AgentKind::Goose
        | AgentKind::Muse
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Custom => accepts_stored_conversation(kind, stored).then(|| stored.to_owned()),
        AgentKind::Generic => None,
    }
}

/// Whether `value`, read back from a hook-reported capture, is one this build can use for `kind`. The same as
/// [`accepts_reported_conversation`] except for Claude, the one kind whose stored value differs from what its hook
/// reports: admission accepts only a plain id from the hook, then may store it as a `claude:` locator carrying the
/// transcript Claude named ([`claude::stored_conversation`]), so a stored Claude value is either form.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn accepts_stored_conversation(kind: AgentKind, value: &str) -> bool {
    match kind {
        AgentKind::Claude => claude::session_id(value).is_some(),
        AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Grok
        | AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Muse
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Custom
        | AgentKind::Generic => accepts_reported_conversation(kind, value),
    }
}

/// Validate a reported identity against the durable kind before any write. This is the hook's raw value: for
/// Claude a plain id, never a `claude:` locator, which only the supervisor itself builds.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn accepts_reported_conversation(kind: AgentKind, value: &str) -> bool {
    match kind {
        AgentKind::Pi => parse_locator(LocatorVendor::Pi, value).is_ok(),
        AgentKind::Omp => parse_locator(LocatorVendor::Omp, value).is_ok(),
        AgentKind::Grok => grok::GrokLocator::parse(value).is_ok(),
        AgentKind::Codex => codex::CodexLocator::parse(value).is_ok(),
        AgentKind::Claude
        | AgentKind::Goose
        | AgentKind::Muse
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Custom => {
            !is_reserved_locator_token(value) && is_plausible_conversation_id(value)
        }
        AgentKind::Generic => false,
    }
}

/// Substitute the launch's working directory into each supported whole-element
/// marker. Codex and Antigravity trust markers use the target's canonical directory
/// when available; the ordinary `{cwd}` marker keeps the path the terminal host receives.
/// Meant for exactly one caller, `Supervisor::prepare_launch` — the
/// single seam where an argv becomes a process for create, retry, and
/// every restart alike — as the first of the two transformations that
/// seam applies, ahead of hook-flag injection, so the injected tail is
/// never itself a substitution target. Filling anywhere else would need a
/// second, subtly different copy of this substitution for whichever path
/// was missed.
///
/// Caller precondition: `cwd` is the directory the terminal host is handed
/// for this launch, so the wrapper and the terminal end up agreeing on the
/// same string,
/// and it has already passed `ensure_cwd_usable` (service/core.rs). That
/// precondition is why the filled vector is deliberately NOT re-validated
/// here: `ensure_cwd_usable`'s `is_absolute()` check rules out an empty or
/// dash-leading value, while its `tokio::fs::metadata(cwd)` call fails
/// with `InvalidInput` on a path holding a NUL byte — the one property
/// [`ensure_executable_argv`] would otherwise need to check. (A Rust
/// `String` CAN hold a NUL — `shell_words` carries one through unmodified,
/// which is exactly why `ensure_executable_argv` exists — so "it's just a
/// `String`" is not why this is safe; `ensure_cwd_usable` having already
/// rejected one is.)
pub(crate) fn fill_cwd(
    mut argv: Vec<String>,
    cwd: &str,
    selection: Option<&farhelm_proto::LaunchSelection>,
) -> Vec<String> {
    let antigravity_slot = antigravity_trust_slot(&argv, selection);
    fill_slots(&mut argv, CWD_PLACEHOLDER, cwd);
    if antigravity_slot.is_none() && !argv.iter().skip(1).any(|word| is_codex_trust_slot(word)) {
        return argv;
    }
    let resolved = resolve_trust_directory(cwd);
    if let Some(index) = antigravity_slot {
        argv[index] = serde_json::json!({ "trustedWorkspaces": [&resolved] }).to_string();
    }
    for element in argv.iter_mut().skip(1) {
        let level = match element.as_str() {
            CODEX_TRUSTED_CWD_PLACEHOLDER => "trusted",
            CODEX_UNTRUSTED_CWD_PLACEHOLDER => "untrusted",
            _ => continue,
        };
        // The existing TOML encoder also escapes DEL, which JSON leaves raw
        // even though TOML forbids it. Keep any directory name inside one
        // project key rather than letting it change the config's structure.
        let path = toml_basic_string(&resolved);
        *element = format!("projects={{{path}={{trust_level=\"{level}\"}}}}");
    }
    argv
}

/// The directory a per-run workspace trust override names for `cwd`.
///
/// Codex and Antigravity match trust by the path they see after chdir. Resolve
/// symlinks here, on the target host, so the per-run override names that
/// same directory. If the path changes after the earlier usability check,
/// retain the original spelling: the subsequent exec will decide whether
/// the directory still exists, without accidentally trusting another key.
/// Shared by the trust markers' fill and Codex's profile, so both name one key.
pub(crate) fn resolve_trust_directory(cwd: &str) -> String {
    std::fs::canonicalize(cwd)
        .ok()
        .and_then(|path| path.into_os_string().into_string().ok())
        .unwrap_or_else(|| cwd.to_string())
}

/// Codex trust markers can also occur in user-written Command source.
fn is_codex_trust_slot(element: &str) -> bool {
    matches!(
        element,
        CODEX_TRUSTED_CWD_PLACEHOLDER | CODEX_UNTRUSTED_CWD_PLACEHOLDER
    )
}

/// Only a structured Antigravity launch with resolved trust owns a settings
/// slot. It is the final settings pair among the agent's options, outside
/// the wrapper and before any Custom positional tail. Saved literal uses
/// outside that pair keep their original meaning.
#[warn(clippy::wildcard_enum_match_arm)]
fn antigravity_trust_slot(
    argv: &[String],
    selection: Option<&farhelm_proto::LaunchSelection>,
) -> Option<usize> {
    let selection = selection.filter(|selection| selection.workspace_trust == Some(true))?;
    match selection.harness {
        LaunchHarness::Antigravity => {
            let first_option = selection
                .wrapper_prefix
                .as_ref()
                .map_or(1, |prefix| prefix.len() + 1);
            let options = argv.get(first_option..)?;
            let before_positional = options.split(|word| word == "--").next()?;
            before_positional
                .windows(2)
                .rposition(|pair| {
                    pair[0] == "--settings" && pair[1] == ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER
                })
                .map(|index| first_option + index + 1)
        }
        LaunchHarness::Claude
        | LaunchHarness::Codex
        | LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Muse
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Pi
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// Whether the launch carries a whole argument that needs its working directory.
pub(crate) fn has_cwd_placeholder(
    argv: &[String],
    selection: Option<&farhelm_proto::LaunchSelection>,
) -> bool {
    argv.iter()
        .any(|element| element == CWD_PLACEHOLDER || is_codex_trust_slot(element))
        || antigravity_trust_slot(argv, selection).is_some()
}

/// Whether a resume template carries the placeholder as a whole element.
/// The one place that rule is spelled out, so `resolve`, `restart_offer`,
/// and `store`'s decode-time check cannot drift apart.
pub fn template_has_placeholder(template: Option<&[String]>) -> bool {
    template.is_some_and(|template| template.iter().any(|e| e == CONVERSATION_PLACEHOLDER))
}

/// Enforce the common empty-program and NUL rules on literal launch arguments.
///
/// Commands retain this literal projection for validation, classification and
/// stored resume even though execution later receives `bash -c` plus the
/// original source with safely quoted fills. This check does not interpret
/// shell syntax or establish that a named program exists. Unwrapped agent and
/// legacy launches hand their filled vector directly to exec.
///
/// `subject` names the thing being checked in the returned message ("agent
/// invocation", "resume template", ...); the `Err` is
/// the user-facing text verbatim, so callers wrap it in whichever
/// `ErrorKind` their boundary uses rather than reformatting it.
///
/// It lives here, beside [`CONVERSATION_PLACEHOLDER`], because the rule is
/// about what an argv IS rather than about which request produced one: a
/// raw create, a pending-retry takeover, and a restart must all refuse the
/// same unexecutable command line, whichever door it came through.
///
/// The three refusals, and why each:
///
/// - **An empty vector** names no program at all. Note that
///   `shell_words::split("''")` yields `[""]` and not `[]`, so this alone
///   never was enough.
/// - **An empty `argv[0]`** is the `''` case above: a command line that
///   exists and names nothing.
/// - **A NUL byte anywhere** cannot survive the C string every exec
///   ultimately builds. It TRUNCATES the argument at the NUL rather than
///   failing, which is the worst of the three because something still runs
///   — just not what was asked for.
///
/// What this deliberately does NOT refuse is an empty element AFTER
/// `argv[0]`. That is the ordinary way to write a safe resume wrapper:
///
/// ```text
/// ["sh", "-c", "exec claude --resume \"$1\"", "", "{conversation}"]
/// ```
///
/// The empty element there is `$0` for the inner shell — a positional slot
/// that exists precisely so the captured identity lands in `$1` rather than
/// being spliced into the script text. An earlier version rejected those
/// and forced users into exactly the substitution the argv-vector design
/// exists to avoid.
pub fn ensure_executable_argv(subject: &str, argv: &[String]) -> Result<(), String> {
    let Some(program) = argv.first() else {
        return Err(format!("{subject} is empty"));
    };
    if program.is_empty() {
        return Err(format!(
            "{subject}'s first element is empty, so it names no program to run; only the \
             ARGUMENTS after it may be empty"
        ));
    }
    if argv.iter().any(|element| element.contains('\0')) {
        return Err(format!(
            "{subject} contains a NUL byte, which cannot survive being passed to a program"
        ));
    }
    Ok(())
}

/// Refuse a vector whose PROGRAM (`argv[0]`) is [`CWD_PLACEHOLDER`]:
/// substituting there would make the session's working directory the
/// thing this session tries to exec, rather than an argument passed to it.
///
/// `subject` follows [`ensure_executable_argv`]'s naming convention, and
/// the `Err` text is user-facing verbatim for the same reason: callers
/// wrap it in whichever `ErrorKind` their boundary uses rather than
/// reformatting it.
///
/// Kept separate from [`ensure_executable_argv`] rather than folded into
/// it: that rule is placeholder-agnostic (emptiness and NUL are wrong in
/// any argv, filled or not) and its wording says nothing about
/// placeholders, whereas this one only has meaning where a vector is
/// accepted with its placeholders still unfilled. Folding them together
/// would put placeholder wording into every executability refusal, and
/// would tie a generic rule to a concept only some of its callers have.
///
/// An empty `argv` is `Ok` here — there is no program slot to refuse, and
/// refusing emptiness itself is [`ensure_executable_argv`]'s job.
pub fn ensure_no_cwd_program(subject: &str, argv: &[String]) -> Result<(), String> {
    if argv.first().map(String::as_str) == Some(CWD_PLACEHOLDER) {
        return Err(format!(
            "{subject}'s first element is {CWD_PLACEHOLDER}, so substituting the working \
             directory would make it the PROGRAM this session tries to run; the placeholder \
             belongs in an argument slot"
        ));
    }
    Ok(())
}

/// [`ensure_executable_argv`] plus the three rules that are about a RESUME
/// template specifically.
///
/// A present-but-empty template gets its own wording rather than the
/// generic "is empty", because omitting the field entirely is a different
/// request (this kind's default, or no resume invocation at all) and the
/// message has to say which one the caller probably meant.
///
/// The second rule is the sharp one: [`CONVERSATION_PLACEHOLDER`] may not
/// be the PROGRAM. Substitution replaces that element with a captured
/// conversation id, so a template shaped `["{conversation}", ...]` turns
/// into an argv whose `argv[0]` is a UUID read off disk — a restart that
/// tries to execute the conversation identity. It passes every other check
/// (the vector is non-empty, `argv[0]` is non-empty, the placeholder is
/// present so an integrated kind is satisfied), which is exactly why it
/// needs naming here rather than being caught by accident.
///
/// The third rule is the same shape, for the other placeholder: delegated
/// to [`ensure_no_cwd_program`] so a template starting with
/// [`CWD_PLACEHOLDER`] gets the identical wording a wrapper invocation
/// gets at every other boundary that checks it, rather than a
/// resume-template-specific paraphrase of the same fact.
pub fn ensure_resume_template(template: &[String]) -> Result<(), String> {
    if template.is_empty() {
        return Err(
            "resume template is present but empty; omit it entirely to mean \"this kind's \
             default\" or \"no resume invocation\""
                .to_string(),
        );
    }
    ensure_executable_argv("resume template", template)?;
    if template[0] == CONVERSATION_PLACEHOLDER {
        return Err(format!(
            "resume template's first element is {CONVERSATION_PLACEHOLDER}, so substituting the \
             captured conversation identity would make it the PROGRAM this session tries to run; \
             the placeholder belongs in an argument slot"
        ));
    }
    ensure_no_cwd_program("resume template", template)?;
    Ok(())
}

/// The `FARHELM_AGENT_HOOKS` opt-out (plan D5): which agent kinds get the
/// per-launch identity hook ([`AgentIntegration::hook_argv`]) appended to
/// their argv at all.
///
/// Grok and Antigravity sit outside this switch. Users own their hook
/// configuration, independently of the flags Farhelm adds at launch.
///
/// This is a SEAM value, not a live environment lookup.
/// [`crate::service::SupervisorSeams::agent_hooks`] carries exactly one of
/// these, set ONCE when the
/// supervisor process starts — `farhelm supervisor run`'s CLI arm reads
/// the environment variable and calls [`parse_agent_hooks`] exactly once,
/// never here and never per-launch — so [`Default`] below is
/// UNCONDITIONALLY `All` rather than a live read of the environment.
/// Keeping the environment out of this type entirely is what lets every
/// seam-level test set the value directly instead of mutating the test
/// process's environment, which this repo's tests never do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AgentHooks {
    /// Every integration with an automatic reporter gets it. The default,
    /// and the only
    /// value a supervisor started with the environment variable unset (or
    /// set to `all`, or the empty string) ever produces. `#[default]`
    /// spells the same "unconditionally `All`, never a live environment
    /// read" contract this type's own doc comment states — a derived
    /// `Default` cannot accidentally grow a side effect the way a hand-
    /// written `fn default()` could.
    #[default]
    All,
    /// No automatically installed reporter runs, so those integrations gain
    /// no new identity through automatic reporting.
    /// Grok and Antigravity callbacks already installed, by hand or by an earlier opted-in launch, are unaffected.
    None,
    /// Exactly these automatically configured kinds get their reporter. A
    /// disabled kind gains no new identity through automatic reporting. An [`AgentKind::Generic`] entry would be inert rather
    /// than rejected —
    /// `allows` is never asked about it because the caller skips kinds with
    /// no integration before consulting this value.
    Only(Vec<AgentKind>),
}

impl AgentHooks {
    /// Whether `kind` should have the identity hook appended to its argv.
    ///
    /// Searches `Only` with [`Vec::contains`] rather than a set: `AgentKind`
    /// derives `Eq` but neither `Hash` nor `Ord` (farhelm-proto's `lib.rs`),
    /// and adding either derive to a wire-protocol enum just to back a set
    /// here would be a proto-crate change in service of a supervisor-crate
    /// convenience. The configured list is short by construction, and it is
    /// a `Vec`, so a value like
    /// `claude,claude` holds a duplicate; `contains` answers the same
    /// either way, which is why the parser does not bother de-duplicating.
    pub fn allows(&self, kind: AgentKind) -> bool {
        match self {
            AgentHooks::All => true,
            AgentHooks::None => false,
            AgentHooks::Only(kinds) => kinds.contains(&kind),
        }
    }

    /// Whether this opt-out leaves `kind` with no reporter, so a launch of it
    /// never names a new conversation (a named Restart with then clears the
    /// old capture). Grok and Antigravity use user-owned callbacks that this
    /// switch cannot remove (see [`parse_agent_hooks`]).
    #[warn(clippy::wildcard_enum_match_arm)]
    pub fn silences(&self, kind: AgentKind) -> bool {
        match kind {
            AgentKind::Claude
            | AgentKind::Codex
            | AgentKind::Goose
            | AgentKind::Pi
            | AgentKind::Omp
            | AgentKind::Muse => !self.allows(kind),
            AgentKind::Grok
            | AgentKind::Antigravity
            | AgentKind::ClaudeDirect
            | AgentKind::CodexDirect
            | AgentKind::AntigravityAcp
            | AgentKind::Custom
            | AgentKind::Generic => false,
        }
    }
}

/// Parse the `FARHELM_AGENT_HOOKS` environment variable's value into an
/// [`AgentHooks`]. THE ONLY PARSER of that variable in this codebase —
/// every other reader of the opt-out consults the seam value this
/// produces, never the environment again. That is also why the
/// environment READ itself lives in `farhelm supervisor run`'s CLI arm
/// rather than here: keeping this function pure (a `&str` in, an
/// `AgentHooks` out, no side effects) is what lets it be unit-tested
/// without a test process ever setting an environment variable
/// (the testability rule in .agents/test-authoring.md forbids that).
///
/// ## Grammar
///
/// - `all` — also what an EMPTY string means, so a variable that is SET
///   but blank behaves the same as one that is unset — maps to
///   [`AgentHooks::All`].
/// - `none` maps to [`AgentHooks::None`].
/// - Anything else is read as a comma-separated list of kind names
///   (`claude`, `codex`, `goose`, `pi`, `omp`, `muse`, `grok`, `antigravity` — the automatically configured
///   kinds, spelled as the protocol spells each [`AgentKind`], rather than a
///   spelling invented for this variable). Whitespace around each token is trimmed, and matching is
///   case-insensitive throughout this grammar: this is a value a human
///   types into a shell profile, not a wire format, so tolerating `Claude`
///   or `ALL` costs nothing and saves a support question.
///
/// An EMPTY element is not tolerated: `claude,,codex`, `,claude` and
/// `codex,` all trim to a token that is no kind name at all and therefore
/// take the unrecognized-token path below. That is deliberate rather than
/// incidental — a stray comma is a typo in an opt-out, and the warning
/// that names it is worth more than silently accepting a value the person
/// who typed it may have meant differently.
///
/// ## Failure mode: fail open, not partially
///
/// A token outside the grammar invalidates the whole value. For Grok and Antigravity the policy only controls writes
/// before launch. The agent can still discover hooks already on disk. A `tracing::warn!` names the bad
/// token and the full offending value, and the result is `All`. The
/// reasoning is that this variable is an opt-OUT — a typo in it must not
/// silently turn into "opt out of everything" (which is what an
/// unrecognized-token-means-None reading would do), so the safe failure
/// direction is falling back to behaving as if the variable were never
/// set.
pub fn parse_agent_hooks(value: &str) -> AgentHooks {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return AgentHooks::All;
    }
    if trimmed.eq_ignore_ascii_case("none") {
        return AgentHooks::None;
    }
    let mut kinds = Vec::new();
    for token in trimmed.split(',') {
        let token = token.trim();
        match token.to_ascii_lowercase().as_str() {
            "claude" => kinds.push(AgentKind::Claude),
            "codex" => kinds.push(AgentKind::Codex),
            "goose" => kinds.push(AgentKind::Goose),
            "pi" => kinds.push(AgentKind::Pi),
            "omp" => kinds.push(AgentKind::Omp),
            "muse" => kinds.push(AgentKind::Muse),
            "grok" => kinds.push(AgentKind::Grok),
            "antigravity" => kinds.push(AgentKind::Antigravity),
            _ => {
                tracing::warn!(
                    token,
                    value,
                    "FARHELM_AGENT_HOOKS contains an unrecognized token; falling back to \
                     the default (every kind hooked) rather than guessing what was meant"
                );
                return AgentHooks::All;
            }
        }
    }
    AgentHooks::Only(kinds)
}

/// The `FARHELM_AGENT_INSTRUCTIONS` switch: whether an injected integration
/// also delivers the pointer that tells the agent `farhelm agent
/// instructions` exists.
///
/// A SEAM value on exactly the terms [`AgentHooks`] above is one — set
/// once from `farhelm supervisor run`'s CLI arm, never read from the
/// environment below that line — and for one reason beyond consistency:
/// Codex fires `SessionStart` at the user's first prompt, which can be
/// hours after the launch. A live environment read would let a session
/// launched under one setting announce under another.
///
/// It is deliberately NOT folded into `AgentHooks`. The two answer
/// different questions and fail in different directions: turning hooks off
/// costs automatic identity reporting (with no effect on manual Grok callbacks),
/// while turning instructions off costs an
/// agent knowing the CLI exists and nothing else. Someone who wants a silent
/// launch but working resume must be able to say so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgentInstructions {
    /// The injected integration delivers the pointer. The default, and what
    /// an unset or empty variable means.
    #[default]
    On,
    /// The injected integration omits the pointer. Identity capture is
    /// untouched: the report still happens, and the only difference is a
    /// session whose agent was never told about `farhelm agent`.
    Off,
}

impl AgentInstructions {
    /// Whether a launch's injected hook should be given `--announce`.
    pub fn announces(self) -> bool {
        matches!(self, AgentInstructions::On)
    }
}

/// Parse the `FARHELM_AGENT_INSTRUCTIONS` environment variable's value.
/// THE ONLY PARSER of that variable, on the same terms as
/// [`parse_agent_hooks`]: pure, `&str` in and a value out, so the
/// environment READ can live in the CLI arm and no test ever has to mutate
/// its own process's environment.
///
/// ## Grammar
///
/// `on` — also what an EMPTY string means, so a variable that is set but
/// blank behaves like one that is unset — and `off`. Surrounding
/// whitespace is trimmed and matching is case-insensitive, because this is
/// a value someone types into a shell profile rather than a wire format.
///
/// ## Failure mode: fail open
///
/// Anything else warns, names the value, and yields [`AgentInstructions::On`].
/// Same direction as its neighbour and same reasoning: this is a switch
/// whose OFF position removes a feature, so a typo must not silently turn
/// into "off". A user who meant to disable it and mistyped gets a warning
/// naming what they wrote; a user who gets no warning got what they asked
/// for.
pub fn parse_agent_instructions(value: &str) -> AgentInstructions {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("on") {
        return AgentInstructions::On;
    }
    if trimmed.eq_ignore_ascii_case("off") {
        return AgentInstructions::Off;
    }
    tracing::warn!(
        value,
        "FARHELM_AGENT_INSTRUCTIONS is neither on nor off; falling back to the default (on) \
         rather than guessing what was meant"
    );
    AgentInstructions::On
}

/// The executable basename this kind's agent runs as, or `None` for
/// Generic, which names no one program.
///
/// No session's kind is derived from it any more (a launch states its kind);
/// what remains is the process-tree checks, which treat these names as
/// another integrated agent's runtime. Exhaustive so a new kind decides
/// whether it has such a name.
#[warn(clippy::wildcard_enum_match_arm)]
pub fn executable_basename(kind: AgentKind) -> Option<&'static str> {
    match kind {
        AgentKind::Claude | AgentKind::ClaudeDirect => Some("claude"),
        AgentKind::Codex | AgentKind::CodexDirect => Some("codex"),
        AgentKind::Goose => Some("goose"),
        AgentKind::Pi => Some("pi"),
        AgentKind::Omp => Some("omp"),
        AgentKind::Grok => Some("grok"),
        AgentKind::Antigravity | AgentKind::AntigravityAcp => Some("agy"),
        AgentKind::Muse | AgentKind::Custom | AgentKind::Generic => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The helm's extra instructions (today the blocked-agent instruction) reach an agent only through the launch's
    /// own start expansion, so each kind that delivers the pointer must also carry them exactly once (its turn-end
    /// hook must not repeat them every turn), and a kind that delivers nothing, or a launch with instructions off,
    /// must not carry them at all. Specified: for every kind, a start expansion with hooks on, instructions on and an
    /// extra instruction holds that instruction exactly once across its arguments, environment and per-launch profile
    /// when the kind
    /// supports instruction injection and never otherwise, and never with instructions off.
    ///
    /// A direct-integration kind is exempt: it gets its instructions in the system prompt it sends over its
    /// protocol, not in a start expansion, so its expansion carries none whatever the kind answers.
    #[test]
    fn extra_instructions_ride_the_start_expansion_once_where_instructions_are_delivered() {
        const MARK: &str = "extra-instruction-mark";
        for &kind in AgentKind::ALL {
            match kind.stream_kind() {
                farhelm_proto::StreamKind::Grid => {}
                farhelm_proto::StreamKind::DirectAgent => continue,
            }
            let Some(integration) = integration_for(kind) else {
                assert!(!kind.supports_instruction_injection(), "{kind:?}");
                continue;
            };
            let count = |instructions| {
                let expansion = integration.farhelm_args(
                    LaunchPhase::Start,
                    &HookPolicy {
                        hooks: &AgentHooks::All,
                        instructions,
                        exe: Some("/opt/farhelm"),
                        vendor_extension: Some("/state/reporter.ts"),
                        codex_endpoint: None,
                        session_id: "session-1",
                        supervisor_socket: Some("/state/supervisor.sock"),
                        extra_instructions: Some(MARK),
                        generation: 1,
                        overrides: &crate::agent_kind::ConfigOverrides::NONE,
                        declared_command: None,
                    },
                );
                expansion
                    .args
                    .iter()
                    .chain(expansion.env.iter().map(|(_, value)| value))
                    .chain(expansion.profile.iter().map(|profile| &profile.contents))
                    .map(|text| text.matches(MARK).count())
                    .sum::<usize>()
            };
            let expected = usize::from(kind.supports_instruction_injection());
            assert_eq!(
                count(AgentInstructions::On),
                expected,
                "{kind:?} with instructions on"
            );
            assert_eq!(
                count(AgentInstructions::Off),
                0,
                "{kind:?} with instructions off"
            );
        }
    }

    /// Pin the launch capability independently of the drift suite's inventory so lost delivery also fails a test, and
    /// pin `AgentKind::supports_instruction_injection`, which Settings names the agents under "Ask agents to notify
    /// when blocked" from, to what each integration's start expansion actually carries. Specified: for every kind, the
    /// start expansion differs with instructions on and off exactly when `supports_instruction_injection` says so.
    ///
    /// A direct-integration kind is exempt for the reason the test above gives: its delivery is over its protocol,
    /// which the supervisor's direct-agent runtime owns and tests.
    #[test]
    fn instruction_delivery_follows_the_start_expansion() {
        for &kind in AgentKind::ALL {
            match kind.stream_kind() {
                farhelm_proto::StreamKind::Grid => {}
                farhelm_proto::StreamKind::DirectAgent => continue,
            }
            assert_eq!(
                delivers_instructions(kind),
                kind.supports_instruction_injection(),
                "{kind:?}"
            );
        }
    }

    /// An approval card for a Restart shows the start command only for the agents
    /// `AgentKind::restart_can_start_fresh` names (R-6CE4M), while this module decides which Restarts run it. If the two
    /// drifted apart, a user would approve a resume and get a fresh start that the card never mentioned.
    ///
    /// Specified: for every kind, given a captured conversation with a transcript file, `unsaved_conversation_check`
    /// names a file to look for exactly when the kind says its Restart can start fresh.
    ///
    /// The capture has to be in the kind's own stored form, because a fallback added for that kind would read only that
    /// form and answer nothing for another agent's. The kinds that store a plain ID have no form that names a file, so
    /// Claude's stands in. A kind that gets such a form needs it here too.
    #[test]
    fn restarts_that_can_start_fresh_are_the_ones_cards_name() {
        for &kind in AgentKind::ALL {
            let typed = |vendor| {
                encode_locator(
                    vendor,
                    SessionLocator {
                        version: 1,
                        session_id: "conv-1".to_string(),
                        session_file: Some("/transcripts/conv-1.jsonl".to_string()),
                    },
                )
            };
            let captured = match kind {
                AgentKind::Codex => {
                    let stored = concat!(
                        r#"codex:{"version":1,"runtime_session_id":"0194fdc4-8c7c-7a1c-9f2e-abcdef012345","#,
                        r#""session_file":"/transcripts/rollout-1.jsonl","thread_id":"thread-1","resumable":true}"#
                    );
                    codex::CodexLocator::parse(stored).map(|_| stored.to_string())
                }
                AgentKind::Grok => encode_grok_report(
                    "020c79ed-12ed-4c2d-999a-a9fc14ce9940".to_string(),
                    Some("/transcripts/updates.jsonl".to_string()),
                    Some("2026-09-22T12:00:00Z"),
                ),
                AgentKind::Pi => typed(LocatorVendor::Pi),
                AgentKind::Omp => typed(LocatorVendor::Omp),
                AgentKind::Claude
                | AgentKind::Goose
                | AgentKind::Antigravity
                | AgentKind::ClaudeDirect
                | AgentKind::CodexDirect
                | AgentKind::AntigravityAcp
                | AgentKind::Muse
                | AgentKind::Custom
                | AgentKind::Generic => typed(LocatorVendor::Claude),
            }
            .expect("the premise: a conversation with a transcript can be stored");
            assert_eq!(
                unsaved_conversation_check(kind, Some(&captured)).is_some(),
                kind.restart_can_start_fresh(),
                "{kind:?}"
            );
        }
    }

    /// A snapshot with exactly this kind and resume command, for tests of
    /// capture and restart that need no launch around them. Production
    /// snapshots come only from [`IntegrationSnapshot::of`].
    fn test_snapshot(kind: AgentKind, resume_template: Option<Vec<String>>) -> IntegrationSnapshot {
        IntegrationSnapshot {
            restart_compatibility_refusal: None,
            custom_reporting: None,
            kind,
            wrapper_prefix_words: 0,
            resume_template,
        }
    }

    /// A startup file can redirect a bearer by changing just the URL.
    /// Both Claude launches must ask the shim to restore the selected
    /// pair and leave the user's environment alone without a selection.
    #[test]
    fn both_claude_launches_stage_only_a_selected_endpoint() {
        for kind in [AgentKind::Claude, AgentKind::ClaudeDirect] {
            let snapshot = test_snapshot(kind, None);
            let mut credentials = crate::recipe_credentials::RecipeCredentials::default();
            assert!(snapshot.stage_endpoint(&mut credentials).is_none());
            assert!(credentials.env.is_empty());

            let url = "https://provider.invalid";
            credentials
                .env
                .insert("ANTHROPIC_BASE_URL".into(), url.into());
            credentials
                .env
                .insert("ANTHROPIC_AUTH_TOKEN".into(), "fixture".into());
            assert!(matches!(
                snapshot.stage_endpoint(&mut credentials),
                Some(LaunchEndpoint::Claude)
            ));
            assert_eq!(credentials.env["FARHELM_LAUNCH_CLAUDE_BASE_URL"], url);
            assert_eq!(
                credentials.env["FARHELM_LAUNCH_CLAUDE_AUTH_TOKEN"],
                "fixture"
            );
        }
    }

    /// The resume command an agent launch of `kind` composes from a bare
    /// `program` (the helm's `launches::compile`), for tests that need a
    /// realistic integrated snapshot.
    fn composed_resume(program: &str, suffix: &[&str]) -> Option<Vec<String>> {
        let mut resume = vec![program.to_string()];
        resume.extend(suffix.iter().map(|element| element.to_string()));
        Some(resume)
    }

    /// Codex's process ownership flag survives every hook decision on start
    /// and resume, while the hook's success or exact skip reason stays intact.
    /// Otherwise disabling reporting could also move commands outside their
    /// Farhelm session. A missing executable models the non-UTF-8 hook seam;
    /// supervisor startup rejects such paths before a live launch reaches it.
    ///
    /// Specified: a hooked launch adds the trust bypass, `--enable hooks` and
    /// `--profile` naming this session's generation; a skipped one, with
    /// nothing else to carry, names no profile and has none to write.
    #[test]
    fn codex_no_daemon_preserves_the_hook_decision() {
        for phase in [LaunchPhase::Start, LaunchPhase::Resume] {
            for (hooks, exe, skipped) in [
                (AgentHooks::All, Some("/opt/farhelm"), None),
                (
                    AgentHooks::None,
                    Some("/opt/farhelm"),
                    Some(HOOKS_DISABLED_REASON),
                ),
                (AgentHooks::All, None, Some(EXE_NOT_UTF8_REASON)),
            ] {
                let policy = HookPolicy {
                    hooks: &hooks,
                    instructions: AgentInstructions::On,
                    exe,
                    vendor_extension: None,
                    codex_endpoint: None,
                    session_id: "session-1",
                    supervisor_socket: Some("/state/supervisor.sock"),
                    extra_instructions: None,
                    generation: 1,
                    overrides: &crate::agent_kind::ConfigOverrides::NONE,
                    declared_command: None,
                };
                let expansion = CodexIntegration.farhelm_args(phase, &policy);
                assert_eq!(expansion.args[0], "--no-daemon");
                assert!(expansion.env.is_empty());
                assert_eq!(expansion.hooked, skipped.is_none());
                match (skipped, expansion.log) {
                    (None, HookLog::Injected) => {
                        assert_eq!(
                            &expansion.args[1..],
                            [
                                "--dangerously-bypass-hook-trust",
                                "--enable",
                                "hooks",
                                "--profile",
                                "farhelm-session-1-1"
                            ]
                        );
                        assert!(expansion.profile.is_some());
                    }
                    (Some(expected), HookLog::Skipped(actual)) => {
                        assert_eq!(actual, expected);
                        assert_eq!(expansion.args, ["--no-daemon"]);
                        assert!(expansion.profile.is_none());
                    }
                    _ => panic!("the ownership flag must preserve the hook log decision"),
                }
            }
        }
    }

    /// Provider selection survives a hook opt-out on both phases. The environment key points to a secret
    /// supplied separately, and a tokenless recipe leaves that key out of Codex's config. Specified: the provider
    /// lives in the launch's profile, named by `--profile`, and the profile never holds a bearer token: it sits in
    /// the user's own Codex home, where nothing protects it the way the child environment is protected.
    #[test]
    fn codex_recipe_endpoint_is_independent_of_hooks() {
        use crate::recipe_credentials::{CODEX_ENDPOINT_TOKEN_ENV, CodexEndpoint};

        let base_url = "https://example.invalid/v1/\"quoted\"/\\path/🗺";
        for phase in [LaunchPhase::Start, LaunchPhase::Resume] {
            for has_token in [false, true] {
                let endpoint = CodexEndpoint {
                    base_url: base_url.into(),
                    has_token,
                };
                let expansion = CodexIntegration.farhelm_args(
                    phase,
                    &HookPolicy {
                        hooks: &AgentHooks::None,
                        instructions: AgentInstructions::Off,
                        exe: Some("/opt/farhelm"),
                        vendor_extension: None,
                        codex_endpoint: Some(&endpoint),
                        session_id: "session-1",
                        supervisor_socket: Some("/state/supervisor.sock"),
                        extra_instructions: None,
                        generation: 1,
                        overrides: &crate::agent_kind::ConfigOverrides::NONE,
                        declared_command: None,
                    },
                );
                assert_eq!(
                    expansion.args,
                    ["--no-daemon", "--profile", "farhelm-session-1-1"]
                );
                assert!(expansion.env.is_empty());
                assert!(!expansion.hooked);
                let contents = &expansion
                    .profile
                    .expect("an endpoint needs a profile")
                    .contents;
                assert!(!contents.to_lowercase().contains("bearer"), "{contents}");
                let doc: toml::Value = toml::from_str(contents).unwrap();
                assert_eq!(doc["model_provider"].as_str(), Some("farhelm"));
                let provider = &doc["model_providers"]["farhelm"];
                assert_eq!(provider["base_url"].as_str(), Some(base_url));
                assert_eq!(provider["wire_api"].as_str(), Some("responses"));
                assert_eq!(provider["requires_openai_auth"].as_bool(), Some(false));
                assert_eq!(
                    provider.get("env_key").and_then(toml::Value::as_str),
                    has_token.then_some(CODEX_ENDPOINT_TOKEN_ENV)
                );
                assert!(provider.get("experimental_bearer_token").is_none());
            }
        }
    }

    /// A policy for Codex's `{farhelm_args}` with these overrides and hooks, for the profile tests below.
    fn codex_profile_of(
        hooks: &AgentHooks,
        overrides: &ConfigOverrides,
        endpoint: Option<&crate::recipe_credentials::CodexEndpoint>,
    ) -> FarhelmArgs {
        CodexIntegration.farhelm_args(
            LaunchPhase::Start,
            &HookPolicy {
                hooks,
                instructions: AgentInstructions::On,
                exe: Some("/opt/farhelm"),
                vendor_extension: None,
                codex_endpoint: endpoint,
                session_id: "session-1",
                supervisor_socket: Some("/state/supervisor.sock"),
                extra_instructions: None,
                generation: 4,
                overrides,
                declared_command: None,
            },
        )
    }

    /// Spec: a Codex launch's profile carries the reasoning effort and the
    /// workspace trust exactly when the launch has them to add, as
    /// `model_reasoning_effort` and a `projects` entry for the resolved
    /// directory, with the recipe for asking Codex its home beside it (whose
    /// advice blames nothing about a custom command); a
    /// launch that is not Guarded carries none of Guarded's approval and
    /// sandbox keys; and a launch with nothing to carry (hooks off, no
    /// override, no endpoint) names no profile and has no probe at all.
    ///
    /// Why: these settings used to travel as `-c` overrides, which Codex
    /// 0.177 deprecated. A profile that dropped one would silently change how
    /// the agent runs, and one written for nothing would leave a file in the
    /// user's Codex home with no reason to be there. The advice ends the
    /// refusal a user sees when the probe gets no answer. A command launch is
    /// never probed (R-3E2NR), so the advice may offer one as the way out for
    /// a wrapper that asks for input, but advice to check the `codex` on a
    /// custom command's `PATH` would point at something that cannot be the
    /// cause.
    #[test]
    fn codex_profile_carries_each_override_only_when_present() {
        let directory = "/work/\"quoted\" dir";
        for effort in [None, Some("high".to_string())] {
            for trust in [None, Some(true), Some(false)] {
                let overrides = ConfigOverrides {
                    effort: effort.clone(),
                    workspace_trust: trust.map(|trusted| (trusted, directory.to_string())),
                    guarded: false,
                };
                let expansion = codex_profile_of(&AgentHooks::None, &overrides, None);
                if effort.is_none() && trust.is_none() {
                    assert_eq!(expansion.args, ["--no-daemon"]);
                    assert!(expansion.profile.is_none());
                    assert!(expansion.home_probe.is_none(), "no profile, no probe");
                    continue;
                }
                assert_eq!(
                    expansion.args,
                    ["--no-daemon", "--profile", "farhelm-session-1-4"]
                );
                // Every profile comes with the way to ask Codex where to put it.
                // The recipe is only for structured launches (a command launch
                // is never probed), so its advice must not send a custom
                // command's user looking at a `codex` on their `PATH`.
                let probe = expansion.home_probe.expect("a home probe recipe");
                assert_eq!(probe.arguments, ["app-server", "--listen", "stdio://"]);
                assert!(!probe.advice.contains("PATH"), "{}", probe.advice);
                assert_eq!(probe.home_pointer, "/result/codexHome");
                let profile = expansion.profile.expect("a profile");
                assert_eq!(profile.home_env, "CODEX_HOME");
                assert_eq!(profile.home_fallback, ".codex");
                assert_eq!(profile.file_name, "farhelm-session-1-4.config.toml");
                let doc: toml::Value = toml::from_str(&profile.contents).unwrap();
                assert_eq!(
                    doc.get("model_reasoning_effort")
                        .and_then(toml::Value::as_str),
                    effort.as_deref()
                );
                assert_eq!(
                    doc.get("projects")
                        .map(|projects| projects[directory]["trust_level"].as_str().unwrap()),
                    trust.map(|trusted| if trusted { "trusted" } else { "untrusted" })
                );
                assert!(doc.get("hooks").is_none(), "hooks are off");
                assert!(doc.get("model_provider").is_none(), "no endpoint");
                for key in ["approval_policy", "sandbox_mode", "approvals_reviewer"] {
                    assert!(doc.get(key).is_none(), "not Guarded, yet {key} is set");
                }
            }
        }
    }

    /// Spec: a Guarded Codex launch's profile carries exactly three settings
    /// for it, `approval_policy = "on-request"`, `sandbox_mode =
    /// "workspace-write"` and `approvals_reviewer = "auto_review"`, and a
    /// Guarded launch with nothing else to carry (hooks off, no effort, no
    /// trust, no endpoint) still gets a profile, its `--profile` argument and
    /// the home probe.
    ///
    /// Why: `--approve-for-me` covers only the conversation a launch opens,
    /// and these lines are what keep a later `/new` or `/clear` conversation
    /// in the same Codex process Guarded (R-ANTM3, R-T7RS3). Codex ignores
    /// an unknown key silently, so a misspelled key would quietly drop the
    /// guarantee; the words are pinned here rather than read from the shared
    /// constant. Without the second half, a Guarded session with hooks off
    /// would name no profile, and its later conversations would run on the
    /// user's own approval settings.
    #[test]
    fn codex_guarded_profile_carries_exactly_its_three_settings() {
        let overrides = ConfigOverrides {
            guarded: true,
            ..ConfigOverrides::NONE
        };
        let expansion = codex_profile_of(&AgentHooks::None, &overrides, None);
        assert_eq!(
            expansion.args,
            ["--no-daemon", "--profile", "farhelm-session-1-4"]
        );
        assert!(expansion.home_probe.is_some(), "a profile needs its probe");
        let contents = expansion
            .profile
            .expect("Guarded alone needs a profile")
            .contents;
        let doc: toml::Value = toml::from_str(&contents).unwrap();
        let mut keys = doc
            .as_table()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>();
        keys.sort_unstable();
        assert_eq!(
            keys,
            ["approval_policy", "approvals_reviewer", "sandbox_mode"],
            "Guarded alone adds exactly its own keys: {contents}"
        );
        assert_eq!(doc["approval_policy"].as_str(), Some("on-request"));
        assert_eq!(doc["sandbox_mode"].as_str(), Some("workspace-write"));
        assert_eq!(doc["approvals_reviewer"].as_str(), Some("auto_review"));
    }

    /// Spec: with hooks on, the profile declares Farhelm's SessionStart and
    /// Stop hooks as command hooks running the farhelm executable with a
    /// 60 second timeout, and every override composes with them into one
    /// valid TOML document that opens with a comment saying whose file it is.
    ///
    /// Why: Codex rejects a malformed profile outright (verified against
    /// 0.177.1), which would fail the launch rather than degrade it, and a
    /// user who finds a leftover file needs to know it is safe to delete.
    #[test]
    fn codex_hooked_profile_composes_every_section_into_one_document() {
        let endpoint = crate::recipe_credentials::CodexEndpoint {
            base_url: "https://example.invalid/v1".into(),
            has_token: true,
        };
        let overrides = ConfigOverrides {
            effort: Some("low".into()),
            workspace_trust: Some((true, "/work".into())),
            guarded: true,
        };
        let expansion = codex_profile_of(&AgentHooks::All, &overrides, Some(&endpoint));
        assert!(expansion.hooked);
        let contents = expansion.profile.expect("a profile").contents;
        assert!(contents.starts_with("# Written by Farhelm"), "{contents}");
        let doc: toml::Value = toml::from_str(&contents).unwrap();
        for event in ["SessionStart", "Stop"] {
            let hook = &doc["hooks"][event][0]["hooks"][0];
            assert_eq!(hook["type"].as_str(), Some("command"), "{event}");
            assert_eq!(hook["timeout"].as_integer(), Some(60), "{event}");
            assert!(
                hook["command"].as_str().unwrap().contains("/opt/farhelm"),
                "{event}"
            );
        }
        assert_eq!(doc["model_reasoning_effort"].as_str(), Some("low"));
        assert_eq!(
            doc["projects"]["/work"]["trust_level"].as_str(),
            Some("trusted")
        );
        assert_eq!(doc["model_provider"].as_str(), Some("farhelm"));
        assert_eq!(doc["approvals_reviewer"].as_str(), Some("auto_review"));
    }

    /// Spec: a structured Codex launch's profile overrides are exactly its
    /// stored selection's effort and workspace trust, the trust naming the
    /// working directory with symlinks resolved; a selection without
    /// workspace trust (Custom flags that carry their own, R-6CA7Y) adds
    /// none; a command launch, and any other harness, gets no overrides.
    ///
    /// Why: the supervisor composes these from the selection alone and never
    /// reads the stored command for them (R-V7NRR). A launch an earlier helm
    /// stored with `-c model_reasoning_effort=…` or a trust marker keeps
    /// those words, which Codex ranks above the profile and which hold the
    /// same value, so the profile's copy changes nothing for it. Codex
    /// matches trust by the directory it sees after chdir (R-B4ZCE).
    #[test]
    fn codex_overrides_come_from_the_stored_selection_alone() {
        let temp = tempfile::tempdir().unwrap();
        let real = temp.path().join("real");
        std::fs::create_dir(&real).unwrap();
        let alias = temp.path().join("alias");
        std::os::unix::fs::symlink(&real, &alias).unwrap();
        let cwd = alias.to_str().unwrap();
        let resolved = real.canonicalize().unwrap().to_str().unwrap().to_string();
        let mut selection = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: Some(farhelm_proto::LaunchEffortValue::Known(
                farhelm_proto::LaunchEffort::High,
            )),
            permissions: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: Some(false),
        };

        assert_eq!(
            config_overrides(Some(&selection), cwd),
            ConfigOverrides {
                effort: Some("high".into()),
                workspace_trust: Some((false, resolved.clone())),
                guarded: false,
            }
        );
        selection.workspace_trust = Some(true);
        assert_eq!(
            config_overrides(Some(&selection), cwd).workspace_trust,
            Some((true, resolved))
        );

        selection.workspace_trust = None;
        selection.effort = None;
        assert_eq!(
            config_overrides(Some(&selection), cwd),
            ConfigOverrides::NONE,
            "a selection without effort or trust adds neither"
        );

        assert_eq!(config_overrides(None, cwd), ConfigOverrides::NONE);
        selection.harness = LaunchHarness::Claude;
        selection.workspace_trust = Some(true);
        assert_eq!(
            config_overrides(Some(&selection), cwd),
            ConfigOverrides::NONE
        );
    }

    /// Spec: a structured Codex launch carries Guarded's profile settings
    /// exactly when its stored selection chose Guarded; YOLO, Custom and a
    /// selection with no recorded mode (which counts as YOLO) carry none.
    /// For every other harness, a Guarded selection adds nothing to any
    /// per-launch configuration.
    ///
    /// Why: the profile's approval settings make a session's later
    /// conversations Guarded (R-ANTM3), so writing them for YOLO or Custom
    /// would quietly put approvals on a session the user chose to run
    /// without them, or override the user's own Custom flags. The choice
    /// comes from the stored selection, never the command (R-V7NRR). Only
    /// Codex has a per-launch configuration file today; the per-harness
    /// sweep makes a new harness's answer visible here.
    #[test]
    fn only_a_guarded_codex_selection_carries_guarded_settings() {
        use farhelm_proto::LaunchPermission;
        let cwd = "/";
        let selection = |harness, permissions| farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            harness,
            model: None,
            effort: None,
            permissions,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        for (permissions, guarded) in [
            (Some(LaunchPermission::Guarded), true),
            (Some(LaunchPermission::Yolo), false),
            (Some(LaunchPermission::Custom), false),
            (None, false),
        ] {
            assert_eq!(
                config_overrides(Some(&selection(LaunchHarness::Codex, permissions)), cwd),
                ConfigOverrides {
                    guarded,
                    ..ConfigOverrides::NONE
                },
                "{permissions:?}"
            );
        }
        for &harness in LaunchHarness::ALL {
            let overrides = config_overrides(
                Some(&selection(harness, Some(LaunchPermission::Guarded))),
                cwd,
            );
            assert_eq!(
                overrides.guarded,
                harness == LaunchHarness::Codex,
                "{harness:?}"
            );
        }
    }

    /// Sessions created before launch kinds go through each kind's legacy injection on Restart, and must get the
    /// extra instructions wherever that path already gives the pointer; a Pi or OMP Restart once got the pointer
    /// without them. Specified: for each kind's bare command, the legacy injection with hooks on, instructions on and
    /// an extra instruction carries it exactly once in the argv for Claude, Codex, Muse, Goose, Pi and OMP and not for
    /// Grok or Antigravity; with instructions off, never.
    ///
    /// Grok is the one kind whose answer here differs from `supports_instruction_injection`: every legacy Grok session
    /// is an old Grok, and only Grok Build 2.x is given instructions.
    #[test]
    fn extra_instructions_ride_the_legacy_injection_once_where_instructions_are_delivered() {
        const MARK: &str = "extra-instruction-mark";
        let hooks = AgentHooks::All;
        for (kind, program, expected) in [
            (AgentKind::Claude, "claude", 1),
            (AgentKind::Codex, "codex", 1),
            (AgentKind::Muse, "muse", 1),
            (AgentKind::Goose, "goose", 1),
            (AgentKind::Pi, "pi", 1),
            (AgentKind::Omp, "omp", 1),
            (AgentKind::Grok, "grok", 0),
            (AgentKind::Antigravity, "agy", 0),
        ] {
            let count = |instructions| {
                let injection = integration_for(kind)
                    .expect("integrated kind")
                    .inject_hooks(
                        vec![program.to_string()],
                        &HookPolicy {
                            hooks: &hooks,
                            instructions,
                            exe: Some("/opt/farhelm"),
                            vendor_extension: Some("/state/extension.js"),
                            codex_endpoint: None,
                            session_id: "session-1",
                            supervisor_socket: Some("/state/supervisor.sock"),
                            extra_instructions: Some(MARK),
                            generation: 1,
                            overrides: &crate::agent_kind::ConfigOverrides::NONE,
                            declared_command: None,
                        },
                    );
                injection
                    .argv
                    .iter()
                    .map(|word| word.matches(MARK).count())
                    .sum::<usize>()
            };
            assert_eq!(
                count(AgentInstructions::On),
                expected,
                "{kind:?} with instructions on"
            );
            assert_eq!(
                count(AgentInstructions::Off),
                0,
                "{kind:?} with instructions off"
            );
        }
    }

    /// Spec: a successful hook injection is logged as "injected" only for
    /// the hook-tail kinds (Claude, Codex, Muse); the reporter-extension kinds
    /// (Goose, Pi, OMP) succeed silently, a kind with no tail (Grok) returns
    /// silently unhooked, and a skip carries its reason.
    ///
    /// Why: the log decision moved out of the supervisor's service core into
    /// each kind's `inject_hooks`, where the argv/hooked characterization
    /// tests in `service::core` cannot see it. A kind that started logging
    /// success (as Pi and OMP briefly did during that move) changes the log
    /// stream operators read without failing any of them.
    #[test]
    fn each_kind_logs_its_hook_decision_as_before() {
        let hooks = AgentHooks::All;
        let policy = HookPolicy {
            hooks: &hooks,
            instructions: AgentInstructions::On,
            exe: Some("/opt/farhelm"),
            vendor_extension: Some("/state/extension.js"),
            codex_endpoint: None,
            session_id: "session-1",
            supervisor_socket: Some("/state/supervisor.sock"),
            extra_instructions: None,
            generation: 1,
            overrides: &crate::agent_kind::ConfigOverrides::NONE,
            declared_command: None,
        };
        let argv = |program: &str| vec![program.to_string()];
        let decide = |kind: AgentKind, program: &str| {
            let injection = integration_for(kind)
                .expect("integrated kind")
                .inject_hooks(argv(program), &policy);
            (injection.hooked, injection.log)
        };
        for (kind, program, hooked, logged_injected) in [
            (AgentKind::Claude, "claude", true, true),
            (AgentKind::Codex, "codex", true, true),
            (AgentKind::Muse, "muse", true, true),
            (AgentKind::Goose, "goose", true, false),
            (AgentKind::Pi, "pi", true, false),
            (AgentKind::Omp, "omp", true, false),
            (AgentKind::Grok, "grok", false, false),
            (AgentKind::Antigravity, "agy", false, false),
        ] {
            let (actual_hooked, log) = decide(kind, program);
            assert_eq!(actual_hooked, hooked, "{kind:?} hooked");
            match log {
                HookLog::Injected => assert!(logged_injected, "{kind:?} logged injected"),
                HookLog::Silent => assert!(!logged_injected, "{kind:?} was silent"),
                HookLog::Skipped(reason) => panic!("{kind:?} skipped: {reason:?}"),
            }
        }

        let off = AgentHooks::None;
        let disabled = HookPolicy {
            hooks: &off,
            ..policy
        };
        let injection = integration_for(AgentKind::Claude)
            .expect("claude integration")
            .inject_hooks(argv("claude"), &disabled);
        assert!(!injection.hooked);
        assert!(matches!(
            injection.log,
            HookLog::Skipped(HOOKS_DISABLED_REASON)
        ));
    }

    /// The positive interrupt hint prevents a still long-running Codex task
    /// from decaying to idle. These fixtures mirror the pinned widget's
    /// reduced-motion, animated, inline-context, and detail-row layouts.
    #[farhelm_testtrace::test]
    fn codex_working_hint_accepts_the_current_adjoining_status_widget() {
        for status in [
            "Working (3s • esc to interrupt)",
            "• Working (1m 02s • esc to interrupt)",
            "◦ Working (59m 59s • esc to interrupt)",
            "Working (2h 03m 09s • esc to interrupt) · compacting",
            "Working (4s • esc to interrupt)\n  └ Running a hook\n  └ Reading files\n    and checking output",
        ] {
            let busy = format!("agent output\n{status}\n\n› draft\n\ncustom footer");
            assert!(
                codex_working(&busy),
                "current status was not recognized: {status:?}"
            );
            // The 0.159.0 layout: two padding rows above the prompt, and two
            // indented footer rows under it.
            let real = format!(
                "agent output\n{status}\n\n\n› draft\n\n  model · context\n  ← for agents · ? for shortcuts"
            );
            assert!(
                codex_working(&real),
                "current status was not recognized in the 0.159.0 layout: {status:?}"
            );
        }
    }

    /// Status words in output history, quoted prose, synthetic labels, and
    /// malformed elapsed values must not pin a completed task at running.
    #[farhelm_testtrace::test]
    fn codex_working_hint_rejects_historical_and_unproved_status_shapes() {
        for screen in [
            "Working (3s • esc to interrupt)\ncompleted output\n\n› draft\n\ncustom footer",
            "agent output\nEarlier: Working (3s • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\nThinking (3s • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\n✻ Working (3s • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\nWorking (3 minutes • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\nWorking (60s • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\nWorking (+1m 02s • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\nWorking (1m +2s • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\nWorking (1h +2m 03s • esc to interrupt)\n\n› draft\n\ncustom footer",
            "agent output\nWorking (3s • esc to interrupt)\n  arbitrary transcript\n\n› draft\n\ncustom footer",
            "Working (3s • esc to interrupt)\n› draft",
            // History above an idle composer's run of blank rows, past the
            // padding a current widget is drawn with.
            "Working (3s • esc to interrupt)\n\n\n\n› draft\n\n  footer\n  ? for shortcuts",
            // An unindented row between the prompt and the last row is not
            // part of the composer.
            "agent output\nWorking (3s • esc to interrupt)\n\n› draft\nreply\n  footer",
        ] {
            assert!(
                !codex_working(screen),
                "unproved status claimed current work: {screen:?}"
            );
        }
    }

    /// The placeholder may not be the PROGRAM, and the shapes that put it
    /// anywhere else keep working.
    ///
    /// Substitution replaces the placeholder element with an identifier read
    /// off disk, so a template shaped `["{conversation}", ...]` resolves to
    /// an argv whose `argv[0]` is a conversation id — a restart that tries
    /// to execute the identity it was supposed to resume. It passes every
    /// other rule: the vector is non-empty, `argv[0]` is non-empty, and the
    /// placeholder IS present, so an integrated kind's own validation is
    /// satisfied by the very element that breaks it.
    ///
    /// The accepted half is not filler. The refusal has to be narrow enough
    /// that the wrapper idiom — `sh -c 'exec … "$1"' '' {conversation}` —
    /// still works, and the filled argv is asserted rather than merely the
    /// acceptance, so a rule that quietly stopped substituting would fail
    /// here too.
    #[farhelm_testtrace::test]
    fn the_conversation_placeholder_may_not_be_the_program() {
        let refused =
            ensure_resume_template(&[CONVERSATION_PLACEHOLDER.to_string(), "--resume".to_string()])
                .expect_err("a template whose program slot is the placeholder is unexecutable");
        assert!(
            refused.contains("PROGRAM"),
            "the refusal must say what would go wrong: {refused}"
        );

        let wrapper = vec![
            "sh".to_string(),
            "-c".to_string(),
            "exec claude --resume \"$1\"".to_string(),
            String::new(),
            CONVERSATION_PLACEHOLDER.to_string(),
        ];
        ensure_resume_template(&wrapper).expect("the placeholder in an ARGUMENT slot is the point");
        let snapshot = test_snapshot(AgentKind::Claude, Some(wrapper));
        assert_eq!(
            snapshot
                .filled_resume_argv("0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31")
                .expect("a plausible id fills the template"),
            [
                "sh",
                "-c",
                "exec claude --resume \"$1\"",
                "",
                "0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31"
            ],
            "the program stays the program and the identity lands in its own slot"
        );
    }

    /// `{cwd}` is meaningless unless EVERY occurrence in an argument slot
    /// gets filled — a wrapper is free to take the directory twice as two
    /// standalone arguments — while `--dir={cwd}` must stay untouched: the
    /// whole-element rule (shared with `{conversation}`) is what keeps
    /// substitution from splicing into the middle of an argument the user
    /// wrote. Also pins that substitution never introduces quoting: a path
    /// with a space survives as one element. `has_cwd_placeholder` is
    /// asserted on the same vectors so a substring-matching or always-false
    /// implementation would fail here rather than pass by accident.
    #[farhelm_testtrace::test]
    fn cwd_fills_every_matching_slot_and_only_whole_elements() {
        let argv = vec![
            "w".to_string(),
            "run".to_string(),
            CWD_PLACEHOLDER.to_string(),
            "claude".to_string(),
            "--dir={cwd}".to_string(),
            CWD_PLACEHOLDER.to_string(),
        ];
        assert!(has_cwd_placeholder(&argv, None));
        assert!(
            !has_cwd_placeholder(&["claude".to_string(), "--dir={cwd}".to_string()], None),
            "an embedded {{cwd}} is not a placeholder occurrence"
        );
        let filled = fill_cwd(argv, "/a b/c", None);
        assert!(
            !has_cwd_placeholder(&filled, None),
            "nothing is left to substitute once every whole-element match is filled"
        );
        assert_eq!(
            filled,
            ["w", "run", "/a b/c", "claude", "--dir={cwd}", "/a b/c"],
            "slots 2 and 5 are whole-element matches and must be replaced; slot 4 is `{{cwd}}` \
             embedded in a longer flag and must not be"
        );
    }

    /// Codex's project key must be built on the target after checkout
    /// resolution. Keep both trust levels and a quoted path in one `-c`
    /// element, or shell/config parsing could trust a different directory.
    #[farhelm_testtrace::test]
    fn codex_project_trust_uses_the_final_cwd_as_one_config_argument() {
        let cwd = "/not-present/a \"quoted\" \\ dir \u{7f}";
        for (marker, level) in [
            (CODEX_TRUSTED_CWD_PLACEHOLDER, "trusted"),
            (CODEX_UNTRUSTED_CWD_PLACEHOLDER, "untrusted"),
        ] {
            let argv = vec!["codex".to_string(), "-c".to_string(), marker.to_string()];
            assert!(has_cwd_placeholder(&argv, None));
            let filled = fill_cwd(argv, cwd, None);
            assert!(!has_cwd_placeholder(&filled, None));
            assert_eq!(filled.len(), 3);
            assert_eq!(
                filled[2],
                format!(
                    "projects={{{}={{trust_level=\"{level}\"}}}}",
                    toml_basic_string(cwd)
                )
            );
            assert!(filled[2].contains("\\u007F"));
            assert!(!filled[2].contains('\u{7f}'));
            let parsed: toml::Value = filled[2].parse().expect("Codex override is valid TOML");
            assert_eq!(
                parsed["projects"][cwd]["trust_level"].as_str(),
                Some(level),
                "the escaped path must remain one exact project key"
            );
        }
    }

    /// Antigravity trusts the canonical path, including characters that need
    /// JSON escaping. Saved literal arguments before or after the settings
    /// pair must keep their spelling through Restart or Replace.
    #[cfg(unix)]
    #[test]
    fn antigravity_trust_encodes_the_canonical_cwd_as_one_argument() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("path with \"quotes\" and \\");
        std::fs::create_dir(&path).unwrap();
        let alias = temp.path().join("alias");
        std::os::unix::fs::symlink(&path, &alias).unwrap();
        let canonical = path.canonicalize().unwrap();
        assert_ne!(alias, canonical);
        let cwd = alias.to_str().unwrap();
        let mut selection = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            harness: LaunchHarness::Antigravity,
            model: None,
            effort: None,
            permissions: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let argv = vec![
            "agy".to_owned(),
            "--custom-argument".to_owned(),
            ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER.to_owned(),
            "--settings".to_owned(),
            ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER.to_owned(),
            "--".to_owned(),
            "--settings".to_owned(),
            ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER.to_owned(),
        ];
        // Old custom arguments and authored Command text can carry this spelling.
        for source in [None, Some(&selection)] {
            assert!(!has_cwd_placeholder(&argv, source));
            assert_eq!(fill_cwd(argv.clone(), cwd, source), argv);
        }
        selection.workspace_trust = Some(true);
        assert!(has_cwd_placeholder(&argv, Some(&selection)));
        let filled = fill_cwd(argv.clone(), cwd, Some(&selection));
        assert!(!has_cwd_placeholder(&filled, Some(&selection)));
        assert_eq!(filled.len(), argv.len());
        assert_eq!(&filled[..4], &argv[..4]);
        assert_eq!(&filled[5..], &argv[5..]);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&filled[4]).unwrap(),
            serde_json::json!({ "trustedWorkspaces": [canonical.to_str().unwrap()] })
        );
    }

    /// A symlink spelling of the selected directory must authorize the
    /// directory Codex sees after chdir, rather than leave the prompt active
    /// because the config key names only the alias.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    fn codex_project_trust_resolves_a_symlinked_cwd() {
        let root = tempfile::tempdir().expect("workdir");
        let target = root.path().join("target");
        std::fs::create_dir(&target).expect("target directory");
        let alias = root.path().join("alias");
        std::os::unix::fs::symlink(&target, &alias).expect("directory alias");
        let filled = fill_cwd(
            vec![
                "codex".into(),
                "-c".into(),
                CODEX_TRUSTED_CWD_PLACEHOLDER.into(),
            ],
            alias.to_str().expect("fixture path is UTF-8"),
            None,
        );
        assert_eq!(
            filled[2],
            format!(
                "projects={{{}={{trust_level=\"trusted\"}}}}",
                serde_json::to_string(
                    target
                        .canonicalize()
                        .expect("canonical target")
                        .to_str()
                        .expect("fixture path is UTF-8")
                )
                .unwrap()
            )
        );
    }

    /// `{cwd}` may not be `argv[0]`: substitution would make the working
    /// directory the PROGRAM this session execs. `fill_slots` skips slot 0
    /// unconditionally as a backstop behind `ensure_no_cwd_program`, so a
    /// vector that reaches the fill with the placeholder first comes out
    /// unchanged rather than with a directory in the program name.
    #[farhelm_testtrace::test]
    fn cwd_never_fills_the_program_slot() {
        let argv = vec![CWD_PLACEHOLDER.to_string(), "x".to_string()];
        assert_eq!(fill_cwd(argv.clone(), "/tmp", None), argv);
    }

    /// A template with no `{cwd}` at all is the common case (every launch
    /// that does not use a wrapper), and it has to be a true no-op: no
    /// spurious element added, no existing element rewritten. Paired with
    /// `has_cwd_placeholder` returning `false`, since that predicate is
    /// what a caller consults to decide whether a fill is worth logging.
    #[farhelm_testtrace::test]
    fn cwd_fill_is_a_no_op_without_a_placeholder() {
        let argv = vec!["claude".to_string(), "--resume".to_string()];
        assert_eq!(fill_cwd(argv.clone(), "/tmp", None), argv);
        assert!(!has_cwd_placeholder(&argv, None));
    }

    /// Pins the ORDER contract: identity is substituted when the restart
    /// snapshot is built (`filled_resume_argv`, a per-restart call), `{cwd}`
    /// is substituted at SPAWN time (`fill_cwd`, called only from
    /// `Supervisor::prepare_launch`). A template that uses both
    /// placeholders must let `filled_resume_argv` touch only
    /// `{conversation}` and leave `{cwd}` for the later, separate call, and
    /// the second call must then find exactly that element left to fill.
    /// The test exercises the two pure substitution passes in that order;
    /// it does not drive `prepare_launch` itself.
    #[farhelm_testtrace::test]
    fn conversation_and_cwd_placeholders_coexist_in_one_template() {
        let snapshot = test_snapshot(
            AgentKind::Claude,
            Some(vec![
                "w".to_string(),
                "run".to_string(),
                CWD_PLACEHOLDER.to_string(),
                "claude".to_string(),
                "--resume".to_string(),
                CONVERSATION_PLACEHOLDER.to_string(),
            ]),
        );

        let after_resume = snapshot
            .filled_resume_argv("0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31")
            .expect("a plausible id fills the template");
        assert_eq!(
            after_resume,
            [
                "w",
                "run",
                "{cwd}",
                "claude",
                "--resume",
                "0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31"
            ],
            "{{conversation}} is filled and {{cwd}} is left exactly as it was"
        );

        let after_spawn = fill_cwd(after_resume, "/work/dir", None);
        assert_eq!(
            after_spawn,
            [
                "w",
                "run",
                "/work/dir",
                "claude",
                "--resume",
                "0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31"
            ],
            "the later, separate spawn-time fill picks up exactly where the resume-time fill left off"
        );
    }

    /// `{cwd}` in the program slot is refused by `ensure_no_cwd_program`
    /// (the check invocation boundaries call) and by
    /// `ensure_resume_template` (which folds it in alongside the
    /// pre-existing `{conversation}`-first refusal so a resume template
    /// gets both rules from one call). The accepted shapes are asserted
    /// too, for both functions, so a rule that quietly started refusing
    /// `{cwd}` anywhere in the vector — not just slot 0 — would fail here
    /// instead of silently disabling every wrapper resume.
    #[farhelm_testtrace::test]
    fn a_cwd_placeholder_may_not_be_the_program() {
        ensure_resume_template(&[
            "w".to_string(),
            "run".to_string(),
            CWD_PLACEHOLDER.to_string(),
            "claude".to_string(),
            "--resume".to_string(),
            CONVERSATION_PLACEHOLDER.to_string(),
        ])
        .expect(
            "a wrapper template with {cwd} past the program slot is exactly the supported shape",
        );
        ensure_no_cwd_program("wrapper invocation", &[CWD_PLACEHOLDER.to_string()])
            .expect_err("a bare {cwd} names no program other than a directory");
        ensure_no_cwd_program(
            "wrapper invocation",
            &[CWD_PLACEHOLDER.to_string(), "claude".to_string()],
        )
        .expect_err("{cwd} first is still the program slot regardless of what follows");
        ensure_no_cwd_program(
            "wrapper invocation",
            &["claude".to_string(), CWD_PLACEHOLDER.to_string()],
        )
        .expect("{cwd} in an argument slot is exactly what the placeholder is for");

        let refused = ensure_resume_template(&[
            CWD_PLACEHOLDER.to_string(),
            "--resume".to_string(),
            CONVERSATION_PLACEHOLDER.to_string(),
        ])
        .expect_err("a resume template whose program is {cwd} is unexecutable");
        assert!(
            refused.contains(CWD_PLACEHOLDER) && refused.contains("PROGRAM"),
            "the refusal must name the placeholder and say what would go wrong: {refused}"
        );
    }

    /// A conversation id spelled like a placeholder is refused, because the
    /// two substitution passes run in sequence: an id of `{cwd}` would be
    /// written into the template by `filled_resume_argv` and then rewritten
    /// into the working directory by `fill_cwd`, letting a record file —
    /// which any local process can write — steer the resume argv through
    /// the second pass. Asserted end to end through `filled_resume_argv`,
    /// not only on the shape check, so the property survives a refactor
    /// that moves where plausibility is enforced.
    #[farhelm_testtrace::test]
    fn a_conversation_id_spelled_like_a_placeholder_is_refused() {
        assert!(!is_plausible_conversation_id(CWD_PLACEHOLDER));
        assert!(!is_plausible_conversation_id(CONVERSATION_PLACEHOLDER));
        let snapshot = test_snapshot(
            AgentKind::Claude,
            Some(vec![
                "w".to_string(),
                "run".to_string(),
                CWD_PLACEHOLDER.to_string(),
                "claude".to_string(),
                "--resume".to_string(),
                CONVERSATION_PLACEHOLDER.to_string(),
            ]),
        );
        assert_eq!(
            snapshot.filled_resume_argv(CWD_PLACEHOLDER),
            None,
            "an id equal to {{cwd}} must not become a second {{cwd}} element for the spawn-time fill"
        );
    }

    /// The option-injection case, which is the reason this validation
    /// exists at all (fix-batch items 12 and 19): a conversation record is
    /// a file on disk that any process running as this user can create, and
    /// its id becomes an argv element in `<agent> --resume <id>`. An id
    /// that IS a flag — `--last`, or the demonstration case
    /// `--dangerously-bypass-approvals-and-sandbox` — would turn a resume
    /// of one conversation into a resume of another, or into a permission
    /// escalation, without containing a single character the shape check
    /// would otherwise object to.
    #[farhelm_testtrace::test]
    fn an_option_shaped_conversation_id_is_refused() {
        for hostile in [
            "--last",
            "--dangerously-bypass-approvals-and-sandbox",
            "-r",
            "--resume=other",
        ] {
            assert!(
                !is_plausible_conversation_id(hostile),
                "{hostile:?} is a flag, not an identifier"
            );
        }
        // ...and the shapes a legitimate vendor id actually takes are
        // still accepted, so this is a refusal of flags rather than a
        // narrowing to one vendor's format.
        for ok in [
            "0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31",
            "rollout-2026-07-30T08-15-00-0199a4d2",
        ] {
            assert!(is_plausible_conversation_id(ok), "{ok:?} must be accepted");
        }
    }

    /// The two places that value can reach an agent's command line refuse
    /// it independently, because they are reached independently: a durable
    /// column written by an older build (or edited by hand) never passes
    /// through capture's own validation again.
    #[farhelm_testtrace::test]
    fn an_option_shaped_identity_neither_fills_a_template_nor_is_offered() {
        let snapshot = test_snapshot(
            AgentKind::Claude,
            composed_resume("claude", &["--resume", CONVERSATION_PLACEHOLDER]),
        );
        assert_eq!(
            snapshot.filled_resume_argv("--dangerously-bypass-approvals-and-sandbox"),
            None,
            "an option-shaped id must never be substituted into an argv"
        );
        assert_eq!(
            snapshot.restart_offer(Some("--dangerously-bypass-approvals-and-sandbox"), 0),
            RestartOffer::NotCaptured,
            "and must not be advertised as resumable either, or the offer would promise a \
             command the substitution then refuses to build"
        );
        // The honest case still works, or this test would pass for the
        // wrong reason.
        let good = "0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31";
        assert_eq!(snapshot.restart_offer(Some(good), 0), RestartOffer::Resume);
        assert_eq!(
            snapshot
                .filled_resume_argv(good)
                .expect("a plausible id fills the template")
                .last()
                .map(String::as_str),
            Some(good)
        );
    }

    const GROK_ID: &str = "90eb0359-cc6c-4a22-8f85-81170cea043e";

    /// Model the binding after an attributed report and successful file
    /// verification. The argv tests need to distinguish both file layouts
    /// even when they name the same conversation and both claim readiness.
    fn ready_grok_locator(unified: bool) -> String {
        let path = if unified {
            format!("/grok/agent-host/projects/work/agent-transcripts/{GROK_ID}/{GROK_ID}.jsonl")
        } else {
            format!("/grok/{GROK_ID}/updates.jsonl")
        };
        let mut locator =
            grok::GrokLocator::reported(GROK_ID.into(), Some(path), Some("2026-09-22T12:00:00Z"))
                .expect("valid locator");
        assert_eq!(locator.is_unified(), unified);
        locator.resumable = true;
        locator.encode().expect("ready locator encodes")
    }

    /// Grok reads every word after a bare `--` as its prompt. A slot there
    /// stayed empty before Farhelm passed `--no-leader`, and the option must
    /// not turn into something the user seems to have asked. The session then
    /// runs without proof of a private backend, which only costs it Restart.
    ///
    /// Spec: a declared command gets no option when its slot follows its Grok's
    /// own `--`, however that is quoted, also when the prompt itself says
    /// `grok` and a wrapper starts the real one. A wrapper's `--` before
    /// `grok`, one after the slot and one in another command don't count, and
    /// neither does any `--` before a program Farhelm can't read.
    #[farhelm_testtrace::test]
    fn the_private_backend_option_stays_out_of_a_declared_grok_commands_prompt() {
        for (command, added) in [
            ("grok -- {farhelm_args}", false),
            ("grok -- grok {farhelm_args}", false),
            ("grok --resume id -- 'Review this.' {farhelm_args}", false),
            ("env -- grok '--' {farhelm_args}", false),
            ("env -C /work/grok -- grok -- {farhelm_args}", false),
            ("env -- grok -- grok {farhelm_args}", false),
            ("env grok -- grok {farhelm_args}", false),
            (
                "/usr/bin/env -i -u X -C /w --chdir=/w A=1 /bin/grok -- grok {farhelm_args}",
                false,
            ),
            ("env -C /work/grok -- grok -- grok {farhelm_args}", false),
            ("env - A=1 grok -- grok {farhelm_args}", false),
            ("env -v -C/work -- grok -- grok {farhelm_args}", false),
            ("env -- A=1 nice -- grok -- grok {farhelm_args}", false),
            ("wrap -C /work/grok -- grok -- grok {farhelm_args}", false),
            ("grok {farhelm_args} -- 'Review this.'", true),
            ("env -- grok {farhelm_args}", true),
            ("env -C /work/grok -- grok {farhelm_args}", true),
            ("env -C /work/grok grok {farhelm_args}", true),
            ("env -C /work/grok -- ./start {farhelm_args}", true),
            ("env A=1 grok {farhelm_args}", true),
            // `--leader` is the name of a variable here, not an option.
            ("env -C /work/grok -u --leader grok {farhelm_args}", true),
            // An `env` option Farhelm doesn't know must not hide the real Grok.
            ("env --other /work/grok -- grok {farhelm_args}", true),
            ("wrap -C /work/grok -- grok {farhelm_args}", true),
            ("nice -n 5 grok {farhelm_args}", true),
            ("grok -- hi; grok {farhelm_args}", true),
            ("my-agent -- {farhelm_args}", true),
        ] {
            assert_eq!(grok_command_needs_a_backend(command), added, "{command}");
        }
    }

    /// Grok reads every word after a bare `--` as its prompt. A user's command
    /// can have the slot there, where it filled with nothing before Farhelm
    /// passed Grok instructions, and they must not become something the user
    /// seems to have asked.
    ///
    /// Spec: a declared command goes without the instructions when its slot
    /// follows its Grok's own `--`, however that is quoted. A wrapper's `--`
    /// before `grok`, one after the slot, and one in another command don't
    /// count, and neither does any `--` before a program Farhelm can't read.
    #[farhelm_testtrace::test]
    fn instructions_stay_out_of_a_declared_grok_commands_prompt() {
        for (command, left_out) in [
            ("grok -- {farhelm_args}", true),
            ("grok --no-leader -- 'Review this.' {farhelm_args}", true),
            ("env -- grok '--' {farhelm_args}", true),
            ("env -- grok -- grok {farhelm_args}", true),
            ("env grok -- grok {farhelm_args}", true),
            ("wrap -C /work/grok -- grok -- grok {farhelm_args}", true),
            ("grok {farhelm_args} -- 'Review this.'", false),
            ("env -- grok {farhelm_args}", false),
            ("wrap -C /work/grok -- grok {farhelm_args}", false),
            ("grok -- hi; grok {farhelm_args}", false),
            ("my-agent -- {farhelm_args}", false),
        ] {
            assert_eq!(
                leaves_out_instructions(AgentKind::Grok, &[], Some(command)),
                left_out,
                "{command}"
            );
        }
    }

    /// A Grok Build resume command is filled with only the exact UUID a ready
    /// locator carries, everything else in it left as stored.
    #[farhelm_testtrace::test]
    fn grok_resume_argv_fills_only_the_verified_uuid() {
        let expected_template = [
            "env",
            "GROK_HOME=/tmp/grok",
            "/opt/bin/grok",
            "--no-leader",
            "--no-plan",
            "--resume",
            "{conversation}",
        ]
        .map(str::to_string)
        .to_vec();
        let snapshot = test_snapshot(AgentKind::Grok, Some(expected_template));

        let token = ready_grok_locator(true);
        let old_token = ready_grok_locator(false);
        assert_eq!(
            snapshot.restart_offer(Some(&token), 0),
            RestartOffer::NotCaptured
        );
        assert_eq!(
            snapshot.restart_offer(Some(&old_token), 1),
            RestartOffer::NotCaptured
        );
        assert!(snapshot.filled_resume_argv(&old_token).is_none());
        assert_eq!(
            snapshot.restart_offer(Some(&token), 1),
            RestartOffer::Resume
        );
        assert_eq!(
            snapshot
                .filled_resume_argv(&token)
                .expect("the exact UUID fills the template"),
            [
                "env",
                "GROK_HOME=/tmp/grok",
                "/opt/bin/grok",
                "--no-leader",
                "--no-plan",
                "--resume",
                GROK_ID,
            ]
        );
    }

    /// A locator with a raw control character is refused even where JSON
    /// would accept it as whitespace.
    ///
    /// Why it matters: the accepted locator string is stored and logged as
    /// reported, so a newline between JSON tokens split supervisor log
    /// lines. Genuine reporters send compact JSON, which still parses.
    #[farhelm_testtrace::test]
    fn locators_with_control_characters_are_refused() {
        for vendor in [LocatorVendor::Pi, LocatorVendor::Omp, LocatorVendor::Claude] {
            let encoded = encode_locator(
                vendor,
                SessionLocator {
                    version: 1,
                    session_id: "session-1".to_string(),
                    session_file: Some("/tmp/session.jsonl".to_string()),
                },
            )
            .expect("encode");
            assert!(parse_locator(vendor, &encoded).is_ok());
            let spread = encoded.replacen('{', "{\n", 1);
            assert!(
                serde_json::from_str::<SessionLocator>(
                    spread.strip_prefix(vendor.prefix()).unwrap()
                )
                .is_ok(),
                "fixture premise: the newline is valid JSON whitespace"
            );
            let refusal = parse_locator(vendor, &spread).expect_err("a raw newline is refused");
            assert!(
                refusal.to_string().contains("control characters"),
                "{refusal}"
            );
        }
    }

    /// Each locator vendor's durable token round-trips paths that are hostile
    /// to shell-word parsing because the path is later substituted as one
    /// argv element. A fileless report remains valid but deliberately removes
    /// Resume. Every offer that a record's content must refuse is asked for at
    /// ownership version 1, where the intact record does offer Resume: at
    /// version 0 OMP refuses any record unread (R-C75GB), and the refusal
    /// would say nothing about the record. The two vendors' tokens are also
    /// cross-rejected: neither spelling parses as the other's locator, and
    /// neither passes a plain-id kind's acceptance. Only the vendors whose
    /// file is the resume selector;
    /// Claude's locator, whose id is the selector, has its own test
    /// (`a_claude_locator_resumes_its_id_and_stores_only_what_validates`).
    #[farhelm_testtrace::test]
    fn locator_round_trips_hostile_paths_and_controls_the_offer() {
        // Each vendor with its counterpart, the vendor whose tokens it must refuse.
        for (vendor, argv0, kind, other, other_argv0, other_kind) in [
            (
                LocatorVendor::Pi,
                "pi",
                AgentKind::Pi,
                LocatorVendor::Omp,
                "omp",
                AgentKind::Omp,
            ),
            (
                LocatorVendor::Omp,
                "omp",
                AgentKind::Omp,
                LocatorVendor::Pi,
                "pi",
                AgentKind::Pi,
            ),
        ] {
            let locator = SessionLocator {
                version: 1,
                session_id: "session-1".to_string(),
                session_file: Some("/tmp/a b/quote-\"-\\-雪.jsonl".to_string()),
            };
            let encoded = encode_locator(vendor, locator.clone()).expect("encode");
            assert!(encoded.starts_with(vendor.prefix()), "{encoded:?}");
            assert_eq!(parse_locator(vendor, &encoded).expect("decode"), locator);

            let snapshot = test_snapshot(
                kind,
                composed_resume(argv0, &["--resume", CONVERSATION_PLACEHOLDER]),
            );
            // OMP's ownership proof is implemented, so an unproven
            // (version 0) binding offers no restart until its first proven
            // report; Pi keeps today's offer until its own proof flips the
            // predicate.
            let unproven_offer = if vendor == LocatorVendor::Omp {
                RestartOffer::NotCaptured
            } else {
                RestartOffer::Resume
            };
            assert_eq!(snapshot.restart_offer(Some(&encoded), 0), unproven_offer);
            // The control for the refusals below. The fileless and malformed
            // records differ from this call only in the record; the other
            // vendor's session has its control in the loop's other iteration.
            assert_eq!(
                snapshot.restart_offer(Some(&encoded), 1),
                RestartOffer::Resume,
                "a proven {vendor:?} binding resumes"
            );
            let fileless = encode_locator(
                vendor,
                SessionLocator {
                    session_file: None,
                    ..locator.clone()
                },
            )
            .expect("encode fileless locator");
            assert_eq!(
                snapshot.restart_offer(Some(&fileless), 1),
                RestartOffer::NotCaptured
            );
            assert!(
                snapshot.filled_resume_argv(&fileless).is_none(),
                "a fileless locator fills nothing"
            );
            let filled = snapshot
                .filled_resume_argv(&encoded)
                .expect("a verified locator fills the template");
            let mut template = snapshot.resume_template.clone().expect("derived template");
            assert_eq!(template.pop().as_deref(), Some(CONVERSATION_PLACEHOLDER));
            assert_eq!(filled.len(), template.len() + 1);
            assert_eq!(&filled[..template.len()], &template[..]);
            assert_eq!(
                filled.last().map(String::as_str),
                Some("/tmp/a b/quote-\"-\\-雪.jsonl"),
                "the captured path lands exactly in the placeholder slot"
            );

            // Cross-vendor rejection is symmetrical, and a locator is also
            // never accepted as a plain id by the id-reporting kinds.
            assert!(parse_locator(other, &encoded).is_err());
            for plain_kind in [
                AgentKind::Claude,
                AgentKind::Codex,
                AgentKind::Goose,
                AgentKind::Muse,
            ] {
                assert!(!accepts_reported_conversation(plain_kind, &encoded));
            }
            assert!(accepts_reported_conversation(kind, &encoded));
            // The OTHER vendor's snapshot refuses this token at the OFFER and
            // SUBSTITUTION boundaries too — the durable decision points, not
            // just the parser.
            let other_snapshot = test_snapshot(
                other_kind,
                composed_resume(other_argv0, &["--resume", CONVERSATION_PLACEHOLDER]),
            );
            assert_eq!(
                other_snapshot.restart_offer(Some(&encoded), 1),
                RestartOffer::NotCaptured,
                "a {vendor:?} locator cannot make a {other:?} session offer a resume"
            );
            assert!(
                other_snapshot.filled_resume_argv(&encoded).is_none(),
                "a {vendor:?} locator never substitutes into a {other:?} template"
            );
            // A malformed reserved token is likewise refused as a claim at
            // both boundaries, for its own vendor as well as the other's.
            for malformed in [
                format!("{}{{", vendor.prefix()),
                "pi:{".to_string(),
                "omp:nonsense".to_string(),
            ] {
                assert_eq!(
                    snapshot.restart_offer(Some(&malformed), 1),
                    RestartOffer::NotCaptured,
                    "{malformed:?} cannot make a {vendor:?} session offer a resume"
                );
                assert!(
                    snapshot.filled_resume_argv(&malformed).is_none(),
                    "{malformed:?} never substitutes into a {vendor:?} template"
                );
            }
        }
    }

    /// Claude's locator is the one whose file is a hint rather than the
    /// selector: Restart resumes the session id whether or not a transcript
    /// came with it, and a report whose path cannot be stored must still
    /// capture its id, or the new check would cost capture. Specified: an
    /// absolute path (hostile to shell-word parsing) is stored as a `claude:`
    /// locator that round-trips, offers Resume and fills the template with
    /// the id alone; no path, a null, a non-string, a relative path and one
    /// holding a control character each store the bare id; a bare id from an
    /// older build still offers and fills; a malformed `claude:` token and a
    /// locator whose id is itself reserved neither offer, fill nor pass as a
    /// stored value; and the locator is a valid stored Claude value but never
    /// a raw Claude report, nor any other kind's value.
    #[farhelm_testtrace::test]
    fn a_claude_locator_resumes_its_id_and_stores_only_what_validates() {
        let snapshot = test_snapshot(
            AgentKind::Claude,
            composed_resume("claude", &["--resume", CONVERSATION_PLACEHOLDER]),
        );
        let resumed = |id: &str| Some(vec!["claude".to_string(), "--resume".into(), id.into()]);
        let path = "/home/u/.claude/projects/-tmp-a b/quote-\"-雪.jsonl";
        let stored = claude::stored_conversation("conv-1", Some(&serde_json::json!(path)));
        assert_eq!(
            parse_locator(LocatorVendor::Claude, &stored).expect("a locator was stored"),
            SessionLocator {
                version: 1,
                session_id: "conv-1".to_string(),
                session_file: Some(path.to_string()),
            }
        );
        assert_eq!(
            snapshot.restart_offer(Some(&stored), 0),
            RestartOffer::Resume
        );
        assert_eq!(snapshot.filled_resume_argv(&stored), resumed("conv-1"));

        for unusable in [
            None,
            Some(serde_json::Value::Null),
            Some(serde_json::json!(7)),
            Some(serde_json::json!("relative/conv-1.jsonl")),
            Some(serde_json::json!("/tmp/conv\n1.jsonl")),
            Some(serde_json::json!(format!("/{}", "a".repeat(5000)))),
        ] {
            assert_eq!(
                claude::stored_conversation("conv-1", unusable.as_ref()),
                "conv-1",
                "{unusable:?} stores the bare id"
            );
        }
        assert_eq!(
            snapshot.restart_offer(Some("conv-1"), 0),
            RestartOffer::Resume
        );
        assert_eq!(snapshot.filled_resume_argv("conv-1"), resumed("conv-1"));

        let reserved_id = encode_locator(
            LocatorVendor::Claude,
            SessionLocator {
                version: 1,
                session_id: "pi:x".to_string(),
                session_file: Some("/tmp/x.jsonl".to_string()),
            },
        )
        .expect("the premise: a reserved id is still a plausible one");
        for refused in [
            "claude:{".to_string(),
            "claude:nonsense".to_string(),
            reserved_id,
        ] {
            assert_eq!(
                snapshot.restart_offer(Some(&refused), 0),
                RestartOffer::NotCaptured,
                "{refused:?}"
            );
            assert!(
                snapshot.filled_resume_argv(&refused).is_none(),
                "{refused:?}"
            );
            assert!(
                !accepts_stored_conversation(AgentKind::Claude, &refused),
                "{refused:?}"
            );
        }

        assert!(accepts_stored_conversation(AgentKind::Claude, &stored));
        assert!(accepts_stored_conversation(AgentKind::Claude, "conv-1"));
        assert!(
            !accepts_reported_conversation(AgentKind::Claude, &stored),
            "only the supervisor builds a Claude locator; the hook reports a plain id"
        );
        for other in [
            AgentKind::Muse,
            AgentKind::Goose,
            AgentKind::Antigravity,
            AgentKind::Custom,
            AgentKind::Pi,
            AgentKind::Omp,
            AgentKind::Codex,
        ] {
            assert!(!accepts_stored_conversation(other, &stored), "{other:?}");
        }
    }

    /// A malformed reserved prefix is refused as a claim, not parsed as a
    /// plain conversation id — the rejection must not depend on successful
    /// JSON decoding, so truncated or corrupted locator tokens cannot pass
    /// as ids for Claude, Codex, or Goose.
    #[farhelm_testtrace::test]
    fn malformed_reserved_prefixes_reject_without_decoding() {
        for malformed in [
            "pi:",
            "omp:",
            "pi:{",
            "omp:not json",
            "pi:{\"version\":1}",
            "omp:{\"version\":2,\"session_id\":\"s\",\"session_file\":null}",
        ] {
            assert!(
                is_reserved_locator_token(malformed),
                "{malformed:?} claims a reserved prefix"
            );
            for plain_kind in [
                AgentKind::Claude,
                AgentKind::Codex,
                AgentKind::Goose,
                AgentKind::Muse,
            ] {
                assert!(
                    !accepts_reported_conversation(plain_kind, malformed),
                    "{malformed:?} must not pass as a plain id for {plain_kind:?}"
                );
            }
            // And each locator vendor refuses the other's malformed token.
            assert!(parse_locator(LocatorVendor::Pi, malformed).is_err());
            assert!(parse_locator(LocatorVendor::Omp, malformed).is_err());
        }
    }

    /// Why: a directly integrated agent's offer is its stored conversation
    /// alone (R-H4XZZ), so it used to offer Resume for any stored value at
    /// all, a reserved locator token or an option-shaped string included.
    /// That broke the rule every other plain-ID path keeps (R-HN4DH) and
    /// promised a Resume whose conversation the agent would then be handed.
    ///
    /// Specified: for the ACP Antigravity kind, a plausible stored id is
    /// offered as Resume; a malformed reserved locator, a well-formed one
    /// from another vendor, an option-shaped value and no value at all are
    /// offered as not captured.
    #[farhelm_testtrace::test]
    fn a_direct_agent_offers_resume_only_for_a_conversation_its_kind_accepts() {
        let snapshot = test_snapshot(AgentKind::AntigravityAcp, None);
        assert_eq!(
            snapshot.kind.stream_kind(),
            farhelm_proto::StreamKind::DirectAgent,
            "premise: the kind runs as a directly integrated agent"
        );
        assert_eq!(
            snapshot.restart_offer(Some("0199a4d2-9c1a-7bd6-9d18-2c0f2f1c7f31"), 0),
            RestartOffer::Resume
        );
        for refused in [
            "pi:{",
            "omp:not json",
            "omp:{\"version\":2,\"session_id\":\"s\",\"session_file\":null}",
            "--dangerously-bypass-approvals-and-sandbox",
        ] {
            assert_eq!(
                snapshot.restart_offer(Some(refused), 0),
                RestartOffer::NotCaptured,
                "{refused:?}"
            );
        }
        assert_eq!(snapshot.restart_offer(None, 0), RestartOffer::NotCaptured);
    }

    /// The fixtures an OMP session header can present, and the one answer
    /// each must get. Mirrors the shapes OMP 18.2.4 writes: a fixed-width
    /// 256-byte title slot that may precede the version-3 session record, or
    /// no slot at all for legacy files — and nothing else, ever. Every
    /// non-header shape refuses rather than being skipped, because pre-resume
    /// verification may only accept a file it parsed completely.
    ///
    /// Every fixture is built from NEWLINE-SEPARATED, independently valid
    /// JSONL records, and every fixture that CLAIMS to be well-formed
    /// records-with-wrong-content asserts that structure FIRST, so a refusal
    /// is attributable to the mechanism under test (the version check, the
    /// type check, the title-slot shape check) and not to malformed JSON. The
    /// genuinely malformed fixtures are the exceptions, and their premise IS
    /// the malformation.
    #[farhelm_testtrace::test]
    fn omp_header_verification_accepts_only_the_session_shapes_it_parses() {
        /// The records a fixture claims to carry, asserted before the parser
        /// runs: every line parses on its own, and each premise names one
        /// record's field and the value the fixture's premise is about.
        fn assert_records(text: &str, premises: &[(usize, &str, serde_json::Value)]) {
            let records: Vec<serde_json::Value> = text
                .lines()
                .map(|line| {
                    serde_json::from_str(line)
                        .expect("fixture line is an independently valid JSON record")
                })
                .collect();
            for (index, field, expected) in premises {
                let record = records
                    .get(*index)
                    .unwrap_or_else(|| panic!("fixture record {index} exists in {text:?}"));
                assert_eq!(
                    record.get(*field),
                    Some(expected),
                    "fixture record {index} premise on field {field:?}"
                );
            }
        }

        let session = r#"{"type":"session","version":3,"id":"omp-id-1","timestamp":"2026-09-17T00:00:00.000Z","cwd":"/work"}
{"type":"user","text":"hello"}
"#;
        // A REAL title slot: exactly 256 UTF-8 bytes including its newline,
        // the fixed width OMP rewrites in place — not an arbitrary-width
        // look-alike.
        let title = {
            let base = r#"{"type":"title","v":1,"title":"my session","updatedAt":"2026-09-17T00:00:00.000Z","pad":""#;
            let spaces = 256 - base.len() - "\"}\n".len();
            assert!(spaces > 0, "fixture sanity: room for the pad");
            format!("{base}{}\"}}\n", " ".repeat(spaces))
        };
        assert_eq!(
            title.len(),
            256,
            "the title slot is the real 256-byte width"
        );
        let wrong_version = session.replace("\"version\":3", "\"version\":2");
        let foreign_record = session.replace("\"type\":\"session\"", "\"type\":\"turn\"");
        let wrong_title_shape = format!(
            "{}{}",
            r#"{"type":"title","v":2,"title":"t","updatedAt":"u","pad":"p"}"#, "\n"
        );
        let leading_summary = format!("{}\n{}", r#"{"type":"summary","text":"earlier"}"#, session);

        // The two real shapes. Their premises are asserted first: an
        // independently valid session record, and a well-formed 256-byte
        // title slot in front of one.
        assert_eq!(
            parse_omp_session_header(session).expect("a plain session header parses"),
            "omp-id-1"
        );
        assert_records(
            &format!("{title}{session}"),
            &[(0, "title", serde_json::json!("my session"))],
        );
        assert_eq!(
            parse_omp_session_header(&format!("{title}{session}"))
                .expect("exactly one well-formed title slot is skipped"),
            "omp-id-1"
        );

        // The optional `source` field mirrors OMP's own parseTitleSlotObject:
        // absent, "auto", or "user" is a title slot; every other value —
        // including explicit null and numbers — makes OMP decline the record,
        // so the file stops being a valid session header and Farhelm refuses
        // it instead of resuming into an agent-side load failure.
        let with_source = |source: &str| {
            format!(
                "{}{}",
                title.replace(
                    "\"updatedAt\":\"2026-09-17T00:00:00.000Z\"",
                    &format!("\"updatedAt\":\"2026-09-17T00:00:00.000Z\",\"source\":{source}"),
                ),
                session
            )
        };
        for (source, premise) in [
            ("\"auto\"", serde_json::json!("auto")),
            ("\"user\"", serde_json::json!("user")),
        ] {
            let fixture = with_source(source);
            assert_records(&fixture, &[(0usize, "source", premise)]);
            assert_eq!(
                parse_omp_session_header(&fixture)
                    .expect("a well-formed title slot with this source is skipped"),
                "omp-id-1"
            );
        }
        for (source, premise, why) in [
            (
                "\"bogus\"",
                serde_json::json!("bogus"),
                "an unknown source string",
            ),
            ("null", serde_json::json!(null), "an explicit null source"),
            ("42", serde_json::json!(42), "a numeric source"),
        ] {
            let fixture = with_source(source);
            assert_records(&fixture, &[(0usize, "source", premise)]);
            assert!(
                parse_omp_session_header(&fixture).is_err(),
                "{why} must refuse: OMP does not treat the record as a title slot"
            );
        }

        // Fixtures whose records are individually valid JSON: each asserts
        // its premise (wrong field values, right shape) so the refusal is
        // attributable to the mechanism named.
        for (fixture, premises, why) in [
            (
                format!("{title}{title}{session}"),
                vec![
                    (0usize, "title", serde_json::json!("my session")),
                    (1usize, "title", serde_json::json!("my session")),
                ],
                "a second title-shaped record is refused, not skipped",
            ),
            (
                format!("{wrong_title_shape}{session}"),
                vec![(0usize, "v", serde_json::json!(2))],
                "a leading record with the wrong title-slot SHAPE (v:2) is not a title slot",
            ),
            (
                wrong_version.clone(),
                vec![(0usize, "version", serde_json::json!(2))],
                "a session record of the wrong version is refused",
            ),
            (
                foreign_record.clone(),
                vec![(0usize, "type", serde_json::json!("turn"))],
                "any other record type is refused in the session slot",
            ),
            (
                leading_summary.clone(),
                vec![(0usize, "type", serde_json::json!("summary"))],
                "a leading non-title, non-session record is refused, not skipped",
            ),
        ] {
            assert_records(&fixture, &premises);
            assert!(
                parse_omp_session_header(&fixture).is_err(),
                "{why}: fixture must refuse"
            );
        }

        // Field-shape fixtures built by replacement, whose premises are the
        // replaced values themselves.
        for (fixture, why) in [
            (
                session.replace("\"version\":3,", ""),
                "a session record with no version is refused",
            ),
            (
                session.replace("\"id\":\"omp-id-1\"", "\"id\":42"),
                "a non-string id is refused",
            ),
            (
                session.replace("omp-id-1", "-option-shaped"),
                "an implausible (option-shaped) id is refused",
            ),
        ] {
            serde_json::from_str::<serde_json::Value>(fixture.lines().next().expect("line"))
                .expect("fixture record stays independently valid JSON");
            assert!(
                parse_omp_session_header(&fixture).is_err(),
                "{why}: fixture must refuse"
            );
        }

        // Fixtures whose premise IS malformation: no structure to assert.
        for (fixture, why) in [
            (
                format!(
                    "{title}{}",
                    "{\"type\":\"session\",\"version\":3,\"id\":\"omp-id-1\""
                ),
                "a prefix truncated mid-record is refused",
            ),
            (
                "{\"type\":\"session\",\"version\":3,\"id\":\"omp-id-1\"\n".to_string(),
                "a prefix ending mid-line without a title slot is refused",
            ),
            (
                "not json at all\n".to_string(),
                "a non-JSON prefix is refused (compressed bytes refuse here too)",
            ),
            (
                format!("\x1f\u{8b}\u{8}{session}"),
                "gzip magic bytes are refused rather than decompressed",
            ),
            (
                title.clone(),
                "a file that ends after its title slot is refused",
            ),
        ] {
            assert!(
                parse_omp_session_header(&fixture).is_err(),
                "{why}: fixture must refuse"
            );
        }
    }

    /// Verification goes through the shared no-follow regular-file reader, so
    /// a symlink — or any non-regular file — placed where the reported
    /// session file should be refuses at the read, and `OmpIntegration`'s
    /// parser rides on the OMP header rules rather than Pi's first-record
    /// rule. Each refusal is bounded by a completion oracle: the reader opens
    /// `O_NONBLOCK`, so none of these futures may park.
    #[farhelm_testtrace::test]
    async fn omp_record_reads_refuse_symlinks_and_non_regular_files() {
        use std::time::Duration;

        const ORACLE: Duration = Duration::from_secs(5);
        let dir = farhelm_teststate::tempdir().expect("tempdir");
        let session = r#"{"type":"session","version":3,"id":"omp-id-1"}
{"type":"user","text":"hello"}
"#;
        let real = dir.path().join("session.jsonl");
        std::fs::write(&real, session).expect("fixture file");
        let integration = integration_for(AgentKind::Omp).expect("OMP integration");

        let parsed = tokio::time::timeout(
            ORACLE,
            crate::agent_kind::read_resume_record(&real, integration),
        )
        .await
        .expect("a regular file's read completes, bounded")
        .expect("a regular file reads")
        .expect("a well-formed OMP header is a record");
        assert_eq!(parsed.conversation, "omp-id-1");

        let link = dir.path().join("link.jsonl");
        std::os::unix::fs::symlink(&real, &link).expect("symlink fixture");
        let read = tokio::time::timeout(
            ORACLE,
            crate::agent_kind::read_resume_record(&link, integration),
        )
        .await
        .expect("the symlink case completes, bounded");
        assert!(read.is_err(), "a symlink is refused through O_NOFOLLOW");

        // A FIFO named where a session file should be: opened without
        // blocking (O_NONBLOCK), then refused by the regular-file check —
        // never read, never parked on.
        let fifo = dir.path().join("pipe.jsonl");
        let fifo_c = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes())
            .expect("fixture path has no NUL");
        assert_eq!(unsafe { libc::mkfifo(fifo_c.as_ptr(), 0o600) }, 0);
        let read = tokio::time::timeout(
            ORACLE,
            crate::agent_kind::read_resume_record(&fifo, integration),
        )
        .await
        .expect("the FIFO case completes, bounded");
        assert!(read.is_err(), "a FIFO is not a regular session file");

        // An owned directory named where a session file should be.
        let directory = dir.path().join("directory.jsonl");
        std::fs::create_dir(&directory).expect("directory fixture");
        let read = tokio::time::timeout(
            ORACLE,
            crate::agent_kind::read_resume_record(&directory, integration),
        )
        .await
        .expect("the directory case completes, bounded");
        assert!(read.is_err(), "a directory is not a regular session file");
    }

    /// Spec (R-H4XZZ, R-CWSC0): a directly integrated agent offers Resume
    /// exactly when its protocol has reported a conversation, whatever its
    /// ownership version, and "not captured" before that. It never reads
    /// as "no resume command": its launch has none by design, because the
    /// supervisor resumes it over the protocol (`session/resume` or
    /// `session/load`).
    ///
    /// Why: the terminal offer's gates (a resume template, the ownership
    /// proof) describe how a terminal agent's resume command is filled in.
    /// Applied to a direct agent they would disable Restart for every one
    /// of them.
    #[farhelm_testtrace::test]
    fn a_direct_agent_offers_resume_once_its_protocol_reports_a_conversation() {
        let acp = test_snapshot(AgentKind::AntigravityAcp, None);
        assert_eq!(acp.restart_offer(None, 0), RestartOffer::NotCaptured);
        assert_eq!(acp.restart_offer(Some("acp-1"), 0), RestartOffer::Resume);
        assert_eq!(acp.restart_offer(Some("acp-1"), 1), RestartOffer::Resume);
    }

    /// `restart_offer` decides whether Restart exists at all, so every
    /// answer is pinned against the state that produces it.
    ///
    /// Why: R-3XDE5 makes Restart mean "resume this session's own
    /// conversation" and nothing else. The cases that used to offer a fresh
    /// relaunch or a verbatim fallback command must now say Restart is
    /// unavailable, with the reason the UI shows: an integrated kind with
    /// nothing captured is `NotCaptured` (never a run with the placeholder
    /// unfilled), and a non-integrated kind is `NoConversationReporting`
    /// even when it carries a placeholder-free template that once ran
    /// verbatim.
    #[farhelm_testtrace::test]
    fn the_restart_offer_reflects_exactly_what_could_honestly_be_run() {
        let claude = test_snapshot(
            AgentKind::Claude,
            composed_resume("claude", &["--resume", CONVERSATION_PLACEHOLDER]),
        );
        assert_eq!(claude.restart_offer(None, 0), RestartOffer::NotCaptured);
        assert_eq!(
            claude.restart_offer(Some("conv-1"), 0),
            RestartOffer::Resume
        );

        // A command launch that declared an agent type without opting into
        // Resume has no resume command, and says so rather than reading as
        // an uncaptured conversation.
        let no_resume = test_snapshot(AgentKind::Claude, None);
        assert_eq!(
            no_resume.restart_offer(Some("conv-1"), 0),
            RestartOffer::NoResumeCommand
        );

        let generic = test_snapshot(AgentKind::Generic, None);
        assert_eq!(
            generic.restart_offer(None, 0),
            RestartOffer::NoConversationReporting
        );

        // This models a legacy stored snapshot. New generic creates reject
        // the unfillable template, but previously stored state still needs
        // to avoid advertising a restart command that cannot be run.
        let unfillable = IntegrationSnapshot {
            custom_reporting: None,
            restart_compatibility_refusal: None,
            kind: AgentKind::Generic,
            wrapper_prefix_words: 0,
            resume_template: Some(vec![
                "bash".to_string(),
                CONVERSATION_PLACEHOLDER.to_string(),
            ]),
        };
        assert_eq!(
            unfillable.restart_offer(Some("conv-1"), 0),
            RestartOffer::NoConversationReporting,
            "even a stray identity cannot make a non-integrated session resumable"
        );
    }

    /// Codex's transcript contains events from internal work as well as the
    /// root conversation. A resumable locator needs the root session metadata
    /// payload; accepting a flat or mixed-level record would fabricate an
    /// attribution that the transcript never made.
    #[farhelm_testtrace::test]
    fn codex_requires_root_session_metadata_in_one_payload() {
        let nested = "{\"timestamp\":\"2026-07-29T12:00:05Z\",\"type\":\"session_meta\",\
                      \"payload\":{\"source\":\"cli\",\"id\":\"roll-1\",\"session_id\":\"runtime-1\",\"cwd\":\"/work\"}}\n";
        assert_eq!(
            CodexIntegration.parse_record(nested).unwrap().unwrap(),
            RecordCorrelators {
                conversation: "roll-1".to_string(),
                cwd: "/work".to_string(),
                created_at: parse_rfc3339("2026-07-29T12:00:05Z").unwrap(),
            }
        );

        // An ordinary event carrying root-looking fields is not a record.
        let event = "{\"timestamp\":\"2026-07-29T12:00:05Z\",\"type\":\"turn_context\",\
                     \"payload\":{\"source\":\"cli\",\"id\":\"nope\",\"session_id\":\"runtime-2\",\"cwd\":\"/work\"}}\n";
        assert!(CodexIntegration.parse_record(event).is_err());

        // A payload without its root source is not a resumable conversation.
        let mixed = "{\"timestamp\":\"2026-07-29T12:00:05Z\",\"type\":\"session_meta\",\
                     \"cwd\":\"/work\",\"payload\":{\"id\":\"roll-3\",\"session_id\":\"runtime-3\"}}\n";
        assert!(CodexIntegration.parse_record(mixed).is_err());
    }

    /// A Codex locator reads only the transcript's root header. It must not
    /// scan forward for a later identity, because that is the directory-scan
    /// inference removed to prevent unrelated conversations being claimed.
    #[farhelm_testtrace::test]
    fn a_codex_header_without_complete_root_metadata_stays_unresumable() {
        let text = "{\"type\":\"session_meta\",\"payload\":{\"id\":\"early\",\"cwd\":\"/work\"}}\n\
                    {\"timestamp\":\"2026-07-29T12:00:05Z\",\"type\":\"session_meta\",\
                    \"payload\":{\"source\":\"cli\",\"id\":\"real\",\"session_id\":\"runtime-real\",\"cwd\":\"/work\"}}\n";
        assert!(CodexIntegration.parse_record(text).is_err());
    }

    /// An identifier eventually reaches durable storage and agent argv. Reject
    /// malformed, oversized and substitution-shaped values at the parse boundary
    /// so they cannot change the meaning of a later Resume invocation.
    #[farhelm_testtrace::test]
    fn implausible_conversation_identifiers_are_refused() {
        assert!(is_plausible_conversation_id("0b0a3d65-a742-4b0e-bda5-c59"));
        assert!(!is_plausible_conversation_id(""));
        assert!(!is_plausible_conversation_id("has space"));
        assert!(!is_plausible_conversation_id("has\nnewline"));
        assert!(!is_plausible_conversation_id("has\"quote"));
        // Every marker a later substitution pass rewrites, including the two
        // Codex trust markers the check once missed.
        for placeholder in RESERVED_PLACEHOLDERS {
            assert!(!is_plausible_conversation_id(placeholder), "{placeholder}");
        }
        assert!(!is_plausible_conversation_id(
            &"x".repeat(MAX_CONVERSATION_ID_LEN + 1)
        ));
    }

    // -------------------------------------------------------------------
    // Hook injection (plan §2.2): `hook_argv`, `toml_basic_string`, and the
    // `FARHELM_AGENT_HOOKS` grammar.
    // -------------------------------------------------------------------

    /// [`AgentKind::Generic`] has no integration and therefore no hook —
    /// not a gap, but the definition of generic (see [`integration_for`]'s
    /// own doc comment). Pinned directly because every other test in this
    /// file that exercises `hook_argv` does so through a concrete
    /// `ClaudeIntegration`/`CodexIntegration` value and would never notice
    /// if this property broke.
    #[farhelm_testtrace::test]
    fn generic_kind_has_no_integration_and_therefore_no_hook() {
        assert!(
            integration_for(AgentKind::Generic).is_none(),
            "a generic session has no identity integration; there is no \
             hook_argv to even ask"
        );
    }

    /// Muse accepts only plain ids, keeps version-0 Restart provenance, and honors
    /// automatic hook opt-out. Older stored launches still have no resume command;
    /// adding an integration must not invent one for them.
    #[farhelm_testtrace::test]
    fn muse_reporting_keeps_plain_ids_and_historical_launch_contracts() {
        assert!(integration_for(AgentKind::Muse).is_some());
        assert!(accepts_reported_conversation(AgentKind::Muse, "saved-id"));
        assert!(AgentHooks::None.silences(AgentKind::Muse));
        assert!(!ownership_proof_implemented(AgentKind::Muse));
        assert_eq!(
            parse_agent_hooks("MuSe"),
            AgentHooks::Only(vec![AgentKind::Muse])
        );
        let snapshot = test_snapshot(
            AgentKind::Muse,
            Some(vec![
                "muse".into(),
                "resume".into(),
                CONVERSATION_PLACEHOLDER.into(),
            ]),
        );
        assert_eq!(
            snapshot.restart_offer(Some("saved-id"), 0),
            RestartOffer::Resume
        );
        assert_eq!(
            test_snapshot(AgentKind::Muse, None).restart_offer(Some("saved-id"), 0),
            RestartOffer::NoResumeCommand
        );
    }

    /// The stored launch determines what Restart can do, even after the helm
    /// stops composing that launch. An old Cursor launch has no conversation
    /// reporting. A Muse launch from before tracking has no resume command
    /// even with a captured conversation. With custom Antigravity permissions,
    /// Restart must put the captured ID before the `--` delimiter so the
    /// agent reads it as an option value.
    ///
    /// The helm doesn't link the supervisor (R-8F135). Keep the Muse and
    /// Antigravity examples paired with `crates/farhelm-helm/src/launches.rs`'s
    /// `older_muse_launches_keep_named_start_without_backfilling_resume` and
    /// `antigravity_custom_delimiter_keeps_both_conversation_selectors_in_options`.
    /// Cursor's argv and the Antigravity one with `{farhelm_args}` last are
    /// historical: an earlier helm saved them, and sessions still carry them.
    /// All the examples omit the selection fields the snapshot never reads,
    /// including permission options.
    #[test]
    fn helm_shaped_launches_get_the_restart_the_helm_composed_for() {
        fn agent_launch(
            harness: LaunchHarness,
            wrapper_prefix: Option<Vec<String>>,
            start: &[&str],
            resume: Option<&[&str]>,
        ) -> SessionLaunch {
            let words = |argv: &[&str]| argv.iter().map(|word| word.to_string()).collect();
            SessionLaunch::Agent {
                custom_reporting: None,
                selection: farhelm_proto::LaunchSelection {
                    guarded_reviewer: None,
                    custom_agent: None,
                    harness,
                    model: None,
                    effort: None,
                    permissions: None,
                    permission_flags: None,
                    wrapper_prefix,
                    container: None,
                    workspace_trust: None,
                },
                start: words(start),
                resume: resume.map(words),
            }
        }

        let cursor = IntegrationSnapshot::of(&agent_launch(
            LaunchHarness::Cursor,
            None,
            &["cursor-agent", "--force", FARHELM_ARGS_PLACEHOLDER],
            None,
        ));
        assert_eq!(cursor.kind, AgentKind::Generic);
        assert!(cursor.integration().is_none());
        assert!(cursor.resume_template.is_none());
        assert_eq!(
            cursor.restart_offer(Some("saved-id"), 0),
            RestartOffer::NoConversationReporting
        );

        let older_muse = IntegrationSnapshot::of(&agent_launch(
            LaunchHarness::Muse,
            Some(vec!["env".into(), "WRAPPED=yes".into()]),
            &[
                "env",
                "WRAPPED=yes",
                "muse",
                "--permission-profile",
                ":auto-review",
                FARHELM_ARGS_PLACEHOLDER,
            ],
            None,
        ));
        assert_eq!(older_muse.kind, AgentKind::Muse);
        assert_eq!(
            older_muse.restart_offer(Some("captured-id"), 0),
            RestartOffer::NoResumeCommand
        );

        let antigravity = IntegrationSnapshot::of(&agent_launch(
            LaunchHarness::Antigravity,
            None,
            &[
                "agy",
                "--mode",
                "auto",
                "--settings",
                "{}",
                FARHELM_ARGS_PLACEHOLDER,
                "--",
                "literal operand",
            ],
            Some(&[
                "agy",
                "--mode",
                "auto",
                "--settings",
                "{}",
                "--conversation",
                CONVERSATION_PLACEHOLDER,
                FARHELM_ARGS_PLACEHOLDER,
                "--",
                "literal operand",
            ]),
        ));
        assert_eq!(
            antigravity.filled_resume_argv("saved-thread").unwrap(),
            [
                "agy",
                "--mode",
                "auto",
                "--settings",
                "{}",
                "--conversation",
                "saved-thread",
                FARHELM_ARGS_PLACEHOLDER,
                "--",
                "literal operand",
            ]
        );

        // Saved by an earlier helm, which kept `{farhelm_args}` last.
        let older_antigravity = IntegrationSnapshot::of(&agent_launch(
            LaunchHarness::Antigravity,
            None,
            &[
                "agy",
                "--mode",
                "auto",
                "--settings",
                "{}",
                "--",
                "literal operand",
                FARHELM_ARGS_PLACEHOLDER,
            ],
            Some(&[
                "agy",
                "--mode",
                "auto",
                "--settings",
                "{}",
                "--conversation",
                CONVERSATION_PLACEHOLDER,
                "--",
                "literal operand",
                FARHELM_ARGS_PLACEHOLDER,
            ]),
        ));
        assert_eq!(
            older_antigravity
                .filled_resume_argv("saved-thread")
                .unwrap(),
            [
                "agy",
                "--mode",
                "auto",
                "--settings",
                "{}",
                "--conversation",
                "saved-thread",
                "--",
                "literal operand",
                FARHELM_ARGS_PLACEHOLDER,
            ]
        );
    }

    /// The one property that actually matters about `hook_argv`: a path
    /// hostile to EITHER quoting layer survives being embedded through
    /// BOTH of them and comes back out as the expected argv, including
    /// the `--vendor` discriminator. SessionStart announces when enabled;
    /// Stop must preserve the same quoted executable without announcing.
    ///
    /// `hostile_path` is chosen to hit every character each layer is
    /// responsible for: a space (breaks an unquoted shell word), a single
    /// quote (the character shell quoting itself must escape), a double
    /// quote and a backslash (the characters JSON/TOML string escaping
    /// must handle). The two vendors are checked in the same test, against
    /// the same path, because the property under test is that the SAME
    /// underlying command survives two structurally different renderings
    /// — a property a single-vendor test could not distinguish from "this
    /// vendor's quoting happens to work".
    #[farhelm_testtrace::test]
    fn hook_argv_survives_a_path_hostile_to_both_quoting_layers() {
        let hostile_path = r#"/tmp/a b's "q" \dir/farhelm"#;
        let policy = HookPolicy {
            hooks: &AgentHooks::All,
            instructions: AgentInstructions::On,
            exe: Some(hostile_path),
            vendor_extension: None,
            codex_endpoint: None,
            session_id: "session-1",
            supervisor_socket: Some("/state/supervisor.sock"),
            extra_instructions: None,
            generation: 1,
            overrides: &crate::agent_kind::ConfigOverrides::NONE,
            declared_command: None,
        };
        // The default (announcing) shape, which is what ships. The `off`
        // shape is checked at the end, against the same path.
        // Each vendor's command names its own adapter after `hook`: the
        // envelope discriminator rides the installed entry point, so the
        // supervisor can gate on it before any vendor I/O.
        let expected_words_for = |vendor: &str| {
            vec![
                hostile_path.to_string(),
                "internal".to_string(),
                "hook".to_string(),
                "--vendor".to_string(),
                vendor.to_string(),
                "--announce".to_string(),
            ]
        };
        let expected_words = expected_words_for("claude");

        // --- Claude: `["--settings", <json>]` ---
        let claude_argv = ClaudeIntegration.hook_argv(hostile_path, &policy).unwrap();
        assert_eq!(
            claude_argv.len(),
            2,
            "Claude's tail is exactly the flag and its value: a third element would be an \
             extra token appended to the user's command line, and on a vendor that takes a \
             trailing positional prompt that is text typed at the agent"
        );
        assert_eq!(claude_argv[0], "--settings");
        let claude_json: serde_json::Value = serde_json::from_str(&claude_argv[1])
            .expect("Claude's --settings value must be valid JSON");
        assert_eq!(claude_json["hooks"].as_object().unwrap().len(), 2);
        let claude_hook = &claude_json["hooks"]["SessionStart"][0]["hooks"][0];
        assert_eq!(claude_hook["type"], "command");
        assert_eq!(claude_hook["timeout"], 60);
        let claude_command = claude_hook["command"]
            .as_str()
            .expect("command must be a JSON string");
        let claude_words = shell_words::split(claude_command)
            .expect("Claude's rendered command must be one valid shell command line");
        assert_eq!(claude_words, expected_words);
        let claude_stop = &claude_json["hooks"]["Stop"][0]["hooks"][0];
        assert_eq!(claude_stop["type"], "command");
        assert_eq!(claude_stop["timeout"], 60);
        let claude_stop_words = shell_words::split(
            claude_stop["command"]
                .as_str()
                .expect("Stop's command must be a JSON string"),
        )
        .expect("Claude's Stop command must be one valid shell command line");
        assert_eq!(
            claude_stop_words,
            expected_words_for("claude")[..5],
            "Stop must report without announcing instructions again"
        );

        // --- Codex: selecting and confirming callbacks are separate. ---
        let codex_argv = CodexIntegration.hook_argv(hostile_path, &policy).unwrap();
        assert_eq!(codex_argv.len(), 7);
        assert_eq!(
            codex_argv[0], "--dangerously-bypass-hook-trust",
            "the bypass flag must lead the injected tail: it is what makes every -c override \
             after it actually take effect without an interactive trust dialog"
        );
        assert_eq!(codex_argv[1], "-c");
        assert_eq!(codex_argv[2], "features.hooks=true");
        assert_eq!(codex_argv[3], "-c");
        let hook_value = codex_argv[4]
            .strip_prefix("hooks.SessionStart=")
            .expect("the fifth element must be the SessionStart declaration");
        // The stripped value is a valid TOML *value*, not a document, so
        // it is wrapped in a throwaway `v = ...` assignment before
        // `toml::from_str` — the same trick `toml_basic_string`'s own
        // round-trip test below uses.
        let document: toml::Value = toml::from_str(&format!("v = {hook_value}"))
            .expect("Codex's rendered -c value must be valid TOML");
        let codex_command = document["v"][0]["hooks"][0]["command"]
            .as_str()
            .expect("command must be a TOML string");
        assert_eq!(
            document["v"][0]["hooks"][0]["type"].as_str(),
            Some("command")
        );
        assert_eq!(
            document["v"][0]["hooks"][0]["timeout"].as_integer(),
            Some(60)
        );
        let codex_words = shell_words::split(codex_command)
            .expect("Codex's rendered command must be one valid shell command line");
        assert_eq!(codex_words, expected_words_for("codex"));
        assert_eq!(codex_argv[5], "-c");
        let stop_value = codex_argv[6].strip_prefix("hooks.Stop=").unwrap();
        let stop: toml::Value = toml::from_str(&format!("v = {stop_value}")).unwrap();
        let stop_words =
            shell_words::split(stop["v"][0]["hooks"][0]["command"].as_str().unwrap()).unwrap();
        assert_eq!(
            stop_words,
            expected_words_for("codex")[..5],
            "end-of-turn confirmation must not announce instructions again"
        );

        // --- The same path with the pointer turned off. ---
        //
        // `--announce` is appended AFTER the shell-quoted path, so it is
        // the one part of the command that is not itself quoted. Checking
        // both settings against the same hostile path is what pins that
        // the flag rides outside the quoting rather than getting swallowed
        // into it — a mistake that would produce a path argument nobody
        // can exec, and only for users with a space in their install
        // directory.
        let silent = HookPolicy {
            instructions: AgentInstructions::Off,
            ..policy
        };
        for (kind, argv) in [
            (
                "claude",
                ClaudeIntegration.hook_argv(hostile_path, &silent).unwrap(),
            ),
            (
                "codex",
                CodexIntegration.hook_argv(hostile_path, &silent).unwrap(),
            ),
        ] {
            let rendered = argv.join(" ");
            assert!(
                !rendered.contains("--announce"),
                "{kind}: instructions off must not carry the flag: {rendered}"
            );
            let command = match kind {
                "claude" => serde_json::from_str::<serde_json::Value>(&argv[1])
                    .expect("valid JSON")["hooks"]["SessionStart"][0]["hooks"][0]["command"]
                    .as_str()
                    .expect("a command string")
                    .to_string(),
                _ => {
                    let value = argv[4]
                        .strip_prefix("hooks.SessionStart=")
                        .expect("the SessionStart declaration");
                    toml::from_str::<toml::Value>(&format!("v = {value}")).expect("valid TOML")["v"]
                        [0]["hooks"][0]["command"]
                        .as_str()
                        .expect("a command string")
                        .to_string()
                }
            };
            let silent_words: Vec<String> = expected_words_for(kind)
                .iter()
                .filter(|word| *word != "--announce")
                .cloned()
                .collect();
            assert_eq!(
                shell_words::split(&command).expect("one valid shell command line"),
                silent_words,
                "{kind}: the quoting must survive with the flag absent too"
            );
        }
    }

    /// `toml_basic_string`'s escaping is only as good as its ability to
    /// survive TOML's own parser, so this test uses the `toml` crate (a
    /// dev-dependency only — see the function's doc comment for why it is
    /// not a runtime one) as an independent oracle rather than re-deriving
    /// the escaping rules by hand.
    ///
    /// The character set is exactly what the function's doc comment
    /// discusses: a space, both quote characters, a backslash, a tab, a
    /// newline, the one gap between JSON's and TOML's escaping rules (a
    /// raw DEL byte), and two non-ASCII cases — a two-byte accented letter
    /// and a four-byte emoji, since the doc comment's surrogate-pair claim
    /// is specifically about characters outside the Basic Multilingual
    /// Plane.
    #[farhelm_testtrace::test]
    fn toml_basic_string_round_trips_through_escaping() {
        let original = "a space, a 'quote', a \"quote\", a \\backslash, a\ttab, a\nnewline, \
                         DEL:\u{7f}:, and non-ASCII: é😀";
        let rendered = toml_basic_string(original);
        let document: toml::Value = toml::from_str(&format!("v = {rendered}"))
            .unwrap_or_else(|e| panic!("toml rejected the rendered string {rendered:?}: {e}"));
        assert_eq!(
            document["v"].as_str(),
            Some(original),
            "the value TOML parsed back must equal the original input before it was escaped"
        );
    }

    /// `parse_agent_hooks`'s full documented grammar, pinned case by case.
    /// This function is the ONLY parser of `FARHELM_AGENT_HOOKS` in the
    /// codebase (its own doc comment), so every accepted and rejected
    /// shape belongs in a test here rather than being re-derived, and
    /// possibly re-diverged, at the one call site that actually reads the
    /// environment variable.
    #[farhelm_testtrace::test]
    fn parse_agent_hooks_covers_the_documented_grammar() {
        assert_eq!(parse_agent_hooks("all"), AgentHooks::All);
        assert_eq!(parse_agent_hooks("none"), AgentHooks::None);
        assert_eq!(
            parse_agent_hooks("claude"),
            AgentHooks::Only(vec![AgentKind::Claude])
        );
        assert_eq!(
            parse_agent_hooks("omp"),
            AgentHooks::Only(vec![AgentKind::Omp])
        );
        assert_eq!(
            parse_agent_hooks("codex,claude"),
            AgentHooks::Only(vec![AgentKind::Codex, AgentKind::Claude]),
            "input order is preserved rather than normalized; `allows` does not care, but \
             nothing in the parser should silently reorder it either"
        );
        assert_eq!(
            parse_agent_hooks(" claude , codex "),
            AgentHooks::Only(vec![AgentKind::Claude, AgentKind::Codex]),
            "whitespace around each token, and around the whole value, is trimmed"
        );
        assert_eq!(
            parse_agent_hooks(""),
            AgentHooks::All,
            "an empty string means the same as an absent variable, so a profile that SETS the \
             variable to nothing does not accidentally disable every hook"
        );
        assert_eq!(
            parse_agent_hooks("bogus"),
            AgentHooks::All,
            "an unrecognized token falls back to the safe default (all kinds hooked) rather \
             than to None — this variable is an opt-OUT, and a typo must not silently turn \
             into opting out of everything"
        );
        assert_eq!(
            parse_agent_hooks("claude,bogus"),
            AgentHooks::All,
            "one bad token invalidates the WHOLE value rather than being dropped from the \
             list — a partially-applied list would be a second, undocumented grammar"
        );

        // Case folding applies to every branch of the grammar, not just to
        // the kind names: this is a value typed into a shell profile, and
        // a user who capitalizes one word capitalizes all of them.
        assert_eq!(parse_agent_hooks("ALL"), AgentHooks::All);
        assert_eq!(parse_agent_hooks("NONE"), AgentHooks::None);
        assert_eq!(
            parse_agent_hooks("Claude,CODEX"),
            AgentHooks::Only(vec![AgentKind::Claude, AgentKind::Codex])
        );
        assert_eq!(
            parse_agent_hooks("Grok,ANTIGRAVITY"),
            AgentHooks::Only(vec![AgentKind::Grok, AgentKind::Antigravity]),
            "either persistent installer can be selected without enabling all hooks"
        );

        // An empty element is an unrecognized token, not a skipped one.
        // Pinned in all three positions a stray comma can occupy because
        // the tempting "tidy" fix — filtering empties out before matching
        // — would change this behavior silently and in the dangerous
        // direction: it would make `,` alone parse as an empty `Only`
        // list, i.e. as `none`, out of what is almost certainly a typo.
        for value in ["claude,,codex", ",claude", "codex,"] {
            assert_eq!(
                parse_agent_hooks(value),
                AgentHooks::All,
                "{value:?}: an empty element takes the unrecognized-token path, warning and \
                 falling back to the default rather than narrowing the opt-out"
            );
        }
    }

    /// `parse_agent_instructions`'s full documented grammar, case by case.
    ///
    /// The same reasoning as its neighbour above: this is the only parser
    /// of `FARHELM_AGENT_INSTRUCTIONS`, so the grammar its doc comment
    /// promises is only real if it is pinned here. The half that matters
    /// most is the fallback DIRECTION — an unreadable value has to land on
    /// `On`, because the switch's `off` position removes a feature and a
    /// typo must not remove it silently. A test that only checked `on` and
    /// `off` would pass just as happily with the fallback inverted.
    #[farhelm_testtrace::test]
    fn parse_agent_instructions_covers_the_documented_grammar() {
        assert_eq!(parse_agent_instructions("on"), AgentInstructions::On);
        assert_eq!(parse_agent_instructions("off"), AgentInstructions::Off);
        assert_eq!(
            parse_agent_instructions(""),
            AgentInstructions::On,
            "an empty string means the same as an absent variable, so a profile that SETS \
             the variable to nothing does not accidentally silence the pointer"
        );
        assert_eq!(
            parse_agent_instructions("  off  "),
            AgentInstructions::Off,
            "surrounding whitespace is trimmed; a shell profile is not a wire format"
        );
        assert_eq!(parse_agent_instructions("OFF"), AgentInstructions::Off);
        assert_eq!(parse_agent_instructions("On"), AgentInstructions::On);
        for value in ["false", "0", "no", "none", "disabled", "of"] {
            assert_eq!(
                parse_agent_instructions(value),
                AgentInstructions::On,
                "{value:?}: an unrecognized value warns and falls back to the default rather \
                 than being read as an attempt to turn the pointer off"
            );
        }
        assert_eq!(
            AgentInstructions::default(),
            AgentInstructions::On,
            "the default is unconditional, never a live environment read"
        );
    }

    /// `AgentInstructions::announces` is the one question the injection
    /// asks of this value, pinned directly so a future variant cannot
    /// quietly change what `On` means.
    #[farhelm_testtrace::test]
    fn agent_instructions_announces_only_when_on() {
        assert!(AgentInstructions::On.announces());
        assert!(!AgentInstructions::Off.announces());
    }

    /// `AgentHooks::allows` is what every hook-injection call site actually
    /// consults; this pins its three-way behavior directly, independent of
    /// how the value was constructed, plus the unconditional `All` default
    /// that [`AgentHooks`]'s own doc comment promises, and which kinds
    /// `AgentHooks::silences` reports as left without a reporter.
    #[farhelm_testtrace::test]
    fn agent_hooks_allows_reflects_its_variant() {
        assert!(AgentHooks::All.allows(AgentKind::Claude));
        assert!(AgentHooks::All.allows(AgentKind::Codex));
        assert!(AgentHooks::All.allows(AgentKind::Generic));

        assert!(!AgentHooks::None.allows(AgentKind::Claude));
        assert!(!AgentHooks::None.allows(AgentKind::Codex));

        // Only kinds whose reporter Farhelm installs can be silenced; a named
        // Restart with clears their old capture exactly then.
        assert!(AgentHooks::None.silences(AgentKind::Claude));
        assert!(!AgentHooks::All.silences(AgentKind::Claude));
        assert!(!AgentHooks::All.silences(AgentKind::Codex));
        assert!(!AgentHooks::None.silences(AgentKind::Grok));
        assert!(!AgentHooks::None.silences(AgentKind::Antigravity));

        let only_claude = AgentHooks::Only(vec![AgentKind::Claude]);
        assert!(only_claude.allows(AgentKind::Claude));
        assert!(!only_claude.allows(AgentKind::Codex));

        assert_eq!(
            AgentHooks::default(),
            AgentHooks::All,
            "the seam's default must never consult the environment (module doc comment); it \
             is unconditionally All"
        );
    }
}
