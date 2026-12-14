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
/// The terminal host's much larger step-driven suite pins the same
/// connection, queueing and acknowledgement code this file copies; the
/// tests here cover what differs (the pipes, checkpoints, the stream tag)
/// and the helpers cheap to pin directly.
#[cfg(test)]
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
        /// the pipe takes input (read it) or breaks (drop it).
        stdin: Option<OwnedFd>,
        /// The write ends of the output pipes, kept open so neither pipe
        /// ends.
        _outputs: [OwnedFd; 2],
        child: std::process::Child,
    }

    impl Stepped {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let socket = dir.path().join("h");
            let (listener, socket_file) = listen(&socket).unwrap();
            let (stdin_read, stdin_write) = crate::spawn::pipe().unwrap();
            let (stdout_read, stdout_write) = crate::spawn::pipe().unwrap();
            let (stderr_read, stderr_write) = crate::spawn::pipe().unwrap();
            for fd in [&stdin_write, &stdout_read, &stderr_read] {
                crate::spawn::set_nonblocking(fd.as_raw_fd()).unwrap();
            }
            let child = std::process::Command::new("/bin/sleep")
                .arg("1000")
                .spawn()
                .unwrap();
            let host = Host::new(
                Setup {
                    listener,
                    socket: socket.clone(),
                    socket_file,
                    stdin: stdin_write,
                    stdout: stdout_read,
                    stderr: stderr_read,
                    child: child.id(),
                    journal_cap: 1 << 20,
                    tag: Vec::new(),
                },
                None,
                None,
            );
            Self {
                host,
                _dir: dir,
                socket,
                stdin: Some(stdin_read),
                _outputs: [stdout_write, stderr_write],
                child,
            }
        }

        /// Step the host until `done` holds, failing the test after
        /// [`PATIENCE`].
        fn step_until(&mut self, mut done: impl FnMut(&Host) -> bool) {
            let deadline = Instant::now() + PATIENCE;
            while !done(&self.host) {
                assert!(Instant::now() < deadline, "the host never got there");
                assert_eq!(self.host.step(), None, "the host ended");
            }
        }
    }

    impl Drop for Stepped {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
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
    /// for it and sees its room under the bound.
    ///
    /// Why: accepted input is a commitment of the host, not of the
    /// connection that sent it (CONTRACT.md, "Input"); dropping it on a
    /// take-over could tear a message the agent was half way through
    /// reading. Spec: with the stdin pipe full, an `Input` accepted from a
    /// first client is still pending after a second client takes over; once
    /// the pipe is read, its bytes reach the pipe whole and in order, the
    /// written position reaches its end, and the second client, which sent
    /// nothing, receives no `InputAck`.
    #[test]
    fn accepted_input_outlives_its_connection() {
        let mut stepped = Stepped::new();
        let filler = vec![b'f'; 1 << 20];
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
        // Each reply is a few dozen bytes, so these come to megabytes:
        // well past the high-water mark plus what the socket buffers hold,
        // on any platform.
        for _ in 0..50_000 {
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
    /// with `Goodbye` leaves `Welcome`, the started reply and `Goodbye`, in
    /// that order, the unsent count matching them, and the client closing
    /// with a flush deadline.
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
        let signal_pipe = || {
            let (read, write) = crate::spawn::pipe().unwrap();
            crate::spawn::set_nonblocking(read.as_raw_fd()).unwrap();
            crate::spawn::set_nonblocking(write.as_raw_fd()).unwrap();
            (read, write)
        };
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
}
