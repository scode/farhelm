//! A host terminal's runtime: the supervisor's side of one terminal that runs
//! in a terminal host, as one task that owns the host's connection and the
//! terminal's emulator.
//!
//! A terminal host (`crates/terminal-host/`) keeps the pty, the program and a
//! journal of raw output, and interprets nothing. Everything else a terminal
//! needs happens here: the program's output is fed
//! to the supervisor's emulator (`farhelm_terminal_emulator`), its terminal
//! queries are answered through the host's `Input`, its synchronized updates
//! are flushed on their deadline, and the child's life is followed from the
//! host's records. [`HostTerminal`] is the handle the rest of the supervisor
//! holds; [`HostTerminal::adopt`] connects to a host and starts the task,
//! [`HostTerminal::adopt_found`] does the same over the connection a
//! discovery scan already made, and [`HostTerminal::unavailable`] stands for
//! a host startup found and cannot use, whose runtime never ran.
//!
//! - **One owner.** Every connection to a host takes it over (the client's
//!   module docs; decided during the terminal host's design, 2026-10-31), so
//!   a second runtime for the same host would cut the first one off, and
//!   each would take it back in turn.
//!   Exactly one runtime per host may exist in a supervisor. When its
//!   connection ends anyway it connects again to learn what happened: a host
//!   that is gone or
//!   unavailable ends the runtime ([`Liveness::Gone`],
//!   [`Liveness::Unavailable`]); a host that answers is read again from the
//!   position already processed, so nothing is fed twice. A connection that
//!   keeps ending ([`RECONNECT_LIMIT`] times within [`RECONNECT_WINDOW`])
//!   makes the terminal unavailable rather than fight whoever keeps taking
//!   it.
//! - **Adoption** reads the host from the start (`Read(0,0)`): the stored
//!   snapshot record, if any, restores the emulator (a restore has no side
//!   effects), and the tail after it is fed. What of the tail is replay, and
//!   what its side effects may do, is the replay policy (`Replay`, decided
//!   during the terminal host's design on 2026-11-02), driven by the host's
//!   `delivered_end`, the end of the output it had written whole to some
//!   client:
//!   - output below `delivered_end` was sent to an earlier supervisor, which
//!     answered its queries and showed its bells and clipboard writes: it is
//!     fed with no side effects at all ([`FeedMode::ReplaySeen`]);
//!   - output from there to where the host's journal ended at adoption was
//!     written while no supervisor was attached: its queries are answered,
//!     since the program may still wait for them, and its bells and
//!     clipboard writes are dropped, since acting on them now, possibly much
//!     later, would surprise the user ([`FeedMode::ReplayUnseen`]);
//!   - output after that is live.
//!
//!   A host this supervisor has just spawned ([`Adoption::Fresh`]) has had
//!   no reader: everything it journaled is live, short of output a client
//!   was already sent, which is seen as above.
//!
//!   Effects follow the bytes, not the moment they are interpreted. A
//!   synchronized update holds its bytes until something ends it (its end
//!   marker, its deadline, a resize, a gap, the child's exit), and the
//!   emulator gives everything it interprets then the effects of that one
//!   moment. So where the replay crosses `delivered_end`, any update still
//!   open is drawn with seen effects: what the update held is seen output,
//!   and a query in it is never answered twice. Any later flush during the
//!   replay holds only unseen bytes, and the replay ends with any update
//!   still open drawn with unseen effects, so that the first live feed does
//!   not draw it with live ones. The final state is the same either way:
//!   a flush only draws sooner what would be drawn later.
//!
//!   What is delivered stays ambiguous where a supervisor stops without
//!   interpreting everything it was sent, and the policy accepts that
//!   rather than add an acknowledgement to the host's protocol: output
//!   written whole to a supervisor counts as seen even if it never
//!   interpreted it, so a query in it goes unanswered (the program waits
//!   out its own timeout); and an answer a supervisor had worked out but
//!   not yet written is lost the same way. This applies to a crash, and to
//!   an orderly stop too, for the output still in flight between the host
//!   and the stopping runtime when it lets the connection go. Nothing is
//!   ever answered twice, and nothing shown to the user twice: bells and
//!   clipboard writes reach notice subscribers only from live output.
//! - **The clock is the caller's** ([`Clock`]). The emulator never reads the
//!   time itself: each feed is stamped with the clock's `now`, and the task
//!   wakes at the open update's deadline on the same clock. Production uses
//!   tokio's clock; tests advance a manual one instead of waiting 150 ms.
//! - **Answers** to the program's queries are written to it as `Input`, in
//!   the order it asked, within the client's input window. **Notices** for
//!   the user from live output, writes to the clipboard only (a viewer has
//!   no use for a bell, a title change or a write to the primary selection,
//!   which would only push clipboard writes out of its backlog), go to
//!   every [`NoticeSubscription`] open at the time, one per viewer
//!   attachment; the runtime never waits for a subscriber, and one that
//!   falls behind loses the oldest.
//! - **Input** from callers is sent in order with the answers, each `Input`
//!   whole, and is never resent: input whose connection ended before the
//!   host acknowledged it is reported as [`InputFate::Unknown`], since some
//!   of it may have reached the program. Nothing is written after such a
//!   hole that belongs before it, by an input epoch: every input carries
//!   the epoch it was asked for in, a lost connection that lost caller
//!   input moves the epoch on (once, before any of its input is reported
//!   unknown), and an input of an older epoch is reported
//!   [`InputFate::NotSent`] wherever it still is (waiting for the window,
//!   queued in the task's channel, or still waiting for room there). What
//!   the epoch is depends on how a caller sends:
//!   - [`HostTerminal::send_input`] stamps each input with the epoch at the
//!     moment it is called. One-shot input (a key, a prompt line) needs no
//!     more: an input asked for after a loss is written, and one asked for
//!     before it is not, even if it was still waiting to be queued. A
//!     caller that sends several parts this way and does not check each
//!     receipt before the next can have a later part written after an
//!     earlier part was lost.
//!   - An [`InputSequence`] ([`HostTerminal::input_sequence`]) fixes its
//!     epoch when it is made, and stamps every part sent through it with
//!     that epoch. So once any input is lost with a connection, every part
//!     of the sequence asked for afterwards is not sent either, whether or
//!     not the caller looked at a receipt: input sent in parts through
//!     one never arrives as a suffix with its middle missing. A caller
//!     starts a new sequence for the next such input.
//!
//!   Answers are not dropped this way: each is complete in itself. While the
//!   window is full, the task stops taking input from callers, whose sends
//!   then wait; it keeps reading the host and acting on resizes and
//!   shutdown, so a program that stops reading its terminal holds back only
//!   input.
//! - **A paste goes in whole** ([`InputSequence::send_paste`]). Anything
//!   written between the parts of a paste lands inside it: the program
//!   reads an answer to its query as pasted text (and never gets its
//!   answer), and another producer's input, a prompt with its own
//!   bracketed-paste markers among them, ends the paste early or pastes
//!   where it meant to type. So a paste reaches the task as one request,
//!   up to [`MAX_PASTE`] bytes, which the task queues as all of its
//!   `Input`s in one turn. Nothing can come between them: the task takes a
//!   caller's next request only once nothing is waiting for the window, and
//!   answers worked out meanwhile queue behind the paste. Each `Input` of a
//!   paste carries its own receipt (the paste's receipt combines them), so
//!   a loss drops the rest of the paste with the rest of the caller input
//!   and never takes a piece of it for an answer to keep.
//!
//!   Pastes waiting for the task share one budget of [`MAX_PASTE`] bytes
//!   per terminal, from before a paste enters the task's channel until its
//!   last piece is sent: a paste waits for room in it, so pastes from
//!   attachments that have since ended cannot pile up in the channel. A
//!   runtime that ends (stopped, or aborted by [`HostTerminal::abort`])
//!   drops what its queue and channel held, which gives their share back,
//!   and a paste still waiting for room is then refused as ended rather
//!   than left waiting.
//!
//!   A loss can cut a bracketed paste short: some of it sent (its opening
//!   piece at least) and its closing piece not acknowledged. The program
//!   may then be inside the paste, reading everything after as pasted
//!   text, so the task owes it [`PASTE_END`]. It counts the bracketed
//!   pastes begun on the connection (an opening piece sent) and not yet
//!   closed (their closing piece acknowledged, written or discarded); a
//!   loss while that count is above zero and anything is unacknowledged
//!   puts the marker first on the new connection, ahead of the answers
//!   kept. The marker is input of its own, never packed with answers, and
//!   counts as a paste begun and closed by itself, so a loss before the
//!   host acknowledges it owes it again on the next connection. One marker
//!   closes any number of pastes, since bracketed paste is a mode, not a
//!   nesting. A loss when nothing is unacknowledged owes nothing: every
//!   piece sent was written, and the rest of the paste goes on, whole, on
//!   the new connection.
//!
//!   The host discards input it had not written when a connection ends
//!   (`crates/terminal-host/SPEC.md`, "Input"), and an unacknowledged
//!   `Input` may have been written whole, in part, or not at all; the task
//!   cannot tell which. So the program can read a closing marker it did
//!   not need: alone, when none of the paste's opening piece was written
//!   (the loss caught it unacknowledged and unwritten), or a second one,
//!   when the lost closing piece, or a lost marker, was written after all.
//!   Most programs ignore a closing marker outside a paste, and either was
//!   accepted over leaving a paste open. A runtime that ends with a marker
//!   owed closes nothing, and neither does a runtime that later adopts the
//!   host.
//! - **Resizes** ([`HostTerminal::resize`]) are coalesced: the latest size
//!   asked for is sent, once. On a new connection it is sent again whenever
//!   the host's `Info` reports another size, since a resize written to a
//!   connection that then ended may never have been acted on (a host drops
//!   what a displaced client sent and it had not acted on yet). A repeated
//!   resize is harmless; a lost one leaves the program at the old size. A
//!   size the host already has is not sent at all, since every viewer asks
//!   for its size when it attaches (the redraw request after a gap resizes
//!   on its own, and is not affected). The emulator takes a new size only
//!   from the host's resize record, at its offset in the output; one that
//!   changes the size is counted ([`EmulatorRef::resizes`]), since it
//!   reflows the history a viewer was sent without being a rebuild.
//!   While an exited program's alternate screen remains visible, viewer
//!   sizes wait. Even resize records already in flight leave that
//!   screen and its history at their original size. A descendant can
//!   still restore the primary screen and let the resize take effect.
//!   Separately, the runtime matches the latest local resize request
//!   to its journal position. A reader can tell when a drag away and
//!   back has taken effect even though the final size is the original.
//! - **Liveness** ([`Liveness`]) follows the host's records, and only moves
//!   forward: running, then exited, then gone or unavailable. A terminal is
//!   exited only once the stream's exit record has been processed, which the
//!   host sends after the child's drained output, so whoever acts on the
//!   exit reads the final screen. The child's root
//!   ([`HostStatus::child_root`]) is withdrawn sooner: it is the child's
//!   pid only while the host reports the child alive and the process under
//!   that pid still has the start identity pinned at adoption, re-read every
//!   time a root is asked for, since the host reaps the child some time
//!   before its exit record arrives. Every change to exited, gone or
//!   unavailable is also sent to a [`LivenessNotifier`], if one was given,
//!   so that one task can wait for the exits of every host terminal at
//!   once.
//! - **Adapters** map a host terminal's state onto the types the supervisor's
//!   lifecycle verbs decide with (`crate::terminal_process`):
//!   [`HostStatus::probe`] gives a [`TerminalProbe`],
//!   [`HostStatus::live_root`] the kill root beside it, and
//!   [`HostStatus::exit_code`] and `HostStatus::anchor` the exit code and
//!   hook anchor. [`HostStatus::evidence`] gives the three classes of
//!   status evidence ([`HostEvidence`]) with the owned facts status reads
//!   (dead, exit code), which `service::status::TerminalEvidence` maps one
//!   to one.
//! - **Checkpoints** (`checkpoint`): once enough output has passed since
//!   the previous attempt (as revised during the terminal host's design on
//!   2026-11-02), the runtime snapshots its emulator at the next clean
//!   boundary and hands the host the snapshot, which lets the host drop the
//!   output before it. Enough is four times the latest snapshot's size, at
//!   least 1 MiB and at most a quarter of the host's journal cap
//!   ([`CheckpointPolicy`]): a terminal pays for a snapshot in proportion
//!   to what it costs, and a connected supervisor keeps the host's tail far
//!   below the cap. Due-ness is checked after each live read (at its split
//!   candidate and at its end), after a synchronized update's deadline
//!   draws it, and when the replay finishes; there is no time trigger, so a
//!   quiet terminal costs nothing. [`HostTerminal::checkpoint_now`] asks
//!   for one on demand for an orderly stop, within a deadline. A tail below
//!   the policy's stop threshold (normally 1 MiB) is left for recovery to
//!   replay without an encode; otherwise it snapshots at the current
//!   position if the emulator is clean there, or leaves the host its last
//!   accepted snapshot and tail. [`HostStatus::checkpoint`] is the latest
//!   the host is known to hold.
//!
//!   The release `encode_speed` benchmark in the terminal-emulator crate
//!   measures 200 columns, 60 screen rows and 12,000 history lines at a
//!   16 MiB limit. Before the encoder optimization, median times were
//!   0.269 s for typical output, 1.568 s for true color and 9.333 s for
//!   image-like per-cell foreground/background colors; afterwards they are
//!   0.126 s, 0.424 s and 2.235 s. Each is the median of five encodes on
//!   the same AMD EPYC Processor (with IBPB) KVM guest, with 18 reported
//!   cores and 18 vCPUs. Shared load varied; the final image-like range was
//!   1.915 to 2.348 s. These are wall times, not CPU costs or guaranteed
//!   input latencies. Encoding still takes long, so it never runs on an
//!   async worker, and neither does a restore (0.25 to 0.46 s). The runtime
//!   moves the emulator out of its slot into a task on tokio's blocking
//!   pool, leaving a view of what the views read (screen text, title,
//!   modes, size, whether history was trimmed); the task hands the emulator
//!   back. The views read whichever is in the slot, taking its lock only
//!   briefly, so they never wait for an encode; [`HostTerminal::read`],
//!   which needs the whole emulator, waits for it to come back. The
//!   runtime waits for the encode before it does anything else, so input,
//!   resizes and requests wait too, for as long as the encode takes.
//!   Letting input through meanwhile was considered and decided against:
//!   the host stops acting on a client's requests while more than 256 KiB
//!   of its output waits unread (`crates/terminal-host/SPEC.md`, the
//!   bounds on slow clients), so during a flood, the case where an encode
//!   hurts, a Ctrl-C would not take effect sooner; reading the connection
//!   while the emulator is away would overflow the client's bounded event
//!   queue, or need a backlog of megabytes that still runs out; and the
//!   echo of typed input cannot be drawn until the emulator is back. An
//!   orderly stop's deadline bounds its wait for the encode; one that runs
//!   out leaves the host its previous snapshot, and the late snapshot is
//!   sent as an ordinary checkpoint once it is done, unless the runtime is
//!   stopped first ([`HostTerminal::abort`], which a supervisor's orderly
//!   stop does once its checkpoints are settled): stopping cancels every
//!   encode, which gives up between rows and keeps nothing, so that no
//!   encode outlives a stopping supervisor on the blocking pool
//!   ([`HostTerminal::encodes_ended`]). An encoder that panics
//!   hands the emulator back; an encode task lost altogether (cancelled, or
//!   failed outside the encoder) took the emulator with it, and the runtime
//!   ends, unavailable ([`Unavailability::EmulatorLost`]).
//!
//!   At 100 KiB/s, these full-scrollback fixtures fill their 8 MiB output
//!   spacing in about 82 s; a quiet terminal spends nothing. A connected
//!   terminal can still gap: with the default 32 MiB journal, the rough
//!   peak tail is `8 MiB + output_rate * (encode + catch-up)`. The measured
//!   2.235 s image-like encode alone gives about 10.235 MiB at 1 MiB/s,
//!   and fills the remaining 24 MiB at about 11 MiB/s. Catch-up was not
//!   measured; catch-up time and shared load can make a gap possible below
//!   that rate. The 1 MiB/s case is improved, not guaranteed gap-free.
//! - **Gaps.** A gap (output the host trimmed before this runtime read it)
//!   never resets the emulator's screen, history or modes: a healthy screen
//!   is worth more than the bytes it missed. The runtime draws an open
//!   synchronized update, drops a control sequence or character the gap cut
//!   short (R-KWAS6), carries on after the gap, marks the history trimmed
//!   ([`HostStatus::history_trimmed`]), and asks the program to
//!   redraw by resizing the terminal one row smaller and back (decided
//!   during the terminal host's design on 2026-11-02, because Linux sends
//!   no `SIGWINCH` for a resize to the size in force, checked on Linux 6.8,
//!   and the BSD tty code macOS uses compares the same way, read from its
//!   source and not tested; so one same-size resize would do nothing). It
//!   does the same after restoring a snapshot that left out the screens or
//!   was drawn with another character width table. What a redraw cannot
//!   bring back stays lost: the scrollback in the gap, and a mode or other
//!   terminal setting the lost bytes made, until the program sets it again,
//!   which nothing makes it do on a resize and which many programs do only
//!   at startup (R-32BEC).
//! - **Unavailable is final for a runtime, not for a host.** A runtime that
//!   ends unavailable leaves its host alone and never tries it again. Some
//!   reasons are lasting (a protocol or snapshot format this build does not
//!   know); others can pass (a connect that timed out on a loaded machine,
//!   a host that was briefly stopped, a child that could not be pinned, a
//!   connection that kept ending; [`Unavailability::may_pass`]). In the
//!   supervisor, an agent's or tab's host is tried again with a new runtime while
//!   its reason may pass, whether startup could not adopt it or its runtime
//!   became unavailable later (`service::core::host_handover`, "Adopting
//!   again"). The retry does not resume this ended runtime: it adopts the
//!   host afresh, under the recovered-output policy.
//!
//! What a viewer's grid stream (`service::grid_stream`) builds on:
//! [`HostTerminal::subscribe_notices`], [`HostTerminal::try_read`],
//! [`EmulatorRef::rebuilds`] and [`EmulatorRef::resizes`], which tell a
//! stream that the emulator was replaced (a restored snapshot) or reflowed
//! (a resize) and its history must be sent again, the modes and size in
//! [`HostStatus`], which its input reads without touching the emulator,
//! and [`InputSequence::send_paste`].

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use farhelm_terminal_emulator::{
    Cancel, ClipboardTarget, Effects, Emulator, FeedMode, Modes, Notice, Snapshot, SnapshotError,
    SnapshotStopped, snapshot_split_candidate,
};
use terminal_host::protocol::{ChildExit, Info, MAX_INPUT, MAX_SNAPSHOT, Position, Size};
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tracing::{info, warn};

use super::client::{
    ClientDeadlines, ClientError, ConnectError, Gone, HostConnection, HostEvent, InputCounts,
    InputTicket, SnapshotReply, Unavailable,
};
use super::process::HostProcess;
use super::tag::HostTag;
use crate::grid_input::PASTE_END;
use crate::procs::{self, ProcessIdentity, ProcessState, TerminalAnchor};
use crate::terminal_process::TerminalProbe;

// ---- Limits --------------------------------------------------------------------

/// History allowance in ordinary 200-column lines, independent of the viewer's width.
///
/// R-KXZG3 promises that a terminal keeps, and a viewer's replay covers, at
/// least the screen plus 10,000 ordinary lines. This keeps a margin
/// above that floor. The emulator's memory budget is measured at this size
/// (the `farhelm-terminal-emulator` crate docs, "Memory budget"), so raising
/// it raises every terminal's worst case. A Restart carries a terminal's
/// history into its new host (`core::host_restart`), which has the same
/// budget, so a restarted session loses none of it beyond what the
/// seed's size bound leaves out (its oldest history, marked trimmed).
pub const DEFAULT_SCROLLBACK_LINES: usize = 12_000;

/// How many `send_input` calls may wait in the task's queue. Each holds at
/// most `MAX_INPUT` bytes, so this bounds what callers can queue to 1 MiB
/// beyond the input window; past it their sends wait.
const INPUT_QUEUE: usize = 16;

/// The most answer bytes waiting for room in the input window. A program
/// that floods queries and never reads its terminal fills the window, and
/// answers past this are dropped rather than held: the program is not
/// reading them, and holding them would let one program grow the shared
/// supervisor without bound.
pub const MAX_PENDING_ANSWERS: usize = 64 * 1024;

/// The longest paste [`InputSequence::send_paste`] takes: the most a
/// viewer's attachment collects of one paste (`service::grid_stream`,
/// `INPUT_BACKLOG`), and far beyond any prompt. Also the terminal's budget
/// for pastes waiting for its task, from the task's channel to the last
/// piece sent (module docs, "A paste goes in whole"): what the runtime
/// holds of pastes is at most this, plus the input window, and twice this
/// for a moment while a paste is cut into pieces (`Runtime::queue_request`).
pub const MAX_PASTE: usize = 8 * 1024 * 1024;

/// How many times adoption reads the child's process while the host says it
/// runs, before giving up on pinning it. The read fails only in the moment
/// between the child's exit and the host reaping it (a zombie has no start
/// identity left), which the host ends at once on `SIGCHLD`.
const PIN_ATTEMPTS: usize = 10;

/// Pause between attempts to pin the child.
const PIN_RETRY: Duration = Duration::from_millis(20);

/// How many reconnects within [`RECONNECT_WINDOW`] a runtime makes before it
/// gives the host up as unavailable. A connection ends on its own only when
/// the host ends, stops answering, or is taken over; a host that answers
/// again and again only to be taken over each time has another owner, and
/// fighting it would cut off both.
pub const RECONNECT_LIMIT: usize = 3;

/// See [`RECONNECT_LIMIT`].
pub const RECONNECT_WINDOW: Duration = Duration::from_secs(60);

/// How often a shutdown re-reads the host's process while waiting for it to
/// end.
const END_POLL: Duration = Duration::from_millis(20);

// ---- The clock -----------------------------------------------------------------

/// The time a host terminal's emulator runs on: what each feed is stamped
/// with, and what the task waits on for an open synchronized update's
/// deadline.
#[derive(Debug, Clone, Default)]
pub enum Clock {
    /// tokio's clock, which is the system's outside tests.
    #[default]
    System,
    /// A clock that moves only when a test advances it.
    #[cfg(any(test, feature = "test-seams"))]
    Manual(ManualClock),
}

impl Clock {
    /// The time now.
    pub fn now(&self) -> Instant {
        match self {
            Clock::System => tokio::time::Instant::now().into_std(),
            #[cfg(any(test, feature = "test-seams"))]
            Clock::Manual(clock) => clock.now(),
        }
    }

    /// Wait until the clock reads `deadline` or later.
    async fn sleep_until(&self, deadline: Instant) {
        match self {
            Clock::System => tokio::time::sleep_until(deadline.into()).await,
            #[cfg(any(test, feature = "test-seams"))]
            Clock::Manual(clock) => clock.wait_until(deadline).await,
        }
    }
}

/// A clock for tests: it starts at the real time it was made and moves only
/// by [`ManualClock::advance`], so a test steps a terminal past a deadline
/// instead of sleeping until it. Clones share one time.
#[cfg(any(test, feature = "test-seams"))]
#[derive(Debug, Clone)]
pub struct ManualClock {
    now: Arc<watch::Sender<Instant>>,
}

#[cfg(any(test, feature = "test-seams"))]
impl Default for ManualClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(any(test, feature = "test-seams"))]
impl ManualClock {
    /// A clock reading the real time now, until it is advanced.
    pub fn new() -> Self {
        Self {
            now: Arc::new(watch::Sender::new(Instant::now())),
        }
    }

