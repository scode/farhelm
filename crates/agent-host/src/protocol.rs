//! The wire format: frames, every message of every protocol version, the
//! child spec, and the limits CONTRACT.md states.
//!
//! Pure: nothing here does I/O, so a client can drive the protocol over any
//! transport (a blocking socket, an async one, a test buffer) and the host's
//! event loop and the tests share one definition of every byte. Everything
//! here is permanent once shipped (CONTRACT.md, "Change policy"): a message
//! or field is never changed or removed, and the golden fixtures in
//! `tests/golden/` pin the exact bytes.
//!
//! The frame header, the field encodings and the connection-level messages
//! (`Hello`, `Shutdown`, `Welcome`, `Busy`, `Error`, `Goodbye`) are the
//! terminal host's, byte for byte, so one client that only says hello and
//! shuts a host down stops either kind. Every other kind number differs from
//! every terminal host kind, so a client speaking to the wrong kind of host
//! gets "unknown kind, malformed" and never a body misread as another
//! message (CONTRACT.md, "Relation to the terminal host").
//!
//! Decoding is strict. A frame with trailing bytes, an option tag other than
//! 0 or 1, a field outside its stated range or an unknown kind is malformed,
//! never guessed at: a lenient decoder would let a peer depend on bytes this
//! version never meant to accept, which a later version could then not
//! change.
//!
//! The wire limits below are version 1's. A limit on what one frame may
//! hold or one connection may send belongs to the protocol version that
//! states it (CONTRACT.md, "Change policy"): a later version may raise one
//! only for connections that negotiated that version, so a v2 author adds
//! per-version limits beside these instead of editing them, and the decoders
//! take the negotiated version for that reason. Limits on what the host
//! keeps for every client ([`MAX_CHECKPOINT`], [`MAX_TAG`]) are not per
//! connection, and hold whatever version a connection negotiated.
//!
//! The connection lifecycle (`Hello`, `Shutdown` and their answers) has a
//! codec of its own, [`lifecycle`], fixed at version 1's encodings: the host
//! decodes every `Hello` with it, before any version is agreed, and a stop
//! client that offers version 1 meets only those encodings, so one written
//! once keeps working against every later host (CONTRACT.md, "Relation to
//! the terminal host").
//!
//! How the host spends memory and time within these limits (the pending
//! input budget, the journal's run charge, the pre-`Hello` allowances, the
//! drain and flush timings) is not here: those are tunable internals, not
//! frozen, and live in the hidden `tunables` module, which clients must not
//! use.

use std::fmt;

/// The protocol version this crate speaks, and the highest it offers.
pub const PROTOCOL_VERSION: u32 = 1;
/// The child spec format this crate reads.
pub const SPEC_VERSION: u32 = 1;

/// Longest frame body (kind byte included), in bytes. The child spec is the
/// one frame with a limit of its own, [`MAX_SPEC`].
pub const MAX_FRAME: usize = 16 * 1024 * 1024 + 64 * 1024;
/// Longest child spec frame body (kind byte included), in bytes: the limit
/// on its length field. A host reads at most this plus five bytes from
/// stdin: the four of that field, and one more that tells a spec exactly at
/// the limit from one past it.
pub const MAX_SPEC: usize = 32 * 1024 * 1024 + 64 * 1024;
/// Largest checkpoint blob, in bytes.
pub const MAX_CHECKPOINT: usize = 16 * 1024 * 1024;
/// Longest client tag, in bytes.
pub const MAX_TAG: usize = 4 * 1024;
/// Smallest journal cap a spawn may ask for.
pub const MIN_JOURNAL_CAP: u64 = 64 * 1024;
/// Largest journal cap a spawn may ask for.
pub const MAX_JOURNAL_CAP: u64 = 1024 * 1024 * 1024;
/// Longest `Input`, in bytes. Large enough that a client can keep each
/// message it frames inside the input (a line of JSON, say) within one
/// `Input`, which is what keeps that message whole or wholly unwritten
/// across connection changes (CONTRACT.md, "Input").
pub const MAX_INPUT: usize = 1024 * 1024;
/// Longest `Output` chunk the host sends.
pub const MAX_OUTPUT_CHUNK: usize = 64 * 1024;
/// Longest `Error` message, in bytes.
pub const MAX_ERROR_MESSAGE: usize = 1024;

