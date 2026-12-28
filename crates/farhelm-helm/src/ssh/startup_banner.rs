//! Separate the remote login shell's output from the command's stdout.
//!
//! A greeting needn't end in a newline. Guessing where it ends could
//! mistake the greeting itself for a reply to `uname -s`. Only the marker
//! for this invocation opens the command's byte stream.

use std::fmt;
use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, ready};
use tokio::io::{AsyncRead, ReadBuf};

const PREFIX: &str = "farhelm-stdout-start-v1";
const SKIP_LIMIT: usize = 64 * 1024;

/// Cut the raw excerpt here only after masking, before escaping for display.
pub(crate) const EXCERPT_LIMIT: usize = 128;

/// A per-command delimiter. The remote shell sees the nonce, so this
/// distinguishes incidental text only. It establishes no trust in the host.
#[derive(Clone, Debug)]
pub(crate) struct StdoutStartMarker(String);

impl StdoutStartMarker {
    /// Generate a fresh nonce even when retrying the very same command.
    pub(crate) fn new() -> Self {
        Self(format!("{PREFIX}:{}\n", uuid::Uuid::new_v4().simple()))
    }

    /// Split the literal so even an echo of the command won't match. The
    /// outer shell must go away after printing, especially for a long-lived
    /// stdio proxy whose exit status the helm needs to see.
    pub(crate) fn command_prefix(&self) -> String {
        let nonce = &self.0[PREFIX.len() + 1..self.0.len() - 1];
        format!("printf '%s:%s\\n' '{PREFIX}' '{nonce}' && exec ")
    }

    /// Include the newline. The payload may start with any byte.
    pub(crate) fn expected(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

/// Only fixed text may travel through an I/O error, which can end up in a
/// log or an agent's refusal. The app gets its excerpt separately (R-H3RQE).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum StartupBannerError {
    #[error(
        "The host printed too much text before Farhelm's command started. Make sure shell startup files print nothing for non-interactive SSH commands."
    )]
    Overflow,
    #[error(
        "The host printed text and the connection ended before Farhelm's command started. Make sure shell startup files print nothing and don't exit the shell or start another program for non-interactive SSH commands."
    )]
    Ended,
    #[error(
        "The host printed text but Farhelm's command hadn't started when the connection timed out. Make sure shell startup files finish without printing anything for non-interactive SSH commands."
    )]
    Timeout,
    #[error(
        "The host did not run Farhelm's command. Its SSH server may force a different command for this login."
    )]
    ForcedCommand,
    #[error(
        "The host printed text where Farhelm's reply was expected. If a shell startup file or a program it starts prints this text, silence it for non-interactive SSH commands."
    )]
    Unexpected,
}

/// A wrapper may print text and then start the proxy. The first NUL,
/// even in a fragmented read, ends the diagnostic for good. A frame's
/// big-endian length always starts with NUL (R-0V1J5, R-069ZK).
#[derive(Default, Clone)]
pub(crate) struct PreNulExcerpt {
    bytes: Vec<u8>,
    truncated: bool,
}

impl fmt::Debug for PreNulExcerpt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreNulExcerpt")
            .field("len", &self.bytes.len())
            .finish_non_exhaustive()
    }
}

impl PreNulExcerpt {
    /// One extra byte lets Hosts distinguish a full command detail from a cut one.
    pub(crate) const LIMIT: usize = 1024 + 1;

    /// True while another read can add to the excerpt. Never retain bytes
    /// after the first NUL, even if the caller keeps reading to count them.
    pub(crate) fn append(&mut self, bytes: &[u8]) -> bool {
        const _: () = assert!(farhelm_proto::MAX_FRAME_LEN < 1 << 24);
        if self.truncated {
            return false;
        }
        let prefix = bytes.split(|b| *b == 0).next().unwrap_or_default();
        let room = Self::LIMIT - self.bytes.len();
        self.bytes.extend(prefix.iter().take(room));
        self.truncated = prefix.len() < bytes.len() || prefix.len() > room;
        !self.truncated && self.bytes.len() < Self::LIMIT
    }

    /// Raw, untrusted bytes. The caller owns masking, the display limit and escaping.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Bytes omitted here, including a NUL. The caller may cut the text further.
    pub(crate) fn truncated(&self) -> bool {
        self.truncated
    }

    /// Judge only the retained bytes. A long read that happens to cross
    /// the cap must give the same diagnosis as several short ones.
    pub(crate) fn readable(&self) -> bool {
        readable(&self.bytes)
    }
}