    /// The time it reads.
    pub fn now(&self) -> Instant {
        *self.now.borrow()
    }

    /// Move the clock forward by `by`, waking whatever waits for a time it
    /// now reaches.
    pub fn advance(&self, by: Duration) {
        self.now.send_modify(|now| *now += by);
    }

    async fn wait_until(&self, deadline: Instant) {
        let mut now = self.now.subscribe();
        // The sender lives as long as `self`, so the wait ends only by
        // reaching the deadline.
        let _ = now.wait_for(|now| *now >= deadline).await;
    }
}

// ---- Liveness and status ---------------------------------------------------------

/// The child process a kill or a process-tree sweep may start from: its pid,
/// pinned to its kernel start identity, so that a pid reused after the child
/// was reaped is never mistaken for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProcessRoot {
    pub pid: u32,
    pub start: u64,
}

impl ProcessRoot {
    /// This root, if the process table still shows that very process
    /// running: the same pid with the start identity it was pinned with,
    /// and not a zombie. The one recheck every pinned host child gets before
    /// it seeds a kill or a sweep (R-KQHJK), whether a terminal host's
    /// ([`HostStatus::pinned_child_root`]) or a directly integrated agent's
    /// agent host's (`DirectAgentHandle::pinned_child_root`).
    ///
    /// `Ok(None)` when the process has ended (gone, a zombie, which needs no
    /// kill and whose children were reparented, or a pid that now belongs
    /// to another start identity); `Err` when the process table cannot be
    /// read, since a root must be certain and an unexamined process is
    /// unconfirmed, never gone (R-TMNM3).
    pub(crate) fn recheck(self) -> Result<Option<ProcessRoot>, String> {
        Ok(match procs::read_process(self.pid)? {
            Some((_, start, ProcessState::Running)) if start == self.start => Some(self),
            Some(_) | None => None,
        })
    }
}

/// How a host terminal's program is, as far as its host says.
///
/// It only moves forward: `Running` with a pinned child, `Running` without
/// one, `Exited`, and then `Gone` or `Unavailable`, which end the runtime
/// (see `Liveness::rank`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Liveness {
    /// The exit record has not been processed, so as far as the terminal's
    /// screen goes, the program runs.
    ///
    /// `child` is the child's process as pinned at adoption, from which
    /// Stop's and Delete's kill and sweep start, but only through
    /// [`HostStatus::child_root`], which checks that it still runs. It is
    /// `None` once a host's `Info` said its child was reaped (at adoption or
    /// on a reconnect) and its exit record, which follows the child's
    /// drained output, has not been processed yet.
    Running { child: Option<ProcessRoot> },
    /// The stream's exit record has been processed: the host reaped its
    /// child, which ended this way, and every output before the exit has
    /// been fed. The host keeps running and keeps the final screen, until it
    /// is shut down.
    Exited { exit: ChildExit },
    /// The host has ended: its socket is missing or refuses every
    /// connection, or it confirmed a shutdown.
    Gone,
    /// The host may still run, but this runtime cannot use it, and leaves
    /// it alone. `peer` is its process when one is known, for the verified
    /// SIGTERM (`super::process::terminate_verified`) that is the only way
    /// to end it.
    Unavailable {
        reason: Unavailability,
        peer: Option<HostProcess>,
    },
}

impl Liveness {
    /// Whether to try another adoption, including after a folder repair
    /// outside the supervisor (R-HVSQB). This applies to startup
    /// placeholders and runtimes that ended after running alike; it does
    /// not permit an ended runtime itself to reconnect.
    pub fn may_readopt(&self) -> bool {
        matches!(self, Self::Unavailable { reason, .. } if reason.may_pass())
    }

    /// How far along the one-way order this is. A runtime only ever moves to
    /// a higher rank: a root once withdrawn never comes back, an exit is
    /// never undone, and an ended runtime stays ended.
    fn rank(&self) -> u8 {
        match self {
            Liveness::Running { child: Some(_) } => 0,
            Liveness::Running { child: None } => 1,
            Liveness::Exited { .. } => 2,
            Liveness::Gone | Liveness::Unavailable { .. } => 3,
        }
    }

    /// Whether this is announced to a [`LivenessNotifier`].
    fn is_announced(&self) -> bool {
        self.rank() >= 2
    }
}

/// Why a host terminal is unavailable.
///
/// Some reasons can pass, and the host should be adopted again later (see
/// the module docs, "Unavailable is final for a runtime, not for a host"):
/// [`Self::may_pass`] says which.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Unavailability {
    /// Connecting found a host this supervisor cannot use.
    #[error(transparent)]
    Connect(Unavailable),
    /// The host stayed busy with another client.
    #[error("the terminal host stayed busy")]
    Busy,
    /// A request the adoption needed failed.
    #[error("the terminal host did not answer a request: {0}")]
    Request(ClientError),
    /// The host's snapshot record does not restore: a format this build
    /// does not know (a newer supervisor's, after a downgrade), or a blob
    /// that does not decode. The terminal's state is never guessed at.
    #[error("the terminal host's snapshot cannot be restored: {0}")]
    Snapshot(SnapshotError),
    /// The host says its child runs, but the child's process could not be
    /// read, so there is no root to kill it by.
    #[error("the terminal host's child {pid} could not be read")]
    ChildUnpinned { pid: u32 },
    /// The connection kept ending ([`RECONNECT_LIMIT`]).
    #[error("the connection to the terminal host kept ending")]
    Unstable,
    /// A connect found another process than the adopted host serving its
    /// socket: whatever the runtime held about the host's journal is not
    /// that process's. Socket names are random, so this means something
    /// unusual happened to the host. The process found is left alone and
    /// never named; the liveness's peer is the adopted host's process, which
    /// may have ended.
    #[error("another process now serves the terminal host's socket")]
    Replaced,
    /// The host acknowledged a shutdown, or did not, but its process did
    /// not end in time.
    #[error("the terminal host did not end after Shutdown")]
    ShutdownUnconfirmed,
    /// A checkpoint's encode task was lost (cancelled, or failed outside
    /// the encoder, which hands the emulator back when it panics), and the
    /// emulator with it. The terminal's state is never guessed at, so the
    /// runtime ends; a new adoption rebuilds it from the host.
    #[error("the terminal's emulator was lost with a checkpoint's encode")]
    EmulatorLost,
    /// Startup could not tell which host is this terminal's, or could not
    /// use the one it found, for a reason the connection itself does not
    /// name: the host's tag names another launch, several hosts claim the
    /// launch, the launch record that names an agent's socket cannot be read
    /// (a tab's is [`Self::UnreadableTabRecord`]), or the supervisor was
    /// stopping when the terminal would have been published.
    /// No runtime ever ran (the handle is [`HostTerminal::unavailable`]'s),
    /// and none is tried until the supervisor's next start.
    #[error("the terminal host could not be identified: {0}")]
    Unidentified(String),
    /// The host at the recorded socket answered, and its tag is one this
    /// build cannot read. Keep the version so Close can distinguish a
    /// newer release from damaged data. As with [`Self::Unidentified`],
    /// no runtime runs. Keep this distinct from a tag naming a different
    /// terminal for Delete (R-JTD92).
    #[error("couldn't identify this terminal — {0}")]
    UnreadableTag(super::UnreadableTag),
    /// Startup found a tab's launch record and could not read or decode it
    /// (it is damaged, or a newer release's). The text is the read error,
    /// which names the record's path. As with [`Self::Unidentified`] no
    /// runtime ever ran, and none is tried until the supervisor's next
    /// start: only the record says which socket the tab's host serves.
    ///
    /// A reason of its own because it changes what the user can do: Delete
    /// refuses over such a record too (R-M9NRD), so a refused close must not
    /// send them there.
    #[error("couldn't read this tab's saved record — {0}")]
    UnreadableTabRecord(String),
    /// Startup could not scan the socket directory (a listing that failed,
    /// say), so it never asked the host at the socket the session names.
    /// Can pass: the socket is known, and a later look may reach it.
    #[error("the terminal host was not looked at: {0}")]
    NotScanned(super::registry::ScanFailure),
}

impl Unavailability {
    /// Only a version above ours warrants advising an upgrade. An
    /// unknown version can also be zero, as in a damaged header.
    pub(crate) fn is_from_newer_version(&self) -> bool {
        match self {
            Self::UnreadableTag(super::UnreadableTag::UnknownVersion(v)) => {
                *v > super::tag::TAG_VERSION
            }
            Self::Connect(Unavailable::UnsupportedVersion(v)) => {
                *v > terminal_host::protocol::PROTOCOL_VERSION
            }
            Self::Snapshot(SnapshotError::UnknownVersion(v)) => {
                *v > farhelm_terminal_emulator::FORMAT_VERSION
            }
            _ => false,
        }
    }

    /// A cause the app can show beside the tab's name. The full
    /// diagnostic can contain socket paths, internal ids or even a
    /// message supplied by the other end of a connection.
    pub(crate) fn tab_problem(&self) -> &'static str {
        match self {
            Self::Connect(Unavailable::UnsupportedVersion(_)) => {
                "the connection uses an unsupported version"
            }
            Self::Connect(Unavailable::Refused { .. }) => "the connection was refused",
            Self::Connect(Unavailable::Malformed(_)) => "the reply was invalid",
            Self::Connect(Unavailable::Timeout) => "the connection timed out",
            Self::Connect(Unavailable::Closed) => "the connection closed before a reply arrived",
            Self::Connect(Unavailable::NotAccepting) => super::client::NOT_ACCEPTING,
            Self::Connect(Unavailable::Io(_)) => "the connection failed",
            Self::Busy => "the terminal is busy",
            Self::Request(_) => "the terminal didn't answer a request",
            Self::Snapshot(SnapshotError::UnknownVersion(_)) => {
                "the saved screen uses an unsupported format"
            }
            Self::Snapshot(_) => "the saved screen appears damaged",
            Self::ChildUnpinned { .. } => "the running program couldn't be verified",
            Self::Unstable => "the connection kept dropping",
            Self::Replaced => "a different terminal answered",
            Self::ShutdownUnconfirmed => "the terminal didn't close in time",
            Self::EmulatorLost => "the screen was lost while saving it",
            Self::Unidentified(_) => "the terminal couldn't be identified",
            Self::UnreadableTag(super::UnreadableTag::UnknownVersion(_)) => {
                "the terminal's identification uses an unsupported format"
            }
            Self::UnreadableTag(super::UnreadableTag::Malformed(_)) => {
                "the terminal's identification is damaged"
            }
            Self::UnreadableTag(super::UnreadableTag::NotFarhelm) => {
                "the reply didn't identify a Farhelm terminal"
            }
            Self::UnreadableTabRecord(_) => "the saved record is damaged or unreadable",
            Self::NotScanned(_) => "the check for terminals failed",
        }
    }

    /// Whether to try adopting the host again, even when the user has
    /// to repair a folder first (a supervisor retries an agent's or tab's host for such a reason,
    /// at startup or after its runtime ran; `service::core::host_handover`,
    /// "Adopting again"):
    /// a host that did not answer in time, closed or stopped taking
    /// connections, stayed busy, failed a request, had a child that could
    /// not be pinned, kept dropping its connection, lost its emulator with
    /// an encode, or was never looked at. A protocol version, snapshot
    /// format or tag this build does not know, a socket another process now
    /// serves, a tab record that cannot be read, a refused or malformed
    /// answer, and a shutdown that did not end the host stay as they are
    /// until something changes outside this supervisor.
    pub fn may_pass(&self) -> bool {
        match self {
            Unavailability::Connect(reason) => match reason {
                Unavailable::Timeout
                | Unavailable::Closed
                | Unavailable::NotAccepting
                | Unavailable::Io(_) => true,
                Unavailable::UnsupportedVersion(_)
                | Unavailable::Refused { .. }
                | Unavailable::Malformed(_) => false,
            },
            Unavailability::Busy
            | Unavailability::Request(_)
            | Unavailability::ChildUnpinned { .. }
            | Unavailability::Unstable
            | Unavailability::EmulatorLost
            | Unavailability::NotScanned(_) => true,
            Unavailability::Snapshot(_)
            | Unavailability::Replaced
            | Unavailability::ShutdownUnconfirmed
            | Unavailability::Unidentified(_)
            | Unavailability::UnreadableTag(_)
            | Unavailability::UnreadableTabRecord(_) => false,
        }
    }
}

/// [`HostTerminal::read`] found the emulator lost
/// ([`Unavailability::EmulatorLost`]): there is nothing to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the terminal's emulator was lost")]
pub struct EmulatorLost;

/// Everything a host terminal's handle can read without asking its task:
/// its liveness and how far its emulator has got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostStatus {
    pub liveness: Liveness,
    /// The child's pid as the host reports it. Once the child has exited,
    /// the pid may belong to another process.
    pub child_pid: u32,
    /// The child's start identity, when it was read while the host still
    /// had the child unreaped: what tells the child from a process that
    /// reuses its pid, re-checked for every root and kept after the exit for
    /// attribution (`HostStatus::anchor`). `None` for a child that exited
    /// before the runtime could read it.
    pub child_start: Option<u64>,
    /// The position in the host's journal the emulator has processed: the
    /// position a snapshot of it now would carry, and where a new
    /// connection resumes reading.
    pub position: Position,
    /// Counts every change of the emulator's state (output, resizes,
    /// flushes, restores), so that a reader can wait for the screen to
    /// change.
    pub revision: u64,
    /// Live primary-selection writes advance this generation. A viewer can
    /// coalesce them without retaining selection text or evicting clipboard writes.
    pub primary_write_generation: u64,
    /// Whether the emulator has processed everything the host had journaled
    /// when the runtime adopted it, its stored snapshot included: the host
    /// is asked for `Info` right after `Read`, and every record it sent
    /// before that reply (the snapshot record among them) must have been
    /// processed too, so a host whose only state is an initial snapshot is
    /// not caught up until the snapshot is restored.
    pub caught_up: bool,
    /// The position of the latest snapshot the host is known to hold: one
    /// this runtime saw accepted, or the one the host held at adoption.
    /// `None` when there is none, or only an initial one at (0, 0). The
    /// host may hold a later one: an orderly checkpoint whose deadline ran
    /// out after its request was sent can still be accepted, unseen.
    pub checkpoint: Option<Position>,
    /// Whether the terminal's history is missing lines: after a gap in the
    /// host's journal (for as long as this runtime runs; a snapshot cannot
    /// carry the mark, so a later runtime that restores one taken after the
    /// gap no longer knows), because the content limit displaced older output,
    /// or because a snapshot it was restored from had
    /// to leave out its oldest history (`Emulator::history_trimmed`, which
    /// ends once the loss no longer shows). For the viewer, which says so.
    pub history_trimmed: bool,
    /// The program's terminal modes as of the latest change published: what
    /// a viewer's input is encoded from. Here, rather than read from the
    /// emulator, so that input never waits on the emulator's lock (held
    /// for a viewer's screen and history reads) or for an encode.
    pub modes: Modes,
    /// The terminal's size as the emulator has it, published with `modes`
    /// and for the same reason (`HostTerminal::size` is the same value read
    /// from the emulator).
    pub size: Size,
}

/// A host terminal's state in the three classes the supervisor's status
/// evidence has for any terminal (`service::status::TerminalEvidence`), with
/// what each class carries there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostEvidence {
    /// The host answers for its child: whether it has exited and its exit
    /// code.
    Owned { dead: bool, exit_code: Option<i32> },
    /// The host has ended, and with it the terminal.
    Absent,
    /// The host may run but cannot be read (D-16): neither liveness nor an
    /// exit may be concluded from it.
    Unattributed,
}

impl HostStatus {
    /// Adoption refuses an unpinnable live child. A child pid without a
    /// start identity therefore means the host already reported a reaped
    /// child at adoption. A placeholder with no such history has pid zero.
    /// This can explain a refusal even after contact is lost. It doesn't
    /// say whether the final screen is ready (R-SMVSX).
    pub(crate) fn reaped_at_adoption(&self) -> bool {
        self.child_pid != 0 && self.child_start.is_none()
    }

    /// A program that left its alternate screen showing can no longer
    /// redraw it. Only the exit record settles this, after the last output
    /// and any open synchronized update (R-SMVSX, R-7BF1B).
    pub(crate) fn retains_final_screen(&self) -> bool {
        matches!(self.liveness, Liveness::Exited { .. }) && self.modes.alternate_screen
    }

    /// The root that a kill or sweep of the child's process tree may start
    /// from: the child, while the host reports it alive and the process
    /// under its pid still has the start identity pinned at adoption, which
    /// this reads from the process table each time. Never once the child is
    /// reaped, whose pid may since belong to anything, nor while a zombie,
    /// which needs no kill and whose children have been reparented; and not
    /// when the process table cannot be read, since a root must be certain.
    pub fn child_root(&self) -> Option<ProcessRoot> {
        match self.pinned_child() {
            Some(Ok(root)) => Some(root),
            Some(Err(_)) | None => None,
        }
    }

    /// [`Self::child_root`] for a caller that must tell "no root" from
    /// "could not tell": `Ok(None)` only when the child has really ended
    /// (reaped by the host, exited, its host gone, or its pid no longer the
    /// pinned process), an error when the process table could not be read
    /// or the host can no longer be read at all. Stop, Restart and Delete
    /// take their root this way, right after their probe, and refuse on the
    /// error rather than sweep without a root that may still be running
    /// (R-TMNM3: unexamined is unconfirmed, never
    /// gone). An unavailable host in particular says nothing about its
    /// child, so a host that became unreadable after the probe that
    /// authorized a verb fails the verb here (the plan's D-16) instead of
    /// letting it sweep without the child's tree.
    pub fn live_root(&self) -> anyhow::Result<Option<ProcessRoot>> {
        if let Liveness::Unavailable { reason, .. } = &self.liveness {
            return Err(anyhow::anyhow!(
                "the terminal host is unavailable ({reason}), so its child cannot be rooted"
            ));
        }
        match self.pinned_child() {
            Some(Ok(root)) => Ok(Some(root)),
            Some(Err(why)) => Err(anyhow::anyhow!(
                "could not read the terminal host's child {} before reaping it ({why}); \
                 refusing to report its process tree cleaned up",
                self.child_pid
            )),
            None => Ok(None),
        }
    }

    /// The child as pinned at adoption, if the process table still shows it
    /// running under that identity, whatever the host now says: the root
    /// Delete sweeps from, since it ends the terminal for good and must not
    /// leave the child's tree behind because its host went quiet.
    ///
    /// Unlike [`Self::live_root`], an unavailable or ended host does not
    /// stop this: the identity was pinned while the host was readable (a pid
    /// is not reused before the host reaps it), and a process that still has
    /// that pid and that start identity is the child itself, so rooting at
    /// it needs nothing from the host. That covers a host that is stopped,
    /// wedged or no longer readable, and a child that outlived its host
    /// (one that ignored the hangup of a host killed outright). A child
    /// reaped since, or a zombie, gives `None`, never a pid that may have
    /// passed to another process; so does a child that had exited before the
    /// runtime could pin it. `Err` when the process table cannot be read: a
    /// root must be certain, and the caller refuses rather than sweep
    /// without one.
    pub fn pinned_child_root(&self) -> Result<Option<ProcessRoot>, String> {
        match self.pinned_child_identity() {
            Some(root) => root.recheck(),
            None => Ok(None),
        }
    }

    /// The child's identity as pinned at adoption, NOT checked against the
    /// process table: what a failed create hands to the session it keeps, so
    /// that a later Stop, Restart or Delete still has a root once this
    /// runtime is gone (R-KQHJK). Never sweep or signal from it directly;
    /// [`ProcessRoot::recheck`] it at each use, as
    /// [`Self::pinned_child_root`] does.
    pub(crate) fn pinned_child_identity(&self) -> Option<ProcessRoot> {
        let start = self.child_start?;
        (self.child_pid > 1).then_some(ProcessRoot {
            pid: self.child_pid,
            start,
        })
    }

    /// The pinned child checked against the process table: `Ok` while it
    /// still runs, `Err` with why the check could not be made, `None` when
    /// there is no running child to check (none pinned, reaped, or no
    /// longer the same process).
    fn pinned_child(&self) -> Option<Result<ProcessRoot, String>> {
        let Liveness::Running { child: Some(root) } = &self.liveness else {
            return None;
        };
        root.recheck().transpose()
    }

    /// This state's answer to the process question the verbs decide on
    /// (Stop, Restart, Delete, prompt delivery, the tab reap).
    ///
    /// A child that [`Self::child_root`] gives is running. A child without a
    /// root (reaped, or the exit recorded) is dead, with no pid, so nothing
    /// signals a reaped pid. This can say dead
    /// a little before [`Self::evidence`] does, which waits for the exit
    /// record so that the exit is recorded with the final screen. A host
    /// that has ended is gone. An unavailable host, or a process table that
    /// cannot be read, is an error: the verbs treat an error as "could not
    /// tell" and refuse.
    ///
    /// [`TerminalProbe::Running`] carries a pid only. A caller that kills or
    /// sweeps from it must take the root with its start identity from
    /// [`Self::child_root`] rather than read an identity from the bare pid
    /// again, which could be a process that took the pid since.
    pub fn probe(&self) -> anyhow::Result<TerminalProbe> {
        match &self.liveness {
            Liveness::Running { .. } => match self.pinned_child() {
                Some(Ok(root)) => Ok(TerminalProbe::Running(root.pid)),
                Some(Err(why)) => Err(anyhow::anyhow!(
                    "the terminal host's child could not be checked: {why}"
                )),
                None => Ok(TerminalProbe::Dead),
            },
            Liveness::Exited { .. } => Ok(TerminalProbe::Dead),
            Liveness::Gone => Ok(TerminalProbe::Gone),
            Liveness::Unavailable { reason, .. } => Err(anyhow::anyhow!(
                "the terminal host is unavailable: {reason}"
            )),
        }
    }

    /// This state as status evidence ([`HostEvidence`]): running until the
    /// exit record has been processed, so that no exit is recorded before
    /// the output it follows has reached the screen.
    pub fn evidence(&self) -> HostEvidence {
        match &self.liveness {
            Liveness::Running { .. } => HostEvidence::Owned {
                dead: false,
                exit_code: None,
            },
            Liveness::Exited { exit } => HostEvidence::Owned {
                dead: true,
                exit_code: exit_code(*exit),
            },
            Liveness::Gone => HostEvidence::Absent,
            Liveness::Unavailable { .. } => HostEvidence::Unattributed,
        }
    }

    /// The child's exit code as the session records it: the status it
    /// exited with, `None` while it runs and for a death by signal (which
    /// has no exit code to give).
    pub fn exit_code(&self) -> Option<i32> {
        match &self.liveness {
            Liveness::Exited { exit } => exit_code(*exit),
            Liveness::Running { .. } | Liveness::Gone | Liveness::Unavailable { .. } => None,
        }
    }

    /// Where a hook report's recorded process chain must end to be
    /// attributed to this terminal: the child, as `procs::TerminalAnchor`
    /// describes a terminal's root process. Kept after the child exits,
    /// because a report written before the exit may still be waiting to be
    /// applied; with the start identity read while
    /// the child lived, so a pid reused since cannot match. A child that
    /// had already exited when the runtime adopted its host was never
    /// pinned, and is anchored by its pid alone. `None` without a child
    /// pid, and for a host that cannot be read.
    pub(crate) fn anchor(&self) -> Option<TerminalAnchor> {
        match &self.liveness {
            Liveness::Unavailable { .. } => None,
            Liveness::Running { .. } | Liveness::Exited { .. } | Liveness::Gone => {
                (self.child_pid > 1).then_some(TerminalAnchor {
                    pid: self.child_pid,
                    start: self.child_start,
                })
            }
        }
    }
}