/// Message kinds.
///
/// The connection-level kinds (`HELLO`, `SHUTDOWN`, `WELCOME`, `BUSY`,
/// `ERROR`, `GOODBYE`) carry the terminal host's numbers and encodings.
/// Every other kind lies in the ranges the contract reserves for the agent
/// host in all its versions, client kinds in [`CLIENT_RANGE`] and host kinds
/// in [`HOST_RANGE`], which the terminal host has never used: so a client
/// speaking to the wrong kind of host gets "unknown kind, malformed", now
/// and after either host adds kinds (CONTRACT.md, "Relation to the terminal
/// host").
///
/// The spawn frame, read only from stdin, is 0x02 rather than the terminal
/// host's 0x01, so a starter that pipes one host's spec to the other is
/// refused at start rather than having it read under the wrong format.
///
/// 0x82 is reserved, as in the terminal host: no version may give it a
/// meaning, so that a frame of that kind means the same thing (nothing) to
/// either kind of host and client.
pub mod kind {
    use std::ops::RangeInclusive;

    /// Client kinds the agent host's versions may allocate, beyond the
    /// shared lifecycle kinds.
    pub const CLIENT_RANGE: RangeInclusive<u8> = 0x40..=0x5f;
    /// Host kinds the agent host's versions may allocate, beyond the shared
    /// lifecycle kinds.
    pub const HOST_RANGE: RangeInclusive<u8> = 0xc0..=0xdf;

    pub const SPAWN: u8 = 0x02;
    pub const HELLO: u8 = 0x10;
    pub const SHUTDOWN: u8 = 0x16;
    pub const INFO: u8 = 0x40;
    pub const READ: u8 = 0x41;
    pub const CHECKPOINT: u8 = 0x42;
    pub const INPUT: u8 = 0x43;
    pub const WELCOME: u8 = 0x80;
    pub const BUSY: u8 = 0x81;
    pub const ERROR: u8 = 0x8c;
    pub const GOODBYE: u8 = 0x8d;
    pub const INFO_REPLY: u8 = 0xc0;
    pub const CHECKPOINT_RECORD: u8 = 0xc1;
    pub const OUTPUT: u8 = 0xc2;
    pub const GAP: u8 = 0xc3;
    pub const EXITED: u8 = 0xc4;
    pub const CHECKPOINT_ACCEPTED: u8 = 0xc5;
    pub const CHECKPOINT_REJECTED: u8 = 0xc6;
    pub const INPUT_ACK: u8 = 0xc7;
    pub const STREAM_CLOSED: u8 = 0xc8;
}

/// Which of the child's output pipes an `Output` came from. The
/// discriminants are the wire values; any other value is malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Stream {
    Stdout = 0,
    Stderr = 1,
}

/// How the child ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChildExit {
    /// It exited with this status.
    Code(i32),
    /// A signal with this number ended it.
    Signal(i32),
}

/// The child spec: everything about the child, read from the host's stdin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spawn {
    pub argv: Vec<Vec<u8>>,
    pub cwd: Vec<u8>,
    pub env: Vec<Vec<u8>>,
    pub journal_cap: u64,
    pub tag: Vec<u8>,
    /// A checkpoint the journal starts with, at offset 0: what a client
    /// restarting a program hands its successor (CONTRACT.md, "Journal").
    pub initial_checkpoint: Option<Vec<u8>>,
}

/// Why the host rejected a checkpoint. The discriminants are the wire
/// values (CONTRACT.md, "Checkpoints").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CheckpointRejection {
    /// The blob is over [`MAX_CHECKPOINT`].
    TooLarge = 1,
    /// The offset lies before the stored checkpoint's.
    BeforeCurrent = 2,
    /// The offset lies after the end of the output stream.
    AfterEnd = 3,
}

/// What became of one `Input`. The discriminants are the wire values; any
/// other value is malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum InputOutcome {
    /// Every byte reached the child's stdin pipe.
    Written = 0,
    /// Not every byte did: stdin broke before or while it was written, or
    /// was already closed. Bytes written before the break are a prefix of
    /// the input stream, and `Info`'s `input_written` says where it ends.
    Discarded = 1,
}

/// Whether the host still writes input to the child's stdin. The
/// discriminants are the wire values; any other value is malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StdinState {
    Open = 0,
    /// Closed for good: a write failed, or the host closed it. Every byte
    /// accepted from then on is discarded.
    Closed = 1,
}

