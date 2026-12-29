//! Snapshots: an emulator's whole state as a blob, and an emulator rebuilt
//! from one.
//!
//! A terminal host outlives supervisors. It keeps the latest snapshot blob a
//! supervisor gave it plus the raw output since, and a restarted supervisor
//! calls [`Emulator::restore_with_content_budget`] on the blob and feeds
//! the output as usual. The host drops raw output once it accepts a
//! snapshot, so there is no falling back to replaying everything.
//!
//! # Compatibility
//!
//! **Every snapshot format ever shipped stays readable by every later
//! supervisor, forever.** A host started by one release keeps that release's
//! blob for as long as it runs, across any number of updates, so:
//!
//! - A blob starts with the magic bytes `FHTS` and a format version.
//!   A content-budgeted emulator writes [`FORMAT_VERSION`]. An emulator
//!   with a literal row limit still writes version 1. Both restore methods
//!   read every version this module has ever had.
//! - A version, once shipped, never changes: not its layout, not what its
//!   fields mean, not how its stream is read. A change of format is a new
//!   version in a module of its own beside the old ones, whose decoders stay.
//! - Each version has golden fixtures (`tests/fixtures/snapshots/v<N>/`):
//!   blobs from scripted terminal states, checked to restore to the state
//!   recorded beside them, and checked to be what the encoder of that version
//!   still writes. They are never regenerated, only added to.
//! - A blob of a version this build does not know (a newer supervisor's,
//!   after a downgrade), or one that does not decode, is a
//!   [`SnapshotError`]. The supervisor then treats the terminal as
//!   unavailable; it never guesses at a state.
//!
//! Both versions use the layout and replay rules in the `v1` module.
//! Version 2 marks history that has already been through the content
//! budget. See [`Emulator::restore_with_content_budget`] for why that
//! distinction survives a restart.
//!
//! # When a snapshot can be taken
//!
//! Only at a clean boundary ([`Emulator::is_clean`]): elsewhere a fresh
//! emulator fed the snapshot and then the rest of the output would misread
//! the sequence in progress. [`Emulator::snapshot`] refuses with [`NotClean`]
//! anywhere else, and the caller keeps its previous snapshot until it finds a
//! clean boundary: it feeds a read up to [`crate::snapshot_split_candidate`]
//! and tries there, or tries at the read's end, the emulator itself deciding
//! whether the point is clean. The Restart seed ([`Emulator::history_seed`])
//! has no such rule: it keeps nothing of the parser.
//!
//! # Size
//!
//! The host refuses a blob over its `MAX_SNAPSHOT` (16 MiB), and a snapshot
//! must never fail because of size, so the caller passes that limit and the
//! encoder makes the blob fit, giving up what is worth least to the user
//! first:
//!
//! 1. The oldest entries of the title stack (titles a program saved to put
//!    back later), as many as it must.
//! 2. With no titles left, the oldest history lines, as few as it must. The
//!    history is then marked trimmed: [`Emulator::history_trimmed`] says so
//!    after a restore, so that the viewer can tell the user history was
//!    trimmed, until new rows cover both the configured allowance and the
//!    number of rows held at the cut. In a budgeted terminal, output or the
//!    resize surplus cap must also have displaced history since that cut. The
//!    blob carries the remaining count across restores. Clearing history ends
//!    the mark.
//! 3. With no history left either, the screens' contents, keeping as many
//!    titles as then fit, marked ([`Restored::screens_dropped`]): the
//!    supervisor then asks the program to redraw, as after a gap in the
//!    host's journal.
//!
//! Real terminals stay far below the limit: 12,000 lines of 200 columns of
//! ordinary text take about 3.6 MiB. Step 1 needs a title stack of hundreds
//! of long titles, step 2 heavily styled or linked history, step 3 a screen
//! of a million styled cells. Every step keeps the blob at most `max_bytes`
//! when `max_bytes` is at least [`MIN_SNAPSHOT_LIMIT`].
//!
//! Separately, a restore allocates at most [`MAX_RESTORE_CELLS`] cells: it
//! keeps no more history than fits beside the two screens, and refuses a
//! blob whose screens alone need more, before allocating anything. The
//! encoder drops the history a restore could not hold, so that its blobs
//! restore whole. There is also a ceiling of four million history rows
//! since each row has overhead even in a one-column terminal.
//!
//! # Character widths
//!
//! The stream places characters by printing them, so where each lands
//! depends on the width table of the emulator reading it, which comes with
//! the `unicode-width` crate and changes when it is upgraded (new emoji
//! become wide, say). A blob records the table it was painted with
//! ([`WidthTable`]): the Unicode version the crate names it by, and a
//! fingerprint of the width it gives every character, which is what tells
//! two tables apart (the crate has changed widths without changing the
//! version it names). A reader whose table differs restores the blob anyway
//! and says so ([`Restored::width_table_changed`]): refusing would make every
//! running terminal unavailable at the first supervisor update after the
//! dependency changes.
//!
//! Emoji and text variation selectors are separate from this per-character
//! table. Version 1's stream always replays with selector-driven width
//! changes disabled, preserving the narrow or wide cells older encoders
//! painted. Cells whose width a selector changed in a current terminal
//! travel as cell fixups instead. The restored emulator uses the current
//! selector rule again before any host-journal or live output is fed; a
//! snapshot between a base and its selector needs no extra saved state.
//!
//! What such a restore loses is confined to the characters whose width
//! changed. The stream positions the cell after every character that is not
//! ASCII by its column (CHA), not by where the character left the cursor,
//! so nothing else on the row moves. A character now narrower leaves a
//! blank cell after it. One now wider is usually lost: the next cell is
//! placed on its second half, and printing there clears the wide character
//! (alacritty's cleanup of an overwritten half), so the row shows the next
//! cell and a blank where the character was; only when the next cell is
//! blank, and so not painted, does the wider character stay and cover it.
//! A character that became wide in a row's last column wraps to the next
//! row instead; painted on the bottom row, as all history is,
//! that scrolls one more line into history, and the history above it, with
//! its fixups, ends up one line off. A redraw, which the supervisor asks the
//! program for, repairs the screen; it does not repair history, which keeps
//! these differences until it scrolls away.
//!
//! # Hyperlinks
//!
//! A link the program sent without an `id` gets one generated by alacritty
//! (`<n>_alacritty`, from a counter in the process), and the stream restores
//! it with that `id`. A link sent after the restore may be given the same
//! generated `id` by the new process's counter. Links are told apart by `id`
//! and URI together, so this only matters for two such links with the same
//! URI, which a viewer would then highlight together on hover.
//!
//! # Extra storage
//!
//! Restoring makes cell extras (combining characters, underline colors,
//! hyperlinks) through the restored terminal's extra storage, within the
//! same limit as the program's own output (vendor/README.md, "Caps on
//! hostile output"): the stream through the cursor template like any
//! output, and fixup cells through the storage's own setters. Extras of the
//! same content are shared, the stream's and the fixups' alike, as cells
//! printed from one template share theirs, and the stream sets an
//! attribute only when it changes, so that painting cells in its own order
//! does not copy an extra the program's cells shared. A restore therefore
//! never takes the storage past its limit, and charges at most about what
//! the original did, often less; a terminal whose storage was full when the
//! snapshot was taken may restore with a few combining marks, underline
//! colors or links missing, where a change the restore makes in another
//! order than the program found the storage full.