/// Invalid UTF-8 doesn't count. Lossy decoding would give even a lone
/// invalid byte a printable replacement character.
fn readable(bytes: &[u8]) -> bool {
    bytes.utf8_chunks().any(|chunk| {
        chunk
            .valid()
            .chars()
            .any(|c| !c.is_control() && !c.is_whitespace())
    })
}

/// The reader owns the pipe. Diagnostics can still inspect a stalled scan
/// at the caller's deadline without taking ownership of the child (R-X35DS).
/// Unmarked routes and completed scans have no pending prefix. The mutex
/// protects only this reader's bytes, never a pipe read or a wait on SSH.
#[derive(Clone, Default)]
pub(crate) struct StartupState(Arc<Mutex<Option<PendingMarker>>>);

impl fmt::Debug for StartupState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StartupState")
            .field("matched", &self.matched())
            .finish_non_exhaustive()
    }
}

impl StartupState {
    /// True if the stream is ready to carry payload, including unmarked routes.
    pub(crate) fn matched(&self) -> bool {
        self.0.lock().expect("stdout marker").is_none()
    }

    /// Use only on failure, after checking the SSH exit. With no output the
    /// existing exit diagnosis stands. EOF can precede a timeout waiting for
    /// the exit or stderr, in which case we know the pipe ended.
    pub(crate) fn failure(&self, timed_out: bool) -> Option<StartupBannerError> {
        let guard = self.0.lock().expect("stdout marker");
        let pending = guard.as_ref()?;
        let banner = pending.banner();
        // We have the whole banner here. A greeting after a long run of
        // whitespace counts even if it won't fit in the displayed excerpt.
        if banner.len() > SKIP_LIMIT {
            Some(StartupBannerError::Overflow)
        } else if banner.is_empty() {
            None
        } else if !readable_before_nul(banner) {
            Some(StartupBannerError::ForcedCommand)
        } else if timed_out && !pending.eof {
            Some(StartupBannerError::Timeout)
        } else {
            Some(StartupBannerError::Ended)
        }
    }

    /// Overflow takes priority over readability in [`Self::failure`]. A probe
    /// that also observed SSH exit 255 needs both facts. The excerpt alone
    /// could end in leading whitespace before the first printable character.
    pub(crate) fn has_startup_text(&self) -> bool {
        self.0
            .lock()
            .expect("stdout marker")
            .as_ref()
            .is_some_and(|pending| readable_before_nul(pending.banner()))
    }

    /// A successfully skipped greeting never explains a later failure.
    pub(crate) fn excerpt(&self) -> PreNulExcerpt {
        self.0
            .lock()
            .expect("stdout marker")
            .as_ref()
            .map(PendingMarker::excerpt)
            .unwrap_or_default()
    }
}

/// Bytes after a framing NUL cannot establish that a shell printed a greeting.
fn readable_before_nul(banner: &[u8]) -> bool {
    readable(banner.split(|b| *b == 0).next().unwrap_or_default())
}

/// Keep at most the skip budget plus one marker. Never scan an old chunk
/// twice except for the possible marker straddling the read boundary.
struct PendingMarker {
    marker: StdoutStartMarker,
    bytes: Vec<u8>,
    eof: bool,
}

impl PendingMarker {
    /// At EOF or a deadline, an unfinished marker must neither count as
    /// output nor appear in an excerpt. It also gets its own space at the cap.
    fn banner(&self) -> &[u8] {
        let marker = self.marker.expected();
        let partial = (1..marker.len())
            .rev()
            .find(|&n| self.bytes.ends_with(&marker[..n]))
            .unwrap_or(0);
        &self.bytes[..self.bytes.len() - partial]
    }

    fn excerpt(&self) -> PreNulExcerpt {
        let mut excerpt = PreNulExcerpt::default();
        excerpt.append(self.banner());
        excerpt
    }

    /// On a match, return the number of bytes in this read through the
    /// delimiter. A read error makes captured commands abort immediately,
    /// so reserve that path for overflow and let early EOF settle normally.
    fn scan(&mut self, chunk: &[u8]) -> io::Result<Option<usize>> {
        let marker = self.marker.expected();
        let old = self.bytes.len();
        let room = SKIP_LIMIT + marker.len() - old;
        self.bytes
            .extend_from_slice(&chunk[..room.min(chunk.len())]);
        let start = old.saturating_sub(marker.len() - 1);
        if let Some(i) = self.bytes[start..]
            .windows(marker.len())
            .position(|w| w == marker)
        {
            return Ok(Some(start + i + marker.len() - old));
        }
        if self.bytes.len() > SKIP_LIMIT && self.banner().len() > SKIP_LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                StartupBannerError::Overflow,
            ));
        }
        self.eof = chunk.is_empty();
        Ok(None)
    }
}