/// A child exit as the session's exit code (see [`HostStatus::exit_code`]).
fn exit_code(exit: ChildExit) -> Option<i32> {
    match exit {
        ChildExit::Code(code) => Some(code),
        ChildExit::Signal(_) => None,
    }
}

// ---- The notifier ----------------------------------------------------------------

/// Where host terminals announce becoming exited, gone or unavailable: one
/// channel shared by every runtime, so that a single task (the ticker, the
/// tab reap) learns of every exit without polling each terminal. An exit is
/// announced once its record has been processed, so the screen it leaves is
/// final.
///
/// Unbounded, and bounded all the same: a runtime sends at most twice
/// (exited, then gone or unavailable).
#[derive(Debug, Clone)]
pub struct LivenessNotifier(mpsc::UnboundedSender<LivenessChange>);

/// One host terminal's new liveness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivenessChange {
    /// The host's socket, which names it.
    pub socket: PathBuf,
    pub liveness: Liveness,
}

impl LivenessNotifier {
    /// A notifier and the receiver its changes arrive at.
    pub fn channel() -> (Self, mpsc::UnboundedReceiver<LivenessChange>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (Self(sender), receiver)
    }
}

// ---- Adoption --------------------------------------------------------------------

/// How a runtime comes to its host, which decides what of the host's journal
/// is replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adoption {
    /// This supervisor has just spawned the host and nothing else has read
    /// it: all of its output is live, including what it wrote before the
    /// runtime connected, so the program's first queries are answered.
    ///
    /// The host's `delivered_end` checks the claim: a host that has sent
    /// output to some client before was read by someone, and its output up
    /// to there is seen replay all the same (a retried create that adopts a
    /// host an earlier supervisor already read, say).
    Fresh,
    /// The host ran before this runtime: what it journaled before adoption
    /// is replay, seen below the host's `delivered_end` and unseen from
    /// there (module docs, "Adoption"), and only what follows is live.
    Recovered,
}

/// What a runtime is made with.
#[derive(Debug, Clone)]
pub struct HostTerminalOptions {
    /// Content budget in ordinary lines. Zero disables scrollback.
    pub scrollback_lines: usize,
    /// The connection's deadlines.
    pub deadlines: ClientDeadlines,
    /// The emulator's clock.
    pub clock: Clock,
    /// Where to announce liveness changes.
    pub notifier: Option<LivenessNotifier>,
    /// When checkpoints are due. A runtime that spawned its host with a
    /// journal cap other than [`super::spawn::DEFAULT_JOURNAL_CAP`] passes
    /// [`CheckpointPolicy::for_journal_cap`] of it: the host's `Info` does
    /// not report its cap, so a runtime that did not spawn its host assumes
    /// the default.
    pub checkpoints: CheckpointPolicy,
    /// Holds every snapshot encode until opened, so that a test can show
    /// what happens while one runs.
    #[cfg(any(test, feature = "test-seams"))]
    pub encode_gate: Option<EncodeGate>,
}

impl Default for HostTerminalOptions {
    fn default() -> Self {
        Self {
            scrollback_lines: DEFAULT_SCROLLBACK_LINES,
            deadlines: ClientDeadlines::default(),
            clock: Clock::default(),
            notifier: None,
            checkpoints: CheckpointPolicy::default(),
            #[cfg(any(test, feature = "test-seams"))]
            encode_gate: None,
        }
    }
}

/// How many notices a [`NoticeSubscription`] can fall behind by before it
/// loses the oldest. A clipboard write can carry as much as the emulator's
/// OSC payload cap (megabytes), and a notice stays queued until every
/// subscription open when it was sent has read it, so the backlog is
/// short. With no subscription open, nothing is queued.
pub const NOTICE_BACKLOG: usize = 8;

/// A subscription to a host terminal's notices for the user: writes to the
/// clipboard (OSC 52; bells, title changes and writes to the primary
/// selection are not sent, see `Runtime::deliver_notices`), from live
/// output only, never from replayed output (module docs, "Adoption"), and
/// only those after the subscription was taken
/// ([`HostTerminal::subscribe_notices`]).
/// Each viewer attachment takes its own; every subscription gets every
/// notice.
#[derive(Debug)]
pub struct NoticeSubscription {
    receiver: broadcast::Receiver<Notice>,
    socket: PathBuf,
}

impl NoticeSubscription {
    /// The next notice, waiting for one; `None` once the runtime has ended.
    ///
    /// A subscription that fell more than [`NOTICE_BACKLOG`] notices behind
    /// has lost the oldest: that is logged, and the oldest still kept comes
    /// next. The runtime never waits for a subscriber, so a stalled viewer
    /// cannot stall the terminal.
    pub async fn recv(&mut self) -> Option<Notice> {
        loop {
            match self.receiver.recv().await {
                Ok(notice) => return Some(notice),
                Err(broadcast::error::RecvError::Lagged(lost)) => {
                    warn!(socket = %self.socket.display(), lost, "a viewer fell behind a terminal's notices and lost the oldest");
                }
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    }

    /// The next notice if one is waiting, without waiting (losing the
    /// oldest as [`Self::recv`] does).
    pub fn try_recv(&mut self) -> Option<Notice> {
        loop {
            match self.receiver.try_recv() {
                Ok(notice) => return Some(notice),
                Err(broadcast::error::TryRecvError::Lagged(lost)) => {
                    warn!(socket = %self.socket.display(), lost, "a viewer fell behind a terminal's notices and lost the oldest");
                }
                Err(_) => return None,
            }
        }
    }
}

/// A gate every snapshot encode waits at, on the blocking pool and holding
/// the emulator as an encode does, until it is opened (or for at most
/// [`EncodeGate::LIMIT`], so that a test that forgets cannot hang the
/// pool). A test seam.
#[cfg(any(test, feature = "test-seams"))]
#[derive(Debug, Clone, Default)]
pub struct EncodeGate(Arc<(StdMutex<GateState>, std::sync::Condvar)>);

/// An [`EncodeGate`]'s state: whether it is open, the fault it makes
/// every encode past it have, and what encodes it has seen.
#[cfg(any(test, feature = "test-seams"))]
#[derive(Debug, Default)]
struct GateState {
    open: bool,
    fault: Option<EncodeFault>,
    /// An encode has reached the gate.
    entered: bool,
    /// An encode has gone past the gate, opened or not.
    passed: bool,
    /// An encode went past the gate because [`EncodeGate::LIMIT`] ran out,
    /// not because the gate was opened.
    expired: bool,
    /// An encode went past the gate because it was cancelled (its runtime
    /// was stopped), not because the gate was opened.
    cancelled: bool,
}

/// A failure an [`EncodeGate`] makes an encode have, for the paths that
/// hand the emulator back (or cannot). A test seam.
#[cfg(any(test, feature = "test-seams"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeFault {
    /// The encoder panics: its guard hands the emulator back.
    EncoderPanics,
    /// The task panics outside the encoder's guard, losing the emulator,
    /// as a cancelled task would.
    TaskLost,
}

#[cfg(any(test, feature = "test-seams"))]
impl EncodeGate {
    /// The longest an encode waits at a gate never opened.
    pub const LIMIT: Duration = Duration::from_secs(30);

    /// A gate that holds encodes until [`Self::open`].
    pub fn closed() -> Self {
        Self::default()
    }

    /// Let every encode through, now and from now on.
    pub fn open(&self) {
        let (state, opened) = &*self.0;
        state.lock().unwrap_or_else(PoisonError::into_inner).open = true;
        opened.notify_all();
    }

    /// Wait, blocking, up to `within` until an encode has reached the gate,
    /// and say whether one did: the observable that an encode is in
    /// progress, for a test of what happens meanwhile.
    pub fn wait_entered(&self, within: Duration) -> bool {
        let (state, changed) = &*self.0;
        let guard = state.lock().unwrap_or_else(PoisonError::into_inner);
        changed
            .wait_timeout_while(guard, within, |state| !state.entered)
            .unwrap_or_else(PoisonError::into_inner)
            .0
            .entered
    }

    /// Whether an encode has gone past the gate yet: `false` while every
    /// encode that reached it is still held.
    pub fn passed(&self) -> bool {
        let (state, _) = &*self.0;
        state.lock().unwrap_or_else(PoisonError::into_inner).passed
    }

    /// Whether an encode went past the gate because [`Self::LIMIT`] ran
    /// out: a test that held an encode on purpose must see `false`, or its
    /// premise (the encode held throughout) did not hold.
    pub fn expired(&self) -> bool {
        let (state, _) = &*self.0;
        state.lock().unwrap_or_else(PoisonError::into_inner).expired
    }

    /// Whether an encode went past the gate, unopened, because it was
    /// cancelled: the runtime holding it was stopped
    /// ([`HostTerminal::abort`]).
    pub fn cancelled(&self) -> bool {
        let (state, _) = &*self.0;
        state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .cancelled
    }

    /// Hold every encode from now on again, until [`Self::open`]: for a test
    /// that lets some encodes through and then holds a later one.
    pub fn close(&self) {
        let (state, _) = &*self.0;
        state.lock().unwrap_or_else(PoisonError::into_inner).open = false;
    }

    /// Make every encode past the gate have `fault`.
    pub fn fail_with(&self, fault: EncodeFault) {
        let (state, _) = &*self.0;
        state.lock().unwrap_or_else(PoisonError::into_inner).fault = Some(fault);
    }

    /// Wait until the gate is open, the encode is cancelled (as an encode
    /// held anywhere else would see it), or [`Self::LIMIT`] has passed, and
    /// say which fault the encode is to have.
    fn pass(&self, cancel: &Cancel) -> Option<EncodeFault> {
        /// How often a held encode looks at its cancel.
        const CANCEL_POLL: Duration = Duration::from_millis(5);
        let (state, changed) = &*self.0;
        let mut guard = state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.entered = true;
        changed.notify_all();
        let until = Instant::now() + Self::LIMIT;
        while !guard.open && !cancel.is_cancelled() && Instant::now() < until {
            guard = changed
                .wait_timeout(guard, CANCEL_POLL)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        guard.passed = true;
        if !guard.open {
            if cancel.is_cancelled() {
                guard.cancelled = true;
            } else {
                guard.expired = true;
            }
        }
        guard.fault
    }
}

/// Why no runtime was started for a host.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AdoptError {
    /// Nothing listens there any more.
    #[error("no terminal host: {0}")]
    Gone(Gone),
    /// Something answers that cannot be used. It is left alone; `peer`, when
    /// known, is what may end it.
    #[error("the terminal host is unavailable: {reason}")]
    Unavailable {
        reason: Unavailability,
        peer: Option<HostProcess>,
    },
}

impl From<ConnectError> for AdoptError {
    fn from(error: ConnectError) -> Self {
        match error {
            ConnectError::Gone(gone) => AdoptError::Gone(gone),
            ConnectError::Busy { peer } => AdoptError::Unavailable {
                reason: Unavailability::Busy,
                peer,
            },
            ConnectError::Unavailable { reason, peer } => AdoptError::Unavailable {
                reason: Unavailability::Connect(reason),
                peer,
            },
        }
    }
}

// ---- The handle ------------------------------------------------------------------

/// A terminal that runs in a terminal host, as the rest of the supervisor
/// holds it. Clones share one runtime; the runtime's task ends when the last
/// clone is dropped (closing its connection and leaving the host running),
/// or when the host ends.
///
/// Two handles are equal when they share one runtime: a new runtime for the
/// same host is a new terminal handle, even though it names the same socket.
///
/// A handle is what backs one of a session's terminals (its agent, or one
/// of its tabs). Every create makes one, every Restart makes a new one, and
/// a restarted supervisor's reload makes one for every host row whose host
/// it finds again (`service::core::host_handover`): adopted, or, for a host
/// it cannot read, a handle that answers as unavailable
/// ([`Self::unavailable`]). An unreadable host ([`Liveness::Unavailable`])
/// fails probes and provides no status evidence. An unconditional Delete
/// can still end it. A Delete requiring only that no tabs be open can
/// also end an adopted main terminal through its pinned host identity,
/// which a handle keeps through failed re-adoptions. For a main startup
/// placeholder ([`Self::is_startup_placeholder`]), which has no such
/// identity, that Delete checks what serves its socket now (R-NNGTQ).
/// Attach's revalidation uses `PartialEq` (one runtime) to ask whether a
/// session still has the terminal it resolved before taking its lock.
#[derive(Clone)]
pub struct HostTerminal {
    inner: Arc<Inner>,
}

/// What every clone of one handle shares. Dropping it drops the senders,
/// which is how the task learns that nobody holds the terminal any more.
struct Inner {
    socket: PathBuf,
    emulator: Arc<StdMutex<Held>>,
    /// The runtime's notice sender, weakly: subscriptions are made through
    /// it while the runtime runs, and it neither keeps the channel open
    /// once the runtime ends nor, as an idle receiver would, keeps the last
    /// notices queued for nobody.
    notices: broadcast::WeakSender<Notice>,
    /// Woken whenever the emulator comes back from an encode.
    returned: Arc<tokio::sync::Notify>,
    status: watch::Receiver<HostStatus>,
    /// The same immutable policy the runtime uses. The stop checks its
    /// threshold without a request so a short tail takes no encode slot.
    checkpoints: CheckpointPolicy,
    input: mpsc::Sender<InputRequest>,
    control: mpsc::Sender<Control>,
    size: watch::Sender<Option<ResizeRequest>>,
    /// The input epoch, shared with the runtime: how many connections ended
    /// with caller input lost. A request carries the epoch it was asked for
    /// in (at the call, or the sequence's), stamped before it waited for room
    /// in the queue, and one from an older epoch is not sent (module docs,
    /// "Input"): a caller blocked on a full queue when input was lost is
    /// behind the hole too.
    epoch: Arc<AtomicU64>,
    /// How many times the runtime's connection to its host ended and the
    /// runtime connected again and resumed its stream on the new connection
    /// ([`HostTerminal::reconnects`]).
    reconnected: Arc<AtomicU64>,
    /// The emulator's history budget in ordinary lines, as made.
    scrollback_lines: usize,
    /// The terminal's budget for pastes waiting for the task, in bytes
    /// ([`MAX_PASTE`]): taken before a paste enters the task's channel,
    /// given back once its last piece is sent or it is dropped.
    paste_budget: Arc<tokio::sync::Semaphore>,
    /// The runtime's snapshot encodes, shared with it: what
    /// [`HostTerminal::abort`] cancels and [`HostTerminal::encodes_ended`]
    /// waits for.
    encodes: Arc<Encodes>,
    /// Ends the runtime's task where it waits, for [`HostTerminal::abort`].
    task: tokio::task::AbortHandle,
    /// The host process this runtime adopted, from the adoption's
    /// connection: see [`HostTerminal::adopted_process`].
    adopted: Option<HostProcess>,
    /// The size the host reported on adoption, before this runtime
    /// could send any resize. A placeholder has no such report.
    adopted_size: Option<Size>,
    /// No runtime drives this handle: it was made by
    /// [`HostTerminal::unavailable`], [`HostTerminal::unavailable_again`] or
    /// [`HostTerminal::gone`]. That says nothing about the past. A handle a
    /// failed re-adoption left had a runtime once, and keeps the process that
    /// runtime adopted in `adopted`; only one with neither is a startup
    /// placeholder ([`HostTerminal::is_startup_placeholder`]).
    placeholder: bool,
    /// Discovery found several terminals for this launch. The placeholder
    /// may still name one of them for Delete, so its socket alone can't
    /// tell Replace whether it can account for every agent.
    duplicate_agent_launch: bool,
    /// The host's client tag, as its `Info` gave it at adoption, when this
    /// build reads it. A failed retry can retain this alongside the
    /// process pin even though it has no current tag to report.
    tag: Option<HostTag>,
}

/// A runtime's snapshot encodes, as a handle sees them: how many run on the
/// blocking pool now, and the flag that cancels them.
///
/// An encode runs on a thread of tokio's blocking pool, which nothing can
/// interrupt from outside, and a runtime that owns the pool waits for it
/// when it drops: an encode a supervisor's orderly stop left running would
/// hold the process (and its state directory's claim) for as long as it
/// takes, seconds at full scrollback. So every encode looks at the flag
/// between rows (`farhelm_terminal_emulator::Cancel`) and gives up once it
/// is set, and the count lets the stop wait until they have.
#[derive(Debug)]
struct Encodes {
    cancel: Arc<std::sync::atomic::AtomicBool>,
    running: watch::Sender<usize>,
}

impl Encodes {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            running: watch::channel(0).0,
        })
    }
}

/// Counts one encode as running from its making until it is dropped, at
/// the end of the encode's blocking job, however that job ends.
struct RunningEncode(Arc<Encodes>);

impl RunningEncode {
    fn start(encodes: &Arc<Encodes>) -> Self {
        encodes.running.send_modify(|running| *running += 1);
        Self(Arc::clone(encodes))
    }
}

impl Drop for RunningEncode {
    fn drop(&mut self) {
        self.0.running.send_modify(|running| *running -= 1);
    }
}

/// What the emulator's lock guards: the emulator, or the view of it left
/// while it is away, and what a reader must see consistently with it.
struct Held {
    slot: Slot,
    /// Logical line numbers belong to one emulator. A viewer can outlive
    /// this runtime, so a rebuild count starting at zero can't identify it.
    history_generation: [u8; 16],
    /// How many times the runtime replaced the emulator with another (a
    /// restored snapshot, the one at adoption included). Every replacement
    /// goes through `Runtime::rebuild`; an encode hands back the same
    /// emulator and is not one.
    rebuilds: u64,
    /// How many resize records changed the emulator's size: each reflows
    /// its history and moves lines between it and the screen without being
    /// a rebuild. Counted by `Runtime::resize_emulator`, under this lock.
    resizes: u64,
    /// Latest local request whose journal position we have reached.
    /// Sample this with the size, including between applying a resize
    /// and publishing status, when its reflow is already visible.
    completed_resize: u64,
    /// Whether a gap left the history short, a mark the emulator does not
    /// carry: kept for as long as this runtime runs (a snapshot cannot
    /// carry it either, so a later runtime that restores one taken after
    /// the gap no longer knows).
    history_gap: bool,
}

impl Held {
    fn new(emulator: Emulator) -> Self {
        Self {
            slot: Slot::Live(Box::new(emulator)),
            history_generation: uuid::Uuid::new_v4().into_bytes(),
            rebuilds: 0,
            resizes: 0,
            completed_resize: 0,
            history_gap: false,
        }
    }

    /// The emulator's modes and size now, from the emulator or the view
    /// left while it is away (`HostStatus::modes`, `HostStatus::size`).
    fn modes_and_size(&self) -> (Modes, Size) {
        match &self.slot {
            Slot::Live(emulator) => (emulator.modes(), size_of(emulator)),
            Slot::Encoding(view) | Slot::Lost(view) => (view.modes, view.size),
        }
    }

    /// Whether the history is short: a gap, or the emulator's own trimming
    /// (`HostStatus::history_trimmed`).
    fn history_trimmed(&self) -> bool {
        self.history_gap
            || match &self.slot {
                Slot::Live(emulator) => emulator.history_trimmed(),
                Slot::Encoding(view) | Slot::Lost(view) => view.history_trimmed,
            }
    }
}

/// The emulator as [`HostTerminal::read`] and [`HostTerminal::try_read`]
/// hand it out, under its lock, with what the runtime knows about it beyond
/// its own state. Derefs to the [`Emulator`].
pub struct EmulatorRef<'a> {
    emulator: &'a Emulator,
    held: &'a Held,
}

impl EmulatorRef<'_> {
    /// Stable across resizes, encodes and viewer changes. A restore starts
    /// a new generation even for the same agent run because a checkpoint
    /// doesn't carry the history counters. Pair this with the primary
    /// grid's clear count to tell when a reading place still applies.
    pub(crate) fn history_generation(&self) -> [u8; 16] {
        self.held.history_generation
    }

    /// How many times the runtime replaced the emulator with another (a
    /// restored snapshot). A reader that keeps something derived from the
    /// emulator's history (a viewer's grid stream) starts over when this
    /// changes: the new emulator's history is not the old one's.
    pub fn rebuilds(&self) -> u64 {
        self.held.rebuilds
    }

    /// How many resize records changed the emulator's size. A resize is not
    /// a rebuild, but it reflows the history and moves lines between it and
    /// the screen, so a reader that keeps something derived from the
    /// history starts over when this changes too.
    pub fn resizes(&self) -> u64 {
        self.held.resizes
    }

    /// Whether the history is short, by a gap in the host's output or by
    /// the emulator's own trimming. Shadows [`Emulator::history_trimmed`],
    /// which knows only the second.
    pub fn history_trimmed(&self) -> bool {
        self.held.history_trimmed()
    }

    /// Keep the recovery warning after a journal gap even when subsequent output
    /// has filled the scrollback again.
    pub fn history_limited(&self) -> bool {
        !self.held.history_gap && Emulator::history_limited(self)
    }
}

impl std::ops::Deref for EmulatorRef<'_> {
    type Target = Emulator;

    fn deref(&self) -> &Emulator {
        self.emulator
    }
}

/// Where a host terminal's emulator is: home, or away being encoded, with
/// a `View` of it left behind (module docs, "Checkpoints"). Holding the
/// emulator in an enum makes "nothing changes the emulator during an
/// encode" structural: there is no emulator to change.
enum Slot {
    /// Boxed, so that sending it away for an encode moves a pointer.
    Live(Box<Emulator>),
    Encoding(View),
    /// The encode's task was lost, and the emulator with it
    /// ([`Unavailability::EmulatorLost`]); the views keep reading the last
    /// view, and `read` fails.
    Lost(View),
}

/// What the views read of an emulator: taken just before it leaves for an
/// encode, and current until it comes back, since nothing changes it while
/// it is away.
#[derive(Debug, Clone)]
struct View {
    screen_text: String,
    title: String,
    modes: Modes,
    size: Size,
    history_trimmed: bool,
}

impl View {
    /// The view of `emulator` now.
    fn of(emulator: &Emulator) -> Self {
        let size = emulator.size();
        Self {
            screen_text: emulator.screen_text(),
            title: emulator.title().to_owned(),
            modes: emulator.modes(),
            size: Size {
                cols: size.columns,
                rows: size.lines,
            },
            history_trimmed: emulator.history_trimmed(),
        }
    }
}

/// An emulator's size in the host's terms.
fn size_of(emulator: &Emulator) -> Size {
    let size = emulator.size();
    Size {
        cols: size.columns,
        rows: size.lines,
    }
}

impl PartialEq for HostTerminal {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl Eq for HostTerminal {}

impl std::fmt::Debug for HostTerminal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HostTerminal")
            .field("socket", &self.inner.socket)
            .field("liveness", &self.inner.status.borrow().liveness)
            .finish_non_exhaustive()
    }
}

/// What became of one [`HostTerminal::send_input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFate {
    /// Every byte reached the pty.
    Written,
    /// Some or all of it did not reach the pty: nothing reads the terminal
    /// any more, or a write to it failed (`crates/terminal-host/SPEC.md`,
    /// "Input"). Bytes written before the rest was discarded did reach it.
    Discarded,
    /// It was sent, and the connection ended before the host said what
    /// became of it. Some of it may have reached the program, so it is not
    /// sent again, and must not be by the caller either.
    Unknown,
    /// It was never sent: the terminal ended first.
    NotSent,
}

/// The fate of one input, once it is known: of each `Input` it went out
/// as, combined (one for an input from [`HostTerminal::send_input`], one
/// per `MAX_INPUT` bytes for a paste).
#[derive(Debug)]
pub struct InputReceipt(Vec<oneshot::Receiver<InputFate>>);

