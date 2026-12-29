//! The supervisor's connection to one agent host: the requests a direct
//! agent's runtime drives over it, in the agent host's own codec
//! (`agent_host::protocol`), with `crates/agent-host/CONTRACT.md` as the
//! contract this follows.
//!
//! Everything in this file that knows the agent host's frames after
//! `Welcome` is here and nowhere else, so a change to that wire stays local
//! to this module. What it shares with the terminal host's client
//! ([`super::client`]) is the part both hosts share byte for byte: the
//! connect, `Hello` and `Welcome` ([`super::client::connect`]),
//! with its outcome classes ([`ConnectError`]: gone only when nothing serves
//! the socket, unavailable for anything that answers but cannot be used),
//! its retries and its process-table check; and the error, deadline and
//! peer types. The decisions that module documents hold here too, and are
//! not repeated:
//!
//! - **Always take over.** The supervisor holds its state directory's lock,
//!   so any other client of a host is a stale connection of an earlier
//!   supervisor.
//! - **One stream per connection**, started by [`AgentConnection::start_read`].
//! - **Cancel safety at the frame level**: a frame queued for sending stays
//!   queued until a later call writes the rest of it, so dropping a future
//!   never leaves half a frame on the wire. [`AgentConnection::next_event`]
//!   is cancel-safe; the requests are awaited by their owner outside a
//!   droppable `select!` arm.
//!
//! What differs from the terminal host's client, because the agent host's
//! contract differs. This client relies only on what that contract
//! promises; the host's tunables (`agent_host::tunables`: its pending-input
//! budget, the per-`Input` charge, its outgoing high-water mark) are a
//! build's own and may differ in whichever host a supervisor meets, so
//! nothing here is sized from them.
//!
//! - **Input positions are the host's.** Every `Input` the host accepts
//!   takes the next stretch of one input-position space that runs from the
//!   host's spawn, across connections (R-2EFTN). The connect therefore asks
//!   `Info` before anything else ([`AgentConnection::connect_with`]), and
//!   from `input_accepted` there it knows exactly where each `Input` it
//!   sends will end: a take-over closes the previous client before
//!   `Welcome` and drops whatever it sent that the host had not acted on
//!   (R-P9XSW), so nothing but this connection's input is accepted from
//!   then on. Each acknowledgement names that end, which is checked, so a
//!   host that disagreed would end the connection rather than have the
//!   wrong message marked delivered.
//! - **One `Input` at a time, after the host's earlier input is written.**
//!   This is R-2EFTN's recipe for a client that never has a message held
//!   back by the host's pending-input budget: at most one `Input`
//!   unacknowledged, and the first only once an `Info` shows nothing
//!   pending (`input_written` equal to `input_accepted`, or stdin closed).
//!   Pending input left by an earlier supervisor's connection still counts
//!   against that budget, which is why the first send waits for `Info`
//!   ([`AgentConnection::may_send_input`], [`AgentConnection::input_drained`]).
//!   Holding to it keeps the host acting on `Checkpoint` and `Info` behind a
//!   program that stopped reading its stdin, whatever budget the host has.
//! - **Accepted input outlives the connection.** It is still written after
//!   this connection ends, so an `Input` whose acknowledgement never came is
//!   not lost: a successor asks `Info` (`input_accepted`, `input_written`)
//!   and must not resend blindly. The direct agent's runtime keeps a
//!   write-ahead record of what it sends for exactly that comparison
//!   (`crate::direct_agent`).
//! - **Records reach the owner while it waits for a reply.** Replies to
//!   `Info` and `Checkpoint` are placed in the stream after whatever records
//!   the host had queued (R-BEYC2), and the host acts on none of the
//!   client's messages while too much waits unsent (R-2EFTN), a bound that
//!   is a tunable. So nothing in the contract bounds how much precedes a
//!   reply, and a client that kept it all would hold an unbounded amount.
//!   Instead [`AgentConnection::info`] and [`AgentConnection::checkpoint`]
//!   hand each record that arrives before the reply to the caller's sink,
//!   in order, as it is decoded, and decoding stops at the reply, so what
//!   follows it reaches [`AgentConnection::next_event`] after it.
//!   [`AgentConnection::send_input`] takes a sink too, since writing an
//!   `Input` can wait on the host while records keep coming. So events
//!   never pile up inside the connection: it holds at most what one read
//!   decoded, for `next_event` to hand out, which the contract's
//!   `MAX_FRAME` and this module's read size bound.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use agent_host::protocol::{
    CheckpointRejection, ChildExit, ClientMessage, HostMessage, Info, InputOutcome, MAX_CHECKPOINT,
    MAX_FRAME, MAX_INPUT, PROTOCOL_VERSION, StdinState, Stream, decode_host, encode_client,
    split_frame,
};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::time::Instant;

use super::client::{
    ClientDeadlines, ClientError, ConnectError, Greeting, Replies, Welcomed, connect, io_failure,
};
use super::process::HostProcess;

