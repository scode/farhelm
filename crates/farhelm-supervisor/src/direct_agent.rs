//! Directly integrated agents: the supervisor speaks the agent's own
//! protocol instead of showing its terminal, and turns what the agent
//! reports into the direct-agent stream (`farhelm_proto::direct_agent`)
//! its viewers render. Experimental (`CONTRACT/direct-agents.md`).
//!
//! The agent runs in an agent host (`crates/agent-host`), a process of its
//! own that outlives the supervisor and keeps the agent's output and the
//! runtime's latest checkpoint, the way a terminal host keeps a terminal.
//! The supervisor side is three layers:
//!
//! 1. **The runtime** (`runtime`): one per running direct agent, owning the
//!    connection to its host on a supervisor-owned task. It reassembles the
//!    agent's output into lines, keeps the bounded transcript
//!    (`transcript`), records every outbound message before it is sent and
//!    settles each against the host's input positions, checkpoints into the
//!    host (`checkpoint`), derives status, and serves viewers. It knows no
//!    protocol: it drives one through the thin `driver::DirectAgentDriver`
//!    trait.
//! 2. **The protocol driver** speaks ACP version 1, the Codex app-server
//!    protocol or the Claude adapter's stdio protocol. Each turns lines
//!    and user input into effects without doing I/O.
//! 3. **The harness adapter** (`antigravity`): what is one agent's own on
//!    top of its protocol (Antigravity's Guarded mode, its instructions
//!    key).
//!
//! Which driver and adapter a session gets is the per-kind decision
//! `crate::agent_kind::direct_driver`. [`restore_driver`], [`new_driver`],
//! [`create_launch_cwd`], [`needs_claude_adapter`] and [`requires_session_uploads`] must agree on that choice.
//!
//! This module is the agent's side. The session's side lives in
//! `crate::service`: the stream served to viewers (`direct_stream`), and the
//! lifecycle (`service::core::direct_agents`): spawning the agent host from
//! a launch, adopting it again at supervisor start, the orderly stop,
//! Restart, Delete and the startup reclaim of orphaned agent hosts.

pub(crate) mod acp;
mod ansi;
pub(crate) mod antigravity;
pub(crate) mod checkpoint;
pub(crate) mod claude;
pub(crate) mod codex;
pub(crate) mod driver;
mod json;
mod probe;
pub(crate) mod prompts;
pub(crate) mod runtime;
pub(crate) mod transcript;

use farhelm_proto::AgentKind;

use crate::agent_kind::{DirectDriver, direct_driver};
use checkpoint::Unreadable;
use driver::{DirectAgentDriver, LaunchPlan};

pub(crate) use runtime::{CoreInstall, DirectAgentHandle, DirectEventBatch, DirectStatus};

/// Protocol names are permanent. They identify the decoder for the
/// driver's private state independently of the enclosing format number.
pub(crate) const PROTOCOL_ACP: &str = "acp";
pub(crate) const PROTOCOL_CODEX: &str = "codex";
pub(crate) const PROTOCOL_CLAUDE: &str = "claude";

/// Antigravity (Farhelm)'s adapter.
static ANTIGRAVITY_ACP: antigravity::AntigravityAcp = antigravity::AntigravityAcp;

/// Codex checks the thread's folder verbatim on resume. Claude needs the
/// same resolved path for the readiness probe and the subsequent Query.
/// Only fresh checkouts lack a canonical path. Allocation replaces their
/// planned path before launch.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn create_launch_cwd(kind: AgentKind, cwd: &str, canonical: Option<&str>) -> String {
    match direct_driver(kind) {
        Some(DirectDriver::CodexDirect | DirectDriver::ClaudeDirect) => canonical.unwrap_or(cwd),
        Some(DirectDriver::AntigravityAcp) | None => cwd,
    }
    .to_owned()
}

/// Only Claude needs a supervisor-owned program and a verified host
/// installation before the session can be created.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn needs_claude_adapter(kind: AgentKind) -> bool {
    match direct_driver(kind) {
        Some(DirectDriver::ClaudeDirect) => true,
        Some(DirectDriver::AntigravityAcp | DirectDriver::CodexDirect) | None => false,
    }
}

/// Codex local image and audio inputs let the agent open a path
/// supplied by the viewer. Check every attachment in the prompt so
/// changing how an attachment is encoded cannot bypass the check.
#[warn(clippy::wildcard_enum_match_arm)]
fn requires_session_uploads(kind: AgentKind) -> bool {
    match direct_driver(kind) {
        Some(DirectDriver::CodexDirect) => true,
        Some(DirectDriver::ClaudeDirect | DirectDriver::AntigravityAcp) | None => false,
    }
}

/// Which agents need a mid-turn prompt drift test. Ask the same adapter a
/// new session uses, even if an older checkpoint still queues prompts.
#[cfg(any(test, feature = "test-seams"))]
#[warn(clippy::wildcard_enum_match_arm)]
pub fn takes_prompt_mid_turn_for_test(kind: AgentKind) -> bool {
    use antigravity::AcpAdapter;

    match direct_driver(kind) {
        Some(DirectDriver::AntigravityAcp) => ANTIGRAVITY_ACP.takes_prompt_mid_turn(),
        Some(DirectDriver::CodexDirect) => true,
        Some(DirectDriver::ClaudeDirect) | None => false,
    }
}