/// Why the host closed a connection with an error. The discriminants are the
/// wire values, the terminal host's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ErrorCode {
    Malformed = 1,
    NotAllowed = 2,
    UnsupportedVersion = 3,
}

/// The host's answer to `Info`.
///
/// Whether the tail starts with a gap is not a field: it does exactly when
/// `tail_start > checkpoint_offset` (CONTRACT.md, "Host messages").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub host_pid: u32,
    pub child_pid: u32,
    /// `None` while the child runs.
    pub child_exit: Option<ChildExit>,
    /// Sequence number of the stored checkpoint: 1 for the initial one,
    /// counting up with each acceptance, 0 when none is stored.
    pub checkpoint_seq: u64,
    /// Offset of the stored checkpoint (0 when there is none).
    pub checkpoint_offset: u64,
    /// Offset where retained output starts (`end` when none is retained).
    pub tail_start: u64,
    /// Offset of the next output byte.
    pub end: u64,
    /// Input bytes accepted since spawn, from every connection: the input
    /// position just past the last accepted `Input`.
    pub input_accepted: u64,
    /// Input bytes written to stdin since spawn, always a prefix of those
    /// accepted.
    pub input_written: u64,
    pub stdin: StdinState,
    pub tag: Vec<u8>,
}

/// A message from the client to the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientMessage {
    Hello {
        version: u32,
        take_over: bool,
    },
    Info,
    /// Start this connection's stream at this offset.
    Read(u64),
    Checkpoint {
        offset: u64,
        blob: Vec<u8>,
    },
    Input(Vec<u8>),
    Shutdown,
}

/// A message from the host to the client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostMessage {
    Welcome {
        version: u32,
    },
    Busy,
    InfoReply(Info),
    /// The stored checkpoint, with the sequence number that tells a client
    /// whether it already holds this exact state.
    CheckpointRecord {
        seq: u64,
        offset: u64,
        blob: Vec<u8>,
    },
    Output {
        offset: u64,
        stream: Stream,
        data: Vec<u8>,
    },
    Gap {
        from: u64,
        to: u64,
    },
    Exited {
        offset: u64,
        exit: ChildExit,
    },
    /// The host will deliver no more bytes from this output pipe: it read
    /// end of file there, or reading it failed. `offset` is where the output
    /// stream stood when the host saw that, and the child may still have
    /// been running. Not evidence of a clean end of file: a read error ends
    /// a pipe the same way. At most one per pipe.
    StreamClosed {
        offset: u64,
        stream: Stream,
    },
    /// The checkpoint is stored, as number `seq`.
    CheckpointAccepted {
        seq: u64,
        offset: u64,
    },
    CheckpointRejected {
        offset: u64,
        reason: CheckpointRejection,
    },
    /// The fate of one `Input`: `end` is the input position just past it
    /// (input positions count every byte the host accepted since spawn,
    /// from every connection). One per `Input` the connection sent, in
    /// order, while it stays the client (CONTRACT.md, "Input").
    InputAck {
        end: u64,
        outcome: InputOutcome,
    },
    Error {
        code: ErrorCode,
        message: String,
    },
    Goodbye,
}

/// A frame or message that breaks the format. The text names what was wrong,
/// for diagnostics; callers must not match on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Malformed(pub &'static str);

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "malformed frame: {}", self.0)
    }
}

impl std::error::Error for Malformed {}

// ---- Framing ----------------------------------------------------------------

/// One frame split off the front of a buffer: its kind, its body and how
/// many bytes of the buffer it used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawFrame<'a> {
    pub kind: u8,
    pub body: &'a [u8],
    pub consumed: usize,
}

/// Split the first frame off `buf`, if a whole one is there.
///
/// `Ok(None)` means more bytes are needed. A length of 0 or above `max` is
/// malformed as soon as the length field is complete, so a peer cannot make
/// the reader buffer an oversized frame before refusing it.
pub fn split_frame(buf: &[u8], max: usize) -> Result<Option<RawFrame<'_>>, Malformed> {
    let Some(length) = buf.get(..4) else {
        return Ok(None);
    };
    let length = u32::from_be_bytes(length.try_into().expect("four bytes")) as usize;
    if length == 0 {
        return Err(Malformed("empty frame"));
    }
    if length > max {
        return Err(Malformed("frame too long"));
    }
    let Some(frame) = buf.get(4..4 + length) else {
        return Ok(None);
    };
    Ok(Some(RawFrame {
        kind: frame[0],
        body: &frame[1..],
        consumed: 4 + length,
    }))
}

