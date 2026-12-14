//! The lifecycle-only client: a connection that can only end the host it
//! reached, for code that may meet an agent host as well as a terminal host
//! (the stop command, and the stop paths of launches and Delete).
//!
//! It speaks one fixed exchange and nothing else: `Hello` offering
//! [`LIFECYCLE_VERSION`] with take-over, `Welcome` for that version, then
//! `Shutdown`, answered by `Goodbye` or `Error`. Both kinds of host answer it
//! alike in every version. The terminal host's contract keeps the encodings
//! of everything exchanged before `Welcome` fixed forever and its protocol
//! only grows (`crates/terminal-host/SPEC.md`,
//! "Connections and version negotiation", "Change policy"); the agent
//! host's freezes this exchange, in version-1 encodings on a connection
//! that negotiated version 1, for every host version, and lets a later
//! version send new `Error` codes only in answer to a `Hello` that offers
//! it or on connections that negotiated it
//! (`crates/agent-host/CONTRACT.md`, R-6Z86Z). Offering version 1 is what
//! puts this client under those promises.
//!
//! So this client has its own codec for that exchange, fixed at version 1,
//! rather than wrapping [`super::client::HostConnection`]: that connection
//! decodes with the terminal host's data codec of this build's protocol
//! version, and a stop client tied to it would stop reaching hosts the day
//! that version moves on, or a later data codec stopped reading these frames
//! the same way. Connecting still follows the client's rules and outcome
//! classes ([`super::client`]: take-over, retries, gone, unavailable, the
//! peer process), which are about sockets and processes, not codecs; only
//! the greeting, its answer and the ceiling that answer is read under go
//! through this module.

use std::path::Path;

use terminal_host::protocol::{ErrorCode, RawFrame, split_frame};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::time::Instant;

use super::client::{
    Answer, ClientDeadlines, ClientError, ConnectError, Greeting, InputCounts, ShutdownOutcome,
    connect, io_failure,
};
use super::process::HostProcess;

/// The protocol version a [`LifecycleConnection`] offers and accepts.
///
/// Deliberately not the terminal client's protocol version: `Hello` with
/// version 1 then `Shutdown` is the one exchange every version of both hosts
/// answers alike, in version-1 encodings (see the module docs).
pub const LIFECYCLE_VERSION: u32 = 1;

// ---- The fixed codec -----------------------------------------------------------
//
// The kind numbers and encodings below are version 1's lifecycle frames,
// which both hosts share byte for byte. They are written out here rather
// than taken from a host crate's codec so that nothing a later protocol
// version does to that codec can change them; a test compares them with the
// terminal host's encoder.

const HELLO: u8 = 0x10;
const SHUTDOWN: u8 = 0x16;
const WELCOME: u8 = 0x80;
const BUSY: u8 = 0x81;
const ERROR: u8 = 0x8c;
const GOODBYE: u8 = 0x8d;

/// The longest `Error` message, in bytes, in version 1: the only version
/// whose answers this client reads.
const MAX_ERROR_MESSAGE: usize = 1024;

/// The longest lifecycle frame body: an `Error` with version 1's longest
/// message (kind, code, length, message). Anything longer is malformed, so a
/// peer that is not a host cannot make this client buffer much.
///
/// This is the ceiling the lifecycle client's connect reads its answer
/// under too ([`super::client::Greeting::max_answer`]), not the terminal
/// client's: the stop path reads only version 1's answers, so a terminal
/// host release that lets a later version send longer `Error`s must not
/// reach it.
pub(super) const MAX_ANSWER: usize = 1 + 2 + 4 + MAX_ERROR_MESSAGE;

/// The `Hello` frame: [`LIFECYCLE_VERSION`], with take-over (the client's
/// rule, [`super::client`], "Always take over").
pub(super) fn hello() -> Vec<u8> {
    let mut frame = vec![0, 0, 0, 6, HELLO];
    frame.extend_from_slice(&LIFECYCLE_VERSION.to_be_bytes());
    frame.push(1);
    frame
}

