//! A failed connection has two audiences. The ordinary error travels through
//! logs and session refusals. Only the local host view gets command output,
//! which can include text printed by SSH after a sign-in question (R-9AFPY).

use std::ffi::{OsStr, OsString};
use std::fmt::{self, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::process::ExitStatus;

use farhelm_proto::ui_channel::ConnectionFailure;

use crate::manager::{peer_text, peer_text_capped};

/// Keep the evidence attached through anyhow contexts without making it a
/// source in the printable error chain. Even alternate Debug walks that chain.
#[derive(Clone, PartialEq, Eq, thiserror::Error)]
#[error("{public}")]
pub(crate) struct CommandFailure {
    public: String,
    detail: String,
    /// Settings and the launcher can show a failed prerequisite without
    /// exposing the full invocation behind the host alias (R-SD8RV).
    inline: Option<String>,
    /// Byte ranges inserted by the formatter. A sign-in can have two
    /// commands, and arbitrary peer text can look like either one.
    invocations: Vec<std::ops::Range<usize>>,
}

impl fmt::Debug for CommandFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandFailure")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

impl CommandFailure {
    /// The caller knows which arguments are safe and which bytes are error
    /// text. Never pass a command's environment, protocol frames, configuration
    /// or structured status here. An exit code belongs to this step alone.
    pub(crate) fn new(
        step: &str,
        ssh_started: bool,
        executable: &OsStr,
        args: &[OsString],
        status: Option<ExitStatus>,
        stderr: &[u8],
        stdout: &[u8],
    ) -> Self {
        let mut failure = Self::reason(step, ssh_started, "");
        let detail = &mut failure.detail;
        let start = detail.len();
        detail.push_str(" · Command:");
        // The remote invocation can include an entire shell script. Bound
        // it separately so it can't crowd out the error that explains it.
        let mut remaining = 4096;
        for word in std::iter::once(executable).chain(args.iter().map(OsString::as_os_str)) {
            if remaining == 0 {
                detail.push_str(" [truncated]");
                break;
            }
            let bytes = word.as_bytes();
            let n = remaining.min(bytes.len());
            let value = String::from_utf8_lossy(&bytes[..n]);
            detail.push(' ');
            if !value.is_empty()
                && value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_./=:".contains(&b))
            {
                detail.push_str(&value);
            } else {
                let _ = write!(detail, "{value:?}");
            }
            if n < bytes.len() {
                detail.push_str(" [truncated]");
                break;
            }
            remaining = remaining.saturating_sub(n + 1);
        }
        failure.invocations.push(start..detail.len());
        if let Some(status) = status {
            use std::os::unix::process::ExitStatusExt as _;
            append_exit(detail, status.code(), status.signal());
        }
        // Keep the final lines. A wrapper's banner can precede the only
        // useful explanation, and the logging budget is independent.
        if !stderr.is_empty() {
            let lines = stderr.strip_suffix(b"\n").unwrap_or(stderr);
            let mut tail = lines.rsplit(|b| *b == b'\n');
            let kept: Vec<_> = tail.by_ref().take(8).collect();
            detail.push_str(" · stderr:");
            if tail.next().is_some() {
                detail.push_str(" [truncated]");
            }
            for line in kept.into_iter().rev() {
                excerpt(detail, line, 128);
            }
        }
        if !stdout.is_empty() {
            detail.push_str(" · stdout:");
            excerpt(detail, stdout, 1024);
        }
        failure
    }

    /// Some failures precede a spawn or have no process at all. Keep the
    /// stage without implying that SSH authenticated or reached Farhelm.
    pub(crate) fn reason(step: &str, ssh_started: bool, reason: &str) -> Self {
        let ssh = if ssh_started { "yes" } else { "no" };
        let mut detail = format!("{step} · SSH started: {ssh}");
        if !reason.is_empty() {
            let _ = write!(detail, " · {}", peer_text(reason));
        }
        Self {
            public: step.to_owned(),
            detail,
            inline: None,
            invocations: Vec::new(),
        }
    }

    /// Preserve the caller's existing, public explanation. It must be safe
    /// to log and return to an agent even if the command output isn't.
    pub(crate) fn with_message(mut self, public: String) -> Self {
        self.public = public;
        self
    }

    /// Attach a bounded, single-line diagnostic for the local GUI. Like
    /// the full command detail, it stays out of Display and Debug.
    pub(crate) fn with_inline(mut self, reason: String) -> Self {
        self.inline = Some(reason);
        self
    }

    /// Only the GUI can include this text, even when the same observation
    /// decides whether to admit an agent launch (R-H3RQE).
    pub(crate) fn inline(&self) -> Option<&str> {
        self.inline.as_deref()
    }

    /// A wrapper can time out or fail to spawn before it prints anything.
    pub(crate) fn with_cause(mut self, reason: &str) -> Self {
        let _ = write!(self.detail, " · {}", peer_text(reason));
        self
    }

    /// Some probes keep only the decoded outcome. Never synthesize a
    /// process exit from an absent code or a transport error.
    pub(crate) fn with_exit(mut self, code: Option<i32>, signal: Option<i32>) -> Self {
        append_exit(&mut self.detail, code, signal);
        self
    }

    /// A drainer may already have dropped lines before formatting. Name
    /// the stream because stdout can follow it in the same diagnostic.
    pub(crate) fn stderr_truncated(mut self) -> Self {
        self.detail.push_str(" · stderr [truncated]");
        self
    }

    /// The two drains can both overflow on the same attempt.
    pub(crate) fn stdout_truncated(mut self) -> Self {
        self.detail.push_str(" · stdout [truncated]");
        self
    }

    /// A sign-in can exit successfully but leave no usable master. Keep
    /// both commands so the check's exit isn't attributed to sign-in.
    pub(crate) fn and_then_command(mut self, next: Self) -> Self {
        self.detail.push_str(" · ");
        let offset = self.detail.len();
        self.invocations.extend(
            next.invocations
                .into_iter()
                .map(|r| r.start + offset..r.end + offset),
        );
        self.detail.push_str(&next.detail);
        self
    }

    /// Private even after escaping. Only the local GUI can disclose it.
    pub(crate) fn detail(&self) -> &str {
        &self.detail
    }

    /// Drop the public reason here. The host state already carries the
    /// diagnosis and remedy independently of this evidence.
    pub(crate) fn into_view(self) -> ConnectionFailure {
        ConnectionFailure {
            detail: self.detail,
            sign_in: None,
        }
    }

    /// Outside Hosts the invocation would disclose the destination behind
    /// an alias (R-SD8RV). Keep SSH's own words and the observed status.
    pub(crate) fn into_sign_in_view(self) -> ConnectionFailure {
        let mut card = self.detail.clone();
        for range in self.invocations.into_iter().rev() {
            card.replace_range(range, "");
        }
        ConnectionFailure {
            detail: self.detail,
            sign_in: Some(card),
        }
    }
}

/// A signal is independent evidence, not a shell's conventional 128 + n.
fn append_exit(detail: &mut String, code: Option<i32>, signal: Option<i32>) {
    if let Some(code) = code {
        let _ = write!(detail, " · Exit status: {code}");
    } else if let Some(signal) = signal {
        let _ = write!(detail, " · Signal: {signal}");
    }
}

/// Apply the byte limit before decoding so a split UTF-8 sequence can't
/// consume bytes beyond the excerpt. Keep the same escaping as peer errors.
fn excerpt(detail: &mut String, bytes: &[u8], limit: usize) {
    let value = String::from_utf8_lossy(&bytes[..bytes.len().min(limit)]);
    let _ = write!(detail, " {}", peer_text_capped(&value, value.len()));
    if bytes.len() > limit {
        detail.push_str(" [truncated]");
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The GPUI test consumes this same fixture. Running the command here
    /// catches a regression where a successful exit hides the wrapper's
    /// error behind a JSON decoder complaint, without linking GUI and helm.
    pub(crate) fn assert_fixture(view: &ConnectionFailure) {
        let mut view = view.clone();
        // The only unstable field is the fake executable's unique directory.
        let start = view.detail.find("Command: ").unwrap() + "Command: ".len();
        let end = view.detail.find("/tailscale status --json").unwrap() + 1;
        view.detail.replace_range(start..end, "");
        assert_eq!(
            serde_json::to_string_pretty(&view).unwrap(),
            include_str!("connection_failure.json").trim()
        );
    }

    /// A remote can echo an answer after a prompt. Even an anyhow chain
    /// printed with alternate Debug must omit the GUI-only excerpt.
    #[farhelm_testtrace::test]
    fn error_chains_never_format_the_private_tail() {
        let mut bytes = vec![b'x'; 129];
        bytes.extend_from_slice(b"\nechoed\x1b[2J");
        let failure =
            CommandFailure::new("Sign-in", true, OsStr::new("ssh"), &[], None, &bytes, &[])
                .with_message("Sign-in did not finish".into());
        assert!(failure.detail().contains(&"x".repeat(128)));
        assert!(!failure.detail().contains(&"x".repeat(129)));
        assert!(failure.detail().contains("[truncated]"));
        assert!(failure.detail().contains("echoed"));
        assert!(!failure.detail().contains('\x1b'));
        let error = anyhow::Error::new(failure).context("connecting");
        for text in [
            format!("{error:#}"),
            format!("{error:?}"),
            format!("{error:#?}"),
        ] {
            assert!(!text.contains("echoed"));
            assert!(text.contains("Sign-in did not finish"));
        }
    }
}