/// Builds one frame's body.
struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    fn new(kind: u8) -> Self {
        // The length is patched in by `finish`.
        Self {
            buf: vec![0, 0, 0, 0, kind],
        }
    }
    fn u8(&mut self, value: u8) -> &mut Self {
        self.buf.push(value);
        self
    }
    fn u16(&mut self, value: u16) -> &mut Self {
        self.buf.extend_from_slice(&value.to_be_bytes());
        self
    }
    fn u32(&mut self, value: u32) -> &mut Self {
        self.buf.extend_from_slice(&value.to_be_bytes());
        self
    }
    fn u64(&mut self, value: u64) -> &mut Self {
        self.buf.extend_from_slice(&value.to_be_bytes());
        self
    }
    fn i32(&mut self, value: i32) -> &mut Self {
        self.buf.extend_from_slice(&value.to_be_bytes());
        self
    }
    fn bytes(&mut self, value: &[u8]) -> &mut Self {
        self.u32(u32::try_from(value.len()).expect("field longer than 4 GiB"));
        self.buf.extend_from_slice(value);
        self
    }
    fn list(&mut self, values: &[Vec<u8>]) -> &mut Self {
        self.u32(u32::try_from(values.len()).expect("list longer than 4 Gi items"));
        for value in values {
            self.bytes(value);
        }
        self
    }
    fn exit(&mut self, exit: ChildExit) -> &mut Self {
        match exit {
            ChildExit::Code(code) => self.u8(0).i32(code),
            ChildExit::Signal(signal) => self.u8(1).i32(signal),
        }
    }
    fn finish(&mut self) -> Vec<u8> {
        let length = u32::try_from(self.buf.len() - 4).expect("frame longer than 4 GiB");
        self.buf[..4].copy_from_slice(&length.to_be_bytes());
        std::mem::take(&mut self.buf)
    }
}

/// Reads one frame's body, field by field.
struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Malformed> {
        if self.rest.len() < n {
            return Err(Malformed("body too short"));
        }
        let (head, tail) = self.rest.split_at(n);
        self.rest = tail;
        Ok(head)
    }
    fn u8(&mut self) -> Result<u8, Malformed> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, Malformed> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().expect("two")))
    }
    fn u32(&mut self) -> Result<u32, Malformed> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().expect("four")))
    }
    fn u64(&mut self) -> Result<u64, Malformed> {
        Ok(u64::from_be_bytes(self.take(8)?.try_into().expect("eight")))
    }
    fn i32(&mut self) -> Result<i32, Malformed> {
        Ok(i32::from_be_bytes(self.take(4)?.try_into().expect("four")))
    }
    fn bool(&mut self) -> Result<bool, Malformed> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Malformed("flag is neither 0 nor 1")),
        }
    }
    fn bytes(&mut self, max: usize) -> Result<Vec<u8>, Malformed> {
        let length = self.u32()? as usize;
        if length > max {
            return Err(Malformed("field too long"));
        }
        Ok(self.take(length)?.to_vec())
    }
    /// A list of byte strings, each at most `max_item` bytes. The list as a
    /// whole needs no bound of its own: it lies inside one frame, which
    /// [`split_frame`] has already bounded.
    fn list(&mut self, max_item: usize) -> Result<Vec<Vec<u8>>, Malformed> {
        let count = self.u32()? as usize;
        // Every item needs at least its four-byte length, so a count the
        // remaining body cannot hold is refused before anything is allocated.
        if count > self.rest.len() / 4 {
            return Err(Malformed("list count exceeds the body"));
        }
        let mut items = Vec::with_capacity(count);
        for _ in 0..count {
            items.push(self.bytes(max_item)?);
        }
        Ok(items)
    }
    fn stream(&mut self) -> Result<Stream, Malformed> {
        match self.u8()? {
            0 => Ok(Stream::Stdout),
            1 => Ok(Stream::Stderr),
            _ => Err(Malformed("unknown output stream")),
        }
    }
    fn exit(&mut self) -> Result<ChildExit, Malformed> {
        match self.u8()? {
            0 => Ok(ChildExit::Code(self.i32()?)),
            1 => Ok(ChildExit::Signal(self.i32()?)),
            _ => Err(Malformed("unknown exit status kind")),
        }
    }
    fn end(self) -> Result<(), Malformed> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            Err(Malformed("trailing bytes"))
        }
    }
}