/// The parts of one multi-part input, from [`HostTerminal::input_sequence`]:
/// every part carries the input epoch the sequence was made in, so once any
/// input is lost with a connection, the parts asked for afterwards are
/// [`InputFate::NotSent`] rather than written after the hole, whether or not
/// the caller waited for a receipt in between. A sequence is for one run of
/// parts that belong together (a viewer's attachment, a prompt and its
/// submit); the next one starts a new sequence.
///
/// It holds the terminal weakly: a sequence kept after every
/// [`HostTerminal`] handle is gone does not keep the runtime (and its
/// connection) alive, and its parts are then refused as ended.
#[derive(Debug, Clone)]
pub struct InputSequence {
    inner: Weak<Inner>,
    epoch: u64,
}

impl InputSequence {
    /// Queue one part, as [`HostTerminal::send_input`] does, in this
    /// sequence's epoch.
    pub async fn send(&self, data: &[u8]) -> Result<InputReceipt, InputRefused> {
        if data.is_empty() || data.len() > MAX_INPUT {
            return Err(InputRefused::Invalid);
        }
        let inner = self.inner.upgrade().ok_or(InputRefused::Ended)?;
        HostTerminal { inner }
            .queue_input(data.to_vec(), self.epoch, None)
            .await
    }

    /// Queue a whole paste, 1 to [`MAX_PASTE`] bytes already encoded (its
    /// bracketed-paste markers included when `bracketed`), in this
    /// sequence's epoch: the task writes it as consecutive `Input`s with
    /// nothing between them, and closes a bracketed one that a lost
    /// connection cut short (module docs, "A paste goes in whole"). Its
    /// receipt is [`InputFate::Written`] only once every byte was written.
    ///
    /// Waits, first, for room in the terminal's paste budget, then as
    /// [`HostTerminal::send_input`] does; dropped while waiting, it sent
    /// nothing. Takes the paste by value, so that a paste waiting here is
    /// held once.
    ///
    /// `bracketed` must say whether `data` opens with the bracketed-paste
    /// marker: the task trusts it to decide whether a paste cut short needs
    /// closing.
    pub async fn send_paste(
        &self,
        data: Vec<u8>,
        bracketed: bool,
    ) -> Result<InputReceipt, InputRefused> {
        if data.is_empty() || data.len() > MAX_PASTE {
            return Err(InputRefused::Invalid);
        }
        let inner = self.inner.upgrade().ok_or(InputRefused::Ended)?;
        let len = u32::try_from(data.len()).map_err(|_| InputRefused::Invalid)?;
        let budget = Arc::clone(&inner.paste_budget)
            .acquire_many_owned(len)
            .await
            .map_err(|_| InputRefused::Ended)?;
        HostTerminal { inner }
            .queue_input(
                data,
                self.epoch,
                Some(PasteRequest {
                    bracketed,
                    _budget: budget,
                }),
            )
            .await
    }
}

impl InputReceipt {
    /// Wait for the input's fate. A runtime that ended without saying is
    /// [`InputFate::Unknown`], which never invites a resend.
    ///
    /// For a paste sent as several `Input`s, the fate is
    /// [`InputFate::Written`] when every one was written,
    /// [`InputFate::NotSent`] when none was sent, [`InputFate::Discarded`]
    /// when the host discarded any, and [`InputFate::Unknown`] otherwise:
    /// some of the paste reached the program, or may have, and the rest
    /// did not, which a caller treats like an unknown fate and never sends
    /// again.
    ///
    /// The wait has no bound of its own: an input is resolved when the host
    /// acknowledges it, and a program that stops reading its terminal over a
    /// healthy connection holds its input unacknowledged for as long as it
    /// does. A caller that cannot wait that long bounds the wait itself; to
    /// that caller, an input whose wait ran out is unknown.
    pub async fn fate(self) -> InputFate {
        let mut fates = Vec::with_capacity(self.0.len());
        for piece in self.0 {
            fates.push(piece.await.unwrap_or(InputFate::Unknown));
        }
        combined_fate(&fates)
    }
}

/// The fate of an input from the fates of the `Input`s it went out as
/// ([`InputReceipt::fate`] says how they combine).
fn combined_fate(fates: &[InputFate]) -> InputFate {
    if fates.iter().all(|fate| *fate == InputFate::Written) {
        InputFate::Written
    } else if fates.iter().all(|fate| *fate == InputFate::NotSent) {
        InputFate::NotSent
    } else if fates.contains(&InputFate::Discarded) {
        InputFate::Discarded
    } else {
        InputFate::Unknown
    }
}

/// Why [`HostTerminal::send_input`] took nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputRefused {
    /// The input is empty or longer than `MAX_INPUT` (a paste: than
    /// [`MAX_PASTE`]). A caller splits longer input itself, never inside a
    /// key's encoding.
    #[error("an input must be 1 to MAX_INPUT bytes (MAX_PASTE for a paste)")]
    Invalid,
    /// The terminal's runtime has ended.
    #[error("the terminal has ended")]
    Ended,
}

/// Why [`HostTerminal::resize`] took nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ResizeRefused {
    /// A size outside what a host accepts (1 to `MAX_DIMENSION` each way).
    #[error("a terminal size must be 1 to MAX_DIMENSION each way")]
    Invalid,
    /// The terminal's runtime has ended.
    #[error("the terminal has ended")]
    Ended,
}

/// How a [`HostTerminal::shutdown`] went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownReport {
    /// Whether the host acknowledged the shutdown.
    pub goodbye: bool,
    /// Whether the host was confirmed ended: its process gone (or, without
    /// a known process, its socket file). When it was not, `peer` is what
    /// may still end it.
    pub ended: bool,
    /// The host's process, from the connection.
    pub peer: Option<HostProcess>,
}

/// One caller's input, on its way to the task: one `Input`, or a whole
/// paste that the task queues as several in one turn.
struct InputRequest {
    data: Vec<u8>,
    /// One receipt for each `MAX_INPUT` bytes of `data`, in order.
    fates: Vec<oneshot::Sender<InputFate>>,
    /// The input epoch when `send_input` was called (`Inner::epoch`).
    epoch: u64,
    /// For a paste: what the task needs to know of it.
    paste: Option<PasteRequest>,
}

/// What a paste's request carries besides its bytes.
struct PasteRequest {
    /// Whether the paste is bracketed, which the task closes if a lost
    /// connection cuts it short (`Runtime::open_pastes`).
    bracketed: bool,
    /// The paste's share of the terminal's paste budget
    /// (`Inner::paste_budget`), given back when this is dropped: with the
    /// request, or with the paste's last piece once it is sent.
    _budget: tokio::sync::OwnedSemaphorePermit,
}

impl InputRequest {
    /// Report the whole request not sent.
    fn not_sent(self) {
        for fate in self.fates {
            let _ = fate.send(InputFate::NotSent);
        }
    }
}

/// A request to the task that is never held back behind input.
enum Control {
    Shutdown(oneshot::Sender<ShutdownReport>),
    Checkpoint {
        deadline: tokio::time::Instant,
        reply: oneshot::Sender<CheckpointOutcome>,
    },
    /// [`HostTerminal::history_seed`]: encode a Restart seed of the
    /// emulator, at most `max_bytes`, on the blocking pool.
    Seed {
        max_bytes: usize,
        reply: oneshot::Sender<Option<Snapshot>>,
    },
}

/// Take the emulator out of `held` for an encode on the blocking pool,
/// leaving a [`View`] of it for the views, or `None` when it is not home
/// (away in another encode, or lost). The runtime's task brings it back
/// with [`bring_home`]; only one encode has it at a time.
fn take_for_encode(held: &StdMutex<Held>) -> Option<Box<Emulator>> {
    let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
    let view = match &held.slot {
        Slot::Live(emulator) => View::of(emulator),
        Slot::Encoding(_) | Slot::Lost(_) => return None,
    };
    match std::mem::replace(&mut held.slot, Slot::Encoding(view)) {
        Slot::Live(emulator) => Some(emulator),
        Slot::Encoding(_) | Slot::Lost(_) => unreachable!("just looked"),
    }
}

/// Put `emulator` back in `held` after an encode [`take_for_encode`] started,
/// and wake whoever waits for it (`HostTerminal::read`).
fn bring_home(held: &StdMutex<Held>, returned: &tokio::sync::Notify, emulator: Box<Emulator>) {
    held.lock().unwrap_or_else(PoisonError::into_inner).slot = Slot::Live(emulator);
    returned.notify_waiters();
}

impl HostTerminal {
    /// Connect to the host at `socket`, take it over, and start its runtime.
    ///
    /// Before returning it pins the child (reading the host's `Info`, the
    /// child's process, and `Info` again, so that the identity read is the
    /// child's: a pid is not reused before the host reaps it), starts
    /// reading the host's journal from the start, and makes two more `Info`
    /// round trips, one after the other, by the second of whose replies the
    /// stream's first record has arrived (`crates/terminal-host/SPEC.md`,
    /// "Reading", on the order of replies and records). When that record
    /// is a snapshot record it is restored here, so a host whose stored
    /// snapshot cannot be restored is an [`AdoptError`], never a terminal
    /// that looks usable for a moment. It does not wait for the rest of the
    /// journal; [`HostStatus::caught_up`] says when it has been processed.
    pub async fn adopt(
        socket: &Path,
        adoption: Adoption,
        options: HostTerminalOptions,
    ) -> Result<HostTerminal, AdoptError> {
        let conn = HostConnection::connect_with(socket, options.deadlines).await?;
        Self::adopt_connected(conn, socket, adoption, options).await
    }

    /// [`Self::adopt`] for a host discovery found, over the connection the
    /// scan made, which owns the host from now on
    /// (`super::registry`'s module docs): a second connection would take
    /// the host over from the first, so the scan's is the one kept. The
    /// scan sent the host only `Hello` and `Info`, both answered, so the
    /// adoption's own exchange starts from a connection that owes it
    /// nothing, as one just made does.
    pub async fn adopt_found(
        host: super::registry::LiveHost,
        adoption: Adoption,
        options: HostTerminalOptions,
    ) -> Result<HostTerminal, AdoptError> {
        let super::registry::LiveHost {
            socket, connection, ..
        } = host;
        Self::adopt_connected(connection, &socket, adoption, options).await
    }

    /// The adoption itself (see [`Self::adopt`]), over `conn`, a connection
    /// to the host at `socket` that has sent no `Read` and no input and has
    /// every reply it asked for.
    async fn adopt_connected(
        mut conn: HostConnection,
        socket: &Path,
        adoption: Adoption,
        options: HostTerminalOptions,
    ) -> Result<HostTerminal, AdoptError> {
        let peer = conn.peer();
        let unavailable = |reason| AdoptError::Unavailable { reason, peer };
        let (child, info) = pin_child(&mut conn)
            .await
            .map_err(|error| unavailable(Unavailability::Request(error)))?;
        // A child the host has already reaped is exited only once the
        // stream's exit record is processed, after the output it left.
        // HostStatus::reaped_at_adoption relies on this being the only
        // successful adoption without a child start identity.
        let (liveness, child_start) = match child {
            Child::Running(root) => (Liveness::Running { child: Some(root) }, Some(root.start)),
            Child::Reaped => (Liveness::Running { child: None }, None),
            Child::Unpinned => {
                return Err(unavailable(Unavailability::ChildUnpinned {
                    pid: info.child_pid,
                }));
            }
        };
        conn.start_read(Position::default())
            .await
            .map_err(|error| unavailable(Unavailability::Request(error)))?;
        // The fence: two `Info` round trips after `Read`, the second sent
        // only once the first is answered. A version-1 host's `Read` only
        // sets the stream's cursor (`handle`, crates/terminal-host/src/
        // host.rs); records move from the cursor into the outgoing queue
        // only at the end of a loop iteration (`refill_outgoing`, after
        // `act_on_buffered` in `Host::step`), and a reply is written only at
        // the start of a later one (`write_client` comes before the client
        // is read and acted on). So the first reply can overtake the
        // stream's first record, when `Read` and `Info` are acted on in one
        // iteration; but that iteration ends by queuing the first record
        // (the snapshot record, when there is one), and the second `Info`,
        // sent after the first reply was written, is acted on in a later
        // iteration and answered behind it. Once the second reply is read,
        // the first record (when the stream held one at `Read`) has been
        // decoded and is queued in the client.
        // The host's SPEC states this order ("Reading") for exactly the
        // exchange made here, so every host keeps it for this adoption:
        // every reply the adoption asked for before `Read` has been received
        // (the pinning's `Info`s), it has sent no input (so no
        // acknowledgement is owed), and after `Read` it sends one `Info`,
        // waits for its reply, and then sends one more.
        for _ in 0..2 {
            conn.info()
                .await
                .map_err(|error| unavailable(Unavailability::Request(error)))?;
        }
        let fence = conn.queued_events();

        let adopted_end = Position {
            offset: info.end,
            resizes: info.resizes,
        };
        let replay = match adoption {
            Adoption::Fresh if info.delivered_end > 0 => {
                warn!(
                    socket = %socket.display(),
                    delivered_end = info.delivered_end,
                    "a terminal host adopted as fresh has sent output to a client before; \
                     replaying that output without side effects"
                );
                let seen = Position {
                    offset: info.delivered_end,
                    resizes: 0,
                };
                Replay::until(info.delivered_end, seen)
            }
            Adoption::Fresh => Replay::finished(),
            Adoption::Recovered => Replay::until(info.delivered_end, adopted_end),
        };
        let checkpoints = Checkpoints::new(options.checkpoints, info.snapshot);
        let emulator = Arc::new(StdMutex::new(Held::new(Emulator::with_content_budget(
            emulator_size(info.initial_size),
            options.scrollback_lines,
        ))));
        let (notices, _) = broadcast::channel(NOTICE_BACKLOG);
        let weak_notices = notices.downgrade();
        let returned = Arc::new(tokio::sync::Notify::new());
        let initial = HostStatus {
            liveness: liveness.clone(),
            child_pid: info.child_pid,
            child_start,
            position: Position::default(),
            revision: 0,
            primary_write_generation: 0,
            caught_up: fence == 0 && adopted_end == Position::default(),
            checkpoint: checkpoints.accepted(),
            history_trimmed: false,
            modes: emulator
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .modes_and_size()
                .0,
            size: info.initial_size,
        };
        let (status_tx, status_rx) = watch::channel(initial);
        let (input_tx, input_rx) = mpsc::channel(INPUT_QUEUE);
        let (control_tx, control_rx) = mpsc::channel(1);
        let (size_tx, size_rx) = watch::channel(None);
        let epoch = Arc::new(AtomicU64::new(0));
        let reconnected = Arc::new(AtomicU64::new(0));
        let encodes = Encodes::new();

        let tag = HostTag::decode(&info.tag).ok();
        let mut runtime = Runtime {
            tab_tag: tag
                .clone()
                .filter(|tag| matches!(tag.role, super::HostRole::Tab { .. })),
            socket: socket.to_path_buf(),
            deadlines: options.deadlines,
            clock: options.clock,
            notifier: options.notifier,
            scrollback_lines: options.scrollback_lines,
            emulator: emulator.clone(),
            status: status_tx,
            input_rx,
            control_rx,
            size_rx,
            size_open: true,
            size_wanted: None,
            size_requested: None,
            peer,
            position: Position::default(),
            have_state: false,
            replay,
            adopted_end,
            pending: VecDeque::new(),
            pending_answer_bytes: 0,
            in_flight: VecDeque::new(),
            counts: InputCounts::default(),
            reconnects: VecDeque::new(),
            fence,
            epoch: epoch.clone(),
            reconnected: reconnected.clone(),
            host_size: info.size,
            host_resizes: info.resizes,
            resize_goal: None,
            open_pastes: 0,
            checkpoints,
            redraw_wanted: false,
            notices,
            #[cfg(any(test, feature = "test-seams"))]
            encode_gate: options.encode_gate,
            returned: returned.clone(),
            encodes: Arc::clone(&encodes),
            encoding: None,
            lost: false,
            deferred: None,
        };
        if fence > 0 {
            // Queued already, so this does not wait.
            let first = conn
                .next_event()
                .await
                .map_err(|error| unavailable(Unavailability::Request(error)))?;
            if let Turn::Unavailable(reason) = runtime.on_event(first).await {
                return Err(unavailable(reason));
            }
        }
        let task = tokio::spawn(runtime.run(conn)).abort_handle();
        Ok(HostTerminal {
            inner: Arc::new(Inner {
                socket: socket.to_path_buf(),
                emulator,
                notices: weak_notices,
                status: status_rx,
                checkpoints: options.checkpoints,
                input: input_tx,
                control: control_tx,
                size: size_tx,
                epoch,
                reconnected,
                returned,
                scrollback_lines: options.scrollback_lines,
                paste_budget: Arc::new(tokio::sync::Semaphore::new(MAX_PASTE)),
                encodes,
                task,
                adopted: peer,
                adopted_size: Some(info.size),
                placeholder: false,
                duplicate_agent_launch: false,
                tag,
            }),
        })
    }

    /// A handle for a host at `socket` that the supervisor knows of and will
    /// not drive: a terminal whose runtime has already ended
    /// [`Liveness::Unavailable`] with `reason` and `peer`, without ever
    /// having connected.
    ///
    /// It exists so that a terminal startup could not adopt (its host does
    /// not answer, speaks another version, carries a tag this build cannot
    /// read) is still a [`HostTerminal`] wherever the supervisor keeps
    /// terminals, and so answers every question the way an unavailable
    /// runtime does (the plan's D-16): unattributed evidence, an error from
    /// the probes, no anchor, no root, and every request refused as ended.
    /// Leaving such a session with no terminal at all would read as "its
    /// terminal is gone", which records the agent as exited.
    ///
    /// The emulator is a blank one at the default size; nothing ever feeds
    /// it, and nothing should read it, since the status says unavailable.
    /// Must be called within a tokio runtime (the handle carries a task's
    /// abort handle, here a task that has nothing to do).
    pub fn unavailable(
        socket: &Path,
        reason: Unavailability,
        peer: Option<HostProcess>,
    ) -> HostTerminal {
        Self::ended(socket, Liveness::Unavailable { reason, peer }, None, None)
    }

    /// Keep the same non-retryable reason and socket that Delete uses.
    /// Only an in-place Replace needs to distinguish this conflict from
    /// other failures to identify a terminal.
    pub(crate) fn duplicate_agents(
        socket: &Path,
        duplicate: &super::registry::DuplicateAgents,
    ) -> Self {
        Self::unavailable(
            socket,
            Unavailability::Unidentified(duplicate.to_string()),
            None,
        )
        .with_duplicate_agent_launch()
    }

    /// Set the evidence before sharing this placeholder with the session.
    fn with_duplicate_agent_launch(mut self) -> Self {
        Arc::get_mut(&mut self.inner)
            .expect("nothing else holds a new handle")
            .duplicate_agent_launch = true;
        self
    }

    /// This is evidence from discovery. Only a fresh scan can clear it.
    pub(crate) fn has_duplicate_agent_launch(&self) -> bool {
        self.inner.duplicate_agent_launch
    }

    /// A host a retry found gone, retaining what `old`, the handle the retry
    /// was for, knows of it: the process its runtime adopted and the child
    /// that runtime pinned. A missing socket alone does not prove that
    /// process ended: a tab's close must still confirm it before removing the
    /// tab's record. The child can outlive its host too, so Delete still
    /// takes it as a sweep root (R-KQHJK).
    /// This handle runs no terminal task and has no program screen.
    /// Like [`Self::unavailable`], it must be made within a tokio runtime.
    pub fn gone(socket: &Path, old: Option<&HostTerminal>) -> HostTerminal {
        Self::ended(
            socket,
            Liveness::Gone,
            old.and_then(HostTerminal::adopted_process),
            old.map(HostTerminal::status).as_ref(),
        )
    }

    /// A handle whose state is fixed at `liveness`, with no host and no
    /// runtime behind it: for unit tests of code that only reads a
    /// terminal's state (status, the listing, the observers), which would
    /// otherwise need a host to put a terminal in each state. It is a
    /// placeholder that has not caught up, so the sampler never reads it.
    /// Like [`Self::gone`], it must be made within a tokio runtime.
    #[cfg(test)]
    pub(crate) fn fixed_for_test(liveness: Liveness) -> HostTerminal {
        Self::ended(
            Path::new("/nonexistent/fixed-test-host"),
            liveness,
            None,
            None,
        )
    }

    /// [`Self::gone`] for a tab whose runtime adopted `adopted`, for tests of
    /// code that decides on that process alone.
    #[cfg(test)]
    pub(crate) fn gone_for_test(adopted: HostProcess) -> HostTerminal {
        Self::ended(
            Path::new("/nonexistent/fixed-test-host"),
            Liveness::Gone,
            Some(adopted),
            None,
        )
    }

    /// A runtime that adopted its host without learning its process, as on a
    /// platform that names no peer, and then lost it for `reason`. Unlike a
    /// startup placeholder it did hold the host, so nothing settles that host
    /// from its launch record.
    #[cfg(test)]
    pub(crate) fn unnamed_for_test(reason: Unavailability) -> HostTerminal {
        Self::unnamed_at_for_test(Path::new("/nonexistent/fixed-test-host"), reason)
    }

    /// Keep the socket reachable after the runtime ends so a test can
    /// detect an attempt to shut down a replacement there.
    #[cfg(test)]
    pub(crate) fn unnamed_at_for_test(socket: &Path, reason: Unavailability) -> HostTerminal {
        let mut host = Self::ended(
            socket,
            Liveness::Unavailable { reason, peer: None },
            None,
            None,
        );
        Arc::get_mut(&mut host.inner)
            .expect("nothing else holds a new handle")
            .placeholder = false;
        host
    }

    /// A retry failed without disproving the host process pinned by this
    /// handle. Keep that identity through every failed retry: a later
    /// missing socket still cannot prove the original process ended.
    /// `peer` describes this failure's evidence; it does not replace the
    /// separate identity that cleanup must confirm gone.
    /// Delete also retains the child's pinned identity, revalidated against the process table.
    pub(crate) fn unavailable_again(
        &self,
        reason: Unavailability,
        peer: Option<HostProcess>,
    ) -> HostTerminal {
        let mut host = Self::ended(
            self.socket(),
            Liveness::Unavailable { reason, peer },
            self.adopted_process(),
            Some(&self.status()),
        );
        if self.adopted_process().is_some() {
            // The pin still refers to the original adoption, even on
            // the second failed retry when tag() already returns None.
            Arc::get_mut(&mut host.inner)
                .expect("nothing else holds a new handle")
                .tag = self.inner.tag.clone();
        }
        // A refused Delete can discover another agent at this socket
        // and change the reason. It learned nothing about the second
        // terminal, so Replace must still refuse.
        if self.has_duplicate_agent_launch() {
            host.with_duplicate_agent_launch()
        } else {
            host
        }
    }

    /// A handle with final liveness and closed request channels. Used when
    /// no runtime can drive the host; the blank emulator keeps the handle's
    /// representation uniform, but is never a recovered program screen.
    fn ended(
        socket: &Path,
        liveness: Liveness,
        adopted: Option<HostProcess>,
        previous: Option<&HostStatus>,
    ) -> HostTerminal {
        let size = farhelm_terminal_emulator::Size {
            columns: 80,
            lines: 24,
        };
        let emulator = Emulator::new(size, 0);
        let modes = emulator.modes();
        let (notices, _) = broadcast::channel(1);
        let (_, status) = watch::channel(HostStatus {
            liveness,
            child_pid: previous.map_or(0, |status| status.child_pid),
            child_start: previous.and_then(|status| status.child_start),
            position: Position::default(),
            revision: 0,
            primary_write_generation: 0,
            caught_up: false,
            checkpoint: None,
            history_trimmed: false,
            modes,
            size: size_of(&emulator),
        });
        // Every channel's other end is dropped here, which is how a handle
        // learns that its runtime has ended.
        let (input, _) = mpsc::channel(1);
        let (control, _) = mpsc::channel(1);
        let (size_tx, _) = watch::channel(None);
        HostTerminal {
            inner: Arc::new(Inner {
                socket: socket.to_path_buf(),
                emulator: Arc::new(StdMutex::new(Held::new(emulator))),
                notices: notices.downgrade(),
                returned: Arc::new(tokio::sync::Notify::new()),
                status,
                checkpoints: CheckpointPolicy::default(),
                input,
                control,
                size: size_tx,
                epoch: Arc::new(AtomicU64::new(0)),
                reconnected: Arc::new(AtomicU64::new(0)),
                scrollback_lines: 0,
                paste_budget: Arc::new(tokio::sync::Semaphore::new(MAX_PASTE)),
                encodes: Encodes::new(),
                task: tokio::spawn(async {}).abort_handle(),
                adopted,
                adopted_size: None,
                placeholder: true,
                duplicate_agent_launch: false,
                tag: None,
            }),
        }
    }