/// A driver with nothing sent yet for a session of `kind`, and the
/// protocol name its checkpoints record. The launch kind selects the
/// driver. Only Claude requires a readiness result. Refuse a mismatch
/// before the host starts, while the launch can still fail cleanly.
///
/// `run_tag` sets this run's tool call IDs apart from every other run's
/// (`acp::AcpState::run_tag`, R-5B6V2): [`fresh_run_tag`] for a real run,
/// and a fixed value in a test, so the checkpoint it writes is the same
/// every time.
pub(crate) fn new_driver(
    kind: AgentKind,
    installation: Option<claude::probe::Installation>,
    run_tag: u64,
) -> Option<(Box<dyn DirectAgentDriver>, &'static str)> {
    match (direct_driver(kind)?, installation) {
        (DirectDriver::ClaudeDirect, Some(found)) => Some((
            Box::new(claude::Query::new(run_tag, found)),
            PROTOCOL_CLAUDE,
        )),
        (DirectDriver::ClaudeDirect, None)
        | (DirectDriver::CodexDirect | DirectDriver::AntigravityAcp, Some(_)) => None,
        (DirectDriver::CodexDirect, None) => {
            Some((Box::new(codex::CodexDriver::new(run_tag)), PROTOCOL_CODEX))
        }
        (DirectDriver::AntigravityAcp, None) => Some((
            Box::new(acp::AcpDriver::new(&ANTIGRAVITY_ACP, run_tag)),
            PROTOCOL_ACP,
        )),
    }
}

/// The run tag tests give [`new_driver`] and [`initial_checkpoint`], so
/// the tool call IDs a test's run mints, and the checkpoints it writes
/// (the golden fixtures' among them), are the same every time.
#[cfg(test)]
pub(crate) const TEST_RUN_TAG: u64 = 0x0123_4567_89ab_cdef;

/// ACP and Codex fixtures need stable call IDs and no host lookup.
/// Claude fixtures supply an installation of their own.
#[cfg(test)]
fn fixture_driver(kind: AgentKind) -> (Box<dyn DirectAgentDriver>, &'static str) {
    new_driver(kind, None, TEST_RUN_TAG).expect("direct driver without a probe")
}

/// What a viewer sends for a prompt it has seen in the queue. Even
/// after release this target must never cancel the resulting turn.
#[cfg(test)]
pub(crate) fn take_back(id: &str) -> farhelm_proto::direct_agent::DirectAgentInput {
    use farhelm_proto::direct_agent::{DirectAgentInput, StopTarget};
    DirectAgentInput::Stop {
        target: StopTarget::Queued {
            prompt_id: id.to_owned(),
        },
    }
}

/// A random run tag for [`new_driver`], never 0.
///
/// It is a v4 UUID's first 64 bits: 60 random bits, so two runs of a
/// session practically never share a tag (and with it the tool call IDs
/// it mints, R-5B6V2), and the UUID's fixed version nibble, whose bits make
/// the tag non-zero. That matters: 0 is the tag a state adopted from
/// checkpoint format 1 or 2 mints under (`acp::AcpState::run_tag`), and a
/// fresh run must never mint the adopted run's IDs. A change of source
/// must keep both properties.
pub(crate) fn fresh_run_tag() -> u64 {
    uuid::Uuid::new_v4().as_u64_pair().0
}

/// The driver a checkpoint's saved state continues, for a session of
/// `kind`. The checkpoint's protocol must be the one `kind` runs: a host
/// whose checkpoint names another is not this session's to drive.
pub(crate) fn restore_driver(
    kind: AgentKind,
    protocol: &str,
    saved: serde_json::Value,
) -> Result<(Box<dyn DirectAgentDriver>, &'static str), Unreadable> {
    let Some(driver) = direct_driver(kind) else {
        return Err(Unreadable::Bound(format!(
            "a {kind:?} session runs in a terminal, not as a direct agent"
        )));
    };
    let expected = match driver {
        DirectDriver::ClaudeDirect => PROTOCOL_CLAUDE,
        DirectDriver::CodexDirect => PROTOCOL_CODEX,
        DirectDriver::AntigravityAcp => PROTOCOL_ACP,
    };
    if protocol != expected {
        return Err(Unreadable::Bound(format!(
            "the checkpoint's protocol doesn't match {expected:?}"
        )));
    }
    let invalid = |error: String| Unreadable::Body(format!("the driver state: {error}"));
    let restored: Box<dyn DirectAgentDriver> = match driver {
        DirectDriver::ClaudeDirect => Box::new(claude::Query::restore(saved).map_err(invalid)?),
        DirectDriver::CodexDirect => Box::new(codex::CodexDriver::restore(saved).map_err(invalid)?),
        DirectDriver::AntigravityAcp => {
            Box::new(acp::AcpDriver::restore(&ANTIGRAVITY_ACP, saved).map_err(invalid)?)
        }
    };
    Ok((restored, expected))
}