/// Strip exactly one start marker and its bounded prefix. Once matched,
/// all further reads go straight to the underlying stream.
pub(crate) struct StartupStdoutReader<R> {
    inner: R,
    scanning: Option<StartupState>,
}

impl<R> StartupStdoutReader<R> {
    /// Pass the marker from the lowered command, or None for an unmarked pipe.
    pub(crate) fn new(inner: R, marker: Option<&StdoutStartMarker>) -> (Self, StartupState) {
        let pending = marker.map(|marker| PendingMarker {
            marker: marker.clone(),
            bytes: Vec::new(),
            eof: false,
        });
        let state = StartupState(Arc::new(Mutex::new(pending)));
        (
            Self {
                inner,
                scanning: marker.map(|_| state.clone()),
            },
            state,
        )
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for StartupStdoutReader<R> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let start = buf.filled().len();
        while let Some(state) = &this.scanning {
            if buf.remaining() == 0 {
                return Poll::Ready(Ok(()));
            }
            ready!(Pin::new(&mut this.inner).poll_read(cx, buf))?;
            let mut guard = state.0.lock().expect("stdout marker");
            let pending = guard.as_mut().expect("only this reader completes the scan");
            // Hide startup bytes even on error. The caller may already have
            // filled part of its buffer, which must survive unchanged.
            let end = buf.filled().len();
            buf.set_filled(start);
            if let Some(skip) = pending.scan(&buf.initialized()[start..end])? {
                *guard = None;
                drop(guard);
                this.scanning = None;
                buf.initialized_mut().copy_within(start + skip..end, start);
                buf.set_filled(end - skip);
                if buf.filled().len() > start {
                    return Poll::Ready(Ok(()));
                }
            } else if end == start {
                return Poll::Ready(Ok(()));
            }
        }
        Pin::new(&mut this.inner).poll_read(cx, buf)
    }
}

/// Only a single OS name is evidence of an unsupported host. In particular,
/// an unterminated greeting can run straight into the real answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnameOs {
    Linux,
    Darwin,
    Other,
    Empty,
    Unexpected,
}

/// Accept the exact supported names with or without one trailing newline.
/// Preserve a silent command as a separate failure with no claim about noise.
pub(crate) fn classify_uname_os(bytes: &[u8]) -> UnameOs {
    match bytes {
        b"Linux" | b"Linux\n" => UnameOs::Linux,
        b"Darwin" | b"Darwin\n" => UnameOs::Darwin,
        b"" => UnameOs::Empty,
        _ => match std::str::from_utf8(bytes.strip_suffix(b"\n").unwrap_or(bytes)) {
            Ok(token) if other_uname_token(token, ["Linux", "Darwin"]) => UnameOs::Other,
            _ => UnameOs::Unexpected,
        },
    }
}