    /// How many times this runtime's connection to its host ended and it
    /// connected again and resumed reading on the new connection: 0 for a
    /// runtime that has kept the connection its adoption made. Counted only
    /// once the new connection is established, so when it moves, the
    /// runtime holds its host again (every connection takes the host over,
    /// so whoever held it before has been cut off). A count that moves while
    /// nothing else should touch the host shows that something did (a scan
    /// that should have skipped it, say). An attempt that fails is not
    /// counted. Diagnostic, and what tests of that read.
    pub fn reconnects(&self) -> u64 {
        self.inner.reconnected.load(Ordering::SeqCst)
    }

    /// Whether this handle stands in for a host no runtime drives, made by
    /// [`Self::unavailable`], [`Self::unavailable_again`] or [`Self::gone`],
    /// rather than an adopted runtime.
    /// This describes how the handle was made, not whether re-adoption
    /// retries it: a runtime that ran may also become unavailable for a
    /// reason that passes ([`Liveness::may_readopt`]).
    ///
    /// Ask this when what matters is whether a live task drives the host.
    /// Code that settles or ends the host asks
    /// [`Self::is_startup_placeholder`] instead.
    pub fn is_placeholder(&self) -> bool {
        self.inner.placeholder
    }

    /// Whether this handle stands in for a host this supervisor has no
    /// adopted process for ([`Self::adopted_process`]): the usual case is a
    /// host a restarted supervisor never managed to adopt.
    ///
    /// This is what decides how the host is ended. A startup placeholder
    /// leaves only the socket to go by, so whoever ends it must first settle
    /// what serves that socket. A placeholder left by a failed re-adoption is
    /// not one: it still knows the process its runtime adopted, and that
    /// process alone is ended, because whatever serves the socket by now may
    /// be a different host (R-FYA95).
    pub fn is_startup_placeholder(&self) -> bool {
        self.inner.placeholder && self.inner.adopted.is_none()
    }

    /// The host's client tag (what the host is for: a session's agent at a
    /// launch generation, or a tab), as read at adoption; `None` for a
    /// placeholder and for a tag this build cannot read.
    pub fn tag(&self) -> Option<&HostTag> {
        if self.is_placeholder() {
            return None;
        }
        self.inner.tag.as_ref()
    }

    /// Which launch the adopted agent belonged to, even after a failed
    /// retry retained only its process identity (R-MARCS). Replace uses
    /// this to reject conflicting records. It says nothing about what
    /// process would answer a new connection to the socket.
    pub(crate) fn adopted_agent_generation(&self) -> Option<i64> {
        match self.inner.tag.as_ref()?.role {
            super::HostRole::Agent { generation, .. } => Some(generation),
            super::HostRole::Tab { .. } => None,
        }
    }

    /// The host's socket, which names the host.
    pub fn socket(&self) -> &Path {
        &self.inner.socket
    }

    /// The terminal's state now.
    pub fn status(&self) -> HostStatus {
        self.inner.status.borrow().clone()
    }

    /// The processed output a stop should checkpoint, or `None` when the
    /// tail is below this runtime's stop threshold and it may close now.
    ///
    /// This is an admission decision, not a promise to encode: an automatic
    /// checkpoint can finish while the stop waits for a slot, so the runtime
    /// applies the same policy again when it takes up the request. Output
    /// journaled by the host but not processed here is in neither the tail
    /// nor any checkpoint the stop could take.
    pub(crate) fn exit_checkpoint_tail(&self) -> Option<u64> {
        let status = self.inner.status.borrow();
        self.inner
            .checkpoints
            .exit_tail(status.position, status.checkpoint)
    }

    /// The terminal's state, to wait on for changes.
    pub fn subscribe(&self) -> watch::Receiver<HostStatus> {
        self.inner.status.clone()
    }

    /// The program's liveness now.
    pub fn liveness(&self) -> Liveness {
        self.inner.status.borrow().liveness.clone()
    }

    /// Read the emulator: for what the accessors below do not cover (the
    /// grid and its history, a Restart seed). Waits, without blocking, while
    /// the emulator is away being encoded (seconds at full scrollback); the
    /// accessors below never wait. Fails only when the encode's task was
    /// lost with the emulator ([`Unavailability::EmulatorLost`]), which
    /// ends the runtime. `read` runs under the emulator's lock, which the
    /// task needs to feed output, so it must be quick.
    pub async fn read<R>(
        &self,
        read: impl FnOnce(&EmulatorRef<'_>) -> R,
    ) -> Result<R, EmulatorLost> {
        let mut read = Some(read);
        loop {
            // Registered before the slot is looked at, so that a return in
            // between is not missed.
            let returned = self.inner.returned.notified();
            tokio::pin!(returned);
            returned.as_mut().enable();
            {
                let held = self
                    .inner
                    .emulator
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                match &held.slot {
                    Slot::Live(emulator) => {
                        let read = read.take().expect("read once");
                        return Ok(read(&EmulatorRef {
                            emulator,
                            held: &held,
                        }));
                    }
                    Slot::Lost(_) => return Err(EmulatorLost),
                    Slot::Encoding(_) => {}
                }
            }
            returned.await;
        }
    }

    /// Read the emulator if it is home, without waiting: `None` while it
    /// is away being encoded, or lost ([`Unavailability::EmulatorLost`],
    /// which the status says).
    ///
    /// The emulator's return changes the status ([`Self::subscribe`]), so a
    /// reader that got `None` tries again then. It must mark the status
    /// seen (`borrow_and_update`) before calling `try_read`, not after a
    /// `None`: marking it after can swallow the change the return made,
    /// and a quiet terminal makes no other. Like [`Self::read`], it runs
    /// under the emulator's lock and must be quick.
    pub fn try_read<R>(&self, read: impl FnOnce(&EmulatorRef<'_>) -> R) -> Option<R> {
        let held = self
            .inner
            .emulator
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match &held.slot {
            Slot::Live(emulator) => Some(read(&EmulatorRef {
                emulator,
                held: &held,
            })),
            Slot::Encoding(_) | Slot::Lost(_) => None,
        }
    }

    /// Subscribe to the terminal's notices from now on (writes to the
    /// clipboard, from live output only); see [`NoticeSubscription`].
    pub fn subscribe_notices(&self) -> NoticeSubscription {
        let receiver = match self.inner.notices.upgrade() {
            Some(sender) => sender.subscribe(),
            // The runtime has ended: a channel already closed, so that the
            // subscription reads `None` at once.
            None => broadcast::channel(1).1,
        };
        NoticeSubscription {
            receiver,
            socket: self.inner.socket.clone(),
        }
    }

    /// The configured allowance in ordinary lines. Reflow can produce many more display rows.
    pub fn scrollback_lines(&self) -> usize {
        self.inner.scrollback_lines
    }

    /// The last `max_bytes` of the visible screen in Farhelm's screen-text
    /// format (`Emulator::screen_tail`): what status detection reads. A
    /// published view and the emulator itself give the same tail, since both
    /// are cut by `trim_screen_tail`.
    pub fn screen_tail(&self, max_bytes: usize) -> String {
        self.view(
            |view| {
                farhelm_terminal_emulator::trim_screen_tail(&view.screen_text, max_bytes).to_owned()
            },
            |emulator| emulator.screen_tail(max_bytes),
        )
    }

    /// The title the program last set.
    pub fn title(&self) -> String {
        self.view(
            |view| view.title.clone(),
            |emulator| emulator.title().to_owned(),
        )
    }

    /// The program's terminal modes now: what input encoding and prompt
    /// delivery need (bracketed paste, mouse, cursor keys).
    pub fn modes(&self) -> Modes {
        self.view(|view| view.modes, Emulator::modes)
    }

    /// The emulator's current size. This can lag a resize request or stay
    /// at the size of an exited program's alternate screen.
    pub fn size(&self) -> Size {
        self.sampled_size().0
    }

    /// The size already in force when this runtime adopted the host.
    /// Unlike the emulator's size this is available before replay has
    /// caught up, and later resizes cannot change it (R-ZF624).
    pub(crate) fn adopted_size(&self) -> Option<Size> {
        self.inner.adopted_size
    }

    /// Read the size, the latest completed request and the count of
    /// actual size changes together (R-ZF624). Returning to the original
    /// width can complete a request with two reflows or none.
    pub(crate) fn sampled_size(&self) -> (Size, u64, u64) {
        let held = self
            .inner
            .emulator
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        (held.modes_and_size().1, held.completed_resize, held.resizes)
    }

    /// Read the emulator's state with `live`, or, while the emulator is
    /// away being encoded, the view left in its place with `away`. The lock
    /// is held only for that read, never across an encode.
    fn view<R>(&self, away: impl FnOnce(&View) -> R, live: impl FnOnce(&Emulator) -> R) -> R {
        let held = self
            .inner
            .emulator
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match &held.slot {
            Slot::Live(emulator) => live(emulator),
            Slot::Encoding(view) | Slot::Lost(view) => away(view),
        }
    }

    /// Queue `data` (1 to `MAX_INPUT` bytes) as one `Input` to the program,
    /// in order with earlier input and the terminal's own answers.
    ///
    /// Waits while the task's queue is full, which it is while the program
    /// does not read its terminal; the wait is what holds a paste back.
    /// Dropped while waiting, it sent nothing. Once it returns, the input is
    /// the task's: the receipt says what became of it, and dropping the
    /// receipt does not take it back.
    ///
    /// The input carries the epoch of the moment this is called (module
    /// docs, "Input"): for one-shot input. Inputs that belong together go
    /// through an [`InputSequence`] instead, and a paste through
    /// [`InputSequence::send_paste`].
    pub async fn send_input(&self, data: &[u8]) -> Result<InputReceipt, InputRefused> {
        if data.is_empty() || data.len() > MAX_INPUT {
            return Err(InputRefused::Invalid);
        }
        let epoch = self.inner.epoch.load(Ordering::SeqCst);
        self.queue_input(data.to_vec(), epoch, None).await
    }

    /// A sequence of inputs that belong together, such as a viewer's keys
    /// and pastes: once any input is lost with a connection, none of its
    /// parts asked for afterwards is written (module docs, "Input").
    pub fn input_sequence(&self) -> InputSequence {
        InputSequence {
            inner: Arc::downgrade(&self.inner),
            epoch: self.inner.epoch.load(Ordering::SeqCst),
        }
    }

    /// Queue `data` (its length checked by the caller) stamped with
    /// `epoch`, as one request with a receipt for each `MAX_INPUT` bytes.
    async fn queue_input(
        &self,
        data: Vec<u8>,
        epoch: u64,
        paste: Option<PasteRequest>,
    ) -> Result<InputReceipt, InputRefused> {
        let (fates, receipts) = data.chunks(MAX_INPUT).map(|_| oneshot::channel()).unzip();
        let request = InputRequest {
            data,
            fates,
            epoch,
            paste,
        };
        self.inner
            .input
            .send(request)
            .await
            .map_err(|_| InputRefused::Ended)?;
        Ok(InputReceipt(receipts))
    }

    /// Ask for the terminal to be `size`. Returns at once. The emulator takes
    /// the size on the host's resize record unless it still shows an
    /// exited program's alternate screen (R-7BF1B).
    /// Asking again before it has been sent replaces the earlier size.
    /// The returned number orders requests on this handle, including
    /// those coalesced away. It never goes to the host.
    pub fn resize(&self, size: Size) -> Result<u64, ResizeRefused> {
        if !size.is_valid() {
            return Err(ResizeRefused::Invalid);
        }
        // The runtime holds the only receiver; it is gone once it ended.
        if self.inner.size.is_closed() {
            return Err(ResizeRefused::Ended);
        }
        let mut id = 0;
        self.inner.size.send_modify(|latest| {
            id = latest.map_or(1, |request| request.id + 1);
            *latest = Some(ResizeRequest { size, id });
        });
        Ok(id)
    }

    /// End the host through its protocol (`Shutdown`, which closes the pty,
    /// giving the child its hangup) and confirm that it ended.
    ///
    /// The task takes the request up once it is done with what it is doing:
    /// a request to the host in progress (bounded by the reply deadline) or
    /// a reconnect (up to [`RECONNECT_LIMIT`] connects). From then on it
    /// takes the protocol's shutdown (the connection's shutdown deadline);
    /// when the connection turns out to have ended before the host answered
    /// (noticed or not), one connect and a second shutdown on it, so that a
    /// healthy host is not reported unconfirmed for want of a connection;
    /// and the wait for the host's process to go (the shutdown deadline
    /// again).
    ///
    /// Input not yet sent is not sent; input in flight is unknown. The
    /// runtime ends either way, [`Liveness::Gone`] when the host was
    /// confirmed ended and unavailable when it was not. A runtime that had
    /// already ended answers with its final liveness instead, whose peer
    /// (for an unavailable host) is what may still end the host.
    pub async fn shutdown(&self) -> Result<ShutdownReport, Liveness> {
        let (reply, report) = oneshot::channel();
        if self
            .inner
            .control
            .send(Control::Shutdown(reply))
            .await
            .is_err()
        {
            return Err(self.liveness());
        }
        report.await.map_err(|_| self.liveness())
    }

    /// Stop this runtime now, wherever it is waiting, and leave the host as
    /// it is: the connection closes and nothing more is sent, read or
    /// announced. The host keeps running (ending it is the caller's next
    /// step), and every clone of this handle keeps reading the last status
    /// the runtime published. An emulator away in an encode (a checkpoint's
    /// or a Restart seed's) when the runtime stops is never brought home:
    /// the encode gives up at its cancel and its result is dropped, so a
    /// [`Self::read`] then waits for good and [`Self::try_read`] finds it
    /// away, while the views keep answering from what it left behind. A
    /// runtime is stopped only where its host is given up: by a stopping
    /// supervisor, or by a caller ending or dropping the host (a create's,
    /// a Restart's or a reload's cleanup, the end of a superseded host), so
    /// nothing reads it afterwards in practice.
    ///
    /// For a caller that must end the host some other way after
    /// [`Self::shutdown`] did not confirm it within the caller's bound (a
    /// runtime waiting on a snapshot encode does not take up a shutdown
    /// until the encode is done): without this, a runtime still holding a
    /// request would reconnect and take the host back from the caller's own
    /// connection mid-shutdown. Input in flight is lost unreported, as with
    /// any ended connection. Also for a supervisor's orderly stop, which
    /// closes every host connection once its checkpoints are done.
    ///
    /// Any snapshot encode the runtime started is cancelled too: it gives up
    /// between rows, keeps nothing, and the host keeps its previous snapshot
    /// ([`Self::encodes_ended`] waits for that).
    pub fn abort(&self) {
        self.inner
            .encodes
            .cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.inner.task.abort();
    }

    /// A Restart seed of the terminal: its emulator's history above a blank
    /// screen in default modes, at most `max_bytes`
    /// (`farhelm_terminal_emulator::Emulator::history_seed`), or `None`.
    ///
    /// The runtime's task takes the request up between its other work (as
    /// a checkpoint), after any checkpoint it was encoding, and encodes on
    /// the blocking pool, never on the caller's worker or under the
    /// emulator's lock (which [`Self::read`] holds only for quick reads): the
    /// emulator leaves its slot for the encode, the views answer from what
    /// it left behind, a `read` waits for it, and the task processes no
    /// output until the seed is done and the emulator is back. The task, not
    /// the caller, owns the encode, so a caller that stops waiting leaves the
    /// emulator to come back as usual. The encode is counted with the
    /// checkpoints' and gives up when they are cancelled ([`Self::abort`],
    /// which an orderly stop calls on every runtime in the session map).
    ///
    /// `None` when there is no seed to give: the runtime has ended (a host
    /// that is gone; nothing encodes from the handle), or ends before it
    /// answers (an abort), the encode was cancelled, the encoder panicked
    /// (the emulator is kept), or the emulator was lost. Callers tell a
    /// stopping supervisor from the rest themselves.
    pub async fn history_seed(&self, max_bytes: usize) -> Option<Snapshot> {
        let (reply, mut answer) = oneshot::channel();
        self.inner
            .control
            .send(Control::Seed { max_bytes, reply })
            .await
            .ok()?;
        tokio::select! {
            biased;
            result = &mut answer => result.ok().flatten(),
            // An abort drops the receiver without draining it. A request
            // sent by an outstanding permit can still hold its reply.
            // A completed reply takes precedence even if it arrived between
            // the two polls. The runtime sends its last reply before closing.
            () = self.inner.control.closed() => answer.try_recv().ok().flatten(),
        }
    }

    /// The host process this runtime adopted, pinned to its start identity
    /// from the adoption's connection (its peer credentials), or `None`
    /// where the platform named no peer.
    ///
    /// Fixed for the handle's whole life, whatever the runtime's liveness
    /// says since and whether or not its task still runs: it is what ends
    /// the host when the protocol cannot (the verified signal, which checks
    /// the identity and the command line again), and it never becomes a
    /// process that later answered at the host's socket, which a new
    /// connection could reach instead (`Unavailability::Replaced`).
    /// A [`Self::gone`] handle made after a retry keeps this value from the
    /// old runtime, so cleanup still confirms that original process ended.
    pub fn adopted_process(&self) -> Option<HostProcess> {
        self.inner.adopted
    }

    /// Wait until none of this runtime's snapshot encodes runs on the
    /// blocking pool any more.
    ///
    /// After [`Self::abort`], which cancels them, that is within about a
    /// millisecond of the cancel (the encoder looks at it between rows),
    /// and it is what lets a stopping supervisor's runtime drop without
    /// waiting for an encode: the runtime's task is gone at once, but the
    /// encode it started is not. Without an abort it waits for the encodes
    /// to finish on their own. The caller bounds the wait.
    pub async fn encodes_ended(&self) {
        let mut running = self.inner.encodes.running.subscribe();
        // The sender lives in `Inner`, so the channel never closes here.
        let _ = running.wait_for(|running| *running == 0).await;
    }

    /// Snapshot the terminal for its host now, for an orderly stop, and
    /// wait for the host's answer, all by `deadline`.
    ///
    /// A tail below the policy's stop threshold is left for recovery to
    /// replay, without an encode. Otherwise it takes the snapshot where the
    /// terminal is if the emulator is clean there; when it is not, the host
    /// keeps its last accepted snapshot and tail ([`CheckpointOutcome`]).
    /// It never waits for a clean boundary: a program can stay mid-sequence
    /// for good. The task takes the request up once it is done with what it
    /// is doing (an automatic checkpoint's encode included: the deadline
    /// bounds the wait for it, too); whatever is left of the deadline then
    /// bounds the encode
    /// (which runs on the blocking pool, so even a current-thread runtime
    /// keeps the deadline) and the host's answer. An encode the deadline
    /// cuts short is finished anyway and sent as an ordinary checkpoint. A
    /// runtime that has ended answers with its final liveness.
    pub async fn checkpoint_now(
        &self,
        deadline: tokio::time::Instant,
    ) -> Result<CheckpointOutcome, Liveness> {
        let (reply, outcome) = oneshot::channel();
        let asked = tokio::time::timeout_at(deadline, async {
            self.inner
                .control
                .send(Control::Checkpoint { deadline, reply })
                .await
                .map_err(|_| ())?;
            outcome.await.map_err(|_| ())
        })
        .await;
        match asked {
            Ok(Ok(outcome)) => Ok(outcome),
            Ok(Err(())) => Err(self.liveness()),
            Err(_) => Ok(CheckpointOutcome::Kept(NotTaken::TimedOut)),
        }
    }

    // ---- Adapters, from the state now (see `HostStatus`) ----

    /// See [`HostStatus::child_root`].
    pub fn child_root(&self) -> Option<ProcessRoot> {
        self.inner.status.borrow().child_root()
    }

    /// See [`HostStatus::live_root`].
    pub fn live_root(&self) -> anyhow::Result<Option<ProcessRoot>> {
        self.inner.status.borrow().live_root()
    }

    /// See [`HostStatus::probe`].
    pub fn probe(&self) -> anyhow::Result<TerminalProbe> {
        self.inner.status.borrow().probe()
    }

    /// See [`HostStatus::evidence`].
    pub fn evidence(&self) -> HostEvidence {
        self.inner.status.borrow().evidence()
    }

    /// See [`HostStatus::exit_code`].
    pub fn exit_code(&self) -> Option<i32> {
        self.inner.status.borrow().exit_code()
    }

    /// See `HostStatus::anchor`.
    pub(crate) fn anchor(&self) -> Option<TerminalAnchor> {
        self.inner.status.borrow().anchor()
    }
}

/// The supervisor's readings of a terminal that the lifecycle verbs, the
/// session row and the wire share, beside the runtime's own answers.
impl HostTerminal {
    /// The `(pid, start time)` root a kill or process-tree sweep starts
    /// from, for the running child `pid` [`Self::probe`] just reported
    /// ([`TerminalProbe::Running`]): `None` once that child is dead or gone,
    /// an error when the process table cannot be read (an unexamined root is unconfirmed,
    /// never gone, so the callers refuse rather than sweep without it).
    ///
    /// Stop, Restart and Delete each read it right after their probe, at
    /// the same liveness boundary, so that the durable writes and sweeps
    /// that follow act on the process the probe authorized and never on one
    /// that took its pid since. The child was pinned to its start identity
    /// when the runtime adopted the host, so the root is that pinned
    /// identity, checked against the process table again
    /// ([`HostStatus::live_root`]) rather than read afresh
    /// from a bare pid.
    pub(crate) fn sweep_root(&self, pid: u32) -> anyhow::Result<Option<(u32, u64)>> {
        // The probe and the root both come from the pinned child, so a
        // different pid means the terminal's state is not what the probe
        // saw; that is unexamined, never "no root".
        match self.live_root()? {
            Some(root) if root.pid == pid => Ok(Some((root.pid, root.start))),
            Some(root) => Err(anyhow::anyhow!(
                "the terminal host's child is {} where its probe saw {pid}; refusing to sweep \
                 without a root",
                root.pid
            )),
            None => Ok(None),
        }
    }

    /// The `(pid, start time)` root for the leftover reap Stop and Restart
    /// run when [`Self::probe`] found no live agent: the host's child as the
    /// runtime pinned it at adoption, if that very process still runs,
    /// whatever the host now says ([`HostStatus::pinned_child_root`], the
    /// root Delete sweeps from too).
    ///
    /// This is the case of a terminal host killed outright (SIGKILL) whose
    /// child ignored the hangup: the probe reads the host as gone, yet the
    /// child runs on, reparented, and on a launch with no confirmed scope
    /// and no marker the sweep can see nothing else would find it. R-SB991
    /// and R-M5PQW treat such a survivor as a leftover process
    /// that Stop, Restart and Delete reap, and deliberately no more: status
    /// still reads the agent as ended, and nothing watches for survivors
    /// between those operations. `None` when there is no such process (none
    /// pinned, reaped, or no longer the same process); an error when the
    /// process table cannot be read, since a root must be certain and the
    /// callers refuse rather than report a sweep that could not see it.
    pub(crate) fn leftover_child_root(&self) -> anyhow::Result<Option<(u32, u64)>> {
        self.status()
            .pinned_child_root()
            .map(|root| root.map(|root| (root.pid, root.start)))
            .map_err(|why| {
                anyhow::anyhow!(
                    "could not read whether the terminal host's child outlived its host ({why})"
                )
            })
    }

    /// For a terminal whose process its probe reported dead, wait up to
    /// `bound` for the terminal to hold everything the process left (its
    /// final output and its exit status), and say whether it does.
    ///
    /// The probe says dead as soon as the child is reaped, which can be
    /// before the host's exit record, sent after the child's drained
    /// output, has been processed; only the record makes the screen final
    /// and gives the exit code ([`HostStatus::evidence`]). A
    /// caller that makes a durable classification from the dead terminal (a
    /// launch that never started, quoted from the screen) needs this to be
    /// true first: a durable error is never revised, so one made from a
    /// partial screen and a missing code would stay wrong. `false` for a
    /// host whose record does not come in time, or that cannot be read.
    pub(crate) async fn holds_final_state(&self, bound: Duration) -> bool {
        let settled =
            |host: &HostTerminal| matches!(host.evidence(), HostEvidence::Owned { dead: true, .. });
        let mut status = self.subscribe();
        tokio::time::timeout(bound, async {
            while !settled(self) {
                if status.changed().await.is_err() {
                    return settled(self);
                }
            }
            true
        })
        .await
        .unwrap_or(false)
    }

    /// The value this terminal contributes to the session row's terminal
    /// address ([`crate::store::StoredSession::terminal_address`]), which
    /// outcome transitions carry so a launch's provenance survives the
    /// physical terminal's disappearance: the host's socket name (the file
    /// name inside the state directory's socket directory, never a path).
    ///
    /// The string is only meaningful beside the row's
    /// [`crate::store::StoredSession::terminal_kind`]: an agent host row
    /// holds an agent host's socket name there, in another directory.
    ///
    /// Socket names are short base32 names this supervisor mints
    /// (`crate::hosts::names`), always valid UTF-8 and never empty, so the
    /// empty fallback below is unreachable; an empty address would read as a
    /// launch never confirmed, which is the conservative misreading.
    pub(crate) fn recorded_address(&self) -> &str {
        self.socket()
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or_default()
    }
}

/// A host's size in the emulator's terms.
fn emulator_size(size: Size) -> farhelm_terminal_emulator::Size {
    farhelm_terminal_emulator::Size {
        columns: size.cols,
        lines: size.rows,
    }
}

/// What reading the host's child found ([`pin_child`]). Also how Delete
/// pins the child of a host its launch record names and no runtime adopted
/// (`service::session_hosts`), and how a direct agent's runtime, Delete and
/// Restart pin an agent host's child.
pub(crate) enum Child {
    /// It runs, pinned.
    Running(ProcessRoot),
    /// The host reaped it. How it ended is the exit record's to say, after
    /// the output it left.
    Reaped,
    /// The host says it runs, and its process could not be read.
    Unpinned,
}

/// A connection to a host whose `Info` reports the host's one child: its
/// pid, and whether the host has reaped it. Both kinds of host do, with the
/// same meaning (`crates/agent-host/CONTRACT.md`, R-6Z86Z and R-BEYC2: a
/// sample of the moment the host acted on the request, the pid still the
/// child's while the host has not reaped it), so [`pin_child`] pins a
/// terminal host's child and a directly integrated agent's agent host's
/// child the same way.
pub(crate) trait ReportsChild {
    /// The host's `Info` reply.
    type Info: Send;

    /// Ask the host for its `Info` and wait for the reply.
    fn ask_info(&mut self) -> impl Future<Output = Result<Self::Info, ClientError>> + Send;

    /// The child's pid as `info` reports it, and whether the host had
    /// reaped it then.
    fn child_of(info: &Self::Info) -> (u32, bool);
}

impl ReportsChild for HostConnection {
    type Info = Info;

    fn ask_info(&mut self) -> impl Future<Output = Result<Info, ClientError>> + Send {
        self.info()
    }

    fn child_of(info: &Info) -> (u32, bool) {
        (info.child_pid, info.child_exit.is_some())
    }
}

/// Find the host's child and pin it: `Info`, the child's identity, `Info`
/// again. An identity read between two answers that both say the child runs
/// is the child's own, since its pid cannot be reused until the host reaps
/// it. Returns the last `Info` read.
///
/// A terminal host's adoption and Delete's settled terminal hosts pin this
/// way, and so do a direct agent's runtime at each adoption of its agent
/// host and Delete and Restart for the recorded agent hosts they hold a
/// connection to (R-KQHJK, R-QNMRT): one rule for when a child's identity
/// may be trusted, whichever host reports it.
pub(crate) async fn pin_child<C: ReportsChild>(
    conn: &mut C,
) -> Result<(Child, C::Info), ClientError> {
    let mut info = conn.ask_info().await?;
    for _ in 0..PIN_ATTEMPTS {
        let (child_pid, reaped) = C::child_of(&info);
        if reaped {
            return Ok((Child::Reaped, info));
        }
        // A pid of 0 or 1 is never a child to pin: signalling either would
        // reach a process group or init.
        let identity = (child_pid > 1)
            .then(|| ProcessIdentity::read(child_pid))
            .flatten();
        let after = conn.ask_info().await?;
        match (identity, C::child_of(&after).1) {
            (_, true) => return Ok((Child::Reaped, after)),
            (Some(identity), false) => {
                let root = ProcessRoot {
                    pid: identity.pid,
                    start: identity.start,
                };
                return Ok((Child::Running(root), after));
            }
            (None, false) => {
                info = after;
                tokio::time::sleep(PIN_RETRY).await;
            }
        }
    }
    Ok((Child::Unpinned, info))
}

// ---- The runtime task ------------------------------------------------------------

/// The replay policy (module docs, "Adoption"; decided during the terminal
/// host's design on 2026-11-02): everything before `end` is replay, until
/// it has all been processed; of it, the output below `seen_end` (the
/// host's `delivered_end`) was seen by an earlier supervisor, and the rest
/// was not.
#[derive(Debug, Clone, Copy)]
struct Replay {
    seen_end: u64,
    end: Position,
    finished: bool,
    /// Whether the replay has crossed `seen_end`, drawing any update open
    /// there with seen effects (module docs, "Adoption").
    crossed: bool,
}

impl Replay {
    /// No replay: everything is live.
    fn finished() -> Self {
        Self {
            seen_end: 0,
            end: Position::default(),
            finished: true,
            crossed: true,
        }
    }

    /// Everything before `end` is replay, seen below `seen_end`.
    fn until(seen_end: u64, end: Position) -> Self {
        let seen_end = seen_end.min(end.offset);
        Self {
            seen_end,
            end,
            finished: end == Position::default(),
            crossed: seen_end == 0,
        }
    }

    /// The mode for feeding output bytes at `offset`.
    fn bytes_mode(&self, offset: u64) -> FeedMode {
        if self.finished {
            FeedMode::Live
        } else if offset < self.seen_end {
            FeedMode::ReplaySeen
        } else {
            FeedMode::ReplayUnseen
        }
    }

    /// The mode for something that may draw an open update (a resize, its
    /// deadline, a gap, the child's exit, the replay's end) with the
    /// position at `offset`: the mode of the bytes the update can hold.
    /// Up to `seen_end` those are seen; past it they are unseen, since the
    /// replay drew any update open at `seen_end` there.
    fn flush_mode(&self, offset: u64) -> FeedMode {
        if self.finished {
            FeedMode::Live
        } else if offset <= self.seen_end {
            FeedMode::ReplaySeen
        } else {
            FeedMode::ReplayUnseen
        }
    }
}

/// Whether `a` lies at or after `b` in the journal (both of its counts).
fn reached(a: Position, b: Position) -> bool {
    a.offset >= b.offset && a.resizes >= b.resizes
}

/// Whether `a` lies strictly after `b`: later output, or as much output and
/// more resizes.
fn after(a: Position, b: Position) -> bool {
    a.offset > b.offset || (a.offset == b.offset && a.resizes > b.resizes)
}

/// Collects what feeding output made the emulator do, as its feed mode
/// allowed: the answers, one entry per answer, and the notices.
#[derive(Default)]
struct FedEffects {
    answers: Vec<Vec<u8>>,
    notices: Vec<Notice>,
}

impl Effects for FedEffects {
    fn reply(&mut self, bytes: &[u8]) {
        self.answers.push(bytes.to_vec());
    }

    fn notice(&mut self, notice: Notice) {
        self.notices.push(notice);
    }
}

/// Input waiting for room in the window: a caller's, the terminal's own
/// answers, or a closing marker owed for a paste cut short.
struct Outgoing {
    data: Vec<u8>,
    from: Source,
    /// Where it stands in a bracketed paste.
    place: PastePlace,
    /// For a paste's last piece, the paste's share of the paste budget
    /// (`PasteRequest`), given back when the piece leaves the queue.
    _budget: Option<PasteRequest>,
}

/// Whose an `Outgoing` is, which decides what a loss does with it.
enum Source {
    /// A caller's, with its receipt: a loss drops it (`drop_caller_input`).
    /// Every piece of a paste is one, so a loss never keeps a piece of a
    /// paste.
    Caller(oneshot::Sender<InputFate>),
    /// The terminal's answers to the program's queries, packed together
    /// and counted in `Runtime::pending_answer_bytes`: a loss keeps them.
    Answer,
    /// The closing marker owed for a paste cut short (module docs, "A paste
    /// goes in whole"): a loss keeps it, and nothing is packed into it.
    Recovery,
}

impl Outgoing {
    /// The caller's receipt, if it is a caller's.
    fn into_fate(self) -> Option<oneshot::Sender<InputFate>> {
        match self.from {
            Source::Caller(fate) => Some(fate),
            Source::Answer | Source::Recovery => None,
        }
    }
}

/// Input sent and not yet acknowledged.
struct InFlight {
    ticket: InputTicket,
    fate: Option<oneshot::Sender<InputFate>>,
    place: PastePlace,
}

/// Where an `Input` stands in a bracketed paste, for the task's count of
/// the pastes begun and not closed on the connection
/// (`Runtime::open_pastes`). Both false for anything else, an unbracketed
/// paste's pieces included: one cut short leaves no mode to close. An owed
/// closing marker has both: it is begun and closed by itself.
#[derive(Debug, Clone, Copy, Default)]
struct PastePlace {
    /// Sending it begins a paste.
    opens: bool,
    /// Its acknowledgement closes one.
    closes: bool,
}

/// Resolve a receipt, if there is one.
fn resolve(fate: Option<oneshot::Sender<InputFate>>, outcome: InputFate) {
    if let Some(fate) = fate {
        // A receipt nobody waits for is fine to drop.
        let _ = fate.send(outcome);
    }
}

/// What one turn of the task's loop ended with.
enum Turn {
    Continue,
    /// Every handle is gone: stop, leaving the host running.
    Stop,
    Shutdown(oneshot::Sender<ShutdownReport>),
    /// The host cannot be used any more.
    Unavailable(Unavailability),
}

/// What the task woke for.
enum Wake {
    Event(Result<HostEvent, ClientError>),
    Input(Option<InputRequest>),
    Size(bool),
    Control(Option<Control>),
    SyncDue,
}

/// The task's state: everything but the connection, which [`Runtime::run`]
/// owns so that a shutdown can consume it.
struct Runtime {
    socket: PathBuf,
    deadlines: ClientDeadlines,
    clock: Clock,
    notifier: Option<LivenessNotifier>,
    scrollback_lines: usize,
    emulator: Arc<StdMutex<Held>>,
    /// Woken when the emulator comes back from an encode (`Inner::returned`).
    returned: Arc<tokio::sync::Notify>,
    /// See `Inner::encodes`.
    encodes: Arc<Encodes>,
    status: watch::Sender<HostStatus>,
    input_rx: mpsc::Receiver<InputRequest>,
    control_rx: mpsc::Receiver<Control>,
    size_rx: watch::Receiver<Option<ResizeRequest>>,
    /// Whether the size channel still has a sender.
    size_open: bool,
    /// A size asked for and not yet sent on the current connection.
    size_wanted: Option<ResizeRequest>,
    /// The latest size asked for, sent or not: what a new connection
    /// checks the host's size against.
    size_requested: Option<ResizeRequest>,
    /// The host's process, from the latest connection.
    peer: Option<HostProcess>,
    /// The tab we adopted. Either connection can lack a peer identity,
    /// so a new connection must still identify this tab (R-W9XEF).
    tab_tag: Option<HostTag>,
    /// The position processed (also in the status, for readers).
    position: Position,
    /// Whether the emulator holds the host's state yet: false until the
    /// first record of the first stream, so that an initial snapshot record
    /// at (0, 0) is restored rather than taken for one already held.
    have_state: bool,
    replay: Replay,
    adopted_end: Position,
    pending: VecDeque<Outgoing>,
    /// The bytes of answers in `pending` ([`MAX_PENDING_ANSWERS`]).
    pending_answer_bytes: usize,
    in_flight: VecDeque<InFlight>,
    /// The current connection's acknowledged input totals.
    counts: InputCounts,
    /// When recent reconnects happened ([`RECONNECT_LIMIT`]).
    reconnects: VecDeque<tokio::time::Instant>,
    /// The input epoch (`Inner::epoch`).
    epoch: Arc<AtomicU64>,
    /// How many reconnects completed (`Inner::reconnected`).
    reconnected: Arc<AtomicU64>,
    /// How many of the adoption's first events, read before its fence
    /// `Info` reply, are still to be processed; caught up only at 0.
    fence: usize,
    /// When checkpoints are due, and the snapshots taken.
    checkpoints: Checkpoints,
    /// Whether the program is to be asked to redraw, once the replay is
    /// over.
    redraw_wanted: bool,
    /// Where live notices go, to every subscription open at the time.
    notices: broadcast::Sender<Notice>,
    #[cfg(any(test, feature = "test-seams"))]
    encode_gate: Option<EncodeGate>,
    /// The snapshot encode in progress, if one is: the emulator is away.
    encoding: Option<Encoding>,
    /// An encode's task was lost with the emulator (`Slot::Lost`): the
    /// runtime ends at its next chance, unavailable.
    lost: bool,
    /// The rest of a read whose feeding stopped at its split candidate for
    /// an encode, and its offset: fed once the encode is done, before
    /// anything else, since the encode must see the emulator at the split.
    deferred: Option<(u64, Vec<u8>)>,
    /// The size the host has, or will have once the resizes sent on this
    /// connection are applied: its `Info` on connecting, then each size
    /// sent. A size asked for that equals it is not sent. Only this
    /// runtime resizes its host (it holds the only connection).
    host_size: Size,
    /// Journal resize count corresponding to `host_size`, including both
    /// redraw nudges.
    host_resizes: u64,
    /// The latest request sent (or already in force) and the journal
    /// count that proves the emulator caught up to it. A reconnect
    /// replaces this prediction with one based on the host's Info.
    resize_goal: Option<(u64, u64)>,
    /// How many bracketed pastes, owed closing markers included, are begun
    /// on this connection and not closed: an opening piece sent, its
    /// closing piece not yet acknowledged. A count, not a flag, since the
    /// window can hold several pastes, and acknowledging one says nothing
    /// of the next. A loss while it is above zero and anything is
    /// unacknowledged owes `PASTE_END` (module docs, "A paste goes in
    /// whole").
    open_pastes: usize,
}

/// Coalescing keeps the ID of the surviving request. Only the runtime
/// knows how many resize records those requests will actually produce.
#[derive(Clone, Copy, Debug)]
struct ResizeRequest {
    size: Size,
    id: u64,
}

/// A snapshot encode on the blocking pool, of the emulator at `position`.
struct Encoding {
    position: Position,
    task: tokio::task::JoinHandle<Encoded>,
}

/// What an encode hands back: the emulator, and the snapshot, if it made
/// one (`None` when the encoder panicked, which keeps the emulator).
struct Encoded {
    emulator: Box<Emulator>,
    snapshot: Option<Snapshot>,
    /// The encode gave up because it was cancelled (`Inner::encodes`), which
    /// is no failure: the runtime is being stopped.
    cancelled: bool,
}

/// The emulator while it is home, for the runtime, which touches it only
/// then: every turn brings it back from an encode before anything else.
struct LiveGuard<'a>(std::sync::MutexGuard<'a, Held>);

impl std::ops::Deref for LiveGuard<'_> {
    type Target = Emulator;