// ---- The child spec -----------------------------------------------------------

/// Encode a child spec as the one frame a host reads from stdin.
pub fn encode_spawn(spawn: &Spawn) -> Vec<u8> {
    let mut w = Writer::new(kind::SPAWN);
    w.u32(SPEC_VERSION)
        .list(&spawn.argv)
        .bytes(&spawn.cwd)
        .list(&spawn.env)
        .u64(spawn.journal_cap)
        .bytes(&spawn.tag);
    match &spawn.initial_checkpoint {
        None => w.u8(0),
        Some(blob) => w.u8(1).bytes(blob),
    };
    w.finish()
}

/// Decode a whole child spec, as read from stdin to end of file.
///
/// Everything CONTRACT.md requires of the spec is checked here: the version,
/// a nonempty argv without NUL bytes whose program (`argv[0]`) is an
/// absolute path, an absolute working directory,
/// `NAME=value` environment entries, the cap, tag and checkpoint limits, and
/// that nothing follows the frame.
pub fn decode_spawn(input: &[u8]) -> Result<Spawn, Malformed> {
    let frame = split_frame(input, MAX_SPEC)?.ok_or(Malformed("incomplete child spec"))?;
    if frame.consumed != input.len() {
        return Err(Malformed("bytes after the child spec"));
    }
    if frame.kind != kind::SPAWN {
        return Err(Malformed("not a child spec"));
    }
    let mut r = Reader { rest: frame.body };
    if r.u32()? != SPEC_VERSION {
        return Err(Malformed("unsupported child spec version"));
    }
    let argv = r.list(MAX_SPEC)?;
    let cwd = r.bytes(MAX_SPEC)?;
    let env = r.list(MAX_SPEC)?;
    let journal_cap = r.u64()?;
    let tag = r.bytes(MAX_TAG)?;
    let initial_checkpoint = if r.bool()? {
        Some(r.bytes(MAX_CHECKPOINT)?)
    } else {
        None
    };
    r.end()?;
    if argv.is_empty() || argv[0].is_empty() {
        return Err(Malformed("empty argv"));
    }
    // The host does no PATH lookup: its starter resolves the program, so
    // what runs never depends on the child's PATH or the host's.
    if argv[0].first() != Some(&b'/') {
        return Err(Malformed("program is not an absolute path"));
    }
    if argv
        .iter()
        .chain(&env)
        .chain([&cwd])
        .any(|item| item.contains(&0))
    {
        return Err(Malformed("NUL byte in argv, env or cwd"));
    }
    if cwd.first() != Some(&b'/') {
        return Err(Malformed("working directory is not absolute"));
    }
    if env.iter().any(|entry| {
        entry
            .iter()
            .position(|&b| b == b'=')
            .is_none_or(|eq| eq == 0)
    }) {
        return Err(Malformed("environment entry is not NAME=value"));
    }
    if !(MIN_JOURNAL_CAP..=MAX_JOURNAL_CAP).contains(&journal_cap) {
        return Err(Malformed("journal cap out of range"));
    }
    Ok(Spawn {
        argv,
        cwd,
        env,
        journal_cap,
        tag,
        initial_checkpoint,
    })
}

// ---- The lifecycle codec ----------------------------------------------------------

/// The fixed codec for the connection lifecycle: `Hello` and `Shutdown` from
/// the client, `Welcome`, `Busy`, `Error` and `Goodbye` from the host, in
/// version 1's encodings.
///
/// The contract freezes three things about these kinds for every version
/// (CONTRACT.md, "Relation to the terminal host"): what happens before a
/// whole `Hello` is read, so the host decodes every `Hello` here, before any
/// version is agreed; the stop exchange (`Hello` offering version 1 with
/// take-over, `Welcome`, `Shutdown`, `Goodbye` or `Error`) on a connection
/// that negotiated version 1, which a client that only says hello and shuts
/// the host down (a supervisor stopping hosts it did not start, a test
/// harness's sweep) speaks; and the `Error` layout. The bytes are the
/// terminal host's, so one such client stops either kind of host.
///
/// Version 1's general codec ([`encode_client`], [`decode_client`],
/// [`encode_host`], [`decode_host`]) delegates these kinds here, and the host
/// routes `Shutdown` here on every connection; both are choices of this
/// build, not promises. In particular, [`decode_host`] here knows `Error`
/// codes 1 to 3 only: a later version that adds codes (sent only in answer
/// to a `Hello` offering it or on its own connections) decodes `Error` in
/// its own codec rather than here, so that a version-1 decoder keeps
/// refusing a code it does not know.
pub mod lifecycle {
    use super::{
        ClientMessage, ErrorCode, HostMessage, MAX_ERROR_MESSAGE, Malformed, RawFrame, Reader,
        Writer, kind,
    };

