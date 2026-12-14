//! The host's tunable internals: how it spends memory and time, within the
//! guarantees `CONTRACT.md` states (INTERNALS.md, R-WK4CM).
//!
//! Not part of the crate's boundary, and not frozen. A later build may
//! change any of these, so a running host started by another build may have
//! other values: clients must not depend on them, nor size anything from
//! them. What a client may rely on is the contract's guarantees, which the
//! assertions at the end of this file tie these values to. The module is
//! public, and hidden, only so this crate's own tests can name the values
//! they push against; [`crate::protocol`] holds everything a client uses.

use std::time::Duration;

use crate::protocol::MAX_INPUT;

// ---- Input --------------------------------------------------------------------

/// Most pending input the host holds, counting each queued `Input` as its
/// unwritten bytes plus [`INPUT_COST`], from every connection together
/// (closed and taken-over ones included). An `Input` that does not fit
/// with what is pending waits, with everything its client sent after it,
/// until it does (CONTRACT.md, "Input").
///
/// Host-wide, not per connection and not per protocol version: accepted
/// input belongs to the host, so a client that takes over inherits its
/// predecessor's queue and sees backpressure from it. The contract promises
/// only that the budget is bounded and that an empty queue has room for one
/// `Input` of `MAX_INPUT` bytes.
pub const MAX_PENDING_INPUT: usize = 2 * 1024 * 1024;

/// What each pending `Input` costs against [`MAX_PENDING_INPUT`] beyond its
/// data. Holding one really costs a queue entry of 48 bytes (the host's
/// `InputSegment`: the data's `Vec`, how much of it was written, its input
/// position and its connection), up to as much again in room the queue's
/// storage keeps to grow into, and the allocator's header and rounding on
/// its data: between about 80 and 128 bytes. A one-byte `Input` is charged
/// 65, so pending input takes less than twice the bound however small the
/// `Input`s are. The charge stayed at 64 when the entry grew past the
/// terminal host's 32 bytes, rather than being raised to win back that
/// host's ratio of one and a half: R-WK4CM asks only for a small
/// multiple of the budget, and keeping the value left the host's behavior
/// unchanged. Without this cost at all, a client pipelining one-byte
/// `Input`s could make the host hold two million queue entries, tens of
/// MiB, under a bound that says 2 MiB.
pub const INPUT_COST: usize = 64;

// ---- Journal ------------------------------------------------------------------

/// What each retained run costs against the journal cap beyond its bytes. A
/// run is a stretch of output read from one pipe with no byte from the other
/// pipe between (CONTRACT.md, "Journal").
///
/// Why a cost at all: the journal must remember where each run starts so an
/// `Output` never mixes the pipes, and a program alternating single bytes
/// between stdout and stderr makes one run per byte. A run's record really
/// costs 16 bytes in a queue that may keep as much again in room to grow
/// into; charging it against the cap keeps what the host holds within a
/// small multiple of the cap however the program writes, as the terminal
/// host's charge for each resize record does.
pub const RUN_COST: u64 = 32;

/// The run charge the contract's retained-output guarantee is stated with
/// (CONTRACT.md, "Journal"): the journal keeps the latest output whose bytes
/// plus this much per run fit the cap. [`RUN_COST`] may change, but never
/// past this, or the journal would keep less than it promises.
pub const RUN_CHARGE_LIMIT: u64 = 64;

/// How long the host keeps reading output after reaping its child before it
/// journals the exit.
pub const EXIT_DRAIN_TIME: Duration = Duration::from_millis(200);

/// How much output the host reads after reaping its child before it
/// journals the exit.
pub const EXIT_DRAIN_BYTES: usize = 4 * 1024 * 1024;

// ---- The client and connections -----------------------------------------------

/// Most unsent bytes queued for the client (replies and stream records)
/// before the host stops acting on its messages and adding to its stream.
/// The queue holds at most this plus one frame, plus acknowledgements,
/// which the pipe taking input queues whatever this says; since no `Input`
/// is accepted while the queue is past this mark, they number at most the
/// `Input`s pending at once (CONTRACT.md, "Resource bounds").
pub const OUTGOING_HIGH_WATER: usize = 256 * 1024;

/// How long the host keeps writing `Goodbye` after `Shutdown` before it
/// exits without it, and an `Error` before it closes the connection without
/// it.
pub const GOODBYE_FLUSH: Duration = Duration::from_millis(1000);

/// Most connections that may wait for their `Hello` at once; beyond that
/// the oldest is closed. Also how many connections one turn of the loop
/// accepts, so that peers connecting as fast as the host accepts cannot
/// keep it from its pipes, its client or a SIGTERM.
pub const MAX_PENDING_CONNECTIONS: usize = 8;

/// Most the host reads from a connection before its `Hello`. A `Hello` is
/// 10 bytes in every version, so one that sent this much without a whole
/// frame sent something else first.
pub const MAX_BEFORE_HELLO: usize = 64;

/// How long a new connection may take to send `Hello`.
pub const HELLO_TIMEOUT: Duration = Duration::from_secs(5);

// ---- What the contract holds these to ------------------------------------------

// The largest `Input` must fit an empty queue, or a client sending one
// would wait for room that never comes (CONTRACT.md, "Input").
const _: () = assert!(MAX_INPUT + INPUT_COST <= MAX_PENDING_INPUT);
// The journal's promise is stated with a run charge of at most this.
const _: () = assert!(RUN_COST <= RUN_CHARGE_LIMIT);
// The fixed greeting (a whole `Hello`, 10 bytes) is always read in full
// before the host decides about a connection.
const _: () = assert!(MAX_BEFORE_HELLO >= 10 && MAX_PENDING_CONNECTIONS >= 1);
// A client is never cut off sooner than the contract's floor.
const _: () = assert!(HELLO_TIMEOUT.as_millis() >= 1000);