    fn deref(&self) -> &Emulator {
        match &self.0.slot {
            Slot::Live(emulator) => emulator,
            Slot::Encoding(_) | Slot::Lost(_) => {
                unreachable!("the runtime touched the emulator while it was away")
            }
        }
    }
}

impl std::ops::DerefMut for LiveGuard<'_> {
    fn deref_mut(&mut self) -> &mut Emulator {
        match &mut self.0.slot {
            Slot::Live(emulator) => emulator,
            Slot::Encoding(_) | Slot::Lost(_) => {
                unreachable!("the runtime touched the emulator while it was away")
            }
        }
    }
}

/// A runtime that ends, however it ends (its host gone, every handle
/// dropped, its task aborted, or the process's tokio runtime dropping its
/// tasks as it shuts down), cancels the encodes it started: nobody will take
/// their result, and an encode left running on the blocking pool would hold
/// up the drop of the tokio runtime that owns the pool, and with it a
/// stopping supervisor's exit and the release of its state directory.
impl Drop for Runtime {
    fn drop(&mut self) {
        self.encodes
            .cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

impl Runtime {
    /// The task: turns until the handles are gone, the host ends or cannot
    /// be used, or a shutdown, reconnecting when the connection ends.
    async fn run(mut self, mut conn: HostConnection) {
        loop {
            match self.turn(&mut conn).await {
                Ok(Turn::Continue) => {}
                Ok(Turn::Stop) => break,
                Ok(Turn::Shutdown(reply)) => {
                    self.shut_down(conn, reply).await;
                    return;
                }
                Ok(Turn::Unavailable(reason)) => {
                    let peer = conn.peer();
                    self.set_liveness(Liveness::Unavailable { reason, peer });
                    break;
                }
                Err(error) => match self.reconnect(error).await {
                    Some(new) => conn = new,
                    None => break,
                },
            }
        }
        // So that the emulator is home for `read` once the runtime ends.
        self.settle_encoding().await;
        drop(conn);
        self.finish().await;
    }

    /// Send what waits, then wait for one thing to happen and act on it.
    ///
    /// Requests to the host (input, a resize) are made here, outside the
    /// `select!`, so that none is ever dropped halfway (the client's module
    /// docs on cancellation); the `select!` holds only cancel-safe waits.
    async fn turn(&mut self, conn: &mut HostConnection) -> Result<Turn, ClientError> {
        // An encode in progress, then the rest of the read it interrupted:
        // nothing else touches the emulator first.
        loop {
            self.settle_encoding().await;
            if self.lost {
                return Ok(Turn::Unavailable(Unavailability::EmulatorLost));
            }
            match self.deferred.take() {
                Some((offset, data)) => self.on_output(offset, &data),
                None => break,
            }
        }
        self.send_pending(conn).await?;
        if let Some((position, blob)) = self.checkpoints.take_ready() {
            let reply = conn.snapshot(position, blob).await?;
            self.on_snapshot_reply(reply);
        }
        // A descendant can leave the alternate screen after the child
        // exits. Once all resize records have arrived, a mismatch means
        // the emulator skipped a resize while preserving that screen.
        // Use real journal records to bring it back in sync so replay
        // gets the same reflow at the same output offset.
        let (retained, missed_resize) = {
            let status = self.status.borrow();
            let missed = matches!(status.liveness, Liveness::Exited { .. })
                && self.position.resizes == self.host_resizes
                && status.size != self.host_size;
            (status.retains_final_screen(), missed)
        };
        if !retained && self.replay.finished && (self.redraw_wanted || missed_resize) {
            self.ask_for_redraw(conn).await?;
        }
        // Keep only the latest request while the viewer pans. Sending
        // each step of a drag would needlessly spend journal space.
        if !retained && let Some(ResizeRequest { size, id }) = self.size_wanted {
            if size == self.host_size {
                self.size_wanted = None;
            } else {
                match self.send_resize(conn, size).await {
                    // Sizes are checked by the handle; one the client
                    // refuses anyway is dropped rather than retried forever.
                    Ok(()) | Err(ClientError::InvalidRequest(_)) => self.size_wanted = None,
                    // Kept, to be sent on the next connection.
                    Err(error) => return Err(error),
                }
            }
            if self.host_size == size {
                self.resize_goal = Some((id, self.host_resizes));
                // A coalesced drag back to the host's current size can
                // complete without any new journal record.
                self.complete_resize(&mut self.lock().0, self.position.resizes);
            }
        }
        let deadline = self.lock().sync_deadline();
        let clock = self.clock.clone();
        let sync_due = async {
            match deadline {
                Some(deadline) => clock.sleep_until(deadline).await,
                None => std::future::pending().await,
            }
        };
        // Callers' input is taken only while nothing waits for the window,
        // so that a program not reading its terminal holds it back in the
        // callers' sends rather than here.
        //
        // Waiting for an empty queue is also what keeps a paste whole: all
        // of its pieces go into the queue in one turn, so neither another
        // caller's input nor an answer can be queued between them.
        let accepting = self.pending.is_empty();
        let wake = tokio::select! {
            event = conn.next_event() => Wake::Event(event),
            request = self.input_rx.recv(), if accepting => Wake::Input(request),
            changed = self.size_rx.changed(), if self.size_open => Wake::Size(changed.is_ok()),
            control = self.control_rx.recv() => Wake::Control(control),
            () = sync_due => Wake::SyncDue,
        };
        Ok(match wake {
            Wake::Event(event) => self.on_event(event?).await,
            Wake::Input(Some(request)) if request.epoch < self.epoch.load(Ordering::SeqCst) => {
                // Made before caller input was lost: behind the hole.
                request.not_sent();
                Turn::Continue
            }
            Wake::Input(Some(request)) => {
                self.queue_request(request);
                Turn::Continue
            }
            Wake::Input(None) | Wake::Control(None) => Turn::Stop,
            Wake::Size(open) => {
                if open {
                    self.size_requested = *self.size_rx.borrow_and_update();
                    self.size_wanted = self.size_requested;
                } else {
                    self.size_open = false;
                }
                Turn::Continue
            }
            Wake::Control(Some(Control::Shutdown(reply))) => Turn::Shutdown(reply),
            Wake::Control(Some(Control::Checkpoint { deadline, reply })) => {
                let (outcome, failed) = self.checkpoint_now(conn, deadline).await;
                let _ = reply.send(outcome);
                if self.lost {
                    return Ok(Turn::Unavailable(Unavailability::EmulatorLost));
                }
                if let Some(error) = failed {
                    return Err(error);
                }
                Turn::Continue
            }
            Wake::Control(Some(Control::Seed { max_bytes, reply })) => {
                let seed = self.seed_now(max_bytes).await;
                let _ = reply.send(seed);
                if self.lost {
                    return Ok(Turn::Unavailable(Unavailability::EmulatorLost));
                }
                Turn::Continue
            }
            Wake::SyncDue => {
                let now = self.clock.now();
                let mode = self.replay.flush_mode(self.position.offset);
                let mut answers = FedEffects::default();
                let flushed = self.lock().flush_sync_if_due(now, mode, &mut answers);
                if flushed {
                    self.act_on_effects(answers);
                    // Drawn, the emulator may be clean for the first time
                    // since output made a checkpoint due.
                    self.checkpoint_if_due();
                    self.publish();
                }
                Turn::Continue
            }
        })
    }

    /// Send waiting input, in order, until the window is full.
    ///
    /// An `Input` the client queued counts as sent even when the call then
    /// fails, and its fate is unknown: the client's `sent` count tells, and
    /// such an input is resolved as unknown rather than left to be sent
    /// again on the next connection.
    async fn send_pending(&mut self, conn: &mut HostConnection) -> Result<(), ClientError> {
        while let Some(next) = self.pending.front() {
            let before = conn.input_counts().sent;
            let sent = conn.send_input(&next.data).await;
            let queued = conn.input_counts().sent > before;
            match sent {
                Ok(ticket) => {
                    let next = self.pop_pending();
                    self.in_flight_push(ticket, next);
                }
                Err(ClientError::InputWindowFull { .. }) => return Ok(()),
                Err(error) if queued => {
                    // Sent, as far as anyone can tell: it is the reconnect's
                    // to report unknown, together with the rest of what the
                    // connection lost and after the one drop of what
                    // followed it (`reconnect`).
                    let lost = self.pop_pending();
                    let ticket = InputTicket {
                        end: conn.input_counts().sent,
                    };
                    self.in_flight_push(ticket, lost);
                    return Err(error);
                }
                Err(ClientError::InvalidRequest(why)) => {
                    // The handle checks lengths, and answers are cut to fit,
                    // so this does not happen; dropping it keeps the queue
                    // moving if it ever does.
                    warn!(socket = %self.socket.display(), why, "dropping input the client refused");
                    resolve(self.pop_pending().into_fate(), InputFate::NotSent);
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Take the oldest waiting input, keeping the answer count right.
    fn pop_pending(&mut self) -> Outgoing {
        let next = self.pending.pop_front().expect("input is waiting");
        if matches!(next.from, Source::Answer) {
            self.pending_answer_bytes -= next.data.len();
        }
        next
    }

    /// Record `sent` as in flight, counting a paste it begins. A paste's
    /// share of the budget goes with its last piece, here: it is no longer
    /// waiting.
    fn in_flight_push(&mut self, ticket: InputTicket, sent: Outgoing) {
        if sent.place.opens {
            self.open_pastes += 1;
        }
        let place = sent.place;
        self.in_flight.push_back(InFlight {
            ticket,
            fate: sent.into_fate(),
            place,
        });
    }

    /// Act on what a feed made the emulator do: queue its answers, packed
    /// into as few `Input`s as fit `MAX_INPUT` without cutting an answer
    /// (only an answer longer than that is cut), within
    /// [`MAX_PENDING_ANSWERS`]; and send its notices to the subscriptions.
    fn act_on_effects(&mut self, effects: FedEffects) {
        self.deliver_notices(effects.notices);
        let mut dropped = 0usize;
        for answer in effects.answers {
            if self.pending_answer_bytes + answer.len() > MAX_PENDING_ANSWERS {
                dropped += 1;
                continue;
            }
            self.pending_answer_bytes += answer.len();
            self.queue_answer(answer);
        }
        if dropped > 0 {
            warn!(
                socket = %self.socket.display(),
                dropped,
                "dropping answers to terminal queries: the program is not reading its terminal"
            );
        }
    }

    /// Queue one answer (already counted in `pending_answer_bytes`), packed
    /// into the last waiting answer's `Input` when it fits.
    fn queue_answer(&mut self, answer: Vec<u8>) {
        for piece in answer.chunks(MAX_INPUT) {
            match self.pending.back_mut() {
                Some(last)
                    if matches!(last.from, Source::Answer)
                        && last.data.len() + piece.len() <= MAX_INPUT =>
                {
                    last.data.extend_from_slice(piece);
                }
                _ => self.pending.push_back(Outgoing {
                    data: piece.to_vec(),
                    from: Source::Answer,
                    place: PastePlace::default(),
                    _budget: None,
                }),
            }
        }
    }

    /// Queue a caller's request whole, as one `Input` per `MAX_INPUT` bytes
    /// with its own receipt: a paste's pieces go in together, in this one
    /// turn (module docs, "A paste goes in whole"). The pieces are copies,
    /// so a paste of `MAX_PASTE` bytes takes twice that, 16 MiB, until the
    /// request is dropped at the end of this call; left that way rather
    /// than share one buffer between the pieces.
    fn queue_request(&mut self, request: InputRequest) {
        let InputRequest {
            data, fates, paste, ..
        } = request;
        let bracketed = paste.as_ref().is_some_and(|paste| paste.bracketed);
        let mut budget = paste;
        let pieces = fates.len();
        for (at, (piece, fate)) in data.chunks(MAX_INPUT).zip(fates).enumerate() {
            let last = at + 1 == pieces;
            self.pending.push_back(Outgoing {
                data: piece.to_vec(),
                from: Source::Caller(fate),
                place: PastePlace {
                    opens: bracketed && at == 0,
                    closes: bracketed && last,
                },
                _budget: if last { budget.take() } else { None },
            });
        }
    }

    /// Send notices to every subscription open. The emulator reports
    /// notices only for live output, so these are all live. With nobody
    /// subscribed they go nowhere: nobody is watching.
    ///
    /// Only writes to the clipboard use the subscriber backlog. A primary
    /// selection just advances the status generation so the viewer can
    /// suppress its drag guidance. A burst of them cannot evict a clipboard write.
    fn deliver_notices(&self, notices: Vec<Notice>) {
        let mut primary_written = false;
        for notice in notices {
            match notice {
                Notice::Clipboard {
                    target: ClipboardTarget::Clipboard,
                    ..
                } => {
                    let _ = self.notices.send(notice);
                }
                Notice::Clipboard {
                    target: ClipboardTarget::Selection,
                    ..
                } => primary_written = true,
                Notice::Bell | Notice::Title => {}
            }
        }
        if primary_written {
            self.status.send_modify(|status| {
                status.primary_write_generation = status.primary_write_generation.wrapping_add(1);
            });
        }
    }

    /// Act on one record or acknowledgement from the host.
    async fn on_event(&mut self, event: HostEvent) -> Turn {
        self.fence = self.fence.saturating_sub(1);
        // Acknowledgements are not records: they say nothing about the
        // emulator's state, so only a record ends the first stream's start.
        let first = !self.have_state && !matches!(event, HostEvent::InputAcknowledged(_));
        if first {
            self.have_state = true;
        }
        match event {
            HostEvent::Snapshot { position, blob } => {
                if let Err(error) = self.on_snapshot(first, position, blob).await {
                    return Turn::Unavailable(Unavailability::Snapshot(error));
                }
            }
            HostEvent::Output { offset, data } => self.on_output(offset, &data),
            HostEvent::Resized {
                offset,
                index,
                size,
            } => self.on_resized(offset, index, size),
            HostEvent::Gap {
                from,
                to,
                resizes,
                size,
            } => self.on_gap(from, to, resizes, size),
            HostEvent::Exited { offset, exit } => self.on_exited(offset, exit),
            HostEvent::InputAcknowledged(counts) => self.acknowledge(counts),
        }
        Turn::Continue
    }

    /// Restore the emulator from a snapshot record, unless it already holds
    /// that state or a later one: a stream resumed after a reconnect sends
    /// the record again when its position cannot be continued from
    /// (`crates/terminal-host/SPEC.md`, "Reading"), and what follows it then
    /// continues from the emulator's own position.
    ///
    /// The restore runs on the blocking pool (it takes up to about half a
    /// second at full scrollback), and the task waits for it.
    async fn on_snapshot(
        &mut self,
        first: bool,
        position: Position,
        blob: Vec<u8>,
    ) -> Result<(), SnapshotError> {
        if !first && !after(position, self.position) {
            return Ok(());
        }
        self.checkpoints.restored(blob.len());
        let scrollback = self.scrollback_lines;
        let restored = tokio::task::spawn_blocking(move || {
            Emulator::restore_with_content_budget(&blob, scrollback)
        })
        .await
        .map_err(|error| SnapshotError::Malformed(format!("the restore failed: {error}")))??;
        if restored.screens_dropped || restored.width_table_changed.is_some() {
            // What the snapshot could not carry, the program draws again.
            self.redraw_wanted = true;
            info!(
                socket = %self.socket.display(),
                screens_dropped = restored.screens_dropped,
                width_table_changed = restored.width_table_changed.is_some(),
                "restored a terminal snapshot that needs a redraw"
            );
        }
        self.rebuild(restored.emulator, position.resizes);
        self.position = position;
        self.after_record();
        Ok(())
    }

    /// Replace the emulator with another (a restored snapshot's): the one
    /// place the runtime does, so that `Held::rebuilds` counts every
    /// replacement for the readers that start over on one.
    fn rebuild(&mut self, emulator: Emulator, resizes: u64) {
        let mut held = self.emulator.lock().unwrap_or_else(PoisonError::into_inner);
        held.slot = Slot::Live(Box::new(emulator));
        held.history_generation = uuid::Uuid::new_v4().into_bytes();
        held.rebuilds += 1;
        self.complete_resize(&mut held, resizes);
    }

    /// Feed output, skipping what was already processed, with the part
    /// before the replay's end fed as replay and the rest live.
    fn on_output(&mut self, offset: u64, data: &[u8]) {
        let mut offset = offset;
        let mut data = data;
        if offset < self.position.offset {
            let skip = usize::try_from(self.position.offset - offset)
                .unwrap_or(usize::MAX)
                .min(data.len());
            data = &data[skip..];
            offset += skip as u64;
        }
        if data.is_empty() {
            return;
        }
        if offset > self.position.offset {
            // The host sends a gap record for anything it dropped, so this is
            // a host breaking its contract; carry on from where it resumed.
            warn!(
                socket = %self.socket.display(),
                expected = self.position.offset,
                offset,
                "terminal output resumed past where it was processed"
            );
        }
        let now = self.clock.now();
        let mut answers = FedEffects::default();
        // The read in parts by the replay's zones: seen, unseen, live.
        let mut at = offset;
        let mut rest = data;
        while !rest.is_empty() {
            let limit = if self.replay.finished {
                None
            } else if at < self.replay.seen_end {
                Some(self.replay.seen_end)
            } else if at < self.replay.end.offset {
                Some(self.replay.end.offset)
            } else {
                // Output past the replay's end was journaled after adoption,
                // so the replay is over even if a record before it is
                // missing.
                self.finish_replay(&mut answers);
                if self.checkpoint_if_due() {
                    self.defer(at, rest.to_vec(), answers);
                    return;
                }
                continue;
            };
            let take = limit.map_or(rest.len(), |limit| {
                usize::try_from(limit - at)
                    .unwrap_or(usize::MAX)
                    .min(rest.len())
            });
            let (part, after_part) = rest.split_at(take);
            if self.replay.finished {
                if let Some(fed) = self.feed_live(at, part, now, &mut answers) {
                    // Stopped at the split candidate for an encode: the
                    // rest of the read waits for it.
                    let mut remainder = part[fed..].to_vec();
                    remainder.extend_from_slice(after_part);
                    self.defer(at + fed as u64, remainder, answers);
                    return;
                }
            } else {
                let mode = self.replay.bytes_mode(at);
                self.lock().feed(part, now, mode, &mut answers);
                self.position.offset = at + part.len() as u64;
                self.cross_seen_end(&mut answers);
                self.finish_replay_if_reached(&mut answers);
                // The replay just finished: a checkpoint its output made
                // due is taken here, where no live read would check it.
                if self.replay.finished && self.checkpoint_if_due() {
                    self.defer(self.position.offset, after_part.to_vec(), answers);
                    return;
                }
            }
            at += part.len() as u64;
            rest = after_part;
        }
        self.position.offset = offset + data.len() as u64;
        self.act_on_effects(answers);
        self.after_record();
    }

    /// Stop feeding a read for the encode just started: the rest, at
    /// `offset`, is fed once the emulator is back (`turn`), and what was fed
    /// so far is acted on now.
    fn defer(&mut self, offset: u64, rest: Vec<u8>, effects: FedEffects) {
        self.position.offset = offset;
        self.deferred = Some((offset, rest));
        self.act_on_effects(effects);
        self.after_record();
    }

    /// Where the replay reaches `seen_end`, draw any update still open with
    /// seen effects: everything it holds is seen output (module docs,
    /// "Adoption").
    fn cross_seen_end(&mut self, effects: &mut FedEffects) {
        if !self.replay.finished
            && !self.replay.crossed
            && self.position.offset >= self.replay.seen_end
        {
            self.lock().flush_sync(FeedMode::ReplaySeen, effects);
            self.replay.crossed = true;
        }
    }

    /// Feed live output that starts at `start`, and start a checkpoint
    /// within it if one is due: after the read's split candidate if the
    /// emulator is clean there, else at its end if it is clean there. An
    /// encode started at the split candidate stops the feeding there: the
    /// emulator must not change while it is encoded, so the rest of the
    /// read waits. Returns how much of `data` was fed when it stopped
    /// early, `None` when all of it was.
    fn feed_live(
        &mut self,
        start: u64,
        data: &[u8],
        now: Instant,
        effects: &mut FedEffects,
    ) -> Option<usize> {
        let end = Position {
            offset: start + data.len() as u64,
            resizes: self.position.resizes,
        };
        if self.checkpoints.due(end)
            && let Some(split) = snapshot_split_candidate(data)
        {
            self.lock()
                .feed(&data[..split], now, FeedMode::Live, effects);
            self.position.offset = start + split as u64;
            // Due at the read's end, perhaps not yet at the split: only
            // after enough output.
            if self.checkpoints.due(self.position) && self.try_checkpoint() {
                return Some(split);
            }
            self.lock()
                .feed(&data[split..], now, FeedMode::Live, effects);
        } else {
            self.lock().feed(data, now, FeedMode::Live, effects);
        }
        self.position.offset = end.offset;
        if self.checkpoints.due(end) {
            self.try_checkpoint();
        }
        None
    }

    /// Start a checkpoint here, if something changed since the previous
    /// attempt and [`Self::start_encode`] can. Says whether it started one.
    fn try_checkpoint(&mut self) -> bool {
        self.checkpoints.changed(self.position) && self.start_encode()
    }

    /// Start a checkpoint here if output has made one due (where no read
    /// will check it: a synchronized update's deadline drew it, the replay
    /// finished). Says whether it started one.
    fn checkpoint_if_due(&mut self) -> bool {
        self.replay.finished && self.checkpoints.due(self.position) && self.try_checkpoint()
    }

    /// Start encoding a snapshot of the emulator here, on the blocking
    /// pool, if the replay is over, no snapshot waits to be sent or is
    /// being encoded, and the emulator is clean; even where the previous
    /// attempt was made (an orderly stop retries one the host did not
    /// accept). Says whether it started one. The emulator leaves its slot
    /// for the encode, with a [`View`] of it left behind for the views.
    fn start_encode(&mut self) -> bool {
        if !self.replay.finished || self.checkpoints.has_ready() || self.encoding.is_some() {
            return false;
        }
        let emulator = {
            let mut held = self.emulator.lock().unwrap_or_else(PoisonError::into_inner);
            let Slot::Live(emulator) = &held.slot else {
                unreachable!("an encode started while one was in progress");
            };
            if !emulator.is_clean() {
                return false;
            }
            let view = View::of(emulator);
            match std::mem::replace(&mut held.slot, Slot::Encoding(view)) {
                Slot::Live(emulator) => emulator,
                Slot::Encoding(_) | Slot::Lost(_) => unreachable!("just looked"),
            }
        };
        #[cfg(any(test, feature = "test-seams"))]
        let gate = self.encode_gate.clone();
        let cancel = Cancel::new(Arc::clone(&self.encodes.cancel), None);
        let running = RunningEncode::start(&self.encodes);
        let task = tokio::task::spawn_blocking(move || {
            let _running = running;
            #[cfg(any(test, feature = "test-seams"))]
            let fault = gate.as_ref().and_then(|gate| gate.pass(&cancel));
            #[cfg(any(test, feature = "test-seams"))]
            if fault == Some(EncodeFault::TaskLost) {
                panic!("test seam: an encode task lost with its emulator");
            }
            // A panic in the encoder must not take the emulator with it.
            let encoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                #[cfg(any(test, feature = "test-seams"))]
                if fault == Some(EncodeFault::EncoderPanics) {
                    panic!("test seam: an encoder panic");
                }
                emulator.snapshot_until(MAX_SNAPSHOT, &cancel)
            }));
            let cancelled = matches!(encoded, Ok(Err(SnapshotStopped::Cancelled)));
            let snapshot = encoded.ok().and_then(Result::ok);
            Encoded {
                emulator,
                snapshot,
                cancelled,
            }
        });
        self.checkpoints.attempted(self.position);
        self.encoding = Some(Encoding {
            position: self.position,
            task,
        });
        true
    }

    /// Wait, without blocking, for the encode in progress, if there is one:
    /// bring the emulator home and keep the snapshot to be sent, or, if
    /// the task was lost with the emulator, mark it lost (`Self::lose`).
    async fn settle_encoding(&mut self) {
        let Some(encoding) = self.encoding.take() else {
            return;
        };
        match encoding.task.await {
            Ok(encoded) => {
                if let Some(snapshot) = self.home(encoded) {
                    self.encoded(encoding.position, snapshot);
                }
            }
            Err(error) => self.lose(&error),
        }
    }

    /// The encode's task was lost (a tokio runtime shutting down cancels
    /// it; a panic outside the encoder's own guard fails it), and the
    /// emulator went with it: keep the last view for the views, release
    /// every `read` waiting with an error, and have the runtime end.
    fn lose(&mut self, error: &tokio::task::JoinError) {
        warn!(socket = %self.socket.display(), %error, "a terminal checkpoint's encode was lost, and the emulator with it");
        let mut held = self.emulator.lock().unwrap_or_else(PoisonError::into_inner);
        if let Slot::Encoding(view) = &held.slot {
            held.slot = Slot::Lost(view.clone());
        }
        drop(held);
        self.lost = true;
        self.returned.notify_waiters();
        self.publish();
    }

    /// Bring the emulator home from an encode, wake whoever waits for it
    /// (a `read`, and through the status a `try_read` that found it away),
    /// and give back the snapshot, if the encode made one.
    fn home(&mut self, encoded: Encoded) -> Option<Snapshot> {
        self.emulator
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slot = Slot::Live(encoded.emulator);
        self.returned.notify_waiters();
        self.publish();
        if encoded.cancelled {
            info!(socket = %self.socket.display(), "a terminal checkpoint's encode was cancelled");
        } else if encoded.snapshot.is_none() {
            warn!(socket = %self.socket.display(), "a terminal checkpoint's encode failed");
        }
        encoded.snapshot
    }

    /// An encode finished: keep its snapshot to be sent.
    fn encoded(&mut self, position: Position, snapshot: Snapshot) {
        if snapshot.dropped_history_lines > 0 || snapshot.dropped_screens {
            info!(
                socket = %self.socket.display(),
                dropped_history_lines = snapshot.dropped_history_lines,
                dropped_screens = snapshot.dropped_screens,
                "a terminal checkpoint left out state to fit the host's limit"
            );
        }
        self.checkpoints.encoded(position, snapshot.blob);
    }

    /// Act on the host's answer to a checkpoint. A rejected one leaves the
    /// host its previous snapshot; the next is due as for any attempt.
    fn on_snapshot_reply(&mut self, reply: SnapshotReply) {
        match reply {
            SnapshotReply::Accepted(position) => {
                self.checkpoints.accept(position);
                self.publish();
            }
            SnapshotReply::Rejected { position, reason } => {
                warn!(
                    socket = %self.socket.display(),
                    ?position,
                    ?reason,
                    "the terminal host rejected a checkpoint"
                );
            }
        }
    }

    /// [`HostTerminal::history_seed`]'s work in the task: `turn` has
    /// settled every encode, so the emulator is home (or lost, `None`).
    /// Waits for the seed's encode on the blocking pool, processing nothing
    /// meanwhile, as a checkpoint taken now does, and brings the emulator
    /// back. The checkpoints' encode gate holds it too, for tests. `None`
    /// when cancelled or when the encoder panicked (the emulator kept); a
    /// task lost with the emulator marks it lost (`Self::lose`).
    async fn seed_now(&mut self, max_bytes: usize) -> Option<Snapshot> {
        let emulator = take_for_encode(&self.emulator)?;
        #[cfg(any(test, feature = "test-seams"))]
        let gate = self.encode_gate.clone();
        let cancel = Cancel::new(Arc::clone(&self.encodes.cancel), None);
        let running = RunningEncode::start(&self.encodes);
        let task = tokio::task::spawn_blocking(move || {
            let _running = running;
            #[cfg(any(test, feature = "test-seams"))]
            let fault = gate.as_ref().and_then(|gate| gate.pass(&cancel));
            #[cfg(any(test, feature = "test-seams"))]
            if fault == Some(EncodeFault::TaskLost) {
                panic!("test seam: a seed's encode task lost with its emulator");
            }
            // A panic in the encoder must not take the emulator with it.
            let seed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                #[cfg(any(test, feature = "test-seams"))]
                if fault == Some(EncodeFault::EncoderPanics) {
                    panic!("test seam: a seed's encoder panic");
                }
                emulator.history_seed_until(max_bytes, &cancel)
            }));
            (emulator, seed.ok().and_then(Result::ok))
        });
        match task.await {
            Ok((emulator, seed)) => {
                bring_home(&self.emulator, &self.returned, emulator);
                self.publish();
                seed
            }
            Err(error) => {
                self.lose(&error);
                None
            }
        }
    }