mod v1;

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use alacritty_terminal::grid::Dimensions;
use unicode_width::UnicodeWidthChar;

use crate::emulator::Emulator;

/// The newest format, written by [`Emulator::with_content_budget`] terminals.
pub const FORMAT_VERSION: u16 = v2::VERSION;

/// Version 2 changes only what a reader knows about retention. The stream
/// still paints physical rows and the fixups still address those rows.
mod v2 {
    pub(super) const VERSION: u16 = 2;

    /// Bit 2 distinguishes normal scrollback turnover from a recovery gap.
    /// Both can occur together. Only the latter has a countdown.
    pub(super) const FLAG_LIMITED: u8 = 1 << 2;
}

/// Even a one-column grid has row and allocation overhead per cell. Bound
/// that separately on restore. The encoder observes both bounds so a
/// checkpoint reports any loss when it is taken.
const MAX_RESTORE_ROWS: usize = 4_000_000;

/// The stream paints into a temporary row-limited grid. Only the completed
/// grid includes everything that counts against a content budget.
#[derive(Clone, Copy)]
enum History {
    Rows,
    Upgrade,
    Budgeted,
}

/// The bytes every snapshot blob starts with.
const MAGIC: [u8; 4] = *b"FHTS";

/// The smallest `max_bytes` for which a snapshot is guaranteed to fit: room
/// for everything but grids and title stack in the largest terminal the host
/// allows (a tab stop on every one of 10,000 columns takes about 50 KB; the
/// palette, title, cursors and modes a few more).
pub const MIN_SNAPSHOT_LIMIT: usize = 256 * 1024;

/// The widest and tallest terminal a blob may describe: the terminal host's
/// own limit on a pty's size (`crates/terminal-host/SPEC.md`).
pub const MAX_SIDE: u16 = 10_000;