/// How much room each read from the socket makes in the receive buffer.
const READ_CHUNK: usize = 64 * 1024;

/// Something the host sent on its own, in the order it was sent: the
/// records of the stream [`AgentConnection::start_read`] started, and input
/// acknowledgements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentEvent {
    /// The stored checkpoint, sent when the read position could not be
    /// continued from (`crates/agent-host/CONTRACT.md`, R-00SKY).
    Checkpoint {
        seq: u64,
        offset: u64,
        blob: Vec<u8>,
    },
    /// Output from one pipe at `offset` in the output stream.
    Output {
        offset: u64,
        stream: Stream,
        data: Vec<u8>,
    },
    /// Output from `from` to `to` is gone; records resume at `to`.
    Gap { from: u64, to: u64 },
    /// The child was reaped, after the output before `offset`.
    Exited { offset: u64, exit: ChildExit },
    /// The host will deliver nothing more on this pipe, from `offset` on.
    StreamClosed { offset: u64, stream: Stream },
    /// One `Input` this connection sent was resolved: it ended at input
    /// position `end`, and was written whole or (some of it) discarded.
    InputAcknowledged { end: u64, outcome: InputOutcome },
}

/// The host's answer to a `Checkpoint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointReply {
    /// Stored as checkpoint number `seq`.
    Accepted { seq: u64, offset: u64 },
    Rejected {
        offset: u64,
        reason: CheckpointRejection,
    },
}

/// Where this connection's input stands against R-2EFTN's one-at-a-time
/// recipe (module docs): the input position the next `Input` starts at,
/// the one `Input` awaiting its acknowledgement, and whether an `Info` has
/// shown the host's earlier input all written.
#[derive(Debug)]
struct InputFlight {
    /// The input position the next `Input` starts at: the host's
    /// `input_accepted` at connect plus everything sent since.
    next: u64,
    /// The end of the `Input` sent and not yet acknowledged, if one is.
    unacknowledged: Option<u64>,
    /// Whether an `Info` on this connection showed nothing pending. Once
    /// true it stays true: nothing but this connection's own input is
    /// accepted after the connect, and it sends one `Input` at a time.
    drained: bool,
}

impl InputFlight {
    /// The flight of a connection whose first `Info` was `info`.
    fn connected(info: &Info) -> Self {
        let mut flight = Self {
            next: info.input_accepted,
            unacknowledged: None,
            drained: false,
        };
        flight.observe(info);
        flight
    }

    /// Take what a later `Info` says about pending input. Only the drained
    /// test reads it: `input_accepted` there includes this connection's own
    /// input, which `next` already counts.
    fn observe(&mut self, info: &Info) {
        if info.input_written == info.input_accepted || info.stdin == StdinState::Closed {
            self.drained = true;
        }
    }

    /// Whether one more `Input` may be sent now.
    fn ready(&self) -> bool {
        self.drained && self.unacknowledged.is_none()
    }

    /// Count an `Input` of `len` bytes as sent, returning the position it
    /// ends at, or refuse it, with nothing counted, when the recipe says
    /// wait.
    fn admit(&mut self, len: usize) -> Result<u64, ClientError> {
        if !self.ready() {
            return Err(ClientError::InvalidRequest(
                "an input while one is unacknowledged or before Info showed nothing pending",
            ));
        }
        self.next += len as u64;
        self.unacknowledged = Some(self.next);
        Ok(self.next)
    }

    /// Resolve the `Input` in flight, which must end at `end`: the host
    /// acknowledges each `Input` once, in the order sent, so an
    /// acknowledgement at any other position, or for no input, means the
    /// two sides disagree about the input stream.
    fn acknowledge(&mut self, end: u64) -> Result<(), ClientError> {
        match self.unacknowledged.take() {
            Some(expected) if expected == end => Ok(()),
            Some(expected) => Err(ClientError::Malformed(format!(
                "an input acknowledgement ends at {end}, not at {expected}"
            ))),
            None => Err(ClientError::Malformed(
                "an input acknowledgement for no input".into(),
            )),
        }
    }
}

/// A connection to one agent host, past `Welcome` and its first `Info`.
///
/// One owner drives it (every method takes `&mut self`): a direct agent's
/// runtime task, which `select!`s over [`Self::next_event`] and its own
/// work and makes requests in between. Dropping it closes the connection;
/// input the host accepted is still written (`crates/agent-host/CONTRACT.md`, R-2EFTN).
pub struct AgentConnection {
    stream: UnixStream,
    socket: PathBuf,
    peer: Option<HostProcess>,
    deadlines: ClientDeadlines,
    inbound: Vec<u8>,
    outbound: Vec<u8>,
    write_deadline: Option<Instant>,
    /// Events decoded and not yet taken: at most what one read decoded
    /// (module docs, "Records reach the owner while it waits for a reply").
    events: VecDeque<AgentEvent>,
    reading: bool,
    shutting_down: bool,
    goodbye: bool,
    info: Replies<Info>,
    checkpoints: Replies<CheckpointReply>,
    input: InputFlight,
    ended: Option<ClientError>,
}

