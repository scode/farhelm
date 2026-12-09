//! An agent host: one long-lived process that owns a program on plain pipes
//! (stdin, stdout, stderr), journals what the program prints in memory, and
//! serves the journal and input to one client at a time. `CONTRACT.md`
//! beside this crate is the contract; this crate's public API is the whole
//! boundary.
//!
//! It is the terminal host's sibling for programs that speak a protocol
//! over their standard streams instead of drawing a terminal: no pty, no
//! sizes, no resizes, and the client's opaque checkpoint in place of a
//! terminal snapshot. The connection-level frames are the terminal host's,
//! byte for byte, so one client can stop either kind of host.
//!
//! - [`main_entry`]: run a host from a command line (the `agent-host`
//!   binary, or an embedding program's subcommand).
//! - [`protocol`]: the wire format, pure, shared by hosts and clients.
//!
//! `journal` and `tunables` are public only so this crate's tests can drive
//! the journal and name the values they push against; they are the host's
//! internals, not part of the boundary, and no client may depend on them.

// Coverage measurement (nightly, `cargo llvm-cov`) cannot see code that runs
// between a fork and the exec or `_exit` after it; that code is excluded with
// `coverage(off)` and exercised by the process-level tests instead.
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

mod host;
#[doc(hidden)]
pub mod journal;
pub mod protocol;
mod spawn;
#[doc(hidden)]
pub mod tunables;

pub use spawn::main_entry;