/// The most cells a restore allocates: both screens plus the history it
/// keeps, with the rows alacritty allocates ahead of a growing history
/// (see `restorable_history`), about 384 MiB of grid. So that a few forged
/// bytes cannot make the supervisor allocate gigabytes, a restore keeps no
/// more history than fits, and refuses a blob whose screens alone need more
/// ([`SnapshotError::TooLarge`]) before allocating anything. The encoder
/// drops the oldest history of a terminal that would need more, so its own
/// blobs restore whole, unless the screens alone exceed it (a terminal over
/// about 2,900 by 2,900), which no supervisor-side emulator holds within
/// its memory budget anyway.
///
/// This is the build's policy, not a rule of any format: a later build may
/// change it, and restores an old blob with as much history as its own
/// bound allows.
pub const MAX_RESTORE_CELLS: u64 = 1 << 24;

/// A snapshot blob, and what was left out of it to fit the size limit.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// The blob, for the terminal host.
    pub blob: Vec<u8>,
    /// How many of the oldest history lines were left out.
    pub dropped_history_lines: usize,
    /// Whether the screens' contents were left out (see the module docs,
    /// "Size").
    pub dropped_screens: bool,
    /// How many of the oldest title stack entries were left out.
    pub dropped_titles: usize,
}

/// An emulator restored from a snapshot, and what the snapshot could not
/// carry.
pub struct Restored {
    /// The emulator, in the snapshot's state. Its
    /// [`Emulator::history_trimmed`] says whether history was lost to the
    /// size limit, in this snapshot or an earlier one.
    pub emulator: Emulator,
    /// The snapshot left out the screens' contents to fit the size limit:
    /// both screens are blank, and the program should be asked to redraw.
    pub screens_dropped: bool,
    /// The character width table the snapshot was painted with, when it
    /// gives some character a different width from this build's: the
    /// program should be asked to redraw, and history may be off where such
    /// characters are (module docs, "Character widths").
    pub width_table_changed: Option<WidthTable>,
}

/// Which character widths a stream was painted with: the Unicode version
/// `unicode-width` names its table by, for people, and a fingerprint of the
/// width it gives every character, which is what tells tables apart (the
/// crate has changed widths without changing the version it names).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidthTable {
    /// `unicode_width::UNICODE_VERSION`: major, minor, update.
    pub unicode_version: (u8, u8, u8),
    /// FNV-1a (64 bits) over the width of every Unicode scalar value in
    /// order, one byte each (0, 1 or 2, or 255 for a control character).
    pub fingerprint: u64,
}

impl WidthTable {
    /// This build's table, worked out once per process (a few milliseconds).
    pub fn current() -> WidthTable {
        static CURRENT: OnceLock<WidthTable> = OnceLock::new();
        *CURRENT.get_or_init(|| {
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for c in (0..=0x10_FFFF).filter_map(char::from_u32) {
                let width = c.width().map_or(255, |width| width as u8);
                hash = (hash ^ u64::from(width)).wrapping_mul(0x0000_0100_0000_01b3);
            }
            WidthTable {
                unicode_version: unicode_width::UNICODE_VERSION,
                fingerprint: hash,
            }
        })
    }
}

/// Why a blob could not be restored. The supervisor shows the terminal as
/// unavailable rather than guessing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotError {
    /// Not a snapshot: too short for the header, or without the magic bytes.
    NotASnapshot,
    /// A snapshot of a format version this build does not know: a newer
    /// supervisor's, after a downgrade.
    UnknownVersion(u16),
    /// A snapshot whose two screens alone would hold more than
    /// [`MAX_RESTORE_CELLS`] cells; nothing was allocated.
    TooLarge {
        /// The cells the screens would need.
        cells: u64,
    },
    /// A snapshot whose stream would take more work to replay than version
    /// 1 allows for its size: only a forged or corrupt blob does. Nothing was
    /// replayed.
    TooMuchWork {
        /// The most work the stream was allowed, in the units the format's
        /// reading rules count.
        limit: u64,
    },
    /// A snapshot of a known version that does not decode: what was wrong.
    Malformed(String),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapshotError::NotASnapshot => write!(f, "not a terminal snapshot"),
            SnapshotError::UnknownVersion(version) => {
                write!(
                    f,
                    "terminal snapshot format {version} is newer than this build"
                )
            }
            SnapshotError::TooLarge { cells } => write!(
                f,
                "terminal snapshot's screens need {cells} cells, more than {MAX_RESTORE_CELLS}"
            ),
            SnapshotError::TooMuchWork { limit } => write!(
                f,
                "terminal snapshot's stream would take more than {limit} units of work to replay"
            ),
            SnapshotError::Malformed(what) => write!(f, "malformed terminal snapshot: {what}"),
        }
    }
}

impl std::error::Error for SnapshotError {}

/// [`Emulator::snapshot`] was asked for a snapshot away from a clean
/// boundary. Nothing was encoded; take one at the next clean boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotClean;

impl fmt::Display for NotClean {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the terminal is not at a clean boundary")
    }
}

impl std::error::Error for NotClean {}

