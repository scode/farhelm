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
//! [`new_driver`] are its only readers.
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
pub(crate) mod runtime;
pub(crate) mod transcript;

use farhelm_proto::AgentKind;
use farhelm_proto::direct_agent::DirectAgentOutput;

use crate::agent_kind::{DirectDriver, direct_driver};
use checkpoint::Unreadable;
use driver::{DirectAgentDriver, LaunchPlan};

pub(crate) use runtime::{DirectAgentHandle, DirectEventBatch, DirectStatus};

/// The protocol name checkpoints (formats 1 and 2) record for the ACP
/// driver.
pub(crate) const PROTOCOL_ACP: &str = "acp";

/// Antigravity (ACP)'s adapter.
static ANTIGRAVITY_ACP: antigravity::AntigravityAcp = antigravity::AntigravityAcp;

/// A driver with nothing sent yet for a session of `kind`, and the
/// protocol name its checkpoints record; `None` for a kind that runs in a
/// terminal.
pub(crate) fn new_driver(kind: AgentKind) -> Option<(Box<dyn DirectAgentDriver>, &'static str)> {
    match direct_driver(kind)? {
        DirectDriver::AntigravityAcp => Some((
            Box::new(acp::AcpDriver::new(&ANTIGRAVITY_ACP)),
            PROTOCOL_ACP,
        )),
    }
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
    match driver {
        DirectDriver::AntigravityAcp => {
            if protocol != PROTOCOL_ACP {
                return Err(Unreadable::Bound(format!(
                    "the checkpoint is for protocol {protocol:?}, not {PROTOCOL_ACP:?}"
                )));
            }
            let driver = acp::AcpDriver::restore(&ANTIGRAVITY_ACP, saved)
                .map_err(|error| Unreadable::Body(format!("the driver state: {error}")))?;
            Ok((Box::new(driver), PROTOCOL_ACP))
        }
    }
}

/// Refuse, for a checkpoint whose header says format 1, driver state that
/// only format 2 can hold (`checkpoint`, R-AE47K). State this build cannot
/// read at all is left for [`restore_driver`] to refuse, as is a protocol
/// it does not know.
pub(crate) fn driver_state_in_format_one(
    protocol: &str,
    saved: &serde_json::Value,
) -> Result<(), String> {
    if protocol == PROTOCOL_ACP {
        acp::state_in_format_one(saved)
    } else {
        Ok(())
    }
}

/// The initial checkpoint a direct agent's host is spawned with: the
/// launch plan, and for a Restart the transcript it carries. Every agent
/// host starts with one (`runtime`'s module docs, "Adoption"). `None` for a
/// kind that runs in a terminal.
pub(crate) fn initial_checkpoint(
    kind: AgentKind,
    plan: LaunchPlan,
    carried: Vec<DirectAgentOutput>,
) -> Option<Vec<u8>> {
    let (driver, protocol) = new_driver(kind)?;
    let mut core = runtime::Core::fresh(plan, protocol, driver, carried);
    Some(checkpoint::encode(core.checkpoint_body()))
}