impl std::fmt::Debug for AgentConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentConnection")
            .field("socket", &self.socket)
            .field("peer", &self.peer)
            .field("reading", &self.reading)
            .field("input", &self.input)
            .field("ended", &self.ended)
            .finish_non_exhaustive()
    }
}

/// What one step of reading or writing the socket did.
enum Step {
    Read(std::io::Result<usize>),
    Wrote(std::io::Result<usize>),
}

/// Where [`AgentConnection::drive`] puts the events it decodes: queued for
/// [`AgentConnection::next_event`], or handed to a request's caller as they
/// arrive.
type Sink<'a> = Option<&'a mut (dyn FnMut(AgentEvent) + Send)>;

impl AgentConnection {
    /// Connect to the agent host at `socket`, taking over from any client it
    /// has, and ask its `Info`, which the returned connection's input
    /// positions start from.
    ///
    /// The connect's outcome classes are the terminal client's
    /// ([`ConnectError`]); a host that answers `Welcome` but then fails the
    /// first `Info` is unavailable, never gone, since it may still run its
    /// program.
    pub async fn connect_with(
        socket: &Path,
        deadlines: ClientDeadlines,
    ) -> Result<(Self, Info), ConnectError> {
        Self::greet(socket, deadlines).await?.first_info().await
    }

    /// The first half of [`Self::connect_with`], up to the host's
    /// `Welcome`. A caller that must know whether a failed connect got that
    /// far runs the halves itself. The connection is only good for
    /// [`Self::first_info`], which sets where its input starts.
    pub(crate) async fn greet(
        socket: &Path,
        deadlines: ClientDeadlines,
    ) -> Result<Self, ConnectError> {
        let Welcomed {
            stream,
            peer,
            inbound,
        } = connect(socket, deadlines, Greeting::Agent).await?;
        Ok(Self {
            stream,
            socket: socket.to_path_buf(),
            peer,
            deadlines,
            inbound,
            outbound: Vec::new(),
            write_deadline: None,
            events: VecDeque::new(),
            reading: false,
            shutting_down: false,
            goodbye: false,
            info: Replies::default(),
            checkpoints: Replies::default(),
            input: InputFlight {
                next: 0,
                unacknowledged: None,
                drained: false,
            },
            ended: None,
        })
    }

    /// The second half of [`Self::connect_with`]: ask the host that
    /// welcomed this connection its first `Info`.
    pub(crate) async fn first_info(mut self) -> Result<(Self, Info), ConnectError> {
        // No stream runs yet, so no record can precede this reply (one
        // would be malformed, and end the connection): the sink never runs.
        match self.info(&mut |_| {}).await {
            Ok(info) => {
                self.input = InputFlight::connected(&info);
                Ok((self, info))
            }
            Err(error) => Err(ConnectError::Unavailable {
                reason: first_info_unavailable(error),
                peer: self.peer,
            }),
        }
    }

    /// The socket this connection was made to.
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// The host process, from the connection's peer credentials at connect.
    pub fn peer(&self) -> Option<HostProcess> {
        self.peer
    }

    /// The input position the next `Input` will start at.
    pub fn next_input_position(&self) -> u64 {
        self.input.next
    }

    /// Whether [`Self::send_input`] would send now: an `Info` on this
    /// connection has shown the host's earlier input all written, and no
    /// `Input` awaits its acknowledgement (module docs, "One `Input` at a
    /// time").
    pub fn may_send_input(&self) -> bool {
        self.input.ready()
    }

    /// Whether an `Info` on this connection has shown nothing pending. Until
    /// one has, a caller with input to send asks [`Self::info`] again
    /// later; the connect's own `Info` usually settles it.
    pub fn input_drained(&self) -> bool {
        self.input.drained
    }

    /// The error that ended this connection, if one has.
    pub fn ended(&self) -> Option<&ClientError> {
        self.ended.as_ref()
    }

    /// Ask for the host's `Info` and wait for it.
    ///
    /// Events queued before the call, and records and acknowledgements that
    /// arrive before the reply, go to `sink` in order before this returns;
    /// those after the reply wait for [`Self::next_event`]. The reply also
    /// counts toward [`Self::input_drained`].
    pub async fn info(
        &mut self,
        sink: &mut (dyn FnMut(AgentEvent) + Send),
    ) -> Result<Info, ClientError> {
        self.check_ended()?;
        self.flush(Some(&mut *sink)).await?;
        let request = self.info.next();
        self.queue(&ClientMessage::Info);
        let deadline = Instant::now() + self.deadlines.reply;
        self.drive(|c| c.info.has(request), Some(deadline), Some(sink))
            .await?;
        let (_, info) = self.info.last.take().expect("the reply just arrived");
        self.input.observe(&info);
        Ok(info)
    }