/// When an encode ([`Emulator::snapshot_until`]) is to give up: once its
/// flag is set, or once its deadline has passed, whichever comes first.
///
/// Encoding a full terminal takes seconds, on a thread that cannot be
/// interrupted from outside, so a caller that must be done by a deadline
/// (a supervisor's orderly stop, whose process cannot exit while the
/// encode's thread runs) needs the encoder to stop on its own. The encoder
/// looks at this between rows, often enough that a cancelled encode ends
/// within about a millisecond, and a cancelled encode yields nothing: what
/// an encode that is not cancelled yields is exactly [`Emulator::snapshot`]'s.
#[derive(Debug, Clone, Default)]
pub struct Cancel {
    flag: Option<Arc<AtomicBool>>,
    deadline: Option<Instant>,
    /// For this crate's tests: how many looks have been taken, and after
    /// how many the cancel fires, so a test can land it part way through
    /// painting.
    #[cfg(test)]
    looks: Option<(Arc<std::sync::atomic::AtomicUsize>, usize)>,
}

impl Cancel {
    /// A cancel that never fires.
    pub fn never() -> Self {
        Self::default()
    }

    /// A cancel that fires once `flag` is set, and, with a `deadline`, once
    /// the clock reaches it.
    pub fn new(flag: Arc<AtomicBool>, deadline: Option<Instant>) -> Self {
        Self {
            flag: Some(flag),
            deadline,
            #[cfg(test)]
            looks: None,
        }
    }

    /// A cancel that counts the encoder's looks at it in `count`, and fires
    /// on the one after the first `fire_after`.
    #[cfg(test)]
    fn after_looks(count: Arc<std::sync::atomic::AtomicUsize>, fire_after: usize) -> Self {
        Self {
            looks: Some((count, fire_after)),
            ..Self::default()
        }
    }

    /// Whether the encode is to give up now.
    pub fn is_cancelled(&self) -> bool {
        #[cfg(test)]
        if let Some((count, fire_after)) = &self.looks
            && count.fetch_add(1, Ordering::Relaxed) >= *fire_after
        {
            return true;
        }
        self.flag
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
            || self
                .deadline
                .is_some_and(|deadline| Instant::now() >= deadline)
    }
}

/// Why [`Emulator::snapshot_until`] made no snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotStopped {
    /// See [`NotClean`].
    NotClean,
    /// Its [`Cancel`] fired before the snapshot was done; nothing was kept.
    Cancelled,
}

impl fmt::Display for SnapshotStopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapshotStopped::NotClean => NotClean.fmt(f),
            SnapshotStopped::Cancelled => write!(f, "the snapshot was cancelled"),
        }
    }
}

impl std::error::Error for SnapshotStopped {}

/// An encode stopped by its [`Cancel`], within the size ladder.
struct CancelledEncode;

impl Emulator {
    /// This emulator's state as a snapshot blob of at most `max_bytes` (the
    /// host's `MAX_SNAPSHOT`), or [`NotClean`] away from a clean boundary.
    ///
    /// Everything a program or a viewer can observe is in it: both screens,
    /// the primary one's history, cursors and saved cursors, attributes,
    /// hyperlinks, modes, scroll region, tab stops, character sets, colors set
    /// by the program, cursor style, title and title stack, and the character
    /// REP repeats. What is not: the synchronized update (there is none at a
    /// clean boundary), the side effects already delivered, and the
    /// emulator's configuration, which is fixed. To fit `max_bytes` it leaves
    /// out the oldest title stack entries first, then the oldest history
    /// (module docs, "Size").
    pub fn snapshot(&self, max_bytes: usize) -> Result<Snapshot, NotClean> {
        match self.snapshot_until(max_bytes, &Cancel::never()) {
            Ok(snapshot) => Ok(snapshot),
            Err(SnapshotStopped::NotClean) => Err(NotClean),
            Err(SnapshotStopped::Cancelled) => unreachable!("a cancel that never fires"),
        }
    }

