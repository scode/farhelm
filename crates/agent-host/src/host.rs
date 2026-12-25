//! The host proper: one `poll` loop over the listening socket, connections
//! waiting for their `Hello`, the client, the child's three pipes and a
//! signal pipe (CONTRACT.md, "Protocol", "Input", "Ending").
//!
//! This is the terminal host's loop with the pty master replaced by the
//! child's pipes: the stdout and stderr read ends feed the journal, each
//! read tagged with its pipe, and the stdin write end takes the input.
//! Connections, the client's buffer, its outgoing queue and the end of a
//! connection follow the terminal host's, kept the same on purpose: those
//! rules are proven there, and a client library can treat both kinds of
//! host alike up to the messages that differ.
//!
//! Input is where the two differ. The terminal host drops a connection's
//! pending input when the connection ends; here accepted input belongs to
//! the host, not to a connection ([`Host::input`]): it is written in order
//! whichever client sent it and whether or not that client is still
//! connected, and is discarded only when stdin breaks, when a `Shutdown` is
//! accepted (the stdin cutoff: nothing more reaches the child after it), or
//! when the host ends (CONTRACT.md, "Input"). A connection that ends only
//! stops receiving the acknowledgements for what it sent.
//!
//! Nothing here ever blocks: every descriptor is non-blocking, output is
//! read from the pipes whatever the client does (the journal is the
//! buffer), and what the client cannot take yet waits in the outgoing
//! queue, refilled from its journal cursor only as the socket drains. That
//! is what keeps a slow or stuck client from slowing the program, and a
//! program that stops reading its stdin from wedging control messages.
//!
//! Everything the client sends goes into one buffer and is acted on in
//! order, frame by frame ([`Host::act_on_buffered`]). Two bounds hold frames
//! back in that buffer instead: an `Input` that would take pending input
//! past `MAX_PENDING_INPUT` (it, and everything after it, waits until it
//! fits), and more than `OUTGOING_HIGH_WATER` bytes of replies and stream
//! records the client has not taken (nothing is acted on until it takes
//! some). While either holds, the socket is still read, but only until the
//! buffer holds one maximum frame. When the connection ends or fails, what
//! it sent is acted on regardless of either bound before it is dropped
//! ([`Host::close_client`]), so a `Shutdown` sent before a close the host
//! notices is never lost. `Input` among it is accepted while it fits under
//! `MAX_PENDING_INPUT`; from the first that does not, the closed
//! connection's input is dropped unaccepted ([`Client::input_cut`]), which
//! keeps what the host holds bounded and what it writes of that connection
//! a prefix of what it sent.
//!
//! Each `Input` gets one `InputAck` when it is resolved (written whole, or
//! discarded), carrying its end position in the host-lifetime input stream
//! and its outcome; resolution is in order, so acknowledgements are too.
//!
//! A connection ends with at most one last frame of its own: `Goodbye` after
//! `Shutdown`, `Error` after a refusal. Both drop what is queued and not
//! started, except a `Welcome` not written yet (which must come first), and
//! both are flushed for at most `GOODBYE_FLUSH` ([`Client::flush_deadline`]).
//!
//! [`Host::new`] without a signal pipe, on given descriptors, is the
//! in-process test seam: the unit tests run the same loop on pipes and a
//! child they started themselves, which is where coverage of this file comes
//! from.

use crate::journal::{Cursor, Journal};
use crate::protocol::{
    ChildExit, ClientMessage, ErrorCode, HostMessage, Info, InputOutcome, MAX_FRAME, Malformed,
    PROTOCOL_VERSION, RawFrame, StdinState, Stream, decode_client, encode_host, lifecycle,
    split_frame,
};
use crate::tunables::{
    EXIT_DRAIN_BYTES, EXIT_DRAIN_TIME, GOODBYE_FLUSH, HELLO_TIMEOUT, INPUT_COST, MAX_BEFORE_HELLO,
    MAX_PENDING_CONNECTIONS, MAX_PENDING_INPUT, OUTGOING_HIGH_WATER,
};
use std::collections::VecDeque;
use std::io;
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How much output one loop iteration reads from each pipe before serving
/// the rest.
const READ_BUDGET: usize = 1024 * 1024;
/// How much one read from an output pipe takes at most: the size of the
/// host's one read buffer ([`Host::read_buf`]).
const READ_CHUNK: usize = 64 * 1024;
/// How much of what the client sent the host buffers: one maximum frame,
/// its length field included. A client whose frames are held back can fill
/// it, and is then not read until they can be acted on; below it, the
/// socket is always read, so a close is noticed. The contract promises only
/// the lower side, that a whole frame always fits (CONTRACT.md, "Input");
/// the limit itself is this build's (INTERNALS.md, R-1V0H3).
const RECEIVE_LIMIT: usize = MAX_FRAME + 4;
/// How long the host stops polling its listener after `accept` failed for
/// want of descriptors. The connection stays queued and the listener stays
/// readable, so polling it at once again would spin a CPU until a
/// descriptor frees up.
const ACCEPT_PAUSE: Duration = Duration::from_millis(100);

/// What a host is given to serve.
///
/// The initial checkpoint is not part of it: [`Host::new`] takes that by
/// value and moves it into the journal, so a host spawned with a large one
/// keeps a single copy for its whole life rather than one here as well.
pub(crate) struct Setup {
    pub(crate) listener: OwnedFd,
    pub(crate) socket: PathBuf,
    /// The file `listen` bound at `socket`: what the host removes when it
    /// ends, and only if that file is still there.
    pub(crate) socket_file: SocketFile,
    /// The write end of the child's stdin pipe, non-blocking.
    pub(crate) stdin: OwnedFd,
    /// The read ends of the child's stdout and stderr pipes, non-blocking.
    pub(crate) stdout: OwnedFd,
    pub(crate) stderr: OwnedFd,
    pub(crate) child: u32,
    pub(crate) journal_cap: u64,
    pub(crate) tag: Vec<u8>,
}

/// Why `run` returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ended {
    Shutdown,
    Terminated,
}

/// One outgoing frame and how much of it was written.
struct Outgoing {
    bytes: Vec<u8>,
    written: usize,
    /// Whether this is the connection's `Welcome`. Until it is written,
    /// nothing may drop it: every other frame a client gets assumes the
    /// version it names, a `Goodbye` or `Error` included.
    welcome: bool,
}

/// A connection that has not sent its `Hello` yet.
struct Pending {
    fd: OwnedFd,
    buf: Vec<u8>,
    deadline: Instant,
}

/// One accepted `Input` and how much of it reached the stdin pipe so far.
struct InputSegment {
    data: Vec<u8>,
    written: usize,
    /// Its end in the host-lifetime input stream: what its `InputAck`
    /// carries.
    end: u64,
    /// The connection that sent it ([`Client::id`]). Only that connection
    /// is acknowledged, and only while it is still the client.
    connection: u64,
}

/// The connected client.
struct Client {
    /// Which connection this is, unique for the host's life: what tells an
    /// accepted `Input`'s acknowledgement whether its sender is still the
    /// client.
    id: u64,
    fd: OwnedFd,
    version: u32,
    /// What the client sent and the host has not acted on yet: a partial
    /// frame, or the frames a bound holds back. Never more than
    /// [`RECEIVE_LIMIT`] bytes, but for the last read of a closed
    /// connection ([`Host::close_client`]).
    buf: Vec<u8>,
    outgoing: VecDeque<Outgoing>,
    /// The bytes of `outgoing` not written yet: the reply budget that
    /// [`OUTGOING_HIGH_WATER`] bounds, kept as a running total because it
    /// is checked before every frame.
    unsent: usize,
    /// The stream, from the connection's one `Read` on.
    cursor: Option<Cursor>,
    /// Set when the connection is gone and one of the `Input`s it sent did
    /// not fit under [`MAX_PENDING_INPUT`]: that one and every later
    /// `Input` from it are dropped without being accepted. A gone
    /// connection's frames are acted on whatever the bounds say (so a
    /// `Shutdown` behind held input is never lost), and without this its
    /// input could take pending input far past the bound; cutting it at
    /// one point, rather than skipping only what does not fit, keeps the
    /// written part of what it sent a prefix of it.
    input_cut: bool,
    /// Set by `Shutdown` or a refusal: nothing more is acted on, and the
    /// client is dropped once what is queued for it is written, or at
    /// `flush_deadline`.
    closing: bool,
    /// When a closing client is dropped whether or not its last frame
    /// (`Goodbye` or `Error`) is out: `GOODBYE_FLUSH` after it was queued.
    /// Without it, a client that stops reading would stay the client for
    /// good, and every newcomer without take-over would get `Busy`.
    flush_deadline: Option<Instant>,
    /// Set once the connection ended or failed, while what it sent is acted
    /// on for the last time: replies and acknowledgements go nowhere.
    gone: bool,
}

pub(crate) struct Host {
    listener: OwnedFd,
    socket: PathBuf,
    socket_file: SocketFile,
    child: u32,
    tag: Vec<u8>,
    /// The write end of the child's stdin; `None` once a write to it failed
    /// for good (no reader, or any other error than "try again"), after
    /// which every `Input` is discarded (CONTRACT.md, "Input").
    stdin: Option<OwnedFd>,
    /// Accepted input not yet resolved, from every connection, in the order
    /// it was accepted. It outlives the connection that sent it: only a
    /// broken stdin, an accepted `Shutdown` or the host's end discards it.
    input: VecDeque<InputSegment>,
    /// What `input` counts against [`MAX_PENDING_INPUT`]: each segment's
    /// unwritten bytes plus [`INPUT_COST`].
    input_cost: usize,
    /// Input bytes accepted since spawn: the end of the input stream, and
    /// the position the next accepted `Input` starts at.
    input_accepted: u64,
    /// Input bytes written to stdin since spawn, always at most
    /// `input_accepted`, and frozen once stdin is closed.
    input_written: u64,
    /// The id the next client gets ([`Client::id`]).
    next_connection: u64,
    /// The buffer pipe reads go through, allocated once: a host that reads
    /// a few bytes at a time for weeks would otherwise allocate one per
    /// read.
    read_buf: Box<[u8]>,
    /// The read ends of the child's stdout and stderr; each `None` from its
    /// end of file (or a read error) on. End of output is both `None`.
    stdout: Option<OwnedFd>,
    stderr: Option<OwnedFd>,
    journal: Journal,
    signals: Option<OwnedFd>,
    pending: VecDeque<Pending>,
    client: Option<Client>,
    child_exit: Option<ChildExit>,
    /// Set from the child's reaping until its exit is journaled: the exit,
    /// the drain's deadline, and the output bytes read since the reaping.
    draining: Option<(ChildExit, Instant, usize)>,
    /// Set when `accept` ran out of descriptors: the listener is not polled
    /// until then ([`ACCEPT_PAUSE`]).
    accept_paused_until: Option<Instant>,
    /// Set when told to stop; `run` returns it.
    ended: Option<Ended>,
}

