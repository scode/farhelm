//! Release-owned structured harness catalog and command compiler.
//!
//! The client sends a [`LaunchSelection`] as intent, never an argv fragment.
//! This module is the single place that turns that intent into the invocation
//! the existing create path accepts. It deliberately does not probe installed
//! binaries or a vendor service: a launch must be reproducible from the
//! released catalog, and a custom model remains a literal one-argument escape
//! hatch for a newer vendor ID.

use farhelm_proto::{
    SessionLaunch, StreamKind,
    launch::{CLAUDE_EFFORTS, LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection},
    launcher::LaunchCatalogModel,
    session_launch::{CONVERSATION_PLACEHOLDER, FARHELM_ARGS_PLACEHOLDER},
};

/// A catalog entry whose ID has a known owning harness.
///
/// A matching row supplies that harness's efforts. Only a current model
/// reserves its ID against use as a custom model on another harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CatalogModel {
    pub(crate) id: &'static str,
    /// Stable name for models in the same family within a harness.
    pub(crate) family: &'static str,
    /// Whether this entry is the family's current suggestion for this harness.
    pub(crate) latest: bool,
    pub(crate) harness: LaunchHarness,
    pub(crate) efforts: &'static [LaunchEffort],
}

/// Farhelm's deliberately compact Codex offering.
///
/// Codex advertises broader effort choices for some models, but this release
/// presents a stable three-level subset for both suggested and custom models.
const CODEX_EFFORTS: &[LaunchEffort] =
    &[LaunchEffort::Low, LaunchEffort::Medium, LaunchEffort::High];
/// Ember's choices also apply to custom IDs and launches that leave the
/// model to Muse. Its CLI accepts max even without an explicit model.
const MUSE_EFFORTS: &[LaunchEffort] = &[
    LaunchEffort::Minimal,
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Xhigh,
    LaunchEffort::Max,
];
/// For known models follow Muse's /effort menu. Wonder and Spark accept
/// the max flag at startup but leave it out of that menu.
const MUSE_EFFORTS_THROUGH_XHIGH: &[LaunchEffort] = &[
    LaunchEffort::Minimal,
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Xhigh,
];
/// Goose exposes these request levels through `GOOSE_THINKING_EFFORT`.
/// Model providers may still clamp or reject a request at runtime.
const GOOSE_EFFORTS: &[LaunchEffort] = &[
    LaunchEffort::Off,
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Max,
];
/// Pi accepts these request levels through `--thinking`; they are not a
/// promise that every OpenRouter model advertises matching reasoning support.
const PI_EFFORTS: &[LaunchEffort] = &[
    LaunchEffort::Off,
    LaunchEffort::Minimal,
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Xhigh,
    LaunchEffort::Max,
];
/// OMP accepts the same request levels as Pi through its own `--thinking`
/// flag. OMP's `auto` level is deliberately NOT offered: the composer
/// presents a closed explicit vocabulary, and a mode whose meaning is
/// "vendor decides" is exactly the guessed default the structured launch
/// exists to keep out.
const OMP_EFFORTS: &[LaunchEffort] = &[
    LaunchEffort::Off,
    LaunchEffort::Minimal,
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Xhigh,
    LaunchEffort::Max,
];
/// OpenCode's inspected interactive CLI has no portable effort flag. An empty
/// catalog vocabulary makes an explicit effort invalid rather than guessing a
/// translation to a provider-specific variant.
const OPENCODE_EFFORTS: &[LaunchEffort] = &[];
/// Model rows narrow this vocabulary where the CLI offers fewer efforts.
const ANTIGRAVITY_EFFORTS: &[LaunchEffort] = &[
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Xhigh,
];
const ANTIGRAVITY_EFFORTS_THROUGH_HIGH: &[LaunchEffort] =
    &[LaunchEffort::Low, LaunchEffort::Medium, LaunchEffort::High];