    /// [`Self::snapshot`], giving up once `cancel` fires
    /// ([`SnapshotStopped::Cancelled`], with nothing kept). Not cancelled, it
    /// yields exactly what [`Self::snapshot`] does.
    pub fn snapshot_until(
        &self,
        max_bytes: usize,
        cancel: &Cancel,
    ) -> Result<Snapshot, SnapshotStopped> {
        if !self.is_clean() {
            return Err(SnapshotStopped::NotClean);
        }
        let history = self.primary_grid().history_size();
        let titles = title_costs(self);
        let all_titles = titles.len();
        // History a restore could not allocate goes first, whatever the size.
        let min_skip = history.saturating_sub(self.restorable_history());

        // Step 1: the oldest titles, keeping all the history that may stay.
        let screens = v1::Content::Cells {
            skip_history: min_skip,
        };
        let trimmed_for = self.trimmed_for(min_skip > 0);
        let with_titles = |skip_titles, budget| {
            v1::encode(self, screens, skip_titles, trimmed_for, budget, cancel)
        };
        let cancelled = |_: CancelledEncode| SnapshotStopped::Cancelled;
        let without_titles = match fit_titles(&titles, max_bytes, with_titles).map_err(cancelled)? {
            TitleFit::Fits { blob, dropped } => {
                return Ok(Snapshot {
                    blob,
                    dropped_history_lines: min_skip,
                    dropped_screens: false,
                    dropped_titles: dropped,
                });
            }
            TitleFit::TooLarge(measured) => measured,
        };

        // Step 2: no titles, and the oldest history. The title step's last
        // measurement already used this min_skip and trimmed mark, so the
        // first history cut can use its costs without another full paint.
        let with_history = |skip, budget| {
            let content = v1::Content::Cells { skip_history: skip };
            v1::encode(
                self,
                content,
                all_titles,
                self.trimmed_for(skip > 0),
                budget,
                cancel,
            )
        };
        if let Some(mut snapshot) = fit_history(
            min_skip,
            history,
            max_bytes,
            Some(without_titles),
            with_history,
        )
        .map_err(cancelled)?
        {
            snapshot.dropped_titles = all_titles;
            return Ok(snapshot);
        }

        // Step 3: no cells, and as many titles as fit.
        let nothing = v1::Content::Nothing;
        let trimmed_for = self.trimmed_for(history > 0);
        let without_screens = |skip_titles, budget| {
            v1::encode(self, nothing, skip_titles, trimmed_for, budget, cancel)
        };
        // Without screens or titles, what is left fits `MIN_SNAPSHOT_LIMIT`;
        // below that it is returned even if it does not fit.
        let (blob, dropped_titles) =
            match fit_titles(&titles, max_bytes, without_screens).map_err(cancelled)? {
                TitleFit::Fits { blob, dropped } => (blob, dropped),
                TitleFit::TooLarge(_) => {
                    let last_resort = without_screens(all_titles, MIN_SNAPSHOT_LIMIT);
                    if last_resort.cancelled {
                        return Err(SnapshotStopped::Cancelled);
                    }
                    (last_resort.blob, all_titles)
                }
            };
        Ok(Snapshot {
            blob,
            dropped_history_lines: history,
            dropped_screens: true,
            dropped_titles,
        })
    }

    /// The seed for Restart: a snapshot of this emulator's history alone
    /// (the primary screen's, whichever screen shows), above a blank screen
    /// of the same size, with default modes, colors, cursor and title. Fits
    /// `max_bytes` by leaving out the oldest history.
    ///
    /// A restart runs a new program in a new host, which keeps the old
    /// terminal's scrollback but not its last frame (R-TK73X, R-YHMHC); the
    /// new host starts from this blob as its initial
    /// snapshot. It works at any boundary, since it keeps nothing of the
    /// parser.
    pub fn history_seed(&self, max_bytes: usize) -> Snapshot {
        match self.history_seed_until(max_bytes, &Cancel::never()) {
            Ok(seed) => seed,
            Err(SnapshotStopped::Cancelled | SnapshotStopped::NotClean) => {
                unreachable!("a cancel that never fires, and a seed needs no clean boundary")
            }
        }
    }

    /// [`Self::history_seed`], giving up once `cancel` fires
    /// ([`SnapshotStopped::Cancelled`], with nothing kept; never
    /// `NotClean`, since a seed keeps nothing of the parser). Not cancelled,
    /// it yields exactly what [`Self::history_seed`] does.
    ///
    /// For a supervisor that encodes the seed on its blocking pool, which
    /// nothing interrupts from outside: an orderly stop fires the cancel so
    /// that its exit does not wait for a whole encode (the same reason
    /// [`Self::snapshot_until`] exists).
    pub fn history_seed_until(
        &self,
        max_bytes: usize,
        cancel: &Cancel,
    ) -> Result<Snapshot, SnapshotStopped> {
        let history = self.primary_grid().history_size();
        let min_skip = history.saturating_sub(self.restorable_history());
        let with_history = |skip, budget| {
            v1::encode_history(self, skip, self.trimmed_for(skip > 0), budget, cancel)
        };
        // Without history a seed is a few dozen bytes, which only a
        // `max_bytes` far below `MIN_SNAPSHOT_LIMIT` refuses; it is returned
        // even then.
        let cancelled = |_: CancelledEncode| SnapshotStopped::Cancelled;
        if let Some(fitted) =
            fit_history(min_skip, history, max_bytes, None, with_history).map_err(cancelled)?
        {
            return Ok(fitted);
        }
        let last_resort = with_history(history, MIN_SNAPSHOT_LIMIT);
        if last_resort.cancelled {
            return Err(SnapshotStopped::Cancelled);
        }
        Ok(Snapshot {
            blob: last_resort.blob,
            dropped_history_lines: history,
            dropped_screens: false,
            dropped_titles: 0,
        })
    }