/// The write end of the signal pipe, for the handlers.
static SIGNAL_PIPE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
/// Set by the SIGTERM handler.
static TERMINATED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The handler for SIGTERM and SIGCHLD: note a SIGTERM, then wake the loop
/// through the signal pipe. The pipe is what closes the window between the
/// loop's last look at its state and its entry into `poll`, where a signal
/// that only interrupted a system call would go unnoticed until the next
/// event.
///
/// It leaves `errno` as it found it: the handler can run between any system
/// call of the loop and its caller's look at `errno`, and its own `write`
/// sets `errno` when it fails (on a full pipe, which already wakes the
/// loop, so the failure itself loses nothing).
extern "C" fn on_signal(signal: libc::c_int) {
    // SAFETY: the calling thread's errno location, valid for its lifetime.
    let errno = unsafe { crate::spawn::errno_location() };
    // SAFETY: as above.
    let saved = unsafe { *errno };
    if signal == libc::SIGTERM {
        TERMINATED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    let fd = SIGNAL_PIPE.load(std::sync::atomic::Ordering::SeqCst);
    if fd >= 0 {
        // SAFETY: write is async-signal-safe.
        unsafe { libc::write(fd, [0u8].as_ptr().cast(), 1) };
    }
    // SAFETY: as above.
    unsafe { *errno = saved };
}

/// Whether a SIGTERM has arrived since the handlers were installed. The
/// start checks it before it starts the child and before it reports
/// readiness, so that a SIGTERM during the start fails the start rather
/// than starting a child for a host that is about to end (CONTRACT.md,
/// "Start and readiness").
pub(crate) fn terminated() -> bool {
    TERMINATED.load(std::sync::atomic::Ordering::SeqCst)
}

impl Host {
    /// A host serving `setup`. `signals` is the read end of the signal pipe
    /// from [`install_signal_handlers`], which a real host installs before
    /// it starts its child (so the child's exit can never come before the
    /// handler); without it, the loop instead polls for the child's exit,
    /// for in-process tests. `initial_checkpoint` moves into the journal.
    pub(crate) fn new(
        setup: Setup,
        initial_checkpoint: Option<Vec<u8>>,
        signals: Option<OwnedFd>,
    ) -> Self {
        let Setup {
            listener,
            socket,
            socket_file,
            stdin,
            stdout,
            stderr,
            child,
            journal_cap,
            tag,
        } = setup;
        Self {
            listener,
            socket,
            socket_file,
            child,
            tag,
            stdin: Some(stdin),
            input: VecDeque::new(),
            input_cost: 0,
            input_accepted: 0,
            input_written: 0,
            next_connection: 0,
            read_buf: vec![0u8; READ_CHUNK].into_boxed_slice(),
            stdout: Some(stdout),
            stderr: Some(stderr),
            journal: Journal::new(journal_cap, initial_checkpoint),
            signals,
            pending: VecDeque::new(),
            client: None,
            child_exit: None,
            draining: None,
            accept_paused_until: None,
            ended: None,
        }
    }

    /// End a host whose readiness could not be reported, before it served
    /// anything: kill and reap its child as a failed start does, and remove
    /// its socket file, if it is still the one this host bound (CONTRACT.md,
    /// "Start and readiness").
    pub(crate) fn abandon(self) {
        crate::spawn::kill_child_group(self.child);
        remove_socket(&self.socket, self.socket_file);
    }

    /// Serve until `Shutdown` or SIGTERM, then hang up the child, and
    /// remove the socket file if it is still the one this host bound
    /// (CONTRACT.md, "Ending").
    pub(crate) fn run(mut self) -> Ended {
        loop {
            if let Some(ended) = self.step() {
                self.hang_up();
                remove_socket(&self.socket, self.socket_file);
                return ended;
            }
        }
    }

    /// Close the host's ends of the child's pipes, which gives the child
    /// end of file on stdin and `EPIPE` on its next write to stdout or
    /// stderr, and send SIGHUP to the child's process group while the child
    /// is not reaped: the pipe analogue of the hangup a terminal host's
    /// child gets when its pty closes. The signal reaches a program that
    /// ignores end of file on stdin (one waiting on something else, say);
    /// one that also ignores SIGHUP is the client's to end, by its own
    /// process-cleanup rules (CONTRACT.md, "Relation to the terminal host").
    ///
    /// Only while the child is not reaped: until then its pid, and so its
    /// process group id, cannot belong to anything else, while after it the
    /// group may be gone and its number reused. Pending input goes with the
    /// pipes, unacknowledged (after `Shutdown` there is none left: that
    /// dropped it already).
    fn hang_up(&mut self) {
        self.stdin = None;
        self.input.clear();
        self.stdout = None;
        self.stderr = None;
        if self.child_exit.is_none() {
            // SAFETY: signalling the child's process group, whose leader
            // is this host's unreaped child.
            unsafe { libc::kill(-(self.child as libc::pid_t), libc::SIGHUP) };
        }
    }

    /// One iteration: poll, then serve whatever is ready. Returns why the
    /// host ended, once it has.
    pub(crate) fn step(&mut self) -> Option<Ended> {
        if terminated() && self.signals.is_some() {
            return Some(Ended::Terminated);
        }
        // A closing client whose last frame did not go out in time is
        // dropped; after `Shutdown`, that is also what ends the host.
        if self.client.as_ref().is_some_and(|client| {
            client
                .flush_deadline
                .is_some_and(|deadline| Instant::now() >= deadline)
        }) {
            self.drop_client();
        }
        if let Some(ended) = self.ended
            && self
                .client
                .as_ref()
                .is_none_or(|client| client.outgoing.is_empty())
        {
            return Some(ended);
        }
        self.refill_outgoing();
        let mut fds = Vec::new();
        if self
            .accept_paused_until
            .is_some_and(|until| Instant::now() >= until)
        {
            self.accept_paused_until = None;
        }
        // After `Shutdown` the host takes no new connection: it only flushes
        // `Goodbye` to the client that asked. Nor does it while accepting is
        // paused for want of descriptors.
        let listener = (self.ended.is_none() && self.accept_paused_until.is_none())
            .then(|| push(&mut fds, self.listener.as_raw_fd(), libc::POLLIN));
        let signals = self
            .signals
            .as_ref()
            .map(|fd| push(&mut fds, fd.as_raw_fd(), libc::POLLIN));
        let stdout = self
            .stdout
            .as_ref()
            .map(|fd| push(&mut fds, fd.as_raw_fd(), libc::POLLIN));
        let stderr = self
            .stderr
            .as_ref()
            .map(|fd| push(&mut fds, fd.as_raw_fd(), libc::POLLIN));
        // The stdin pipe only while input waits for it, whether or not its
        // sender is still connected: an empty pipe is always writable, and
        // polling it then would spin.
        let stdin = self
            .stdin
            .as_ref()
            .filter(|_| !self.input.is_empty())
            .map(|fd| push(&mut fds, fd.as_raw_fd(), libc::POLLOUT));
        // A client with nothing to wait for is left out of the poll set
        // rather than polled with no events: what poll reports for such an
        // entry differs by platform (Linux still reports a hangup, macOS
        // reports nothing), and the host must behave the same on both.
        let client = self.client.as_ref().and_then(|client| {
            let events = client_events(client);
            (events != 0).then(|| push(&mut fds, client.fd.as_raw_fd(), events))
        });
        let pending: Vec<usize> = self
            .pending
            .iter()
            .map(|pending| push(&mut fds, pending.fd.as_raw_fd(), libc::POLLIN))
            .collect();
        let timeout = self.poll_timeout();
        // SAFETY: fds is a valid array of pollfd of the given length.
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout) };
        if ready == -1 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            // Nothing sensible to do but try again; poll on valid fds does
            // not fail persistently.
            return None;
        }
        let revents = |index: usize| fds[index].revents;
        if let Some(index) = signals
            && revents(index) != 0
        {
            self.drain_signal_pipe();
        }
        self.reap_child();
        let readable = libc::POLLIN | libc::POLLHUP | libc::POLLERR;
        if let Some(index) = stdout
            && revents(index) & readable != 0
        {
            self.read_output(Stream::Stdout);
        }
        if let Some(index) = stderr
            && revents(index) & readable != 0
        {
            self.read_output(Stream::Stderr);
        }
        // Any event on the stdin pipe means a write will say something: it
        // has room, or (`POLLERR` on Linux, `POLLHUP` elsewhere) it lost its
        // reader, which the write then reports as `EPIPE`.
        if let Some(index) = stdin
            && revents(index) != 0
        {
            self.write_input();
        }
        self.finish_drain();
        if let Some(index) = client {
            let events = revents(index);
            if events & libc::POLLOUT != 0 {
                self.write_client();
            }
            // A hangup or an error means the peer is gone (both directions
            // shut): read what it sent before, act on it, and drop it. A
            // plain end of stream shows up as a read of 0 instead.
            if events & (libc::POLLHUP | libc::POLLERR) != 0 {
                self.close_client();
            } else if events & libc::POLLIN != 0 {
                self.read_client();
            }
        }
        for (position, index) in pending.into_iter().enumerate().rev() {
            // A `Shutdown` acted on just now (from a connection promoted in
            // this loop) closed every waiting connection.
            if self.ended.is_some() {
                break;
            }
            if revents(index) != 0 {
                self.read_pending(position);
            }
        }
        self.expire_pending();
        if let Some(index) = listener
            && self.ended.is_none()
            && revents(index) & libc::POLLIN != 0
        {
            self.accept();
        }
        // Input that arrived this iteration may be writable at once.
        if !self.input.is_empty() {
            self.write_input();
        }
        // Frames that a bound held back in the client's buffer are acted on
        // once it no longer holds. They were read from the socket already,
        // so no socket event will ever announce them again; waiting for one
        // would leave a client that sent them waiting forever. This comes
        // after the last write to the stdin pipe and to the client in the
        // iteration (either may have released a bound, and a broken stdin
        // drops all pending input), so no held frame that could be acted on
        // is left for the next poll; whatever it queues brings its own
        // wakeup (the pipe becoming writable for input, the socket for
        // replies). An `Input` released here while stdin is closed is
        // resolved as it is accepted, so it needs no wakeup at all. Does
        // nothing while a bound still holds, the client is closing, or no
        // whole frame is buffered.
        self.act_on_buffered();
        // A read or new output this iteration may have given the client's
        // cursor something to send; queue it now, so the next poll waits
        // for the socket to take it rather than for some other event.
        self.refill_outgoing();
        None
    }

    fn poll_timeout(&self) -> libc::c_int {
        let now = Instant::now();
        let mut deadlines: Vec<Instant> = self
            .pending
            .iter()
            .map(|pending| pending.deadline)
            .collect();
        if let Some((_, deadline, _)) = self.draining {
            deadlines.push(deadline);
        }
        deadlines.extend(
            self.client
                .as_ref()
                .and_then(|client| client.flush_deadline),
        );
        deadlines.extend(self.accept_paused_until);
        // Rounded up: a deadline less than a millisecond away would
        // otherwise poll with 0, and return at once, until it has passed.
        let mut timeout = deadlines.into_iter().min().map(|deadline| {
            deadline
                .saturating_duration_since(now)
                .as_micros()
                .div_ceil(1000)
                .min(60_000) as libc::c_int
        });
        // Without a SIGCHLD wakeup, look for the child's exit now and then.
        if self.signals.is_none() && self.child_exit.is_none() {
            timeout = Some(timeout.map_or(20, |t| t.min(20)));
        }
        timeout.unwrap_or(-1)
    }

    fn drain_signal_pipe(&mut self) {
        let Some(fd) = &self.signals else { return };
        let mut buf = [0u8; 64];
        // SAFETY: reading into a valid buffer from a non-blocking pipe.
        while unsafe { libc::read(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
    }

    /// Reap the child if it exited, and start draining its last output.
    fn reap_child(&mut self) {
        if self.child_exit.is_some() {
            return;
        }
        let mut status = 0;
        // SAFETY: waitpid on this host's own child, non-blocking.
        let pid = unsafe { libc::waitpid(self.child as libc::pid_t, &mut status, libc::WNOHANG) };
        if pid != self.child as libc::pid_t {
            return;
        }
        let exit = if libc::WIFSIGNALED(status) {
            ChildExit::Signal(libc::WTERMSIG(status))
        } else {
            ChildExit::Code(libc::WEXITSTATUS(status))
        };
        self.child_exit = Some(exit);
        self.draining = Some((exit, Instant::now() + EXIT_DRAIN_TIME, 0));
        // Read what is already there now, so a child that wrote and exited
        // has its output before its exit.
        self.read_output(Stream::Stdout);
        self.read_output(Stream::Stderr);
    }

    /// Journal the exit once the output available at reaping is read from
    /// both pipes, or the drain's bounds are reached.
    fn finish_drain(&mut self) {
        if let Some((exit, deadline, bytes)) = self.draining
            && (!self.output_waiting() || Instant::now() >= deadline || bytes >= EXIT_DRAIN_BYTES)
        {
            self.journal.push_exit(exit);
            self.draining = None;
        }
    }

    /// Whether either output pipe has output ready right now.
    fn output_waiting(&self) -> bool {
        [&self.stdout, &self.stderr]
            .into_iter()
            .flatten()
            .any(|fd| {
                let mut poll = libc::pollfd {
                    fd: fd.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: one valid pollfd, no wait.
                unsafe { libc::poll(&mut poll, 1, 0) == 1 && poll.revents & libc::POLLIN != 0 }
            })
    }

    /// Read available output from `stream`'s pipe into the journal, up to
    /// the per-iteration budget. End of file (or a read error) closes that
    /// pipe and stops polling it; the other pipe is not affected. The end is
    /// journaled as a stream-closed record (CONTRACT.md, "Child exit and end
    /// of output"): a program that closes its stdout while it runs can say
    /// nothing more, and the client should know rather than wait.
    ///
    /// Every end is journaled, also one read after the child was reaped,
    /// rather than only those that come while the child may still run: the
    /// kernel closes an exiting child's pipes before the child can be
    /// reaped, so which of the two the host sees first is a race, and a
    /// record that depended on it would come and go with the timing.
    fn read_output(&mut self, stream: Stream) {
        let pipe = match stream {
            Stream::Stdout => &self.stdout,
            Stream::Stderr => &self.stderr,
        };
        let Some(fd) = pipe.as_ref().map(|fd| fd.as_raw_fd()) else {
            return;
        };
        let mut total = 0;
        let ended = loop {
            if total >= READ_BUDGET {
                break false;
            }
            let buf = &mut self.read_buf;
            // SAFETY: reading into a valid buffer from a non-blocking fd.
            let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
            if n > 0 {
                let n = n as usize;
                self.journal.push_output(stream, &self.read_buf[..n]);
                total += n;
                if let Some((_, _, bytes)) = &mut self.draining {
                    *bytes += n;
                }
                continue;
            }
            if n < 0 {
                match io::Error::last_os_error().raw_os_error() {
                    Some(libc::EAGAIN) => break false,
                    Some(libc::EINTR) => continue,
                    _ => {}
                }
            }
            // End of file: every holder of the write end closed it.
            break true;
        };
        if ended {
            match stream {
                Stream::Stdout => self.stdout = None,
                Stream::Stderr => self.stderr = None,
            }
            self.journal.push_stream_closed(stream);
        }
    }

    /// Drop all pending input, each `Input` acknowledged as discarded to
    /// its sender if that is still the client (CONTRACT.md, "Input"). Bytes
    /// of a partly written `Input` that reached the pipe stay counted in
    /// `input_written`. The pending cost returns to zero, which is what lets
    /// held `Input`s in.
    fn discard_input(&mut self) {
        while let Some(segment) = self.input.pop_front() {
            self.resolve(segment);
        }
    }

    /// Write pending input to the child's stdin pipe, in order, as far as
    /// the pipe takes it, and acknowledge each `Input` this wrote in full.
    ///
    /// A write that fails for good (`EPIPE` when nothing holds the read end
    /// any more, or any error but "try again") closes the host's end and
    /// discards everything pending; every later `Input` is discarded as it
    /// is accepted, since no write will ever succeed again.
    ///
    /// Writes nothing once the host is ending: `Shutdown` is the stdin
    /// cutoff (CONTRACT.md, "Input").
    fn write_input(&mut self) {
        if self.ended.is_some() {
            return;
        }
        let Some(stdin) = self.stdin.as_ref().map(|fd| fd.as_raw_fd()) else {
            self.discard_input();
            return;
        };
        while let Some(segment) = self.input.front_mut() {
            let rest = &segment.data[segment.written..];
            // SAFETY: writing from a valid buffer to a non-blocking fd.
            let n = unsafe { libc::write(stdin, rest.as_ptr().cast(), rest.len()) };
            if n < 0 {
                match io::Error::last_os_error().raw_os_error() {
                    Some(libc::EAGAIN) | Some(libc::EINTR) => break,
                    _ => {
                        self.stdin = None;
                        self.discard_input();
                        return;
                    }
                }
            }
            let n = n as usize;
            segment.written += n;
            self.input_cost -= n;
            self.input_written += n as u64;
            if segment.written < segment.data.len() {
                break;
            }
            let segment = self.input.pop_front().expect("the front was there");
            self.resolve(segment);
        }
    }

    /// Accept one `Input` from the client: it takes the next stretch of
    /// input positions and is queued for stdin, or, when stdin is already
    /// closed, resolved as discarded at once. Resolving it here matters:
    /// with stdin closed nothing polls the pipe, so a queued `Input` would
    /// wait for a wakeup that never comes.
    fn accept_input(&mut self, connection: u64, data: Vec<u8>) {
        self.input_accepted += data.len() as u64;
        let segment = InputSegment {
            end: self.input_accepted,
            data,
            written: 0,
            connection,
        };
        self.input_cost += segment.data.len() + INPUT_COST;
        if self.stdin.is_none() {
            self.resolve(segment);
        } else {
            self.input.push_back(segment);
        }
    }

    /// Account for one `Input` leaving the pending queue, written whole or
    /// not, and acknowledge it to its sender if that is still the client
    /// and may still be answered.
    fn resolve(&mut self, segment: InputSegment) {
        let unwritten = segment.data.len() - segment.written;
        self.input_cost -= unwritten + INPUT_COST;
        let outcome = if unwritten == 0 {
            InputOutcome::Written
        } else {
            InputOutcome::Discarded
        };
        if let Some(client) = &mut self.client
            && client.id == segment.connection
            && !client.closing
        {
            queue(
                client,
                &HostMessage::InputAck {
                    end: segment.end,
                    outcome,
                },
            );
        }
    }

    /// Move records from the client's cursor into its outgoing queue while
    /// less than [`OUTGOING_HIGH_WATER`] waits unsent, so the queue holds
    /// at most that plus one frame however far the client lags.
    fn refill_outgoing(&mut self) {
        let Some(client) = &mut self.client else {
            return;
        };
        let Some(cursor) = &mut client.cursor else {
            return;
        };
        while client.unsent < OUTGOING_HIGH_WATER {
            let Some(message) = self.journal.next(cursor) else {
                break;
            };
            let bytes = encode_host(&message);
            client.unsent += bytes.len();
            client.outgoing.push_back(Outgoing {
                bytes,
                written: 0,
                welcome: false,
            });
        }
    }

    /// Write queued frames as far as the socket takes them. A failed write
    /// closes the client the way an end of stream does: what it sent before
    /// is still acted on.
    fn write_client(&mut self) {
        let Some(client) = &mut self.client else {
            return;
        };
        while let Some(out) = client.outgoing.front_mut() {
            let rest = &out.bytes[out.written..];
            match send(client.fd.as_raw_fd(), rest) {
                Ok(n) => {
                    out.written += n;
                    client.unsent -= n;
                    if out.written < out.bytes.len() {
                        return;
                    }
                    client.outgoing.pop_front();
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) =>
                {
                    return;
                }
                Err(_) => {
                    self.close_client();
                    return;
                }
            }
        }
        if self
            .client
            .as_ref()
            .is_some_and(|client| client.closing && client.outgoing.is_empty())
        {
            self.drop_client();
        }
    }

    /// Read what the client sent, up to [`RECEIVE_LIMIT`] buffered, and act
    /// on what the bounds let through; at end of stream, close it.
    fn read_client(&mut self) {
        let Some(client) = &mut self.client else {
            return;
        };
        if receive(client.fd.as_raw_fd(), &mut client.buf, RECEIVE_LIMIT) == Received::Ended {
            self.close_client();
            return;
        }
        self.act_on_buffered();
    }

    /// The client's connection ended or failed: act on every whole frame it
    /// sent, then drop it.
    ///
    /// Frames already buffered and what the socket still holds are acted on
    /// in order, ignoring both bounds that would otherwise hold them back,
    /// but for one: `Input` among them is accepted only until the first that
    /// does not fit under `MAX_PENDING_INPUT` ([`Client::input_cut`]).
    /// Input already accepted stays pending and is written as usual; only
    /// its acknowledgements go nowhere, like the replies, which are not
    /// queued (nobody will read them). A `Shutdown` among the frames
    /// therefore always ends the host, wherever it sat behind held input.
    /// One read of at most [`RECEIVE_LIMIT`] more bytes takes in what the
    /// socket holds: a closed peer cannot add to that, and it is far less,
    /// but one whose write side is still open (it shut down only its
    /// reading) could keep a loop that read to the end here for as long as it
    /// writes.
    ///
    /// All of this is this build's accounting (INTERNALS.md, R-1V0H3), more
    /// than the contract asks: it promises only that a version-1 `Hello`
    /// with take-over and a `Shutdown` sent just before a close end the
    /// host, that accepted input stays, and that an `Input` accepted here
    /// follows everything the connection sent before it, which acting in
    /// order gives (CONTRACT.md, "Connections and version negotiation").
    fn close_client(&mut self) {
        let Some(client) = &mut self.client else {
            return;
        };
        client.gone = true;
        client.outgoing.clear();
        client.unsent = 0;
        // What is buffered first: that leaves at most a partial frame, so the
        // one read after it holds at most two maximum frames in all.
        self.act_on_buffered();
        if let Some(client) = &mut self.client
            && !client.closing
        {
            let limit = client.buf.len() + RECEIVE_LIMIT;
            receive(client.fd.as_raw_fd(), &mut client.buf, limit);
            self.act_on_buffered();
        }
        self.drop_client();
    }

    /// Act on one message from the client.
    fn handle(&mut self, message: ClientMessage) {
        let Some(client) = &mut self.client else {
            return;
        };
        match message {
            ClientMessage::Hello { .. } => {
                self.refuse_client(ErrorCode::NotAllowed, "Hello after Welcome");
            }
            ClientMessage::Info => {
                let info = HostMessage::InfoReply(Info {
                    host_pid: std::process::id(),
                    child_pid: self.child,
                    // The reaped status at once, even while the exit record
                    // still waits for the last output: a reaped pid can be
                    // reused, so a client that signals the child's group
                    // learns of the reap as soon as the host knows it.
                    child_exit: self.child_exit,
                    checkpoint_seq: self.journal.checkpoint_seq(),
                    checkpoint_offset: self.journal.checkpoint_offset(),
                    tail_start: self.journal.tail_start(),
                    end: self.journal.end(),
                    input_accepted: self.input_accepted,
                    input_written: self.input_written,
                    stdin: if self.stdin.is_some() {
                        StdinState::Open
                    } else {
                        StdinState::Closed
                    },
                    tag: self.tag.clone(),
                });
                queue(client, &info);
            }
            ClientMessage::Read(_) if client.cursor.is_some() => {
                // One stream per connection: a client re-reads by
                // reconnecting, so nothing has to mark where a second stream
                // would start among records already in the socket.
                self.refuse_client(ErrorCode::NotAllowed, "a second Read");
            }
            ClientMessage::Read(offset) => {
                client.cursor = Some(self.journal.read(offset));
            }
            ClientMessage::Checkpoint { offset, blob } => {
                let reply = match self.journal.accept_checkpoint(offset, blob) {
                    Ok(seq) => HostMessage::CheckpointAccepted { seq, offset },
                    Err(reason) => HostMessage::CheckpointRejected { offset, reason },
                };
                queue(client, &reply);
            }
            // A closed connection's frames bypass the pending-input bound,
            // so its input is cut at the first `Input` that does not fit,
            // and nothing after that one is accepted either.
            ClientMessage::Input(_) if client.input_cut => {}
            ClientMessage::Input(data)
                if client.gone && self.input_cost + data.len() + INPUT_COST > MAX_PENDING_INPUT =>
            {
                client.input_cut = true;
            }
            ClientMessage::Input(data) => {
                let connection = client.id;
                self.accept_input(connection, data);
            }
            ClientMessage::Shutdown => {
                // `Goodbye` goes out next, after at most the frame being
                // written (CONTRACT.md, "Ending").
                end_connection(client, &HostMessage::Goodbye);
                // Shutdown is the stdin cutoff: input not yet handed to the
                // pipe is dropped now, unacknowledged (the client is
                // closing), and `write_input` writes nothing more. Without
                // this the host would go on feeding the child for as long as
                // `Goodbye` takes to flush, so what reached it after a
                // Shutdown would depend on how fast the client read. Stdin
                // itself stays open until the hangup closes every pipe at
                // once: closing it here could let the child exit and be
                // reaped first, and the hangup is sent only to an unreaped
                // child's group.
                self.input.clear();
                self.input_cost = 0;
                // From here on only `Goodbye` is flushed, for at most
                // GOODBYE_FLUSH: no connection waiting for its Hello may
                // still become the client.
                self.pending.clear();
                self.ended = Some(Ended::Shutdown);
            }
        }
    }

    /// Send the client an error and close it once the error is out, or at
    /// its flush deadline (CONTRACT.md, "Host messages").
    ///
    /// Ends the connection as `Shutdown` does, but for the host: a frame
    /// already partly written is finished first, since cutting it would
    /// break the framing of the `Error` after it, and so is a `Welcome` not
    /// written yet; everything else not yet started is dropped. Input the
    /// client sent and the host accepted stays pending and is written, but
    /// no `InputAck` follows the `Error`.
    fn refuse_client(&mut self, code: ErrorCode, message: &str) {
        let Some(client) = &mut self.client else {
            return;
        };
        end_connection(
            client,
            &HostMessage::Error {
                code,
                message: message.into(),
            },
        );
    }

    fn drop_client(&mut self) {
        self.client = None;
    }

    /// Accept the connections waiting on the listener, at most
    /// `MAX_PENDING_CONNECTIONS` per iteration. Peers that connect as fast
    /// as the host accepts could otherwise keep this loop from ever
    /// returning to the pipes, the client or a SIGTERM; whatever is left
    /// stays in the listen queue, and the listener polls readable again. Out
    /// of descriptors or memory, the listener is left alone for
    /// [`ACCEPT_PAUSE`] instead.
    fn accept(&mut self) {
        for _ in 0..MAX_PENDING_CONNECTIONS {
            let fd = match accept_connection(self.listener.as_raw_fd()) {
                Ok(fd) => fd,
                Err(error) => {
                    // Out of descriptors or of kernel memory for the
                    // connection: either way it stays queued.
                    if matches!(
                        error.raw_os_error(),
                        Some(libc::EMFILE | libc::ENFILE | libc::ENOBUFS | libc::ENOMEM)
                    ) {
                        self.accept_paused_until = Some(Instant::now() + ACCEPT_PAUSE);
                    }
                    return;
                }
            };
            if !same_user(fd.as_raw_fd()) {
                continue;
            }
            if self.pending.len() >= MAX_PENDING_CONNECTIONS {
                self.pending.pop_front();
            }
            self.pending.push_back(Pending {
                fd,
                buf: Vec::new(),
                deadline: Instant::now() + HELLO_TIMEOUT,
            });
        }
    }

    fn expire_pending(&mut self) {
        let now = Instant::now();
        self.pending.retain(|pending| pending.deadline > now);
    }

    /// Read from a connection waiting for its `Hello`, and promote it once
    /// one arrives.
    ///
    /// At most [`MAX_BEFORE_HELLO`] bytes are read before the `Hello`: a
    /// `Hello` is 10 bytes in every version, so a connection that sent that
    /// much without a whole frame sent something else first and is closed,
    /// and none of the waiting connections costs more than that. What
    /// follows a `Hello` in the bytes read with it becomes the start of the
    /// client's buffer; the rest stays in the socket until the host reads it
    /// as the client's.
    ///
    /// A takeover closes the old client without a word: what it was sent in
    /// part stays cut short, the rest of its queue is dropped, and so is
    /// whatever it sent that was not acted on (CONTRACT.md, "Connections and
    /// version negotiation"). The input it sent that was accepted stays
    /// pending, ahead of the newcomer's, and counts against the newcomer's
    /// room under `MAX_PENDING_INPUT`.
    fn read_pending(&mut self, index: usize) {
        let pending = &mut self.pending[index];
        let outcome = receive(pending.fd.as_raw_fd(), &mut pending.buf, MAX_BEFORE_HELLO);
        let frame = match split_frame(&pending.buf, MAX_FRAME) {
            Ok(Some(frame)) => frame,
            Ok(None) => {
                // Closed before a whole frame, or no frame where a Hello
                // would have fit.
                if outcome != Received::Drained {
                    self.pending.remove(index);
                }
                return;
            }
            Err(_) => {
                self.pending.remove(index);
                return;
            }
        };
        let consumed = frame.consumed;
        // Before a version is agreed there is only the lifecycle codec, the
        // same in every version: a `Hello` is decoded alike whatever the
        // peer goes on to offer.
        let message = lifecycle::decode_client(frame);
        let pending = self.pending.remove(index).expect("index is valid");
        let (version, take_over) = match message {
            Ok(ClientMessage::Hello { version, take_over }) => (version, take_over),
            Ok(_) | Err(Malformed(_)) => return,
        };
        if version == 0 {
            let _ = send(
                pending.fd.as_raw_fd(),
                &lifecycle::error(ErrorCode::UnsupportedVersion, "version 0"),
            );
            return;
        }
        if self.client.is_some() && !take_over {
            let _ = send(pending.fd.as_raw_fd(), &lifecycle::busy());
            return;
        }
        self.drop_client();
        let version = version.min(PROTOCOL_VERSION);
        let id = self.next_connection;
        self.next_connection += 1;
        let mut client = Client {
            id,
            fd: pending.fd,
            version,
            buf: pending.buf[consumed..].to_vec(),
            outgoing: VecDeque::new(),
            unsent: 0,
            cursor: None,
            input_cut: false,
            closing: false,
            flush_deadline: None,
            gone: false,
        };
        queue(&mut client, &HostMessage::Welcome { version });
        self.client = Some(client);
        // Anything that followed the Hello in the same read, and the close
        // if one came with it.
        if outcome == Received::Ended {
            self.close_client();
        } else {
            self.act_on_buffered();
        }
    }

    /// Act on the whole frames buffered for the client, in order, without
    /// reading, until one is held back or none is left; then drop what was
    /// acted on from the buffer, once for the whole batch.
    ///
    /// A frame is held back, with everything after it, while more than
    /// [`OUTGOING_HIGH_WATER`] bytes wait unsent for the client (its replies
    /// would otherwise pile up without bound behind a client that does not
    /// read), and an `Input` is held while it does not fit under
    /// `MAX_PENDING_INPUT` with what is pending from every connection, each
    /// `Input` counting its data plus `INPUT_COST`. Neither holds once the
    /// connection is gone ([`Host::close_client`], which cuts its input
    /// instead). Nothing is acted on after `Shutdown` or a refusal.
    fn act_on_buffered(&mut self) {
        let mut at = 0;
        while let Some(client) = &mut self.client {
            if client.closing || (!client.gone && client.unsent > OUTGOING_HIGH_WATER) {
                break;
            }
            let frame = match split_frame(&client.buf[at..], MAX_FRAME) {
                Ok(Some(frame)) => frame,
                Ok(None) => break,
                Err(error) => {
                    self.refuse_client(ErrorCode::Malformed, &error.to_string());
                    break;
                }
            };
            let consumed = frame.consumed;
            match decode_from_client(frame, client.version) {
                Ok(ClientMessage::Input(data))
                    if !client.gone
                        && self.input_cost + data.len() + INPUT_COST > MAX_PENDING_INPUT =>
                {
                    break;
                }
                Ok(message) => {
                    at += consumed;
                    self.handle(message);
                }
                // Refused: nothing in the buffer is looked at again, so the
                // malformed frame may as well stay in it.
                Err(error) => {
                    self.refuse_client(ErrorCode::Malformed, &error.to_string());
                    break;
                }
            }
        }
        if let Some(client) = &mut self.client {
            client.buf.drain(..at);
        }
    }
}

/// Decode one frame from a client that negotiated `version`: `Hello` and
/// `Shutdown` with the fixed lifecycle codec, every other kind with that
/// version's data codec.
///
/// A choice, not a contract obligation: the stop client the contract
/// protects offers version 1, so its `Shutdown` would meet version 1's codec
/// either way (CONTRACT.md, "Relation to the terminal host"). Routing by
/// kind keeps one definition of the lifecycle bytes; a later version that
/// wants a `Shutdown` of its own for its own connections routes it there
/// instead.
fn decode_from_client(frame: RawFrame<'_>, version: u32) -> Result<ClientMessage, Malformed> {
    if lifecycle::is_client_kind(frame.kind) {
        lifecycle::decode_client(frame)
    } else {
        decode_client(frame, version)
    }
}

/// The events to poll the client for: its socket while its buffer has room
/// (also while frames are held, so that a close is noticed), and writable
/// while anything is queued for it. Both can be off at once, for a client
/// whose held frames fill its buffer while nothing is queued for it: one
/// that sent far more input than it may have unacknowledged. Such a client
/// is not polled at all until the program takes input, so its close goes
/// unnoticed until then (CONTRACT.md, "Input").
fn client_events(client: &Client) -> libc::c_short {
    let mut events = 0;
    if !client.closing && client.buf.len() < RECEIVE_LIMIT {
        events |= libc::POLLIN;
    }
    if !client.outgoing.is_empty() {
        events |= libc::POLLOUT;
    }
    events
}

/// Queue a reply for the client, counted against its reply budget. A client
/// whose connection is gone gets nothing queued.
///
/// Acknowledgements are queued here too, one per `Input`, outside the
/// [`OUTGOING_HIGH_WATER`] check that holds back other replies: they come
/// from the pipe taking input, not from a client message. Their number is
/// still bounded, by the `Input`s pending at once (at most
/// `MAX_PENDING_INPUT / (1 + INPUT_COST)`), since no new `Input` is
/// accepted while the queue is past the high-water mark (CONTRACT.md,
/// "Resource bounds").
fn queue(client: &mut Client, message: &HostMessage) {
    if client.gone {
        return;
    }
    let bytes = encode_host(message);
    client.unsent += bytes.len();
    client.outgoing.push_back(Outgoing {
        bytes,
        written: 0,
        welcome: matches!(message, HostMessage::Welcome { .. }),
    });
}

/// End the connection with `last` (`Goodbye` or `Error`): nothing more is
/// acted on, streamed or acknowledged, the frames not started are dropped,
/// `last` is queued after what is left, and it has `GOODBYE_FLUSH` to go
/// out (CONTRACT.md, "Ending" and "Host messages"). Accepted input stays
/// pending: it is the host's now, not the connection's.
fn end_connection(client: &mut Client, last: &HostMessage) {
    client.cursor = None;
    drop_unstarted(client);
    queue(client, last);
    client.closing = true;
    client.flush_deadline = Some(Instant::now() + GOODBYE_FLUSH);
}

/// Drop the frames queued for the client that it has not started to
/// receive, before an `Error` or `Goodbye` that must come next. A frame
/// already partly written stays (cutting it would break the framing of
/// what follows), and so does a `Welcome` not written yet: what follows
/// it assumes the version it names.
fn drop_unstarted(client: &mut Client) {
    client.outgoing.retain(|out| out.written > 0 || out.welcome);
    client.unsent = client
        .outgoing
        .iter()
        .map(|out| out.bytes.len() - out.written)
        .sum();
}

fn push(fds: &mut Vec<libc::pollfd>, fd: RawFd, events: libc::c_short) -> usize {
    fds.push(libc::pollfd {
        fd,
        events,
        revents: 0,
    });
    fds.len() - 1
}

/// Write without blocking and without SIGPIPE.
fn send(fd: RawFd, bytes: &[u8]) -> io::Result<usize> {
    #[cfg(target_os = "linux")]
    let flags = libc::MSG_NOSIGNAL;
    #[cfg(not(target_os = "linux"))]
    let flags = 0;
    // SAFETY: sending from a valid buffer on a socket descriptor.
    let n = unsafe { libc::send(fd, bytes.as_ptr().cast(), bytes.len(), flags) };
    if n < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(n as usize)
    }
}

/// How a [`receive`] call ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Received {
    /// The socket has nothing more right now.
    Drained,
    /// The buffer reached its limit; the socket may hold more.
    Full,
    /// End of stream, or the connection failed.
    Ended,
}

/// Read what the socket has into `buf` until `buf` holds `limit` bytes.
///
/// The limit is the whole bound on what one call keeps: a peer that refills
/// its socket as fast as the host drains it cannot make one call read more,
/// nor hold the loop here for longer than that takes. A `buf` already at the
/// limit is left as it is, without reading, so that is reported as `Full`
/// and not as the end of stream that might be waiting behind it.
fn receive(fd: RawFd, buf: &mut Vec<u8>, limit: usize) -> Received {
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let room = limit.saturating_sub(buf.len()).min(chunk.len());
        if room == 0 {
            return Received::Full;
        }
        // SAFETY: reading into a valid buffer from a non-blocking socket.
        let n = unsafe { libc::recv(fd, chunk.as_mut_ptr().cast(), room, 0) };
        if n > 0 {
            buf.extend_from_slice(&chunk[..n as usize]);
            continue;
        }
        if n == 0 {
            return Received::Ended;
        }
        match io::Error::last_os_error().kind() {
            io::ErrorKind::WouldBlock => return Received::Drained,
            io::ErrorKind::Interrupted => continue,
            _ => return Received::Ended,
        }
    }
}

/// Whether the peer on `fd` runs as this process's user. Linux and macOS
/// only, the platforms this crate supports, which both report peer
/// credentials.
fn same_user(fd: RawFd) -> bool {
    // SAFETY: geteuid has no preconditions.
    let me = unsafe { libc::geteuid() };
    #[cfg(target_os = "linux")]
    {
        let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        // SAFETY: SO_PEERCRED fills a ucred of the given size.
        let result = unsafe {
            libc::getsockopt(
                fd,
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                (&mut cred as *mut libc::ucred).cast(),
                &mut len,
            )
        };
        result == 0 && cred.uid == me
    }
    #[cfg(target_os = "macos")]
    {
        let (mut uid, mut gid) = (0, 0);
        // SAFETY: getpeereid fills two ids for a connected socket.
        unsafe { libc::getpeereid(fd, &mut uid, &mut gid) == 0 && uid == me }
    }
}