    /// Start the connection's one stream after `offset`, the output the
    /// caller has already processed (the stored checkpoint's offset, for a
    /// caller rebuilding from it). Takes no sink: no record can arrive
    /// before the `Read` is written, and this returns once it is.
    pub async fn start_read(&mut self, offset: u64) -> Result<(), ClientError> {
        self.check_ended()?;
        if self.reading {
            return Err(ClientError::ReadAlreadyStarted);
        }
        self.flush(None).await?;
        self.reading = true;
        self.queue(&ClientMessage::Read(offset));
        self.flush(None).await
    }

    /// The next stream record or input acknowledgement, waiting as long as
    /// it takes. Cancel-safe.
    pub async fn next_event(&mut self) -> Result<AgentEvent, ClientError> {
        if let Some(event) = self.events.pop_front() {
            return Ok(event);
        }
        let driven = self.drive(|c| !c.events.is_empty(), None, None).await;
        match self.events.pop_front() {
            Some(event) => Ok(event),
            None => Err(driven.expect_err("drive returns once an event is queued")),
        }
    }

    /// Send `data` as one `Input` and return the input position it ends at.
    /// Refused, with nothing sent, unless [`Self::may_send_input`]. Events
    /// that arrive while it is written go to `sink`, as for [`Self::info`].
    ///
    /// From the moment its frame is queued the input counts as sent, even if
    /// the write then fails: the host may have accepted it, and the caller
    /// learns its fate from an acknowledgement or, after the connection
    /// ends, from a successor's `Info`.
    pub async fn send_input(
        &mut self,
        data: &[u8],
        sink: &mut (dyn FnMut(AgentEvent) + Send),
    ) -> Result<u64, ClientError> {
        self.check_ended()?;
        if data.is_empty() || data.len() > MAX_INPUT {
            return Err(ClientError::InvalidRequest(
                "an input must be 1 to MAX_INPUT bytes",
            ));
        }
        self.flush(Some(&mut *sink)).await?;
        let end = self.input.admit(data.len())?;
        self.queue(&ClientMessage::Input(data.to_vec()));
        self.flush(Some(sink)).await?;
        Ok(end)
    }

    /// Hand the host a checkpoint as of output `offset` and wait for its
    /// answer. Events go to `sink` as for [`Self::info`].
    ///
    /// The host judges the blob's size against `MAX_CHECKPOINT` itself; a
    /// blob over it is refused here too, since a caller that builds one has
    /// a bug the host's rejection would only hide.
    pub async fn checkpoint(
        &mut self,
        offset: u64,
        blob: Vec<u8>,
        sink: &mut (dyn FnMut(AgentEvent) + Send),
    ) -> Result<CheckpointReply, ClientError> {
        self.check_ended()?;
        if blob.len() > MAX_CHECKPOINT {
            return Err(ClientError::InvalidRequest(
                "a checkpoint larger than MAX_CHECKPOINT",
            ));
        }
        self.flush(Some(&mut *sink)).await?;
        let request = self.checkpoints.next();
        self.queue(&ClientMessage::Checkpoint { offset, blob });
        let deadline = Instant::now() + self.deadlines.reply;
        self.drive(|c| c.checkpoints.has(request), Some(deadline), Some(sink))
            .await?;
        let (_, reply) = self
            .checkpoints
            .last
            .take()
            .expect("the reply just arrived");
        Ok(reply)
    }

    /// Tell the host to end, and wait for `Goodbye` or the end of the
    /// connection, within the shutdown deadline. Returns whether `Goodbye`
    /// arrived; a connection that closed with the request written whole
    /// is also a success, as for the terminal client's `ShutdownOutcome`.
    /// Unlike that outcome there are no input counts: this host's input
    /// positions come from `Info`, never from its goodbye.
    ///
    /// The host discards input it has not written yet when it acts on
    /// `Shutdown` (agent-host R-2EFTN), so a caller that has
    /// delivery-critical input unwritten
    /// waits for it first (`crate::direct_agent`'s orderly stop does).
    pub async fn shutdown(mut self) -> Result<bool, ClientError> {
        self.check_ended()?;
        let deadline = Instant::now() + self.deadlines.shutdown;
        self.shutting_down = true;
        self.events.clear();
        self.drive(|c| c.outbound.is_empty(), Some(deadline), None)
            .await?;
        self.queue(&ClientMessage::Shutdown);
        match self.drive(|c| c.goodbye, Some(deadline), None).await {
            Ok(()) => Ok(true),
            Err(ClientError::Closed) if self.outbound.is_empty() => Ok(false),
            Err(error) => Err(error),
        }
    }

    // ---- Internals ---------------------------------------------------------
    //
    // The same frame-level machinery as the terminal client's
    // (`super::client`, its module docs say why each piece is shaped the
    // way it is), over this host's codec, with events handed to a
    // request's sink instead of a bounded queue.

