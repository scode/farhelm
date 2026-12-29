//! The supervisor's terminal emulator: for each terminal (every one runs in
//! a terminal host), the one place its output is interpreted.
//!
//! The terminal host keeps the pty and journals raw output; the supervisor
//! feeds that output to one [`Emulator`] per terminal, which answers the
//! program's terminal queries, tracks the modes that input encoding needs,
//! gives agent status detection the screen text and title it reads, serves the
//! grid stream's reads, and is snapshotted so that a restarted supervisor can
//! rebuild it. It is `alacritty_terminal` 0.26.0 with Farhelm's small patches
//! (`vendor/README.md`), and this crate is the policy around it.
//!
//! - [`Emulator`] (`emulator`): feeding output, resizing, the
//!   synchronized-output deadline, the clean-boundary check, and the read
//!   accessors.
//! - [`FeedMode`], [`Effects`], [`Notice`] (`effects`): which side effects a
//!   feed may have, depending on whether its bytes are live or replayed.
//! - `queries`: Farhelm's answers to terminal queries, why each is true of
//!   this emulator, and where they depart from alacritty's own.
//! - `theme`: Farhelm's terminal colors, for color query answers.
//! - [`Modes`] (`modes`): bracketed paste, mouse, focus, cursor-key and keypad
//!   modes, alternate screen, cursor visibility.
//! - `screen`, [`trim_screen_tail`]: Farhelm's screen-text format, which
//!   status detection reads.
//! - `sync`: the synchronized-output deadline on the caller's clock.
//! - [`snapshot_split_candidate`] (`split`): where in a read to try a
//!   snapshot, as a hint the emulator then confirms.
//! - [`Snapshot`], [`Restored`] (`snapshot`): an emulator's state as a blob
//!   for the terminal host to keep, restoring an emulator from one, and the
//!   Restart seeds. Every format version ever shipped stays readable; the
//!   module docs say how, and the format itself is in `snapshot::v1`.
//!
//! Hostile output is bounded per piece of state by the vendored caps
//! (combining characters per cell, OSC payload, hyperlink length, title
//! length), for all of a terminal's cell extras together by its extra
//! storage, and by vte's own 2 MiB limit on a synchronized update;
//! `tests/hostile.rs` checks them through this crate.
//!
//! Emoji and text variation selectors use Ghostty's default width rules. A
//! selector after an ineligible character or combining mark is ignored; a valid
//! text selector can narrow a normally wide character. Two bounded exceptions
//! remain: a plain space counts as empty when choosing the target at the right
//! edge with autowrap off, and ordinary wide input on a one-column screen keeps
//! Farhelm's existing drop behavior. See `vendor/README.md` for the pinned
//! Ghostty source and the tests of both differences.
//!
//! # Memory budget
//!
//! One emulator at Farhelm's full scrollback (12,000 lines of history and 60
//! on the screen, 200 columns) is budgeted at **80 MiB for ordinary output**,
//! and hostile output is **bounded at about 190 MiB**. So a supervisor holds at
//! least 12 terminals per GiB of memory doing ordinary work, and at least 5
//! per GiB if every one of them is hostile at once. Measured by
//! `tests/memory.rs` (ignored tests, run in release under nextest; Linux,
//! 2026-11):
//!
//! | Output | Resident | Extra storage charged |
//! | --- | --- | --- |
//! | ordinary text with some colors and wide characters | 56 MiB | 0 |
//! | sixteen combining marks and its own underline color on every cell | 120 MiB | 64 MiB |
//! | a new maximal hyperlink before every character | 119 MiB | 63.5 MiB |
//! | a saved cursor with a link restored and changed before every character | 88 MiB | 64 MiB |
//! | a full title stack of maximal titles and an OSC left open | 94 MiB | 0 |
//! | a wide character's head erased on every other cell (a snapshot of fixups) | 56 MiB | 0 |
//!
//! These figures describe the reference workload before any resize surplus.
//! Until output scrolls again, resizing can keep up to 1,000,000 more cells
//! (about 23 MiB at 24 bytes per cell, before row overhead). A narrow grid needs
//! more row headers for the same text. History stores one default cell
//! for each run of trailing defaults, so wrapping just the last character
//! does not add a full row of padding. The memory tests also measure a
//! resize to 199 columns and back and 201-cell lines printed at 200.
//!
//! The bound is the sum of what each cap allows:
//!
//! - History accounting keeps two machine words per logical line (under
//!   256 KiB for 12,000 entries on a 64-bit host). Reflow rebuilds these
//!   counts from the grid without retaining another copy of the text.
//! - The grid: 24 bytes a cell, 55 MiB at that size (56 MiB measured,
//!   with each row's own allocation). Ordinary output costs about this.
//! - Cell extras, the allocations that hold a cell's combining marks,
//!   underline color and hyperlink when they vary from cell to cell: at most
//!   64 MiB, the vendored extra storage limit (`MAX_EXTRA_STORAGE_BYTES`),
//!   which no path can exceed. It charges each extra 160 bytes, at least
//!   what it takes. Without it, the combining-marks case takes 387 MiB and
//!   the hyperlink case about 6 GB; with it, past the limit combining marks
//!   are dropped, underline colors fall back to the default and links end.
//!   64 MiB holds an extra for about 400,000 cells, a sixth of the full
//!   scrollback, which real text stays well within.
//! - Outside the grid, 38 MiB measured: the title stack (4096 titles of up
//!   to 4096 bytes, 16 MiB), an OSC never ended (buffered up to 10 MiB, in a
//!   buffer whose capacity can reach 16 MiB), and vte's 2 MiB buffer for a
//!   synchronized update. That is 34 MiB of buffers; the rest is the
//!   allocator's overhead on 4096 separate titles.
//! - A snapshot while it is taken: at most about twice its size limit, 32 MiB at
//!   the host's 16 MiB limit (32.2 MiB measured for a blob of fixups). Sizes
//!   are counted while painting: the stream and encoded cell fixups share a
//!   byte allowance within the limit, and are freed as soon as their
//!   combined length cannot fit. The paint finishes counting to choose the
//!   history cut, so a hostile state is never retained whole. A fitting paint
//!   reserves each buffer independently without initializing unused bytes.
//!   The stream's allocation becomes the blob, with its bytes shifted in
//!   place to make room for the header; cell fixups are still copied from
//!   their own buffer, so a blob made mostly of fixups keeps the same worst
//!   case. Final compaction leaves no spare capacity with the returned blob.
//!   The resident peak is checked by `tests/memory.rs`; reserved address
//!   space can be higher. Ordinary output's 3.55 MiB blob takes about 4 MiB
//!   of peak growth (3.7 MiB measured, down from 6.9 MiB with a separate blob).
//!
//! 56 + 64 + 38 + 32 is 190 MiB. Each terminal host process is bounded on
//! its own, by its journal cap and `MAX_SNAPSHOT`
//! (`crates/terminal-host/SPEC.md`).
//!
//! The crate depends on no other Farhelm crate. It re-exports
//! `alacritty_terminal` so that callers reading [`Emulator::term`] name the
//! same version.

mod effects;
mod emulator;
mod modes;
mod queries;
mod screen;
mod snapshot;
mod split;
mod sync;
mod theme;

pub use alacritty_terminal;
pub use effects::{ClipboardTarget, Collected, Effects, FeedMode, Listener, Notice};
pub use emulator::{Emulator, Size};
pub use modes::{Modes, MouseEncoding, MouseReporting};
pub use screen::trim_screen_tail;
pub use snapshot::{
    Cancel, FORMAT_VERSION, MAX_RESTORE_CELLS, MAX_SIDE, MIN_SNAPSHOT_LIMIT, NotClean, Restored,
    Snapshot, SnapshotError, SnapshotStopped, WidthTable,
};
pub use split::snapshot_split_candidate;

/// The answer to XTVERSION (`CSI > q`): `DCS > | Farhelm <version> ST`, the
/// version being the workspace's, which is `0.0.0-unreleased` outside a
/// release build. See `queries` for why the emulator answers as Farhelm.
pub const VERSION_REPORT: &str = concat!("\x1bP>|Farhelm ", env!("CARGO_PKG_VERSION"), "\x1b\\");