    /// Restore with the policy the writer used. For version 1,
    /// `scrollback_lines` is a literal row limit like [`Emulator::new`]'s.
    /// For version 2 it sets the same budget as [`Emulator::with_content_budget`].
    ///
    /// Restoring has no side effects: nothing is answered or reported for
    /// the sequences that rebuild the state.
    pub fn restore(blob: &[u8], scrollback_lines: usize) -> Result<Restored, SnapshotError> {
        Self::restore_as(blob, History::Rows, scrollback_lines)
    }

    /// Restore a host checkpoint or Restart seed with the current history
    /// budget. An upgrade from version 1 can displace older output. Charge
    /// that history once, after replay and cell fixups. Version 2 may also
    /// hold part of a former screen that a resize moved into history. Keep
    /// it until new output arrives, just as uninterrupted execution would.
    pub fn restore_with_content_budget(
        blob: &[u8],
        lines: usize,
    ) -> Result<Restored, SnapshotError> {
        Self::restore_as(blob, History::Upgrade, lines)
    }

    /// Only a version 1 blob needs the caller to choose a retention policy.
    fn restore_as(blob: &[u8], legacy: History, lines: usize) -> Result<Restored, SnapshotError> {
        if blob.len() < MAGIC.len() + 2 || blob[..MAGIC.len()] != MAGIC {
            return Err(SnapshotError::NotASnapshot);
        }
        let version = u16::from_be_bytes([blob[MAGIC.len()], blob[MAGIC.len() + 1]]);
        let body = &blob[MAGIC.len() + 2..];
        let policy = match version {
            v1::VERSION => legacy,
            v2::VERSION => History::Budgeted,
            other => return Err(SnapshotError::UnknownVersion(other)),
        };
        v1::decode(body, policy, lines)
    }

    /// Restart seeds and checkpoints must agree about prior budgeting.
    fn snapshot_version(&self) -> u16 {
        if self.uses_content_budget() {
            v2::VERSION
        } else {
            v1::VERSION
        }
    }

    /// How many history lines a restore of this emulator's size may hold
    /// within [`MAX_RESTORE_CELLS`] ([`restorable_history`]).
    fn restorable_history(&self) -> usize {
        let size = self.size();
        restorable_history(size.columns, size.lines)
    }

    /// Preserve progress toward clearing an earlier mark. A fresh cut must
    /// last at least one turnover. Version 1 counts the configured rows.
    /// With a content budget the row count varies, so use the history at
    /// the time of the cut or the configured allowance, whichever is larger.
    fn trimmed_for(&self, dropping: bool) -> u32 {
        let left = self.trim_remaining().unwrap_or(0);
        let left = if dropping {
            let rows = if self.uses_content_budget() {
                self.primary_grid()
                    .history_size()
                    .max(self.scrollback_lines)
            } else {
                self.scrollback_lines
            };
            left.max(rows as u64).max(1)
        } else {
            left
        };
        u32::try_from(left).unwrap_or(u32::MAX)
    }
}

/// How many rows alacritty adds to a grid's storage at a time when its
/// history grows (`MAX_CACHE_SIZE` in the vendored `grid/storage.rs`): the
/// first line of history allocates a thousand rows, and so on.
const HISTORY_STEP: u64 = 1000;

/// How many lines of history a restore of a terminal of `columns` by `lines`
/// may keep, so that both screens and the history, with the rows alacritty
/// allocates ahead of it, stay within [`MAX_RESTORE_CELLS`]: whole steps of
/// [`HISTORY_STEP`] lines, since a history of one line already allocates a
/// whole step. A restore keeps no more than this, and the encoder writes no
/// more, so that this build's own blobs restore whole.
pub(crate) fn restorable_history(columns: u16, lines: u16) -> usize {
    let rows = MAX_RESTORE_CELLS / u64::from(columns.max(1));
    let history = rows.saturating_sub(2 * u64::from(lines));
    usize::try_from(history / HISTORY_STEP * HISTORY_STEP)
        .unwrap_or(usize::MAX)
        .min(MAX_RESTORE_ROWS)
}

/// What each title stack entry, oldest first, adds to a snapshot: the title
/// and the sequences that set and push it (`OSC 2`, `CSI 22 t`), or just the
/// push for an entry without a title.
fn title_costs(emulator: &Emulator) -> Vec<usize> {
    emulator
        .term
        .title_stack()
        .iter()
        .map(|title| title.as_ref().map_or(0, |title| title.len() + 6) + 5)
        .collect()
}

