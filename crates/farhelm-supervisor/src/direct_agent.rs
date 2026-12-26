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
//! 2. **The protocol driver** (`acp`): the Agent Client Protocol, version 1,
//!    as JSON-RPC 2.0 over newline-delimited JSON. Pure: lines and user
//!    input in, effects out.
//! 3. **The harness adapter** (`antigravity`): what is one agent's own on
//!    top of its protocol (Antigravity's Guarded mode, its instructions
//!    key).
//!
//! Which driver and adapter a session gets is the per-kind decision
//! `crate::agent_kind::direct_driver`; [`restore_driver`] and
//! [`new_driver`] are its only production readers.
//!
//! This module is the agent's side. The session's side lives in
//! `crate::service`: the stream served to viewers (`direct_stream`), and the
//! lifecycle (`service::core::direct_agents`): spawning the agent host from
//! a launch, adopting it again at supervisor start, the orderly stop,
//! Restart, Delete and the startup reclaim of orphaned agent hosts.

pub(crate) mod acp;
pub(crate) mod antigravity;
pub(crate) mod checkpoint;
pub(crate) mod driver;
pub(crate) mod prompts;
pub(crate) mod runtime;
pub(crate) mod transcript;

use std::sync::atomic::{AtomicU64, Ordering};

use farhelm_proto::AgentKind;
use farhelm_proto::direct_agent::DirectAgentOutput;

use crate::agent_kind::{DirectDriver, direct_driver};
use checkpoint::Unreadable;
use driver::{DirectAgentDriver, LaunchPlan};

pub(crate) use runtime::{CoreInstall, DirectAgentHandle, DirectEventBatch, DirectStatus};

/// The protocol name checkpoints (formats 1 to 10) record for the ACP
/// driver.
pub(crate) const PROTOCOL_ACP: &str = "acp";

/// Antigravity (Farhelm)'s adapter.
static ANTIGRAVITY_ACP: antigravity::AntigravityAcp = antigravity::AntigravityAcp;

/// Which agents need a mid-turn prompt drift test. Ask the same adapter a
/// new session uses, even if an older checkpoint still queues prompts.
#[cfg(any(test, feature = "test-seams"))]
#[warn(clippy::wildcard_enum_match_arm)]
pub fn takes_prompt_mid_turn_for_test(kind: AgentKind) -> bool {
    use antigravity::AcpAdapter;

    match direct_driver(kind) {
        Some(DirectDriver::AntigravityAcp) => ANTIGRAVITY_ACP.takes_prompt_mid_turn(),
        None => false,
    }
}

/// A driver with nothing sent yet for a session of `kind`, and the
/// protocol name its checkpoints record; `None` for a kind that runs in a
/// terminal.
///
/// `run_tag` sets this run's tool call IDs apart from every other run's
/// (`acp::AcpState::run_tag`, R-5B6V2): [`fresh_run_tag`] for a real run,
/// and a fixed value in a test, so the checkpoint it writes is the same
/// every time. `ids` names the prompts it queues ([`QueuedPromptIds`]).
pub(crate) fn new_driver(
    kind: AgentKind,
    run_tag: u64,
    ids: QueuedPromptIds,
) -> Option<(Box<dyn DirectAgentDriver>, &'static str)> {
    match direct_driver(kind)? {
        DirectDriver::AntigravityAcp => Some((
            Box::new(acp::AcpDriver::new(&ANTIGRAVITY_ACP, run_tag, ids)),
            PROTOCOL_ACP,
        )),
    }
}

/// The counter every production driver in this supervisor process takes
/// its queued prompts' ids from ([`QueuedPromptIds::process`]). It starts
/// at 1, so no id is ever 0.
static QUEUED_PROMPT_IDS: AtomicU64 = AtomicU64::new(1);