/// An unknown OS or architecture must be one unambiguous name. Even a
/// single token can be a greeting joined to the expected answer.
pub(crate) fn other_uname_token(token: &str, supported: [&str; 2]) -> bool {
    !token.is_empty()
        && !supported.iter().any(|name| token.contains(*name))
        && !token.chars().any(|c| c.is_control() || c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    /// If the prefix itself contains the delimiter an echoed command can
    /// impersonate the marker. Check both the shell spelling and the bytes
    /// the shell actually emits, including the payload's exit status.
    #[farhelm_testtrace::test]
    fn only_running_the_command_prints_its_marker() {
        let marker = StdoutStartMarker::new();
        let prefix = marker.command_prefix();
        let line = std::str::from_utf8(marker.expected()).unwrap();
        assert!(!prefix.contains(line.trim_end()));
        let output = std::process::Command::new("sh")
            .args(["-c", &format!("{prefix}'sh' '-c' 'printf reply; exit 75'")])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(75));
        assert_eq!(output.stdout, [marker.expected(), b"reply"].concat());
    }

    /// Reading into a single byte forces a boundary at every possible
    /// marker split. The wide read puts the whole payload in the same chunk.
    /// Both must preserve even binary data and a second copy of the marker.
    #[farhelm_testtrace::test]
    async fn only_the_first_complete_marker_starts_the_payload() {
        let marker = StdoutStartMarker::new();
        let echo = marker.command_prefix();
        let other = StdoutStartMarker::new();
        let payload = [b"\0\xff\x01binary".as_slice(), marker.expected()].concat();
        for banner in [
            &b""[..],
            b"\x1b[1mhello\xff\0no newline",
            echo.as_bytes(),
            other.expected(),
            &marker.expected()[..marker.expected().len() - 1],
        ] {
            let stream = [banner, marker.expected(), &payload].concat();
            for size in [1, stream.len()] {
                let (mut reader, state) =
                    StartupStdoutReader::new(stream.as_slice(), Some(&marker));
                let mut buf = vec![0; size];
                let mut seen = Vec::new();
                loop {
                    let n = reader.read(&mut buf).await.unwrap();
                    if n == 0 {
                        break;
                    }
                    seen.extend_from_slice(&buf[..n]);
                }
                assert_eq!(seen, payload);
                assert!(state.matched());
                assert!(state.excerpt().bytes().is_empty());
                assert_eq!(state.failure(false), None);
            }
        }
    }

    /// A local route has no outer login shell. Its first byte must reach the
    /// caller even if the command prints something resembling the delimiter.
    #[farhelm_testtrace::test]
    async fn an_unmarked_pipe_passes_every_byte() {
        let marker = StdoutStartMarker::new();
        let (mut reader, state) = StartupStdoutReader::new(marker.expected(), None);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await.unwrap();
        assert_eq!(bytes, marker.expected());
        assert!(state.matched());
        assert_eq!(state.failure(true), None);
    }

    /// The marker and payload have their own budgets. One byte too much
    /// before the marker must fail the drain even if the marker follows.
    #[farhelm_testtrace::test]
    async fn the_skip_budget_counts_only_the_banner() {
        let marker = StdoutStartMarker::new();
        let banner = vec![b'x'; 64 * 1024];
        for extra in [&b""[..], b"x"] {
            let stream = [banner.as_slice(), extra, marker.expected(), b"reply"].concat();
            let (mut reader, state) = StartupStdoutReader::new(stream.as_slice(), Some(&marker));
            let mut reply = Vec::new();
            let result = reader.read_to_end(&mut reply).await;
            if extra.is_empty() {
                assert_eq!(result.unwrap(), 5);
                assert_eq!(reply, b"reply");
                assert!(state.matched());
            } else {
                let err = result.unwrap_err();
                assert_eq!(err.kind(), io::ErrorKind::InvalidData);
                assert!(!err.to_string().contains("xxx"));
                assert!(reply.is_empty());
                assert_eq!(state.failure(false), Some(StartupBannerError::Overflow));
                assert!(state.excerpt().truncated());
            }
        }
    }

    /// Closing stdout before the marker lets the caller collect the actual
    /// exit and stderr. A torn marker alone cannot change that diagnosis.
    #[farhelm_testtrace::test]
    async fn early_eof_hides_a_partial_marker_and_keeps_the_exit_path() {
        let marker = StdoutStartMarker::new();
        for banner in [&b""[..], b"hello"] {
            for n in 0..marker.expected().len() {
                let stream = [banner, &marker.expected()[..n]].concat();
                let (mut reader, state) =
                    StartupStdoutReader::new(stream.as_slice(), Some(&marker));
                assert_eq!(reader.read(&mut [0; 64]).await.unwrap(), 0);
                assert!(!state.matched());
                assert_eq!(state.excerpt().bytes(), banner);
                let expected = (!banner.is_empty()).then_some(StartupBannerError::Ended);
                assert_eq!(state.failure(false), expected);
                assert_eq!(state.failure(true), expected);
            }
        }
    }

    /// A stalled shell may never close the pipe. Poll once with known input
    /// and leave the writer open so the deadline observes exactly that state.
    #[farhelm_testtrace::test]
    async fn a_pending_read_shares_only_confirmed_banner_bytes() {
        let marker = StdoutStartMarker::new();
        let (mut writer, pipe) = tokio::io::duplex(128);
        let (mut reader, state) = StartupStdoutReader::new(pipe, Some(&marker));
        writer.write_all(b"private greetingfarhelm-").await.unwrap();
        let mut storage = [0; 128];
        let mut buf = ReadBuf::new(&mut storage);
        buf.put_slice(b"prior");
        let mut cx = Context::from_waker(std::task::Waker::noop());
        assert!(
            Pin::new(&mut reader)
                .poll_read(&mut cx, &mut buf)
                .is_pending()
        );
        assert_eq!(buf.filled(), b"prior");
        assert_eq!(state.failure(true), Some(StartupBannerError::Timeout));
        assert_eq!(state.excerpt().bytes(), b"private greeting");
        let debug = format!("{state:?} {:?}", state.excerpt());
        assert!(!debug.contains("private"));
        assert!(!debug.contains(&format!("{:?}", b"private greeting")));
        writer
            .write_all(&marker.expected()[b"farhelm-".len()..])
            .await
            .unwrap();
        writer.write_all(b"reply").await.unwrap();
        assert!(matches!(
            Pin::new(&mut reader).poll_read(&mut cx, &mut buf),
            Poll::Ready(Ok(()))
        ));
        assert_eq!(buf.filled(), b"priorreply");
        assert!(state.matched());
    }

    /// An SSH server can force another command that writes binary frames.
    /// Never quote the frames or suggest silencing startup files for them.
    #[farhelm_testtrace::test]
    async fn binary_data_without_a_marker_is_not_a_readable_banner() {
        let marker = StdoutStartMarker::new();
        for bytes in [&b"\0secret"[..], b"\x01\xff \t\0secret"] {
            let (mut reader, state) = StartupStdoutReader::new(bytes, Some(&marker));
            assert_eq!(reader.read(&mut [0; 32]).await.unwrap(), 0);
            let failure = state.failure(false).unwrap();
            assert_eq!(failure, StartupBannerError::ForcedCommand);
            assert!(!failure.to_string().contains("startup"));
            assert!(state.excerpt().truncated());
            assert!(!state.excerpt().readable());
        }
    }

    /// A multi-byte greeting counts even across reads. Invalid bytes and
    /// whitespace alone cannot turn a framing error into a text diagnosis.
    #[farhelm_testtrace::test]
    fn readability_requires_a_printable_character_before_nul() {
        let mut excerpt = PreNulExcerpt::default();
        assert!(excerpt.append(b"\x01 \xff\n\xc3"));
        assert!(!excerpt.readable());
        assert!(!excerpt.append(b"\xa9\0"));
        assert!(excerpt.readable());
        assert!(excerpt.truncated());
        assert_eq!(excerpt.bytes(), b"\x01 \xff\n\xc3\xa9");
    }

    /// One large read can see a greeting past the excerpt cap that a
    /// reader stopping at the cap never sees. Only the scan of the full
    /// startup banner may use that evidence.
    #[farhelm_testtrace::test]
    async fn readability_is_independent_of_read_boundaries() {
        let mut stream = vec![b' '; 2000];
        stream.extend_from_slice(b"hello");
        for size in [1, PreNulExcerpt::LIMIT, 2000, stream.len()] {
            let mut excerpt = PreNulExcerpt::default();
            for chunk in stream.chunks(size) {
                excerpt.append(chunk);
            }
            assert!(!excerpt.readable(), "read size {size}");
            assert!(excerpt.truncated());
        }
        let marker = StdoutStartMarker::new();
        let (mut reader, state) = StartupStdoutReader::new(stream.as_slice(), Some(&marker));
        assert_eq!(reader.read(&mut [0; 128]).await.unwrap(), 0);
        assert_eq!(state.failure(false), Some(StartupBannerError::Ended));
    }

    /// Text after the marker may come from the command itself. Only the
    /// pre-command failures give unconditional startup-file advice.
    #[farhelm_testtrace::test]
    fn startup_advice_depends_on_the_observed_boundary() {
        use StartupBannerError::*;
        for (failure, evidence) in [
            (Overflow, "too much"),
            (Ended, "ended"),
            (Timeout, "timed out"),
            (Unexpected, "where Farhelm's reply was expected"),
        ] {
            let reason = failure.to_string();
            assert!(reason.contains(evidence), "{reason}");
            assert!(reason.contains("non-interactive SSH commands"), "{reason}");
        }
        assert!(Unexpected.to_string().contains("If a shell startup file"));
        assert!(ForcedCommand.to_string().contains("did not run"));
    }

    /// A greeting stuck to either supported name is still noise. Keep a
    /// real unsupported OS and a silent host distinct from noisy output.
    #[farhelm_testtrace::test]
    fn only_a_single_unambiguous_uname_token_identifies_the_os() {
        use UnameOs::*;
        for (answer, os) in [
            (&b""[..], Empty),
            (b"Linux", Linux),
            (b"Linux\n", Linux),
            (b"Darwin", Darwin),
            (b"Darwin\n", Darwin),
            (b"FreeBSD\n", Other),
            (b"SunOS", Other),
            (b"helloLinux\n", Unexpected),
            (b"Darwinbye", Unexpected),
            (b"hello\nLinux\n", Unexpected),
            (b"Free BSD\n", Unexpected),
            (b"FreeBSD\n\n", Unexpected),
            (b"\n", Unexpected),
            (b"\0", Unexpected),
            (b"\xff", Unexpected),
        ] {
            assert_eq!(classify_uname_os(answer), os, "{answer:?}");
        }
    }
}
