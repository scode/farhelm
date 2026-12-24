//! The supervisor: per-host session management and nothing else.
//!
//! Per R-Y06B7, the supervisor launches agents, owns their
//! terminals, and is the authority on its sessions. It has no UI and no
//! knowledge of other hosts. Its protocol is reached over a unix socket,
//! remotely via `farhelm internal stdio`
//! through the user's ssh. Each terminal runs in its own terminal host
//! process (`hosts` module). The wire protocol is farhelm-proto (`service`
//! module); the launch path through the user's login shell and the exec
//! shim lives in `launch`; SQLite-backed session metadata lives in `store`.
//! A full-authority connection may also claim IPv4 loopback listeners for
//! recipe tunnels. They carry only relayed TCP, never this protocol, and end
//! with that connection; the helm restricts their use to Tensorlake hosts.
//!
//! State model: SQLite (`store` module) is the truth that a session
//! exists and what its metadata is; the terminal host remains the truth
//! for whether its terminal is currently alive. The store carries a third fact —
//! the last outcome the supervisor WITNESSED, plus the boot id it last
//! saw — which is what makes interrupted-vs-exited a classification
//! rather than a guess once the terminal is gone (PLAN_M3.md item 2, `service`
//! and `store` module docs). The per-session integration snapshot and
//! conversation-identity capture live behind the `AgentKind` seam
//! (`agent_kind` module, PLAN_M3.md items 7 and 8): which agent a session
//! runs, how a resume would be invoked, and — read purely by observing the
//! agents' own on-disk records — which conversation it belongs to. On
//! Linux each launch runs in a cgroup of its own, and does not start without
//! one (`scope` module); a confirmed one can stand in for the portable sweep
//! when the session ends (`service::sweep`).
//!
//! Attachment uploads (PLAN_M4.md item 4): bytes streamed in over the
//! protocol land in a per-session directory whose layout, naming rules,
//! and lifecycle sweeps live in the `attachments` module, while the
//! transfer itself — data channels, credit, stall detection, commit —
//! belongs to `service` and the streaming write atomicity to `files`.
//!
//! Unix-only, unconditionally: the doorway is a unix socket and terminal
//! hosts are unix processes holding ptys, so unix APIs are used without cfg gates — a
//! non-unix port would be a redesign, not a compile flag. Differences
//! BETWEEN unixes are confined to one place, the private `procs` module:
//! Linux and macOS disagree only about how the process table is read, and
//! the sweep that decides what to kill is shared verbatim.

pub mod agent_kind;
pub mod agent_screen;
pub mod app_bundle;
pub mod attachments;
/// Running a helper program with a deadline, output caps, and a
/// process-group kill.
pub mod bounded_command;
mod checkout_trash;
pub mod container;
/// Directly integrated agents: the runtime that speaks an agent's own
/// protocol from an agent host, and serves its direct-agent stream. The
/// session lifecycle that starts and ends runtimes is
/// `service::core::direct_agents`.
pub(crate) mod direct_agent;
#[cfg(any(test, feature = "test-seams"))]
pub use direct_agent::runtime::{DirectWireDirection, DirectWireTap};
#[cfg(any(test, feature = "test-seams"))]
pub use direct_agent::takes_prompt_mid_turn_for_test;
/// Turning a grid viewer's input messages into the bytes a program in a
/// terminal host reads, from the program's modes.
pub mod grid_input;
/// A host terminal's screen and history as grid stream messages for its
/// viewers, read from the supervisor's emulator.
pub mod grid_output;
/// Conversation reports a hook drops as files for the supervisor to apply.
pub mod hook_report;
pub mod hosts;
pub mod launch;
pub mod managed_supervisor;
pub mod open_files;
mod pi_extension;
mod repo_cache;
mod spare_build;
mod spare_checkouts;
// Synchronous CLI entry points only. The private spec, scheduler and filesystem
// publication remain supervisor-owned rather than becoming a general job API.
pub use spare_build::{build_spare, guard_spare_build};
// Private, and deliberately so: `procs` is the process-table read seam
// (`/proc` on Linux, `sysctl` on macOS) and nothing outside `service::sweep`
// and hook attribution has business reading a process table at all. The
// hook's own ancestry reaches other crates only through
// `hook_report::record_own_ancestry`. Its own
// module docs carry the contract; the visibility is the part worth
// stating here. A doc comment rather than this plain one would re-home
// the module's docs into lib.rs's link scope and break every intra-doc
// link inside them.
pub mod installation;
mod procs;
pub mod scope;
pub mod service;
pub mod session_hold;
pub mod store;
pub mod terminal_process;
pub mod version_lock;
pub mod working_copies;

// The local-machine plumbing the helm shares lives in `farhelm-common`, because
// the helm may not link this crate outside tests (R-8F135). It is re-exported
// at its old paths so this crate's own code, the `farhelm` binary and the
// end-to-end tests keep one spelling for it: `crate::db`, `crate::files` and
// the rest read as they did before the move.
pub use farhelm_common::{
    db, default_state_dir, default_state_dir_for, ensure_private_dir, files, github_token,
    recipe_credentials,
};

// Re-exported at the crate root so `crate::write_private_file` reads
// naturally at its call site: it keeps `service.rs`'s pre-existing
// spelling unchanged (the write-atomicity policy and its fault-injection
// seam live in `files`, PLAN_M3.md item 5, but moving the helper there
// was a re-homing, not a rename).
pub use files::write_private_file;