/// Accept one connection from `listener`, close-on-exec and non-blocking:
/// in one call on Linux (`accept4`), in three on macOS, which has no
/// `accept4`. A connection whose flags cannot be set is closed and reported
/// as `EAGAIN`, so the caller simply stops for this turn.
fn accept_connection(listener: RawFd) -> io::Result<OwnedFd> {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: accept4 on the listening socket with no address out.
        let fd = unsafe {
            libc::accept4(
                listener,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: accept4 returned a fresh descriptor.
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }
    #[cfg(not(target_os = "linux"))]
    {
        // SAFETY: accept on the listening socket with no address out.
        let fd = unsafe { libc::accept(listener, std::ptr::null_mut(), std::ptr::null_mut()) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: accept returned a fresh descriptor.
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        if crate::spawn::set_cloexec(fd.as_raw_fd()).is_err()
            || crate::spawn::set_nonblocking(fd.as_raw_fd()).is_err()
        {
            return Err(io::Error::from_raw_os_error(libc::EAGAIN));
        }
        Ok(fd)
    }
}

/// Which file a host's socket is: the device and inode of what `bind`
/// created at the socket path.
///
/// The host removes its socket file when it ends, but a path is only a
/// name: something else (a client that judged the host gone, say) may have
/// removed that file and bound a new socket there since, and removing that
/// one would leave its host unreachable for good. So the host remembers
/// which file it bound and removes only that one (CONTRACT.md, "Ending").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SocketFile {
    device: u64,
    inode: u64,
}

impl SocketFile {
    /// The file at `path` now (not following a symlink), if there is one.
    fn at(path: &Path) -> Option<Self> {
        use std::os::unix::fs::MetadataExt as _;
        let metadata = std::fs::symlink_metadata(path).ok()?;
        Some(Self {
            device: metadata.dev(),
            inode: metadata.ino(),
        })
    }
}

/// Remove the socket file at `path` if it is still `bound`, and leave
/// whatever else is there alone. (Between the check and the removal
/// something could still replace the file; no unlink call takes an
/// identity, and the window is two system calls wide.)
pub(crate) fn remove_socket(path: &Path, bound: SocketFile) {
    if SocketFile::at(path) == Some(bound) {
        let _ = std::fs::remove_file(path);
    }
}

/// Bind and listen on `socket`, which must not exist, and say which file
/// the bind created there.
pub(crate) fn listen(socket: &Path) -> Result<(OwnedFd, SocketFile), String> {
    let bytes = socket.as_os_str().as_bytes();
    // SAFETY: sockaddr_un is plain data.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    if bytes.len() >= address.sun_path.len() {
        return Err(format!(
            "{} is too long for a socket path",
            socket.display()
        ));
    }
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (slot, byte) in address.sun_path.iter_mut().zip(bytes) {
        *slot = *byte as libc::c_char;
    }
    // Close-on-exec from the start where the platform can (see
    // `crate::spawn::pipe` for why that matters even in a single-threaded
    // host); macOS sets the flags after.
    #[cfg(target_os = "linux")]
    let kind = libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK;
    #[cfg(not(target_os = "linux"))]
    let kind = libc::SOCK_STREAM;
    // SAFETY: socket with constant arguments.
    let fd = unsafe { libc::socket(libc::AF_UNIX, kind, 0) };
    if fd < 0 {
        return Err(format!("creating a socket: {}", io::Error::last_os_error()));
    }
    // SAFETY: socket returned a fresh descriptor.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    #[cfg(not(target_os = "linux"))]
    {
        crate::spawn::set_cloexec(fd.as_raw_fd())
            .map_err(|error| format!("configuring the socket: {error}"))?;
        crate::spawn::set_nonblocking(fd.as_raw_fd())
            .map_err(|error| format!("configuring the socket: {error}"))?;
    }
    // SAFETY: binding a valid sockaddr_un of the stated size.
    let bound = unsafe {
        libc::bind(
            fd.as_raw_fd(),
            (&address as *const libc::sockaddr_un).cast(),
            std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t,
        )
    };
    if bound != 0 {
        return Err(format!(
            "binding {}: {}",
            socket.display(),
            io::Error::last_os_error()
        ));
    }
    // Right after the bind, which is the only moment the file there is
    // known to be this socket's.
    let file = SocketFile::at(socket)
        .ok_or_else(|| format!("{} vanished as it was bound", socket.display()))?;
    // SAFETY: listen on a bound socket.
    if unsafe { libc::listen(fd.as_raw_fd(), 64) } != 0 {
        let error = io::Error::last_os_error();
        remove_socket(socket, file);
        return Err(format!("listening on {}: {error}", socket.display()));
    }
    Ok((fd, file))
}

/// Ignore SIGHUP, SIGINT and SIGPIPE; route SIGTERM and SIGCHLD to a
/// non-blocking self-pipe, and return its read end.
///
/// SIGPIPE matters more here than in the terminal host: a write to the
/// child's stdin pipe after the child closed it would otherwise kill the
/// host, where the contract says the input is discarded. Without the pipe
/// there would be no SIGTERM handling and no prompt reaping, so a host that
/// cannot make one does not start.
pub(crate) fn install_signal_handlers() -> Result<OwnedFd, String> {
    let (read, write) =
        crate::spawn::pipe().map_err(|error| format!("creating the signal pipe: {error}"))?;
    for fd in [&read, &write] {
        crate::spawn::set_nonblocking(fd.as_raw_fd())
            .map_err(|error| format!("configuring the signal pipe: {error}"))?;
    }
    SIGNAL_PIPE.store(write.as_raw_fd(), std::sync::atomic::Ordering::SeqCst);
    std::mem::forget(write);
    // SAFETY: installing handlers; on_signal is async-signal-safe.
    unsafe {
        for signal in [libc::SIGHUP, libc::SIGINT, libc::SIGPIPE] {
            libc::signal(signal, libc::SIG_IGN);
        }
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = on_signal as *const () as usize;
        action.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut action.sa_mask);
        libc::sigaction(libc::SIGTERM, &action, std::ptr::null_mut());
        action.sa_flags |= libc::SA_NOCLDSTOP;
        libc::sigaction(libc::SIGCHLD, &action, std::ptr::null_mut());
    }
    Ok(read)
}

/// In-process tests of the event loop: the same `Host` the daemon runs, on
/// pipes and a child started here, served from a thread while the test talks
/// to its socket (code in a daemonized host never reports coverage back),
/// plus tests of the helpers whose bounds a real-binary test cannot observe
/// exactly. The real-binary tests in `tests/` remain the behavioral spec.
///
/// Two harnesses: [`serve`] runs the host on a thread behind a real child
/// for whole sessions, and [`Stepped`] drives it one iteration at a time on
/// pipes the test holds the other ends of, for the bounds and the loop's
/// order, which only show between iterations. Most of the step-driven tests
/// are ports of the terminal host's, which pin the same connection,
/// queueing and bound code this file copies; the rest cover what differs
/// (the pipes, host-owned input, checkpoints, the stream tag).
///
/// A test whose setup rests on how one tunable compares with another value
/// asserts that comparison first, as a named premise. Those asserts are on
/// constants, and stay runtime asserts on purpose: a changed tunable then
/// fails the tests that depend on it, each saying which premise broke,
/// rather than failing the whole test build (a `const` assert) or failing
/// later with a symptom that looks like a bug.
#[cfg(test)]
#[allow(clippy::assertions_on_constants)]
mod tests {
    use super::*;
    use crate::protocol::{
        CheckpointRejection, MAX_CHECKPOINT, MAX_INPUT, Spawn, decode_host, encode_client,
    };
    use std::io::{Read as _, Write as _};
    use std::os::unix::net::UnixStream;

    /// How long a test waits for one thing before failing. Long, because
    /// the machine running the tests may be loaded; a correct host gets
    /// there in milliseconds.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// A host serving `argv` in this process, and its socket.
    struct InProcess {
        _dir: tempfile::TempDir,
        socket: PathBuf,
        thread: Option<std::thread::JoinHandle<Ended>>,
    }

    /// Start `argv` on fresh pipes and serve it from a thread of this
    /// process, with journal cap `cap` and the initial checkpoint `initial`.
    fn serve(argv: &[&str], cap: u64, initial: Option<Vec<u8>>) -> InProcess {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("h");
        let spawn = Spawn {
            argv: argv.iter().map(|a| a.as_bytes().to_vec()).collect(),
            cwd: b"/".to_vec(),
            env: vec![b"PATH=/usr/bin:/bin".to_vec(), b"LC_ALL=C".to_vec()],
            journal_cap: cap,
            tag: b"tag".to_vec(),
            initial_checkpoint: initial.clone(),
        };
        let (listener, socket_file) = listen(&socket).unwrap();
        let pipes = crate::spawn::open_pipes().unwrap();
        let (child, ends) =
            crate::spawn::spawn_child(pipes, crate::spawn::Prepared::new(&spawn).unwrap()).unwrap();
        let host = Host::new(
            Setup {
                listener,
                socket: socket.clone(),
                socket_file,
                stdin: ends.stdin,
                stdout: ends.stdout,
                stderr: ends.stderr,
                child,
                journal_cap: cap,
                tag: spawn.tag.clone(),
            },
            initial,
            None,
        );
        let thread = std::thread::spawn(move || host.run());
        InProcess {
            _dir: dir,
            socket,
            thread: Some(thread),
        }
    }

    impl InProcess {
        fn connect(&self, take_over: bool) -> Conn {
            let mut conn = Conn::raw(&self.socket);
            conn.send(&ClientMessage::Hello {
                version: 1,
                take_over,
            });
            assert_eq!(conn.recv(), HostMessage::Welcome { version: 1 });
            conn
        }

        /// Shut the host down and return why it ended.
        fn shutdown(mut self) -> Ended {
            let mut conn = self.connect(true);
            conn.send(&ClientMessage::Shutdown);
            conn.until(|m| matches!(m, HostMessage::Goodbye));
            self.thread.take().unwrap().join().unwrap()
        }
    }

    impl Drop for InProcess {
        /// A test that failed midway still ends its host thread, so the
        /// process can exit and the child's pipes close.
        fn drop(&mut self) {
            if let Some(thread) = self.thread.take() {
                if let Ok(mut stream) = UnixStream::connect(&self.socket) {
                    let _ = stream.write_all(&encode_client(&ClientMessage::Hello {
                        version: 1,
                        take_over: true,
                    }));
                    let _ = stream.write_all(&encode_client(&ClientMessage::Shutdown));
                }
                let _ = thread.join();
            }
        }
    }

    /// A blocking test client on a host's socket.
    struct Conn {
        stream: UnixStream,
        buf: Vec<u8>,
    }