/// The `Shutdown` frame.
const SHUTDOWN_FRAME: [u8; 5] = [0, 0, 0, 1, SHUTDOWN];

/// `Hello` then `Shutdown`, written in one go, for a caller that ends a host
/// over a bare socket without reading the `Welcome` first (a spawn's cleanup
/// of a host that never reported, `super::spawn`). The same fixed version-1
/// frames as [`LifecycleConnection`] sends, so such a caller keeps reaching
/// every host version once the hosts' own protocol versions move on (module
/// docs).
pub(super) fn hello_then_shutdown() -> Vec<u8> {
    let mut request = hello();
    request.extend_from_slice(&SHUTDOWN_FRAME);
    request
}

/// Decode one host frame of the lifecycle exchange. Strict, as the hosts'
/// own decoders are: trailing bytes, an unknown error code or a message that
/// is not UTF-8 are malformed, and so is any kind but `Welcome`, `Busy`,
/// `Error` and `Goodbye`, since a lifecycle client asks for nothing else.
/// An `Error` code past 3 is malformed rather than a refusal: a host sends
/// a later version's codes only on connections that negotiated it, never on
/// this one (`crates/agent-host/CONTRACT.md`, R-6Z86Z).
pub(super) fn decode_answer(frame: RawFrame<'_>) -> Result<Answer, String> {
    let body = frame.body;
    let fixed = |len: usize| {
        if body.len() == len {
            Ok(())
        } else {
            Err(format!("a {}-byte body where {len} belong", body.len()))
        }
    };
    match frame.kind {
        WELCOME => {
            fixed(4)?;
            Ok(Answer::Welcome(u32::from_be_bytes(
                body.try_into().expect("four bytes"),
            )))
        }
        BUSY => fixed(0).map(|()| Answer::Busy),
        GOODBYE => fixed(0).map(|()| Answer::Goodbye),
        ERROR => {
            let (code, rest) = body
                .split_first_chunk::<2>()
                .ok_or("an Error body too short")?;
            let code = match u16::from_be_bytes(*code) {
                1 => ErrorCode::Malformed,
                2 => ErrorCode::NotAllowed,
                3 => ErrorCode::UnsupportedVersion,
                other => return Err(format!("unknown error code {other}")),
            };
            let (length, message) = rest
                .split_first_chunk::<4>()
                .ok_or("an Error body too short")?;
            let length = u32::from_be_bytes(*length) as usize;
            if length > MAX_ERROR_MESSAGE || length != message.len() {
                return Err("an Error message of the wrong length".into());
            }
            let message = String::from_utf8(message.to_vec())
                .map_err(|_| "an Error message that is not UTF-8".to_string())?;
            Ok(Answer::Error { code, message })
        }
        other => Err(format!("kind {other:#04x} in the lifecycle exchange")),
    }
}

// ---- The connection ------------------------------------------------------------

/// A connection that can only end the host it reached: `Hello` offering
/// [`LIFECYCLE_VERSION`], then `Shutdown`. It works on a terminal host and an
/// agent host alike, of any version (see the module docs).
///
/// Connecting follows [`super::client::HostConnection::connect_with`]'s
/// rules and outcome classes; a `Welcome` for any version other than
/// [`LIFECYCLE_VERSION`] is [`super::client::Unavailable::UnsupportedVersion`],
/// so a host that breaks the pinned exchange is left to the verified signal
/// rather than sent `Shutdown`.
#[derive(Debug)]
pub struct LifecycleConnection {
    stream: UnixStream,
    peer: Option<HostProcess>,
    deadlines: ClientDeadlines,
    /// Bytes that followed `Welcome` in the read that brought it, and
    /// whatever arrives after; nothing may, before `Goodbye`.
    inbound: Vec<u8>,
}