    /// The protocol version a lifecycle-only client offers. Every host
    /// version accepts it, answers it with a `Welcome` for version 1, and
    /// takes `Shutdown` from the connection.
    pub const VERSION: u32 = 1;

    /// Whether a client frame of this kind is a lifecycle message, which the
    /// host decodes with [`decode_client`] here rather than the negotiated
    /// data codec.
    pub fn is_client_kind(kind: u8) -> bool {
        matches!(kind, kind::HELLO | kind::SHUTDOWN)
    }

    /// Whether a host frame of this kind is a lifecycle answer.
    pub fn is_host_kind(kind: u8) -> bool {
        matches!(
            kind,
            kind::WELCOME | kind::BUSY | kind::ERROR | kind::GOODBYE
        )
    }

    /// A `Hello` frame offering `version`.
    pub fn hello(version: u32, take_over: bool) -> Vec<u8> {
        Writer::new(kind::HELLO)
            .u32(version)
            .u8(u8::from(take_over))
            .finish()
    }

    /// The `Shutdown` frame.
    pub fn shutdown() -> Vec<u8> {
        Writer::new(kind::SHUTDOWN).finish()
    }

    /// A `Welcome` frame agreeing on `version`.
    pub fn welcome(version: u32) -> Vec<u8> {
        Writer::new(kind::WELCOME).u32(version).finish()
    }

    /// The `Busy` frame.
    pub fn busy() -> Vec<u8> {
        Writer::new(kind::BUSY).finish()
    }

    /// An `Error` frame. The message is truncated to [`MAX_ERROR_MESSAGE`]
    /// bytes at a character boundary, so the limit can never turn a valid
    /// message into malformed text.
    pub fn error(code: ErrorCode, message: &str) -> Vec<u8> {
        let mut end = message.len().min(MAX_ERROR_MESSAGE);
        while !message.is_char_boundary(end) {
            end -= 1;
        }
        Writer::new(kind::ERROR)
            .u16(code as u16)
            .bytes(&message.as_bytes()[..end])
            .finish()
    }

    /// The `Goodbye` frame.
    pub fn goodbye() -> Vec<u8> {
        Writer::new(kind::GOODBYE).finish()
    }

    /// Decode a client lifecycle frame: `Hello` or `Shutdown`. Any other
    /// kind is malformed here, data messages included.
    pub fn decode_client(frame: RawFrame<'_>) -> Result<ClientMessage, Malformed> {
        let mut r = Reader { rest: frame.body };
        let message = match frame.kind {
            kind::HELLO => ClientMessage::Hello {
                version: r.u32()?,
                take_over: r.bool()?,
            },
            kind::SHUTDOWN => ClientMessage::Shutdown,
            _ => return Err(Malformed("not a lifecycle message")),
        };
        r.end()?;
        Ok(message)
    }

    /// Decode a host lifecycle answer: `Welcome`, `Busy`, `Error` or
    /// `Goodbye`. Any other kind is malformed here: a lifecycle-only client
    /// asks for nothing else, so anything else means the peer is not a host
    /// it can stop.
    pub fn decode_host(frame: RawFrame<'_>) -> Result<HostMessage, Malformed> {
        let mut r = Reader { rest: frame.body };
        let message = match frame.kind {
            kind::WELCOME => HostMessage::Welcome { version: r.u32()? },
            kind::BUSY => HostMessage::Busy,
            kind::ERROR => {
                let code = match r.u16()? {
                    1 => ErrorCode::Malformed,
                    2 => ErrorCode::NotAllowed,
                    3 => ErrorCode::UnsupportedVersion,
                    _ => return Err(Malformed("unknown error code")),
                };
                let message = String::from_utf8(r.bytes(MAX_ERROR_MESSAGE)?)
                    .map_err(|_| Malformed("error message is not UTF-8"))?;
                HostMessage::Error { code, message }
            }
            kind::GOODBYE => HostMessage::Goodbye,
            _ => return Err(Malformed("not a lifecycle message")),
        };
        r.end()?;
        Ok(message)
    }
}