/// The title cut either fits, or leaves a reusable measurement with every
/// title removed. The next history step starts from exactly that state, so
/// throwing this measurement away would paint the whole terminal twice.
enum TitleFit {
    Fits { blob: Vec<u8>, dropped: usize },
    TooLarge(v1::Encoded),
}

/// Steps 1 and 3 of the size ladder: `encode(skip, max_bytes)` encodes, or
/// measures, with the `skip` oldest title stack entries left out, `costs`
/// saying what each entry adds. The blob with the fewest titles dropped that
/// fits `max_bytes`, and how many were; otherwise the measurement with all
/// titles removed. Like [`fit_history`], it keeps bytes during the paint
/// only while they can fit, so a fitting result needs no second paint and
/// a screen too large to fit is never held whole.
fn fit_titles(
    costs: &[usize],
    max_bytes: usize,
    encode: impl Fn(usize, usize) -> v1::Encoded,
) -> Result<TitleFit, CancelledEncode> {
    let mut skip = 0;
    loop {
        let measurement = encode(skip, max_bytes);
        if measurement.cancelled {
            return Err(CancelledEncode);
        }
        let measured = measurement.len;
        if measured <= max_bytes {
            return Ok(TitleFit::Fits {
                blob: measurement.blob,
                dropped: skip,
            });
        }
        if skip >= costs.len() {
            return Ok(TitleFit::TooLarge(measurement));
        }
        // Leave out the fewest further entries whose sequences add up to the
        // excess; each costs exactly what `title_costs` says, so one more
        // measurement normally confirms it.
        let excess = measured - max_bytes;
        let mut saved = 0;
        let mut more = 0;
        for &cost in &costs[skip..] {
            if saved >= excess {
                break;
            }
            saved += cost;
            more += 1;
        }
        skip += more.max(1);
    }
}

/// The history step of the size ladder (module docs, "Size"):
/// `with_history(skip, max_bytes)` encodes, or measures, with the `skip` oldest of
/// `history` lines left out, starting from `min_skip`. The snapshot leaving
/// out the fewest lines that fits `max_bytes`, or `None` if none does.
///
/// A fitting paint retains its blob. Once its stream and cell fixups cannot
/// fit, it frees their buffers and finishes counting the exact costs needed
/// to choose the next cut: a hostile state can paint to hundreds of megabytes,
/// which the supervisor must not hold even briefly.
///
/// `first` may supply the title step's final measurement only when its
/// content, omitted titles and trimmed mark equal `with_history(min_skip)`.
/// A seed has no preceding title step and passes `None`.
fn fit_history(
    min_skip: usize,
    history: usize,
    max_bytes: usize,
    mut first: Option<v1::Encoded>,
    with_history: impl Fn(usize, usize) -> v1::Encoded,
) -> Result<Option<Snapshot>, CancelledEncode> {
    let mut skip = min_skip.min(history);
    loop {
        let measured = first
            .take()
            .unwrap_or_else(|| with_history(skip, max_bytes));
        if measured.cancelled {
            return Err(CancelledEncode);
        }
        let excess = measured.len.saturating_sub(max_bytes);
        if excess == 0 {
            debug_assert_eq!(measured.blob.len(), measured.len);
            return Ok(Some(Snapshot {
                blob: measured.blob,
                dropped_history_lines: skip,
                dropped_screens: false,
                dropped_titles: 0,
            }));
        }
        if skip >= history {
            return Ok(None);
        }
        // Leave out the fewest further lines whose painting took at least
        // the excess. Painting from a later line can shift a few bytes (the
        // pen carried into it), so the result is measured again.
        let costs = &measured.history_costs;
        let start = costs.first().copied().unwrap_or(0);
        let more = costs
            .iter()
            .position(|&cost| cost - start >= excess)
            .unwrap_or(costs.len())
            .max(1);
        skip = (skip + more).min(history);
    }
}

#[cfg(test)]
mod cancel_tests {
    use super::*;
    use crate::effects::{Collected, FeedMode};
    use crate::emulator::Size;
    use std::sync::atomic::AtomicUsize;

    /// Feed `lines` colorful lines into a 40x5 terminal; all but the visible
    /// rows become history for the cancellation and size-ladder witnesses.
    fn with_history(lines: usize) -> Emulator {
        let mut emulator = Emulator::new(
            Size {
                columns: 40,
                lines: 5,
            },
            10_000,
        );
        for n in 0..lines {
            let line = format!("\x1b[38;5;{}mline {n:05} of history\r\n", n % 256);
            emulator.feed(
                line.as_bytes(),
                Instant::now(),
                FeedMode::Live,
                &mut Collected::default(),
            );
        }
        emulator
    }