/// Where a driver takes the ids of the prompts it queues
/// (`farhelm_proto::direct_agent::QueuedPrompt::id`, R-6A50T).
///
/// A viewer retracts a waiting prompt by quoting its id, so an id must
/// name one prompt only for as long as any viewer could quote it. Within
/// one supervisor process that spans every core a runtime rebuilds when it
/// re-adopts its host: a retraction a viewer sent to the core being
/// replaced can still arrive at its replacement, and the replacement gives
/// the prompts it restores fresh ids, so a counter shared by the whole
/// process (never per driver) is what keeps such a stale retraction from
/// matching a different prompt. Ids are not saved: a supervisor restart
/// ends every viewer's stream, and each attaches again for a snapshot.
///
/// The counter is passed in rather than read as a global inside the
/// driver, which does no I/O and keeps no hidden state (`driver`'s module
/// docs). Production passes [`Self::process`]; a test passes its own
/// counter ([`Self::starting_at_one`]), so the ids a golden view pins do
/// not depend on which other tests ran first in the same process.
#[derive(Debug, Clone, Copy)]
pub(crate) struct QueuedPromptIds(&'static AtomicU64);

impl QueuedPromptIds {
    /// The supervisor process's own counter.
    pub(crate) fn process() -> Self {
        QueuedPromptIds(&QUEUED_PROMPT_IDS)
    }

    /// A counter of its own, whose first id is 1. Each call leaks one
    /// `AtomicU64`, which only tests can afford.
    #[cfg(test)]
    pub(crate) fn starting_at_one() -> Self {
        QueuedPromptIds(Box::leak(Box::new(AtomicU64::new(1))))
    }

    /// The next id. Only uniqueness matters, so no ordering with other
    /// memory is needed.
    pub(crate) fn next(self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed)
    }
}

/// The run tag tests give [`new_driver`] and [`initial_checkpoint`], so
/// the tool call IDs a test's run mints, and the checkpoints it writes
/// (the golden fixtures' among them), are the same every time.
#[cfg(test)]
pub(crate) const TEST_RUN_TAG: u64 = 0x0123_4567_89ab_cdef;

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
/// whose checkpoint names another is not this session's to drive. The
/// prompts the state holds get fresh ids from `ids` ([`QueuedPromptIds`]).
pub(crate) fn restore_driver(
    kind: AgentKind,
    protocol: &str,
    saved: serde_json::Value,
    ids: QueuedPromptIds,
) -> Result<(Box<dyn DirectAgentDriver>, &'static str), Unreadable> {
    let Some(driver) = direct_driver(kind) else {
        return Err(Unreadable::Bound(format!(
            "a {kind:?} session runs in a terminal, not as a direct agent"
        )));
    };
    match driver {
        DirectDriver::AntigravityAcp => {
            if protocol != PROTOCOL_ACP {
                return Err(Unreadable::Bound(format!(
                    "the checkpoint is for protocol {protocol:?}, not {PROTOCOL_ACP:?}"
                )));
            }
            let driver = acp::AcpDriver::restore(&ANTIGRAVITY_ACP, saved, ids)
                .map_err(|error| Unreadable::Body(format!("the driver state: {error}")))?;
            Ok((Box::new(driver), PROTOCOL_ACP))
        }
    }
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
}

impl CheckpointProtocol {
    /// The protocol a checkpoint names, or `None` for a name this build
    /// does not know, which [`restore_driver`] refuses. A new variant needs
    /// its name added here as well.
    fn named(name: &str) -> Option<Self> {
        match name {
            PROTOCOL_ACP => Some(Self::Acp),
            _ => None,
        }
    }
}

/// Let each driver omit just the context reading from an oversized
/// checkpoint. The encoder retries before shedding any history.
fn omit_driver_context(protocol: &str, saved: &mut serde_json::Value) -> bool {
    match CheckpointProtocol::named(protocol) {
        Some(CheckpointProtocol::Acp) => acp::omit_context(saved),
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
    }
}

/// The initial checkpoint a direct agent's host is spawned with: the
/// launch plan, and for a Restart the transcript it carries. Every agent
/// host starts with one (`runtime`'s module docs, "Adoption"). `None` for a
/// kind that runs in a terminal. `run_tag` is the run's ([`new_driver`]).
pub(crate) fn initial_checkpoint(
    kind: AgentKind,
    plan: LaunchPlan,
    carried: Vec<DirectAgentOutput>,
    run_tag: u64,
) -> Option<Vec<u8>> {
    // The initial checkpoint saves no ids, and a fresh driver holds no
    // queued prompt yet, so which counter it takes from changes nothing.
    let (driver, protocol) = new_driver(kind, run_tag, QueuedPromptIds::process())?;
    let mut core = runtime::Core::fresh(plan, protocol, driver, carried);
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