    /// [`HostTerminal::checkpoint_now`]'s work: the outcome, and the error
    /// that ended the connection, if one did.
    async fn checkpoint_now(
        &mut self,
        conn: &mut HostConnection,
        deadline: tokio::time::Instant,
    ) -> (CheckpointOutcome, Option<ClientError>) {
        if tokio::time::Instant::now() >= deadline {
            return (CheckpointOutcome::Kept(NotTaken::TimedOut), None);
        }
        if !self.replay.finished {
            return (CheckpointOutcome::Kept(NotTaken::Replaying), None);
        }
        if self.checkpoints.accepted() == Some(self.position) {
            return (CheckpointOutcome::Current(self.position), None);
        }
        if self.checkpoints.exit_tail(self.position).is_none() {
            let tail = self.position.offset.saturating_sub(
                self.checkpoints
                    .accepted()
                    .map_or(0, |position| position.offset),
            );
            return (CheckpointOutcome::Skipped { tail }, None);
        }
        // `turn` settles every encode and sends every finished snapshot
        // before it takes a request up, so neither is pending here.
        if !self.start_encode() {
            return (CheckpointOutcome::Kept(NotTaken::NotClean), None);
        }
        let mut encoding = self.encoding.take().expect("just started");
        let snapshot = match tokio::time::timeout_at(deadline, &mut encoding.task).await {
            Ok(Ok(encoded)) => {
                let cancelled = encoded.cancelled;
                match self.home(encoded) {
                    Some(snapshot) => snapshot,
                    None if cancelled => {
                        return (CheckpointOutcome::Kept(NotTaken::TimedOut), None);
                    }
                    None => return (CheckpointOutcome::Kept(NotTaken::EncodeFailed), None),
                }
            }
            Ok(Err(error)) => {
                self.lose(&error);
                return (CheckpointOutcome::Kept(NotTaken::EncodeFailed), None);
            }
            Err(_) => {
                // Finished in the background and sent as an ordinary
                // checkpoint (`turn` settles it first).
                self.encoding = Some(encoding);
                return (CheckpointOutcome::Kept(NotTaken::TimedOut), None);
            }
        };
        let position = encoding.position;
        self.checkpoints.encoded_now(snapshot.blob.len());
        let blob = snapshot.blob;
        // Dropping the request at the deadline is safe: sent, its reply is
        // skipped; not sent, it left nothing (the client's module docs).
        match tokio::time::timeout_at(deadline, conn.snapshot(position, blob)).await {
            Err(_) => (CheckpointOutcome::Kept(NotTaken::TimedOut), None),
            Ok(Ok(SnapshotReply::Accepted(position))) => {
                self.checkpoints.accept(position);
                self.publish();
                (CheckpointOutcome::Accepted(position), None)
            }
            Ok(Ok(SnapshotReply::Rejected { reason, .. })) => {
                (CheckpointOutcome::Kept(NotTaken::Rejected(reason)), None)
            }
            Ok(Err(error)) => (
                CheckpointOutcome::Kept(NotTaken::Failed(error.clone())),
                Some(error),
            ),
        }
    }