    /// A cancel that fires at any one of the encoder's looks stops the encode
    /// there with nothing kept, at the first look and at every later one,
    /// part way through painting and in the size ladder's later steps alike;
    /// one that never fires changes nothing.
    ///
    /// Why: the encoder looks at its cancel every 64 rows, and only that
    /// keeps a supervisor's orderly stop from waiting out an encode of a
    /// full terminal (seconds); a cancel only seen before painting starts
    /// would let one already under way run on. Spec: after feeding 500 lines,
    /// at the full limit and at a limit that makes the encoder trim history,
    /// cancellation at any check an uncancelled encode takes yields
    /// `SnapshotStopped::Cancelled` with no further checks, so it stopped
    /// there rather than painting on. A fitting snapshot takes one full
    /// paint; trimming takes one full measurement and one paint keeping the
    /// retained rows. These exact counts catch a duplicated full measurement
    /// independently of timing. A cancel that fires only after all looks
    /// yields the same blob as `snapshot`.
    #[test]
    fn a_cancel_landing_at_any_look_stops_the_encode() {
        let emulator = with_history(500);
        let rows = emulator.primary_grid().total_lines();
        let full_paint = rows.div_ceil(64);
        for limit in [16 * 1024 * 1024, 4096] {
            let count = Arc::new(AtomicUsize::new(0));
            let uncancelled = emulator
                .snapshot_until(limit, &Cancel::after_looks(Arc::clone(&count), usize::MAX))
                .expect("clean");
            let looks = count.load(Ordering::Relaxed);
            let kept_paint = (rows - uncancelled.dropped_history_lines).div_ceil(64);
            let expected = if limit == 4096 {
                assert!(
                    uncancelled.dropped_history_lines > 0,
                    "premise: history is trimmed"
                );
                full_paint + kept_paint
            } else {
                assert_eq!(uncancelled.dropped_history_lines, 0);
                full_paint
            };
            assert_eq!(looks, expected, "{limit}: exact number of paints");
            assert_eq!(uncancelled.blob, emulator.snapshot(limit).unwrap().blob);
            for fire_after in 0..looks {
                let count = Arc::new(AtomicUsize::new(0));
                let cancel = Cancel::after_looks(Arc::clone(&count), fire_after);
                assert_eq!(
                    emulator.snapshot_until(limit, &cancel).map(|_| ()),
                    Err(SnapshotStopped::Cancelled),
                    "{limit}: a cancel on look {fire_after} of {looks}"
                );
                assert_eq!(
                    count.load(Ordering::Relaxed),
                    fire_after + 1,
                    "{limit}: the encode stopped at the look that fired, looking no more"
                );
            }
        }
    }
    /// A Restart seed's encode stops at whichever look its cancel fires on,
    /// and one whose cancel never fires is the plain seed.
    ///
    /// Why: a supervisor encodes the seed on its blocking pool, which nothing
    /// interrupts from outside, so only the cancel keeps an orderly stop from
    /// waiting out a seed of a full scrollback. Spec: for 500 lines of
    /// history, at the full limit and at one that makes the encoder fit the
    /// history, a seed whose cancel fires on look `k`, for each `k` an
    /// uncancelled seed takes, yields `SnapshotStopped::Cancelled` having
    /// looked exactly `k + 1` times; an uncancelled one restores to all the
    /// history it does not say it left out, above a blank screen.
    #[test]
    fn a_cancel_landing_at_any_look_stops_a_seed() {
        let emulator = with_history(500);
        for limit in [16 * 1024 * 1024, 4096] {
            let count = Arc::new(AtomicUsize::new(0));
            let uncancelled = emulator
                .history_seed_until(limit, &Cancel::after_looks(Arc::clone(&count), usize::MAX))
                .expect("never cancelled");
            let looks = count.load(Ordering::Relaxed);
            assert!(looks > 0, "{limit}: the seed looked at its cancel");
            // The seed itself is pinned by the golden fixtures; here, that an
            // uncancelled one is a whole seed: it restores, to the history it
            // kept (all of it but what it says it left out) above a blank
            // screen.
            let restored = Emulator::restore(&uncancelled.blob, 10_000)
                .expect("an uncancelled seed restores")
                .emulator;
            assert_eq!(
                restored.primary_grid().history_size() + uncancelled.dropped_history_lines,
                emulator.primary_grid().history_size(),
                "{limit}: the seed keeps the history it does not say it left out"
            );
            assert!(
                restored.screen_text().trim().is_empty(),
                "{limit}: a blank screen"
            );
            for fire_after in 0..looks {
                let count = Arc::new(AtomicUsize::new(0));
                let cancel = Cancel::after_looks(Arc::clone(&count), fire_after);
                assert_eq!(
                    emulator.history_seed_until(limit, &cancel).map(|_| ()),
                    Err(SnapshotStopped::Cancelled),
                    "{limit}: a cancel on look {fire_after} of {looks}"
                );
                assert_eq!(count.load(Ordering::Relaxed), fire_after + 1);
            }
        }
    }
}