    impl Conn {
        fn raw(socket: &Path) -> Self {
            let stream = UnixStream::connect(socket).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_millis(50)))
                .unwrap();
            Self {
                stream,
                buf: Vec::new(),
            }
        }
        fn send(&mut self, message: &ClientMessage) {
            self.stream.write_all(&encode_client(message)).unwrap();
        }
        /// The next message, or `None` at end of stream; fails the test
        /// after [`PATIENCE`] without either.
        fn try_recv(&mut self) -> Option<HostMessage> {
            let deadline = Instant::now() + PATIENCE;
            loop {
                if let Some(frame) = split_frame(&self.buf, MAX_FRAME).unwrap() {
                    let message = decode_host(frame, 1).unwrap();
                    let consumed = frame.consumed;
                    self.buf.drain(..consumed);
                    return Some(message);
                }
                assert!(Instant::now() < deadline, "no message in time");
                let mut chunk = [0u8; 65536];
                match self.stream.read(&mut chunk) {
                    Ok(0) => return None,
                    Ok(n) => self.buf.extend_from_slice(&chunk[..n]),
                    Err(e)
                        if matches!(
                            e.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                        ) => {}
                    Err(_) => return None,
                }
            }
        }
        fn recv(&mut self) -> HostMessage {
            self.try_recv().expect("connection closed")
        }
        /// The next message if one arrives within the read timeout, for a
        /// test that steps the host itself between reads; `None` if none
        /// did yet (or the connection ended).
        fn poll(&mut self) -> Option<HostMessage> {
            loop {
                if let Some(frame) = split_frame(&self.buf, MAX_FRAME).unwrap() {
                    let message = decode_host(frame, 1).unwrap();
                    let consumed = frame.consumed;
                    self.buf.drain(..consumed);
                    return Some(message);
                }
                let mut chunk = [0u8; 65536];
                match self.stream.read(&mut chunk) {
                    Ok(n) if n > 0 => self.buf.extend_from_slice(&chunk[..n]),
                    _ => return None,
                }
            }
        }
        /// The first message matching `predicate`, skipping others, within
        /// one deadline for the whole wait: a host that keeps sending
        /// something else must fail the test, not hold it.
        fn until(&mut self, mut predicate: impl FnMut(&HostMessage) -> bool) -> HostMessage {
            let deadline = Instant::now() + PATIENCE;
            loop {
                assert!(Instant::now() < deadline, "no matching message in time");
                let message = self.recv();
                if predicate(&message) {
                    return message;
                }
            }
        }
        /// Output from `stream` until `pattern` appears in it, within one
        /// deadline and at most 16 MiB of output.
        fn output_until(&mut self, stream: Stream, pattern: &str) -> String {
            let deadline = Instant::now() + PATIENCE;
            let mut text = Vec::new();
            while !String::from_utf8_lossy(&text).contains(pattern) {
                assert!(
                    Instant::now() < deadline && text.len() <= 16 << 20,
                    "{pattern:?} never appeared in {} bytes of output",
                    text.len()
                );
                if let HostMessage::Output {
                    stream: from, data, ..
                } = self.recv()
                    && from == stream
                {
                    text.extend(data);
                }
            }
            String::from_utf8_lossy(&text).into_owned()
        }
        fn info(&mut self) -> Info {
            self.send(&ClientMessage::Info);
            match self.until(|m| matches!(m, HostMessage::InfoReply(_))) {
                HostMessage::InfoReply(info) => info,
                _ => unreachable!(),
            }
        }
    }

    /// The loop serves a whole session in-process: input and its answer on
    /// both pipes with acknowledgements, the child's exit, Info, a
    /// checkpoint and a fresh read from it on a new connection, input after
    /// the child's stdin is gone, and Shutdown.
    ///
    /// Why: one walk through every message, run where coverage can see it.
    /// Spec: as for the real-binary tests in `tests/host_lifecycle.rs`; in
    /// particular the answer printed to stderr arrives tagged as stderr, and
    /// input after the child exited is acknowledged as discarded.
    #[test]
    fn a_whole_session_in_process() {
        let host = serve(
            &[
                "/bin/sh",
                "-c",
                "echo ready; read line; echo got:$line >&2; exit 5",
            ],
            1 << 20,
            None,
        );
        let mut conn = host.connect(false);
        conn.send(&ClientMessage::Read(0));
        conn.output_until(Stream::Stdout, "ready");
        conn.send(&ClientMessage::Input(b"hello\n".to_vec()));
        assert_eq!(
            conn.until(|m| matches!(m, HostMessage::InputAck { .. })),
            HostMessage::InputAck {
                end: 6,
                outcome: InputOutcome::Written
            }
        );
        conn.output_until(Stream::Stderr, "got:hello");
        let exit = conn.until(|m| matches!(m, HostMessage::Exited { .. }));
        assert!(matches!(
            exit,
            HostMessage::Exited {
                exit: ChildExit::Code(5),
                ..
            }
        ));
        let info = conn.info();
        assert_eq!(info.child_exit, Some(ChildExit::Code(5)));
        assert_eq!(info.tag, b"tag");
        assert_eq!((info.input_accepted, info.input_written), (6, 6));
        assert_eq!(info.checkpoint_seq, 0, "no checkpoint stored yet");
        conn.send(&ClientMessage::Checkpoint {
            offset: info.end,
            blob: b"state".to_vec(),
        });
        assert_eq!(
            conn.until(|m| matches!(
                m,
                HostMessage::CheckpointAccepted { .. } | HostMessage::CheckpointRejected { .. }
            )),
            HostMessage::CheckpointAccepted {
                seq: 1,
                offset: info.end
            }
        );
        conn.send(&ClientMessage::Checkpoint {
            offset: 0,
            blob: vec![],
        });
        assert!(matches!(
            conn.until(|m| matches!(m, HostMessage::CheckpointRejected { .. })),
            HostMessage::CheckpointRejected { .. }
        ));
        // A client re-reads by reconnecting: one Read per connection.
        drop(conn);
        let mut conn = host.connect(true);
        conn.send(&ClientMessage::Read(0));
        assert_eq!(
            conn.recv(),
            HostMessage::CheckpointRecord {
                seq: 1,
                offset: info.end,
                blob: b"state".to_vec()
            }
        );
        // The exit is still sent once to the new stream (the pipes' ends
        // may come before or after it, by the race between reaping the
        // child and reading the ends).
        assert!(matches!(
            conn.until(|m| matches!(m, HostMessage::Exited { .. })),
            HostMessage::Exited { .. }
        ));
        // Input after the child's stdin lost its reader is acknowledged as
        // discarded, at the next input position: positions run for the
        // host's life, not the connection's.
        conn.send(&ClientMessage::Input(b"x".to_vec()));
        assert_eq!(
            conn.until(|m| matches!(m, HostMessage::InputAck { .. })),
            HostMessage::InputAck {
                end: 7,
                outcome: InputOutcome::Discarded
            }
        );
        drop(conn);
        assert_eq!(host.shutdown(), Ended::Shutdown);
    }

    /// A `Checkpoint` whose blob is one byte over `MAX_CHECKPOINT` is
    /// answered with "too large" and the connection stays the client.
    ///
    /// Why: CONTRACT.md makes this the one exception to strict decoding
    /// ("Framing", "Checkpoints"): a client that overshoots the limit learns
    /// so from a rejection and carries on, rather than being cut off with an
    /// `Error` as for a malformed frame. The codec tests pin that such a
    /// frame decodes; this pins that the loop reads a frame that large whole
    /// and hands it to the journal rather than refusing the client. Spec: at
    /// offset 0 (valid for every other condition) the reply is
    /// `CheckpointRejected` with reason `TooLarge`; on the same connection an
    /// `Info` is then answered and shows no checkpoint stored, and a small
    /// checkpoint at offset 0 is accepted as number 1.
    #[test]
    fn an_oversized_checkpoint_is_rejected_on_an_open_connection() {
        let host = serve(&["/bin/sh", "-c", "read line"], 1 << 20, None);
        let mut conn = host.connect(false);
        conn.send(&ClientMessage::Checkpoint {
            offset: 0,
            blob: vec![b'c'; MAX_CHECKPOINT + 1],
        });
        assert_eq!(
            conn.recv(),
            HostMessage::CheckpointRejected {
                offset: 0,
                reason: CheckpointRejection::TooLarge
            }
        );
        let info = conn.info();
        assert_eq!(
            (info.checkpoint_seq, info.checkpoint_offset),
            (0, 0),
            "the rejection kept the journal as it was"
        );
        conn.send(&ClientMessage::Checkpoint {
            offset: 0,
            blob: b"state".to_vec(),
        });
        assert_eq!(
            conn.recv(),
            HostMessage::CheckpointAccepted { seq: 1, offset: 0 }
        );
        drop(conn);
        assert_eq!(host.shutdown(), Ended::Shutdown);
    }

    /// Busy, takeover, a version-0 hello, a frame before Hello, a malformed
    /// frame after Welcome, a terminal host's kind and a second Hello are
    /// each handled as CONTRACT.md says, in-process.
    ///
    /// Why: the connection state machine, where coverage can see it; and a
    /// client of the wrong kind of host must be refused, never misread.
    /// Spec: Busy then close without take_over; with it, the old client's
    /// stream ends with nothing more sent to it; version 0 gets
    /// UnsupportedVersion; a non-Hello first frame is closed; garbage, the
    /// terminal host's `Info` kind (0x11) and a repeated Hello get Error and
    /// close; frames sent with the Hello in one write are acted on.
    #[test]
    fn connection_rules_in_process() {
        let host = serve(&["/bin/cat"], 1 << 20, None);
        let mut first = host.connect(false);
        let mut busy = Conn::raw(&host.socket);
        busy.send(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        assert_eq!(busy.recv(), HostMessage::Busy);
        assert_eq!(busy.try_recv(), None);
        let mut zero = Conn::raw(&host.socket);
        zero.send(&ClientMessage::Hello {
            version: 0,
            take_over: true,
        });
        assert!(matches!(
            zero.recv(),
            HostMessage::Error {
                code: ErrorCode::UnsupportedVersion,
                ..
            }
        ));
        let mut not_hello = Conn::raw(&host.socket);
        not_hello.send(&ClientMessage::Info);
        assert_eq!(not_hello.try_recv(), None);
        let mut garbage = Conn::raw(&host.socket);
        garbage.stream.write_all(&[0, 0, 0, 0]).unwrap();
        assert_eq!(garbage.try_recv(), None);
        let mut second = host.connect(true);
        assert_eq!(first.try_recv(), None, "the old client's stream just ends");
        second.send(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        assert!(matches!(
            second.recv(),
            HostMessage::Error {
                code: ErrorCode::NotAllowed,
                ..
            }
        ));
        assert_eq!(second.try_recv(), None);
        for kind in [0x7e, 0x11] {
            let mut third = host.connect(true);
            third.stream.write_all(&[0, 0, 0, 1, kind]).unwrap();
            assert!(
                matches!(
                    third.recv(),
                    HostMessage::Error {
                        code: ErrorCode::Malformed,
                        ..
                    }
                ),
                "kind {kind:#x}"
            );
            assert_eq!(third.try_recv(), None);
        }
        let mut together = Conn::raw(&host.socket);
        let mut bytes = encode_client(&ClientMessage::Hello {
            version: 7,
            take_over: false,
        });
        bytes.extend(encode_client(&ClientMessage::Info));
        together.stream.write_all(&bytes).unwrap();
        assert_eq!(
            together.recv(),
            HostMessage::Welcome { version: 1 },
            "the lower version is used"
        );
        assert!(matches!(together.recv(), HostMessage::InfoReply(_)));
        drop(together);
        assert_eq!(host.shutdown(), Ended::Shutdown);
    }

    /// Trimming and the initial checkpoint, in-process: a host spawned with
    /// an initial checkpoint and a small cap sends the checkpoint, then a gap
    /// once output passed the cap.
    ///
    /// Why: the journal's read paths through the real loop. Spec: a fresh
    /// read starts with the initial checkpoint record at offset 0, then a
    /// gap from 0, then the retained output up to the last line.
    #[test]
    fn initial_checkpoint_and_trimming_in_process() {
        let host = serve(
            &[
                "/bin/sh",
                "-c",
                "i=0; while [ $i -lt 6000 ]; do echo padding-padding-$i; i=$((i+1)); done; echo finished",
            ],
            64 * 1024,
            Some(b"history".to_vec()),
        );
        let mut conn = host.connect(false);
        let deadline = Instant::now() + PATIENCE;
        while conn.info().child_exit.is_none() {
            assert!(Instant::now() < deadline);
            // sleep-ok: polling interval for the child's exit.
            std::thread::sleep(Duration::from_millis(20));
        }
        conn.send(&ClientMessage::Read(0));
        assert_eq!(
            conn.recv(),
            HostMessage::CheckpointRecord {
                seq: 1,
                offset: 0,
                blob: b"history".to_vec()
            }
        );
        assert!(matches!(conn.recv(), HostMessage::Gap { from: 0, .. }));
        conn.output_until(Stream::Stdout, "finished");
        drop(conn);
        assert_eq!(host.shutdown(), Ended::Shutdown);
    }

    /// A child that closes its stdin while it runs gets every later input
    /// discarded, and its output still arrives.
    ///
    /// Why: `EPIPE` on the stdin pipe is the one way the host learns that no
    /// input can ever be delivered (CONTRACT.md, "Input"); it must resolve
    /// the input it holds rather than keep it pending for good, and must not
    /// take the output down with it, since the two pipes are independent.
    /// Spec: with a child that closes its stdin, says so, and keeps running
    /// with nothing else holding the pipe, an `Input` is acknowledged as
    /// discarded at its end position, a second too at the next, and a line
    /// the child prints after that still arrives.
    #[test]
    fn input_to_a_closed_stdin_is_discarded_and_output_goes_on() {
        let dir = tempfile::tempdir().unwrap();
        let go = dir.path().join("go");
        let path = std::ffi::CString::new(go.as_os_str().as_bytes()).unwrap();
        // SAFETY: mkfifo with a valid NUL-terminated path.
        assert_eq!(
            unsafe { libc::mkfifo(path.as_ptr(), 0o600) },
            0,
            "fixture: a FIFO"
        );
        let script = format!(
            "exec 0<&-; echo closed; read x < '{}'; echo still-here; exec /bin/sleep 1000",
            go.display()
        );
        let host = serve(&["/bin/sh", "-c", &script], 1 << 20, None);
        let mut conn = host.connect(false);
        conn.send(&ClientMessage::Read(0));
        conn.output_until(Stream::Stdout, "closed");
        conn.send(&ClientMessage::Input(b"abc".to_vec()));
        assert_eq!(
            conn.until(|m| matches!(m, HostMessage::InputAck { .. })),
            HostMessage::InputAck {
                end: 3,
                outcome: InputOutcome::Discarded
            }
        );
        conn.send(&ClientMessage::Input(b"de".to_vec()));
        assert_eq!(
            conn.until(|m| matches!(m, HostMessage::InputAck { .. })),
            HostMessage::InputAck {
                end: 5,
                outcome: InputOutcome::Discarded
            }
        );
        std::fs::OpenOptions::new()
            .write(true)
            .open(&go)
            .unwrap()
            .write_all(b"\n")
            .unwrap();
        conn.output_until(Stream::Stdout, "still-here");
        let child = conn.info().child_pid;
        drop(conn);
        assert_eq!(host.shutdown(), Ended::Shutdown);
        // SAFETY: ending the test's own child, which ignores nothing but
        // has no reason to end on its own.
        unsafe { libc::kill(child as libc::pid_t, libc::SIGKILL) };
    }

    /// A client with no host around it, for tests of the queueing helpers.
    fn bare_client() -> Client {
        let (ours, _theirs) = UnixStream::pair().unwrap();
        Client {
            id: 0,
            fd: ours.into(),
            version: 1,
            buf: Vec::new(),
            outgoing: VecDeque::new(),
            unsent: 0,
            cursor: None,
            input_cut: false,
            closing: false,
            flush_deadline: None,
            gone: false,
        }
    }

    // ---- The step-driven harness ------------------------------------------
    //
    // The tests below drive a host one iteration at a time from the test
    // thread, on pipes and a child the test made itself (INTERNALS.md,
    // R-TWWZA), so that they can stop between iterations and look at the
    // host's state. Most are ports of the terminal host's step-driven tests,
    // which pin the same connection, queueing and bound code this file
    // copies; where the terminal host has a pty, these have the three pipes,
    // and the test plays the program by holding the pipes' other ends.

    /// A host on pipes this test holds the other ends of, driven one
    /// [`Host::step`] at a time from the test thread, so a test can stop
    /// between iterations and look at the host's state. Its "child" is a
    /// real child process, so the host's `waitpid` concerns a process of
    /// this test's own; the host never signals it, since `run` (whose end
    /// sends SIGHUP) is not called.
    struct Stepped {
        host: Host,
        _dir: tempfile::TempDir,
        socket: PathBuf,
        /// The read end of the child's stdin pipe: what decides whether
        /// the pipe takes input (read it) or breaks (drop it). Nobody reads
        /// it until [`Stepped::release_stdin`], so the pipe fills like that
        /// of a program that does not read its stdin.
        stdin: Option<OwnedFd>,
        /// Set by [`Stepped::release_stdin`]: from then on every
        /// [`Stepped::step`] first reads away whatever the stdin pipe holds,
        /// standing in for a program that reads its input again.
        draining_stdin: bool,
        /// The write end of the stdout pipe, kept open so the pipe does not
        /// end, and what a test writes to play the program's output. Absent
        /// when a file stands in for the pipe ([`output_file`]).
        stdout: Option<std::fs::File>,
        /// The write end of the stderr pipe, kept open so the pipe does not
        /// end.
        _stderr: OwnedFd,
        child: std::process::Child,
    }

    impl Stepped {
        /// A stepped host with an idle child, empty output pipes and a 1 MiB
        /// journal: the shape most tests need.
        fn new() -> Self {
            stepped_on(tempfile::tempdir().unwrap(), None, idle_child, 1 << 20)
        }
    }

    /// A stepped host whose socket is `h` in `dir`, serving the child that
    /// `child` starts, which must be a child of this process that nothing
    /// else waits for. Stdout is `stdout` when given (any descriptor the
    /// loop can poll and read, typically an [`output_file`]), else a fresh
    /// pipe; stdin and stderr are always fresh pipes.
    ///
    /// The child is started only after every step that can fail: until the
    /// returned [`Stepped`] owns it, nothing would kill and reap it, and a
    /// dropped `Child` does neither, so a setup panic after the spawn would
    /// leave a `/bin/sleep 1000` behind.
    fn stepped_on(
        dir: tempfile::TempDir,
        stdout: Option<OwnedFd>,
        child: impl FnOnce() -> std::process::Child,
        cap: u64,
    ) -> Stepped {
        let socket = dir.path().join("h");
        let (listener, socket_file) = listen(&socket).unwrap();
        let (stdin_read, stdin_write) = crate::spawn::pipe().unwrap();
        let (stderr_read, stderr_write) = crate::spawn::pipe().unwrap();
        let mut stdout_write = None;
        let stdout = stdout.unwrap_or_else(|| {
            let (read, write) = crate::spawn::pipe().unwrap();
            stdout_write = Some(std::fs::File::from(write));
            read
        });
        for fd in [&stdin_write, &stdout, &stderr_read] {
            crate::spawn::set_nonblocking(fd.as_raw_fd()).unwrap();
        }
        // Nothing from here to the end can fail.
        let child = child();
        let host = Host::new(
            Setup {
                listener,
                socket: socket.clone(),
                socket_file,
                stdin: stdin_write,
                stdout,
                stderr: stderr_read,
                child: child.id(),
                journal_cap: cap,
                tag: Vec::new(),
            },
            None,
            None,
        );
        Stepped {
            host,
            _dir: dir,
            socket,
            stdin: Some(stdin_read),
            draining_stdin: false,
            stdout: stdout_write,
            _stderr: stderr_write,
            child,
        }
    }

    impl Stepped {
        /// One iteration, which must not end the host.
        fn step(&mut self) {
            if self.draining_stdin {
                self.read_stdin();
            }
            assert_eq!(self.host.step(), None, "the host ended");
        }

        /// Step the host until `done` holds, failing the test after
        /// [`PATIENCE`].
        fn step_until(&mut self, mut done: impl FnMut(&Host) -> bool) {
            let deadline = Instant::now() + PATIENCE;
            while !done(&self.host) {
                assert!(Instant::now() < deadline, "the host never got there");
                self.step();
            }
        }

        /// Start playing a program that reads its stdin: every later
        /// [`Stepped::step`] empties the stdin pipe first.
        fn release_stdin(&mut self) {
            let fd = self.stdin.as_ref().expect("the stdin pipe's read end");
            crate::spawn::set_nonblocking(fd.as_raw_fd()).unwrap();
            self.draining_stdin = true;
        }

        /// Read and discard what the stdin pipe holds right now; the read
        /// end must be non-blocking ([`Stepped::release_stdin`]).
        fn read_stdin(&mut self) {
            let fd = self.stdin.as_ref().expect("the stdin pipe's read end");
            let mut chunk = vec![0u8; 1 << 16];
            // SAFETY: reading into a valid buffer from a non-blocking pipe.
            while unsafe { libc::read(fd.as_raw_fd(), chunk.as_mut_ptr().cast(), chunk.len()) } > 0
            {
            }
        }

        fn client(&self) -> &Client {
            self.host.client.as_ref().expect("a client is connected")
        }

        /// Connect a client and step until it is welcomed.
        fn connect(&mut self, take_over: bool) -> Peer {
            let mut peer = Peer::raw(&self.socket);
            peer.send(
                self,
                &ClientMessage::Hello {
                    version: 1,
                    take_over,
                },
            );
            assert_eq!(peer.recv(self), Some(HostMessage::Welcome { version: 1 }));
            peer
        }

        /// Wait, without stepping, until the client's socket reports one of
        /// the result bits in `seen` (`POLLIN` for data to read, `POLLHUP`
        /// for the peer's close).
        ///
        /// A test that writes or closes its end and then steps once cannot
        /// rely on that step seeing it otherwise: under libtest, a child
        /// another test forks holds a copy of every descriptor until it
        /// execs, which can delay a close (INTERNALS.md, R-1JM4B).
        ///
        /// The poll always asks for `POLLIN`, whatever `seen` is: `POLLHUP`
        /// is a result bit, and a socket polled with no read or write
        /// interest may report nothing at all on macOS, hangup included (the
        /// same platform difference [`Host::step`] works around). The test
        /// is on `seen` alone, so a caller waiting for a close is not
        /// satisfied by data that is merely readable.
        fn wait_for_client(&self, seen: libc::c_short) {
            let deadline = Instant::now() + PATIENCE;
            loop {
                let mut fd = libc::pollfd {
                    fd: self.client().fd.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: one valid pollfd.
                unsafe { libc::poll(&mut fd, 1, 100) };
                if fd.revents & seen != 0 {
                    return;
                }
                assert!(Instant::now() < deadline, "the socket never showed it");
            }
        }

        /// The bytes queued for the client and not yet written, checked
        /// against the running total the reply budget uses.
        fn unsent(&self) -> usize {
            let client = self.client();
            let unsent = client
                .outgoing
                .iter()
                .map(|out| out.bytes.len() - out.written)
                .sum();
            assert_eq!(client.unsent, unsent, "the running total of unsent bytes");
            unsent
        }

        /// The messages queued for the client that it has not started to
        /// receive, decoded.
        fn queued(&self) -> Vec<HostMessage> {
            self.client()
                .outgoing
                .iter()
                .filter(|out| out.written == 0)
                .map(|out| decode_host(split_frame(&out.bytes, MAX_FRAME).unwrap().unwrap(), 1))
                .map(Result::unwrap)
                .collect()
        }
    }

    impl Drop for Stepped {
        /// Kill and reap a child the host has not reaped, so that no test
        /// leaves a process or a zombie behind. A child the host reaped is
        /// left alone: its pid may already belong to another process.
        fn drop(&mut self) {
            if self.host.child_exit.is_none() {
                let _ = self.child.kill();
                let _ = self.child.wait();
            }
        }
    }

    /// The test's end of a connection to a [`Stepped`] host. It never
    /// blocks: where a blocking client would wait, it steps the host
    /// instead, so that one thread plays both sides.
    struct Peer {
        stream: UnixStream,
        buf: Vec<u8>,
    }

    impl Peer {
        fn raw(socket: &Path) -> Self {
            let stream = UnixStream::connect(socket).unwrap();
            stream.set_nonblocking(true).unwrap();
            Self {
                stream,
                buf: Vec::new(),
            }
        }

        /// Write all of `bytes`, stepping the host whenever the socket is
        /// full.
        fn write(&mut self, host: &mut Stepped, mut bytes: &[u8]) {
            let deadline = Instant::now() + PATIENCE;
            while !bytes.is_empty() {
                match self.stream.write(bytes) {
                    Ok(n) => bytes = &bytes[n..],
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline, "the host stopped reading");
                        host.step();
                    }
                    Err(error) => panic!("writing to the host: {error}"),
                }
            }
        }

        fn send(&mut self, host: &mut Stepped, message: &ClientMessage) {
            self.write(host, &encode_client(message));
        }

        /// Read whatever has arrived, without stepping. False at end of
        /// stream (a reset counts: the host may close a connection with
        /// frames of it unread).
        fn fill(&mut self) -> bool {
            let mut chunk = [0u8; 65536];
            loop {
                match self.stream.read(&mut chunk) {
                    Ok(0) => return false,
                    Ok(n) => self.buf.extend_from_slice(&chunk[..n]),
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => return true,
                    Err(error) if error.kind() == io::ErrorKind::ConnectionReset => return false,
                    Err(error) => panic!("reading from the host: {error}"),
                }
            }
        }

        /// Wait until the host has closed this connection, without
        /// stepping it: for a connection the host already dropped. The end
        /// of stream can lag the host's close under libtest, for the reason
        /// [`Stepped::wait_for_client`] gives.
        fn wait_closed(&mut self) {
            let deadline = Instant::now() + PATIENCE;
            while self.fill() {
                assert!(
                    Instant::now() < deadline,
                    "the host never closed the connection"
                );
                let mut fd = libc::pollfd {
                    fd: self.stream.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: one valid pollfd; waits for the close (or data).
                unsafe { libc::poll(&mut fd, 1, 100) };
            }
        }

        /// A whole message already received, if there is one. Panics on a
        /// frame that does not decode: the stream's framing is broken.
        fn take(&mut self) -> Option<HostMessage> {
            let frame = split_frame(&self.buf, MAX_FRAME).unwrap()?;
            let consumed = frame.consumed;
            let message = decode_host(frame, 1).unwrap();
            self.buf.drain(..consumed);
            Some(message)
        }

        /// The next message, stepping the host until one arrives; `None` at
        /// end of stream.
        fn recv(&mut self, host: &mut Stepped) -> Option<HostMessage> {
            let deadline = Instant::now() + PATIENCE;
            loop {
                if let Some(message) = self.take() {
                    return Some(message);
                }
                let open = self.fill();
                if let Some(message) = self.take() {
                    return Some(message);
                }
                if !open {
                    assert!(self.buf.is_empty(), "the stream ended inside a frame");
                    return None;
                }
                assert!(Instant::now() < deadline, "no message in time");
                host.step();
            }
        }

        /// The first message matching `predicate`, skipping others, within
        /// [`PATIENCE`] for the whole wait.
        fn until(
            &mut self,
            host: &mut Stepped,
            mut predicate: impl FnMut(&HostMessage) -> bool,
        ) -> HostMessage {
            let deadline = Instant::now() + PATIENCE;
            loop {
                assert!(Instant::now() < deadline, "no matching message in time");
                let message = self.recv(host).expect("connection closed");
                if predicate(&message) {
                    return message;
                }
            }
        }

        /// Step until output from `stream` with `pattern` in it arrives,
        /// within [`PATIENCE`] and at most [`MAX_RETAINED`] bytes of output.
        fn output_until(&mut self, host: &mut Stepped, stream: Stream, pattern: &str) {
            let deadline = Instant::now() + PATIENCE;
            let mut text = Vec::new();
            while !String::from_utf8_lossy(&text).contains(pattern) {
                assert!(
                    Instant::now() < deadline && text.len() <= MAX_RETAINED,
                    "{pattern:?} never appeared in {} bytes of output",
                    text.len()
                );
                match self.recv(host) {
                    Some(HostMessage::Output {
                        stream: from, data, ..
                    }) if from == stream => text.extend(data),
                    Some(_) => {}
                    None => panic!("the stream ended before {pattern:?}"),
                }
            }
        }
    }

    /// The most output a step-driven helper keeps while it waits for a
    /// pattern: far more than any test prints before it, and little enough
    /// that a host streaming without end fails the wait instead of growing
    /// it.
    const MAX_RETAINED: usize = 16 << 20;

    /// A file of `len` bytes in `dir`, opened read-write, to stand in for a
    /// stdout pipe whose program has more output than the host takes at
    /// once. A regular file always polls readable, a read returns what is
    /// left of it, and a read at its end returns 0, which the host takes as
    /// the end of that pipe. Unlike a pipe, how much is ready does not
    /// depend on the pipe's buffer or on when a writer runs.
    fn output_file(dir: &Path, len: usize) -> OwnedFd {
        let path = dir.join("output");
        std::fs::write(&path, vec![b'o'; len]).unwrap();
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap()
            .into()
    }

    /// A child of this process that runs until the [`Stepped`] owning it
    /// kills it.
    fn idle_child() -> std::process::Child {
        std::process::Command::new("/bin/sleep")
            .arg("1000")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap()
    }

    /// Wait for `pid`, a child of this process, to exit, without reaping
    /// it: the host under test is the one that must reap it. Retries when a
    /// signal interrupts the wait.
    fn wait_exited(pid: u32) -> io::Result<()> {
        loop {
            // SAFETY: siginfo_t is plain data; waitid with WNOWAIT only waits.
            let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
            let result = unsafe {
                libc::waitid(
                    libc::P_PID,
                    pid as libc::id_t,
                    &mut info,
                    libc::WEXITED | libc::WNOWAIT,
                )
            };
            if result == 0 {
                return Ok(());
            }
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
    }

    /// A child of this process that has exited with status `code` and is
    /// not reaped yet. (`/bin/sh`, not `/bin/true`: macOS has no
    /// `/bin/true`.) A failed wait kills and reaps the child before it
    /// fails the test, since no [`Stepped`] owns it yet to do that.
    fn exited_child(code: u8) -> std::process::Child {
        let mut child = std::process::Command::new("/bin/sh")
            .args(["-c", &format!("exit {code}")])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        if let Err(error) = wait_exited(child.id()) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("waiting for the child to exit: {error}");
        }
        child
    }

    /// A non-blocking pipe standing in for the signal pipe
    /// [`install_signal_handlers`] makes, without installing any handler in
    /// the test process. Returns (read end, write end).
    fn signal_pipe() -> (OwnedFd, OwnedFd) {
        let (read, write) = crate::spawn::pipe().unwrap();
        crate::spawn::set_nonblocking(read.as_raw_fd()).unwrap();
        crate::spawn::set_nonblocking(write.as_raw_fd()).unwrap();
        (read, write)
    }

    /// Set a socket's send or receive buffer size (`option`), as far as the
    /// system allows (Linux caps it at `net.core.wmem_max` and doubles it).
    fn set_buffer(fd: RawFd, option: libc::c_int, size: libc::c_int) {
        // SAFETY: setting an int socket option on a socket the test owns.
        let result = unsafe {
            libc::setsockopt(
                fd,
                libc::SOL_SOCKET,
                option,
                (&size as *const libc::c_int).cast(),
                std::mem::size_of::<libc::c_int>() as libc::socklen_t,
            )
        };
        assert_eq!(result, 0, "setsockopt: {}", io::Error::last_os_error());
    }

    /// How much output a test journals for a client that does not read its
    /// stream, behind a send buffer cut to 16 KiB ([`set_buffer`]): far more
    /// than such a socket takes, so the client's socket stays full and a
    /// frame stays partly written, yet less than [`OUTGOING_HIGH_WATER`], so
    /// a frame the client sends after its `Read` is still acted on. Tests
    /// using it assert the second half as a premise, since it rests on a
    /// tunable.
    const BACKLOG: usize = 200_000;

    /// What the frame headers of [`BACKLOG`]'s few `Output` frames add to
    /// it, with room to spare.
    const BACKLOG_FRAMING: usize = 1024;

    /// The length of every `InfoReply` frame a host with no tag sends:
    /// every other field encodes at a fixed width, so the values given here
    /// do not matter.
    fn info_reply_len() -> usize {
        encode_host(&HostMessage::InfoReply(Info {
            host_pid: 0,
            child_pid: 0,
            child_exit: None,
            checkpoint_seq: 0,
            checkpoint_offset: 0,
            tail_start: 0,
            end: 0,
            input_accepted: 0,
            input_written: 0,
            stdin: StdinState::Open,
            tag: Vec::new(),
        }))
        .len()
    }

    /// Send `Input`s of `MAX_INPUT` bytes until the stdin pipe, which the
    /// test does not read, is full and input waits in the host, and return
    /// the pending cost then. One `Input` does it wherever a pipe holds less
    /// than `MAX_INPUT` (64 KiB on Linux by default), but the loop does not
    /// assume a pipe size.
    fn fill_the_pipe(host: &mut Stepped, peer: &mut Peer) -> usize {
        let deadline = Instant::now() + PATIENCE;
        loop {
            assert!(Instant::now() < deadline, "the stdin pipe never filled");
            let sent = host.host.input_accepted + MAX_INPUT as u64;
            peer.send(host, &ClientMessage::Input(vec![b'x'; MAX_INPUT]));
            host.step_until(|host| host.input_accepted == sent);
            // Stuck means unchanged over several iterations, each of which
            // tried to write.
            let pending = host.host.input_cost;
            for _ in 0..3 {
                host.step();
            }
            if pending > 0 && host.host.input_cost == pending {
                return pending;
            }
        }
    }

    /// Send `Input`s until the pending cost (unwritten bytes plus
    /// `INPUT_COST` per `Input`) is exactly `target`. The stdin pipe must be
    /// full already ([`fill_the_pipe`]), and `target` must be the cost now
    /// or more than `INPUT_COST` above it, since no `Input` costs less.
    fn top_up(host: &mut Stepped, peer: &mut Peer, target: usize) {
        let mut missing = target - host.host.input_cost;
        let mut frames = Vec::new();
        while missing > 0 {
            assert!(missing > INPUT_COST, "no Input costs only {missing}");
            let mut len = (missing - INPUT_COST).min(MAX_INPUT);
            // Never leave a remainder that no Input could make up.
            let rest = missing - len - INPUT_COST;
            if (1..=INPUT_COST).contains(&rest) {
                len -= INPUT_COST + 1 - rest;
            }
            frames.extend(encode_client(&ClientMessage::Input(vec![b'x'; len])));
            missing -= len + INPUT_COST;
        }
        peer.write(host, &frames);
        host.step_until(|host| host.input_cost == target);
        assert!(host.client().buf.is_empty(), "every Input was acted on");
    }

    /// An `Input` held back by the pending-input bound and released because
    /// stdin broke is resolved in the same loop iteration, as discarded.
    ///
    /// Why: with stdin closed nothing polls the pipe any more, so an
    /// `Input` queued for it would wait for a wakeup that never comes, and
    /// the client would never learn its fate (CONTRACT.md, "Input"). The
    /// real host only gets another iteration from an unrelated event, so
    /// the resolution must not depend on one. Spec: with the stdin pipe
    /// full and not read, three `Input`s of `MAX_INPUT` bytes leave the
    /// third held whole in the client's buffer; once the pipe loses its
    /// reader, the iteration in which the host sees the broken stdin also
    /// accepts the third, so all three are accepted and none is pending
    /// when it returns; the client then receives three acknowledgements as
    /// discarded, at the ends of the three `Input`s.
    #[test]
    fn a_held_input_released_by_a_broken_stdin_is_resolved_at_once() {
        // The pipe takes part of the first Input before the second is
        // whole: at least a page, and at most 64 KiB, Linux's default pipe
        // (macOS's starts smaller).
        let cost = MAX_INPUT + INPUT_COST;
        assert!(
            2 * cost - 4096 <= MAX_PENDING_INPUT,
            "premise: a second MAX_INPUT Input fits the pending-input bound"
        );
        assert!(
            3 * cost - (64 << 10) > MAX_PENDING_INPUT,
            "premise: a third MAX_INPUT Input does not fit the pending-input bound"
        );
        let mut stepped = Stepped::new();
        let input = |byte| ClientMessage::Input(vec![byte; MAX_INPUT]);
        let frame_len = encode_client(&input(b'c')).len();
        let mut bytes = encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        for byte in *b"abc" {
            bytes.extend(encode_client(&input(byte)));
        }
        let stream = UnixStream::connect(&stepped.socket).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        // Written from another thread: the host only reads while it is
        // stepped, and this much would fill the socket first.
        let writer = {
            let mut stream = stream.try_clone().unwrap();
            std::thread::spawn(move || stream.write_all(&bytes).unwrap())
        };
        stepped.step_until(|host| {
            host.client
                .as_ref()
                .is_some_and(|client| client.buf.len() == frame_len)
        });
        writer.join().unwrap();
        assert_eq!(
            stepped.host.input_accepted,
            2 * MAX_INPUT as u64,
            "premise: the third Input is held"
        );
        drop(stepped.stdin.take());
        stepped.step_until(|host| host.stdin.is_none());
        assert_eq!(stepped.host.input_accepted, 3 * MAX_INPUT as u64);
        assert!(stepped.host.input.is_empty() && stepped.host.input_cost == 0);
        let mut conn = Conn {
            stream,
            buf: Vec::new(),
        };
        let mut acks = Vec::new();
        let deadline = Instant::now() + PATIENCE;
        while acks.len() < 3 {
            assert!(Instant::now() < deadline, "acknowledgements missing");
            stepped.host.step();
            if let Some(HostMessage::InputAck { end, outcome }) = conn.poll() {
                acks.push((end, outcome));
            }
        }
        let ends: Vec<u64> = (1..=3).map(|n| n * MAX_INPUT as u64).collect();
        assert_eq!(
            acks,
            ends.into_iter()
                .map(|end| (end, InputOutcome::Discarded))
                .collect::<Vec<_>>()
        );
    }

    /// Input accepted from a connection that is then taken over stays
    /// pending and is written, while the newcomer gets no acknowledgement
    /// for it.
    ///
    /// Why: accepted input is a commitment of the host, not of the
    /// connection that sent it (CONTRACT.md, "Input"); dropping it on a
    /// take-over could tear a message the agent was half way through
    /// reading. Spec: with the stdin pipe full, an `Input` accepted from a
    /// first client is still pending after a second client takes over; once
    /// the pipe is read, its bytes reach the pipe whole and in order, the
    /// written position reaches its end, and the second client, which sent
    /// nothing, receives no `InputAck`.
    ///
    /// Each filler byte depends on its position, repeating every 251 bytes (a
    /// prime, so that being off by a pipe page or a power of two never lands
    /// on equal bytes). A write resumed at the wrong place then shows; a
    /// filler of one letter would hide it.
    #[test]
    fn accepted_input_outlives_its_connection() {
        let mut stepped = Stepped::new();
        let filler: Vec<u8> = (0..1usize << 20).map(|index| (index % 251) as u8).collect();
        let mut first = UnixStream::connect(&stepped.socket).unwrap();
        let mut bytes = encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        bytes.extend(encode_client(&ClientMessage::Input(filler.clone())));
        let writer = std::thread::spawn(move || {
            first.write_all(&bytes).unwrap();
            first
        });
        stepped.step_until(|host| host.input_accepted == filler.len() as u64);
        let first = writer.join().unwrap();
        assert!(!stepped.host.input.is_empty(), "premise: the pipe is full");
        let mut second = UnixStream::connect(&stepped.socket).unwrap();
        second
            .write_all(&encode_client(&ClientMessage::Hello {
                version: 1,
                take_over: true,
            }))
            .unwrap();
        stepped.step_until(|host| host.client.as_ref().is_some_and(|client| client.id == 1));
        drop(first);
        assert!(!stepped.host.input.is_empty(), "the taken-over input stays");
        let reader = stepped.stdin.take().unwrap();
        let mut reader = std::fs::File::from(reader);
        let mut got = Vec::new();
        let mut chunk = vec![0u8; 1 << 16];
        let deadline = Instant::now() + PATIENCE;
        while got.len() < filler.len() {
            assert!(Instant::now() < deadline, "the input never arrived");
            stepped.host.step();
            // The pipe's read end is blocking: read only what is there.
            let mut poll = libc::pollfd {
                fd: reader.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: one valid pollfd, no wait.
            if unsafe { libc::poll(&mut poll, 1, 0) } == 1 {
                let n = reader.read(&mut chunk).unwrap();
                got.extend_from_slice(&chunk[..n]);
            }
        }
        assert!(got == filler, "the input arrived whole and in order");
        stepped.step_until(|host| host.input.is_empty());
        assert_eq!(stepped.host.input_written, filler.len() as u64);
        let mut conn = Conn {
            stream: second,
            buf: Vec::new(),
        };
        conn.stream
            .set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        stepped.host.step();
        assert_eq!(conn.poll(), Some(HostMessage::Welcome { version: 1 }));
        stepped.host.step();
        assert_eq!(conn.poll(), None, "no acknowledgement for another's input");
    }

    /// An accepted `Shutdown` is the stdin cutoff: input not yet handed to
    /// the pipe is dropped at once, and nothing reaches the child after it.
    ///
    /// Why: without the cutoff the host would go on writing pending input
    /// while `Goodbye` flushes, so how much of it a stopped program saw
    /// would depend on how fast the stopping client read, and a client that
    /// stops a program to keep it from acting on more input could not rely
    /// on the stop (CONTRACT.md, "Input"). Spec: with the stdin pipe full
    /// and not read, a client sends `Hello`, one `Input` of `MAX_INPUT`
    /// bytes and `Shutdown` together; once the host has acted on the
    /// `Shutdown`, part of the input is still unwritten (the premise), no
    /// input is pending and none is counted against the budget; reading the
    /// pipe dry while the host flushes `Goodbye` and ends yields exactly the
    /// bytes `input_written` said were written when the `Shutdown` was acted
    /// on, all of them the input's.
    #[test]
    fn shutdown_cuts_off_input_not_yet_written() {
        let mut stepped = Stepped::new();
        let mut bytes = encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        bytes.extend(encode_client(&ClientMessage::Input(vec![b'i'; MAX_INPUT])));
        bytes.extend(encode_client(&ClientMessage::Shutdown));
        let stream = UnixStream::connect(&stepped.socket).unwrap();
        // Written from another thread: the host only reads while it is
        // stepped, and this much would fill the socket first.
        let writer = {
            let mut stream = stream.try_clone().unwrap();
            std::thread::spawn(move || stream.write_all(&bytes).unwrap())
        };
        stepped.step_until(|host| host.ended.is_some());
        writer.join().unwrap();
        assert_eq!(stepped.host.input_accepted, MAX_INPUT as u64);
        let written = stepped.host.input_written;
        assert!(
            written < MAX_INPUT as u64,
            "premise: the pipe was full before the Input was all written"
        );
        assert!(
            stepped.host.input.is_empty(),
            "the unwritten input is dropped"
        );
        assert_eq!(stepped.host.input_cost, 0);
        let reader = stepped.stdin.take().unwrap();
        crate::spawn::set_nonblocking(reader.as_raw_fd()).unwrap();
        let mut reader = std::fs::File::from(reader);
        let mut got = Vec::new();
        let mut drain = |got: &mut Vec<u8>| {
            let mut chunk = vec![0u8; 1 << 16];
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => got.extend_from_slice(&chunk[..n]),
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) => panic!("reading the stdin pipe: {error}"),
                }
            }
        };
        // Room in the pipe before every step: a host that still wrote input
        // after the Shutdown would fill it here.
        let deadline = Instant::now() + PATIENCE;
        loop {
            assert!(Instant::now() < deadline, "the host never ended");
            drain(&mut got);
            if stepped.host.step() == Some(Ended::Shutdown) {
                break;
            }
        }
        drain(&mut got);
        assert_eq!(got.len() as u64, written, "nothing more reached the pipe");
        assert!(got.iter().all(|&byte| byte == b'i'));
        drop(stream);
    }

    /// Set up a connection whose `Checkpoint` and following one-byte
    /// `Input` are both held back, close it, and step the host until it has
    /// dropped the connection.
    ///
    /// The connection sends `Hello`, enough `Info`s that the replies it
    /// never reads pass `OUTGOING_HIGH_WATER`, then a `Checkpoint` at offset
    /// 0 (one the host will accept, so acting on it stores sequence
    /// number 1) and the `Input`. The premise is checked here: before the
    /// close, no checkpoint is stored and no input accepted. The close is a
    /// shutdown of the writing side. Shared by the contract test of the
    /// ordering promise and the test of this build's post-close drain, which
    /// judge the same end state by different rules. Returns the stream as
    /// well, so the caller drops it only once the test is done.
    fn close_with_a_checkpoint_and_an_input_held() -> (Stepped, UnixStream) {
        let mut stepped = Stepped::new();
        let input = encode_client(&ClientMessage::Input(vec![b'r']));
        let mut bytes = encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        // The socket's buffers take a few hundred KiB at most (Linux caps a
        // send buffer near 416 KiB); 1 MiB leaves room on any platform.
        const INFOS: usize = 50_000;
        assert!(
            INFOS * info_reply_len() >= OUTGOING_HIGH_WATER + (1 << 20),
            "premise: the replies pass the high-water mark once the socket is full"
        );
        for _ in 0..INFOS {
            bytes.extend(encode_client(&ClientMessage::Info));
        }
        bytes.extend(encode_client(&ClientMessage::Checkpoint {
            offset: 0,
            blob: b"state".to_vec(),
        }));
        bytes.extend(&input);
        let stream = UnixStream::connect(&stepped.socket).unwrap();
        // Written from another thread: the host only reads while it is
        // stepped, and this much would fill the socket first.
        let writer = {
            let mut stream = stream.try_clone().unwrap();
            std::thread::spawn(move || stream.write_all(&bytes).unwrap())
        };
        stepped.step_until(|host| {
            host.client.as_ref().is_some_and(|client| {
                client.unsent > OUTGOING_HIGH_WATER && client.buf.ends_with(&input)
            })
        });
        writer.join().unwrap();
        assert_eq!(
            (
                stepped.host.journal.checkpoint_seq(),
                stepped.host.input_accepted
            ),
            (0, 0),
            "premise: the Checkpoint and the Input are held"
        );
        // A shutdown, not a drop, ends the stream: a child another test
        // forks holds a copy of every descriptor until it execs.
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        stepped.step_until(|host| host.client.is_none());
        (stepped, stream)
    }

    /// A closed connection's `Input` is accepted only after everything that
    /// connection sent before it was acted on: here, a `Checkpoint` held
    /// back with it.
    ///
    /// Why: the contract lets the host act on or drop a closed connection's
    /// unacted frames, but promises that one it accepts an `Input` from has
    /// had every earlier frame acted on (CONTRACT.md, "Connections and
    /// version negotiation"). A client that checkpoints the reply it means
    /// to send and then sends it relies on that: an accepted reply without
    /// its checkpoint would leave a successor unable to tell the reply was
    /// sent. The test asserts only that promise, so a later build that
    /// drops both held frames still passes it; whether this build acts on
    /// them is `a_closed_connections_held_frames_are_acted_on_in_this_build`.
    /// Spec: with a `Checkpoint` the host would accept and a one-byte
    /// `Input` both held back when the connection closes (premise), once
    /// the host has dropped the connection, either the input was not
    /// accepted or the checkpoint is stored (sequence number 1).
    #[test]
    fn a_closed_connections_input_follows_everything_it_sent_before() {
        let (stepped, _stream) = close_with_a_checkpoint_and_an_input_held();
        assert!(
            stepped.host.input_accepted == 0 || stepped.host.journal.checkpoint_seq() == 1,
            "the Input was accepted without the Checkpoint before it acted on"
        );
    }

    /// In this build, the two frames this fixture holds back when the
    /// connection closes, a `Checkpoint` the host accepts and a one-byte
    /// `Input` after it, both take effect once the connection closes.
    ///
    /// Why: this is the post-close drain INTERNALS.md describes (R-1V0H3,
    /// "A closed connection"), which the contract leaves to each build. It
    /// is pinned so that a change to the drain is a deliberate one, and so
    /// the contract test beside it is not passing vacuously. Spec: with a
    /// `Checkpoint` the host would accept and a one-byte `Input` both held
    /// back when the connection closes (premise), once the host has dropped
    /// the connection, the checkpoint is stored (sequence number 1) and the
    /// input accepted.
    #[test]
    fn a_closed_connections_held_frames_are_acted_on_in_this_build() {
        let (stepped, _stream) = close_with_a_checkpoint_and_an_input_held();
        assert_eq!(stepped.host.journal.checkpoint_seq(), 1);
        assert_eq!(stepped.host.input_accepted, 1);
    }

    /// Ending a connection keeps a `Welcome` not yet written and a frame
    /// already started, drops every other unstarted frame, and queues the
    /// last frame after what is left.
    ///
    /// Why: every frame after `Welcome` is in the version it names, so a
    /// client given `Goodbye` or `Error` without it could not read them, and
    /// cutting a started frame would break the framing of the last one
    /// (CONTRACT.md, "Ending"). Spec: with `Welcome` unstarted, an
    /// `InfoReply`-sized reply partly written and another unstarted, ending
    /// with `Goodbye` leaves `Welcome`, the started reply (the very frame,
    /// with its 3 bytes written, not the unstarted one of the same kind) and
    /// `Goodbye`, in that order, the unsent count matching them, and the
    /// client closing with a flush deadline.
    #[test]
    fn ending_a_connection_keeps_welcome_and_started_frames() {
        let mut client = bare_client();
        queue(&mut client, &HostMessage::Welcome { version: 1 });
        queue(
            &mut client,
            &HostMessage::CheckpointAccepted { seq: 1, offset: 1 },
        );
        queue(
            &mut client,
            &HostMessage::CheckpointAccepted { seq: 2, offset: 2 },
        );
        client.outgoing[1].written = 3;
        client.unsent -= 3;
        end_connection(&mut client, &HostMessage::Goodbye);
        let kinds: Vec<u8> = client.outgoing.iter().map(|out| out.bytes[4]).collect();
        assert_eq!(
            kinds,
            vec![
                crate::protocol::kind::WELCOME,
                crate::protocol::kind::CHECKPOINT_ACCEPTED,
                crate::protocol::kind::GOODBYE
            ]
        );
        // Both replies have the same kind, so only this tells a host that
        // kept the started one from one that kept the unstarted one instead.
        assert_eq!(client.outgoing[1].written, 3, "the started reply is kept");
        let unsent: usize = client
            .outgoing
            .iter()
            .map(|out| out.bytes.len() - out.written)
            .sum();
        assert_eq!(client.unsent, unsent);
        assert!(client.closing && client.flush_deadline.is_some());
    }

    /// One [`receive`] call reads at most up to its limit, and tells a full
    /// buffer from a drained socket and from an end of stream.
    ///
    /// Why: the limit is the whole bound on what a client's buffer holds,
    /// and on how long one call can keep the loop (CONTRACT.md, "Resource
    /// bounds"). Spec: with more bytes waiting than the limit, a call fills
    /// the buffer to exactly the limit and reports `Full`; a call with room
    /// for everything reads it all and reports `Drained`; with the peer's
    /// writing shut down, a call already at the limit reports `Full` without
    /// reading, and one with room reports `Ended`.
    #[test]
    fn one_receive_call_reads_up_to_its_limit_and_no_further() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        ours.set_nonblocking(true).unwrap();
        theirs.set_nonblocking(true).unwrap();
        let mut writer = &theirs;
        let mut available = 0;
        loop {
            match writer.write(&[7u8; 1024]) {
                Ok(n) => available += n,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("{error}"),
            }
        }
        assert!(available > 200, "premise: only {available} bytes fit");
        let mut buf = Vec::new();
        let limit = available - 100;
        assert_eq!(receive(ours.as_raw_fd(), &mut buf, limit), Received::Full);
        assert_eq!(buf.len(), limit);
        assert_eq!(
            receive(ours.as_raw_fd(), &mut buf, 2 * available),
            Received::Drained
        );
        assert_eq!(buf.len(), available);
        // A shutdown, not a drop, ends the stream: a child another test
        // forks holds a copy of every descriptor until it execs.
        theirs.shutdown(std::net::Shutdown::Write).unwrap();
        let at = buf.len();
        assert_eq!(receive(ours.as_raw_fd(), &mut buf, at), Received::Full);
        assert_eq!(buf.len(), at, "nothing read at the limit");
        assert_eq!(
            receive(ours.as_raw_fd(), &mut buf, usize::MAX),
            Received::Ended
        );
    }

    /// The signal handler wakes the loop through the signal pipe, and
    /// leaves `errno` as it found it, even when its write fails.
    ///
    /// Why: that byte is what wakes a loop that checked for signals and is
    /// about to block in poll; a SIGCHLD or SIGTERM landing in that window
    /// would otherwise wait for an unrelated event, which for an idle host
    /// may be never. And the handler can run between any system call of the
    /// loop and its look at `errno`. Spec: with a pipe's write end stored as
    /// the signal pipe, calling the handler for SIGCHLD leaves one byte in
    /// the pipe; with a full pipe stored instead, `errno` set to ENOENT
    /// before the call is still ENOENT after it. (The handler is called
    /// directly: no handler is installed in the test process.)
    #[test]
    fn the_signal_handler_wakes_the_loop_and_keeps_errno() {
        let (read, write) = signal_pipe();
        SIGNAL_PIPE.store(write.as_raw_fd(), std::sync::atomic::Ordering::SeqCst);
        on_signal(libc::SIGCHLD);
        SIGNAL_PIPE.store(-1, std::sync::atomic::Ordering::SeqCst);
        let mut buf = [0u8; 8];
        // SAFETY: reading into a valid buffer from a non-blocking pipe.
        let n = unsafe { libc::read(read.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
        assert_eq!(n, 1);

        let (_full_read, full) = signal_pipe();
        let chunk = [0u8; 4096];
        // SAFETY: writing from a valid buffer to a non-blocking pipe, and
        // reading this thread's errno.
        let failure = loop {
            if unsafe { libc::write(full.as_raw_fd(), chunk.as_ptr().cast(), chunk.len()) } < 0 {
                break unsafe { *crate::spawn::errno_location() };
            }
        };
        assert_eq!(failure, libc::EAGAIN, "premise: the pipe is full");
        SIGNAL_PIPE.store(full.as_raw_fd(), std::sync::atomic::Ordering::SeqCst);
        // SAFETY: setting and reading this thread's errno.
        let after = unsafe {
            *crate::spawn::errno_location() = libc::ENOENT;
            on_signal(libc::SIGCHLD);
            *crate::spawn::errno_location()
        };
        SIGNAL_PIPE.store(-1, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(after, libc::ENOENT, "the handler changed errno");
    }

    /// A socket file is removed only while it is still the one `listen`
    /// bound.
    ///
    /// Why: a path is only a name. Something else (a client that judged the
    /// host gone, say) may have removed the file and bound another socket
    /// there, and a host removing that one on its way out would leave its
    /// host unreachable for good (CONTRACT.md, "Ending"). Spec: a socket
    /// bound by `listen` and still in place is removed; one replaced since
    /// by another socket at the same path is left alone.
    #[test]
    fn a_socket_file_is_removed_only_while_it_is_the_one_bound() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s");
        let (_listener, file) = listen(&path).unwrap();
        remove_socket(&path, file);
        assert!(!path.exists(), "the host's own socket file stays");
        let (_listener, file) = listen(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let _other = std::os::unix::net::UnixListener::bind(&path).unwrap();
        remove_socket(&path, file);
        assert!(path.exists(), "another socket's file was removed");
    }

    // ---- Reading output and the exit drain --------------------------------

    /// One iteration reads `READ_BUDGET` bytes from an output pipe when more
    /// is waiting, no more and no less, and a read of 0 ends that pipe.
    ///
    /// Why: the budget is what lets the loop serve its client, the other
    /// pipe and control messages while a program prints without pause
    /// (CONTRACT.md, "Resource bounds": each turn of the loop reads a
    /// bounded amount from each source); without it, one iteration would
    /// read for as long as the program keeps up. Too small a budget is a
    /// slowdown nobody would notice, so the exact amount is pinned. Spec:
    /// with 3 MiB + 10 bytes ready on stdout, the first three iterations
    /// journal exactly 1 MiB each and keep stdout open, and the fourth
    /// journals the last 10 bytes and closes stdout.
    #[test]
    fn one_iteration_reads_the_read_budget() {
        let dir = tempfile::tempdir().unwrap();
        let len = 3 * READ_BUDGET + 10;
        let stdout = output_file(dir.path(), len);
        let mut host = stepped_on(dir, Some(stdout), idle_child, 8 << 20);
        for iteration in 1..=3 {
            host.step();
            assert_eq!(
                host.host.journal.end(),
                (iteration * READ_BUDGET) as u64,
                "after iteration {iteration}"
            );
            assert!(host.host.stdout.is_some());
        }
        host.step();
        assert_eq!(host.host.journal.end(), len as u64);
        assert!(
            host.host.stdout.is_none(),
            "a read of 0 is the end of the pipe"
        );
    }

    /// When the child exits while its output keeps coming, the exit record
    /// waits for up to `EXIT_DRAIN_TIME` and `EXIT_DRAIN_BYTES` of it, and
    /// what follows is journaled after the record; `Info` reports the exit
    /// from the reaping on.
    ///
    /// Why: a program that prints and exits must have its output before its
    /// exit, but a descendant that keeps printing must not keep the exit from
    /// being reported (CONTRACT.md, "Child exit and end of output"). And a
    /// client that signals the child's group needs to learn of the reaping
    /// at once, since a reaped pid can be reused, so `Info` must not wait for
    /// the exit record. Spec: the reaping (called directly, so no iteration
    /// can end the drain before the test sees it) sets the drain's deadline
    /// `EXIT_DRAIN_TIME` after it; with that deadline then moved out of
    /// play, an iteration still leaves the exit unjournaled, and an `Info`
    /// answered while the drain still runs reports the exit; the exit is
    /// journaled once at least `EXIT_DRAIN_BYTES` were read since the
    /// reaping, in the iteration whose read reaches that (so at an offset
    /// below `EXIT_DRAIN_BYTES + READ_BUDGET`), not earlier, not an
    /// iteration later and not at the end of output; the rest of the output
    /// is still journaled.
    #[test]
    fn the_exit_waits_for_arriving_output_up_to_the_drain_bounds() {
        // The reaping and the next two iterations read one budget each, and
        // the Info is answered in the second iteration; the drain must still
        // run then, and end with output left to read.
        assert!(
            EXIT_DRAIN_BYTES > 3 * READ_BUDGET,
            "premise: the drain's byte bound outlasts the reaping's read and two iterations'"
        );
        // Each read of the file returns a whole chunk, so each read of the
        // pipe takes exactly one budget, and the exit lands within one
        // budget of the bound, not past it.
        assert!(
            READ_BUDGET.is_multiple_of(READ_CHUNK),
            "premise: one iteration reads exactly one budget"
        );
        let dir = tempfile::tempdir().unwrap();
        let len = 2 * EXIT_DRAIN_BYTES;
        let stdout = output_file(dir.path(), len);
        let mut host = stepped_on(dir, Some(stdout), || exited_child(0), 16 << 20);
        // A client whose Hello and Info wait in the socket from the start:
        // the first iteration accepts it, the second answers the Info.
        let mut peer = Peer::raw(&host.socket);
        let bytes = [
            encode_client(&ClientMessage::Hello {
                version: 1,
                take_over: false,
            }),
            encode_client(&ClientMessage::Info),
        ]
        .concat();
        assert!(
            bytes.len() <= MAX_BEFORE_HELLO,
            "premise: the waiting connection's read takes the Info along with the Hello"
        );
        peer.stream.write_all(&bytes).unwrap();
        let before = Instant::now();
        host.host.reap_child();
        let after = Instant::now();
        assert_eq!(host.host.child_exit, Some(ChildExit::Code(0)), "reaped");
        let (_, deadline, _) = host.host.draining.expect("the reaping starts the drain");
        assert!(
            deadline >= before + EXIT_DRAIN_TIME && deadline <= after + EXIT_DRAIN_TIME,
            "the drain may last EXIT_DRAIN_TIME from the reaping"
        );
        // Take the time bound out of play before any iteration, so that the
        // byte bound alone decides, whatever the machine's load does to the
        // iterations.
        if let Some((_, deadline, _)) = &mut host.host.draining {
            *deadline = Instant::now() + Duration::from_secs(3600);
        }
        host.step();
        assert!(
            host.host.draining.is_some() && host.host.journal.exit().is_none(),
            "the drain ended though more output is ready"
        );
        host.step();
        assert!(
            host.host.draining.is_some() && host.host.journal.exit().is_none(),
            "premise: the drain still runs"
        );
        let info = host
            .queued()
            .into_iter()
            .find_map(|message| match message {
                HostMessage::InfoReply(info) => Some(info),
                _ => None,
            })
            .expect("the Info was answered");
        assert_eq!(info.child_exit, Some(ChildExit::Code(0)));
        host.step_until(|host| host.journal.exit().is_some());
        let at = host.host.journal.end() as usize;
        assert!(
            (EXIT_DRAIN_BYTES..EXIT_DRAIN_BYTES + READ_BUDGET).contains(&at),
            "exit journaled at offset {at}"
        );
        host.step_until(|host| host.stdout.is_none());
        assert_eq!(host.host.journal.end(), len as u64);
    }

    /// The drain's time bound ends it on its own: once the deadline has
    /// passed, the exit is journaled though output is still ready and the
    /// byte bound is far off.
    ///
    /// Why: a descendant that keeps printing must not keep the exit from
    /// being reported past `EXIT_DRAIN_TIME` (CONTRACT.md, R-W8GJX); the
    /// other drain tests end on the byte bound or on an empty pipe, and move
    /// the deadline out of the way, so none of them needs the deadline to
    /// do anything. Setting the deadline to now and calling the drain check
    /// directly plays its expiry without a sleep. Spec: with stdout a file
    /// holding two read budgets and the child exited, after the reaping
    /// output is still ready, fewer than `EXIT_DRAIN_BYTES` bytes were read
    /// and no exit is journaled; with the deadline set to now, the drain
    /// check journals the exit at once, at the offset the reaping's read
    /// reached.
    #[test]
    fn the_drain_deadline_ends_the_drain_while_output_waits() {
        assert!(
            READ_BUDGET < EXIT_DRAIN_BYTES,
            "premise: the reaping's read leaves the byte bound unreached"
        );
        let dir = tempfile::tempdir().unwrap();
        let stdout = output_file(dir.path(), 2 * READ_BUDGET);
        let mut host = stepped_on(dir, Some(stdout), || exited_child(0), 16 << 20);
        host.host.reap_child();
        assert_eq!(
            host.host.child_exit,
            Some(ChildExit::Code(0)),
            "premise: reaped"
        );
        assert!(host.host.output_waiting(), "premise: output is still ready");
        let read = match &mut host.host.draining {
            Some((_, deadline, bytes)) => {
                *deadline = Instant::now();
                *bytes
            }
            None => panic!("premise: the reaping starts the drain"),
        };
        assert!(
            read < EXIT_DRAIN_BYTES,
            "premise: the byte bound is not reached"
        );
        assert!(
            host.host.journal.exit().is_none(),
            "premise: the reaping alone journals nothing"
        );
        host.host.finish_drain();
        assert_eq!(
            host.host.journal.exit(),
            Some(ChildExit::Code(0)),
            "the drain outlived its deadline"
        );
        assert!(host.host.draining.is_none());
        assert_eq!(
            host.host.journal.end(),
            read as u64,
            "premise: nothing more was read"
        );
    }

    /// A child that exits with nothing left to read has its exit journaled
    /// in the iteration that reaps it.
    ///
    /// Why: the drain bounds are for output still arriving; a host that
    /// waited them out anyway would report every exit `EXIT_DRAIN_TIME`
    /// late. Spec: with both output pipes empty and still open (the test
    /// holds their write ends) and the child exited with code 3, one
    /// iteration both reaps it and journals the exit with code 3.
    #[test]
    fn an_exit_with_nothing_left_to_read_is_journaled_at_once() {
        let mut host = stepped_on(
            tempfile::tempdir().unwrap(),
            None,
            || exited_child(3),
            1 << 20,
        );
        host.step();
        assert_eq!(host.host.child_exit, Some(ChildExit::Code(3)));
        assert_eq!(host.host.journal.exit(), Some(ChildExit::Code(3)));
    }

    /// A pipe whose writers are all gone and which holds nothing does not
    /// hold up the exit record: the drain ends on it as on an empty open
    /// pipe, before the host has read its end of file.
    ///
    /// Why: the drain waits for output that is ready to read, and a hung-up
    /// empty pipe has none; `poll` still reports it (`POLLHUP`), so a check
    /// that took any event for output would wait for the next read instead.
    /// The real loop gets here when the last writer closes between an
    /// iteration's read of the pipe and its drain check. The contract lets
    /// the exit and the stream-closed record come in either order then
    /// (CONTRACT.md, R-W8GJX), so this pins this build's rule, which is
    /// that only readable output defers the exit, rather than a promise to
    /// clients; it calls the drain check directly because no iteration can
    /// be made to fall between that read and that check. Linux only: the
    /// test needs the pipe to report the hangup without `POLLIN`, which is
    /// what Linux does for an empty pipe with no writers. Spec: with the
    /// child exited and reaped, both output pipes empty and the drain's time
    /// bound an hour out, once stdout's only write end is closed and its
    /// read end reports exactly `POLLHUP`, the drain check journals the
    /// exit, and stdout is still open (no read saw its end).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_hung_up_empty_pipe_does_not_hold_up_the_exit() {
        let mut host = stepped_on(
            tempfile::tempdir().unwrap(),
            None,
            || exited_child(0),
            1 << 20,
        );
        host.host.reap_child();
        assert_eq!(
            host.host.child_exit,
            Some(ChildExit::Code(0)),
            "premise: reaped"
        );
        assert!(
            host.host.journal.exit().is_none(),
            "premise: the reaping alone journals nothing"
        );
        match &mut host.host.draining {
            Some((_, deadline, _)) => *deadline = Instant::now() + Duration::from_secs(3600),
            None => panic!("premise: the reaping starts the drain"),
        }
        drop(host.stdout.take());
        let fd = host.host.stdout.as_ref().unwrap().as_raw_fd();
        let deadline = Instant::now() + PATIENCE;
        let revents = loop {
            let mut poll = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: one valid pollfd; waits for the hangup to show.
            unsafe { libc::poll(&mut poll, 1, 100) };
            if poll.revents != 0 {
                break poll.revents;
            }
            assert!(Instant::now() < deadline, "the hangup never showed");
        };
        assert_eq!(revents, libc::POLLHUP, "premise: a hangup, nothing to read");
        host.host.finish_drain();
        assert_eq!(
            host.host.journal.exit(),
            Some(ChildExit::Code(0)),
            "the hung-up pipe held up the exit"
        );
        assert!(host.host.draining.is_none());
        assert!(host.host.stdout.is_some(), "premise: no read saw the end");
    }

    // ---- Polling: timeouts, pauses and wakeups ------------------------------

    /// Poll waits indefinitely when nothing has a deadline, and otherwise
    /// until the nearest deadline, rounded up to the millisecond.
    ///
    /// Why: an idle host must cost nothing (it lives for weeks), but a
    /// connection waiting for its `Hello` must still be closed on time, and
    /// a deadline less than a millisecond away rounded down would poll with
    /// 0 and spin until it passed. Without a signal pipe (as in these tests)
    /// the loop looks for the child's exit every 20 ms instead. Spec: 20 ms
    /// without a signal pipe; with one, -1 (no timeout) while idle and the
    /// `Hello` deadline, within the last second of `HELLO_TIMEOUT`, once a
    /// connection waits; a deadline about 5.5 ms away gives at least the
    /// remaining time rounded up; a paused listener's resumption counts as
    /// a deadline too, and so does the client's `flush_deadline`. That last
    /// one is what ends a host after `Shutdown` when the client stopped
    /// reading (R-QKWRB): the client's socket is full and the listener is no
    /// longer polled, so with a quiet program nothing else wakes the host.
    /// After an `Error` it closes the stalled connection on time.
    ///
    /// The test never steps the host once its timeout is -1: with a fake
    /// signal pipe nobody writes to, a host that regressed could then block
    /// in `poll` for good, beyond the reach of any deadline in the test. It
    /// accepts the waiting connection by calling `accept` directly instead,
    /// and puts the flushing client in place by hand.
    #[test]
    fn poll_waits_until_the_nearest_deadline_or_indefinitely() {
        assert!(
            HELLO_TIMEOUT <= Duration::from_secs(60),
            "premise: the Hello deadline lies within poll's 60 s cap"
        );
        let mut host = Stepped::new();
        assert_eq!(host.host.poll_timeout(), 20);
        let (read, _write) = signal_pipe();
        host.host.signals = Some(read);
        assert_eq!(host.host.poll_timeout(), -1);
        let _waiting = UnixStream::connect(&host.socket).unwrap();
        let before = Instant::now();
        host.host.accept();
        assert_eq!(host.host.pending.len(), 1, "premise: the connection waits");
        let timeout = host.host.poll_timeout();
        // The deadline was set during `accept`, so the call saw between
        // `HELLO_TIMEOUT` and `HELLO_TIMEOUT` less everything since `before`
        // left of it; nothing about how long that took is assumed.
        let longest = HELLO_TIMEOUT.as_millis() as libc::c_int;
        let shortest = millis_up(HELLO_TIMEOUT.saturating_sub(before.elapsed()));
        assert!(
            (shortest..=longest).contains(&timeout),
            "timeout {timeout}, expected {shortest}..={longest}"
        );
        let deadline = Instant::now() + Duration::from_micros(5500);
        host.host.pending[0].deadline = deadline;
        let timeout = host.host.poll_timeout();
        // What is left once the call returned, rounded up: the call saw at
        // least that much, so a correct rounding is never below it, and one
        // that truncated would be (unless the machine stalled for half a
        // millisecond, which only makes this check weaker, never wrong).
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(
            timeout as u128 >= left.as_micros().div_ceil(1000),
            "timeout {timeout} with {left:?} left"
        );
        host.host.pending.clear();
        let until = Instant::now() + Duration::from_millis(50);
        host.host.accept_paused_until = Some(until);
        let timeout = host.host.poll_timeout();
        // At most the 50 ms set, at least what was left once the call
        // returned: 0 if the machine stalled past the pause, which is right.
        let shortest = millis_up(until.saturating_duration_since(Instant::now()));
        assert!(
            (shortest..=50).contains(&timeout),
            "timeout {timeout}, expected {shortest}..=50"
        );
        host.host.accept_paused_until = None;
        assert_eq!(host.host.poll_timeout(), -1, "premise: nothing else is due");
        let flush = Instant::now() + Duration::from_millis(50);
        host.host.client = Some(Client {
            flush_deadline: Some(flush),
            ..bare_client()
        });
        let timeout = host.host.poll_timeout();
        let shortest = millis_up(flush.saturating_duration_since(Instant::now()));
        assert!(
            (shortest..=50).contains(&timeout),
            "timeout {timeout} with a client to give up on, expected {shortest}..=50"
        );
    }

    /// `left` in whole milliseconds rounded up, as [`Host::poll_timeout`]
    /// rounds: the least timeout a deadline that far away may give.
    fn millis_up(left: Duration) -> libc::c_int {
        left.as_micros().div_ceil(1000) as libc::c_int
    }

    /// While accepting is paused, the listener is not polled, and once the
    /// pause is over it is again.
    ///
    /// Why: out of descriptors, a connection stays queued and the listener
    /// stays readable, so polling it at once would spin a CPU until a
    /// descriptor frees up (CONTRACT.md, "Resource bounds"); but the pause
    /// must end, or the host would stop taking connections for good. The
    /// pause is set directly here; `running_out_of_descriptors_pauses_accepting`
    /// gets there for real. Spec: with a pause an hour long, a connection
    /// waits unaccepted over several iterations; with the pause over, the
    /// next iteration accepts it and clears the pause.
    #[test]
    fn a_paused_listener_is_left_alone_until_the_pause_ends() {
        let mut host = Stepped::new();
        host.host.accept_paused_until = Some(Instant::now() + Duration::from_secs(3600));
        let _waiting = UnixStream::connect(&host.socket).unwrap();
        for _ in 0..3 {
            host.step();
        }
        assert!(host.host.pending.is_empty(), "accepted while paused");
        host.host.accept_paused_until = Some(Instant::now());
        host.step_until(|host| host.pending.len() == 1);
        assert_eq!(host.host.accept_paused_until, None);
    }

    /// Holds the test process at its descriptor limit: lowers the soft
    /// `RLIMIT_NOFILE` to a few above the lowest free descriptor and fills
    /// every free slot below it, so the next descriptor anything asks for
    /// fails with `EMFILE`. Dropping it restores the limit, then closes the
    /// fillers.
    ///
    /// The limit is process-wide. That is safe under nextest, which runs
    /// each test in a process of its own, and under libtest with the one
    /// test thread this crate's tests need anyway (INTERNALS.md, R-1JM4B),
    /// as long as the limit is always restored: the guard exists from the
    /// moment the limit is lowered, so a premise that fails while it fills
    /// the slots still restores it as the panic unwinds, and a restore that
    /// fails on the normal path fails the test rather than leaving later
    /// tests in the same process short of descriptors.
    struct OutOfDescriptors {
        old: libc::rlimit,
        /// The descriptor the fillers are duplicates of. Kept open, since
        /// closing it would free a slot.
        source: std::fs::File,
        fillers: Vec<OwnedFd>,
    }

    impl OutOfDescriptors {
        fn new() -> Self {
            let source = std::fs::File::open("/dev/null").unwrap();
            // SAFETY: rlimit is plain data, filled by getrlimit.
            let mut old: libc::rlimit = unsafe { std::mem::zeroed() };
            assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut old) }, 0);
            let first = dup_of(&source).expect("a free descriptor");
            let lower = libc::rlimit {
                rlim_cur: first.as_raw_fd() as libc::rlim_t + 8,
                rlim_max: old.rlim_max,
            };
            assert!(lower.rlim_cur <= old.rlim_cur, "premise: a lower limit");
            // SAFETY: lowering this process's own soft limit.
            assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &lower) }, 0);
            // From here on the guard restores the limit, whatever fails.
            let mut guard = Self {
                old,
                source,
                fillers: vec![first],
            };
            while let Some(fd) = dup_of(&guard.source) {
                guard.fillers.push(fd);
            }
            assert_eq!(
                io::Error::last_os_error().raw_os_error(),
                Some(libc::EMFILE),
                "premise: the descriptors ran out"
            );
            guard
        }
    }

    /// A close-on-exec duplicate of `file`, at the lowest free descriptor;
    /// `None` when none can be had (errno says why).
    fn dup_of(file: &std::fs::File) -> Option<OwnedFd> {
        // SAFETY: duplicating a descriptor this test owns.
        let fd = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) };
        // SAFETY: fcntl returned a fresh descriptor.
        (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) })
    }

    impl Drop for OutOfDescriptors {
        /// Restore the limit, then (as the fields drop) close the fillers.
        /// A failed restore fails the test, except while a panic already
        /// unwinds, where a second panic would abort the process and hide
        /// the first.
        fn drop(&mut self) {
            // SAFETY: restoring this process's own limit.
            let restored = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &self.old) } == 0;
            if !std::thread::panicking() {
                assert!(
                    restored,
                    "restoring the descriptor limit: {}",
                    io::Error::last_os_error()
                );
            }
        }
    }

    /// A host out of descriptors stops accepting for `ACCEPT_PAUSE`, then
    /// accepts the connection that waited.
    ///
    /// Why: CONTRACT.md ("Resource bounds") promises that a host out of
    /// descriptors stops accepting for a moment rather than retrying at
    /// once: the connection stays queued and the listener readable, so
    /// retrying at once would spin a CPU for as long as the shortage lasts.
    /// And the pause must be a real one, ahead of the failure, or the next
    /// iteration would retry at once anyway. Spec: with a connection queued
    /// and the test process out of descriptors, one iteration accepts
    /// nothing and sets the pause to end `ACCEPT_PAUSE` after the failure;
    /// once descriptors are free again, the connection is accepted, no
    /// sooner than the pause's end, and the pause is cleared.
    #[test]
    fn running_out_of_descriptors_pauses_accepting() {
        let mut host = Stepped::new();
        let _waiting = UnixStream::connect(&host.socket).unwrap();
        let full = OutOfDescriptors::new();
        let before = Instant::now();
        host.step();
        let after = Instant::now();
        drop(full);
        assert!(host.host.pending.is_empty(), "premise: the accept failed");
        let until = host.host.accept_paused_until.expect("accepting is paused");
        assert!(
            until >= before + ACCEPT_PAUSE && until <= after + ACCEPT_PAUSE,
            "the pause ends ACCEPT_PAUSE after the failure"
        );
        host.step_until(|host| host.pending.len() == 1);
        assert!(Instant::now() >= until, "accepted during the pause");
        assert_eq!(host.host.accept_paused_until, None);
    }

    /// `listen` fails with an error naming socket creation when no socket
    /// can be created, before it touches the path.
    ///
    /// Why: the error is the reason a failed start reports (CONTRACT.md,
    /// "Start and readiness"), so it has to name the step that failed. A
    /// `listen` that missed the failed `socket` call would wrap descriptor
    /// -1 and go on to bind with it, and the start would report a bind
    /// failure on a path that is fine, or worse. Spec: with the test
    /// process out of descriptors, `listen` on a short unused path returns
    /// an error that starts with "creating a socket", and no file appears at
    /// the path.
    #[test]
    fn listen_reports_a_socket_that_cannot_be_created() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s");
        let full = OutOfDescriptors::new();
        let result = listen(&path);
        drop(full);
        let Err(error) = result else {
            panic!("listen succeeded without a descriptor to spare");
        };
        assert!(
            error.starts_with("creating a socket"),
            "the error names another step: {error}"
        );
        assert!(!path.exists(), "a file was made at the path");
    }

    /// An idle iteration waits in poll instead of returning at once.
    ///
    /// Why: a host that polls for something that is always ready (an empty
    /// stdin pipe is always writable) spins a CPU for as long as it lives,
    /// while everything else still appears to work. Spec: with silent output
    /// pipes, a connected client and nothing queued either way, one
    /// iteration lasts at least most of its 20 ms timeout.
    #[test]
    fn an_idle_iteration_waits_in_poll() {
        let mut host = Stepped::new();
        let _peer = host.connect(false);
        assert!(host.host.input.is_empty() && host.client().outgoing.is_empty());
        let started = Instant::now();
        host.step();
        assert!(
            started.elapsed() >= Duration::from_millis(15),
            "an idle iteration returned after {:?}",
            started.elapsed()
        );
    }

    /// A wakeup on the signal pipe is drained in full.
    ///
    /// Why: a pipe left readable makes every later poll return at once, so
    /// the host would spin forever after its first signal. Spec: with 100
    /// bytes in the signal pipe (more than one read of the drain takes), one
    /// iteration leaves the pipe empty.
    ///
    /// With a signal pipe the loop has no 20 ms fallback, so a host that
    /// left the pipe out of its poll set would wait in `poll` for good. A
    /// silent connection waiting for its `Hello`, with its deadline a second
    /// ahead, gives the iteration a deadline of its own: such a host then
    /// returns after that second, without draining, and the check below
    /// fails instead of the test hanging. A waiting connection rather than
    /// an accept pause, because the step clears a pause that has run out
    /// before it computes the timeout, so a test descheduled for that second
    /// would be back to an unbounded poll; a waiting connection is expired
    /// only after the poll, so a deadline already past gives a zero timeout.
    #[test]
    fn a_signal_wakeup_is_drained_in_full() {
        let mut host = Stepped::new();
        let (read, write) = signal_pipe();
        host.host.signals = Some(read);
        // The write end stays open, as the real one does: a closed one would
        // leave the pipe readable at end of file.
        let mut write = std::fs::File::from(write);
        write.write_all(&[0u8; 100]).unwrap();
        let _silent = UnixStream::connect(&host.socket).unwrap();
        host.host.accept();
        assert_eq!(host.host.pending.len(), 1, "premise: the connection waits");
        host.host.pending[0].deadline = Instant::now() + Duration::from_secs(1);
        host.step();
        let mut fd = libc::pollfd {
            fd: host.host.signals.as_ref().unwrap().as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd, no wait.
        assert_eq!(
            unsafe { libc::poll(&mut fd, 1, 0) },
            0,
            "the pipe is still readable"
        );
    }

    // ---- Connections waiting for their Hello --------------------------------

    /// Connections waiting for their `Hello` are accepted at most
    /// `MAX_PENDING_CONNECTIONS` per iteration, capped at that many by
    /// closing the oldest, kept while silent or partway through a `Hello`,
    /// and closed at their deadline.
    ///
    /// Why: a peer that connects and says nothing must not hold a
    /// descriptor for good, nor crowd out the client (CONTRACT.md,
    /// "Connections and version negotiation"), while a client whose `Hello`
    /// arrives late or in pieces must still get in. Accepting is bounded per
    /// iteration apart from the cap: peers connecting as fast as the host
    /// accepts could otherwise keep one iteration accepting for good, away
    /// from the pipes, the client and a SIGTERM. Spec: of
    /// `MAX_PENDING_CONNECTIONS + 3` silent connections, one iteration
    /// accepts `MAX_PENDING_CONNECTIONS` and closes none; the next accepts
    /// the other 3 and closes the 3 oldest; the rest wait across iterations;
    /// one that sent 3 bytes of its `Hello` keeps waiting and is welcomed
    /// when the rest arrives; the others are closed once their deadline has
    /// passed.
    #[test]
    fn connections_waiting_for_hello_are_capped_kept_and_expired() {
        const EXTRA: usize = 3;
        // `listen` asks for a backlog of 64; a connection past it could be
        // refused or left unaccepted, and the test would mistake that for
        // the cap.
        assert!(
            MAX_PENDING_CONNECTIONS + EXTRA <= 64,
            "premise: every connection fits the listen backlog"
        );
        assert!(
            EXTRA < MAX_PENDING_CONNECTIONS,
            "premise: closing the {EXTRA} oldest leaves the half-sent Hello's connection waiting"
        );
        let mut host = Stepped::new();
        let mut peers: Vec<Peer> = (0..MAX_PENDING_CONNECTIONS + EXTRA)
            .map(|_| Peer::raw(&host.socket))
            .collect();
        host.step();
        assert_eq!(host.host.pending.len(), MAX_PENDING_CONNECTIONS);
        for peer in &mut peers[..EXTRA] {
            assert!(peer.fill(), "closed in the first iteration");
        }
        host.step();
        assert_eq!(host.host.pending.len(), MAX_PENDING_CONNECTIONS);
        for peer in &mut peers[..EXTRA] {
            peer.wait_closed();
        }
        for _ in 0..3 {
            host.step();
        }
        assert_eq!(
            host.host.pending.len(),
            MAX_PENDING_CONNECTIONS,
            "silence alone closes nothing before the deadline"
        );
        let hello = encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        peers[EXTRA].write(&mut host, &hello[..3]);
        host.step_until(|host| host.pending.iter().any(|pending| pending.buf.len() == 3));
        host.step();
        assert_eq!(host.host.pending.len(), MAX_PENDING_CONNECTIONS);
        peers[EXTRA].write(&mut host, &hello[3..]);
        assert_eq!(
            peers[EXTRA].recv(&mut host),
            Some(HostMessage::Welcome { version: 1 })
        );
        for pending in &mut host.host.pending {
            pending.deadline = Instant::now();
        }
        host.step();
        assert!(host.host.pending.is_empty());
        for peer in &mut peers[EXTRA + 1..] {
            peer.wait_closed();
        }
    }

    /// A connection that sends `MAX_BEFORE_HELLO` bytes without a whole
    /// frame is closed at once, not at its deadline.
    ///
    /// Why: a `Hello` is 10 bytes in every version, so that much without a
    /// frame is something other than a `Hello`; reading on would let each
    /// waiting connection hold up to a maximum frame of the host's memory,
    /// and keeping it until its deadline would let silent and broken peers
    /// crowd out a real client for that long (CONTRACT.md, "Connections and
    /// version negotiation"). Spec: the start of a frame claiming 1000
    /// bytes, followed by filler up to `MAX_BEFORE_HELLO` bytes in all, from
    /// a connection whose deadline is an hour away, gets the connection
    /// closed within a few iterations, with no reply.
    #[test]
    fn a_connection_without_a_hello_where_one_fits_is_closed() {
        const CLAIMED: usize = 1000;
        assert!(
            MAX_BEFORE_HELLO < 4 + CLAIMED,
            "premise: MAX_BEFORE_HELLO bytes never complete the frame, so only the read-ahead bound can close it"
        );
        let mut host = Stepped::new();
        let mut peer = Peer::raw(&host.socket);
        let mut bytes = (CLAIMED as u32).to_be_bytes().to_vec();
        bytes.resize(MAX_BEFORE_HELLO, 0x10);
        peer.write(&mut host, &bytes);
        host.step_until(|host| host.pending.len() == 1);
        // Out of the deadline's way: only the read-ahead may close it now.
        host.host.pending[0].deadline = Instant::now() + Duration::from_secs(3600);
        for _ in 0..5 {
            if host.host.pending.is_empty() {
                break;
            }
            host.step();
        }
        assert!(host.host.pending.is_empty(), "the connection is kept");
        peer.wait_closed();
        assert!(peer.buf.is_empty(), "no reply");
    }

    // ---- The client's buffer and a closed connection ------------------------

    /// While held frames fill the client's buffer and nothing is queued for
    /// it, the host stops reading the client and leaves it out of poll; once
    /// the program takes input again, the held frames are acted on.
    ///
    /// Why: reading on would grow the host without bound, and polling the
    /// socket with no events behaves differently by platform (once the peer
    /// closed, Linux reports a hangup at once, every time; macOS reports
    /// nothing), so the host leaves such a client alone on both (CONTRACT.md,
    /// "Input"; INTERNALS.md, R-1V0H3). The buffer is the host's bound on one
    /// client's unacted frames: one maximum frame, exactly, which is also the
    /// least the contract lets it hold. Spec: with the stdin pipe full, a
    /// pending cost of `MAX_PENDING_INPUT`, and `MAX_INPUT` `Input`s sent
    /// until the host stops reading, its buffer holds exactly
    /// `MAX_FRAME + 4` bytes and stays there once everything queued is
    /// written, the pending cost is unchanged, the client's poll events are
    /// none, and an iteration with nothing else to do waits most of its
    /// 20 ms timeout; once the pipe is read again, every `Input` sent is
    /// accepted and acknowledged.
    #[test]
    fn a_client_whose_held_frames_fill_its_buffer_is_not_polled() {
        assert!(
            MAX_INPUT + 2 * INPUT_COST < MAX_PENDING_INPUT,
            "premise: the bound lies more than one INPUT_COST above what a filling Input leaves"
        );
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        fill_the_pipe(&mut host, &mut peer);
        top_up(&mut host, &mut peer, MAX_PENDING_INPUT);
        let frame = encode_client(&ClientMessage::Input(vec![b'x'; MAX_INPUT]));
        let mut backlog: Vec<u8> = Vec::new();
        let mut total = host.host.input_accepted;
        let deadline = Instant::now() + PATIENCE;
        while host.client().buf.len() < MAX_FRAME + 4
            && client_events(host.client()) & libc::POLLIN != 0
        {
            assert!(Instant::now() < deadline, "the host's buffer never filled");
            if backlog.len() < frame.len() {
                backlog.extend(&frame);
                total += MAX_INPUT as u64;
            }
            match peer.stream.write(&backlog) {
                Ok(n) => {
                    backlog.drain(..n);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => panic!("writing to the host: {error}"),
            }
            host.step();
        }
        assert_eq!(host.client().buf.len(), MAX_FRAME + 4, "one maximum frame");
        host.step_until(|host| host.client.as_ref().unwrap().outgoing.is_empty());
        assert_eq!(host.client().buf.len(), MAX_FRAME + 4, "not read further");
        assert_eq!(host.host.input_cost, MAX_PENDING_INPUT, "still stuck");
        assert_eq!(client_events(host.client()), 0);
        let started = Instant::now();
        host.step();
        assert!(
            started.elapsed() >= Duration::from_millis(15),
            "an iteration with the client at its limit returned after {:?}",
            started.elapsed()
        );
        host.release_stdin();
        peer.write(&mut host, &backlog);
        peer.until(
            &mut host,
            |m| matches!(m, HostMessage::InputAck { end, .. } if *end == total),
        );
    }

    /// A close is acted on in full even when what the client sent before it
    /// would take the host's buffer past its limit.
    ///
    /// Why: a hangup means the peer is gone, so the host acts on what it
    /// buffered and then reads up to one more buffer's worth of what the
    /// socket holds, beyond the buffer limit, and acts on that too
    /// (INTERNALS.md, R-1V0H3, "A closed connection"). Reading only up to
    /// the limit would leave a `Shutdown` in the socket of a client the host
    /// then no longer polls (its held input fills the buffer and nothing is
    /// queued for it), and the host would run on until the program reads
    /// again. Spec: with the stdin pipe full, a pending cost of
    /// `MAX_PENDING_INPUT` and held `Input`s filling the host's buffer to
    /// 100 000 bytes short of `MAX_FRAME + 4`, more than that of further
    /// `Input`s and a `Shutdown` written in one write and the connection
    /// closed, the host ends within a few iterations, with `Shutdown`.
    #[test]
    fn a_close_is_acted_on_beyond_the_buffer_limit() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        set_buffer(peer.stream.as_raw_fd(), libc::SO_SNDBUF, 1 << 20);
        fill_the_pipe(&mut host, &mut peer);
        top_up(&mut host, &mut peer, MAX_PENDING_INPUT);
        // Frames far smaller than `MAX_INPUT`, so that what goes past the
        // buffer limit (one to two frames) fits the socket in one write
        // even where the system caps socket buffers at a few hundred KiB.
        let frame = encode_client(&ClientMessage::Input(vec![b'x'; 120_000]));
        let target = MAX_FRAME + 4 - 100_000;
        let stream: Vec<u8> = frame.repeat(target / frame.len() + 2);
        let (before, after) = stream.split_at(target);
        peer.write(&mut host, before);
        host.step_until(|host| host.client.as_ref().unwrap().buf.len() == target);
        host.step_until(|host| host.client.as_ref().unwrap().outgoing.is_empty());
        let mut rest = after.to_vec();
        rest.extend(encode_client(&ClientMessage::Shutdown));
        assert!(
            rest.len() > MAX_FRAME + 4 - target,
            "premise: more than fits"
        );
        let written = peer.stream.write(&rest).unwrap();
        assert_eq!(written, rest.len(), "premise: the socket holds all of it");
        drop(peer);
        host.wait_for_client(libc::POLLHUP);
        let mut iterations = 0;
        let ended = loop {
            iterations += 1;
            assert!(iterations <= 5, "the host did not end at the close");
            if let Some(ended) = host.host.step() {
                break ended;
            }
        };
        assert_eq!(ended, Ended::Shutdown);
    }

    /// A `Shutdown` the client sent before closing ends the host even when a
    /// reply was still queued for it, so that the write to the closed
    /// connection fails first.
    ///
    /// Why: a stop client may send `Shutdown` and close without waiting
    /// (CONTRACT.md, "Connections and version negotiation"). Poll then
    /// reports the socket writable and hung up at once, and a host that
    /// dropped the client on the failed write, or read nothing more from it
    /// with nothing buffered, would never act on the `Shutdown` and would
    /// run on for good. Spec: with an `InfoReply` queued and unwritten, a
    /// `Shutdown` written and the connection closed, the next iteration
    /// drops the client, and the host ends in the one after.
    #[test]
    fn a_shutdown_before_a_close_is_acted_on_although_a_reply_waits() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        peer.send(&mut host, &ClientMessage::Info);
        host.wait_for_client(libc::POLLIN);
        host.step();
        assert!(
            host.queued()
                .iter()
                .any(|m| matches!(m, HostMessage::InfoReply(_))),
            "premise: the reply is queued, not written"
        );
        peer.send(&mut host, &ClientMessage::Shutdown);
        drop(peer);
        host.wait_for_client(libc::POLLHUP);
        host.step();
        assert!(host.host.client.is_none(), "the client was dropped");
        assert_eq!(host.host.step(), Some(Ended::Shutdown));
    }

    /// A failed write closes the client at once, and what it sent before is
    /// still acted on.
    ///
    /// Why: a peer that shut down only its reading side makes every write
    /// fail while poll reports no hangup, so the failed write is the only
    /// sign the connection is gone (CONTRACT.md, "Connections and version
    /// negotiation": a failed write is a close); a host that kept such a
    /// client would keep the next client out with `Busy`. Spec (Linux,
    /// where that shutdown makes `send` fail with EPIPE and poll report the
    /// socket writable only): with an `InfoReply` queued, a `Shutdown`
    /// written and the peer's reading side shut down, one iteration drops
    /// the client and acts on the `Shutdown`.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_failed_write_closes_the_client_and_still_acts_on_what_it_sent() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        peer.send(&mut host, &ClientMessage::Info);
        host.wait_for_client(libc::POLLIN);
        host.step();
        assert!(
            host.queued()
                .iter()
                .any(|m| matches!(m, HostMessage::InfoReply(_))),
            "premise: the reply is queued, not written"
        );
        peer.send(&mut host, &ClientMessage::Shutdown);
        peer.stream.shutdown(std::net::Shutdown::Read).unwrap();
        host.step();
        assert!(host.host.client.is_none(), "the client was dropped");
        assert_eq!(host.host.ended, Some(Ended::Shutdown));
    }

    /// A closed connection's `Input`s are accepted while they fit under
    /// `MAX_PENDING_INPUT`, one that fits exactly included; from the first
    /// that does not, none is, even one that would fit; the control frames
    /// after them still act.
    ///
    /// Why: a closed connection's frames bypass the pending-input bound, so
    /// that a `Shutdown` behind held input is never lost; without a cut its
    /// input could take pending input far past the bound (a buffer of
    /// one-byte `Input`s is over a million segments). The contract asks that
    /// the host accept a prefix of a connection's `Input`s (CONTRACT.md,
    /// "Connections and version negotiation"), so a smaller `Input` after
    /// the cut must not slip in; where the cut falls is this build's
    /// (INTERNALS.md, R-1V0H3). Spec: with the client marked gone and
    /// nothing pending, a buffer of a `MAX_INPUT` `Input`, one that fits
    /// exactly, a one-byte one and an `Info` is consumed whole, with the
    /// first two accepted, the pending cost exactly `MAX_PENDING_INPUT`, the
    /// connection's input cut and no reply queued; a buffer of two
    /// `MAX_INPUT` `Input`s, a one-byte one and a `Shutdown` gets the first
    /// accepted, neither of the others, and the host ending.
    #[test]
    fn a_closed_connections_input_is_accepted_while_it_fits_then_cut() {
        let input = |len: usize| encode_client(&ClientMessage::Input(vec![b'i'; len]));
        let act_as_gone = |frames: Vec<u8>| {
            let mut host = Stepped::new();
            let peer = host.connect(false);
            let client = host.host.client.as_mut().unwrap();
            client.gone = true;
            client.buf = frames;
            host.host.act_on_buffered();
            (host, peer)
        };

        // What is left of the bound once a `MAX_INPUT` `Input` and the
        // charge of a second one are taken from it.
        let exact = MAX_PENDING_INPUT.saturating_sub(MAX_INPUT + 2 * INPUT_COST);
        assert!(
            (1..=MAX_INPUT).contains(&exact),
            "premise: after one MAX_INPUT Input, an Input of {exact} bytes fills the bound exactly"
        );
        assert!(
            2 * (MAX_INPUT + INPUT_COST) > MAX_PENDING_INPUT,
            "premise: a second MAX_INPUT Input does not fit beside the first"
        );
        assert!(
            MAX_INPUT + 2 * INPUT_COST < MAX_PENDING_INPUT,
            "premise: a one-byte Input fits beside a MAX_INPUT one, so only the cut refuses it"
        );
        let (host, _peer) = act_as_gone(
            [
                input(MAX_INPUT),
                input(exact),
                input(1),
                encode_client(&ClientMessage::Info),
            ]
            .concat(),
        );
        assert!(host.client().buf.is_empty(), "every frame was acted on");
        assert_eq!(host.host.input_accepted, (MAX_INPUT + exact) as u64);
        assert_eq!(host.host.input_cost, MAX_PENDING_INPUT);
        assert!(host.client().input_cut);
        assert!(host.client().outgoing.is_empty(), "a reply was queued");

        let (host, _peer) = act_as_gone(
            [
                input(MAX_INPUT),
                input(MAX_INPUT),
                input(1),
                encode_client(&ClientMessage::Shutdown),
            ]
            .concat(),
        );
        assert_eq!(
            host.host.input_accepted, MAX_INPUT as u64,
            "an Input after the cut was accepted"
        );
        assert_eq!(host.host.ended, Some(Ended::Shutdown));
    }

    // ---- The outgoing queue and the pending-input bound ---------------------

    /// The queue for a stream stays between `OUTGOING_HIGH_WATER` and one
    /// frame more while the client does not read, its running total of
    /// unsent bytes stays exact, and a client that then reads still gets
    /// every byte, in order, each tagged with its pipe.
    ///
    /// Why: the outgoing queue is part of the host's memory bound, which
    /// must not grow with the journal, and a slow client must lose nothing
    /// (CONTRACT.md, "Resource bounds" and "Reading"; INTERNALS.md,
    /// R-1V0H3). The running total is what the high-water check reads, so a
    /// total that drifted from the queue would move the bound. Spec: with
    /// 4 MiB journaled in 100-byte pieces alternating between stdout and
    /// stderr (so no `Output` frame holds more than 100 bytes) and a client
    /// that does not read, the queue's unsent bytes stay within those bounds
    /// and equal to the running total over five iterations; reading it all
    /// then yields contiguous output up to the journal's end, each piece
    /// from the pipe it was journaled from.
    #[test]
    fn the_stream_queue_stays_at_the_high_water_mark() {
        const JOURNALED: usize = 4 << 20;
        const PIECE: usize = 100;
        const PIECES: usize = JOURNALED / PIECE;
        const CAP: u64 = 8 << 20;
        // Every piece is a run of its own, and the journal promises to keep
        // whatever fits the cap at `RUN_CHARGE_LIMIT` per run: a trimmed
        // journal would answer the read from 0 with a gap.
        assert!(
            (PIECES * PIECE) as u64 + PIECES as u64 * crate::tunables::RUN_CHARGE_LIMIT <= CAP,
            "premise: the journal keeps every piece"
        );
        // The socket's buffers take a few hundred KiB at most (Linux caps a
        // send buffer near 416 KiB); 1 MiB leaves room on any platform.
        assert!(
            JOURNALED >= 2 * OUTGOING_HIGH_WATER + (1 << 20),
            "premise: the queue reaches the high-water mark after the socket fills, and stays there"
        );
        let mut host = stepped_on(tempfile::tempdir().unwrap(), None, idle_child, CAP);
        let stream_of = |piece: u64| {
            if piece.is_multiple_of(2) {
                Stream::Stdout
            } else {
                Stream::Stderr
            }
        };
        for piece in 0..PIECES as u64 {
            host.host
                .journal
                .push_output(stream_of(piece), &[b'a'; PIECE]);
        }
        let frame = encode_host(&HostMessage::Output {
            offset: 0,
            stream: Stream::Stdout,
            data: vec![b'a'; PIECE],
        })
        .len();
        let mut peer = host.connect(false);
        peer.send(&mut host, &ClientMessage::Read(0));
        for _ in 0..5 {
            host.step();
            let unsent = host.unsent();
            assert!(unsent >= OUTGOING_HIGH_WATER, "only {unsent} queued");
            assert!(unsent <= OUTGOING_HIGH_WATER + frame, "{unsent} queued");
        }
        let end = host.host.journal.end();
        let mut next = 0;
        let deadline = Instant::now() + PATIENCE;
        while next < end {
            assert!(Instant::now() < deadline, "the stream stalled at {next}");
            host.step();
            peer.fill();
            while let Some(message) = peer.take() {
                match message {
                    HostMessage::Output {
                        offset,
                        stream,
                        data,
                    } => {
                        assert_eq!(offset, next, "contiguous output");
                        assert_eq!(stream, stream_of(offset / PIECE as u64), "at {offset}");
                        next += data.len() as u64;
                    }
                    other => panic!("unexpected {other:?}"),
                }
            }
        }
        assert_eq!(next, end);
    }

    /// A stepped host whose client has a stream open and frames queued for
    /// it totalling exactly `OUTGOING_HIGH_WATER` bytes, none started, with
    /// more output in the journal behind them. Returns the peer too, which
    /// must stay open (and unread) for as long as the test runs.
    ///
    /// The frames are the stream's own: the journal holds pieces alternating
    /// between stdout and stderr (so each starts a run, and a frame of its
    /// own), sized so that the `Output` frames of the first ones add up to
    /// the mark exactly, and the first refill queues those. The fixture never steps once the stream is open: an iteration
    /// would write part of the queue to the socket and move the total off
    /// the mark, so it opens the stream and refills by calling the host
    /// directly. A refill that went on at the mark fails the premise here.
    fn at_the_high_water_mark() -> (Stepped, Peer) {
        const PIECE: usize = 1024;
        const MORE: usize = 4;
        let frame = |offset: u64, len: usize| {
            encode_host(&HostMessage::Output {
                offset,
                stream: Stream::Stdout,
                data: vec![b'a'; len],
            })
            .len()
        };
        let header = frame(0, 1) - 1;
        assert_eq!(
            frame(1 << 40, PIECE),
            header + PIECE,
            "premise: an Output frame's header has one length"
        );
        // Piece lengths whose frames come to the mark: whole pieces, a half
        // one where a whole one would leave less than a frame's header, and
        // whatever is left to finish.
        let mut lens = Vec::new();
        let mut left = OUTGOING_HIGH_WATER;
        while left > 0 {
            let len = if left <= header + PIECE {
                left - header
            } else if left - (header + PIECE) <= header {
                PIECE / 2
            } else {
                PIECE
            };
            lens.push(len);
            left -= header + len;
        }
        let at_mark = lens.len();
        lens.extend([PIECE; MORE]);
        let bytes: usize = lens.iter().sum();
        let cap = 1 << 20;
        assert!(
            bytes as u64 + lens.len() as u64 * crate::tunables::RUN_CHARGE_LIMIT <= cap,
            "premise: the journal keeps every piece"
        );
        // The journal's blocks hold `MAX_OUTPUT_CHUNK` bytes each, and an
        // `Output` frame ends at a block's end as well as at a run's. Whole
        // pieces fill blocks exactly, and the half piece and the last one
        // share one piece's slot, so no piece reaching the mark crosses a
        // block and each is a frame of its own.
        assert!(
            crate::protocol::MAX_OUTPUT_CHUNK.is_multiple_of(PIECE),
            "premise: whole pieces fill a journal block exactly"
        );
        let mut host = stepped_on(tempfile::tempdir().unwrap(), None, idle_child, cap);
        let peer = host.connect(false);
        assert_eq!(host.unsent(), 0, "premise: Welcome is out");
        for (piece, len) in lens.iter().enumerate() {
            let stream = if piece.is_multiple_of(2) {
                Stream::Stdout
            } else {
                Stream::Stderr
            };
            host.host.journal.push_output(stream, &vec![b'a'; *len]);
        }
        host.host.handle(ClientMessage::Read(0));
        host.host.refill_outgoing();
        assert_eq!(
            host.client().outgoing.len(),
            at_mark,
            "premise: the refill queued exactly the pieces that reach the mark"
        );
        assert_eq!(host.unsent(), OUTGOING_HIGH_WATER, "premise: at the mark");
        (host, peer)
    }

    /// The stream queue is refilled only while less than
    /// `OUTGOING_HIGH_WATER` waits unsent: at the mark exactly, nothing more
    /// is queued, though more output is ready.
    ///
    /// Why: whatever is queued counts against the reply budget, so a refill
    /// that went one frame past the mark here would hold back the client's
    /// next frame (see `a_frame_at_the_high_water_mark_is_acted_on`); for a
    /// client that has stopped reading, that frame would then wait for
    /// good. The terminal host has the same test for the same reason. Spec:
    /// with frames totalling exactly the mark queued and more stream
    /// records ready, a refill leaves the queue and its unsent total as they
    /// were.
    #[test]
    fn the_stream_queue_is_not_refilled_at_the_high_water_mark() {
        let (mut host, _peer) = at_the_high_water_mark();
        let frames = host.client().outgoing.len();
        host.host.refill_outgoing();
        assert_eq!(host.client().outgoing.len(), frames, "a frame was queued");
        assert_eq!(host.unsent(), OUTGOING_HIGH_WATER);
    }

    /// A frame the client sends while exactly `OUTGOING_HIGH_WATER` waits
    /// unsent is acted on: the reply budget holds frames back only past the
    /// mark.
    ///
    /// Why: a frame held at the mark waits until the client reads, so for a
    /// client that has stopped reading it waits for good. For a `Shutdown`
    /// that is the difference between the host cutting off stdin and ending
    /// at its flush bound, and the program going on reading input
    /// (CONTRACT.md, "Ending" and "Input"). Acting at the mark keeps the
    /// queue within the bound, one reply past it at most. The terminal host
    /// pins the same boundary. A direct call acts on the buffered frame
    /// because an iteration would first write part of the queue
    /// (see `at_the_high_water_mark`). Spec: with frames totalling
    /// exactly the mark queued and an encoded `Shutdown` in the client's
    /// buffer, acting on the buffer ends the host with `Shutdown` and
    /// empties the buffer.
    #[test]
    fn a_frame_at_the_high_water_mark_is_acted_on() {
        let (mut host, _peer) = at_the_high_water_mark();
        host.host.client.as_mut().unwrap().buf = encode_client(&ClientMessage::Shutdown);
        host.host.act_on_buffered();
        assert_eq!(
            host.host.ended,
            Some(Ended::Shutdown),
            "the Shutdown was held"
        );
        assert!(host.client().buf.is_empty());
    }

    /// An `Input` accepted in an iteration is handed to the stdin pipe in
    /// that same iteration.
    ///
    /// Why: the pipe is polled only while input waits for it, so at the
    /// poll of the iteration that reads an `Input` it was not in the poll
    /// set; writing at the end of the iteration is what saves the `Input`
    /// another trip through `poll` before it reaches the program. Without
    /// that it would still arrive, one iteration later, so this pins the
    /// loop's latency rather than its correctness. Spec: with a connected
    /// client and nothing pending, an `Input` of 3 bytes that has arrived
    /// in the socket is, after one iteration, accepted and written whole,
    /// and the pipe holds exactly its bytes.
    #[test]
    fn input_is_written_in_the_iteration_that_accepts_it() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        assert!(
            host.host.input.is_empty() && host.client().buf.is_empty(),
            "premise: nothing pending, so the iteration's poll leaves stdin out"
        );
        peer.stream
            .write_all(&encode_client(&ClientMessage::Input(b"abc".to_vec())))
            .unwrap();
        host.wait_for_client(libc::POLLIN);
        host.step();
        assert_eq!(
            host.host.input_accepted, 3,
            "premise: the Input was accepted"
        );
        assert_eq!(host.host.input_written, 3);
        let reader = host.stdin.as_ref().unwrap();
        crate::spawn::set_nonblocking(reader.as_raw_fd()).unwrap();
        let mut buf = [0u8; 16];
        // SAFETY: reading into a valid buffer from a non-blocking pipe.
        let n = unsafe { libc::read(reader.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
        assert_eq!(n, 3);
        assert_eq!(&buf[..3], b"abc");
    }

    /// When the stdin pipe has room at the poll, the host writes pending
    /// input before it reads the client, so an `Info` read in that
    /// iteration reports the input written so far, this write included.
    ///
    /// Why: the end-of-iteration write would still deliver the input, so a
    /// host that skipped the write on the pipe's own event would lose no
    /// bytes; what it would get wrong is `Info`, whose `input_written` would
    /// lag the pipe by one iteration, and the pipe would wait out a whole
    /// read of the client before it is fed. This pins the order the loop
    /// promises: whatever the poll found ready on stdin is served before
    /// the client's frames are acted on. Spec: with input pending behind a
    /// full stdin pipe, once the pipe is emptied and an `Info` has arrived
    /// in the socket (both descriptors ready, checked without stepping),
    /// one iteration queues an `InfoReply` whose `input_written` is greater
    /// than the host's `input_written` before that iteration.
    #[test]
    fn an_info_read_with_stdin_writable_sees_this_iterations_write() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        fill_the_pipe(&mut host, &mut peer);
        let before = host.host.input_written;
        assert!(
            !host.host.input.is_empty(),
            "premise: input waits for the pipe, so the poll includes stdin"
        );
        // Play a program that reads its input once: the pipe empties, but
        // nothing reads it from now on, so only the host's writes move
        // `input_written`.
        let reader = host.stdin.as_ref().unwrap().as_raw_fd();
        crate::spawn::set_nonblocking(reader).unwrap();
        host.read_stdin();
        peer.stream
            .write_all(&encode_client(&ClientMessage::Info))
            .unwrap();
        host.wait_for_client(libc::POLLIN);
        let mut stdin = libc::pollfd {
            fd: host.host.stdin.as_ref().unwrap().as_raw_fd(),
            events: libc::POLLOUT,
            revents: 0,
        };
        // SAFETY: one valid pollfd; a zero timeout only samples readiness.
        unsafe { libc::poll(&mut stdin, 1, 0) };
        assert!(
            stdin.revents & libc::POLLOUT != 0,
            "premise: the emptied stdin pipe has room"
        );
        host.step();
        let reported = host
            .queued()
            .into_iter()
            .find_map(|message| match message {
                HostMessage::InfoReply(info) => Some(info.input_written),
                _ => None,
            })
            .expect("the Info was answered in this iteration");
        assert!(
            reported > before,
            "the InfoReply says {reported} bytes written, as before the iteration: \
             the pipe's room was not used before the client was read"
        );
    }

    /// An `Input` that fits the pending-input budget exactly is accepted,
    /// the next one waits with every frame after it, and those frames are
    /// acted on once the pipe drains, without the client sending anything
    /// more.
    ///
    /// Why: the bound must hold exactly, neither refusing what fits nor
    /// letting through what does not (CONTRACT.md, "Input"), and frames
    /// after a held `Input` must not overtake it. And the host reads
    /// everything a socket holds at once, so when the bound is reached in
    /// the middle of a read, the rest of what the client sent is already in
    /// the host and no socket event will announce it again: a client waiting
    /// for those frames' replies would wait forever. Spec: with the stdin
    /// pipe full and a pending cost of `MAX_PENDING_INPUT - INPUT_COST - 1`,
    /// one write holding a 1-byte `Input` (which fits exactly), a 4-byte
    /// `Input` and an `Info` leaves, after the iteration that reads it, the
    /// first accepted, the pending cost at exactly `MAX_PENDING_INPUT`, the
    /// other two frames in the host's buffer and no `InfoReply` queued; once
    /// the pipe is read again, the `Info` is answered and the 4-byte `Input`
    /// acknowledged as written.
    #[test]
    fn frames_held_back_by_the_input_bound_are_handled_once_it_drains() {
        assert!(
            MAX_INPUT + 3 * INPUT_COST + 1 < MAX_PENDING_INPUT,
            "premise: the target cost lies more than one INPUT_COST above what a filling Input leaves"
        );
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        fill_the_pipe(&mut host, &mut peer);
        top_up(&mut host, &mut peer, MAX_PENDING_INPUT - INPUT_COST - 1);
        let accepted = host.host.input_accepted;
        let held = [
            encode_client(&ClientMessage::Input(b"tail".to_vec())),
            encode_client(&ClientMessage::Info),
        ]
        .concat();
        let mut bytes = encode_client(&ClientMessage::Input(b"x".to_vec()));
        bytes.extend(&held);
        peer.stream.write_all(&bytes).unwrap();
        host.wait_for_client(libc::POLLIN);
        host.step();
        assert_eq!(
            host.host.input_accepted,
            accepted + 1,
            "the Input that fits exactly"
        );
        assert_eq!(host.host.input_cost, MAX_PENDING_INPUT);
        assert_eq!(host.client().buf, held, "the frames after it wait");
        assert!(
            !host
                .queued()
                .iter()
                .any(|m| matches!(m, HostMessage::InfoReply(_))),
            "the Info waits behind the held Input"
        );
        host.release_stdin();
        peer.until(&mut host, |m| matches!(m, HostMessage::InfoReply(_)));
        assert_eq!(
            peer.until(&mut host, |m| matches!(
                m,
                HostMessage::InputAck { end, .. } if *end == accepted + 5
            )),
            HostMessage::InputAck {
                end: accepted + 5,
                outcome: InputOutcome::Written
            }
        );
    }

    /// A client that takes over shares the pending-input budget with the
    /// input its predecessor left queued: its own is accepted up to what is
    /// left of the budget, and no further.
    ///
    /// Why: accepted input outlives its connection (R-2EFTN), so a budget
    /// counted per connection would let every reconnect during a stuck
    /// program queue another budget's worth, and nothing would bound the
    /// host's memory (R-44FSA). That the budget is shared is contract; the
    /// exact edge is this build's accounting (INTERNALS.md, R-1V0H3).
    /// Spec: with the stdin pipe full, a first
    /// client brings the pending cost to `MAX_PENDING_INPUT - INPUT_COST -
    /// 1`; a second takes over, which leaves that cost as it was (the
    /// premise), and sends a 1-byte `Input` (which fits exactly) and a 4-byte
    /// one in one write. After the iteration that reads them the first is
    /// accepted, the pending cost is exactly `MAX_PENDING_INPUT`, and the
    /// host's buffer holds exactly the second. When the second client then
    /// closes, that held `Input` is still not accepted: what a closed
    /// connection left behind meets a check of its own.
    #[test]
    fn a_newcomers_input_shares_the_budget_with_its_predecessors() {
        assert!(
            MAX_INPUT + 3 * INPUT_COST + 1 < MAX_PENDING_INPUT,
            "premise: the target cost lies more than one INPUT_COST above what a filling Input leaves"
        );
        let mut host = Stepped::new();
        let mut first = host.connect(false);
        fill_the_pipe(&mut host, &mut first);
        let inherited = MAX_PENDING_INPUT - INPUT_COST - 1;
        top_up(&mut host, &mut first, inherited);
        let mut second = host.connect(true);
        assert_eq!(
            host.host.input_cost, inherited,
            "premise: the take-over left the first client's input pending"
        );
        let accepted = host.host.input_accepted;
        let held = encode_client(&ClientMessage::Input(b"tail".to_vec()));
        let mut bytes = encode_client(&ClientMessage::Input(b"x".to_vec()));
        bytes.extend(&held);
        second.stream.write_all(&bytes).unwrap();
        host.wait_for_client(libc::POLLIN);
        host.step();
        assert_eq!(
            host.host.input_accepted,
            accepted + 1,
            "only the Input that fits beside the inherited input is accepted"
        );
        assert_eq!(host.host.input_cost, MAX_PENDING_INPUT);
        assert_eq!(host.client().buf, held, "the Input that does not fit waits");
        host.host.close_client();
        assert_eq!(
            host.host.input_accepted,
            accepted + 1,
            "nor is it accepted once the newcomer has closed"
        );
    }

    /// An `Input` that would take pending input past `MAX_PENDING_INPUT`
    /// waits in the host's buffer with every frame after it, while the
    /// program's output still arrives and a close is still noticed.
    ///
    /// Why: the bound is the backstop that keeps a misbehaving client from
    /// growing the host without limit (CONTRACT.md, "Input"), so it must
    /// hold exactly, not up to one `Input` beyond; frames after the held one
    /// must not overtake it, or replies would arrive out of order with
    /// input; and holding must not cost the program its output or the next
    /// client its connection. Each pending `Input` counts `INPUT_COST`
    /// beyond its data, or a client sending tiny `Input`s would hold a
    /// million of them under the bound. Spec: with the stdin pipe full and a
    /// pending cost of `MAX_PENDING_INPUT - INPUT_COST - 1`, a 2-byte
    /// `Input` (whose data alone would fit, but not with its `INPUT_COST`),
    /// a 1-byte `Input` (which alone would fit exactly) and an `Info` sent
    /// next all stay in the host's buffer over several iterations, the
    /// pending cost stays where it was, and no `InfoReply` is queued; output
    /// the program prints afterwards still arrives; when the client closes,
    /// it is dropped, and a new client without take-over is welcomed.
    #[test]
    fn an_input_that_does_not_fit_waits_with_everything_after_it() {
        assert!(
            MAX_INPUT + 3 * INPUT_COST + 1 < MAX_PENDING_INPUT,
            "premise: the target cost lies more than one INPUT_COST above what a filling Input leaves"
        );
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        peer.send(&mut host, &ClientMessage::Read(0));
        fill_the_pipe(&mut host, &mut peer);
        let pending = MAX_PENDING_INPUT - INPUT_COST - 1;
        top_up(&mut host, &mut peer, pending);
        let held = [
            encode_client(&ClientMessage::Input(b"xx".to_vec())),
            encode_client(&ClientMessage::Input(b"y".to_vec())),
            encode_client(&ClientMessage::Info),
        ]
        .concat();
        peer.write(&mut host, &held);
        host.step_until(|host| host.client.as_ref().unwrap().buf.len() == held.len());
        for _ in 0..3 {
            host.step();
        }
        assert_eq!(host.client().buf.len(), held.len(), "every frame waits");
        assert_eq!(
            host.host.input_cost, pending,
            "pending input never passes the bound, and nothing overtook"
        );
        assert!(
            !host
                .queued()
                .iter()
                .any(|m| matches!(m, HostMessage::InfoReply(_))),
            "the Info waits behind the held Input"
        );
        host.stdout.as_mut().unwrap().write_all(b"late\n").unwrap();
        peer.output_until(&mut host, Stream::Stdout, "late");
        assert_ne!(
            client_events(host.client()) & libc::POLLIN,
            0,
            "premise: below the buffer limit the socket is polled"
        );
        drop(peer);
        host.step_until(|host| host.client.is_none());
        let _next = host.connect(false);
    }

    /// Replies count against the same budget as the stream: while more than
    /// `OUTGOING_HIGH_WATER` waits unsent, the host acts on none of the
    /// client's frames and reads them only until its buffer holds one
    /// maximum frame; once the client reads, every one is answered.
    ///
    /// Why: a client that keeps sending `Info` without reading its replies
    /// would otherwise grow the host by one reply per request, without bound
    /// (CONTRACT.md, "Input" and "Resource bounds"). Spec: with a client
    /// that sends `Info`s and does not read, the unsent bytes never exceed
    /// `OUTGOING_HIGH_WATER` plus one `InfoReply`; once they exceed the
    /// mark, 1 MiB `Checkpoint`s sent after (rejected when acted on, their
    /// offset being past the end) are buffered unanswered until the buffer
    /// holds `MAX_FRAME + 4` bytes and the socket is polled for writing
    /// only; when the client then reads, every `Info` and `Checkpoint` sent
    /// is answered.
    #[test]
    fn replies_count_against_the_outgoing_budget() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        let reply = info_reply_len();
        let infos = encode_client(&ClientMessage::Info).repeat(1000);
        let mut sent_infos = 0;
        let deadline = Instant::now() + PATIENCE;
        while host.unsent() <= OUTGOING_HIGH_WATER {
            assert!(Instant::now() < deadline, "the replies never piled up");
            peer.write(&mut host, &infos);
            sent_infos += 1000;
            host.step();
            assert!(
                host.unsent() <= OUTGOING_HIGH_WATER + reply,
                "{} unsent",
                host.unsent()
            );
        }
        let unsent = host.unsent();
        let checkpoint = encode_client(&ClientMessage::Checkpoint {
            offset: 1 << 40,
            blob: vec![0; 1 << 20],
        });
        let mut backlog: Vec<u8> = Vec::new();
        let mut sent_checkpoints = 0;
        while host.client().buf.len() < MAX_FRAME + 4 {
            assert!(Instant::now() < deadline, "the host's buffer never filled");
            if backlog.len() < checkpoint.len() {
                backlog.extend(&checkpoint);
                sent_checkpoints += 1;
            }
            match peer.stream.write(&backlog) {
                Ok(n) => {
                    backlog.drain(..n);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => panic!("writing to the host: {error}"),
            }
            host.step();
            assert!(host.unsent() <= unsent, "a reply was queued while over");
        }
        assert_eq!(host.client().buf.len(), MAX_FRAME + 4, "one maximum frame");
        assert_eq!(client_events(host.client()), libc::POLLOUT);
        let (mut infos_answered, mut checkpoints_answered) = (0, 0);
        while infos_answered < sent_infos || checkpoints_answered < sent_checkpoints {
            assert!(Instant::now() < deadline, "not everything was answered");
            if !backlog.is_empty() {
                match peer.stream.write(&backlog) {
                    Ok(n) => {
                        backlog.drain(..n);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                    Err(error) => panic!("writing to the host: {error}"),
                }
            }
            host.step();
            peer.fill();
            while let Some(message) = peer.take() {
                match message {
                    HostMessage::InfoReply(_) => infos_answered += 1,
                    HostMessage::CheckpointRejected {
                        reason: CheckpointRejection::AfterEnd,
                        ..
                    } => checkpoints_answered += 1,
                    other => panic!("unexpected {other:?}"),
                }
            }
        }
        assert_eq!(
            (infos_answered, checkpoints_answered),
            (sent_infos, sent_checkpoints)
        );
    }

    // ---- Ending a connection, and the host --------------------------------

    /// `Shutdown` ends the host as soon as `Goodbye` is written, and nothing
    /// follows `Goodbye`.
    ///
    /// Why: a client stopping a program waits for the host to be gone; the
    /// flush bound is only for a client that stops reading (CONTRACT.md,
    /// "Ending"). Spec: with `Shutdown` and `Info` sent in one write, the
    /// flush bound is `GOODBYE_FLUSH` after the `Shutdown`; with that bound
    /// then moved an hour out, the host ends within two iterations of
    /// acting on `Shutdown`, and the client receives `Goodbye` and then end
    /// of stream, no `InfoReply`.
    #[test]
    fn shutdown_ends_the_host_once_goodbye_is_written() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        let mut bytes = encode_client(&ClientMessage::Shutdown);
        bytes.extend(encode_client(&ClientMessage::Info));
        let before = Instant::now();
        peer.write(&mut host, &bytes);
        host.step_until(|host| host.ended.is_some());
        let flush_bound = host
            .client()
            .flush_deadline
            .expect("Shutdown sets the flush bound");
        assert!(
            flush_bound >= before + GOODBYE_FLUSH && flush_bound <= Instant::now() + GOODBYE_FLUSH,
            "the flush bound is GOODBYE_FLUSH after the Shutdown"
        );
        // Out of the way, so that only Goodbye going out can end the host
        // in the iterations below, however slowly they run.
        host.host.client.as_mut().unwrap().flush_deadline =
            Some(Instant::now() + Duration::from_secs(3600));
        let mut iterations = 0;
        let ended = loop {
            iterations += 1;
            assert!(iterations <= 2, "the host did not end once Goodbye was out");
            if let Some(ended) = host.host.step() {
                break ended;
            }
        };
        assert_eq!(ended, Ended::Shutdown);
        peer.wait_closed();
        assert_eq!(peer.take(), Some(HostMessage::Goodbye));
        assert_eq!(peer.take(), None, "nothing follows Goodbye");
    }

    /// `Shutdown` drops the frames queued and not started, so `Goodbye` is
    /// the next frame the client gets.
    ///
    /// Why: the host ends once `Goodbye` is written, or after
    /// `GOODBYE_FLUSH` without it; up to `OUTGOING_HIGH_WATER` of stream
    /// records and replies ahead of it would use that time up behind a slow
    /// client, and the contract says `Goodbye` comes next (CONTRACT.md,
    /// "Ending"). Spec: with `Info` and `Shutdown` sent in one write, so
    /// that the `InfoReply` is queued and unstarted when the `Shutdown` is
    /// acted on, exactly `Goodbye` is left queued, with a matching unsent
    /// count, and the client receives `Goodbye` and then end of stream.
    #[test]
    fn shutdown_drops_what_was_not_started() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        let bytes = [
            encode_client(&ClientMessage::Info),
            encode_client(&ClientMessage::Shutdown),
        ]
        .concat();
        peer.write(&mut host, &bytes);
        host.step_until(|host| host.ended.is_some());
        assert_eq!(host.queued(), vec![HostMessage::Goodbye]);
        host.unsent();
        // Out of the way, so that a slow machine cannot drop the client at
        // the flush bound before Goodbye is written.
        host.host.client.as_mut().unwrap().flush_deadline =
            Some(Instant::now() + Duration::from_secs(3600));
        let deadline = Instant::now() + PATIENCE;
        while host.host.step().is_none() {
            assert!(Instant::now() < deadline, "the host never ended");
        }
        peer.wait_closed();
        let messages: Vec<HostMessage> = std::iter::from_fn(|| peer.take()).collect();
        assert_eq!(messages, vec![HostMessage::Goodbye]);
    }

    /// During the flush after `Shutdown`, the host takes no new connection
    /// and closes those waiting for their `Hello`, and it ends at the flush
    /// bound even though `Goodbye` never went out.
    ///
    /// Why: a newcomer taking over in that second would be served by a host
    /// about to exit, and a client that stops reading must not keep the host
    /// alive (CONTRACT.md, "Ending"). Spec: with the client's socket full
    /// (it does not read) and a connection waiting for its `Hello`, once
    /// `Shutdown` is acted on the flush bound is `GOODBYE_FLUSH` away, the
    /// waiting connection is closed, and (with the bound moved out of the
    /// way) a newcomer's `Hello` goes unanswered over several iterations;
    /// once the flush bound has passed, the host ends.
    #[test]
    fn the_shutdown_flush_serves_nobody_new() {
        assert!(
            BACKLOG + BACKLOG_FRAMING < OUTGOING_HIGH_WATER,
            "premise: the backlog fits the reply budget, so the Shutdown after it is acted on"
        );
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        set_buffer(host.client().fd.as_raw_fd(), libc::SO_SNDBUF, 16 * 1024);
        let mut waiting = Peer::raw(&host.socket);
        host.step_until(|host| host.pending.len() == 1);
        host.host
            .journal
            .push_output(Stream::Stdout, &vec![b'z'; BACKLOG]);
        peer.send(&mut host, &ClientMessage::Read(0));
        host.step_until(|host| {
            host.client
                .as_ref()
                .unwrap()
                .outgoing
                .front()
                .is_some_and(|out| out.written > 0)
        });
        assert!(
            host.unsent() <= OUTGOING_HIGH_WATER,
            "premise: within budget"
        );
        let before = Instant::now();
        peer.send(&mut host, &ClientMessage::Shutdown);
        host.step_until(|host| host.ended.is_some());
        let flush_bound = host.client().flush_deadline.expect("a flush bound");
        assert!(
            flush_bound >= before + GOODBYE_FLUSH && flush_bound <= Instant::now() + GOODBYE_FLUSH,
            "the flush bound is GOODBYE_FLUSH after the Shutdown"
        );
        // Out of the way while the newcomer is checked, so that a slow
        // machine cannot end the host early; the bound's own expiry is
        // played explicitly at the end.
        host.host.client.as_mut().unwrap().flush_deadline =
            Some(Instant::now() + Duration::from_secs(3600));
        waiting.wait_closed();
        let mut newcomer = Peer::raw(&host.socket);
        newcomer.write(
            &mut host,
            &encode_client(&ClientMessage::Hello {
                version: 1,
                take_over: true,
            }),
        );
        for _ in 0..3 {
            assert_eq!(host.host.step(), None, "premise: Goodbye is not out");
        }
        assert!(
            newcomer.fill() && newcomer.buf.is_empty(),
            "the newcomer was answered"
        );
        host.host.client.as_mut().unwrap().flush_deadline = Some(Instant::now());
        assert_eq!(host.host.step(), Some(Ended::Shutdown));
    }

    /// A client that shuts down only its writing side counts as closed:
    /// what it sent is acted on, and nothing more is sent to it.
    ///
    /// Why: half-closing after the last request is a common client idiom,
    /// and the contract says what it gets (CONTRACT.md, "Connections and
    /// version negotiation"), so a client does not wait for a `Goodbye` that
    /// is never sent. On Linux the host sees this as a read of 0, not a
    /// hangup. Spec: with an `Info` and a `Shutdown` sent and the client's
    /// writing side shut down, the host drops the client and ends with
    /// `Shutdown`, and the client receives no frame at all before its end of
    /// stream.
    #[test]
    fn a_half_closed_client_counts_as_closed() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        let bytes = [
            encode_client(&ClientMessage::Info),
            encode_client(&ClientMessage::Shutdown),
        ]
        .concat();
        peer.write(&mut host, &bytes);
        peer.stream.shutdown(std::net::Shutdown::Write).unwrap();
        let deadline = Instant::now() + PATIENCE;
        let ended = loop {
            assert!(Instant::now() < deadline, "the host never ended");
            if let Some(ended) = host.host.step() {
                break ended;
            }
        };
        assert_eq!(ended, Ended::Shutdown);
        peer.wait_closed();
        assert!(
            peer.buf.is_empty(),
            "a half-closed client was sent {:?}",
            peer.take()
        );
    }

    /// A second `Read` on a connection is refused with `Error` 2 and the
    /// connection closed.
    ///
    /// Why: version 1 has one stream per connection (CONTRACT.md, "Client
    /// messages"). A second stream could not be told apart from the first
    /// one's records already in the socket, so a client re-reads by
    /// reconnecting. Spec: `Read` and `Read` in one write, to a host whose
    /// program prints nothing, yield exactly `Error` with code `NotAllowed`
    /// and then end of stream; the host keeps serving the next client.
    #[test]
    fn a_second_read_is_refused() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        let read = encode_client(&ClientMessage::Read(0));
        peer.write(&mut host, &[read.clone(), read].concat());
        let mut messages = Vec::new();
        while let Some(message) = peer.recv(&mut host) {
            messages.push(message);
        }
        assert!(
            matches!(
                messages.as_slice(),
                [HostMessage::Error {
                    code: ErrorCode::NotAllowed,
                    ..
                }]
            ),
            "{messages:?}"
        );
        let _next = host.connect(false);
    }

    /// A refused client that does not read is dropped at its flush
    /// deadline, and the next client is welcomed.
    ///
    /// Why: a refused connection is closed once its `Error` is out, and a
    /// peer that never reads would otherwise stay the client for good, with
    /// every newcomer without take-over told `Busy` (CONTRACT.md, "Host
    /// messages"). Spec: with the client's socket full (it does not read its
    /// stream), a frame of unknown kind is refused: the `Error` waits behind
    /// a partly written frame and the flush deadline is `GOODBYE_FLUSH`
    /// away; while the deadline has not passed (moved out of the way here),
    /// a newcomer gets `Busy`; with the deadline passed, the next iteration
    /// drops the client, and a newcomer is welcomed.
    #[test]
    fn a_refused_client_that_does_not_read_is_dropped_at_its_deadline() {
        assert!(
            BACKLOG + BACKLOG_FRAMING < OUTGOING_HIGH_WATER,
            "premise: the backlog fits the reply budget, so the frame after it is acted on"
        );
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        set_buffer(host.client().fd.as_raw_fd(), libc::SO_SNDBUF, 16 * 1024);
        host.host
            .journal
            .push_output(Stream::Stdout, &vec![b'z'; BACKLOG]);
        peer.send(&mut host, &ClientMessage::Read(0));
        host.step_until(|host| {
            host.client
                .as_ref()
                .unwrap()
                .outgoing
                .front()
                .is_some_and(|out| out.written > 0)
        });
        assert!(
            host.unsent() <= OUTGOING_HIGH_WATER,
            "premise: within budget"
        );
        let before = Instant::now();
        peer.write(&mut host, &[0, 0, 0, 1, 0x7e]);
        host.step_until(|host| host.client.as_ref().unwrap().closing);
        let deadline = host.client().flush_deadline.expect("a flush deadline");
        assert!(
            deadline >= before + GOODBYE_FLUSH && deadline <= Instant::now() + GOODBYE_FLUSH,
            "the deadline is GOODBYE_FLUSH after the refusal"
        );
        assert!(
            host.client()
                .outgoing
                .front()
                .is_some_and(|out| out.written > 0),
            "premise: the Error waits behind a partly written frame"
        );
        // Out of the way while the newcomer is told Busy, so that a slow
        // machine cannot drop the client first; the expiry is played
        // explicitly below.
        host.host.client.as_mut().unwrap().flush_deadline =
            Some(Instant::now() + Duration::from_secs(3600));
        let mut busy = Peer::raw(&host.socket);
        busy.send(
            &mut host,
            &ClientMessage::Hello {
                version: 1,
                take_over: false,
            },
        );
        assert_eq!(busy.recv(&mut host), Some(HostMessage::Busy));
        host.host.client.as_mut().unwrap().flush_deadline = Some(Instant::now());
        host.step();
        assert!(host.host.client.is_none(), "the refused client was dropped");
        let _next = host.connect(false);
        drop(peer);
    }

    /// Nothing the client sent after a frame that drew an `Error` is acted
    /// on, even when the host sees its close.
    ///
    /// Why: frames before an observed close may be acted on whatever the
    /// bounds, but only up to one that draws an `Error` (CONTRACT.md,
    /// "Connections and version negotiation"); a host that went on would
    /// end on a `Shutdown` that another implementation ignores. Spec: a
    /// frame of unknown kind and a `Shutdown` sent in one write, and the
    /// connection then closed, get the client dropped, and the host keeps
    /// running and takes the next client.
    #[test]
    fn nothing_after_a_refused_frame_is_acted_on() {
        let mut host = Stepped::new();
        let mut peer = host.connect(false);
        let bytes = [
            vec![0, 0, 0, 1, 0x7e],
            encode_client(&ClientMessage::Shutdown),
        ]
        .concat();
        peer.write(&mut host, &bytes);
        drop(peer);
        host.step_until(|host| host.client.is_none());
        for _ in 0..3 {
            host.step();
        }
        assert_eq!(host.host.ended, None, "the Shutdown was acted on");
        let _next = host.connect(false);
    }

    /// The `Welcome` a connection is owed comes first, even when the frame
    /// sent right behind its `Hello` ends the connection.
    ///
    /// Why: every frame after `Welcome` is in the version it names, so a
    /// client given `Goodbye` or `Error` without it could not know how to
    /// read them; and a client may pipeline frames behind its `Hello`
    /// (CONTRACT.md, "Ending" and "Host messages"). Spec: with the peer kept
    /// open, `Hello` followed in the same write by `Shutdown`, by a second
    /// `Hello`, or by a frame of unknown kind leaves, at the iteration that
    /// takes them in, `Welcome` and then `Goodbye`, `Error` 2 or `Error` 1
    /// queued, both unstarted; the peer then receives exactly those two
    /// frames, in that order, and end of stream.
    #[test]
    fn welcome_comes_first_whatever_ends_the_connection() {
        let hello = encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        for (after, code) in [
            (encode_client(&ClientMessage::Shutdown), None),
            (hello.clone(), Some(ErrorCode::NotAllowed)),
            (vec![0, 0, 0, 1, 0x7e], Some(ErrorCode::Malformed)),
        ] {
            let bytes = [hello.clone(), after].concat();
            assert!(
                bytes.len() <= MAX_BEFORE_HELLO,
                "premise: the waiting connection's read takes the frame after the Hello along"
            );
            let mut host = Stepped::new();
            let mut peer = Peer::raw(&host.socket);
            peer.stream.write_all(&bytes).unwrap();
            host.step_until(|host| host.client.is_some());
            let last_matches = |message: &HostMessage| match code {
                None => *message == HostMessage::Goodbye,
                Some(code) => matches!(message, HostMessage::Error { code: c, .. } if *c == code),
            };
            let queued = host.queued();
            assert!(
                queued.len() == 2
                    && queued[0] == HostMessage::Welcome { version: 1 }
                    && last_matches(&queued[1]),
                "{code:?}: queued {queued:?}"
            );
            // Out of the way, so that a slow machine cannot drop the
            // connection at its flush bound before both frames are out.
            host.host.client.as_mut().unwrap().flush_deadline =
                Some(Instant::now() + Duration::from_secs(3600));
            let deadline = Instant::now() + PATIENCE;
            while peer.fill() {
                assert!(
                    Instant::now() < deadline,
                    "{code:?}: the connection never ended"
                );
                // After `Shutdown` this is the host ending, which is fine.
                let _ = host.host.step();
            }
            let messages: Vec<HostMessage> = std::iter::from_fn(|| peer.take()).collect();
            assert!(
                messages.len() == 2
                    && messages[0] == HostMessage::Welcome { version: 1 }
                    && last_matches(&messages[1]),
                "{code:?}: received {messages:?}"
            );
        }
    }

    /// A takeover drops what is queued for the old client and sends it
    /// nothing more: its stream just ends.
    ///
    /// Why: version 1 has no displacement notice (kind 0x82 is reserved and
    /// never sent), so the end of stream is the old client's whole notice,
    /// and nothing queued for it may still reach it after another client
    /// took over (CONTRACT.md, "Connections and version negotiation").
    /// Spec: with a newcomer waiting, the old client's `Info` and the
    /// newcomer's `Hello` with `take_over`, acted on in one iteration, leave
    /// the old connection receiving no frame at all before its end of
    /// stream, and the newcomer `Welcome`.
    #[test]
    fn a_takeover_sends_the_old_client_nothing_more() {
        let mut host = Stepped::new();
        let mut old = host.connect(false);
        let mut newcomer = Peer::raw(&host.socket);
        host.step_until(|host| host.pending.len() == 1);
        newcomer
            .stream
            .write_all(&encode_client(&ClientMessage::Hello {
                version: 1,
                take_over: true,
            }))
            .unwrap();
        old.stream
            .write_all(&encode_client(&ClientMessage::Info))
            .unwrap();
        host.step();
        assert!(
            host.host.pending.is_empty(),
            "premise: the takeover came in the same iteration as the Info"
        );
        old.wait_closed();
        let messages: Vec<HostMessage> = std::iter::from_fn(|| old.take()).collect();
        assert_eq!(messages, vec![], "the old client got nothing more");
        assert_eq!(
            newcomer.recv(&mut host),
            Some(HostMessage::Welcome { version: 1 })
        );
    }
}