impl LifecycleConnection {
    /// Connect to the host at `socket`, taking over from any client it has,
    /// and return once it has said `Welcome` for [`LIFECYCLE_VERSION`].
    pub async fn connect_with(
        socket: &Path,
        deadlines: ClientDeadlines,
    ) -> Result<Self, ConnectError> {
        let welcomed = connect(socket, deadlines, Greeting::Lifecycle).await?;
        Ok(Self {
            stream: welcomed.stream,
            peer: welcomed.peer,
            deadlines,
            inbound: welcomed.inbound,
        })
    }

    /// The host process, as its connection's peer credentials and start
    /// identity named it at connect. `None` when the platform did not say
    /// or the process could not be read.
    pub fn peer(&self) -> Option<HostProcess> {
        self.peer
    }

    /// Send `Shutdown` and wait for `Goodbye`, within the shutdown deadline,
    /// with the same outcomes as [`super::client::HostConnection::shutdown`]:
    /// `Goodbye` is an outcome whose `goodbye` is true; the connection ending
    /// after the `Shutdown` was written whole, without `Goodbye`, is one
    /// whose `goodbye` is false (not a confirmation either way); ending before
    /// that is [`ClientError::Closed`], since the host cannot have read it;
    /// `Error` is [`ClientError::Host`]; anything else the host sends is
    /// [`ClientError::Malformed`]; and running out of time is
    /// [`ClientError::Timeout`]. Nothing was sent before it, so the outcome's
    /// input counts are all zero.
    pub async fn shutdown(mut self) -> Result<ShutdownOutcome, ClientError> {
        // One deadline for the whole call, set before anything waits.
        let deadline = Instant::now() + self.deadlines.shutdown;
        // Whatever followed `Welcome` before the `Shutdown`: an `Error` is
        // the host's to send at any time, anything else breaks the exchange.
        if let Some(answer) = self.next_answer()? {
            return Err(unexpected(answer, false));
        }
        match tokio::time::timeout_at(deadline, self.stream.write_all(&SHUTDOWN_FRAME)).await {
            Err(_) => return Err(ClientError::Timeout),
            Ok(Err(error)) => return Err(io_failure(&error)),
            Ok(Ok(())) => {}
        }
        let outcome = |goodbye| ShutdownOutcome {
            goodbye,
            input: InputCounts::default(),
        };
        loop {
            match self.next_answer()? {
                Some(Answer::Goodbye) => return Ok(outcome(true)),
                Some(answer) => return Err(unexpected(answer, true)),
                None => {}
            }
            self.inbound.reserve(MAX_ANSWER);
            match tokio::time::timeout_at(deadline, self.stream.read_buf(&mut self.inbound)).await {
                Err(_) => return Err(ClientError::Timeout),
                // The `Shutdown` went out whole before the end: the host may
                // have read it.
                Ok(Ok(0)) => return Ok(outcome(false)),
                Ok(Ok(_)) => {}
                Ok(Err(error)) => match io_failure(&error) {
                    ClientError::Closed => return Ok(outcome(false)),
                    other => return Err(other),
                },
            }
        }
    }

    /// Take the next whole frame off the receive buffer and decode it, if
    /// one is there.
    fn next_answer(&mut self) -> Result<Option<Answer>, ClientError> {
        let malformed = |why: String| ClientError::Malformed(why);
        let Some(frame) =
            split_frame(&self.inbound, MAX_ANSWER).map_err(|error| malformed(error.0.into()))?
        else {
            return Ok(None);
        };
        let consumed = frame.consumed;
        let answer = decode_answer(frame).map_err(malformed)?;
        self.inbound.drain(..consumed);
        Ok(Some(answer))
    }
}