// ---- Client messages ------------------------------------------------------------

/// Encode a client message as one frame.
pub fn encode_client(message: &ClientMessage) -> Vec<u8> {
    match message {
        ClientMessage::Hello { version, take_over } => lifecycle::hello(*version, *take_over),
        ClientMessage::Info => Writer::new(kind::INFO).finish(),
        ClientMessage::Read(offset) => Writer::new(kind::READ).u64(*offset).finish(),
        ClientMessage::Checkpoint { offset, blob } => Writer::new(kind::CHECKPOINT)
            .u64(*offset)
            .bytes(blob)
            .finish(),
        ClientMessage::Input(data) => Writer::new(kind::INPUT).bytes(data).finish(),
        ClientMessage::Shutdown => lifecycle::shutdown(),
    }
}

/// Decode one client frame (as split by [`split_frame`]) of the negotiated
/// protocol `version`. A version this crate does not know is refused: what a
/// frame may hold, and its limits, belong to a version.
///
/// A checkpoint blob larger than [`MAX_CHECKPOINT`] still decodes (up to the
/// frame limit): rejecting it is the journal's decision, with its own reply,
/// not a malformed frame.
pub fn decode_client(frame: RawFrame<'_>, version: u32) -> Result<ClientMessage, Malformed> {
    match version {
        1 => decode_client_v1(frame),
        _ => Err(Malformed("unknown protocol version")),
    }
}

fn decode_client_v1(frame: RawFrame<'_>) -> Result<ClientMessage, Malformed> {
    if lifecycle::is_client_kind(frame.kind) {
        return lifecycle::decode_client(frame);
    }
    let mut r = Reader { rest: frame.body };
    let message = match frame.kind {
        kind::INFO => ClientMessage::Info,
        kind::READ => ClientMessage::Read(r.u64()?),
        kind::CHECKPOINT => ClientMessage::Checkpoint {
            offset: r.u64()?,
            blob: r.bytes(MAX_FRAME)?,
        },
        kind::INPUT => {
            let data = r.bytes(MAX_INPUT)?;
            if data.is_empty() {
                return Err(Malformed("empty input"));
            }
            ClientMessage::Input(data)
        }
        _ => return Err(Malformed("unknown client message kind")),
    };
    r.end()?;
    Ok(message)
}

// ---- Host messages --------------------------------------------------------------

/// Encode a host message as one frame.
pub fn encode_host(message: &HostMessage) -> Vec<u8> {
    match message {
        HostMessage::Welcome { version } => lifecycle::welcome(*version),
        HostMessage::Busy => lifecycle::busy(),
        HostMessage::InfoReply(info) => {
            let mut w = Writer::new(kind::INFO_REPLY);
            w.u32(info.host_pid).u32(info.child_pid);
            match info.child_exit {
                None => w.u8(0).u8(0).i32(0),
                Some(exit) => w.u8(1).exit(exit),
            };
            w.u64(info.checkpoint_seq)
                .u64(info.checkpoint_offset)
                .u64(info.tail_start)
                .u64(info.end)
                .u64(info.input_accepted)
                .u64(info.input_written)
                .u8(info.stdin as u8)
                .bytes(&info.tag)
                .finish()
        }
        HostMessage::CheckpointRecord { seq, offset, blob } => Writer::new(kind::CHECKPOINT_RECORD)
            .u64(*seq)
            .u64(*offset)
            .bytes(blob)
            .finish(),
        HostMessage::Output {
            offset,
            stream,
            data,
        } => Writer::new(kind::OUTPUT)
            .u64(*offset)
            .u8(*stream as u8)
            .bytes(data)
            .finish(),
        HostMessage::Gap { from, to } => Writer::new(kind::GAP).u64(*from).u64(*to).finish(),
        HostMessage::Exited { offset, exit } => {
            Writer::new(kind::EXITED).u64(*offset).exit(*exit).finish()
        }
        HostMessage::StreamClosed { offset, stream } => Writer::new(kind::STREAM_CLOSED)
            .u64(*offset)
            .u8(*stream as u8)
            .finish(),
        HostMessage::CheckpointAccepted { seq, offset } => Writer::new(kind::CHECKPOINT_ACCEPTED)
            .u64(*seq)
            .u64(*offset)
            .finish(),
        HostMessage::CheckpointRejected { offset, reason } => {
            Writer::new(kind::CHECKPOINT_REJECTED)
                .u64(*offset)
                .u8(*reason as u8)
                .finish()
        }
        HostMessage::InputAck { end, outcome } => Writer::new(kind::INPUT_ACK)
            .u64(*end)
            .u8(*outcome as u8)
            .finish(),
        HostMessage::Error { code, message } => lifecycle::error(*code, message),
        HostMessage::Goodbye => lifecycle::goodbye(),
    }
}