    fn check_ended(&self) -> Result<(), ClientError> {
        match &self.ended {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    fn fail(&mut self, error: ClientError) -> ClientError {
        let fatal = !matches!(
            error,
            ClientError::ReadAlreadyStarted | ClientError::InvalidRequest(_)
        );
        if fatal && self.ended.is_none() {
            self.ended = Some(error.clone());
        }
        error
    }

    fn queue(&mut self, message: &ClientMessage) {
        debug_assert!(self.outbound.is_empty(), "a frame queued behind another");
        self.write_deadline = Some(Instant::now() + self.deadlines.reply);
        self.outbound.extend(encode_client(message));
    }

    /// Finish writing the frame queued for sending, if any. A frame cut
    /// short by a dropped future is finished here, before the next one.
    async fn flush(&mut self, sink: Sink<'_>) -> Result<(), ClientError> {
        self.drive(|c| c.outbound.is_empty(), None, sink).await
    }

    /// Read and write until `done`, decoding as frames complete, and hand
    /// decoded events to `sink` when there is one.
    async fn drive(
        &mut self,
        done: impl Fn(&Self) -> bool,
        deadline: Option<Instant>,
        mut sink: Sink<'_>,
    ) -> Result<(), ClientError> {
        loop {
            self.check_ended()?;
            if let Err(error) = self.decode_buffered() {
                return Err(self.fail(error));
            }
            if let Some(sink) = sink.as_deref_mut() {
                while let Some(event) = self.events.pop_front() {
                    sink(event);
                }
            }
            if self.outbound.is_empty() {
                self.write_deadline = None;
            }
            if done(self) {
                return Ok(());
            }
            let limit = match (deadline, self.write_deadline) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
            if limit.is_some_and(|limit| Instant::now() >= limit) {
                return Err(self.fail(ClientError::Timeout));
            }
            let step = match limit {
                Some(limit) => tokio::time::timeout_at(limit, self.step())
                    .await
                    .unwrap_or(Err(ClientError::Timeout)),
                None => self.step().await,
            };
            if let Err(error) = step {
                return Err(self.fail(error));
            }
        }
    }

    /// One read or write, whichever the socket allows first. The socket is
    /// read throughout a write: the host acts on nothing while too much
    /// waits unsent to this client (R-2EFTN), so a client that stopped
    /// reading until its write finished could wait on itself.
    async fn step(&mut self) -> Result<(), ClientError> {
        self.inbound.reserve(READ_CHUNK);
        let flushing = !self.outbound.is_empty();
        let step = {
            let (mut reader, mut writer) = self.stream.split();
            tokio::select! {
                read = reader.read_buf(&mut self.inbound) => Step::Read(read),
                wrote = writer.write(&self.outbound), if flushing => Step::Wrote(wrote),
            }
        };
        match step {
            Step::Read(Ok(0)) | Step::Wrote(Ok(0)) => Err(ClientError::Closed),
            Step::Read(Ok(_)) => Ok(()),
            Step::Wrote(Ok(n)) => {
                self.outbound.drain(..n);
                Ok(())
            }
            Step::Read(Err(error)) | Step::Wrote(Err(error)) => Err(io_failure(&error)),
        }
    }

    /// Decode every whole frame buffered, up to and including the first
    /// reply, so that the events after a reply stay behind it.
    fn decode_buffered(&mut self) -> Result<(), ClientError> {
        let mut used = 0;
        let result = loop {
            let message = match split_frame(&self.inbound[used..], MAX_FRAME) {
                Ok(None) => break Ok(()),
                Err(malformed) => break Err(ClientError::Malformed(malformed.0.into())),
                Ok(Some(frame)) => {
                    used += frame.consumed;
                    decode_host(frame, PROTOCOL_VERSION)
                }
            };
            let handled = match message {
                Ok(message) => self.handle(message),
                Err(malformed) => Err(ClientError::Malformed(malformed.0.into())),
            };
            match handled {
                Ok(Handled::Event) => {}
                Ok(Handled::Reply) => break Ok(()),
                Err(error) => break Err(error),
            }
        };
        self.inbound.drain(..used);
        result
    }

    fn handle(&mut self, message: HostMessage) -> Result<Handled, ClientError> {
        let event = match message {
            HostMessage::CheckpointRecord { seq, offset, blob } => {
                AgentEvent::Checkpoint { seq, offset, blob }
            }
            HostMessage::Output {
                offset,
                stream,
                data,
            } => AgentEvent::Output {
                offset,
                stream,
                data,
            },
            HostMessage::Gap { from, to } => AgentEvent::Gap { from, to },
            HostMessage::Exited { offset, exit } => AgentEvent::Exited { offset, exit },
            HostMessage::StreamClosed { offset, stream } => {
                AgentEvent::StreamClosed { offset, stream }
            }
            HostMessage::InfoReply(info) => {
                self.info.receive(info)?;
                return Ok(Handled::Reply);
            }
            HostMessage::CheckpointAccepted { seq, offset } => {
                self.checkpoints
                    .receive(CheckpointReply::Accepted { seq, offset })?;
                return Ok(Handled::Reply);
            }
            HostMessage::CheckpointRejected { offset, reason } => {
                self.checkpoints
                    .receive(CheckpointReply::Rejected { offset, reason })?;
                return Ok(Handled::Reply);
            }
            HostMessage::InputAck { end, outcome } => {
                self.input.acknowledge(end)?;
                self.push_event(AgentEvent::InputAcknowledged { end, outcome });
                return Ok(Handled::Event);
            }
            HostMessage::Error { code, message } => {
                // The terminal host's codes and the agent host's are the
                // same numbers (`crates/agent-host/CONTRACT.md`, R-BEYC2).
                let code = match code {
                    agent_host::protocol::ErrorCode::Malformed => {
                        terminal_host::protocol::ErrorCode::Malformed
                    }
                    agent_host::protocol::ErrorCode::NotAllowed => {
                        terminal_host::protocol::ErrorCode::NotAllowed
                    }
                    agent_host::protocol::ErrorCode::UnsupportedVersion => {
                        terminal_host::protocol::ErrorCode::UnsupportedVersion
                    }
                };
                return Err(ClientError::Host { code, message });
            }
            HostMessage::Goodbye if self.shutting_down => {
                self.goodbye = true;
                return Ok(Handled::Event);
            }
            HostMessage::Goodbye => {
                return Err(ClientError::Malformed("Goodbye without Shutdown".into()));
            }
            HostMessage::Welcome { .. } | HostMessage::Busy => {
                return Err(ClientError::Malformed(
                    "a connection answer after Welcome".into(),
                ));
            }
        };
        if !self.reading {
            return Err(ClientError::Malformed("a stream record before Read".into()));
        }
        self.push_event(event);
        Ok(Handled::Event)
    }

    /// Queue `event` for the owner, unless the connection is shutting down,
    /// when nobody takes events any more.
    fn push_event(&mut self, event: AgentEvent) {
        if !self.shutting_down {
            self.events.push_back(event);
        }
    }
}

/// An agent host reports its one child in `Info` as a terminal host does,
/// so [`super::terminal::pin_child`] pins it by the same rule (R-KQHJK).
///
/// The `Info` requests hand any stream record that arrives before their
/// reply to a sink that drops it. Every pin happens before the connection's
/// stream starts or any input is sent (a runtime's adoption before `Read`,
/// a Delete's or Restart's connection to a recorded host), where no record
/// can precede a reply; one there would be malformed and end the
/// connection, as at the connect's own `Info`. Pinning over a connection
/// whose stream runs would need its owner's event path instead.
impl super::terminal::ReportsChild for AgentConnection {
    type Info = Info;

    async fn ask_info(&mut self) -> Result<Info, ClientError> {
        debug_assert!(
            !self.reading,
            "a child is pinned only before the connection's stream starts"
        );
        self.info(&mut |_| {}).await
    }

    fn child_of(info: &Info) -> (u32, bool) {
        (info.child_pid, info.child_exit.is_some())
    }
}

/// What decoding one host message did: an event (or nothing the owner
/// sees), or the reply a request waits for, at which decoding pauses.
enum Handled {
    Event,
    Reply,
}

/// Why a host that welcomed this connection is still unavailable, when its
/// first `Info` failed: the reason that matches how it failed.
///
/// A host that stopped answering is `Timeout`, one that hung up is
/// `Closed`, a socket error is `Io`, and a host that sent `Error` refused
/// the connection. Calling every one of them malformed, as this once did,
/// put a wrong cause in every message about an unavailable agent host and
/// would mislead any caller that treats a malformed answer as a host it may
/// never use. The match is exhaustive so that a new client error has to be
/// placed here on purpose; the ones a fresh connection cannot raise for an
/// `Info` (refusals made before anything is sent, a full event queue) can
/// only mean a broken exchange, so they count as malformed.
fn first_info_unavailable(error: ClientError) -> super::client::Unavailable {
    use super::client::Unavailable;
    match error {
        ClientError::Timeout => Unavailable::Timeout,
        ClientError::Closed => Unavailable::Closed,
        ClientError::Io(why) => Unavailable::Io(why),
        ClientError::Host { code, message } => Unavailable::Refused { code, message },
        ClientError::Malformed(why) => {
            Unavailable::Malformed(format!("its first Info failed: {why}"))
        }
        error @ (ClientError::ReadAlreadyStarted
        | ClientError::EventQueueFull
        | ClientError::InvalidRequest(_)
        | ClientError::InputWindowFull { .. }) => {
            Unavailable::Malformed(format!("its first Info failed: {error}"))
        }
    }
}

#[cfg(test)]
mod tests {
    //! The client's own bookkeeping: the input recipe on its own, and the
    //! hand-off of records around a reply against a stand-in host (a
    //! listener in this process that sends exactly the frames a case
    //! needs). Real agent hosts are exercised by the direct agent's runtime
    //! tests (`crate::direct_agent::runtime::tests`).

    use super::*;
    use agent_host::protocol::{decode_client, encode_host};
    use std::time::Duration;
    use tokio::net::UnixListener;

    /// How long any one wait on the stand-in may take before the test fails.
    const WAIT: Duration = Duration::from_secs(10);

    /// An `Info` with the given input counts and stdin state, and nothing
    /// else of note.
    fn info_with(input_accepted: u64, input_written: u64, stdin: StdinState) -> Info {
        Info {
            host_pid: 1,
            child_pid: 2,
            child_exit: None,
            checkpoint_seq: 1,
            checkpoint_offset: 0,
            tail_start: 0,
            end: 0,
            input_accepted,
            input_written,
            stdin,
            tag: Vec::new(),
        }
    }

    /// Why: the runtime's write-ahead record names the input position each
    /// message ends at, computed before the host says anything; a host
    /// acknowledgement at any other position means the two disagree about
    /// what was written, which must end the connection rather than let the
    /// runtime mark the wrong message delivered.
    ///
    /// Specified: positions continue from the `input_accepted` the connect
    /// read; an acknowledgement must name the end of the `Input` in flight;
    /// one for no input is malformed.
    #[test]
    fn acknowledgements_must_name_the_end_of_the_input_in_flight() {
        let mut flight = InputFlight::connected(&info_with(100, 100, StdinState::Open));
        assert_eq!(flight.admit(10).expect("ready"), 110);
        assert!(flight.acknowledge(111).is_err(), "the wrong end");
        let mut flight = InputFlight::connected(&info_with(100, 100, StdinState::Open));
        flight.admit(10).expect("ready");
        flight.acknowledge(110).expect("the input in flight");
        assert_eq!(flight.admit(5).expect("ready again"), 115);
        flight.acknowledge(115).expect("the second input");
        assert!(flight.acknowledge(120).is_err(), "no input in flight");
    }

    /// Why: this is the recipe R-2EFTN promises never has a message held
    /// back by the host's pending-input budget, a tunable this client may
    /// not size anything from. Input an earlier supervisor's connection
    /// left pending counts against that budget, so the first send must
    /// wait for an `Info` showing it written; a second `Input` before the
    /// first is acknowledged could be held behind a program that stopped
    /// reading, and with it every `Checkpoint` and `Info` after it.
    ///
    /// Specified: with input pending at connect, nothing may be sent, and a
    /// refused send counts nothing; an `Info` with `input_written` equal to
    /// `input_accepted`, or with stdin closed, makes the connection drained
    /// for good; from then on one `Input` at a time, each after the last
    /// one's acknowledgement.
    #[test]
    fn input_waits_for_nothing_pending_and_then_goes_one_at_a_time() {
        let mut flight = InputFlight::connected(&info_with(10, 5, StdinState::Open));
        assert!(!flight.ready());
        assert!(matches!(
            flight.admit(1),
            Err(ClientError::InvalidRequest(_))
        ));
        assert_eq!(flight.next, 10, "a refused input is not counted");
        flight.observe(&info_with(10, 7, StdinState::Open));
        assert!(!flight.ready(), "still pending");
        flight.observe(&info_with(10, 10, StdinState::Open));
        assert!(flight.ready());
        assert_eq!(
            flight.admit(MAX_INPUT).expect("ready"),
            10 + MAX_INPUT as u64
        );
        assert!(!flight.ready(), "one in flight");
        assert!(flight.admit(1).is_err());
        flight
            .acknowledge(10 + MAX_INPUT as u64)
            .expect("acknowledged");
        assert!(flight.ready());

        let flight = InputFlight::connected(&info_with(10, 5, StdinState::Closed));
        assert!(
            flight.ready(),
            "a closed stdin discards at once, so nothing waits"
        );
    }

    /// The next client frame on `stream`, with `buf` holding what was read
    /// past it.
    async fn read_frame(stream: &mut UnixStream, buf: &mut Vec<u8>) -> ClientMessage {
        tokio::time::timeout(WAIT, async {
            loop {
                if let Some(frame) = split_frame(buf, MAX_FRAME).expect("a well-formed frame") {
                    let consumed = frame.consumed;
                    let message = decode_client(frame, 1).expect("a well-formed message");
                    buf.drain(..consumed);
                    return message;
                }
                assert_ne!(
                    stream.read_buf(buf).await.unwrap(),
                    0,
                    "the client closed the connection"
                );
            }
        })
        .await
        .expect("a frame from the client in time")
    }

    fn output(offset: u64, data: &[u8]) -> HostMessage {
        HostMessage::Output {
            offset,
            stream: Stream::Stdout,
            data: data.to_vec(),
        }
    }

    /// Why: the host places an `Info` reply after whatever records it had
    /// queued, and how much that is depends on its tunables, so the client
    /// must neither keep them all (unbounded) nor lose or reorder them.
    /// Records before the reply go to the request's sink; those after it
    /// must still come after it, or the runtime would act on output the
    /// reply's values do not yet cover as if they did.
    ///
    /// Specified: a request's sink receives exactly the records sent before
    /// its reply, in order, before the request returns; the record sent
    /// after the reply, in the same write, is the next event.
    #[tokio::test]
    async fn records_before_a_reply_go_to_the_sink_and_those_after_it_wait() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir
            .path()
            .join(crate::hosts::HostName::random().unwrap().to_string());
        let listener = UnixListener::bind(&socket).unwrap();
        let host = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buf = Vec::new();
            assert!(matches!(
                read_frame(&mut stream, &mut buf).await,
                ClientMessage::Hello { .. }
            ));
            stream
                .write_all(&encode_host(&HostMessage::Welcome { version: 1 }))
                .await
                .unwrap();
            assert_eq!(read_frame(&mut stream, &mut buf).await, ClientMessage::Info);
            stream
                .write_all(&encode_host(&HostMessage::InfoReply(info_with(
                    0,
                    0,
                    StdinState::Open,
                ))))
                .await
                .unwrap();
            assert_eq!(
                read_frame(&mut stream, &mut buf).await,
                ClientMessage::Read(0)
            );
            assert_eq!(read_frame(&mut stream, &mut buf).await, ClientMessage::Info);
            let mut frames = encode_host(&output(0, b"a"));
            frames.extend(encode_host(&output(1, b"b")));
            frames.extend(encode_host(&HostMessage::InfoReply(info_with(
                0,
                0,
                StdinState::Open,
            ))));
            frames.extend(encode_host(&output(2, b"c")));
            stream.write_all(&frames).await.unwrap();
            // Hold the connection open until the client is done with it.
            let mut rest = Vec::new();
            let _ = stream.read_to_end(&mut rest).await;
        });
        let deadlines = ClientDeadlines {
            reply: WAIT,
            ..ClientDeadlines::default()
        };
        let (mut connection, info) = AgentConnection::connect_with(&socket, deadlines)
            .await
            .expect("the stand-in welcomes");
        assert_eq!(info.input_accepted, 0);
        assert!(
            connection.may_send_input(),
            "nothing was pending at connect"
        );
        connection.start_read(0).await.expect("the read starts");
        let mut before = Vec::new();
        connection
            .info(&mut |event| before.push(event))
            .await
            .expect("the reply");
        assert_eq!(
            before,
            vec![
                AgentEvent::Output {
                    offset: 0,
                    stream: Stream::Stdout,
                    data: b"a".to_vec()
                },
                AgentEvent::Output {
                    offset: 1,
                    stream: Stream::Stdout,
                    data: b"b".to_vec()
                },
            ]
        );
        let after = tokio::time::timeout(WAIT, connection.next_event())
            .await
            .expect("in time")
            .expect("the record after the reply");
        assert_eq!(
            after,
            AgentEvent::Output {
                offset: 2,
                stream: Stream::Stdout,
                data: b"c".to_vec()
            }
        );
        drop(connection);
        host.await.ok();
    }

    /// Why: a direct agent's runtime and the supervisor's settles report
    /// why an agent host is unavailable, and every failed first `Info` used
    /// to read "malformed", whatever happened: a host that merely stopped
    /// answering, or hung up, was described as one that broke the protocol,
    /// and a caller that treats a malformed answer as a host it may never use
    /// would refuse a host that is only slow.
    ///
    /// Specified: a timeout, a close, a socket error and a host `Error`
    /// become `Timeout`, `Closed`, `Io` (same text) and `Refused` (same code
    /// and message); a malformed answer and the errors a fresh connection's
    /// `Info` cannot raise become `Malformed`, naming the first `Info`.
    #[test]
    fn a_failed_first_info_keeps_its_cause() {
        use super::super::client::Unavailable;
        use terminal_host::protocol::ErrorCode;

        assert_eq!(
            first_info_unavailable(ClientError::Timeout),
            Unavailable::Timeout
        );
        assert_eq!(
            first_info_unavailable(ClientError::Closed),
            Unavailable::Closed
        );
        assert_eq!(
            first_info_unavailable(ClientError::Io("reset".into())),
            Unavailable::Io("reset".into())
        );
        assert_eq!(
            first_info_unavailable(ClientError::Host {
                code: ErrorCode::NotAllowed,
                message: "no".into(),
            }),
            Unavailable::Refused {
                code: ErrorCode::NotAllowed,
                message: "no".into(),
            }
        );
        for error in [
            ClientError::Malformed("bad frame".into()),
            ClientError::ReadAlreadyStarted,
            ClientError::EventQueueFull,
            ClientError::InvalidRequest("empty input"),
            ClientError::InputWindowFull { needed: 2, room: 1 },
        ] {
            match first_info_unavailable(error.clone()) {
                Unavailable::Malformed(why) => assert!(
                    why.starts_with("its first Info failed: "),
                    "{error:?} -> {why}"
                ),
                other => panic!("{error:?} became {other:?}, not Malformed"),
            }
        }
    }
}