/// The known models for this release, ordered within each generation for the launcher.
///
/// A replacement takes the latest mark within its harness and family. Keep the previous
/// entry and its accepted efforts so saved templates and exact IDs can still use it.
/// Drop an entry deliberately when its model becomes obsolete.
const CATALOG: &[CatalogModel] = &[
    CatalogModel {
        id: "gemini-4-neon",
        family: "neon",
        latest: true,
        harness: LaunchHarness::Antigravity,
        efforts: ANTIGRAVITY_EFFORTS,
    },
    CatalogModel {
        id: "gemini-4-carbon",
        family: "carbon",
        latest: true,
        harness: LaunchHarness::Antigravity,
        efforts: ANTIGRAVITY_EFFORTS_THROUGH_HIGH,
    },
    CatalogModel {
        id: "gemini-4-hydrogen",
        family: "hydrogen",
        latest: true,
        harness: LaunchHarness::Antigravity,
        efforts: ANTIGRAVITY_EFFORTS,
    },
    CatalogModel {
        id: "gpt-6-luna",
        family: "luna",
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: CODEX_EFFORTS,
    },
    CatalogModel {
        id: "gpt-6.2-sol",
        family: "sol",
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: CODEX_EFFORTS,
    },
    CatalogModel {
        id: "gpt-6.2-astra",
        family: "astra",
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: CODEX_EFFORTS,
    },
    CatalogModel {
        id: "claude-fable-5",
        family: "fable",
        latest: false,
        harness: LaunchHarness::Claude,
        efforts: CLAUDE_EFFORTS,
    },
    CatalogModel {
        id: "claude-fable-5-2",
        family: "fable",
        latest: true,
        harness: LaunchHarness::Claude,
        efforts: CLAUDE_EFFORTS,
    },
    CatalogModel {
        id: "claude-opus-5-6",
        family: "opus",
        latest: true,
        harness: LaunchHarness::Claude,
        efforts: CLAUDE_EFFORTS,
    },
    CatalogModel {
        id: "claude-sonnet-5-6",
        family: "sonnet",
        latest: true,
        harness: LaunchHarness::Claude,
        efforts: CLAUDE_EFFORTS,
    },
    CatalogModel {
        id: "muse-wonder-1.0",
        family: "wonder",
        latest: true,
        harness: LaunchHarness::Muse,
        efforts: MUSE_EFFORTS_THROUGH_XHIGH,
    },
    CatalogModel {
        id: "muse-ember-1.1",
        family: "ember",
        latest: true,
        harness: LaunchHarness::Muse,
        efforts: MUSE_EFFORTS,
    },
    CatalogModel {
        id: "muse-spark-1.3",
        family: "spark",
        latest: true,
        harness: LaunchHarness::Muse,
        efforts: MUSE_EFFORTS_THROUGH_XHIGH,
    },
    CatalogModel {
        id: "z-ai/glm-5.3-flash",
        family: "glm-flash",
        latest: true,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "x-ai/grok-4.5",
        family: "grok",
        latest: false,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "x-ai/grok-4.6",
        family: "grok",
        latest: true,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "z-ai/glm-5.3",
        family: "glm",
        latest: true,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6-luna",
        family: "luna",
        latest: true,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.2-sol",
        family: "sol",
        latest: true,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.2-astra",
        family: "astra",
        latest: true,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "z-ai/glm-5.3-flash",
        family: "glm-flash",
        latest: true,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "x-ai/grok-4.5",
        family: "grok",
        latest: false,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "x-ai/grok-4.6",
        family: "grok",
        latest: true,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "z-ai/glm-5.3",
        family: "glm",
        latest: true,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6-luna",
        family: "luna",
        latest: true,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.2-sol",
        family: "sol",
        latest: true,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.2-astra",
        family: "astra",
        latest: true,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "z-ai/glm-5.3-flash",
        family: "glm-flash",
        latest: true,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "x-ai/grok-4.5",
        family: "grok",
        latest: false,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "x-ai/grok-4.6",
        family: "grok",
        latest: true,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "z-ai/glm-5.3",
        family: "glm",
        latest: true,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6-luna",
        family: "luna",
        latest: true,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.2-sol",
        family: "sol",
        latest: true,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.2-astra",
        family: "astra",
        latest: true,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "opencode/glm-5.3-flash",
        family: "glm-flash",
        latest: true,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    CatalogModel {
        id: "opencode/grok-4.5",
        family: "grok",
        latest: false,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    CatalogModel {
        id: "opencode/grok-4.6",
        family: "grok",
        latest: true,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    CatalogModel {
        id: "opencode/glm-5.3",
        family: "glm",
        latest: true,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    CatalogModel {
        id: "opencode/gpt-6-luna",
        family: "luna",
        latest: true,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    CatalogModel {
        id: "opencode/gpt-6.2-sol",
        family: "sol",
        latest: true,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    CatalogModel {
        id: "opencode/gpt-6.2-astra",
        family: "astra",
        latest: true,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    // Retain the effort vocabularies these IDs accepted as custom models after v0.41.0.
    CatalogModel {
        id: "gpt-6.1-sol",
        family: "sol",
        latest: false,
        harness: LaunchHarness::Codex,
        efforts: CODEX_EFFORTS,
    },
    CatalogModel {
        id: "gpt-6-astra",
        family: "astra",
        latest: false,
        harness: LaunchHarness::Codex,
        efforts: CODEX_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.1-sol",
        family: "sol",
        latest: false,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6-astra",
        family: "astra",
        latest: false,
        harness: LaunchHarness::Goose,
        efforts: GOOSE_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.1-sol",
        family: "sol",
        latest: false,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6-astra",
        family: "astra",
        latest: false,
        harness: LaunchHarness::Pi,
        efforts: PI_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6.1-sol",
        family: "sol",
        latest: false,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "openai/gpt-6-astra",
        family: "astra",
        latest: false,
        harness: LaunchHarness::Omp,
        efforts: OMP_EFFORTS,
    },
    CatalogModel {
        id: "opencode/gpt-6.1-sol",
        family: "sol",
        latest: false,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
    CatalogModel {
        id: "opencode/gpt-6-astra",
        family: "astra",
        latest: false,
        harness: LaunchHarness::OpenCode,
        efforts: OPENCODE_EFFORTS,
    },
];

/// Project the release-owned choices for the launcher and template application. The current model inherits
/// its family's word, so replacing that model only changes which row is marked latest.
pub(crate) fn launcher_catalog() -> Vec<LaunchCatalogModel> {
    CATALOG
        .iter()
        .map(|model| LaunchCatalogModel {
            id: model.id.to_owned(),
            family: model.family.to_owned(),
            latest: model.latest,
            harness: model.harness,
            efforts: model.efforts.to_vec(),
        })
        .collect()
}

/// The durable form of a submitted structured selection: what history,
/// remembered defaults, and retries record for it.
///
/// New request omissions become explicit Guarded choices on supported
/// harnesses, or YOLO for Pi, OpenCode and Goose. Shared by
/// [`compile`] and by acceptance paths that never compile (a fresh-checkout
/// create reconciled after a lost reply), so the same request records the
/// same selection whichever path accepts it. Pure: no catalog lookup, so a
/// previously accepted request stays recoverable after catalog changes. This
/// must never be applied to a stored command copied by plain replace or an
/// agent clone/inherit: its missing flags are historical facts.
pub(crate) fn normalize_selection(mut selection: LaunchSelection) -> LaunchSelection {
    if selection.permissions.is_none() {
        selection.permissions = selection.harness.omitted_permission();
    }
    selection
}

/// Compose an agent launch from an explicit choice: its start command and,
/// for an agent type with conversation reporting, its resume command, each
/// with `{farhelm_args}` where Farhelm's own arguments go (R-Q5K2X).
///
/// An optional wrapper retains raw shell words at the front. The supervisor
/// interprets only that prefix and quotes the composed suffix. A model stays
/// one literal argument, even when it travels as JSON for OpenCode. Omitting
/// it leaves the installed harness's configured default in charge.
/// `{farhelm_args}` ends the options in both commands (R-DHX8N). Only a bare
/// `--` in Custom flags and the words after it follow, because a CLI reads
/// everything there as plain text. Without such a tail the placeholder comes
/// last, where an upgraded session has it too
/// (`SessionLaunch::from_pre_launch_kinds`, R-KXBBT).
///
/// This is the way in for every newly composed launch, so it also applies
/// the wrapper size limits. [`recompose`] leaves them out.
pub(crate) fn compile(selection: LaunchSelection) -> Result<SessionLaunch, String> {
    let launch = recompose(selection)?;
    farhelm_proto::check_wrapper_prefix(
        launch
            .agent_selection()
            .and_then(|selection| selection.wrapper_prefix.as_deref()),
    )?;
    Ok(launch)
}

/// [`compile`] without the wrapper size limits, for telling whether a stored
/// launch is one Farhelm composed (`yolo_guard`).
///
/// A session stored before the limits existed may hold a longer wrapper, and
/// an exact copy of it must keep working (R-NQHRB, R-P3M2C, R-89YGK). Never
/// use this to compose a launch for a new choice.
pub(crate) fn recompose(selection: LaunchSelection) -> Result<SessionLaunch, String> {
    let selection = normalize_selection(selection);
    validate_selection(&selection)?;
    match selection.harness.agent_kind().stream_kind() {
        StreamKind::DirectAgent => return compile_direct(selection),
        StreamKind::Grid => {}
    }

    // The supervisor interprets exactly the raw wrapper words. Goose's
    // `env` and OpenCode's model guard must stay on the literal side of
    // that boundary, where they see the environment the wrapper sets.
    let mut argv = selection.wrapper_prefix.clone().unwrap_or_default();
    let wrapper_len = argv.len();
    if selection.harness == LaunchHarness::Goose
        && (selection.effort.is_some() || selection.permissions.is_some())
    {
        argv.push("env".to_string());
        if let Some(effort) = &selection.effort {
            argv.push(format!("GOOSE_THINKING_EFFORT={}", effort.as_cli_arg()));
        }
        if let Some(permission) = selection.permissions {
            let mode = match permission {
                LaunchPermission::Yolo => "auto",
                LaunchPermission::Approve => "approve",
                LaunchPermission::SmartApprove => "smart_approve",
                LaunchPermission::Chat => "chat",
                LaunchPermission::Guarded | LaunchPermission::Custom => {
                    unreachable!("Goose does not offer guarded or custom")
                }
            };
            argv.push(format!("GOOSE_MODE={mode}"));
        }
    }
    argv.push(program(selection.harness).to_string());
    argv.extend(
        program_arguments(selection.harness)
            .iter()
            .map(|word| word.to_string()),
    );
    if let Some(model) = &selection.model {
        match selection.harness {
            LaunchHarness::Codex => argv.extend(["-m".to_string(), model.clone()]),
            LaunchHarness::Claude | LaunchHarness::Muse | LaunchHarness::Antigravity => {
                argv.extend(["--model".to_string(), model.clone()])
            }
            LaunchHarness::OpenCode => {
                argv.splice(wrapper_len..wrapper_len, opencode_model_guard(model));
            }
            LaunchHarness::Goose | LaunchHarness::Pi | LaunchHarness::Omp => argv.extend([
                // The explicit `--provider` makes provider intent
                // unambiguous to the CLI's resolver; it is NOT a promise
                // that an unknown custom id routes literally upstream —
                // OMP's provider-scoped matching still applies — but the
                // id itself stays one argv element, stored verbatim.
                "--provider".to_string(),
                "openrouter".to_string(),
                "--model".to_string(),
                model.clone(),
            ]),
            LaunchHarness::Cursor
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => {
                unreachable!("selection validated without a supported model")
            }
            LaunchHarness::AntigravityAcp
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect => {
                unreachable!("a directly integrated agent composes in compile_direct")
            }
        }
    }
    if let Some(effort) = &selection.effort {
        match selection.harness {
            // Codex has no effort flag, and the `-c model_reasoning_effort=`
            // override earlier helms compiled here is deprecated. The effort
            // stays in the selection, and the supervisor writes it into the
            // launch's per-session profile (R-46AQ9), which needs a supervisor
            // at protocol 106 or later (R-AM8G7).
            LaunchHarness::Codex => {}
            LaunchHarness::Claude | LaunchHarness::Antigravity => {
                argv.extend(["--effort".to_string(), effort.as_cli_arg().to_string()])
            }
            LaunchHarness::Muse => argv.extend([
                "--reasoning-effort".to_string(),
                effort.as_cli_arg().to_string(),
            ]),
            // `validate_selection` has already rejected this combination.
            LaunchHarness::OpenCode => unreachable!("OpenCode has no supported effort"),
            LaunchHarness::Goose => {}
            LaunchHarness::Pi | LaunchHarness::Omp => {
                argv.extend(["--thinking".to_string(), effort.as_cli_arg().to_string()])
            }
            LaunchHarness::Cursor
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => {
                unreachable!("selection validated without a supported effort")
            }
            LaunchHarness::AntigravityAcp
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect => {
                unreachable!("a directly integrated agent composes in compile_direct")
            }
        }
    }
    // OMP carries YOLO and Approve as one explicit approval-mode flag.
    // Guarded, which an omitted permission was already filled in with, adds
    // its own words below.
    if selection.harness == LaunchHarness::Omp {
        match selection.permissions {
            Some(LaunchPermission::Yolo) => {
                argv.extend(["--approval-mode".to_string(), "yolo".to_string()])
            }
            Some(LaunchPermission::Approve) => {
                argv.extend(["--approval-mode".to_string(), "always-ask".to_string()])
            }
            _ => {}
        }
    }
    // Guarded is durable intent: keep these options before Codex's resume
    // subcommand and copy them into every other supported resume argv too.
    if selection.permissions == Some(LaunchPermission::Guarded) {
        argv.extend(
            selection
                .harness
                .guarded_flags()
                .iter()
                .map(|flag| flag.to_string()),
        );
    }
    if selection.permissions == Some(LaunchPermission::Yolo)
        && let Some(flag) = yolo_flag(selection.harness)
    {
        argv.push(flag.to_string());
    }
    if selection.permissions == Some(LaunchPermission::Custom) {
        // Keep user-authored words together so each harness's option boundary
        // stays available when adding compiler-owned arguments.
        argv.extend(
            selection
                .permission_flags
                .as_ref()
                .expect("validated custom words")
                .iter()
                .cloned(),
        );
    }
    // Custom words came last, so any `--` tail is at the end. Set it aside:
    // everything Farhelm adds from here on is an option or a subcommand, and
    // goes before it.
    let tail = argv.split_off(argv.len() - custom_positional_tail(&selection).len());
    // This compiler-owned segment can also be replaced when cloning a stored
    // launch, without recomposing its historical permission flags.
    argv.extend(
        workspace_trust_arguments(selection.harness, selection.workspace_trust)
            .iter()
            .map(|word| (*word).to_string()),
    );

    let resume = resume_arguments(selection.harness).map(|selector| {
        let mut resume = argv.clone();
        resume.extend(selector.iter().map(|element| element.to_string()));
        resume.push(FARHELM_ARGS_PLACEHOLDER.to_string());
        resume.extend_from_slice(&tail);
        resume
    });
    argv.push(FARHELM_ARGS_PLACEHOLDER.to_string());
    argv.extend(tail);
    Ok(SessionLaunch::Agent {
        custom_reporting: None,
        selection,
        start: argv,
        resume,
    })
}

/// Compose the command that speaks the agent's protocol. Only startup
/// options belong here, including folder trust for the Codex app server.
///
/// Everything else the user chose travels as launch data rather than argv:
/// the model and effort, Guarded's agent mode, an initial prompt and a named
/// conversation are what the supervisor sends the agent in protocol messages
/// once it starts (direct-agents). There is no `{farhelm_args}` and no resume
/// command either: the protocol carries Farhelm's instructions, reporting and
/// resume ([`SessionLaunch::resumable_without_cli_template`]). Claude and Codex
/// take both permission modes over the protocol. Antigravity needs a flag for YOLO.
fn compile_direct(selection: LaunchSelection) -> Result<SessionLaunch, String> {
    let start = match selection.harness {
        LaunchHarness::ClaudeDirect => {
            farhelm_proto::launch::claude_adapter_command(selection.wrapper_prefix.as_deref())?
        }
        LaunchHarness::CodexDirect | LaunchHarness::AntigravityAcp => {
            let mut start = selection.wrapper_prefix.clone().unwrap_or_default();
            start.push(program(selection.harness).to_string());
            start.extend(
                program_arguments(selection.harness)
                    .iter()
                    .map(|word| (*word).to_string()),
            );
            if selection.permissions == Some(LaunchPermission::Yolo)
                && let Some(flag) = yolo_flag(selection.harness)
            {
                start.push(flag.to_string());
            }
            start.extend(
                workspace_trust_arguments(selection.harness, selection.workspace_trust)
                    .iter()
                    .map(|word| (*word).to_owned()),
            );
            start
        }
        LaunchHarness::Cursor
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Claude
        | LaunchHarness::Codex
        | LaunchHarness::Antigravity
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::Muse
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => unreachable!("terminal launch in direct compiler"),
    };
    Ok(SessionLaunch::Agent {
        custom_reporting: None,
        selection,
        start,
        resume: None,
    })
}

/// Fixed words that belong to the program, including on Resume and with
/// Custom permissions. Grok Build needs a private backend so its callbacks
/// come from this session's process tree. A wrapper's own options cannot
/// establish that. For Antigravity (Farhelm) the subcommand selects the
/// protocol that the supervisor speaks over the program's standard streams.
#[warn(clippy::wildcard_enum_match_arm)]
fn program_arguments(harness: LaunchHarness) -> &'static [&'static str] {
    match harness {
        LaunchHarness::GrokBuild => &["--no-leader"],
        LaunchHarness::Goose => &["session"],
        LaunchHarness::AntigravityAcp => &["acp"],
        LaunchHarness::ClaudeDirect => unreachable!("the adapter has a single shared command"),
        LaunchHarness::CodexDirect => &["--no-daemon", "app-server", "--listen", "stdio://"],
        LaunchHarness::Codex
        | LaunchHarness::Claude
        | LaunchHarness::Muse
        | LaunchHarness::Cursor
        | LaunchHarness::OpenCode
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::Grok
        | LaunchHarness::Antigravity
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => &[],
    }
}

/// The user's option words: everything before a bare `--`. What follows it
/// are operands, which can't collide with an option of Farhelm's.
fn option_words(words: &[String]) -> impl Iterator<Item = &str> {
    words
        .iter()
        .map(String::as_str)
        .take_while(|word| *word != "--")
}

/// Whether the user's option words name one of the `names`, with its value
/// separate or joined (`NAME=VALUE`). Only the whole name counts, so an option
/// that merely starts with one of them is another option.
fn has_option(words: &[String], names: &[&str]) -> bool {
    option_words(words).any(|word| {
        word.split('=')
            .next()
            .is_some_and(|name| names.contains(&name))
    })
}

/// Refuse Custom flags that start the agent in another folder than the one
/// Farhelm shows and asks about ([`LaunchHarness::own_folder_option`],
/// R-QTED7).
///
/// New launches are refused whatever their trust, since the switch can be
/// turned on later. Copies of saved launches are refused only when they bring
/// trust (`workspace_trust::configured_launch_workspace_trust`).
pub(crate) fn refuse_own_folder(harness: LaunchHarness, words: &[String]) -> Result<(), String> {
    match harness.own_folder_option() {
        Some(option) if has_option(words, &[option]) => Err(format!(
            "Remove the {option} option from Custom permission flags and choose the folder in \
             Farhelm instead. {} would work in, and could trust, a folder that Farhelm doesn't show.",
            harness.display_name()
        )),
        Some(_) | None => Ok(()),
    }
}

/// Reject Custom options that conflict with arguments Farhelm passes itself
/// (R-QTED7 lists them). Only the user's option words can collide; a wrapper
/// has its own options.
///
/// This decides from the words alone, without looking at whether this launch
/// would carry Farhelm's own argument: some depend on settings that are read
/// again at every start, so a launch accepted today could conflict tomorrow.
#[warn(clippy::wildcard_enum_match_arm)]
fn validate_custom_options(harness: LaunchHarness, words: &[String]) -> Result<(), String> {
    refuse_own_folder(harness, words)?;
    match harness {
        LaunchHarness::GrokBuild => {
            // The command already carries --no-leader. Grok refuses to start
            // with --leader, or a --no-leader with a value, beside it. A plain
            // repeat would work, but the option is Farhelm's own, so the
            // message covers them all.
            if has_option(words, &["--leader", "--no-leader"]) {
                return Err(
                    "Remove any --leader or --no-leader option from Custom permission flags. \
                     Farhelm supplies --no-leader for Grok Build 2.x."
                        .into(),
                );
            }
            // Two names for one option, of which Grok keeps the last. The
            // supervisor would leave its own out for the user's, and the
            // session would never hear of Farhelm. Grok saves the text with
            // the conversation, so taking the flag out later wouldn't help.
            if has_option(words, &["--rules", "--append-system-prompt"]) {
                return Err(
                    "Remove any --rules or --append-system-prompt option from Custom permission \
                     flags. Farhelm uses --rules for its own instructions, and Grok keeps only \
                     the last one. Put your instructions in one of Grok's rules files instead."
                        .into(),
                );
            }
        }
        LaunchHarness::Codex => {
            // Farhelm names its own per-session profile with `--profile`
            // (R-46AQ9). Codex 0.177.1 refuses a second `--profile` outright
            // ("cannot be used multiple times"), so a user's would fail every
            // launch that carries Farhelm's. Codex's parser accepts `-p NAME`,
            // `-pNAME`, `-p=NAME`, `--profile NAME` and `--profile=NAME`;
            // these two cover all of them.
            if has_option(words, &["--profile"])
                || option_words(words).any(|word| word.starts_with("-p"))
            {
                return Err(
                    "Remove any -p or --profile option from Custom permission flags. \
                     Farhelm uses --profile itself to pass Codex its per-session settings."
                        .into(),
                );
            }
            // Farhelm passes both of these as well (R-ZW5KV, R-46AQ9), so the
            // user's would be a second one. What Codex does with a repeated
            // flag of this kind was not checked, so the messages claim nothing
            // about it.
            if has_option(words, &["--no-daemon"]) {
                return Err(
                    "Remove the --no-daemon option from Custom permission flags. \
                     Farhelm already passes it to Codex."
                        .into(),
                );
            }
            if has_option(words, &["--dangerously-bypass-hook-trust"]) {
                return Err(
                    "Remove the --dangerously-bypass-hook-trust option from Custom permission \
                     flags. Farhelm passes it to Codex when it follows the conversation."
                        .into(),
                );
            }
        }
        LaunchHarness::Claude => {
            // Claude silently honors only the last `--settings`. Reserve it
            // for conversation hooks even when they're off today, since
            // the supervisor decides whether to add them at each spawn.
            if has_option(words, &["--settings"]) {
                return Err(
                    "Remove the --settings option from Custom permission flags. \
                     Farhelm uses --settings itself to follow the conversation. \
                     Put your settings in Claude's own settings files instead."
                        .into(),
                );
            }
        }
        LaunchHarness::Omp => {
            // OMP keeps only the last --append-system-prompt it is given, and
            // the supervisor's comes after the user's, so the user's text
            // would be dropped without a word.
            if has_option(words, &["--append-system-prompt"]) {
                return Err(
                    "Remove the --append-system-prompt option from Custom permission flags. \
                     Farhelm uses it for its own instructions, and OMP keeps only the last one. \
                     Put your instructions in the first message instead."
                        .into(),
                );
            }
        }
        LaunchHarness::Muse
        | LaunchHarness::Cursor
        | LaunchHarness::OpenCode
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::Grok
        | LaunchHarness::Antigravity
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => {}
    }
    Ok(())
}

/// The flag a YOLO launch adds to bypass the agent's own permission checks,
/// or `None` where YOLO needs no flag: Goose encodes every mode in its
/// environment, Pi has no approval flag at all, and OMP's approval-mode arm
/// writes its own.
#[warn(clippy::wildcard_enum_match_arm)]
fn yolo_flag(harness: LaunchHarness) -> Option<&'static str> {
    match harness {
        LaunchHarness::Codex | LaunchHarness::Muse => Some("--yolo"),
        LaunchHarness::Claude | LaunchHarness::Antigravity | LaunchHarness::AntigravityAcp => {
            Some("--dangerously-skip-permissions")
        }
        LaunchHarness::OpenCode => Some("--auto"),
        LaunchHarness::GrokBuild => Some("--always-approve"),
        LaunchHarness::Cursor
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::Grok
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// Compile one registration snapshot. Existing sessions keep these argv and reporting capabilities
/// even if the registry entry is later edited or deleted.
/// See `website/src/content/docs/docs/agents/custom-agent-contract.md`, `## Contract changelog`,
/// before changing any wrapper arguments.
pub(crate) fn compile_custom(
    selection: LaunchSelection,
    agent: &farhelm_proto::custom_agents::CustomAgent,
) -> Result<SessionLaunch, String> {
    use farhelm_proto::custom_agents::validate_model_or_effort;

    if !selection.harness.uses_custom_catalog()
        || selection.custom_agent.as_deref() != Some(&agent.id)
    {
        return Err("the launch must name the custom agent it uses".into());
    }
    // A saved registration, not a catalog write: one whose ID a later release reserved still launches.
    agent.validate_saved()?;
    let mut selection = normalize_selection(selection);
    selection.validate_guarded_reviewer()?;
    if selection.permissions != Some(LaunchPermission::Yolo) {
        return Err("custom agents use YOLO permissions".into());
    }
    if selection.workspace_trust.is_some() {
        return Err("custom agents have no workspace trust switch".into());
    }
    if selection.container.is_some() {
        return Err(farhelm_proto::RETIRED_CONTAINER_REASON.into());
    }
    farhelm_proto::check_permission_flags(
        selection.permissions,
        selection.permission_flags.as_deref(),
    )?;
    farhelm_proto::check_wrapper_prefix(selection.wrapper_prefix.as_deref())?;

    selection.model = selection.model.filter(|model| !model.is_empty());
    selection.effort = selection
        .effort
        .filter(|effort| !effort.as_cli_arg().is_empty());
    let mut start = selection.wrapper_prefix.clone().unwrap_or_default();
    start.push(agent.command.clone());
    for (flag, value) in [
        ("--model", selection.model.as_deref()),
        (
            "--effort",
            selection.effort.as_ref().map(|effort| effort.as_cli_arg()),
        ),
    ] {
        if let Some(value) = value {
            validate_model_or_effort(value).map_err(|reason| format!("{flag}: {reason}"))?;
            start.extend([flag.to_owned(), value.to_owned()]);
        }
    }
    let resume = agent.supports_resumption.then(|| {
        let mut resume = start.clone();
        resume.extend(
            [
                "--resume",
                CONVERSATION_PLACEHOLDER,
                FARHELM_ARGS_PLACEHOLDER,
            ]
            .map(str::to_owned),
        );
        resume
    });
    start.push(FARHELM_ARGS_PLACEHOLDER.to_owned());
    let launch = SessionLaunch::Agent {
        selection,
        start,
        resume,
        custom_reporting: Some(agent.supports_reporting),
    };
    launch.validate_new()?;
    Ok(launch)
}

/// Which all-hosts opt-in governs this harness's structured launches.
/// The compiler itself never reads configuration: callers resolve this fact
/// into the selection before composition, preserving exact YOLO verification.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn workspace_trust_enabled(
    harness: LaunchHarness,
    config: &crate::checkout_config::ResolvedCheckoutConfig,
) -> bool {
    match harness {
        LaunchHarness::Claude | LaunchHarness::ClaudeDirect => config.claude_trust,
        LaunchHarness::Codex | LaunchHarness::CodexDirect => config.codex_trust,
        LaunchHarness::Muse => config.muse_trust,
        LaunchHarness::Pi => config.pi_trust,
        LaunchHarness::Antigravity => config.antigravity_trust,
        LaunchHarness::GrokBuild => config.grok_trust,
        LaunchHarness::Cursor
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Grok
        | LaunchHarness::Goose
        | LaunchHarness::OpenCode
        | LaunchHarness::Omp
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => false,
    }
}

/// These trust mechanisms apply to a directory. Pin it before asking for approval so dispatch uses the shown path.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn workspace_trust_pins_approval_cwd(harness: LaunchHarness) -> bool {
    match harness {
        LaunchHarness::Claude
        | LaunchHarness::Codex
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::Muse
        | LaunchHarness::Pi
        | LaunchHarness::GrokBuild
        | LaunchHarness::Antigravity => true,
        LaunchHarness::Cursor
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Goose
        | LaunchHarness::Grok
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => false,
    }
}

/// Recognized Custom trust options suppress Farhelm's own trust override
/// (a flag, or for Codex the trust its per-session profile would carry).
/// This best-effort check looks only at option words before a bare `--`.
///
/// Muse's and Grok's own trust flags are not such a choice. Each can only turn
/// trust on, and repeating it has no effect (Grok Build 2.0.31 starts with two
/// `--trust` words as it does with one), so Farhelm's may sit beside it. That
/// Grok's lasts is a separate question ([`LaunchSelection::brings_lasting_trust`]).
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn workspace_trust_blocked_by_selection(selection: &LaunchSelection) -> bool {
    let mut options = custom_permission_words(selection)
        .iter()
        .take_while(|word| word.as_str() != "--");
    match selection.harness {
        LaunchHarness::Antigravity => {
            options.any(|word| word == "--settings" || word.starts_with("--settings="))
        }
        LaunchHarness::Pi => {
            options.any(|word| matches!(word.as_str(), "--approve" | "--no-approve"))
        }
        LaunchHarness::Codex => {
            while let Some(word) = options.next() {
                let assignment = match word.as_str() {
                    "-c" | "--config" => options.next().map(String::as_str),
                    word => word
                        .strip_prefix("--config=")
                        .or_else(|| word.strip_prefix("-c="))
                        .or_else(|| word.strip_prefix("-c")),
                };
                if assignment.is_some_and(codex_project_trust_assignment) {
                    return true;
                }
            }
            false
        }
        LaunchHarness::Claude
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Muse
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => false,
    }
}

/// Codex can set trust through a dotted key or a table assignment containing
/// that key. Such a Custom flag is the user's own trust choice, and Farhelm
/// then adds no trust of its own (R-6CA7Y). (A user's `-c` word ranks above
/// the per-session profile Farhelm's trust now travels in, so this is no
/// longer about one setting replacing the other.)
///
/// Any `projects.<key>` assigned an inline table counts as an override, whatever
/// the key looks like: a project key is usually a quoted path, and a path such as
/// `"/src/github.com/o/r"` holds dots of its own, so splitting the key at its last
/// dot would miss the user's table and add Farhelm's trust beside it.
fn codex_project_trust_assignment(assignment: &str) -> bool {
    let Some((key, value)) = assignment.split_once('=') else {
        return false;
    };
    let key = key.trim();
    key == "projects"
        || key.strip_prefix("projects.").is_some_and(|project_key| {
            !project_key.is_empty()
                && (value.trim_start().starts_with('{')
                    || project_key
                        .rsplit_once('.')
                        .is_some_and(|(_, field)| field.trim() == "trust_level"))
        })
}

/// Only Custom flags count as user-authored CLI options. Other permission
/// modes use the compiler's own argument list.
fn custom_permission_words(selection: &LaunchSelection) -> &[String] {
    if selection.permissions == Some(LaunchPermission::Custom) {
        selection.permission_flags.as_deref().unwrap_or_default()
    } else {
        &[]
    }
}

/// The Custom words from the first bare `--` on, which the CLI reads as
/// operands, or nothing when there is no `--`.
///
/// Whatever Farhelm adds to a command goes before this tail (R-72T7N). That
/// holds for every agent type that offers Custom, because each ends its options
/// at `--`. For all of them but Antigravity, Farhelm also relies on that when it
/// passes an initial prompt. The other agent types have no Custom words. A `--`
/// that the user meant as the value of the option before it counts as the
/// marker too, as it does in this file's checks of the option words.
fn custom_positional_tail(selection: &LaunchSelection) -> &[String] {
    let words = custom_permission_words(selection);
    match words.iter().position(|word| word == "--") {
        Some(marker) => &words[marker..],
        None => &[],
    }
}

/// Compiler-owned trust words, independent of tool permissions.
/// False remains supported because stored launches must still recompose.
///
/// Terminal Codex has none. Its trust stays in the selection, and the supervisor
/// writes it into the launch's per-session profile for the directory it
/// resolves on the target host (R-46AQ9). The words an earlier helm compiled
/// for terminal Codex are [`legacy_workspace_trust_arguments`]. The app
/// server takes that same override directly, without a profile.
#[warn(clippy::wildcard_enum_match_arm)]
fn workspace_trust_arguments(
    harness: LaunchHarness,
    trust: Option<bool>,
) -> &'static [&'static str] {
    match harness {
        LaunchHarness::Codex => &[],
        LaunchHarness::CodexDirect => match trust {
            Some(true) => CODEX_TRUSTED_CWD,
            // Turning the switch off leaves saved trust choices to Codex.
            // Only old terminal commands can force an untrusted folder.
            Some(false) | None => &[],
        },
        LaunchHarness::Muse => match trust {
            Some(true) => &["--trust-workspace"],
            Some(false) | None => &[],
        },
        LaunchHarness::Pi => match trust {
            Some(true) => &["--approve"],
            Some(false) => &["--no-approve"],
            None => &[],
        },
        LaunchHarness::Antigravity => match trust {
            Some(true) => &[
                "--settings",
                farhelm_proto::session_launch::ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER,
            ],
            Some(false) | None => &[],
        },
        // Unlike the other flags here, Grok saves this answer: the folder
        // stays trusted after the run and outside Farhelm (R-NGR7Y). Grok has
        // no flag for the opposite, so off sends nothing and Grok asks.
        LaunchHarness::GrokBuild => match trust {
            Some(true) => &["--trust"],
            Some(false) | None => &[],
        },
        LaunchHarness::Claude
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Cursor
        | LaunchHarness::Grok
        | LaunchHarness::Goose
        | LaunchHarness::OpenCode
        | LaunchHarness::Omp
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => &[],
    }
}

/// The target host fills the whole argument once it knows the canonical
/// cwd. Omission leaves Codex's own trust behavior intact. The app server
/// can then save a previously unset choice before the first message.
const CODEX_TRUSTED_CWD: &[&str] = &[
    "-c",
    farhelm_proto::session_launch::CODEX_TRUSTED_CWD_PLACEHOLDER,
];

/// The trust words an earlier helm compiled that today's compiler no longer
/// does, which a stored launch may still carry at its trust boundary, or
/// `None` where nothing changed.
///
/// Codex launches composed before protocol 106 carry `-c` with a whole-word
/// `{codex:trusted-cwd}` or `{codex:untrusted-cwd}` marker, which the
/// supervisor still fills (R-B4ZCE). [`with_workspace_trust`] recognizes them
/// only to remove them when a copy's trust changes: a `-c` override outranks
/// the per-session profile, so a marker left in place would keep handing Codex
/// the old answer over the new one. New terminal launches omit them.
#[warn(clippy::wildcard_enum_match_arm)]
fn legacy_workspace_trust_arguments(
    harness: LaunchHarness,
    trust: Option<bool>,
) -> Option<&'static [&'static str]> {
    match harness {
        LaunchHarness::Codex => match trust {
            Some(true) => Some(CODEX_TRUSTED_CWD),
            Some(false) => Some(&[
                "-c",
                farhelm_proto::session_launch::CODEX_UNTRUSTED_CWD_PLACEHOLDER,
            ]),
            None => None,
        },
        LaunchHarness::Claude
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::Antigravity
        | LaunchHarness::Cursor
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Goose
        | LaunchHarness::Muse
        | LaunchHarness::OpenCode
        | LaunchHarness::Omp
        | LaunchHarness::Pi
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// Replace only a stored agent launch's compiler-owned trust segment.
///
/// Clones and inherited spawns keep the source's other words, including
/// permission omissions and models no longer offered by today's catalog.
///
/// Direct launches have one fixed layout with no argument slot. For
/// terminal launches the segment ends at `{farhelm_args}` or, in some commands saved by an
/// earlier helm, right before a Custom `--` tail that the placeholder follows.
/// Start alone tells which (the comment at `trust_end` has the rule). Resume
/// has its segment at the same index, whatever comes after it: the selector
/// before or after the tail, and the placeholder before or after the tail.
/// The edit leaves all of that where it was saved (R-B6R2W). Checking the
/// shared boundary keeps user-authored words out of the edit.
///
/// A Codex launch composed before protocol 106 still carries its trust as
/// `-c {codex:trusted-cwd}` or `-c {codex:untrusted-cwd}` there. Changing its
/// trust removes that segment and adds nothing, so the new choice reaches
/// Codex only through the supervisor's per-session profile; left in place,
/// the old `-c` marker would outrank the profile and keep the old answer. Its
/// other `-c` words, such as a reasoning effort, stay: they repeat the value
/// the selection still records, which the profile carries too.
///
/// Callers must check the original launch against the agent YOLO guard first:
/// rewriting a copy must never erase the evidence that a source was forged.
///
/// A refusal is the error that `farhelm agent clone` or
/// `farhelm spawn --inherit-agent` prints, so it says what can't be done in
/// words that its user knows.
pub(crate) fn with_workspace_trust(
    mut launch: SessionLaunch,
    trust: Option<bool>,
) -> Result<SessionLaunch, String> {
    let SessionLaunch::Agent {
        selection,
        start,
        resume,
        ..
    } = &mut launch
    else {
        return Ok(launch);
    };
    if !selection.harness.offers_workspace_trust() || selection.workspace_trust == trust {
        return Ok(launch);
    }
    if selection.harness.agent_kind().stream_kind() == StreamKind::DirectAgent {
        // With no slot or user option tail the entire command is reproducible.
        // Refuse an unknown layout rather than silently dropping saved words.
        let mut updated = selection.clone();
        if compile_direct(updated.clone())? != launch {
            return Err(
                "cannot change folder trust because the saved launch does not match its settings"
                    .into(),
            );
        }
        updated.workspace_trust = trust;
        return compile_direct(updated);
    }
    let old_words = workspace_trust_arguments(selection.harness, selection.workspace_trust);
    let new_words = workspace_trust_arguments(selection.harness, trust);
    let farhelm_slot = [FARHELM_ARGS_PLACEHOLDER.to_string()];
    let tail = custom_positional_tail(selection);
    let slot = start
        .iter()
        .position(|word| word == FARHELM_ARGS_PLACEHOLDER)
        .ok_or("cannot change folder trust because the session's saved start command isn't in a format Farhelm recognizes")?;
    let (old_prefix, after_slot) = (&start[..slot], &start[slot + 1..]);
    if !after_slot.is_empty() && after_slot != tail {
        return Err("cannot change folder trust because the session's saved start command has unexpected trailing arguments".into());
    }
    // Trust words end at the placeholder: today's helm puts both before the
    // tail, and an earlier one put both after it for Codex and Muse. The one
    // exception is a saved tail with the placeholder right behind it, where
    // they end before the tail. That is where an earlier helm put
    // Antigravity's, and where the others' go when the launch had none. A
    // tail starts with `--` and no trust word is `--`, so trust words saved
    // after a tail can't make the command look as if it ended in that tail.
    let trust_end = match old_prefix.strip_suffix(tail) {
        Some(options) if after_slot.is_empty() => options.len(),
        _ => slot,
    };
    const MISMATCH: &str = "cannot change folder trust because the session's saved start command doesn't match its saved folder trust choice";
    // Where `words` would start if they end exactly at the trust boundary.
    let segment_start = |words: &[&str]| {
        trust_end.checked_sub(words.len()).filter(|&index| {
            old_prefix[index..trust_end]
                .iter()
                .map(String::as_str)
                .eq(words.iter().copied())
        })
    };
    // An earlier helm's words for the recorded choice are replaced like
    // today's, which removes them for Codex (R-Q3STY). Its words for the
    // other choice mean the command and the selection disagree; the empty
    // segment today's Codex compiles would otherwise match and keep them.
    let legacy = |trust| legacy_workspace_trust_arguments(selection.harness, trust);
    let trust_start = match legacy(selection.workspace_trust).and_then(segment_start) {
        Some(start) => start,
        None if [Some(true), Some(false)]
            .into_iter()
            .filter(|&other| other != selection.workspace_trust)
            .filter_map(legacy)
            .any(|words| segment_start(words).is_some()) =>
        {
            return Err(MISMATCH.into());
        }
        None => segment_start(old_words).ok_or(MISMATCH)?,
    };
    if let Some(resume) = resume {
        if !resume.starts_with(old_prefix) {
            // An earlier helm's delimited resume inserts exactly its selector
            // between the shared option prefix and the literal tail from Start.
            // Today's needs no case of its own: Start ends its prefix at the
            // placeholder there, before the tail, and Resume shares it.
            let (options, tail) = old_prefix.split_at(trust_end);
            let shares_delimited_boundary = !tail.is_empty()
                && resume
                    .strip_prefix(options)
                    .and_then(|rest| rest.strip_suffix(&farhelm_slot))
                    .and_then(|rest| rest.strip_suffix(tail))
                    .zip(resume_arguments(selection.harness))
                    .is_some_and(|(actual, expected)| {
                        actual
                            .iter()
                            .map(String::as_str)
                            .eq(expected.iter().copied())
                    });
            if !shares_delimited_boundary {
                return Err("cannot change folder trust because the session's saved resume command doesn't match its start command".into());
            }
        }
        resume.splice(
            trust_start..trust_end,
            new_words.iter().map(|word| (*word).to_string()),
        );
    }
    start.splice(
        trust_start..trust_end,
        new_words.iter().map(|word| (*word).to_string()),
    );
    selection.workspace_trust = trust;
    Ok(launch)
}

/// What an agent type's resume command adds to its start command to select
/// the captured conversation, or `None` for an agent type Farhelm cannot
/// resume from the command line: OpenCode, the plain shells, and a
/// directly integrated agent, which resumes through its protocol instead.
///
/// These follow the start-command options and come before `{farhelm_args}` and
/// any Custom `--` tail (R-DHX8N), so an end-of-options marker cannot turn the
/// selector into an operand. Goose's `session` subcommand is already in Start.
fn resume_arguments(harness: LaunchHarness) -> Option<&'static [&'static str]> {
    match harness {
        LaunchHarness::Claude => Some(&["--resume", CONVERSATION_PLACEHOLDER]),
        LaunchHarness::Codex => Some(&["resume", CONVERSATION_PLACEHOLDER]),
        LaunchHarness::Muse => Some(&["resume", CONVERSATION_PLACEHOLDER]),
        LaunchHarness::Goose => Some(&["--resume", "--session-id", CONVERSATION_PLACEHOLDER]),
        LaunchHarness::Pi => Some(&["--session", CONVERSATION_PLACEHOLDER]),
        LaunchHarness::Omp | LaunchHarness::GrokBuild => {
            Some(&["--resume", CONVERSATION_PLACEHOLDER])
        }
        LaunchHarness::Antigravity => Some(&["--conversation", CONVERSATION_PLACEHOLDER]),
        LaunchHarness::Cursor
        | LaunchHarness::Grok
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// Resolve a one-time conversation start while leaving the ordinary launch unchanged.
///
/// Reporting harnesses use their composed resume command directly.
/// OpenCode has a separate selector only for this start. Adding it to
/// `resume_arguments` would incorrectly offer ordinary Restart afterwards.
/// Older stored Muse launches also retain their missing resume command; named
/// start still works without backfilling an ordinary Restart command.
pub(crate) fn named_start(
    launch: &SessionLaunch,
    value: String,
) -> Result<farhelm_proto::NamedConversationStart, String> {
    let selection = launch
        .agent_selection()
        .ok_or_else(|| "a conversation selector is only offered for agent launches".to_string())?;
    // A stored launch can predate this helm's admission check.
    selection.harness.require_offered()?;
    if !selection.harness.offers_named_conversation() {
        return Err("this agent does not offer a named conversation start".into());
    }
    farhelm_proto::conversation::validate_launch_conversation(selection.harness, &value)?;
    // A directly integrated agent loads the conversation over its protocol:
    // the start command stays as it is, and the selector travels beside it.
    if launch.resumable_without_cli_template() {
        return Ok(farhelm_proto::NamedConversationStart {
            conversation: value,
            argv: launch.start_argv()?,
        });
    }
    // The resume command exactly as the supervisor's integration snapshot
    // derives it (`IntegrationSnapshot::of`), so the helm offers the same
    // named start the supervisor would fill.
    let argv = if let Some(template) = launch.resume_argv().ok().flatten() {
        farhelm_proto::session_launch::fill_named_resume_argv(Some(&template), &value)?
    } else {
        let suffix: &[&str] = match selection.harness {
            // Existing launches are not migrated when Muse gains capture.
            LaunchHarness::Muse => &["resume"],
            LaunchHarness::OpenCode => &["--session"],
            LaunchHarness::Cursor
            | LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => {
                return Err("this agent launch has no resume command".into());
            }
        };
        let mut argv = launch.start_argv()?;
        let marker = argv
            .iter()
            .position(|arg| arg == FARHELM_ARGS_PLACEHOLDER)
            .ok_or_else(|| "agent start has no Farhelm argument slot".to_string())?;
        argv.splice(
            marker..marker,
            suffix
                .iter()
                .map(|word| word.to_string())
                .chain(std::iter::once(value.clone())),
        );
        argv
    };
    Ok(farhelm_proto::NamedConversationStart {
        conversation: value,
        argv,
    })
}

/// Give a test session an offered built-in's bare program and
/// `{farhelm_args}`, with no resume command. Keep the selection exactly as
/// given, even if the compiler would normalize or refuse its options.
#[cfg(test)]
pub(crate) fn test_agent_launch(selection: LaunchSelection) -> SessionLaunch {
    let start = vec![
        program(selection.harness).to_string(),
        FARHELM_ARGS_PLACEHOLDER.to_string(),
    ];
    SessionLaunch::Agent {
        custom_reporting: None,
        selection,
        start,
        resume: None,
    }
}

/// The literal program resolved on the host's PATH. A shell session uses the
/// ordinary program lookup, including when a launcher wrapper is present.
fn program(harness: LaunchHarness) -> &'static str {
    match harness {
        LaunchHarness::ClaudeDirect => unreachable!("the adapter has a single shared command"),
        LaunchHarness::Codex | LaunchHarness::CodexDirect => "codex",
        LaunchHarness::Claude => "claude",
        LaunchHarness::Muse => "muse",
        LaunchHarness::Cursor | LaunchHarness::Grok => {
            unreachable!("retired harnesses cannot be compiled")
        }
        LaunchHarness::OpenCode => "opencode",
        LaunchHarness::Goose => "goose",
        LaunchHarness::Pi => "pi",
        LaunchHarness::Omp => "omp",
        LaunchHarness::GrokBuild => "grok",
        LaunchHarness::Antigravity | LaunchHarness::AntigravityAcp => "agy",
        LaunchHarness::Bash => "bash",
        LaunchHarness::Zsh => "zsh",
        LaunchHarness::Custom => unreachable!("the built-in compiler has no catalog command"),
    }
}

/// Reject unsupported explicit choices without inventing a required model.
///
/// Only offered built-ins reach argv composition. The catalog constrains
/// an entered model and effort. An omitted model leaves the choice to the
/// harness when it starts.
fn validate_selection(selection: &LaunchSelection) -> Result<(), String> {
    selection.harness.require_offered()?;
    selection.validate_guarded_reviewer()?;
    if selection.harness.uses_custom_catalog() || selection.custom_agent.is_some() {
        return Err("a custom agent needs a helm catalog entry".into());
    }
    let effort = selection
        .effort
        .as_ref()
        .map(|value| {
            value
                .known()
                .ok_or_else(|| format!("unknown built-in effort {}", value.as_cli_arg()))
        })
        .transpose()?;
    // Shape only: `compile` adds the size limits, which a copy of a stored
    // launch is exempt from.
    farhelm_proto::check_wrapper_prefix_shape(selection.wrapper_prefix.as_deref())?;
    if let Some(container) = &selection.container {
        if selection.harness.requires_claude_consent() {
            return Err("Claude (Farhelm) can't run in a container.".into());
        }
        container.validate()?;
    }
    farhelm_proto::check_permission_flags(
        selection.permissions,
        selection.permission_flags.as_deref(),
    )?;
    if let Some(words) = &selection.permission_flags {
        for word in words {
            if farhelm_proto::session_launch::is_reserved_placeholder(word) {
                return Err("custom permission flags cannot contain Farhelm placeholders".into());
            }
        }
        validate_custom_options(selection.harness, words)?;
    }
    if selection.workspace_trust.is_some() && !selection.harness.offers_workspace_trust() {
        return Err("workspace trust is not offered by this harness".to_string());
    }
    if let Some(model) = &selection.model {
        if !selection.harness.offers_model() {
            if !selection.harness.is_shell() {
                return Err(format!(
                    "{} does not currently expose a verified model choice",
                    selection.harness.display_name()
                ));
            }
            return Err("a shell session does not accept a model choice".to_owned());
        }
        // Agent create shares this refusal with the launcher. An empty --model is itself
        // invalid, and omitting the flag can keep a template's model (R-64YSH).
        selection
            .harness
            .validate_builtin_model_id(model)
            .map_err(|reason| {
                format!("{reason} On the command line, --model default uses the agent's default.")
            })?;
        // Ownership and effort are the catalog's facts about the harness's
        // own spelling of the model, not the raw text: a bare OpenCode name
        // can equal another harness's catalog id (`LaunchHarness::
        // catalog_model_id`). The messages below keep the text as typed.
        let catalog_id = selection.harness.catalog_model_id(model);
        // A harness that borrows another's rows (`LaunchHarness::
        // model_catalog`) is checked against those rows.
        let mut known = CATALOG.iter().filter(|entry| entry.id == catalog_id);
        if let Some(known) = known
            .clone()
            .find(|entry| entry.harness == selection.harness.model_catalog())
        {
            if let Some(effort) = effort
                && !known.efforts.contains(&effort)
            {
                return Err(format!(
                    "Farhelm's released offering for model {model:?} does not include effort {:?}",
                    effort
                ));
            }
        } else if known.any(|entry| entry.latest) {
            // Retaining an older entry must preserve custom uses of its spelling.
            return Err(format!(
                "model {model:?} belongs to a different harness than {:?}",
                selection.harness
            ));
        }
    }
    if let Some(effort) = effort
        && !harness_efforts(selection.harness).contains(&effort)
    {
        return Err(format!(
            "Farhelm's released {:?} offering does not include effort {:?}",
            selection.harness, effort
        ));
    }
    // The harness default (`None`) is always accepted; which explicit modes
    // each harness offers is `LaunchHarness::offers_permission`'s table, the
    // same one the desktop app offers buttons from.
    if let Some(permission) = selection.permissions
        && !selection.harness.offers_permission(permission)
    {
        return Err(format!(
            "the {permission:?} permission is not offered by this harness"
        ));
    }
    Ok(())
}

/// OpenCode 2.x takes the interactive model through configuration (R-0G9ZE). Only the
/// target process after the login shell and wrapper can see whether supplying
/// it would discard existing settings, including explicit permission denials.
/// `${name+x}` checks even an empty setting without expanding its contents.
/// Keep the script fixed. The JSON and the complete command are positional
/// arguments so neither a custom model nor a later prompt becomes shell code.
const OPENCODE_MODEL_GUARD: &str = concat!(
    r#"if [ "${OPENCODE_CONFIG_CONTENT+x}" = x ]; then "#,
    r#"printf '%s\n' 'Farhelm could not start OpenCode. OPENCODE_CONFIG_CONTENT is already set.' "#,
    r#"'Leave Model blank, or unset it only if those settings apply elsewhere.' >&2; "#,
    r#"exit 1; fi; export OPENCODE_CONFIG_CONTENT="$1"; shift; exec "$@""#,
);

/// Put these literal words immediately before the program. The fixed `$0`
/// leaves the model-only JSON in `$1` and names the launcher in exec errors.
/// [`validate_selection`] has already checked the provider, so only qualification remains.
fn opencode_model_guard(model: &str) -> [String; 5] {
    let qualified = LaunchHarness::OpenCode.catalog_model_id(model);
    let json = serde_json::json!({ "model": qualified }).to_string();
    // OpenCode can substitute tokens such as `{env:NAME}` in configuration
    // text. Only the object's opening brace is syntax. Escape every other
    // one after serialization so JSON decoding recovers the exact name.
    let config = format!("{{{}", json[1..].replace('{', r"\u007b"));
    [
        "/bin/sh".into(),
        "-c".into(),
        OPENCODE_MODEL_GUARD.into(),
        "farhelm-opencode".into(),
        config,
    ]
}

fn harness_efforts(harness: LaunchHarness) -> &'static [LaunchEffort] {
    match harness {
        LaunchHarness::Codex | LaunchHarness::CodexDirect => CODEX_EFFORTS,
        LaunchHarness::Claude | LaunchHarness::ClaudeDirect => CLAUDE_EFFORTS,
        LaunchHarness::Muse => MUSE_EFFORTS,
        LaunchHarness::Cursor | LaunchHarness::Grok => &[],
        LaunchHarness::OpenCode => OPENCODE_EFFORTS,
        LaunchHarness::Goose => GOOSE_EFFORTS,
        LaunchHarness::Pi => PI_EFFORTS,
        LaunchHarness::Omp => OMP_EFFORTS,
        LaunchHarness::GrokBuild
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => &[],
        LaunchHarness::Antigravity | LaunchHarness::AntigravityAcp => ANTIGRAVITY_EFFORTS,
    }
}

#[cfg(test)]
mod tests {
    /// The supervisor checks the wrapped command before filling the adapter slot.
    /// Neither permission mode may put policy or a Claude CLI option in that command.
    #[test]
    fn claude_direct_keeps_policy_in_the_selection() {
        for permission in [
            super::LaunchPermission::Guarded,
            super::LaunchPermission::Yolo,
        ] {
            let mut choice = selection(LaunchHarness::ClaudeDirect);
            choice.model = Some("claude-opus-5-6".into());
            choice.effort = Some(LaunchEffort::High.into());
            choice.permissions = Some(permission);
            choice.workspace_trust = Some(true);
            choice.wrapper_prefix = Some(vec!["wrap".into()]);
            assert_eq!(
                super::compile(choice.clone()).unwrap(),
                super::SessionLaunch::Agent {
                    selection: choice,
                    custom_reporting: None,
                    start: ["wrap", "node", "--", "{claude_adapter}"]
                        .map(String::from)
                        .to_vec(),
                    resume: None,
                }
            );
        }
    }

    /// A named start uses one literal selector and never changes saved choices.
    /// Pin every offering harness so a new resume form cannot silently make
    /// later Clone reuse the one-time conversation or widen ordinary Restart.
    /// A directly integrated agent's selector never enters argv: its named
    /// start keeps the start command and carries the selector for the
    /// supervisor to open over the protocol.
    #[test]
    fn named_start_uses_resume_argv_without_storing_the_selector() {
        for harness in LaunchHarness::BUILT_INS {
            let launch = super::compile(selection(*harness)).unwrap();
            let before = launch.clone();
            let named = super::named_start(&launch, "named-target".into());
            if !harness.offers_named_conversation() {
                assert!(named.is_err(), "{harness:?}");
                continue;
            }
            let named = named.unwrap();
            assert_eq!(launch, before);
            assert_eq!(named.conversation, "named-target");
            match harness.agent_kind().stream_kind() {
                StreamKind::Grid => {}
                StreamKind::DirectAgent => {
                    assert_eq!(named.argv, launch.start_argv().unwrap(), "{harness:?}");
                    continue;
                }
            }
            assert_eq!(
                named
                    .argv
                    .iter()
                    .filter(|arg| *arg == "named-target")
                    .count(),
                1
            );
            assert!(!named.argv.iter().any(|arg| arg == "{conversation}"));
            assert!(
                !launch
                    .start_argv()
                    .unwrap()
                    .contains(&"named-target".into())
            );
            if let Some(resume) = launch.resume_argv().unwrap() {
                let expected: Vec<String> = resume
                    .into_iter()
                    .map(|arg| {
                        if arg == "{conversation}" {
                            "named-target".into()
                        } else {
                            arg
                        }
                    })
                    .collect();
                assert_eq!(named.argv, expected, "{harness:?}");
            } else {
                assert_eq!(*harness, LaunchHarness::OpenCode);
                let index = named
                    .argv
                    .iter()
                    .position(|word| word == "--session")
                    .unwrap();
                assert_eq!(named.argv[index + 1], "named-target");
                assert_eq!(
                    harness.named_conversation_capture(),
                    farhelm_proto::NamedConversationCapture::Never
                );
            }
        }
    }

    /// Stored Muse launches gain the derived kind without gaining a saved
    /// resume command. Their one-time named start must still work, preserve
    /// wrapper and permission choices, and leave ordinary Restart unavailable:
    /// the launch keeps no resume command, which the supervisor's Restart offer
    /// turns into "no resume command" (its
    /// `helm_shaped_launches_get_the_restart_the_helm_composed_for`).
    #[test]
    fn older_muse_launches_keep_named_start_without_backfilling_resume() {
        let mut input = selection(LaunchHarness::Muse);
        input.wrapper_prefix = Some(vec!["env".into(), "WRAPPED=yes".into()]);
        let mut launch = super::compile(input).expect("Muse compiles");
        let SessionLaunch::Agent { resume, .. } = &mut launch else {
            panic!("agent launch");
        };
        *resume = None;
        let original = launch.clone();
        assert_eq!(launch.agent_kind(), AgentKind::Muse);
        let named = super::named_start(&launch, "saved-id".into()).expect("old named start works");
        assert_eq!(
            named.argv,
            [
                "env",
                "WRAPPED=yes",
                "muse",
                "--permission-profile",
                ":auto-review",
                "resume",
                "saved-id",
                FARHELM_ARGS_PLACEHOLDER
            ]
        );
        assert_eq!(launch, original);
        assert_eq!(launch.resume_argv().expect("valid launch"), None);
        // The supervisor test that pins this launch's Restart offer builds it
        // with no custom reporting choice; this holds the helm's half to that.
        assert_eq!(launch.custom_reporting(), None);
    }

    /// User text must not become an option or a second placeholder pass.
    /// Unknown ids remain valid launch arguments; Farhelm does not inspect
    /// vendor stores, and relative session files resolve in the session folder.
    #[test]
    fn named_start_refuses_flag_and_placeholder_inputs() {
        let launch = super::compile(selection(LaunchHarness::Codex)).unwrap();
        for invalid in [
            "",
            "-bad",
            "two words",
            "{cwd}",
            "{conversation}",
            "{farhelm_args}",
            "{codex:trusted-cwd}",
            "{codex:untrusted-cwd}",
            "codex:bad",
            "omp:bad",
            "a\0b",
            "a'b",
        ] {
            assert!(
                super::named_start(&launch, invalid.into()).is_err(),
                "{invalid:?}"
            );
        }
        for harness in [LaunchHarness::Pi, LaunchHarness::Omp] {
            let launch = super::compile(selection(harness)).unwrap();
            assert!(super::named_start(&launch, "~/session.jsonl".into()).is_err());
            assert!(super::named_start(&launch, "relative/session.jsonl".into()).is_ok());
        }
        assert!(
            super::named_start(&SessionLaunch::plain_command("echo hello"), "id".into()).is_err()
        );
    }

    /// Specified (R-Q5V18, R-5JQT6): a named start puts a Pi or OMP session file's path of up to 4096 bytes whole into the
    /// command, and refuses a longer one. An ID of another agent is refused over 128 bytes.
    ///
    /// A template can supply the agent after the relay check (R-MT5QX), so exercise the helm's
    /// own length and field-name refusals.
    #[test]
    fn named_start_holds_ids_and_session_files_to_their_own_limits() {
        for (harness, field, limit) in [
            (LaunchHarness::Pi, "session file path", 4096),
            (LaunchHarness::Omp, "session file path", 4096),
            (LaunchHarness::Goose, "session ID", 128),
            (LaunchHarness::OpenCode, "session ID", 128),
            (LaunchHarness::Claude, "conversation ID", 128),
            (LaunchHarness::AntigravityAcp, "conversation ID", 128),
        ] {
            let launch = super::compile(selection(harness)).unwrap();
            let longest = "p".repeat(limit);
            let named = super::named_start(&launch, longest.clone()).expect("at the limit");
            assert_eq!(named.conversation, longest, "{harness:?}");
            if harness.named_conversation_is_file() {
                assert!(
                    named.argv.contains(&longest),
                    "{harness:?}: {:?}",
                    named.argv
                );
            }
            let reason = super::named_start(&launch, longest + "p").unwrap_err();
            assert!(reason.starts_with(field), "{harness:?}: {reason}");
            assert!(
                reason.contains(&format!("the limit is {limit}")),
                "{harness:?}: {reason}"
            );
        }
    }

    /// Custom replaces only the permission slot, with identical word boundaries
    /// in fresh and resume argv. It remains YOLO even for flags that name a
    /// guarded vendor mode; Farhelm intentionally does not interpret them.
    #[test]
    fn custom_permission_words_replace_flags_on_every_supported_harness() {
        for (harness, prefix, suffix) in [
            (LaunchHarness::Claude, vec!["claude"], "--resume"),
            (LaunchHarness::Codex, vec!["codex"], "resume"),
            (
                LaunchHarness::GrokBuild,
                vec!["grok", "--no-leader"],
                "--resume",
            ),
            (LaunchHarness::Muse, vec!["muse"], "resume"),
            (LaunchHarness::Antigravity, vec!["agy"], "--conversation"),
            (LaunchHarness::Omp, vec!["omp"], "--resume"),
        ] {
            let words = vec!["--mode".into(), "ask me".into(), "$HOME".into()];
            let mut input = selection(harness);
            input.permissions = Some(LaunchPermission::Custom);
            input.permission_flags = Some(words.clone());
            let launch = super::compile(input.clone()).unwrap();
            assert_eq!(launch.yolo(), Some(true), "{harness:?} is always YOLO");
            assert_eq!(launch.agent_selection(), Some(&input));
            let SessionLaunch::Agent { start, resume, .. } = &launch else {
                panic!("agent")
            };
            let mut expected: Vec<String> = prefix.into_iter().map(str::to_string).collect();
            expected.extend(words);
            let mut resumed = expected.clone();
            expected.push(FARHELM_ARGS_PLACEHOLDER.into());
            assert_eq!(*start, expected, "{harness:?} fresh");
            resumed.extend([
                suffix.into(),
                CONVERSATION_PLACEHOLDER.into(),
                FARHELM_ARGS_PLACEHOLDER.into(),
            ]);
            assert_eq!(*resume, Some(resumed), "{harness:?} resume");
            let restored: SessionLaunch =
                serde_json::from_str(&serde_json::to_string(&launch).unwrap()).unwrap();
            assert_eq!(restored, launch);
        }
    }

    /// Admission refuses malformed relationships and every supervisor token,
    /// so a user word cannot become a later Farhelm substitution pass.
    #[test]
    fn custom_permissions_refuse_unsupported_modes_and_placeholder_words() {
        for harness in [
            LaunchHarness::Goose,
            LaunchHarness::Pi,
            LaunchHarness::OpenCode,
        ] {
            let mut input = selection(harness);
            input.permissions = Some(LaunchPermission::Custom);
            input.permission_flags = Some(vec!["--mode".into()]);
            assert!(super::compile(input).is_err(), "{harness:?}");
        }
        let mut input = selection(LaunchHarness::Codex);
        input.permissions = Some(LaunchPermission::Custom);
        assert!(super::compile(input.clone()).is_err());
        input.permission_flags = Some(vec![]);
        assert!(super::compile(input.clone()).is_err());
        for placeholder in [
            "{cwd}",
            "{conversation}",
            "{farhelm_args}",
            "{codex:trusted-cwd}",
            "{codex:untrusted-cwd}",
        ] {
            input.permission_flags = Some(vec![placeholder.into()]);
            assert!(
                super::compile(input.clone())
                    .unwrap_err()
                    .contains("placeholders"),
                "{placeholder}"
            );
        }
        input.permissions = Some(LaunchPermission::Guarded);
        input.permission_flags = Some(vec!["--mode".into()]);
        assert!(super::compile(input).is_err());
    }
    use super::{CATALOG, normalize_selection};
    use farhelm_proto::{
        AgentKind, SessionLaunch, StreamKind,
        launch::{LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection},
        session_launch::{CONVERSATION_PLACEHOLDER, FARHELM_ARGS_PLACEHOLDER},
    };
    use std::collections::{BTreeMap, BTreeSet};

    /// A wrapper implements these literal flags. Keep the ordinary launch reusable and put the one-time
    /// conversation only in the argv used for the named start.
    #[farhelm_testtrace::test]
    fn custom_agent_compiler_pins_the_wrapper_contract() {
        const CONTRACT: &str =
            "website/src/content/docs/docs/agents/custom-agent-contract.md, Contract changelog";
        let registration = farhelm_proto::custom_agents::CustomAgent {
            id: "acme-code".into(),
            display_name: "Acme Code".into(),
            command: "~/bin/acme-code".into(),
            supports_resumption: true,
            supports_reporting: false,
        };
        let mut input = selection(LaunchHarness::Custom);
        input.custom_agent = Some(registration.id.clone());
        input.wrapper_prefix = Some(vec!["exec".into()]);
        input.model = Some("fast-v2".into());
        input.effort = Some(farhelm_proto::LaunchEffortValue::Custom("deep_work".into()));
        let launch = super::compile_custom(input.clone(), &registration).expect(CONTRACT);
        assert_eq!(launch.yolo(), Some(true), "{CONTRACT}");
        assert_eq!(launch.custom_reporting(), Some(false), "{CONTRACT}");
        assert_eq!(
            launch.start_argv().unwrap(),
            [
                "exec",
                "~/bin/acme-code",
                "--model",
                "fast-v2",
                "--effort",
                "deep_work",
                "{farhelm_args}"
            ],
            "{CONTRACT}"
        );
        assert_eq!(
            launch.resume_argv().unwrap().unwrap(),
            [
                "exec",
                "~/bin/acme-code",
                "--model",
                "fast-v2",
                "--effort",
                "deep_work",
                "--resume",
                "{conversation}",
                "{farhelm_args}"
            ],
            "{CONTRACT}"
        );
        let named = super::named_start(&launch, "conv-1".into()).expect(CONTRACT);
        assert_eq!(
            named.argv,
            [
                "exec",
                "~/bin/acme-code",
                "--model",
                "fast-v2",
                "--effort",
                "deep_work",
                "--resume",
                "conv-1",
                "{farhelm_args}"
            ],
            "{CONTRACT}"
        );

        let launch_only = farhelm_proto::custom_agents::CustomAgent {
            supports_resumption: false,
            supports_reporting: true,
            ..registration.clone()
        };
        input.model = Some(String::new());
        input.effort = None;
        let bare = super::compile_custom(input.clone(), &launch_only).expect(CONTRACT);
        assert_eq!(
            bare.start_argv().unwrap(),
            ["exec", "~/bin/acme-code", "{farhelm_args}"],
            "{CONTRACT}"
        );
        assert!(bare.resume_argv().unwrap().is_none(), "{CONTRACT}");
        assert!(
            super::named_start(&bare, "conv-1".into()).is_err(),
            "{CONTRACT}"
        );
        assert!(
            bare.validate_initial_prompt(Some("hello"), false).is_err(),
            "{CONTRACT}"
        );

        input.permissions = Some(LaunchPermission::Guarded);
        assert!(
            super::compile_custom(input.clone(), &registration).is_err(),
            "{CONTRACT}"
        );
        input.permissions = None;
        input.model = Some("not one token".into());
        assert!(
            super::compile_custom(input, &registration).is_err(),
            "{CONTRACT}"
        );
    }

    /// A family lookup needs one current row per harness. Duplicate IDs make
    /// effort validation depend on table order. Even an older row for a retired
    /// harness would let an exact ID select it.
    #[test]
    fn each_catalog_family_has_one_latest_per_harness() {
        let mut ids = BTreeSet::new();
        let mut families = BTreeMap::new();
        for model in CATALOG {
            assert!(!model.harness.is_retired(), "retired agent: {model:?}");
            assert!(
                ids.insert((model.harness, model.id)),
                "duplicate model: {model:?}"
            );
            assert!(!model.family.is_empty(), "unnamed family: {model:?}");
            let latest = families.entry((model.harness, model.family)).or_insert(0);
            *latest += usize::from(model.latest);
        }
        for ((harness, family), latest) in families {
            assert_eq!(latest, 1, "{harness:?} {family}");
        }
    }

    /// Before the catalog arrives the launcher must recognize all and only the words it will later resolve.
    #[test]
    fn catalog_families_match_the_launchers_reserved_words() {
        let catalog_families: BTreeSet<_> = CATALOG.iter().map(|model| model.family).collect();
        let reserved = farhelm_proto::launcher::CATALOG_FAMILIES;
        assert_eq!(catalog_families, reserved.iter().copied().collect());
        assert_eq!(catalog_families.len(), reserved.len());
    }

    /// The shorthand follows Grok 4.6 on every offering, and the older ID stays in the same family.
    #[test]
    fn grok_family_keeps_the_older_id_and_uses_its_successor() {
        let catalog = super::launcher_catalog();
        for (harness, prefix) in [
            (LaunchHarness::Goose, "x-ai"),
            (LaunchHarness::Pi, "x-ai"),
            (LaunchHarness::Omp, "x-ai"),
            (LaunchHarness::OpenCode, "opencode"),
        ] {
            for (version, latest) in [("4.5", false), ("4.6", true)] {
                let id = format!("{prefix}/grok-{version}");
                let model = catalog
                    .iter()
                    .find(|model| model.harness == harness && model.id == id)
                    .unwrap_or_else(|| panic!("{harness:?} must still offer {id}"));
                assert_eq!(model.family, "grok", "{model:?}");
                assert_eq!(model.latest, latest, "{model:?}");
                assert_eq!(model.matches_family_word("GrOk"), latest, "{model:?}");
            }
        }
    }

    /// Registering an older name preserves the efforts 0.41.0 accepted on its
    /// original harness and preserves a deliberate custom selection on another one.
    #[test]
    fn an_older_astra_keeps_its_efforts_and_custom_claude_spelling() {
        for effort in [LaunchEffort::Low, LaunchEffort::Medium, LaunchEffort::High] {
            let codex = compile(LaunchSelection {
                model: Some("gpt-6-astra".into()),
                effort: Some(effort.into()),
                ..selection(LaunchHarness::Codex)
            })
            .unwrap();
            assert_eq!(codex.selection.effort, Some(effort.into()));
        }
        let claude = compile(LaunchSelection {
            model: Some("gpt-6-astra".into()),
            ..selection(LaunchHarness::Claude)
        })
        .unwrap();
        assert!(
            shell_words::split(&claude.invocation)
                .unwrap()
                .windows(2)
                .any(|args| args == ["--model", "gpt-6-astra"])
        );
    }

    /// Keep the original launch alongside the displayed command. Only the
    /// former can tell us whether the argument slot survived compilation.
    #[derive(Debug)]
    struct Compiled {
        launch: SessionLaunch,
        invocation: String,
        agent_kind: AgentKind,
        selection: LaunchSelection,
        resume_template: Option<Vec<String>>,
    }

    /// [`super::compile`], viewed as a [`Compiled`].
    fn compile(selection: LaunchSelection) -> Result<Compiled, String> {
        let launch = super::compile(selection)?;
        let SessionLaunch::Agent {
            selection,
            start: _,
            resume,
            ..
        } = &launch
        else {
            panic!("compile always makes an agent launch");
        };
        let without_args = |argv: &[String]| -> Vec<String> {
            argv.iter()
                .filter(|element| *element != FARHELM_ARGS_PLACEHOLDER)
                .cloned()
                .collect()
        };
        Ok(Compiled {
            invocation: launch.display_command(),
            agent_kind: launch.agent_kind(),
            selection: selection.clone(),
            resume_template: resume.as_deref().map(without_args),
            launch,
        })
    }

    /// Spec: every agent type's composed start command ends in
    /// `{farhelm_args}`; an agent type with conversation reporting also gets
    /// a resume command, which is the start command, that type's resume
    /// selector with `{conversation}`, then `{farhelm_args}`. OpenCode and the
    /// shells get none. Every composed launch passes the launch rules.
    /// Directly integrated agent types are skipped: they take no
    /// `{farhelm_args}` and resume over their protocol
    /// (`antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data`).
    ///
    /// Why: R-Q5K2X and R-DMGBE have Farhelm compose both commands from the
    /// same choices and Restart run the resume command as composed.
    /// None of these launches has Custom flags, so `{farhelm_args}` stands
    /// last (R-DHX8N), as it does in converted sessions (R-KXBBT). A bare `--`
    /// in Custom flags is `custom_delimiter_keeps_every_farhelm_argument_in_options`'s.
    #[farhelm_testtrace::test]
    fn every_agent_type_composes_start_and_resume_with_farhelm_args() {
        for harness in LaunchHarness::BUILT_INS.iter().copied() {
            match harness.agent_kind().stream_kind() {
                StreamKind::Grid => {}
                StreamKind::DirectAgent => continue,
            }
            let launch = super::compile(selection(harness)).expect("default compiles");
            launch
                .validate_new()
                .expect("a composed launch passes the rules");
            let SessionLaunch::Agent { start, resume, .. } = &launch else {
                panic!("an agent launch");
            };
            assert_eq!(
                start.last().map(String::as_str),
                Some(FARHELM_ARGS_PLACEHOLDER),
                "{harness:?}"
            );
            let suffix: Option<&[&str]> = match harness {
                LaunchHarness::Claude => Some(&["--resume"]),
                LaunchHarness::Codex => Some(&["resume"]),
                LaunchHarness::Muse => Some(&["resume"]),
                LaunchHarness::Goose => Some(&["--resume", "--session-id"]),
                LaunchHarness::Pi => Some(&["--session"]),
                LaunchHarness::Omp | LaunchHarness::GrokBuild => Some(&["--resume"]),
                LaunchHarness::Antigravity => Some(&["--conversation"]),
                LaunchHarness::Cursor | LaunchHarness::Grok => {
                    unreachable!("retired agent in the built-in choices")
                }
                LaunchHarness::OpenCode | LaunchHarness::Bash | LaunchHarness::Zsh => None,
                LaunchHarness::AntigravityAcp
                | LaunchHarness::ClaudeDirect
                | LaunchHarness::CodexDirect => {
                    unreachable!("direct agents are skipped above")
                }
                LaunchHarness::Custom => unreachable!("only built-in choices are in this matrix"),
            };
            let expected = suffix.map(|suffix| {
                let mut resume = start[..start.len() - 1].to_vec();
                resume.extend(suffix.iter().map(|element| element.to_string()));
                resume.push(CONVERSATION_PLACEHOLDER.to_string());
                resume.push(FARHELM_ARGS_PLACEHOLDER.to_string());
                resume
            });
            assert_eq!(resume, &expected, "{harness:?}");
        }
    }

    /// The app server takes both permission modes over the protocol. Only
    /// the trust override belongs in argv, and a copied session must gain
    /// or lose it without a terminal argument slot or a resume command.
    #[farhelm_testtrace::test]
    fn codex_direct_compiles_and_replaces_only_the_trust_override() {
        for permission in [LaunchPermission::Guarded, LaunchPermission::Yolo] {
            let draft = LaunchSelection {
                model: Some("gpt-6-astra".into()),
                effort: Some(LaunchEffort::High.into()),
                permissions: Some(permission),
                wrapper_prefix: Some(vec!["with-proxy".into(), "--".into()]),
                ..selection(LaunchHarness::CodexDirect)
            };
            let launch = super::compile(draft.clone()).unwrap();
            let mut words = vec![
                "with-proxy",
                "--",
                "codex",
                "--no-daemon",
                "app-server",
                "--listen",
                "stdio://",
            ];
            assert_eq!(launch.start_argv().unwrap(), words);
            assert_eq!(launch.resume_argv().unwrap(), None);
            assert_eq!(launch.agent_selection(), Some(&draft));
            let off = super::compile(LaunchSelection {
                workspace_trust: Some(false),
                ..draft
            })
            .unwrap();
            assert_eq!(off.start_argv().unwrap(), words);
            let trusted = super::with_workspace_trust(launch.clone(), Some(true)).unwrap();
            words.extend(["-c", "{codex:trusted-cwd}"]);
            assert_eq!(trusted.start_argv().unwrap(), words);
            assert_eq!(
                trusted.agent_selection().unwrap().workspace_trust,
                Some(true)
            );
            assert_eq!(
                super::with_workspace_trust(trusted.clone(), None).unwrap(),
                launch
            );

            // A future compiler might add options we don't know how to keep.
            let mut unknown = trusted;
            let SessionLaunch::Agent { start, .. } = &mut unknown else {
                unreachable!()
            };
            start.push("--future-option".into());
            assert!(super::with_workspace_trust(unknown, None).is_err());
        }
    }

    /// A card can outlive either switch. Reuse the same selection throughout
    /// so neither a saved trust bit nor a previous Allow can authorize a
    /// later start. Terminal Claude doesn't need the SDK opt-in.
    #[farhelm_testtrace::test]
    async fn claude_admission_rechecks_both_switches() {
        use crate::sessions::{CreateReq, check_launch_endpoint};
        use crate::workspace_trust::{TrustDestination, normalize_launch_workspace_trust};

        use crate::rest_harness::{FleetBuilder, HostScript};
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "user@build.example",
                HostScript {
                    identity: Some("build".into()),
                    ..Default::default()
                },
            )
            .await;
        let helm = builder.start().await;
        helm.await_refreshed(host).await;
        let mut choice = selection(LaunchHarness::ClaudeDirect);
        choice.workspace_trust = Some(true);
        choice.permissions = Some(super::LaunchPermission::Guarded);
        let launch = super::compile(choice).unwrap();
        let terminal = super::compile(selection(LaunchHarness::Claude)).unwrap();
        check_launch_endpoint(&helm.state, host, &terminal)
            .await
            .unwrap();
        let check = || check_launch_endpoint(&helm.state, host, &launch);
        let consent = |enabled| {
            helm.store
                .update_preferences(crate::store::PreferencePatch {
                    allow_claude_direct: Some(Some(enabled)),
                    ..Default::default()
                })
        };
        assert!(
            check()
                .await
                .unwrap_err()
                .to_string()
                .contains("Allow Claude (Farhelm)")
        );
        consent(true).await.unwrap();
        assert!(
            check()
                .await
                .unwrap_err()
                .to_string()
                .contains("folder trust")
        );
        helm.store.set_claude_trust(true).await.unwrap();
        check().await.unwrap();

        // A recipe must fail even when both switches permit an SSH launch.
        let error = normalize_launch_workspace_trust(
            &helm.state,
            launch.clone(),
            TrustDestination::Disposable,
        )
        .await
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Choose a local or SSH host for Claude (Farhelm)"),
            "{error}"
        );

        // An ordinary host selection can't authorize provisioning either.
        let approved = normalize_launch_workspace_trust(
            &helm.state,
            launch.clone(),
            TrustDestination::HostSettings,
        )
        .await
        .unwrap();
        assert!(approved.pins_approval_cwd());
        let error = CreateReq::for_agent_environment(approved, false, None, None, None)
            .err()
            .expect("recipe accepted");
        assert!(
            error
                .to_string()
                .contains("Choose a local or SSH host for Claude (Farhelm)"),
            "{error}"
        );
        helm.store.set_claude_trust(false).await.unwrap();
        assert!(
            check()
                .await
                .unwrap_err()
                .to_string()
                .contains("folder trust")
        );
        helm.store.set_claude_trust(true).await.unwrap();
        check().await.unwrap();
        consent(false).await.unwrap();
        assert!(
            check()
                .await
                .unwrap_err()
                .to_string()
                .contains("Allow Claude (Farhelm)")
        );
    }

    /// A tokenless endpoint still changes which account pays for the launch.
    /// Both installed-host admission and a new environment's prepared launch
    /// must refuse it for Codex (Farhelm) while terminal Codex remains usable.
    #[farhelm_testtrace::test]
    async fn codex_endpoint_admission_checks_host_and_prepared_environment_launch() {
        use crate::workspace_trust::{TrustDestination, normalize_launch_workspace_trust};

        let helm = crate::rest_harness::idle_helm().await;
        let host = helm
            .store
            .add_ssh_host("user@build.example", None, None)
            .await
            .unwrap();
        let direct = super::compile(selection(LaunchHarness::CodexDirect)).unwrap();
        let terminal = super::compile(selection(LaunchHarness::Codex)).unwrap();
        for configured in [false, true, false] {
            let choices = serde_json::json!({
                "codex": configured.then(|| serde_json::json!({"base_url": "https://codex.example/v1"})),
            });
            helm.store
                .save_host_credentials(host, serde_json::from_value(choices).unwrap(), None)
                .await
                .unwrap();
            for (launch, refuse) in [(&direct, configured), (&terminal, false)] {
                let approved = normalize_launch_workspace_trust(
                    &helm.state,
                    launch.clone(),
                    TrustDestination::Disposable,
                )
                .await
                .unwrap();
                let request = crate::sessions::CreateReq::for_agent_environment(
                    approved, false, None, None, None,
                )
                .unwrap();
                for result in [
                    crate::sessions::check_launch_endpoint(&helm.state, host, launch).await,
                    request.check_environment_endpoint(configured),
                ] {
                    if refuse {
                        let error = result.unwrap_err();
                        assert!(error.to_string().contains("Codex API endpoint"), "{error}");
                    } else {
                        result.unwrap();
                    }
                }
            }
        }
    }

    /// Why: Antigravity (Farhelm) is the first agent type whose choices reach
    /// the agent over its protocol rather than as CLI flags (R-DHX8N, R-5JQT6).
    /// If the compiler wrote `--model` or a resume selector into its argv, `agy
    /// acp` would either refuse them or apply them twice, and a
    /// `{farhelm_args}` tail would hand a protocol speaker hook arguments it
    /// cannot use.
    ///
    /// Specified: the launch is `agy acp`, after any wrapper prefix; YOLO adds
    /// `--dangerously-skip-permissions` and Guarded adds nothing; model and
    /// effort stay in the stored selection only; there is no resume command
    /// and no `{farhelm_args}`, yet the launch counts as resumable and a named
    /// start keeps the same argv (the conversation goes over the protocol).
    #[farhelm_testtrace::test]
    fn antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data() {
        let guarded = super::compile(LaunchSelection {
            model: Some("gemini-4-neon".into()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Guarded),
            ..selection(LaunchHarness::AntigravityAcp)
        })
        .expect("a Guarded ACP launch compiles");
        guarded
            .validate_new()
            .expect("a composed direct launch passes the rules");
        assert_eq!(guarded.start_argv().unwrap(), ["agy", "acp"]);
        assert_eq!(guarded.resume_argv().unwrap(), None);
        assert!(guarded.has_resume());
        let stored = guarded.agent_selection().unwrap();
        assert_eq!(stored.model.as_deref(), Some("gemini-4-neon"));
        assert_eq!(stored.effort, Some(LaunchEffort::High.into()));

        let yolo = super::compile(LaunchSelection {
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: Some(vec!["with-proxy".into(), "--".into()]),
            ..selection(LaunchHarness::AntigravityAcp)
        })
        .expect("a wrapped YOLO ACP launch compiles");
        assert_eq!(
            yolo.start_argv().unwrap(),
            [
                "with-proxy",
                "--",
                "agy",
                "acp",
                "--dangerously-skip-permissions"
            ]
        );

        let named = super::named_start(&guarded, "conversation-1".into())
            .expect("a direct launch starts a named conversation over its protocol");
        assert_eq!(named.argv, ["agy", "acp"]);
    }

    /// Both shells resolve as bare PATH programs in the existing terminal.
    /// Model, permission and resume flags would alter the shell's invocation.
    #[test]
    fn shell_launches_compile_to_plain_programs_with_no_permission_mode() {
        for (harness, program) in [(LaunchHarness::Bash, "bash"), (LaunchHarness::Zsh, "zsh")] {
            let input = selection(harness);
            let launch = super::compile(input.clone()).expect("plain shell compiles");
            assert_eq!(launch.agent_kind(), farhelm_proto::AgentKind::Generic);
            assert_eq!(
                launch.start_argv().unwrap(),
                [program, FARHELM_ARGS_PLACEHOLDER]
            );
            assert_eq!(launch.agent_selection().unwrap().permissions, None);
            assert!(launch.resume_argv().unwrap().is_none());
            assert_eq!(launch.yolo(), Some(false));
            assert!(
                super::compile(LaunchSelection {
                    model: Some("custom-model".into()),
                    ..input.clone()
                })
                .is_err(),
                "unsupported options are refused before argv composition"
            );
            assert!(
                super::compile(LaunchSelection {
                    permissions: Some(LaunchPermission::Yolo),
                    ..input
                })
                .is_err()
            );
        }
    }

    /// A wrapper belongs to the stored launch, so every way to start that
    /// launch must preserve its raw spelling ahead of the program and its arguments.
    /// Goose is the sensitive case: its environment-setting `env` executable
    /// is part of the command being wrapped, not a replacement for the prefix.
    /// Shells still use the wrapper for a fresh start, but refuse a named start.
    #[farhelm_testtrace::test]
    fn wrapper_prefix_surrounds_every_agent_start_and_resume() {
        let prefix = vec![
            "with-endpoint".to_string(),
            "\"$PROFILE\"".to_string(),
            "'two words'".to_string(),
            "--".to_string(),
        ];
        for harness in LaunchHarness::BUILT_INS {
            let bare = super::compile(selection(*harness)).expect("bare agent compiles");
            let wrapped = super::compile(LaunchSelection {
                wrapper_prefix: Some(prefix.clone()),
                container: None,
                ..selection(*harness)
            })
            .expect("wrapped agent compiles");
            let bare_start = bare.start_argv().unwrap();
            let wrapped_start = wrapped.start_argv().unwrap();
            assert_eq!(wrapped_start[..prefix.len()], prefix, "{harness:?}");
            assert_eq!(wrapped_start[prefix.len()..], bare_start, "{harness:?}");
            if *harness == LaunchHarness::Goose {
                assert_eq!(wrapped_start[prefix.len()], "env");
            }
            if let Some(bare_resume) = bare.resume_argv().unwrap() {
                let wrapped_resume = wrapped.resume_argv().unwrap().unwrap();
                assert_eq!(wrapped_resume[..prefix.len()], prefix, "{harness:?}");
                assert_eq!(wrapped_resume[prefix.len()..], bare_resume, "{harness:?}");
            }
            let named = super::named_start(&wrapped, "saved".into());
            if harness.offers_named_conversation() {
                let named = named.expect("this harness supports a named start");
                assert_eq!(named.argv[..prefix.len()], prefix, "{harness:?}");
            } else {
                assert_eq!(
                    named.expect_err("this harness cannot start a named conversation"),
                    "this agent does not offer a named conversation start",
                    "{harness:?}"
                );
            }
        }
    }

    /// Isolation is launch intent, not an executable prefix. The supervisor must
    /// receive the choice intact and run the ordinary harness argv inside it.
    #[test]
    fn container_choice_survives_compilation_without_rewriting_harness_argv() {
        let mut input = selection(LaunchHarness::Claude);
        let baseline = super::compile(input.clone()).unwrap();
        let config = farhelm_proto::ContainerConfig {
            engine: farhelm_proto::ContainerEngine::Podman,
            image: "localhost/agent:latest".into(),
            api_proxy_port: 42000,
            github_token_file: Some("/credentials/token".into()),
        };
        input.container = Some(config.clone());
        let isolated = super::compile(input.clone()).unwrap();
        assert_eq!(isolated.agent_selection().unwrap().container, Some(config));
        assert_eq!(
            isolated.start_argv().unwrap(),
            baseline.start_argv().unwrap()
        );
        assert_eq!(
            isolated.resume_argv().unwrap(),
            baseline.resume_argv().unwrap()
        );
        input.container.as_mut().unwrap().api_proxy_port = 0;
        assert!(super::compile(input).is_err());
    }

    fn selection(harness: LaunchHarness) -> LaunchSelection {
        LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        }
    }

    /// The trust words a saved launch carries for `trust` when an earlier helm
    /// composed it. Codex's are the `-c` markers helms before protocol 106
    /// compiled, written out here because no production code composes them any
    /// more for terminal launches. Every other harness still composes the same words today.
    fn historical_trust_words(harness: LaunchHarness, trust: Option<bool>) -> Vec<String> {
        let words: &[&str] = match (harness, trust) {
            (LaunchHarness::Codex, Some(true)) => &["-c", "{codex:trusted-cwd}"],
            (LaunchHarness::Codex, Some(false)) => &["-c", "{codex:untrusted-cwd}"],
            _ => super::workspace_trust_arguments(harness, trust),
        };
        words.iter().map(|word| (*word).to_string()).collect()
    }

    /// A trust-looking operand, unrelated config assignment or inactive Custom
    /// field must still leave the destination's automatic trust policy in effect.
    #[test]
    fn custom_trust_detection_respects_option_boundaries() {
        let cases: &[(LaunchHarness, &[&str], bool)] = &[
            (LaunchHarness::Pi, &["--approve"], true),
            (LaunchHarness::Pi, &["--no-approve"], true),
            (LaunchHarness::Pi, &["--", "--no-approve"], false),
            (LaunchHarness::Pi, &["--no-approve-extra"], false),
            (
                LaunchHarness::Codex,
                &["-c", "projects./work.trust_level='untrusted'"],
                true,
            ),
            (
                LaunchHarness::Codex,
                &["--config", "projects={\"/work\"={trust_level='untrusted'}}"],
                true,
            ),
            (
                LaunchHarness::Codex,
                &["--config", "projects./work={trust_level='untrusted'}"],
                true,
            ),
            (
                LaunchHarness::Codex,
                &[
                    "-c",
                    "projects.\"/src/github.com/o/r\"={trust_level='untrusted'}",
                ],
                true,
            ),
            (
                LaunchHarness::Codex,
                &[
                    "-c",
                    "projects.\"/src/github.com/o/r\".trust_level='untrusted'",
                ],
                true,
            ),
            (
                LaunchHarness::Codex,
                &["-c", "projects.\"/src/github.com/o/r\".other='x'"],
                false,
            ),
            (
                LaunchHarness::Codex,
                &["--config=projects.\"/work\".trust_level='trusted'"],
                true,
            ),
            (
                LaunchHarness::Codex,
                &["-cprojects.\"/work\".trust_level='trusted'"],
                true,
            ),
            (
                LaunchHarness::Codex,
                &["-c", "model='projects.foo.trust_level'"],
                false,
            ),
            (
                LaunchHarness::Codex,
                &["-c", "projects.foo.other='trust_level'"],
                false,
            ),
            (
                LaunchHarness::Codex,
                &["-c", "--", "projects.foo.trust_level='untrusted'"],
                false,
            ),
        ];
        for &(harness, words, expected) in cases {
            let mut input = selection(harness);
            input.permission_flags = Some(words.iter().map(ToString::to_string).collect());
            input.permissions = Some(LaunchPermission::Custom);
            assert_eq!(
                super::workspace_trust_blocked_by_selection(&input),
                expected,
                "{words:?}"
            );
            input.permissions = Some(LaunchPermission::Yolo);
            assert!(
                !super::workspace_trust_blocked_by_selection(&input),
                "{words:?}"
            );
        }
    }

    /// Spec: `normalize_selection` is exactly the selection `compile`
    /// records, including omitted permissions becoming YOLO on Pi, Goose and OpenCode.
    ///
    /// Why: a fresh-checkout create reconciled after a lost reply records
    /// its selection without compiling. If the two disagreed, the same
    /// request would leave a different remembered permission default
    /// depending on whether its first reply arrived.
    #[farhelm_testtrace::test]
    fn normalized_and_compiled_selections_agree() {
        for harness in [
            LaunchHarness::Pi,
            LaunchHarness::Goose,
            LaunchHarness::OpenCode,
        ] {
            let draft = selection(harness);
            let normalized = normalize_selection(draft.clone());
            assert_eq!(normalized.permissions, Some(LaunchPermission::Yolo));
            assert_eq!(compile(draft).expect("compile draft").selection, normalized);
        }
    }

    /// A saved null must clear a permission even when the compiler will
    /// fill in the default again. OpenCode should then get its explicit YOLO flag.
    #[test]
    fn a_saved_opencode_template_can_reset_to_explicit_yolo() {
        use farhelm_proto::launcher::{
            LaunchTemplate, LauncherState, TemplateContext, apply_template,
        };

        let template: LaunchTemplate = serde_json::from_str(
            r#"{"name":"reset","fields":{"agent":"open_code","permissions":null}}"#,
        )
        .expect("read the saved template");
        assert_eq!(template.fields.permissions, Some(None));
        let draft = apply_template(
            &LauncherState {
                harness: Some(LaunchHarness::OpenCode),
                permissions: Some(LaunchPermission::Yolo),
                ..LauncherState::default()
            },
            &template,
            &TemplateContext {
                catalog: &[],
                known_hosts: &[],
                known_recipes: &[],
                known_places: &[],
                host_fixed: false,
            },
        )
        .expect("apply OpenCode template");
        assert_eq!(draft.harness, Some(LaunchHarness::OpenCode));
        assert_eq!(draft.permissions, None, "the template cleared the choice");
        let launch = compile(LaunchSelection {
            permissions: draft.permissions,
            ..selection(draft.harness.unwrap())
        })
        .expect("compile OpenCode from the saved template");
        assert_eq!(launch.selection.permissions, Some(LaunchPermission::Yolo));
        assert_eq!(launch.invocation, "opencode --auto");
    }

    /// Dropping one model or retiring a whole agent leaves the spelling
    /// available as a literal ID. A model-only template still saves, but
    /// applying it to an empty draft must ask for an agent.
    #[test]
    fn a_retired_catalog_model_requires_an_explicit_agent() {
        use farhelm_proto::launcher::{
            LaunchTemplate, LauncherState, TemplateContext, apply_template,
        };

        let catalog = super::launcher_catalog();
        let context = TemplateContext {
            catalog: &catalog,
            known_hosts: &[],
            known_recipes: &[],
            known_places: &[],
            host_fixed: false,
        };
        let empty = LauncherState::default();
        for (model, harness, flag) in [
            ("gpt-5.6-terra", LaunchHarness::Codex, "-m"),
            ("auto", LaunchHarness::Codex, "-m"),
            ("composer-2.5", LaunchHarness::Codex, "-m"),
            ("composer", LaunchHarness::Codex, "-m"),
            ("muse-spark-1.3-contributor", LaunchHarness::Muse, "--model"),
        ] {
            assert!(catalog.iter().all(|entry| !entry.id.ends_with(model)));
            let mut template: LaunchTemplate = serde_json::from_value(serde_json::json!({
                "name": "old-model",
                "fields": { "model": model },
            }))
            .expect("read the saved template");
            farhelm_proto::launcher::check_template_shape(&template).unwrap();
            let refusal = apply_template(&empty, &template, &context)
                .expect_err("the retired model no longer supplies the agent");
            assert_eq!(refusal.field, "model");
            assert_eq!(
                refusal.reason,
                farhelm_proto::launcher::TemplateRefusalReason::Text(
                    "This setting requires an agent type.".into()
                )
            );

            template.fields.agent = Some(harness);
            let draft = apply_template(&empty, &template, &context)
                .expect("apply a deliberately chosen retired model");
            assert_eq!(draft.harness, Some(harness));
            assert_eq!(draft.model.as_deref(), Some(model));
            let launch = compile(LaunchSelection {
                model: draft.model,
                ..selection(draft.harness.unwrap())
            })
            .expect("compile the model as a custom choice");
            let argv = shell_words::split(&launch.invocation).unwrap();
            assert!(argv.windows(2).any(|words| words == [flag, model]));
        }
    }

    /// Another helm may have composed this launch before the upgrade. The
    /// supervisor must still accept it with its original permissions and no
    /// capture or resume. This helm must refuse both ways of making a new
    /// start, including the named start that takes the stored launch directly.
    #[test]
    fn saved_cursor_launches_stay_generic_but_cannot_be_compiled_or_named() {
        let saved = serde_json::json!({
            "kind": "agent",
            "selection": {
                "harness": "cursor", "model": "composer-2.5", "effort": null,
                "permissions": "custom", "permission_flags": ["--ask"], "wrapper_prefix": ["wrap"]
            },
            "start": ["wrap", "cursor-agent", "--model", "composer-2.5", "--ask", "{farhelm_args}"],
            "resume": null
        });
        let launch: SessionLaunch = serde_json::from_value(saved.clone()).unwrap();
        launch.validate_new().expect("already composed by a peer");
        assert_eq!(launch.agent_kind(), AgentKind::Generic);
        assert_eq!(launch.yolo(), Some(true));
        assert_eq!(launch.resume_argv(), Ok(None));
        assert_eq!(launch.custom_reporting(), None);
        for refusal in [
            super::compile(selection(LaunchHarness::Cursor)).unwrap_err(),
            super::compile(launch.agent_selection().unwrap().clone()).unwrap_err(),
            super::named_start(&launch, "saved-id".into()).unwrap_err(),
        ] {
            assert!(
                refusal.contains("Cursor") && refusal.contains("agent type"),
                "{refusal}"
            );
        }
        assert_eq!(serde_json::to_value(launch).unwrap(), saved);
    }

    /// New omissions select explicit guarded flags while model and effort
    /// remain the vendor's choice. Pin the actual argv rather than deriving
    /// the expectation from the shared flag table, so UI and compiler cannot
    /// agree on the same wrong mapping unnoticed.
    #[test]
    fn request_defaults_compile_to_guarded_flags() {
        assert_eq!(
            compile(selection(LaunchHarness::Codex)).unwrap().invocation,
            "codex --approve-for-me"
        );
        assert_eq!(
            compile(selection(LaunchHarness::Claude))
                .unwrap()
                .invocation,
            "claude --permission-mode auto"
        );
        assert_eq!(
            compile(selection(LaunchHarness::Muse)).unwrap().invocation,
            "muse --permission-profile :auto-review"
        );
        assert_eq!(
            compile(selection(LaunchHarness::Omp)).unwrap().invocation,
            "omp --approval-mode write"
        );
    }

    /// Guarded flags survive every supported resume selector, and cannot
    /// silently become a vendor default on a fresh launch either. OMP's old
    /// stored omissions remain YOLO; new omissions compile Guarded explicitly.
    #[test]
    fn guarded_modes_pin_fresh_and_resume_argv() {
        for (harness, flags, selector) in [
            (
                LaunchHarness::Claude,
                vec!["--permission-mode", "auto"],
                Some("--resume"),
            ),
            (
                LaunchHarness::Codex,
                vec!["--approve-for-me"],
                Some("resume"),
            ),
            (
                LaunchHarness::GrokBuild,
                vec!["--no-leader", "--permission-mode", "auto"],
                Some("--resume"),
            ),
            (
                LaunchHarness::Antigravity,
                vec!["--mode", "auto"],
                Some("--conversation"),
            ),
            (
                LaunchHarness::Muse,
                vec!["--permission-profile", ":auto-review"],
                Some("resume"),
            ),
            (
                LaunchHarness::Omp,
                vec!["--approval-mode", "write"],
                Some("--resume"),
            ),
        ] {
            let mut input = selection(harness);
            input.permissions = Some(LaunchPermission::Guarded);
            let launch = super::compile(input).unwrap();
            let SessionLaunch::Agent {
                selection,
                start,
                resume,
                ..
            } = launch
            else {
                panic!("agent launch")
            };
            assert_eq!(selection.permissions, Some(LaunchPermission::Guarded));
            let mut expected = vec![super::program(harness).to_string()];
            expected.extend(flags.iter().map(|flag| flag.to_string()));
            expected.push(FARHELM_ARGS_PLACEHOLDER.to_string());
            assert_eq!(start, expected, "{harness:?} fresh");
            let expected_resume = selector.map(|selector| {
                let mut argv = expected[..expected.len() - 1].to_vec();
                argv.extend([
                    selector.to_string(),
                    CONVERSATION_PLACEHOLDER.to_string(),
                    FARHELM_ARGS_PLACEHOLDER.to_string(),
                ]);
                argv
            });
            assert_eq!(resume, expected_resume, "{harness:?} resume");
        }
    }

    /// Each harness has a different CLI spelling even though the composer
    /// presents one consistent model/effort/permission vocabulary.
    #[test]
    fn explicit_choices_use_each_harnesses_documented_flags() {
        let codex = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Codex,
            model: Some("gpt-6.2-sol".to_string()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        // Codex's effort stays in the selection for the supervisor's
        // per-session profile; its command line carries no `-c`.
        let compiled = compile(codex).unwrap();
        assert_eq!(
            shell_words::split(&compiled.invocation).unwrap(),
            ["codex", "-m", "gpt-6.2-sol", "--yolo"]
        );
        assert_eq!(compiled.selection.effort, Some(LaunchEffort::High.into()));

        let claude = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Claude,
            model: Some("claude-fable-5".to_string()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        assert_eq!(
            shell_words::split(&compile(claude).unwrap().invocation).unwrap(),
            [
                "claude",
                "--model",
                "claude-fable-5",
                "--effort",
                "high",
                "--dangerously-skip-permissions"
            ]
        );

        let muse = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Muse,
            model: Some("muse-ember-1.1".to_string()),
            effort: Some(LaunchEffort::Xhigh.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        assert_eq!(
            shell_words::split(&compile(muse).unwrap().invocation).unwrap(),
            [
                "muse",
                "--model",
                "muse-ember-1.1",
                "--reasoning-effort",
                "xhigh",
                "--yolo"
            ]
        );

        let opencode = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::OpenCode,
            model: Some("opencode/grok-4.6".to_string()),
            effort: None,
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let compiled = compile(opencode).expect("OpenCode with an explicit Zen model");
        assert_eq!(compiled.agent_kind, AgentKind::Generic);
        assert_opencode_model(&compiled, "opencode/grok-4.6");
    }

    /// Only the JSON argument may vary with the model. Check its decoded
    /// contents as well as the raw text, since a literal substitution token
    /// and its Unicode escape decode to the same string.
    fn assert_opencode_model(compiled: &Compiled, qualified: &str) {
        let argv = compiled.launch.start_argv().unwrap();
        assert_eq!(
            argv[..4],
            [
                "/bin/sh",
                "-c",
                super::OPENCODE_MODEL_GUARD,
                "farhelm-opencode"
            ]
        );
        let config = &argv[4];
        assert_eq!(config.matches('{').count(), 1, "{config}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(config).unwrap(),
            serde_json::json!({ "model": qualified })
        );
        assert_eq!(argv[5..], ["opencode", "--auto", FARHELM_ARGS_PLACEHOLDER]);
        assert_eq!(
            shell_words::split(&compiled.invocation).unwrap(),
            argv[..argv.len() - 1],
            "the displayed command preserves the literal words"
        );
        assert_eq!(compiled.launch.yolo(), Some(true));
        assert_eq!(compiled.resume_template, None);
    }

    /// Leaving Model blank must skip the guard entirely so OpenCode can
    /// use existing inline settings. Only a chosen model gets qualified.
    #[test]
    fn opencode_default_and_explicit_zen_model_keep_distinct_argv() {
        let default = compile(selection(LaunchHarness::OpenCode)).expect("OpenCode default");
        assert_eq!(default.selection.model, None);
        assert_eq!(
            default.launch.start_argv().unwrap(),
            ["opencode", "--auto", FARHELM_ARGS_PLACEHOLDER]
        );

        let bare = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::OpenCode,
            model: Some("private-zen-model".to_string()),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let compiled = compile(bare.clone()).expect("bare Zen model");
        assert_eq!(
            compiled.selection,
            LaunchSelection {
                permissions: Some(LaunchPermission::Yolo),
                ..bare.clone()
            },
            "the selection records typed intent"
        );
        assert_opencode_model(&compiled, "opencode/private-zen-model");

        for model in ["anthropic/claude", "opencode/"] {
            let invalid = LaunchSelection {
                model: Some(model.into()),
                ..bare.clone()
            };
            let refusal = compile(invalid).unwrap_err();
            assert!(refusal.contains("Agent default"));
            assert!(refusal.contains("--model default"));
        }
    }

    /// A named start must keep the guard inside the wrapper and the selector
    /// outside the saved launch. The supervisor still needs the final slot
    /// to add `--standalone` once, just as on a fresh start.
    #[test]
    fn opencode_model_guard_follows_the_wrapper_on_named_starts() {
        let prefix = vec!["wrap".into(), r#""$PROFILE""#.into(), "'two words'".into()];
        let launch = super::compile(LaunchSelection {
            model: Some("grok-4.6".into()),
            wrapper_prefix: Some(prefix.clone()),
            ..selection(LaunchHarness::OpenCode)
        })
        .unwrap();
        launch.validate_new().unwrap();
        let named = super::named_start(&launch, "saved".into()).unwrap();
        assert_eq!(
            launch.agent_selection().unwrap().wrapper_prefix.as_ref(),
            Some(&prefix)
        );
        let start = launch.start_argv().unwrap();
        assert_eq!(start[..prefix.len()], prefix);
        assert_eq!(
            start[prefix.len()..],
            [
                "/bin/sh",
                "-c",
                super::OPENCODE_MODEL_GUARD,
                "farhelm-opencode",
                r#"{"model":"opencode/grok-4.6"}"#,
                "opencode",
                "--auto",
                FARHELM_ARGS_PLACEHOLDER
            ]
        );
        let slot = start.len() - 1;
        assert_eq!(named.argv[..slot], start[..slot]);
        assert_eq!(
            named.argv[slot..],
            ["--session", "saved", FARHELM_ARGS_PLACEHOLDER]
        );
        assert_eq!(launch.resume_argv().unwrap(), None);
    }

    /// Why: several bare Zen names are also another harness's catalog ids,
    /// and comparing the typed text refused an OpenCode launch of
    /// `gpt-6-luna` as "a different harness" although `opencode/gpt-6-luna`
    /// worked. Spec (R-DZD9X, OpenCode's bare-name contract): every catalog
    /// OpenCode model launches under either spelling, the selection keeps
    /// the spelling typed, and the inline model is qualified. The same bare
    /// name stays its own harness's model for that harness. A current
    /// qualified name remains reserved for OpenCode.
    #[test]
    fn opencode_accepts_both_spellings_of_names_other_harnesses_also_list() {
        let overlapping = CATALOG
            .iter()
            .filter(|entry| entry.harness == LaunchHarness::OpenCode)
            .filter_map(|entry| entry.id.strip_prefix("opencode/"))
            .filter(|bare| CATALOG.iter().any(|entry| entry.id == *bare))
            .collect::<Vec<_>>();
        // Premise: the catalog still has the collisions this test is about.
        assert!(overlapping.contains(&"gpt-6-luna"), "{overlapping:?}");
        assert!(overlapping.contains(&"gpt-6-astra"), "{overlapping:?}");
        for bare in overlapping {
            for typed in [bare.to_string(), format!("opencode/{bare}")] {
                let opencode = LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness: LaunchHarness::OpenCode,
                    model: Some(typed.clone()),
                    effort: None,
                    permissions: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                };
                let compiled = compile(opencode.clone())
                    .unwrap_or_else(|error| panic!("OpenCode {typed}: {error}"));
                assert_eq!(
                    compiled.selection,
                    LaunchSelection {
                        permissions: Some(LaunchPermission::Yolo),
                        ..opencode
                    },
                    "typed model intent kept with effective permission"
                );
                assert_opencode_model(&compiled, &format!("opencode/{bare}"));
            }
            let owner = CATALOG
                .iter()
                .find(|entry| entry.id == bare)
                .expect("overlap")
                .harness;
            assert!(
                compile(LaunchSelection {
                    model: Some(bare.to_string()),
                    ..selection(owner)
                })
                .is_ok(),
                "{bare} stays a {owner:?} model"
            );
            let qualified = format!("opencode/{bare}");
            let result = compile(LaunchSelection {
                model: Some(qualified.clone()),
                ..selection(owner)
            });
            if CATALOG
                .iter()
                .any(|entry| entry.id == qualified && entry.latest)
            {
                assert!(
                    result
                        .unwrap_err()
                        .contains("belongs to a different harness")
                );
            } else {
                assert_eq!(
                    result.unwrap().selection.model.as_deref(),
                    Some(qualified.as_str())
                );
            }
        }
    }

    /// The OpenCode CLI's `--auto` option is a permission policy, not an
    /// effort mechanism; a stale structured selection must not invent one.
    #[test]
    fn opencode_refuses_an_unsupported_effort() {
        let selection = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::OpenCode,
            model: Some("opencode/glm-5.3".to_string()),
            effort: Some(LaunchEffort::High.into()),
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };

        assert!(
            compile(selection)
                .unwrap_err()
                .contains("does not include effort")
        );
    }

    /// Every Zen suggestion, older models included, must supply only the
    /// selected model. Choosing one leaves YOLO in force and adds no effort.
    #[test]
    fn opencode_suggestions_compile_without_implicit_options() {
        let offered: Vec<_> = CATALOG
            .iter()
            .filter(|row| row.harness == LaunchHarness::OpenCode)
            .collect();
        assert!(!offered.is_empty());
        for row in offered {
            assert!(row.efforts.is_empty());
            let compiled = compile(LaunchSelection {
                model: Some(row.id.to_string()),
                ..selection(LaunchHarness::OpenCode)
            })
            .expect("every suggested model compiles");
            assert_opencode_model(&compiled, row.id);
        }
    }

    /// A custom name may look like shell syntax, JSON or an OpenCode
    /// substitution. Both spellings must stay literal through compilation,
    /// and history must keep the spelling the user entered.
    #[test]
    fn opencode_custom_qualification_preserves_one_literal_argument() {
        let bare = r#"custom'42;"\$(echo)$literal{env:NAME}{file:example}{cwd}"#;
        let qualified = format!("opencode/{bare}");
        for model in [bare, qualified.as_str()] {
            let input = LaunchSelection {
                model: Some(model.to_string()),
                ..selection(LaunchHarness::OpenCode)
            };
            let compiled = compile(input.clone()).expect("literal custom Zen model");
            assert_eq!(
                compiled.selection,
                LaunchSelection {
                    permissions: Some(LaunchPermission::Yolo),
                    ..input
                }
            );
            assert_opencode_model(&compiled, &qualified);
        }
    }

    /// A custom model remains one literal argv element even when it needs
    /// shell quoting; accepting it must not turn it into two user arguments.
    #[test]
    fn a_custom_model_id_is_quoted_as_one_argv_element() {
        let mut input = selection(LaunchHarness::Muse);
        input.model = Some("release/candidate'42;$literal".to_string());
        input.effort = Some(LaunchEffort::Xhigh.into());
        let compiled = compile(input).unwrap();
        assert_eq!(compiled.agent_kind, AgentKind::Muse);
        assert_eq!(
            shell_words::split(&compiled.invocation).unwrap(),
            [
                "muse",
                "--model",
                "release/candidate'42;$literal",
                "--reasoning-effort",
                "xhigh",
                "--permission-profile",
                ":auto-review"
            ]
        );
    }

    /// The known catalog protects cross-harness choices and its curated
    /// offerings, while malformed custom IDs cannot smuggle options or
    /// placeholder substitution through.
    #[test]
    fn incompatible_and_malformed_models_are_refused() {
        let mut wrong_harness = selection(LaunchHarness::Claude);
        wrong_harness.model = Some("gpt-6.2-sol".to_string());
        assert!(compile(wrong_harness).unwrap_err().contains("belongs"));

        for model in ["", "--model", "two words", "line\nbreak"]
            .into_iter()
            .chain(
                farhelm_proto::session_launch::RESERVED_PLACEHOLDERS
                    .iter()
                    .copied(),
            )
        {
            for harness in [LaunchHarness::Codex, LaunchHarness::OpenCode] {
                let mut malformed = selection(harness);
                malformed.model = Some(model.to_string());
                assert!(
                    compile(malformed).is_err(),
                    "{harness:?} model {model:?} must be refused"
                );
            }
        }
        // Substitution only matches a whole element, so a marker inside a
        // longer id is ordinary text and stays accepted.
        let mut embedded = selection(LaunchHarness::Codex);
        embedded.model = Some("x{codex:trusted-cwd}".to_string());
        assert!(compile(embedded).is_ok());
    }

    /// The shorthand `fable` follows Fable 5.2, but saved launches on Fable 5
    /// keep their ID and all five efforts. Keep Fable first among the current
    /// models since the live effort test spends one turn on the first one.
    #[test]
    fn claude_catalog_matches_the_model_and_effort_pickers() {
        use LaunchEffort::{High, Low, Max, Medium, Xhigh};

        let catalog = super::launcher_catalog();
        let models: Vec<_> = catalog
            .iter()
            .filter(|row| row.offered_by(LaunchHarness::Claude))
            .collect();
        let expected = [
            ("claude-fable-5", "fable", false),
            ("claude-fable-5-2", "fable", true),
            ("claude-opus-5-6", "opus", true),
            ("claude-sonnet-5-6", "sonnet", true),
        ];
        assert_eq!(models.len(), expected.len(), "Claude rows: {models:#?}");
        for (row, (id, family, latest)) in models.into_iter().zip(expected) {
            assert_eq!(row.id, id);
            assert_eq!(row.family, family, "{id}");
            assert_eq!(row.matches_family_word(family), latest, "{id}");
            assert_eq!(row.efforts, [Low, Medium, High, Xhigh, Max], "{id}");
        }
    }

    /// Pin each Muse row's ID, family word, latest marker and efforts.
    /// Muse accepts effort flags at startup that its picker omits.
    #[test]
    fn muse_catalog_matches_the_model_and_effort_pickers() {
        use LaunchEffort::{High, Low, Max, Medium, Minimal, Xhigh};

        let catalog = super::launcher_catalog();
        let models: Vec<_> = catalog
            .iter()
            .filter(|row| row.harness == LaunchHarness::Muse)
            .map(|row| {
                (
                    row.id.as_str(),
                    row.family.as_str(),
                    row.latest,
                    row.efforts.as_slice(),
                )
            })
            .collect();
        let through_xhigh = &[Minimal, Low, Medium, High, Xhigh][..];
        let through_max = &[Minimal, Low, Medium, High, Xhigh, Max][..];
        assert_eq!(
            models,
            [
                ("muse-wonder-1.0", "wonder", true, through_xhigh),
                ("muse-ember-1.1", "ember", true, through_max),
                ("muse-spark-1.3", "spark", true, through_xhigh),
            ]
        );
    }

    /// The launcher and compiler must agree on each model's efforts. For
    /// custom IDs and Muse's default the launcher takes the union of the
    /// catalog rows, while the compiler checks the harness's own list.
    #[test]
    fn muse_compiler_checks_effort_with_and_without_a_catalog_model() {
        use LaunchEffort::{High, Low, Max, Medium, Minimal, Off, Ultra, Xhigh};

        let catalog = super::launcher_catalog();
        for (model, accepts_max) in [
            (Some("muse-wonder-1.0"), false),
            (Some("muse-ember-1.1"), true),
            (Some("muse-spark-1.3"), false),
            (Some("muse-custom"), true),
            (None, true),
        ] {
            let offered =
                farhelm_proto::launcher::compatible_efforts(LaunchHarness::Muse, model, &catalog);
            for effort in LaunchEffort::ALL {
                let mut choice = selection(LaunchHarness::Muse);
                choice.model = model.map(String::from);
                choice.effort = Some(effort.into());
                let accepted = match effort {
                    Off | Ultra => false,
                    Max => accepts_max,
                    Minimal | Low | Medium | High | Xhigh => true,
                };
                assert_eq!(
                    offered.contains(&effort),
                    accepted,
                    "launcher: {model:?} {effort:?}"
                );
                assert_eq!(
                    super::compile(choice).is_ok(),
                    accepted,
                    "{model:?} {effort:?}"
                );
            }
        }
    }

    /// Goose and Pi share OpenRouter IDs but compile distinct, literal argv
    /// contracts; choosing one must never silently route to the other.
    #[test]
    fn goose_and_pi_compile_their_native_openrouter_contracts() {
        let goose = compile(LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Goose,
            model: Some("x-ai/grok-4.6".into()),
            effort: Some(LaunchEffort::Max.into()),
            permissions: Some(LaunchPermission::SmartApprove),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .expect("Goose selection compiles");
        assert_eq!(
            shell_words::split(&goose.invocation).unwrap(),
            [
                "env",
                "GOOSE_THINKING_EFFORT=max",
                "GOOSE_MODE=smart_approve",
                "goose",
                "session",
                "--provider",
                "openrouter",
                "--model",
                "x-ai/grok-4.6"
            ]
        );

        let pi = compile(LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Pi,
            model: Some("x-ai/grok-4.6".into()),
            effort: Some(LaunchEffort::Minimal.into()),
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .expect("Pi selection compiles");
        assert_eq!(pi.selection.permissions, Some(LaunchPermission::Yolo));
        assert_eq!(
            shell_words::split(&pi.invocation).unwrap(),
            [
                "pi",
                "--provider",
                "openrouter",
                "--model",
                "x-ai/grok-4.6",
                "--thinking",
                "minimal"
            ]
        );
    }

    /// Goose's four visible permission modes are environment values, while
    /// an omitted mode now selects Goose's stock autonomous mode explicitly.
    /// This pins the full mapping rather than one representative mode.
    #[test]
    fn goose_maps_every_permission_without_unsolicited_overrides() {
        let base = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Goose,
            model: Some("z-ai/glm-5.3".into()),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        assert_eq!(
            shell_words::split(&compile(base.clone()).unwrap().invocation).unwrap(),
            [
                "env",
                "GOOSE_MODE=auto",
                "goose",
                "session",
                "--provider",
                "openrouter",
                "--model",
                "z-ai/glm-5.3"
            ],
            "an omitted Goose permission uses its stock autonomous mode"
        );
        for (permission, mode) in [
            (LaunchPermission::Yolo, "auto"),
            (LaunchPermission::Approve, "approve"),
            (LaunchPermission::SmartApprove, "smart_approve"),
            (LaunchPermission::Chat, "chat"),
        ] {
            let compiled = compile(LaunchSelection {
                permissions: Some(permission),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
                ..base.clone()
            })
            .expect("every offered Goose permission compiles");
            assert_eq!(
                shell_words::split(&compiled.invocation).unwrap(),
                [
                    "env",
                    &format!("GOOSE_MODE={mode}"),
                    "goose",
                    "session",
                    "--provider",
                    "openrouter",
                    "--model",
                    "z-ai/glm-5.3"
                ]
            );
        }
    }

    /// Pi has no tool-approval flag. Omission and explicit YOLO compile to
    /// the same argv, and Goose's approval modes are all rejected.
    #[test]
    fn pi_accepts_only_its_yolo_label_without_an_approve_flag() {
        let base = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Pi,
            model: Some("z-ai/glm-5.3".into()),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let omitted = shell_words::split(&compile(base.clone()).unwrap().invocation).unwrap();
        let yolo = shell_words::split(
            &compile(LaunchSelection {
                permissions: Some(LaunchPermission::Yolo),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
                ..base.clone()
            })
            .unwrap()
            .invocation,
        )
        .unwrap();
        assert_eq!(omitted, yolo);
        assert!(!yolo.iter().any(|argument| argument == "--approve"));
        for permission in [
            LaunchPermission::Approve,
            LaunchPermission::SmartApprove,
            LaunchPermission::Chat,
        ] {
            assert!(
                compile(LaunchSelection {
                    permissions: Some(permission),
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                    ..base.clone()
                })
                .is_err(),
                "Pi must reject {permission:?}"
            );
        }
    }

    /// OMP compiles its own OpenRouter contract beside Pi's: the same
    /// provider-qualified model form, its own `--thinking` effort flag, and
    /// its own `--approval-mode` pair. Omission compiles Guarded explicitly,
    /// while an explicit approval choice carries its exact value.
    #[test]
    fn omp_compiles_its_native_openrouter_contract_with_an_explicit_approval_mode() {
        // Every optional flag at once, with the OMP-specific Approve mode.
        let full = compile(LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Omp,
            model: Some("x-ai/grok-4.6".into()),
            effort: Some(LaunchEffort::Minimal.into()),
            permissions: Some(LaunchPermission::Approve),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .expect("OMP selection compiles");
        assert_eq!(full.agent_kind, AgentKind::Omp);
        assert_eq!(
            shell_words::split(&full.invocation).unwrap(),
            [
                "omp",
                "--provider",
                "openrouter",
                "--model",
                "x-ai/grok-4.6",
                "--thinking",
                "minimal",
                "--approval-mode",
                "always-ask"
            ]
        );

        // YOLO carries its own approval-mode value, never a bare flag.
        let yolo = compile(LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Omp,
            model: Some("z-ai/glm-5.3".into()),
            effort: Some(LaunchEffort::Xhigh.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .expect("OMP yolo compiles");
        assert_eq!(
            shell_words::split(&yolo.invocation).unwrap(),
            [
                "omp",
                "--provider",
                "openrouter",
                "--model",
                "z-ai/glm-5.3",
                "--thinking",
                "xhigh",
                "--approval-mode",
                "yolo"
            ]
        );

        // An omitted OMP permission is Farhelm's explicit Guarded default.
        let omitted = compile(LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Omp,
            model: Some("z-ai/glm-5.3".into()),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .expect("OMP default compiles");
        assert_eq!(
            omitted.selection.permissions,
            Some(LaunchPermission::Guarded),
            "an omitted OMP permission normalizes to Guarded"
        );
        assert_eq!(
            shell_words::split(&omitted.invocation).unwrap(),
            [
                "omp",
                "--provider",
                "openrouter",
                "--model",
                "z-ai/glm-5.3",
                "--approval-mode",
                "write"
            ]
        );
    }

    /// OMP's effort list stops at max (the enum's `ultra` is not offered),
    /// while its model may defer to the configured default. Goose-only
    /// permission labels remain refused.
    #[test]
    fn omp_vocabulary_is_closed_and_model_optional() {
        for row in CATALOG
            .iter()
            .filter(|row| row.harness == LaunchHarness::Omp)
        {
            assert_eq!(row.efforts, super::OMP_EFFORTS);
            assert!(
                compile(LaunchSelection {
                    model: Some(row.id.to_string()),
                    ..selection(LaunchHarness::Omp)
                })
                .is_ok(),
                "every suggested OMP model compiles"
            );
        }

        // A custom id stays one literal argv element under OMP's contract.
        let custom = compile(LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Omp,
            model: Some("release/candidate'42;$literal".to_string()),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .expect("a custom OMP id is the escape hatch");
        assert_eq!(
            shell_words::split(&custom.invocation).unwrap(),
            [
                "omp",
                "--provider",
                "openrouter",
                "--model",
                "release/candidate'42;$literal",
                "--approval-mode",
                "write"
            ]
        );

        let default = compile(selection(LaunchHarness::Omp)).expect("OMP default");
        assert_eq!(default.selection.model, None);
        assert_eq!(
            shell_words::split(&default.invocation).unwrap(),
            ["omp", "--approval-mode", "write"]
        );
        // OMP's own effort vocabulary is OMP_EFFORTS: `ultra` (the shared
        // enum's extra level) is refused; every listed level compiles.
        for effort in super::OMP_EFFORTS {
            assert!(
                compile(LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness: LaunchHarness::Omp,
                    model: Some("z-ai/glm-5.3".into()),
                    effort: Some((*effort).into()),
                    permissions: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                })
                .is_ok(),
                "OMP's catalog offers {effort:?}"
            );
        }
        assert!(
            compile(LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: LaunchHarness::Omp,
                model: Some("z-ai/glm-5.3".into()),
                effort: Some(LaunchEffort::Ultra.into()),
                permissions: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            })
            .is_err(),
            "ultra is not in OMP's released offering"
        );
        // OMP offers no smart approve or chat mode: the Goose-only labels
        // refuse exactly as they do for Pi.
        for permission in [LaunchPermission::SmartApprove, LaunchPermission::Chat] {
            assert!(
                compile(LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness: LaunchHarness::Omp,
                    model: Some("z-ai/glm-5.3".into()),
                    effort: None,
                    permissions: Some(permission),
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                })
                .is_err(),
                "OMP must reject {permission:?}"
            );
        }
    }

    /// Omitted models must leave provider and model configuration to each
    /// harness, including Goose's session subcommand. Pi's mandatory YOLO
    /// label is retained as metadata without adding model or provider flags.
    #[test]
    fn omitted_models_use_vendor_default_argv() {
        for (harness, expected) in [
            (LaunchHarness::OpenCode, vec!["opencode", "--auto"]),
            (
                LaunchHarness::Goose,
                vec!["env", "GOOSE_MODE=auto", "goose", "session"],
            ),
            (LaunchHarness::Pi, vec!["pi"]),
            (LaunchHarness::Omp, vec!["omp", "--approval-mode", "write"]),
        ] {
            let compiled = compile(selection(harness)).expect("model omission is valid");
            assert_eq!(compiled.selection.model, None);
            assert_eq!(shell_words::split(&compiled.invocation).unwrap(), expected);
            assert_eq!(compiled.selection.permissions, harness.omitted_permission());
        }
    }

    /// Both Grok Build modes need a private backend, including on Resume.
    /// A user's permissive default makes it important to ask for auto-review
    /// explicitly on every Guarded launch.
    #[test]
    fn grok_compiles_native_launch_and_resume_template() {
        let fresh = compile(selection(LaunchHarness::GrokBuild)).expect("compile Grok launch");
        assert_eq!(fresh.invocation, "grok --no-leader --permission-mode auto");
        assert_eq!(fresh.agent_kind, AgentKind::Grok);
        assert_eq!(fresh.selection.harness, LaunchHarness::GrokBuild);
        assert_eq!(
            fresh.resume_template,
            Some(vec![
                "grok".to_string(),
                "--no-leader".to_string(),
                "--permission-mode".to_string(),
                "auto".to_string(),
                "--resume".to_string(),
                "{conversation}".to_string(),
            ])
        );

        let permissive = compile(LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::GrokBuild,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .expect("compile permissive Grok launch");
        assert_eq!(permissive.invocation, "grok --no-leader --always-approve");
        assert_eq!(
            permissive.resume_template,
            Some(vec![
                "grok".to_string(),
                "--no-leader".to_string(),
                "--always-approve".to_string(),
                "--resume".to_string(),
                "{conversation}".to_string(),
            ])
        );
    }

    /// An unchanged Grok Build launch must compose to the same bytes in every
    /// release. Two comparisons reach across an update: the supervisor matches
    /// a retried create against the launch it stored under the same intent
    /// key, and a host that asks before YOLO lets an agent copy a Guarded
    /// session only if its saved commands equal today's. Moving an option to
    /// another place in the command, or out of it, breaks both for users who
    /// changed nothing.
    ///
    /// Spec: the stored form of a Guarded and a YOLO launch is exactly what
    /// earlier releases wrote.
    #[test]
    fn grok_build_composes_what_earlier_releases_stored() {
        for (permission, options) in [
            (
                LaunchPermission::Guarded,
                &["--no-leader", "--permission-mode", "auto"][..],
            ),
            (
                LaunchPermission::Yolo,
                &["--no-leader", "--always-approve"][..],
            ),
        ] {
            let mut choice = selection(LaunchHarness::GrokBuild);
            choice.permissions = Some(permission);
            let stored = serde_json::to_value(super::compile(choice).unwrap()).unwrap();
            let command = |tail: &[&str]| {
                [&["grok"], options, tail]
                    .concat()
                    .into_iter()
                    .map(serde_json::Value::from)
                    .collect::<serde_json::Value>()
            };
            assert_eq!(stored["start"], command(&[FARHELM_ARGS_PLACEHOLDER]));
            assert_eq!(
                stored["resume"],
                command(&["--resume", "{conversation}", FARHELM_ARGS_PLACEHOLDER])
            );
        }
    }

    /// Known Antigravity models constrain effort, while a custom ID has the
    /// full CLI vocabulary. Restart and named starts use the same selector
    /// and keep the literal model and permission arguments.
    ///
    /// The suggestions are exactly the Gemini models R-EJJFQ lists, with the
    /// efforts R-MM2GQ gives them: Carbon stops at high while Neon and
    /// Hydrogen take xhigh. An effort with Model left on Harness default still compiles to
    /// `--effort` without `--model`, because the maintainer chose to keep that
    /// launch available and document agy's saved-model caveat rather than
    /// refuse it (R-GSEYX).
    #[test]
    fn antigravity_catalog_and_compiler_preserve_model_effort_and_conversation() {
        let catalog = super::launcher_catalog();
        let models: Vec<_> = catalog
            .iter()
            .filter(|row| row.harness == LaunchHarness::Antigravity)
            .collect();
        assert_eq!(
            models.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
            ["gemini-4-neon", "gemini-4-carbon", "gemini-4-hydrogen"]
        );
        for (id, family, accepts_xhigh) in [
            ("gemini-4-neon", "neon", true),
            ("gemini-4-carbon", "carbon", false),
            ("gemini-4-hydrogen", "hydrogen", true),
        ] {
            let row = models
                .iter()
                .find(|row| row.id == id)
                .expect("Antigravity model");
            assert!(row.latest);
            assert_eq!(row.family, family);
            for effort in [LaunchEffort::Low, LaunchEffort::Medium, LaunchEffort::High] {
                let mut choice = selection(LaunchHarness::Antigravity);
                choice.model = Some(id.into());
                choice.effort = Some(effort.into());
                assert!(super::compile(choice).is_ok(), "{id} {effort:?}");
            }
            let mut choice = selection(LaunchHarness::Antigravity);
            choice.model = Some(id.into());
            choice.effort = Some(LaunchEffort::Xhigh.into());
            assert_eq!(super::compile(choice).is_ok(), accepts_xhigh, "{id}");
        }

        let mut bare = selection(LaunchHarness::Antigravity);
        bare.effort = Some(LaunchEffort::High.into());
        let launch = super::compile(bare).expect("effort without a model");
        let start = launch.start_argv().expect("fresh Antigravity start");
        assert_eq!(start.first().map(String::as_str), Some("agy"));
        assert!(
            start.windows(2).any(|words| words == ["--effort", "high"]),
            "{start:?}"
        );
        assert!(!start.iter().any(|word| word == "--model"), "{start:?}");
        let mut choice = selection(LaunchHarness::Antigravity);
        choice.model = Some("gemini-custom".into());
        choice.effort = Some(LaunchEffort::Xhigh.into());
        choice.permissions = Some(LaunchPermission::Yolo);
        let launch = super::compile(choice).expect("custom Antigravity model");
        let expected = [
            "agy",
            "--model",
            "gemini-custom",
            "--effort",
            "xhigh",
            "--dangerously-skip-permissions",
        ];
        let start = launch.start_argv().expect("fresh Antigravity start");
        assert_eq!(&start[..expected.len()], &expected);
        assert_eq!(&start[expected.len()..], [FARHELM_ARGS_PLACEHOLDER]);
        let named =
            super::named_start(&launch, "explicit-id".into()).expect("named Antigravity start");
        assert_eq!(&named.argv[..expected.len()], &expected);
        assert_eq!(
            &named.argv[expected.len()..],
            ["--conversation", "explicit-id", FARHELM_ARGS_PLACEHOLDER]
        );
    }

    /// Why: the conversation selector resumes a session, and Farhelm's own
    /// arguments bring the hooks that report the conversation and Codex's
    /// `--no-daemon` and `--profile` (effort, trust and API endpoint). Behind a
    /// bare `--` in Custom flags the agent reads them as prompt text, so the
    /// session loses all of that and Restart can't resume it. An earlier helm
    /// put `{farhelm_args}` there for every agent, and the selector for every
    /// agent but Antigravity and Grok Build.
    ///
    /// Spec (R-DHX8N, R-72T7N): for each agent type that offers Custom, flags
    /// with words on both sides of a `--` compile to the user's options, the
    /// trust words where the agent has any, for Resume and a named start the
    /// selector, then `{farhelm_args}`, and only then the `--` and the user's
    /// words after it, in their order and spelling. A second `--` and
    /// option-looking words there stay the user's.
    #[test]
    fn custom_delimiter_keeps_every_farhelm_argument_in_options() {
        use farhelm_proto::session_launch::ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER;
        let options = ["--mode", "ask me"];
        let tail = ["--", "literal operand", "--", "--resume"];
        // Program words, the trust words for trust on, and the selector.
        type Case = (
            LaunchHarness,
            &'static [&'static str],
            &'static [&'static str],
            &'static str,
        );
        let cases: [Case; 6] = [
            (LaunchHarness::Claude, &["claude"], &[], "--resume"),
            (LaunchHarness::Codex, &["codex"], &[], "resume"),
            (
                LaunchHarness::Muse,
                &["muse"],
                &["--trust-workspace"],
                "resume",
            ),
            (LaunchHarness::Omp, &["omp"], &[], "--resume"),
            (
                LaunchHarness::GrokBuild,
                &["grok", "--no-leader"],
                &["--trust"],
                "--resume",
            ),
            (
                LaunchHarness::Antigravity,
                &["agy"],
                &["--settings", ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER],
                "--conversation",
            ),
        ];
        for harness in LaunchHarness::BUILT_INS.iter().copied() {
            assert_eq!(
                harness.offers_permission(LaunchPermission::Custom),
                cases.iter().any(|(covered, ..)| *covered == harness),
                "{harness:?}: every agent type that offers Custom needs a case"
            );
        }
        for (harness, program, trust, selector) in cases {
            let mut choice = selection(harness);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags = Some(
                options
                    .iter()
                    .chain(&tail)
                    .map(|word| (*word).to_string())
                    .collect(),
            );
            choice.workspace_trust = harness.offers_workspace_trust().then_some(true);
            let launch = super::compile(choice).unwrap();
            launch
                .validate_new()
                .expect("a composed launch passes the rules");

            let slot = [FARHELM_ARGS_PLACEHOLDER];
            let start = [program, &options, trust, &slot, &tail].concat();
            assert_eq!(launch.start_argv().unwrap(), start, "{harness:?} fresh");
            let resumed_with = |conversation| {
                let selector = [selector, conversation];
                [program, &options, trust, &selector, &slot, &tail].concat()
            };
            assert_eq!(
                launch.resume_argv().unwrap().unwrap(),
                resumed_with(CONVERSATION_PLACEHOLDER),
                "{harness:?} resume"
            );
            assert_eq!(
                super::named_start(&launch, "saved-thread".into())
                    .unwrap()
                    .argv,
                resumed_with("saved-thread"),
                "{harness:?} named start"
            );
        }
    }

    /// The same saved selector feeds Restart and a one-time named start. If it falls after Custom's delimiter,
    /// Antigravity sees it as a positional word and can launch without selecting the intended conversation.
    #[test]
    fn antigravity_custom_delimiter_keeps_both_conversation_selectors_in_options() {
        let mut choice = selection(LaunchHarness::Antigravity);
        choice.permissions = Some(LaunchPermission::Custom);
        choice.permission_flags = Some(
            [
                "--mode",
                "auto",
                "--settings",
                "{}",
                "--",
                "literal operand",
            ]
            .map(String::from)
            .into(),
        );
        let launch = super::compile(choice).unwrap();
        assert_eq!(
            launch.start_argv().unwrap(),
            [
                "agy",
                "--mode",
                "auto",
                "--settings",
                "{}",
                FARHELM_ARGS_PLACEHOLDER,
                "--",
                "literal operand",
            ]
        );
        let expected = [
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
        ];
        // Restart fills this resume command with the captured conversation
        // (the supervisor's
        // `helm_shaped_launches_get_the_restart_the_helm_composed_for` pins, for
        // this command and for the one an earlier helm saved, that it lands
        // before the delimiter).
        assert_eq!(
            launch.resume_argv().unwrap().unwrap(),
            expected.map(|word| if word == "saved-thread" {
                CONVERSATION_PLACEHOLDER
            } else {
                word
            })
        );
        assert_eq!(
            super::named_start(&launch, "saved-thread".into())
                .unwrap()
                .argv,
            expected
        );
    }

    /// A Grok Build launch with an ambiguous private backend option would
    /// silently lose Restart. Refuse those options before launch, keeping
    /// the wrapper's words, literal operands and other agents' flags intact.
    #[test]
    fn grok_build_reserves_backend_options_before_the_custom_delimiter() {
        for flag in [
            "--no-leader",
            "--no-leader=false",
            "--leader",
            "--leader=true",
        ] {
            let mut choice = selection(LaunchHarness::GrokBuild);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags = Some(vec!["--always-approve".into(), flag.into()]);
            let error = super::compile(choice.clone()).unwrap_err();
            assert!(
                error.contains("Farhelm supplies --no-leader"),
                "{flag}: {error}"
            );

            let mut other = choice.clone();
            other.harness = LaunchHarness::Claude;
            super::compile(other).expect("the backend option belongs only to Grok Build");

            choice.wrapper_prefix = Some(vec!["wrapper".into(), flag.into()]);
            choice.permission_flags =
                Some(vec!["--always-approve".into(), "--".into(), flag.into()]);
            let launch = super::compile(choice).unwrap();
            assert_eq!(
                launch.start_argv().unwrap(),
                [
                    "wrapper",
                    flag,
                    "grok",
                    "--no-leader",
                    "--always-approve",
                    FARHELM_ARGS_PLACEHOLDER,
                    "--",
                    flag
                ]
            );
        }
    }

    /// Grok treats words after `--` as prompt text. A selector there could
    /// start a fresh conversation and send it the saved conversation ID.
    /// Keep both named starts and Resume ahead of any such Custom operands.
    #[test]
    fn grok_build_custom_delimiter_never_turns_the_selector_into_prompt_text() {
        let mut choice = selection(LaunchHarness::GrokBuild);
        choice.permissions = Some(LaunchPermission::Custom);
        choice.permission_flags = Some(
            ["--permission-mode", "default", "--", "literal operand"]
                .map(String::from)
                .into(),
        );
        let launch = super::compile(choice).unwrap();
        let expected = [
            "grok",
            "--no-leader",
            "--permission-mode",
            "default",
            "--resume",
            "saved-thread",
            FARHELM_ARGS_PLACEHOLDER,
            "--",
            "literal operand",
        ];
        assert_eq!(
            launch.resume_argv().unwrap().unwrap(),
            expected.map(|word| if word == "saved-thread" {
                CONVERSATION_PLACEHOLDER
            } else {
                word
            })
        );
        assert_eq!(
            super::named_start(&launch, "saved-thread".into())
                .unwrap()
                .argv,
            expected
        );
    }

    /// An unverified Grok model or effort remains outside the structured contract.
    #[test]
    fn grok_rejects_unverified_model_choices() {
        let mut choice = selection(LaunchHarness::GrokBuild);
        choice.model = Some("grok-experimental".to_string());
        assert_eq!(
            compile(choice).unwrap_err(),
            "Grok Build 2.x does not currently expose a verified model choice"
        );
        let mut choice = selection(LaunchHarness::GrokBuild);
        choice.effort = Some(LaunchEffort::High.into());
        assert!(
            compile(choice)
                .unwrap_err()
                .contains("does not include effort")
        );
    }

    /// Shared model IDs are valid for every OpenRouter owner, while
    /// Goose-only modes remain invalid for every other harness.
    #[test]
    fn shared_models_keep_owner_and_goose_modes_do_not_cross_harnesses() {
        for harness in [LaunchHarness::Goose, LaunchHarness::Pi, LaunchHarness::Omp] {
            assert!(
                compile(LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness,
                    model: Some("z-ai/glm-5.3".into()),
                    effort: None,
                    permissions: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                })
                .is_ok()
            );
        }
        assert!(
            compile(LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: LaunchHarness::Pi,
                model: Some("z-ai/glm-5.3".into()),
                effort: None,
                permissions: Some(LaunchPermission::Chat),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            })
            .is_err()
        );
    }

    /// A workspace-trust choice changes only a supported harness's one-run
    /// project-content setting. Pi's mandatory YOLO tool mode remains separate,
    /// and Codex's path waits for the supervisor's resolved launch directory.
    #[test]
    fn workspace_trust_compiles_only_for_supported_harnesses() {
        for (harness, trust, expected_flag) in [
            (LaunchHarness::Claude, Some(true), None),
            (LaunchHarness::Claude, Some(false), None),
            (LaunchHarness::Muse, Some(true), Some("--trust-workspace")),
            (LaunchHarness::Muse, Some(false), None),
            (LaunchHarness::GrokBuild, Some(true), Some("--trust")),
            (LaunchHarness::GrokBuild, Some(false), None),
            (LaunchHarness::Pi, Some(true), Some("--approve")),
            (LaunchHarness::Pi, Some(false), Some("--no-approve")),
        ] {
            let mut choice = selection(harness);
            if harness == LaunchHarness::Pi {
                choice.model = Some("z-ai/glm-5.3".into());
            }
            choice.workspace_trust = trust;
            let compiled = compile(choice).expect("supported trust choice compiles");
            let argv = shell_words::split(&compiled.invocation).unwrap();
            assert_eq!(
                argv.iter()
                    .filter(|word| matches!(
                        word.as_str(),
                        "--trust-workspace" | "--trust" | "--approve" | "--no-approve"
                    ))
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
                expected_flag.into_iter().collect::<Vec<_>>()
            );
            assert_eq!(compiled.selection.workspace_trust, trust);
            if harness == LaunchHarness::Claude {
                assert_eq!(
                    compiled.invocation,
                    compile(selection(harness)).unwrap().invocation
                );
            }
            assert_eq!(compiled.selection.permissions, harness.omitted_permission());
        }

        // Codex's effort and trust reach the process through the
        // supervisor's per-session profile, which reads them from the
        // selection; neither start nor resume carries a `-c` for them, so
        // no command line names the same setting a second time.
        for trust in [true, false] {
            let mut choice = selection(LaunchHarness::Codex);
            choice.effort = Some(LaunchEffort::High.into());
            choice.workspace_trust = Some(trust);
            let compiled = compile(choice).unwrap();
            let argv = shell_words::split(&compiled.invocation).unwrap();
            assert_eq!(compiled.selection.workspace_trust, Some(trust));
            assert_eq!(compiled.selection.effort, Some(LaunchEffort::High.into()));
            assert_eq!(
                compiled.selection.permissions,
                Some(LaunchPermission::Guarded)
            );
            let expected = ["codex", "--approve-for-me"];
            assert_eq!(argv, expected);
            assert_eq!(
                compiled.resume_template.unwrap(),
                [expected.as_slice(), &["resume", CONVERSATION_PLACEHOLDER]].concat()
            );
        }
        for harness in [LaunchHarness::OpenCode, LaunchHarness::Goose] {
            let mut choice = selection(harness);
            choice.workspace_trust = Some(true);
            assert_eq!(
                compile(choice).unwrap_err(),
                "workspace trust is not offered by this harness"
            );
        }
    }

    /// Every supported old trust value can be replaced with Settings' result
    /// without changing the compiler's other words or its resume contract.
    /// This also pins the old false forms that retained sessions still use.
    #[test]
    fn stored_trust_replacement_matches_current_composition() {
        for harness in LaunchHarness::BUILT_INS
            .iter()
            .copied()
            .filter(|harness| harness.offers_workspace_trust())
        {
            for previous in [None, Some(false), Some(true)] {
                let mut choice = selection(harness);
                choice.workspace_trust = previous;
                let source = super::compile(choice.clone()).unwrap();
                assert_eq!(source.agent_selection().unwrap().workspace_trust, previous);
                for next in [None, Some(true)] {
                    choice.workspace_trust = next;
                    assert_eq!(
                        super::with_workspace_trust(source.clone(), next).unwrap(),
                        super::compile(choice.clone()).unwrap(),
                        "{harness:?}: {previous:?} to {next:?}",
                    );
                }
            }
        }
    }

    /// Cloning is not permission migration or model validation. A historic
    /// launch may omit today's safety flags and carry words the current
    /// catalog would not compose; only its trust segment may change.
    #[test]
    fn stored_trust_replacement_preserves_historical_nontrust_words() {
        for (harness, program) in [
            (LaunchHarness::Codex, "codex"),
            (LaunchHarness::Muse, "muse"),
            (LaunchHarness::Pi, "pi"),
        ] {
            let mut choice = selection(harness);
            choice.permissions = None;
            choice.model = Some("historical model spelling".into());
            choice.workspace_trust = Some(true);
            let mut prefix = vec![
                program.to_string(),
                "--historic-option".into(),
                "old-value".into(),
            ];
            let nontrust_prefix = prefix.clone();
            prefix.extend(historical_trust_words(harness, Some(true)));
            let mut start = prefix.clone();
            start.push(FARHELM_ARGS_PLACEHOLDER.into());
            let suffix = vec![
                "historic-resume-selector".to_string(),
                CONVERSATION_PLACEHOLDER.into(),
                FARHELM_ARGS_PLACEHOLDER.into(),
            ];
            let mut resume = prefix;
            resume.extend(suffix.clone());
            let source = SessionLaunch::Agent {
                custom_reporting: None,
                selection: choice,
                start,
                resume: Some(resume),
            };
            assert_eq!(source.agent_selection().unwrap().permissions, None);
            let cleared = super::with_workspace_trust(source, None).unwrap();
            let SessionLaunch::Agent {
                selection,
                start,
                resume,
                ..
            } = cleared
            else {
                panic!("agent")
            };
            assert_eq!(selection.permissions, None);
            assert_eq!(
                selection.model.as_deref(),
                Some("historical model spelling")
            );
            assert_eq!(selection.workspace_trust, None);
            let mut expected_start = nontrust_prefix.clone();
            expected_start.push(FARHELM_ARGS_PLACEHOLDER.into());
            assert_eq!(start, expected_start);
            let mut expected_resume = nontrust_prefix;
            expected_resume.extend(suffix);
            assert_eq!(resume, Some(expected_resume));
        }
    }

    /// The pre-launch-kinds compiler stored a shell-joined start, while the
    /// Codex/Pi integrations copied that original argv and appended their
    /// selector. Conversion adds the final Farhelm markers. These are those
    /// actual generated shapes, including Codex's historic permission omission;
    /// enabling Settings must not strand their otherwise supported clones.
    #[test]
    fn stored_trust_replacement_accepts_pre_launch_kind_agent_conversions() {
        for (harness, kind, model, permissions, base, suffix) in [
            (
                LaunchHarness::Codex,
                AgentKind::Codex,
                "gpt-6-luna",
                None,
                vec![
                    "codex",
                    "-m",
                    "gpt-6-luna",
                    "-c",
                    "model_reasoning_effort=high",
                ],
                vec!["resume", CONVERSATION_PLACEHOLDER],
            ),
            (
                LaunchHarness::Pi,
                AgentKind::Pi,
                "z-ai/glm-5.3",
                Some(LaunchPermission::Yolo),
                vec![
                    "pi",
                    "--provider",
                    "openrouter",
                    "--model",
                    "z-ai/glm-5.3",
                    "--thinking",
                    "high",
                ],
                vec!["--session", CONVERSATION_PLACEHOLDER],
            ),
        ] {
            for previous in [None, Some(false), Some(true)] {
                let mut original: Vec<String> =
                    base.iter().map(|word| (*word).to_string()).collect();
                original.extend(historical_trust_words(harness, previous));
                let mut old_resume = original.clone();
                old_resume.extend(suffix.iter().map(|word| (*word).to_string()));
                let selection = LaunchSelection {
                    custom_agent: None,
                    harness,
                    model: Some(model.into()),
                    effort: Some(LaunchEffort::High.into()),
                    permissions,
                    guarded_reviewer: None,
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: previous,
                };
                let converted = SessionLaunch::from_pre_launch_kinds(
                    &shell_words::join(original),
                    kind,
                    Some(old_resume),
                    Some(selection),
                );
                assert!(
                    matches!(converted, SessionLaunch::Agent { .. }),
                    "premise: the historical structured row remains Agent, not a refused Legacy copy"
                );
                converted.validate_new().unwrap();
                for next in [None, Some(true)] {
                    let normalized = super::with_workspace_trust(converted.clone(), next).unwrap();
                    let SessionLaunch::Agent {
                        selection,
                        start,
                        resume,
                        ..
                    } = normalized
                    else {
                        panic!("agent")
                    };
                    assert_eq!(selection.permissions, permissions);
                    assert_eq!(selection.model.as_deref(), Some(model));
                    assert_eq!(selection.workspace_trust, next);
                    let mut expected: Vec<String> =
                        base.iter().map(|word| (*word).to_string()).collect();
                    // An unchanged choice leaves the saved words alone, an
                    // earlier helm's Codex marker included.
                    if next == previous {
                        expected.extend(historical_trust_words(harness, previous));
                    } else {
                        expected.extend(
                            super::workspace_trust_arguments(harness, next)
                                .iter()
                                .map(|word| (*word).to_string()),
                        );
                    }
                    let mut expected_resume = expected.clone();
                    expected.push(FARHELM_ARGS_PLACEHOLDER.into());
                    expected_resume.extend(suffix.iter().map(|word| (*word).to_string()));
                    expected_resume.push(FARHELM_ARGS_PLACEHOLDER.into());
                    assert_eq!(start, expected, "{harness:?}, {previous:?} to {next:?}");
                    assert_eq!(resume, Some(expected_resume));
                }
            }
        }
    }

    /// Trust-looking custom permission words belong to the user, not this
    /// setting. Matching only the compiler's trailing segment avoids stripping
    /// those words while normalizing the separately recorded trust choice.
    #[test]
    fn stored_trust_replacement_keeps_custom_words_and_command_launches() {
        for harness in [LaunchHarness::Codex, LaunchHarness::Muse] {
            let mut choice = selection(harness);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags = Some(vec!["--trust-workspace".into(), "--approve".into()]);
            choice.workspace_trust = Some(true);
            let source = super::compile(choice.clone()).unwrap();
            choice.workspace_trust = None;
            assert_eq!(
                super::with_workspace_trust(source, None).unwrap(),
                super::compile(choice).unwrap(),
            );
        }
        let command = SessionLaunch::plain_command("codex -c '{codex:trusted-cwd}'");
        assert_eq!(
            super::with_workspace_trust(command.clone(), None).unwrap(),
            command
        );
        for harness in LaunchHarness::BUILT_INS
            .iter()
            .copied()
            .filter(|harness| !harness.offers_workspace_trust())
        {
            let source = super::compile(selection(harness)).unwrap();
            assert_eq!(
                super::with_workspace_trust(source.clone(), Some(true)).unwrap(),
                source
            );
        }
    }

    /// A source whose selected trust does not occupy the compiler boundary
    /// cannot be repaired by guessing. Rejecting the edit preserves the
    /// original-source YOLO proof instead of laundering arbitrary argv.
    ///
    /// Spec: the edit is refused when the start command lacks its Farhelm
    /// marker, when a flag-based harness's trust words are not at the
    /// boundary, when a saved Codex command carries an earlier helm's marker
    /// for a different choice than its selection records, and when the resume
    /// command does not share the start command's boundary. Words after the
    /// marker that aren't the Custom `--` tail are refused too, which
    /// `stored_trust_replacement_accepts_every_delimiter_layout` covers.
    #[test]
    fn stored_trust_replacement_refuses_unrecognized_boundaries() {
        let mut choice = selection(LaunchHarness::Codex);
        choice.workspace_trust = Some(true);
        let source = super::compile(choice).unwrap();
        let SessionLaunch::Agent { start, .. } = &source else {
            panic!("agent")
        };
        assert_eq!(
            start.last().map(String::as_str),
            Some(FARHELM_ARGS_PLACEHOLDER)
        );
        let mut missing_marker = source.clone();
        let SessionLaunch::Agent { start, .. } = &mut missing_marker else {
            panic!("agent")
        };
        start.pop();
        assert!(super::with_workspace_trust(missing_marker, None).is_err());

        let mut muse = selection(LaunchHarness::Muse);
        muse.workspace_trust = Some(true);
        let mut wrong_trust = super::compile(muse).unwrap();
        let SessionLaunch::Agent { start, .. } = &mut wrong_trust else {
            panic!("agent")
        };
        let index = start.len() - 2;
        assert_eq!(
            start[index], "--trust-workspace",
            "premise: Muse's trust flag"
        );
        start[index] = "unrecognized-trust-word".into();
        assert!(super::with_workspace_trust(wrong_trust, None).is_err());

        // Codex compiles no trust words today, so only an earlier helm's
        // marker can sit at its boundary, and only for the recorded choice.
        for (recorded, carried) in [
            (Some(true), Some(false)),
            (Some(false), Some(true)),
            (None, Some(true)),
        ] {
            let mut choice = selection(LaunchHarness::Codex);
            choice.workspace_trust = recorded;
            let mut prefix = vec!["codex".to_string()];
            prefix.extend(historical_trust_words(LaunchHarness::Codex, carried));
            let mut start = prefix.clone();
            start.push(FARHELM_ARGS_PLACEHOLDER.into());
            let mut resume = prefix;
            resume.extend(
                ["resume", CONVERSATION_PLACEHOLDER, FARHELM_ARGS_PLACEHOLDER].map(str::to_string),
            );
            let mismatched = SessionLaunch::Agent {
                custom_reporting: None,
                selection: choice,
                start,
                resume: Some(resume),
            };
            for next in [None, Some(true), Some(false)] {
                if next != recorded {
                    assert!(
                        super::with_workspace_trust(mismatched.clone(), next).is_err(),
                        "{recorded:?} recorded, {carried:?} carried, to {next:?}"
                    );
                }
            }
        }

        let mut wrong_resume = source;
        let SessionLaunch::Agent { resume, .. } = &mut wrong_resume else {
            panic!("agent")
        };
        resume.as_mut().unwrap()[0] = "another-program".into();
        assert!(super::with_workspace_trust(wrong_resume, None).is_err());
    }

    /// Why: `farhelm agent clone` and `farhelm spawn --inherit-agent` copy a
    /// saved command and only recompute its trust. Commands with a bare `--` in
    /// Custom flags have been saved in several word orders, and refusing one
    /// would break those copies for a session the user still has. Cutting at
    /// the wrong place would change the user's words.
    ///
    /// Spec (R-B6R2W): in every saved layout a trust change edits only the
    /// trust words and leaves the selector, `{farhelm_args}` and the `--` tail
    /// where they were. Undoing the change restores the command when the trust
    /// words were before the tail or absent. Two older layouts that kept them
    /// behind the tail don't come back: a Codex marker is gone for good
    /// (R-Q3STY), and Muse's option returns before the `--`, where Muse reads
    /// it. Any other words after `{farhelm_args}`, and a command without it,
    /// are refused.
    #[test]
    fn stored_trust_replacement_accepts_every_delimiter_layout() {
        const SLOT: &[&str] = &[FARHELM_ARGS_PLACEHOLDER];
        const OPTIONS: &[&str] = &["--mode", "auto"];
        // The tail holds a trust-looking word that belongs to the user.
        const TAIL: &[&str] = &["--", "literal operand", "--trust-workspace"];
        let words = |parts: &[&[&str]]| -> Vec<String> {
            parts
                .concat()
                .iter()
                .map(|word| (*word).to_string())
                .collect()
        };
        let saved = |harness, trust, start: Vec<String>, resume: Vec<String>| {
            let mut choice = selection(harness);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags = Some(words(&[OPTIONS, TAIL]));
            choice.workspace_trust = trust;
            SessionLaunch::Agent {
                custom_reporting: None,
                selection: choice,
                start,
                resume: Some(resume),
            }
        };
        let change = |launch: &SessionLaunch, trust| {
            super::with_workspace_trust(launch.clone(), trust).unwrap()
        };

        for harness in [
            LaunchHarness::Claude,
            LaunchHarness::Codex,
            LaunchHarness::Muse,
            LaunchHarness::Antigravity,
            LaunchHarness::GrokBuild,
        ] {
            let program = &[
                &[super::program(harness)][..],
                super::program_arguments(harness),
            ]
            .concat()[..];
            let selector = super::resume_arguments(harness).unwrap();
            let trust_words = |trust| super::workspace_trust_arguments(harness, trust);

            // Today's layout, for both choices.
            let current = |trust| {
                let options = [program, OPTIONS, trust_words(trust)].concat();
                saved(
                    harness,
                    trust,
                    words(&[&options, SLOT, TAIL]),
                    words(&[&options, selector, SLOT, TAIL]),
                )
            };
            assert_eq!(
                current(Some(true)),
                super::compile(current(Some(true)).agent_selection().unwrap().clone()).unwrap(),
                "premise: {harness:?}'s current layout is the one compiled today"
            );

            // The placeholder last, with any trust words before the tail. The
            // selector followed the tail everywhere at first. The last helm
            // to save this layout put it before the tail for Antigravity
            // only, of the agents here, but nothing in the edit depends on
            // the agent type.
            let selector_after_tail = |trust| {
                let options = [program, OPTIONS, trust_words(trust)].concat();
                saved(
                    harness,
                    trust,
                    words(&[&options, TAIL, SLOT]),
                    words(&[&options, TAIL, selector, SLOT]),
                )
            };
            let selector_before_tail = |trust| {
                let options = [program, OPTIONS, trust_words(trust)].concat();
                saved(
                    harness,
                    trust,
                    words(&[&options, TAIL, SLOT]),
                    words(&[&options, selector, TAIL, SLOT]),
                )
            };
            let on = Some(true);
            for (layout, untrusted, trusted) in [
                ("current", current(None), current(on)),
                (
                    "selector after the tail",
                    selector_after_tail(None),
                    selector_after_tail(on),
                ),
                (
                    "selector before the tail",
                    selector_before_tail(None),
                    selector_before_tail(on),
                ),
            ] {
                // Each direction is the other's undo.
                assert_eq!(change(&untrusted, on), trusted, "{harness:?}, {layout}, on");
                assert_eq!(
                    change(&trusted, None),
                    untrusted,
                    "{harness:?}, {layout}, off"
                );
            }
        }

        // An earlier helm put Codex's and Muse's trust words after the tail.
        // The last column is what setting the same choice again writes today.
        let trailing: [(LaunchHarness, Option<bool>, &[&str]); 3] = [
            (LaunchHarness::Codex, Some(true), &[]),
            (LaunchHarness::Codex, Some(false), &[]),
            (LaunchHarness::Muse, Some(true), &["--trust-workspace"]),
        ];
        for (harness, recorded, new_words) in trailing {
            let command = [&[super::program(harness)], OPTIONS].concat();
            let selector = super::resume_arguments(harness).unwrap();
            let old_words = historical_trust_words(harness, recorded);
            let old_words: Vec<&str> = old_words.iter().map(String::as_str).collect();
            assert!(
                !old_words.is_empty(),
                "premise: {harness:?} had trust words"
            );
            let old = saved(
                harness,
                recorded,
                words(&[&command, TAIL, &old_words, SLOT]),
                words(&[&command, TAIL, &old_words, selector, SLOT]),
            );
            let removed = change(&old, None);
            assert_eq!(
                removed,
                saved(
                    harness,
                    None,
                    words(&[&command, TAIL, SLOT]),
                    words(&[&command, TAIL, selector, SLOT]),
                ),
                "{harness:?}, {recorded:?} removed"
            );
            assert_eq!(
                change(&removed, recorded),
                saved(
                    harness,
                    recorded,
                    words(&[&command, new_words, TAIL, SLOT]),
                    words(&[&command, new_words, TAIL, selector, SLOT]),
                ),
                "{harness:?}, {recorded:?} set again"
            );
        }

        // A wrapper can end in a `--` of its own, and the words around the
        // program can then match the tail. The tail after the placeholder is
        // the one that counts.
        let mut choice = selection(LaunchHarness::Muse);
        choice.wrapper_prefix = Some(["run", "--"].map(String::from).into());
        choice.permissions = Some(LaunchPermission::Custom);
        choice.permission_flags = Some(["--", "muse"].map(String::from).into());
        let wrapped = super::compile(choice.clone()).unwrap();
        assert_eq!(
            wrapped.start_argv().unwrap(),
            ["run", "--", "muse", FARHELM_ARGS_PLACEHOLDER, "--", "muse"],
            "premise: the words before the placeholder end like the tail"
        );
        choice.workspace_trust = Some(true);
        assert_eq!(
            change(&wrapped, Some(true)),
            super::compile(choice).unwrap()
        );

        // Muse, whose trust words would otherwise be written into these.
        let command = [&["muse"], OPTIONS].concat();
        // The message matters: these also differ from the resume command, which
        // is a refusal of its own.
        let after_slot = "unexpected trailing arguments";
        for (case, start, refusal) in [
            (
                "no placeholder",
                words(&[&command, TAIL]),
                "isn't in a format Farhelm recognizes",
            ),
            (
                "part of the tail",
                words(&[&command, SLOT, &TAIL[..2]]),
                after_slot,
            ),
            (
                "more than the tail",
                words(&[&command, SLOT, TAIL, &["extra"]]),
                after_slot,
            ),
            (
                "other words",
                words(&[&command, TAIL, SLOT, &["extra"]]),
                after_slot,
            ),
        ] {
            let resume = words(&[&command, &["resume", CONVERSATION_PLACEHOLDER], SLOT, TAIL]);
            let launch = saved(LaunchHarness::Muse, None, start, resume);
            let error = super::with_workspace_trust(launch, Some(true)).unwrap_err();
            assert!(
                error.contains(refusal),
                "{case}: refused, but not for its own reason: {error}"
            );
        }
    }

    /// Why: a Codex launch saved before protocol 106 carries its trust as
    /// `-c {codex:trusted-cwd}` (or untrusted) and its effort as
    /// `-c model_reasoning_effort=...`, beside the old Guarded flags. Codex
    /// deprecated `-c`, and an agent's clone or inherited spawn of such a
    /// launch re-resolves trust. The supervisor puts the new choice in the
    /// launch's per-session profile, but a `-c` override outranks the profile,
    /// so an old marker left in place would keep handing Codex the old answer.
    ///
    /// Spec: changing such a launch's trust removes the marker from both
    /// commands, adds no trust words, records the new choice in the
    /// selection, and keeps every other saved word (effort, the old Guarded
    /// flags, the resume selector); an unchanged choice leaves the launch
    /// exactly as saved.
    #[test]
    fn stored_trust_replacement_strips_an_earlier_helms_codex_markers() {
        let nontrust: Vec<String> = [
            "codex",
            "-c",
            "model_reasoning_effort=high",
            "-a",
            "on-request",
            "-s",
            "workspace-write",
            "-c",
            r#"approvals_reviewer="auto_review""#,
        ]
        .map(str::to_string)
        .to_vec();
        let resume_suffix =
            ["resume", CONVERSATION_PLACEHOLDER, FARHELM_ARGS_PLACEHOLDER].map(str::to_string);
        for previous in [Some(true), Some(false)] {
            let mut choice = selection(LaunchHarness::Codex);
            choice.permissions = Some(LaunchPermission::Guarded);
            choice.effort = Some(LaunchEffort::High.into());
            choice.workspace_trust = previous;
            let mut prefix = nontrust.clone();
            prefix.extend(historical_trust_words(LaunchHarness::Codex, previous));
            let mut start = prefix.clone();
            start.push(FARHELM_ARGS_PLACEHOLDER.into());
            let mut resume = prefix;
            resume.extend(resume_suffix.clone());
            let saved = SessionLaunch::Agent {
                custom_reporting: None,
                selection: choice.clone(),
                start,
                resume: Some(resume),
            };
            assert_eq!(
                super::with_workspace_trust(saved.clone(), previous).unwrap(),
                saved,
                "{previous:?} unchanged"
            );
            for next in [None, Some(true), Some(false)] {
                if next == previous {
                    continue;
                }
                let SessionLaunch::Agent {
                    selection,
                    start,
                    resume,
                    ..
                } = super::with_workspace_trust(saved.clone(), next).unwrap()
                else {
                    panic!("agent")
                };
                assert_eq!(selection.workspace_trust, next);
                assert_eq!(
                    selection,
                    LaunchSelection {
                        workspace_trust: next,
                        ..choice.clone()
                    }
                );
                let mut expected_start = nontrust.clone();
                expected_start.push(FARHELM_ARGS_PLACEHOLDER.into());
                assert_eq!(start, expected_start, "{previous:?} to {next:?}");
                let mut expected_resume = nontrust.clone();
                expected_resume.extend(resume_suffix.clone());
                assert_eq!(resume, Some(expected_resume), "{previous:?} to {next:?}");
            }
        }
    }

    /// Why: Farhelm passes Codex its per-session settings with
    /// `--profile <name>` (R-46AQ9), and Codex 0.177.1 refuses a second
    /// `--profile`, so a user's own profile option in Custom flags would make
    /// every such launch fail at start, after the session was created.
    ///
    /// Spec (R-QTED7, R-DHX8N): Codex Custom flags holding `-p` or `--profile` in any
    /// spelling the CLI accepts (separate value, `-pVALUE`, `-p=VALUE`,
    /// `--profile=VALUE`) before a bare `--` are refused with a message that
    /// says Farhelm uses `--profile` itself; the same words compile after
    /// `--`, in a wrapper prefix, and on another harness. In the launch with
    /// the `--`, `{farhelm_args}` stands before it.
    #[test]
    fn codex_custom_flags_refuse_a_profile_option_before_the_delimiter() {
        let spellings: [&[&str]; 6] = [
            &["-p", "mine"],
            &["-pmine"],
            &["-p=mine"],
            &["--profile", "mine"],
            &["--profile=mine"],
            &["-s", "read-only", "--profile", "mine"],
        ];
        for words in spellings {
            let words: Vec<String> = words.iter().map(|word| (*word).to_string()).collect();
            let mut choice = selection(LaunchHarness::Codex);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags = Some(words.clone());
            let error = super::compile(choice.clone()).unwrap_err();
            assert!(
                error.contains("Farhelm uses --profile itself"),
                "{words:?}: {error}"
            );

            let mut other = choice.clone();
            other.harness = LaunchHarness::Muse;
            super::compile(other).expect("the profile option is reserved only on Codex");

            let mut delimited = vec!["-s".to_string(), "read-only".into(), "--".into()];
            delimited.extend(words.iter().cloned());
            choice.permission_flags = Some(delimited);
            choice.wrapper_prefix = Some(words.clone());
            let launch =
                super::compile(choice).expect("operands and wrapper words are not scanned");
            // Farhelm's own `--profile` travels in `{farhelm_args}`, so it has
            // to stand before the user's `--`, where Codex reads options
            // (R-DHX8N).
            let mut expected = words.clone();
            expected.extend(
                ["codex", "-s", "read-only", FARHELM_ARGS_PLACEHOLDER, "--"].map(str::to_string),
            );
            expected.extend(words);
            assert_eq!(launch.start_argv().unwrap(), expected);
        }
        for harmless in [&["--sandbox", "read-only"][..], &["--search"][..]] {
            let mut choice = selection(LaunchHarness::Codex);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags =
                Some(harmless.iter().map(|word| (*word).to_string()).collect());
            super::compile(choice).expect("other options are the user's");
        }
    }

    /// Claude silently honors only the last `--settings`. Accepting the
    /// user's flag in a new launch would force the supervisor to skip
    /// conversation tracking to preserve the user's deny rules.
    ///
    /// Spec (R-QTED7, R-DHX8N): Claude Custom flags holding `--settings`,
    /// with its value separate or joined, before a bare `--` are refused with
    /// a message that says Farhelm uses the flag itself and where to put the
    /// settings instead. `--setting-sources` is a different option and is
    /// accepted, and so are the same words after `--`, in a wrapper prefix,
    /// and on another harness. In the launch with the `--`,
    /// `{farhelm_args}` stands before it.
    #[test]
    fn claude_custom_flags_refuse_a_settings_option_before_the_delimiter() {
        let spellings: [&[&str]; 3] = [
            &["--settings", "mine.json"],
            &["--settings=mine.json"],
            &["--permission-mode", "plan", "--settings", "{}"],
        ];
        for words in spellings {
            let words: Vec<String> = words.iter().map(|word| (*word).to_string()).collect();
            let mut choice = selection(LaunchHarness::Claude);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags = Some(words.clone());
            let error = super::compile(choice.clone()).unwrap_err();
            assert!(
                error.contains("Farhelm uses --settings itself")
                    && error.contains("Claude's own settings files"),
                "{words:?}: {error}"
            );

            let mut other = choice.clone();
            other.harness = LaunchHarness::Antigravity;
            super::compile(other).expect("the settings option is reserved only on Claude");

            let mut delimited = vec!["--permission-mode".to_string(), "plan".into(), "--".into()];
            delimited.extend(words.iter().cloned());
            choice.permission_flags = Some(delimited);
            choice.wrapper_prefix = Some(words.clone());
            let launch =
                super::compile(choice).expect("operands and wrapper words are not scanned");
            let mut expected = words.clone();
            expected.extend(
                [
                    "claude",
                    "--permission-mode",
                    "plan",
                    FARHELM_ARGS_PLACEHOLDER,
                    "--",
                ]
                .map(str::to_string),
            );
            expected.extend(words);
            assert_eq!(launch.start_argv().unwrap(), expected);
        }
        for harmless in [
            &["--setting-sources", "user"][..],
            &["--setting-sources=user"][..],
            &["--permission-mode", "plan"][..],
        ] {
            let mut choice = selection(LaunchHarness::Claude);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags =
                Some(harmless.iter().map(|word| (*word).to_string()).collect());
            super::compile(choice).expect("other options are the user's");
        }
    }

    /// Why: Farhelm passes Codex `--no-daemon` and, while it follows the
    /// conversation, `--dangerously-bypass-hook-trust`, and it passes OMP its
    /// own instructions with `--append-system-prompt`. A user's own in Custom
    /// flags started beside it. For OMP, which keeps only the last one, that
    /// dropped the user's instructions with nothing said.
    ///
    /// Spec (R-QTED7, R-DHX8N): each of these options, with a value separate
    /// or joined, before a bare `--` is refused on its own harness with a
    /// message that names the option and says that Farhelm passes it. The
    /// message about hook trust says when, since a launch without hooks does
    /// not carry it. The same words are accepted after `--`, in a wrapper
    /// prefix, and on another harness, and so are options with similar names
    /// and the other ones Farhelm passes (Codex's `--enable`, OMP's `-e`).
    #[test]
    fn custom_flags_refuse_the_other_options_farhelm_passes() {
        let custom = |harness, words: &[&str]| {
            let mut choice = selection(harness);
            choice.permissions = Some(LaunchPermission::Custom);
            choice.permission_flags = Some(words.iter().map(|word| (*word).into()).collect());
            choice
        };
        const CODEX: LaunchHarness = LaunchHarness::Codex;
        const OMP: LaunchHarness = LaunchHarness::Omp;
        const GROK: LaunchHarness = LaunchHarness::GrokBuild;
        let refused: [(LaunchHarness, LaunchHarness, &[&str], &str); 12] = [
            (
                GROK,
                CODEX,
                &["--always-approve", "--cwd", "/b"],
                "Remove the --cwd option from Custom permission flags and choose the folder in \
                 Farhelm instead. Grok Build 2.x would work in, and could trust, a folder that \
                 Farhelm doesn't show.",
            ),
            (GROK, CODEX, &["--cwd=/b"], "Remove the --cwd option"),
            (
                CODEX,
                OMP,
                &["--no-daemon"],
                "Remove the --no-daemon option from Custom permission flags. Farhelm already \
                 passes it to Codex.",
            ),
            (CODEX, OMP, &["--no-daemon=true"], "--no-daemon option"),
            (
                CODEX,
                OMP,
                &["--search", "--dangerously-bypass-hook-trust"],
                "Farhelm passes it to Codex when it follows the conversation.",
            ),
            (
                CODEX,
                OMP,
                &["--dangerously-bypass-hook-trust=true"],
                "--dangerously-bypass-hook-trust option",
            ),
            (
                OMP,
                CODEX,
                &["--append-system-prompt", "Never touch prod."],
                "Farhelm uses it for its own instructions, and OMP keeps only the last one. Put \
                 your instructions in the first message instead.",
            ),
            (
                OMP,
                CODEX,
                &["--append-system-prompt=Never touch prod."],
                "--append-system-prompt option",
            ),
            (
                OMP,
                CODEX,
                &["--mode", "ask", "--append-system-prompt", "x"],
                "--append-system-prompt option",
            ),
            (
                GROK,
                CODEX,
                &["--always-approve", "--rules", "Be brief."],
                "Farhelm uses --rules for its own instructions, and Grok keeps only the last one. \
                 Put your instructions in one of Grok's rules files instead.",
            ),
            (GROK, CODEX, &["--rules=Be brief."], "Remove any --rules"),
            (
                GROK,
                CODEX,
                &["--append-system-prompt", "Be brief."],
                "--append-system-prompt option",
            ),
        ];
        for (harness, other, words, message) in refused {
            let error = super::compile(custom(harness, words)).unwrap_err();
            assert!(error.contains(message), "{words:?}: {error}");

            super::compile(custom(other, words)).expect("reserved only on its own harness");

            let mut delimited = vec!["--"];
            delimited.extend(words);
            let mut choice = custom(harness, &delimited);
            choice.wrapper_prefix = Some(words.iter().map(|word| (*word).into()).collect());
            super::compile(choice).expect("operands and wrapper words are not scanned");
        }
        let accepted: [(LaunchHarness, &[&str]); 5] = [
            (CODEX, &["--enable", "hooks"]),
            (CODEX, &["--no-daemonize"]),
            (OMP, &["-e", "mine.ts"]),
            (OMP, &["--append-system-prompt-file", "mine.md"]),
            (GROK, &["--always-approve", "--rules-like", "x"]),
        ];
        for (harness, words) in accepted {
            super::compile(custom(harness, words)).expect("other options are the user's");
        }
    }
}