/// The error an answer other than the awaited `Goodbye` means: the host's
/// own `Error`, or a broken exchange. `shut_down` says whether `Shutdown`
/// was sent, which is what makes a `Goodbye` legitimate.
fn unexpected(answer: Answer, shut_down: bool) -> ClientError {
    match answer {
        Answer::Error { code, message } => ClientError::Host { code, message },
        Answer::Goodbye if !shut_down => ClientError::Malformed("Goodbye without Shutdown".into()),
        Answer::Welcome(_) | Answer::Busy | Answer::Goodbye => {
            ClientError::Malformed("a connection answer after Welcome".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terminal_host::protocol::{ClientMessage, HostMessage, encode_client, encode_host};

    /// The fixed codec's frames are the terminal host's version-1 lifecycle
    /// frames, byte for byte, and its decoder reads the terminal host's
    /// answers as the same messages.
    ///
    /// Why: the lifecycle client writes these bytes out by hand so that no
    /// later protocol version can change them, which also means nothing
    /// keeps them right but this test. Both hosts share these frames
    /// (`crates/agent-host/CONTRACT.md`, R-6Z86Z; the agent host's own test
    /// compares its codec with the terminal host's), so matching the
    /// terminal host's encoder matches both. Spec: `hello()` equals the
    /// terminal host's `Hello` for version 1 with take-over, the `Shutdown`
    /// frame equals its `Shutdown`, and `hello_then_shutdown()` is those two
    /// in that order; its `Welcome` (versions 1 and a large
    /// one), `Busy`, `Goodbye` and `Error` (every code, an empty and a
    /// longest message) decode to the same values here, each split under
    /// the ceiling the lifecycle client's connect reads its answer with, so
    /// that ceiling covers every version-1 answer; and frames the exchange
    /// never carries (another kind, trailing bytes, an unknown code, a
    /// message longer than its field says) are refused.
    #[test]
    fn the_fixed_codec_is_the_hosts_lifecycle_exchange() {
        assert_eq!(
            hello(),
            encode_client(&ClientMessage::Hello {
                version: 1,
                take_over: true
            })
        );
        assert_eq!(
            SHUTDOWN_FRAME.to_vec(),
            encode_client(&ClientMessage::Shutdown)
        );
        let mut both = encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: true,
        });
        both.extend(encode_client(&ClientMessage::Shutdown));
        assert_eq!(hello_then_shutdown(), both);
        let ceiling = super::super::client::Greeting::Lifecycle.max_answer();
        assert_eq!(ceiling, MAX_ANSWER);
        let decode = |bytes: &[u8]| {
            let frame = split_frame(bytes, ceiling).unwrap().unwrap();
            assert_eq!(frame.consumed, bytes.len());
            decode_answer(frame)
        };
        for version in [1, u32::MAX] {
            assert_eq!(
                decode(&encode_host(&HostMessage::Welcome { version })),
                Ok(Answer::Welcome(version))
            );
        }
        assert_eq!(decode(&encode_host(&HostMessage::Busy)), Ok(Answer::Busy));
        assert_eq!(
            decode(&encode_host(&HostMessage::Goodbye)),
            Ok(Answer::Goodbye)
        );
        for code in [
            ErrorCode::Malformed,
            ErrorCode::NotAllowed,
            ErrorCode::UnsupportedVersion,
        ] {
            for message in [String::new(), "é".repeat(MAX_ERROR_MESSAGE / 2)] {
                assert_eq!(
                    decode(&encode_host(&HostMessage::Error {
                        code,
                        message: message.clone()
                    })),
                    Ok(Answer::Error { code, message })
                );
            }
        }
        // Another kind: an `InfoReply`'s kind with an empty body.
        assert!(decode(&[0, 0, 0, 1, 0x83]).is_err());
        // `Busy` with a trailing byte.
        assert!(decode(&[0, 0, 0, 2, BUSY, 0]).is_err());
        // An `Error` with code 4.
        assert!(decode(&[0, 0, 0, 7, ERROR, 0, 4, 0, 0, 0, 0]).is_err());
        // An `Error` whose message is one byte shorter than its length says.
        assert!(decode(&[0, 0, 0, 8, ERROR, 0, 1, 0, 0, 0, 2, b'x']).is_err());
    }
}
