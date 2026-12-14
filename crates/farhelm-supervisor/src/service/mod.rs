//! The supervisor service: farhelm-proto over a unix socket.
//!
//! This is the only doorway to sessions — the helm (local or via the ssh
//! stdio proxy) and every future caller speak the same protocol to the
//! same handlers, which is what keeps "CLI flags bypass the creation UI,
//! never the creation API" true. The supervisor listens on no network
//! port (R-MX8V1) beyond the loopback ports a helm claims for a Tensorlake
//! host's recipe tunnels: the unix socket plus ssh exec is the entire
//! surface reachable from outside the host.
//!
//! State model: SQLite (`crate::store`) is the truth that a session exists
//! and what its metadata is, written at creation and reloaded at startup
//! so sessions survive a supervisor restart. The session's terminal host
//! stays the truth for whether its terminal is currently alive; a session
//! whose host no longer exists — because the machine rebooted, or because
//! just that one host was killed — is still listed (metadata came back from
//! the DB) but loses its terminal handle — see `core::SessionEntry`'s `terminal`
//! field and `terminals::resolve_terminal`, where that `None` becomes the `NotFound`
//! an `Attach` is refused with. Nothing else has to re-derive it: a
//! terminal-less session can never hold an attachment, so `Resize` and
//! the input path simply find none.
//! PLAN_M2.md's "restart gap" paragraph is the contract.
//!
//! The restart gap still cannot say how a vanished session ENDED. A
//! durable last-known outcome per session — written wherever this process
//! actually WITNESSES a transition — plus the host's boot id turn "the
//! terminal is gone" into two distinguishable answers (PLAN_M3.md item
//! 2) — the agent exited
//! (with the code, when something still holds it) versus the host rebooted
//! and took every terminal with it, which is **interrupted**. The
//! classification precedence lives on `status::session_status`, the
//! recording rules on `Supervisor::record_outcome`/`record_stop`, and the
//! boot comparison on `Supervisor::reload_sessions`.
//!
//! Every session carries its integration snapshot and any stored conversation
//! identity. `crate::agent_kind` owns per-kind report and Resume rules; this
//! module authenticates reports, persists them, and reconciles their mirrors.
//! Replies read cached reconciliation state, while `ticker` provides progress
//! with nobody connected. A file watcher applies hook reports promptly, with the
//! ticker as its backstop. Startup, reload and Restart retain their own refresh.
//! Refresh verifies only the exact files its accepted report requires, under the
//! session's capture claim; the periodic pass skips a claim held by admission. Input starts an in-memory
//! diagnostic timer for injected hooks; it never identifies a conversation.
//!
//! A data channel has a second meaning beyond terminal bytes: attachment
//! bytes flowing client-toward-supervisor (PLAN_M4.md item 4). Each accepted
//! `BeginUpload` gets a task that owns the transfer end to end — staging,
//! credit acks, the progress timeout, and the commit that publishes —
//! because every one of a transfer's endings (a client disconnecting, a
//! session being deleted, a sender that simply stops) happens where no
//! request handler is present to clean up. The storage half (layout,
//! naming, the delete and startup sweeps) lives in `crate::attachments`
//! and the write atomicity in `crate::files`; what belongs here is the
//! protocol, the lifecycle, and the serialization against delete.
//!
//! This directory is the M4.5 split of what used to be one ~20k-line
//! `service.rs` (a functional no-op — see PLAN.md's milestone ladder): each
//! submodule below owns one cohesive slice, `core` holds the `Supervisor`
//! struct, its central lifecycle impl, and the state every other slice
//! reads and writes, and this file is a re-export shell so nothing outside
//! `service` has to know the split happened. A submodule may EXTEND
//! `Supervisor` with an impl block of its own where the operation is
//! genuinely a method on it (`teardown`'s `finish_teardown` and `capture`'s
//! pass scheduling do today);
//! `core` owns the type and the
//! common lifecycle, not a monopoly on its methods.
//!
//! Five of those slices were carved out of `core` and `handlers` later,
//! on the same functional-no-op terms, once each had grown into a contract
//! of its own: `status` (how a session's liveness, restart offer, and
//! reply-shaped `SessionInfo` are derived), `listing` (the `ListSessions`
//! order, cap, and the whole-list reply itself), `teardown` (the whole of
//! what `DeleteSession` does, minus the reply), `capture` (the
//! first-input anchor, claim ladder, scheduling, and durable correlation
//! pass), and `terminals` (terminal identity and the attachment
//! bookkeeping). Each owns a sequence or a precedence whose parts have to agree
//! with each other; see their own module docs for what each one is holding
//! together.
//!
//! `session_hosts` is `teardown`'s helper for terminal hosts: which hosts are
//! a session's (its agent's runtime, its tab runtimes and its launch records,
//! never a scan),
//! the roots their children give Delete's sweep, and ending each host
//! afterwards. Delete's guard asks it about live agents and open tabs too.
//!
//! `channels` owns each connection's routes and id history. The read loop and
//! allocating handlers consult it at their existing validation boundaries, so
//! sharing the allocation policy does not reorder protocol refusals.
//!
//! `request_modes` declares every control variant's execution contract and the
//! conformance test's matching representative. It describes dispatch rather
//! than choosing admission, spawning or reply order on a handler's behalf.
//!
//! `agent_relay` is the one slice that is not a carve-out of an older
//! file: it arrived whole with `PROTOCOL_VERSION` 13 to carry requests
//! UPWARD, from a session's own agent to the helm that owns its host. It is
//! separate rather than folded into `connection` because it is the only
//! place in this service where the supervisor is a client of its peer,
//! with a pending table and a timeout of its own.

mod agent_relay;
mod capture;
mod channels;
mod connection;
mod core;
mod credential_files;
mod direct_stream;
mod downloads;
mod grid_stream;
mod handlers;
mod hints;
mod launch_artifacts;
mod listing;
pub(crate) mod notifications;
mod report_files;
mod report_watch;
mod request_modes;
mod session_hosts;
mod spare_builder;
mod status;
mod sweep;
mod tcp_relays;
mod teardown;
mod terminals;
mod ticker;
mod trash_remover;
mod uploads;

pub use capture::{CaptureStoreFault, CaptureWrite};
pub use connection::handle_connection;
/// The environment a terminal host's child gets, for `crate::agent_screen`.
pub(crate) use core::host_child_env;
pub use core::{
    AgentReclaimGate, BootIdSource, CreateCrashSeam, CreateIntentWaiting, CreateStage, FaultHooks,
    HostRestartFault, HostRestartStage, ReclaimDiscoveryGate, ReclaimListingFault,
    STALL_DETACH_TIMEOUT, SessionSnapshot, StateDirOwnership, Supervisor, SupervisorSeams,
    SupervisorTimeouts, TabCloseSweep, TabCloseSweepFault, TabOpenFault, TabOpenStage,
    TabSettleGate, UPLOAD_DISK_STAGE_TIMEOUT, UPLOAD_PROGRESS_TIMEOUT, WRITER_STALL_TIMEOUT,
    hook_log_path,
};
pub use core::{
    DEFAULT_SESSION_PATH, HOST_CHECKPOINT_BUDGET, ORPHAN_RECLAIM_BUDGET, SESSION_START_PATH_ENV,
    SHUTDOWN_OUTPUT_BUDGET, STATE_DIR_CLAIM_WAIT, SupervisorStartup, run,
};
/// The dial to a running supervisor's socket, defined in `farhelm-common`
/// because the helm dials its own machine's supervisor without linking this
/// crate; re-exported here so `internal stdio` keeps its spelling.
pub use farhelm_common::supervisor_socket::connect;