/// The agent protocols whose driver state a checkpoint can hold, by the
/// name the checkpoint records. Each protocol's driver owns its state's
/// shape, and the format-fit check ([`driver_state_fits_format`]) matches
/// on this exhaustively, so a new variant has to decide what that check
/// does for it. Only that: the name mapping ([`Self::named`]) is kept by
/// hand, and driver construction and restore dispatch on
/// [`DirectDriver`] and the protocol name instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckpointProtocol {
    /// [`PROTOCOL_ACP`]: the ACP driver's [`acp::AcpState`].
    Acp,
    /// Codex app-server state first appeared in format 11.
    Codex,
    /// A live Claude SDK Query first appears in format 15.
    Claude,
}

impl CheckpointProtocol {
    /// The protocol a checkpoint names, or `None` for a name this build
    /// does not know, which [`restore_driver`] refuses. A new variant needs
    /// its name added here as well.
    fn named(name: &str) -> Option<Self> {
        match name {
            PROTOCOL_ACP => Some(Self::Acp),
            PROTOCOL_CODEX => Some(Self::Codex),
            PROTOCOL_CLAUDE => Some(Self::Claude),
            _ => None,
        }
    }
}

/// Let each driver omit just the context reading from an oversized
/// checkpoint. The encoder retries before shedding any history.
fn omit_driver_context(protocol: &str, saved: &mut serde_json::Value) -> bool {
    match CheckpointProtocol::named(protocol) {
        Some(CheckpointProtocol::Acp) => acp::omit_context(saved),
        Some(CheckpointProtocol::Codex) => codex::omit_context(saved),
        Some(CheckpointProtocol::Claude) => false,
        None => false,
    }
}

/// Refuse driver state that the checkpoint format its header names cannot
/// hold (`checkpoint`, R-AE47K). State this build cannot read at all is
/// left for [`restore_driver`] to refuse, as is a protocol it does not
/// know.
pub(crate) fn driver_state_fits_format(
    format: u16,
    protocol: &str,
    saved: &serde_json::Value,
) -> Result<(), String> {
    let Some(protocol) = CheckpointProtocol::named(protocol) else {
        return Ok(());
    };
    match protocol {
        CheckpointProtocol::Acp => acp::state_fits_format(format, saved),
        CheckpointProtocol::Codex => codex::state_fits_format(format, saved),
        CheckpointProtocol::Claude => {
            if format < checkpoint::FORMAT_V15 {
                return Err("Claude requires format 15".into());
            }
            Ok(())
        }
    }
}

/// The initial checkpoint a direct agent's host is spawned with: the
/// launch plan, and for a Restart the transcript and prompt record. Every agent
/// host starts with one (`runtime`'s module docs, "Adoption"). `None` when
/// [`new_driver`] refuses the launch. `run_tag` is the run's.
pub(crate) fn initial_checkpoint(
    kind: AgentKind,
    installation: Option<claude::probe::Installation>,
    plan: LaunchPlan,
    carried: impl Into<runtime::CarriedRun>,
    run_tag: u64,
) -> Option<Vec<u8>> {
    let (mut driver, protocol) = new_driver(kind, installation, run_tag)?;
    let mut run = carried.into();
    // Only the transcript chosen at close belongs to this Restart. The
    // supervisor can retain prompts after losing the host and its replies.
    if plan.restart
        && let Some(id) = &plan.conversation
    {
        driver.prepare_restart(
            run.transcript.iter().any(transcript::is_conversation),
            run.interrupted_load.filter(|previous| previous == id),
        );
    }
    run.transcript.extend(run.warnings);
    let mut core = runtime::Core::fresh(plan, protocol, driver, run.transcript);
    if let Some((record, list)) = run.prompts {
        core.carry_prompts(record, list);
    }
    Some(checkpoint::encode(core.checkpoint_body()))
}

#[cfg(test)]
mod tests {
    /// Why: R-5B6V2 and R-AE47K: a state adopted from checkpoint format 1
    /// or 2 mints under tag 0, so a fresh run's tag must never be 0, or its
    /// IDs could repeat those of the session's adopted run. `fresh_run_tag`
    /// relies on a v4 UUID's fixed version bits for that, and on its random
    /// bits for two runs to differ. A sample cannot prove a source never
    /// returns 0; it catches a constant or zeroed source.
    ///
    /// Specified: a thousand fresh tags are all non-zero, and no two are
    /// equal.
    #[test]
    fn a_fresh_run_tag_is_never_zero_and_never_repeats() {
        let tags: Vec<u64> = (0..1000).map(|_| super::fresh_run_tag()).collect();
        assert!(tags.iter().all(|tag| *tag != 0));
        let distinct: std::collections::HashSet<u64> = tags.iter().copied().collect();
        assert_eq!(distinct.len(), tags.len());
    }
}