    /// Every Resize frame on this connection must go through here.
    /// Count each send against the journal position (R-66XZH,
    /// `crates/terminal-host/SPEC.md`, "Resizes").
    /// Missing either redraw nudge would make the next viewer
    /// request appear complete too early. On reconnect, Info tells us
    /// how many of these frames the host actually processed.
    async fn send_resize(
        &mut self,
        conn: &mut HostConnection,
        size: Size,
    ) -> Result<(), ClientError> {
        conn.resize(size).await?;
        self.host_resizes += 1;
        self.host_size = size;
        Ok(())
    }

    /// Ask the program to redraw (module docs, "Gaps"): resize the terminal
    /// one row smaller (larger, at one row) and back to the size it should
    /// have, the size last asked for or else the emulator's. After exit
    /// the host may already have resized while the emulator kept the
    /// alternate screen. Then the host has the last size. Both resizes
    /// reach the emulator as resize records, like any other.
    async fn ask_for_redraw(&mut self, conn: &mut HostConnection) -> Result<(), ClientError> {
        let size = self
            .size_requested
            .map(|request| request.size)
            .unwrap_or_else(|| {
                let status = self.status.borrow();
                match status.liveness {
                    Liveness::Exited { .. } => self.host_size,
                    _ => status.size,
                }
            });
        let nudge = Size {
            rows: if size.rows > 1 {
                size.rows - 1
            } else {
                size.rows + 1
            },
            ..size
        };
        self.send_resize(conn, nudge).await?;
        self.send_resize(conn, size).await?;
        self.redraw_wanted = false;
        Ok(())
    }

    /// Apply a resize record, unless it was already applied.
    fn on_resized(&mut self, offset: u64, index: u64, size: Size) {
        if index < self.position.resizes {
            return;
        }
        let mode = self.replay.flush_mode(self.position.offset);
        let mut answers = FedEffects::default();
        self.resize_emulator(size, index + 1, mode, &mut answers);
        self.position = Position {
            offset: offset.max(self.position.offset),
            resizes: index + 1,
        };
        self.act_on_effects(answers);
        self.after_record();
    }

    /// Continue past output the host dropped, keeping the emulator: a gap
    /// never resets a healthy terminal, it only means the bytes in it were
    /// never interpreted. What it cut in half, a control sequence or a
    /// character, is dropped, so that the text after the gap is not taken
    /// for the rest of it (R-KWAS6).
    fn on_gap(&mut self, from: u64, to: u64, resizes: u64, size: Size) {
        let resumes = Position {
            offset: to,
            resizes,
        };
        if !after(resumes, self.position) {
            return;
        }
        warn!(
            socket = %self.socket.display(),
            from, to, "terminal output was trimmed before it was processed"
        );
        self.emulator
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .history_gap = true;
        self.redraw_wanted = true;
        let mut answers = FedEffects::default();
        // An update open from before the gap holds bytes up to where the
        // gap starts: if the gap carries the replay past `seen_end`, they
        // are seen.
        if !self.replay.finished && !self.replay.crossed && to >= self.replay.seen_end {
            self.lock().flush_sync(FeedMode::ReplaySeen, &mut answers);
            self.replay.crossed = true;
        }
        let mode = self.replay.flush_mode(self.position.offset);
        // Before the resize, which belongs to the output after the gap. A gap
        // can also be of resizes alone. Then no output is missing, and what
        // comes next is the rest of whatever is unfinished.
        if to > self.position.offset {
            self.lock().skip_lost_output(mode, &mut answers);
        }
        // Only a gap that changed the size resizes the emulator.
        if self.lock().size() != emulator_size(size) {
            self.resize_emulator(size, resizes, mode, &mut answers);
        } else {
            // A gap can swallow a drag away and back with no net change.
            self.complete_resize(&mut self.lock().0, resizes);
        }
        self.position = Position {
            offset: to.max(self.position.offset),
            resizes: resizes.max(self.position.resizes),
        };
        self.act_on_effects(answers);
        self.after_record();
    }

    /// The child exited: draw any update it left open (it can no longer end
    /// it), and record the exit. Output after it (from descendants that keep
    /// the pty) is fed as before.
    fn on_exited(&mut self, offset: u64, exit: ChildExit) {
        let mode = self.replay.flush_mode(self.position.offset);
        let mut answers = FedEffects::default();
        self.lock().flush_sync(mode, &mut answers);
        self.act_on_effects(answers);
        self.publish();
        info!(socket = %self.socket.display(), offset, ?exit, "a host terminal's program exited");
        // The host sends the record once per stream, so a resumed stream
        // repeats it; moving forward only makes the repeat a no-op.
        self.set_liveness(Liveness::Exited { exit });
    }

    /// Resolve the inputs an acknowledgement covers. Within one
    /// acknowledgement the host's totals do not say which input each
    /// written or discarded byte belonged to, so the newly resolved inputs
    /// are counted as written first, in order: exact when one
    /// acknowledgement resolves one input, as it usually does, and when the
    /// pty lost its reader partway through several.
    fn acknowledge(&mut self, counts: InputCounts) {
        let resolved_before = self.counts.written + self.counts.discarded;
        let written = counts.written.saturating_sub(self.counts.written);
        while let Some(front) = self.in_flight.front()
            && counts.resolved(front.ticket)
        {
            let front = self.in_flight.pop_front().expect("just looked");
            let outcome = if front.ticket.end - resolved_before <= written {
                InputFate::Written
            } else {
                InputFate::Discarded
            };
            if front.place.closes {
                // Written or discarded, the paste is over on this
                // connection: nothing more of it will reach the program.
                self.open_pastes = self.open_pastes.saturating_sub(1);
            }
            resolve(front.fate, outcome);
        }
        self.counts = counts;
    }

    /// End the replay if its last record has been processed.
    fn finish_replay_if_reached(&mut self, answers: &mut FedEffects) {
        if !self.replay.finished && reached(self.position, self.replay.end) {
            self.finish_replay(answers);
        }
    }

    /// End the replay: draw an update it left open, with the effects of the
    /// bytes it holds, so that the first live feed does not draw it with
    /// live ones (the emulator's `FeedMode` docs).
    fn finish_replay(&mut self, answers: &mut FedEffects) {
        if self.replay.finished {
            return;
        }
        self.cross_seen_end(answers);
        let mode = self.replay.flush_mode(self.position.offset);
        self.lock().flush_sync(mode, answers);
        self.replay.finished = true;
    }

    /// Bookkeeping after any record that moved the position.
    fn after_record(&mut self) {
        let mut answers = FedEffects::default();
        self.cross_seen_end(&mut answers);
        let replaying = !self.replay.finished;
        self.finish_replay_if_reached(&mut answers);
        if replaying && self.replay.finished {
            // A record other than output ended the replay (output ending
            // it checks in `on_output`).
            self.checkpoint_if_due();
        }
        self.act_on_effects(answers);
        self.publish();
    }

    /// Tell readers that the emulator changed.
    fn publish(&self) {
        let position = self.position;
        let caught_up = self.fence == 0 && reached(position, self.adopted_end);
        let checkpoint = self.checkpoints.accepted();
        let (history_trimmed, (modes, size)) = {
            let held = self.emulator.lock().unwrap_or_else(PoisonError::into_inner);
            (held.history_trimmed(), held.modes_and_size())
        };
        self.status.send_modify(|status| {
            status.position = position;
            status.revision += 1;
            status.caught_up = caught_up;
            status.checkpoint = checkpoint;
            status.history_trimmed = history_trimmed;
            status.modes = modes;
            status.size = size;
        });
    }

    /// Move to `liveness`, only forward (`Liveness::rank`): a withdrawn root
    /// never comes back, a terminal that exited never runs again, and one
    /// that ended stays ended. Announces every move to exited, gone or
    /// unavailable.
    fn set_liveness(&self, liveness: Liveness) {
        let changed = self.status.send_if_modified(|status| {
            let allowed = liveness.rank() > status.liveness.rank();
            if allowed {
                status.liveness = liveness.clone();
            }
            allowed
        });
        if changed {
            self.notify(&liveness);
        }
    }

    /// Announce `liveness` to the notifier, unless it is running.
    fn notify(&self, liveness: &Liveness) {
        if !liveness.is_announced() {
            return;
        }
        if let Some(notifier) = &self.notifier {
            // A notifier whose receiver is gone has nobody to tell.
            let _ = notifier.0.send(LivenessChange {
                socket: self.socket.clone(),
                liveness: liveness.clone(),
            });
        }
    }

    /// Resize the emulator to `size`, counting the resize (`Held::resizes`)
    /// under the same lock hold when it changes the size: it reflows the
    /// history a viewer was sent. A resize to the size in force still
    /// flushes an open synchronized update (`Emulator::resize`) but changes
    /// no line, so it counts nothing. Every resize goes through here.
    fn resize_emulator(&self, size: Size, resizes: u64, mode: FeedMode, answers: &mut FedEffects) {
        // The host can journal a request sent while the child was live
        // *after* its exit. Consume that record on replay too, including
        // the sync boundary, without reflowing or counting a size change.
        if self.status.borrow().retains_final_screen() {
            self.lock().flush_sync(mode, answers);
            return;
        }
        let mut held = self.lock();
        let changes = held.size() != emulator_size(size);
        held.resize(emulator_size(size), mode, answers);
        if changes {
            held.0.resizes += 1;
        }
        self.complete_resize(&mut held.0, resizes);
    }

    /// Make completion visible in the same lock hold as the new size.
    /// A gap or a snapshot can pass the requested position in one step.
    fn complete_resize(&self, held: &mut Held, resizes: u64) {
        if let Some((id, goal)) = self.resize_goal
            && resizes >= goal
        {
            held.completed_resize = id;
        }
    }

    /// The emulator, home (see `LiveGuard`).
    fn lock(&self) -> LiveGuard<'_> {
        LiveGuard(self.emulator.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The connection ended with `error`: learn what became of the host by
    /// connecting again, and resume reading where processing stopped if it
    /// answers. `None` when the runtime ends instead (the host gone or
    /// unavailable, the connection unstable, or nobody holding the terminal
    /// any more).
    async fn reconnect(&mut self, error: ClientError) -> Option<HostConnection> {
        // Input the old connection sent and the host never acknowledged
        // went with it, and may have been written. What callers sent after
        // it is dropped first, so that input a caller sends on learning of
        // the loss comes after the drop and is written.
        //
        // A paste begun and not closed, with anything unacknowledged, may
        // have been cut short: since acknowledgements come in order, what
        // is unacknowledged is the paste's own pieces or what followed
        // them. With nothing unacknowledged, every piece sent was written
        // and the paste goes on whole on the new connection.
        let cut_short = self.open_pastes > 0 && !self.in_flight.is_empty();
        if self.in_flight.iter().any(|lost| lost.fate.is_some()) {
            self.drop_caller_input();
        }
        for lost in self.in_flight.drain(..) {
            resolve(lost.fate, InputFate::Unknown);
        }
        if cut_short {
            self.owe_paste_end();
        }
        self.counts = InputCounts::default();
        // The rest of an interrupted read is read again from the position
        // processed, on the new connection.
        self.settle_encoding().await;
        self.deferred = None;
        let mut error = error;
        loop {
            // A runtime nobody holds does not take its host back: the
            // connection may have ended because a new runtime took over.
            if self.control_rx.is_closed() {
                return None;
            }
            let now = tokio::time::Instant::now();
            self.reconnects
                .retain(|at| now.duration_since(*at) < RECONNECT_WINDOW);
            if self.reconnects.len() >= RECONNECT_LIMIT {
                warn!(socket = %self.socket.display(), %error, "giving up on a terminal host whose connection keeps ending");
                self.set_liveness(Liveness::Unavailable {
                    reason: Unavailability::Unstable,
                    peer: self.peer,
                });
                return None;
            }
            self.reconnects.push_back(now);
            warn!(socket = %self.socket.display(), %error, "the connection to a terminal host ended; reconnecting");
            let mut conn = match HostConnection::connect_with(&self.socket, self.deadlines).await {
                Ok(conn) => conn,
                Err(failure) => {
                    let liveness = match AdoptError::from(failure) {
                        AdoptError::Gone(_) => Liveness::Gone,
                        AdoptError::Unavailable { reason, peer } => match self.adopted_peer(peer) {
                            Ok(peer) => Liveness::Unavailable { reason, peer },
                            Err(adopted) => Liveness::Unavailable {
                                reason: Unavailability::Replaced,
                                peer: Some(adopted),
                            },
                        },
                    };
                    self.set_liveness(liveness);
                    return None;
                }
            };
            let peer = match self.adopted_peer(conn.peer()) {
                Ok(peer) => peer,
                Err(adopted) => {
                    self.set_liveness(Liveness::Unavailable {
                        reason: Unavailability::Replaced,
                        peer: Some(adopted),
                    });
                    return None;
                }
            };
            let (child, info) = match pin_child(&mut conn).await {
                Ok(pair) => pair,
                Err(failure) => {
                    if self.tab_tag.is_none() {
                        self.peer = peer;
                    }
                    error = failure;
                    continue;
                }
            };
            if self
                .tab_tag
                .as_ref()
                .is_some_and(|tag| HostTag::decode(&info.tag).as_ref().ok() != Some(tag))
            {
                self.set_liveness(Liveness::Unavailable {
                    reason: Unavailability::Replaced,
                    peer: self.peer,
                });
                return None;
            }
            self.peer = peer;
            match self.resume(&mut conn, child, info).await {
                Ok(()) => {
                    self.reconnected.fetch_add(1, Ordering::SeqCst);
                    return Some(conn);
                }
                Err(failure) => error = failure,
            }
        }
    }

    /// Bring a new connection up to where the old one was: the child's
    /// state (it may have exited meanwhile), the stream from the processed
    /// position, and the size asked for. A size not yet sent stays in
    /// `size_wanted`; one sent on the old connection goes again when the
    /// host reports another size, since the old connection may have ended
    /// before the host acted on it.
    async fn resume(
        &mut self,
        conn: &mut HostConnection,
        child: Child,
        info: Info,
    ) -> Result<(), ClientError> {
        match child {
            // Only the root is withdrawn: the exit itself is the stream's
            // exit record's to announce, after the output it follows.
            Child::Reaped => self.set_liveness(Liveness::Running { child: None }),
            // The same child as before: the host runs one, and it still
            // runs, so the root pinned at adoption stands.
            Child::Running(_) | Child::Unpinned => {}
        }
        self.host_size = info.size;
        self.host_resizes = info.resizes;
        self.resize_goal = None;
        // Reconcile even a matching size. A disconnected send might
        // have been lost, so its predicted journal index no longer holds.
        self.size_wanted = self.size_requested;
        conn.start_read(self.position).await
    }

    /// End the input epoch, once per lost connection, and report the caller
    /// input waiting for the window as not sent, keeping the answers: what
    /// follows caller input that was lost with a connection is never written
    /// after the hole (module docs, "Input").
    ///
    /// Requests in the task's channel, and those still waiting for room in
    /// it, are left there: each is reported not sent when the task receives
    /// it in its turn (`Wake::Input` refuses an older epoch), and one that
    /// already carries the new epoch is sent. Draining the channel here
    /// instead would free its slots for other callers to refill, with nothing
    /// to bound how many requests the drain took in or how long it delayed
    /// the reconnect; left to the turn, the channel keeps its bound.
    fn drop_caller_input(&mut self) {
        self.epoch.fetch_add(1, Ordering::SeqCst);
        let mut kept = VecDeque::with_capacity(self.pending.len());
        for waiting in self.pending.drain(..) {
            match waiting.from {
                Source::Caller(fate) => {
                    let _ = fate.send(InputFate::NotSent);
                }
                Source::Answer | Source::Recovery => kept.push_back(waiting),
            }
        }
        self.pending = kept;
    }

    /// Owe the program `PASTE_END` for a paste a loss cut short: first on
    /// the new connection, ahead of the kept answers, which would
    /// otherwise reach it as pasted text (module docs, "A paste goes in
    /// whole"). The connection's pastes are over, closed by the marker,
    /// which counts as a paste of its own once sent, so that a loss before
    /// its acknowledgement owes it again.
    fn owe_paste_end(&mut self) {
        self.open_pastes = 0;
        if matches!(
            self.pending.front(),
            Some(Outgoing {
                from: Source::Recovery,
                ..
            })
        ) {
            // Owed already and never sent; one closes every paste.
            return;
        }
        self.pending.push_front(Outgoing {
            data: PASTE_END.to_vec(),
            from: Source::Recovery,
            place: PastePlace {
                opens: true,
                closes: true,
            },
            _budget: None,
        });
    }

    /// The process to name as the host after a connect found `found`: the
    /// adopted host's, or `found` when the adoption learned none; `Err` with
    /// the adopted process when `found` is another one. So nothing the
    /// runtime reports (a liveness, a shutdown report) ever names a process
    /// it did not adopt as what may end its host.
    fn adopted_peer(&self, found: Option<HostProcess>) -> Result<Option<HostProcess>, HostProcess> {
        match (self.peer, found) {
            (Some(adopted), Some(found)) if adopted != found => {
                warn!(socket = %self.socket.display(), ?adopted, ?found, "another process serves a terminal host's socket");
                Err(adopted)
            }
            (adopted, found) => Ok(adopted.or(found)),
        }
    }

    /// Shut the host down and confirm that it ended (see
    /// [`HostTerminal::shutdown`]).
    async fn shut_down(mut self, conn: HostConnection, reply: oneshot::Sender<ShutdownReport>) {
        // So that the emulator is home for `read` once the runtime ends.
        self.settle_encoding().await;
        let mut peer = conn.peer().or(self.peer);
        // The host discards pending input at `Shutdown` without saying.
        for lost in self.in_flight.drain(..) {
            resolve(lost.fate, InputFate::Unknown);
        }
        // A connection can have ended without the task having noticed yet
        // (an end of stream not read, a takeover): `Shutdown` then fails
        // with `Closed`, or goes out with no `Goodbye`. Either way one new
        // connection tells a host that is gone from one that never read
        // the request, and carries the request to the latter.
        let first = if conn.ended().is_some() {
            Err(ClientError::Closed)
        } else {
            conn.shutdown().await
        };
        let (goodbye, ended) = match first {
            Ok(outcome) if outcome.goodbye => (
                true,
                wait_for_end(&self.socket, peer, self.deadlines.shutdown).await,
            ),
            Ok(_) | Err(ClientError::Closed) => self.shut_down_anew(&mut peer).await,
            Err(error) => {
                warn!(socket = %self.socket.display(), %error, "a terminal host's shutdown failed");
                (
                    false,
                    wait_for_end(&self.socket, peer, self.deadlines.shutdown).await,
                )
            }
        };
        self.set_liveness(if ended {
            Liveness::Gone
        } else {
            Liveness::Unavailable {
                reason: Unavailability::ShutdownUnconfirmed,
                peer,
            }
        });
        let _ = reply.send(ShutdownReport {
            goodbye,
            ended,
            peer,
        });
        self.finish().await;
    }

    /// The second try of a shutdown whose connection ended before the host
    /// answered it: connect once more and send `Shutdown` there. Says
    /// whether the host acknowledged and whether it was confirmed ended,
    /// and updates `peer` to what may still end it.
    ///
    /// A gone socket confirms the end only when there is no known process.
    /// Another process serving the socket than the adopted host is not shut
    /// down: the terminal becomes unavailable as `Replaced`, and only the
    /// adopted host's own process is waited for.
    async fn shut_down_anew(&self, peer: &mut Option<HostProcess>) -> (bool, bool) {
        let limit = self.deadlines.shutdown;
        match HostConnection::connect_with(&self.socket, self.deadlines).await {
            Err(ConnectError::Gone(_)) => (
                false,
                peer.is_none() || wait_for_end(&self.socket, *peer, limit).await,
            ),
            Err(
                ConnectError::Busy { peer: found } | ConnectError::Unavailable { peer: found, .. },
            ) => {
                match self.adopted_peer(found) {
                    Ok(found) => *peer = found,
                    Err(adopted) => self.replaced(peer, adopted),
                }
                (false, wait_for_end(&self.socket, *peer, limit).await)
            }
            Ok(mut conn) => {
                // A different process proves replacement even when it
                // won't answer Info. Keep the adopted identity (R-NJAEC).
                let found = match self.adopted_peer(conn.peer()) {
                    Ok(found) => found,
                    Err(adopted) => {
                        self.replaced(peer, adopted);
                        return (false, wait_for_end(&self.socket, *peer, limit).await);
                    }
                };
                // This connection bypasses normal stream resumption.
                // Check the tag here too, before trusting a new peer
                // or sending Shutdown to it (R-W9XEF).
                if let Some(tag) = &self.tab_tag
                    && !matches!(conn.info().await, Ok(info) if HostTag::decode(&info.tag).as_ref().ok() == Some(tag))
                {
                    return (false, false);
                }
                *peer = found;
                let goodbye = match conn.shutdown().await {
                    Ok(outcome) => outcome.goodbye,
                    Err(error) => {
                        warn!(socket = %self.socket.display(), %error, "a terminal host's shutdown failed");
                        false
                    }
                };
                (goodbye, wait_for_end(&self.socket, *peer, limit).await)
            }
        }
    }

    /// A shutdown's connect found another process at the socket: the
    /// terminal is unavailable as `Replaced`, naming the adopted host, and
    /// only that process is waited for.
    fn replaced(&self, peer: &mut Option<HostProcess>, adopted: HostProcess) {
        self.set_liveness(Liveness::Unavailable {
            reason: Unavailability::Replaced,
            peer: Some(adopted),
        });
        *peer = Some(adopted);
    }

    /// Settle requests when the runtime ends normally. In-flight input is
    /// unknown, unsent input is reported as such, and control replies close.
    /// A sender may already hold a permit when the receiver closes. Drain
    /// until those sends arrive or release their permits.
    async fn finish(mut self) {
        self.input_rx.close();
        self.control_rx.close();
        for lost in self.in_flight.drain(..) {
            resolve(lost.fate, InputFate::Unknown);
        }
        for waiting in self.pending.drain(..) {
            resolve(waiting.into_fate(), InputFate::NotSent);
        }
        while let Some(request) = self.input_rx.recv().await {
            request.not_sent();
        }
        while self.control_rx.recv().await.is_some() {}
    }
}

/// Wait up to `limit` for a host that was told to shut down to end: its
/// process gone (or replaced by another under its pid), or, when its process
/// is not known, its socket file gone. Says whether it ended. A process
/// table that cannot be read proves nothing, and the wait goes on.
async fn wait_for_end(socket: &Path, peer: Option<HostProcess>, limit: Duration) -> bool {
    let deadline = tokio::time::Instant::now() + limit;
    loop {
        let ended = match peer {
            Some(peer) => peer.is_running() == Ok(false),
            None => matches!(
                std::fs::symlink_metadata(socket),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound
            ),
        };
        if ended {
            return true;
        }
        if tokio::time::Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(END_POLL).await;
    }
}

mod checkpoint;

use checkpoint::Checkpoints;
pub use checkpoint::{CHECKPOINT_MIN_BYTES, CheckpointOutcome, CheckpointPolicy, NotTaken};

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod test_host;