/// Decode one host frame (as split by [`split_frame`]) of the negotiated
/// protocol `version`; a version this crate does not know is refused, as
/// for [`decode_client`]. `Welcome`, `Busy` and an `Error` that answer a
/// `Hello` offering version 1 are decoded with [`lifecycle::decode_host`]:
/// every host version answers that `Hello` in version 1's encodings
/// (CONTRACT.md, "Connections and version negotiation").
pub fn decode_host(frame: RawFrame<'_>, version: u32) -> Result<HostMessage, Malformed> {
    match version {
        1 => decode_host_v1(frame),
        _ => Err(Malformed("unknown protocol version")),
    }
}

fn decode_host_v1(frame: RawFrame<'_>) -> Result<HostMessage, Malformed> {
    if lifecycle::is_host_kind(frame.kind) {
        return lifecycle::decode_host(frame);
    }
    let mut r = Reader { rest: frame.body };
    let message = match frame.kind {
        kind::INFO_REPLY => {
            let host_pid = r.u32()?;
            let child_pid = r.u32()?;
            let child_exit = match r.u8()? {
                0 => {
                    if (r.u8()?, r.i32()?) != (0, 0) {
                        return Err(Malformed("exit status set while running"));
                    }
                    None
                }
                1 => Some(r.exit()?),
                _ => return Err(Malformed("unknown child state")),
            };
            HostMessage::InfoReply(Info {
                host_pid,
                child_pid,
                child_exit,
                checkpoint_seq: r.u64()?,
                checkpoint_offset: r.u64()?,
                tail_start: r.u64()?,
                end: r.u64()?,
                input_accepted: r.u64()?,
                input_written: r.u64()?,
                stdin: match r.u8()? {
                    0 => StdinState::Open,
                    1 => StdinState::Closed,
                    _ => return Err(Malformed("unknown stdin state")),
                },
                tag: r.bytes(MAX_TAG)?,
            })
        }
        kind::CHECKPOINT_RECORD => HostMessage::CheckpointRecord {
            seq: r.u64()?,
            offset: r.u64()?,
            blob: r.bytes(MAX_CHECKPOINT)?,
        },
        kind::OUTPUT => {
            let offset = r.u64()?;
            let stream = r.stream()?;
            let data = r.bytes(MAX_OUTPUT_CHUNK)?;
            if data.is_empty() {
                return Err(Malformed("empty output"));
            }
            HostMessage::Output {
                offset,
                stream,
                data,
            }
        }
        kind::GAP => HostMessage::Gap {
            from: r.u64()?,
            to: r.u64()?,
        },
        kind::EXITED => HostMessage::Exited {
            offset: r.u64()?,
            exit: r.exit()?,
        },
        kind::STREAM_CLOSED => HostMessage::StreamClosed {
            offset: r.u64()?,
            stream: r.stream()?,
        },
        kind::CHECKPOINT_ACCEPTED => HostMessage::CheckpointAccepted {
            seq: r.u64()?,
            offset: r.u64()?,
        },
        kind::CHECKPOINT_REJECTED => HostMessage::CheckpointRejected {
            offset: r.u64()?,
            reason: match r.u8()? {
                1 => CheckpointRejection::TooLarge,
                2 => CheckpointRejection::BeforeCurrent,
                3 => CheckpointRejection::AfterEnd,
                _ => return Err(Malformed("unknown rejection reason")),
            },
        },
        kind::INPUT_ACK => HostMessage::InputAck {
            end: r.u64()?,
            outcome: match r.u8()? {
                0 => InputOutcome::Written,
                1 => InputOutcome::Discarded,
                _ => return Err(Malformed("unknown input outcome")),
            },
        },
        _ => return Err(Malformed("unknown host message kind")),
    };
    r.end()?;
    Ok(message)
}
