//! A failed connection has two audiences. The ordinary error travels through
//! logs and session refusals. Only the local host view gets command output,
//! which can include text printed by SSH after a sign-in question (R-9AFPY).

use std::ffi::{OsStr, OsString};
use std::fmt::{self, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::process::ExitStatus;

use farhelm_proto::ui_channel::{ConnectionFailure, SignInOutcome};

use crate::manager::peer_text_capped;

/// A complete diagnostic can already contain quoted peer values or even a
/// command the user can paste. Keep its quotes and backslashes intact. Log
/// the result with Debug so the log still delimits the field.
pub(crate) fn display_line(text: &str) -> String {
    bounded_display(text, false)
}

/// Like `display_line`, keeping LF and CRLF as line breaks for the app.
pub(crate) fn display_lines(text: &str) -> String {
    bounded_display(text, true)
}

/// Use the same input budget as `peer_text`. Cutting before escaping bounds
/// the work too and never leaves half a Unicode escape on screen.
fn bounded_display(text: &str, multiline: bool) -> String {
    let end = text.floor_char_boundary(1024);
    let mut shown = escape(&text[..end], multiline);
    if end < text.len() {
        shown.push_str(" (truncated)");
    }
    shown
}

/// Podman keeps the tail of masked errors and counts escapes against its
/// own budget, so it needs the whole text before deciding where to cut.
pub(crate) fn escaped_lines(text: &str) -> String {
    escape(text, true)
}

/// In multiline output LF and CRLF are layout. A lone CR is still data.
/// `shown_chars` looks at the neighboring characters, so a warning emoji in a
/// build script's output stays an emoji instead of growing a `\u{fe0f}`
/// (R-07RYQ).
fn escape(text: &str, multiline: bool) -> String {
    let mut escaped = String::with_capacity(text.len());
    let mut chars = farhelm_proto::text::shown_chars(text).peekable();
    while let Some((ch, spelled_out)) = chars.next() {
        if multiline && ch == '\r' && chars.peek().is_some_and(|(next, _)| *next == '\n') {
            continue;
        }
        if (multiline && ch == '\n') || !spelled_out {
            escaped.push(ch);
        } else {
            escaped.extend(ch.escape_unicode());
        }
    }
    escaped
}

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
    /// Keep the interactive client's outcome with its evidence. The final
    /// socket check can have a different exit status and diagnosis.
    sign_in_outcome: Option<SignInOutcome>,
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
        // Keep the final lines. A wrapper's banner can precede the only
        // useful explanation, and the logging budget is independent.
        let mut output = String::new();
        if !stderr.is_empty() {
            let lines = stderr.strip_suffix(b"\n").unwrap_or(stderr);
            let mut tail = lines.rsplit(|b| *b == b'\n');
            let kept: Vec<_> = tail.by_ref().take(8).collect();
            if tail.next().is_some() {
                output.push_str("stderr [truncated]\n");
            }
            for line in kept.into_iter().rev() {
                output.push_str("stderr:");
                excerpt(&mut output, line.strip_suffix(b"\r").unwrap_or(line), 128);
                output.push('\n');
            }
        }
        if !stdout.is_empty() {
            output.push_str("stdout:");
            excerpt(&mut output, stdout, 1024);
            output.push('\n');
        }

        let mut failure = Self::reason(step, ssh_started, "");
        let detail = &mut failure.detail;
        detail.insert_str(0, &output);
        if let Some(status) = status {
            use std::os::unix::process::ExitStatusExt as _;
            append_exit(detail, status.code(), status.signal());
        }
        // Include the separator in the range so removing the invocation
        // from the sign-in card doesn't leave an empty line.
        let start = detail.len();
        detail.push_str("\nCommand:");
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
        failure
    }

    /// Some failures precede a spawn or have no process at all. Keep the
    /// stage without implying that SSH authenticated or reached Farhelm.
    pub(crate) fn reason(step: &str, ssh_started: bool, reason: &str) -> Self {
        let ssh = if ssh_started { "yes" } else { "no" };
        Self {
            public: step.to_owned(),
            detail: format!("{step} · SSH started: {ssh}"),
            inline: None,
            sign_in_outcome: None,
            invocations: Vec::new(),
        }
        .with_cause(reason)
    }

    /// Preserve the caller's existing, public explanation. It must be safe
    /// to log and return to an agent even if the command output isn't.
    pub(crate) fn with_message(mut self, public: String) -> Self {
        self.public = public;
        self
    }

    /// The caller supplies a bounded, escaped reason for Settings and the
    /// launcher. It may span lines but must omit the invocation. Like the
    /// full command detail, it stays out of Display and Debug.
    pub(crate) fn with_inline(mut self, reason: String) -> Self {
        self.inline = Some(reason);
        self
    }

    /// Only the GUI can include this text, even when the same observation
    /// decides whether to admit an agent launch (R-H3RQE).
    pub(crate) fn inline(&self) -> Option<&str> {
        self.inline.as_deref()
    }

    /// Put Farhelm's explanation before any command output. Even a
    /// wrapper that failed to start may have a useful OS error.
    pub(crate) fn with_cause(mut self, reason: &str) -> Self {
        if !reason.is_empty() {
            self.insert(0, &format!("{}\n", display_lines(reason)));
        }
        self
    }

    /// A container host's greeting is extra evidence. Keep it below
    /// SSH's error, even if the shell printed the greeting first. The
    /// caller has already masked, bounded and quoted the excerpt.
    pub(crate) fn with_host_output(mut self, quoted: &str) -> Self {
        // The last line before the invocation is always our step line.
        let step = self.detail[..self.step_end()]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        self.insert(step, &format!("Host output: {}\n", display_line(quoted)));
        self
    }

    /// Adding a cause or a late status moves every invocation after it.
    /// Track byte offsets as we write. Looking for "Command:" afterwards
    /// would also match text SSH printed.
    fn insert(&mut self, at: usize, text: &str) {
        self.detail.insert_str(at, text);
        for range in &mut self.invocations {
            if range.start >= at {
                range.start += text.len();
                range.end += text.len();
            }
        }
    }

    /// Complete each step before joining it to another. The invocation
    /// owns its leading newline, so its start is the end of the step line.
    fn step_end(&self) -> usize {
        self.invocations
            .last()
            .map_or(self.detail.len(), |r| r.start)
    }

    /// Some probes keep only the decoded outcome. Never synthesize a
    /// process exit from an absent code or a transport error.
    pub(crate) fn with_exit(mut self, code: Option<i32>, signal: Option<i32>) -> Self {
        let mut exit = String::new();
        append_exit(&mut exit, code, signal);
        self.insert(self.step_end(), &exit);
        self
    }

    /// A drainer may already have dropped lines before formatting. Name
    /// the stream because the diagnostic can include both.
    pub(crate) fn stderr_truncated(mut self) -> Self {
        self.insert(self.step_end(), " · stderr [truncated]");
        self
    }

    /// The two drains can both overflow on the same attempt.
    pub(crate) fn stdout_truncated(mut self) -> Self {
        self.insert(self.step_end(), " · stdout [truncated]");
        self
    }

    /// A sign-in can exit successfully but leave no usable master. Keep
    /// both commands so the check's exit isn't attributed to sign-in.
    pub(crate) fn and_then_command(mut self, next: Self) -> Self {
        self.detail.push('\n');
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
            sign_in_outcome: None,
            loss_incarnation: None,
        }
    }

    /// Only the local GUI gets the reason a sign-in is waiting for Retry.
    pub(crate) fn with_sign_in_outcome(mut self, outcome: Option<SignInOutcome>) -> Self {
        self.sign_in_outcome = outcome;
        self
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
            sign_in_outcome: self.sign_in_outcome,
            loss_incarnation: None,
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

    /// Quoting an assembled error again obscures SSH's words. Preserve the
    /// punctuation and escape even invisible selectors, except the one that
    /// belongs to an emoji the user sees (R-07RYQ). Only the multiline form
    /// can use line breaks, and both mark a cut inside a UTF-8 scalar.
    #[farhelm_testtrace::test]
    fn assembled_diagnostics_preserve_quotes_and_only_intended_breaks() {
        let raw = "\"file\\name\"\r\n\nx\r\u{fe00}\x1b";
        assert_eq!(
            display_line(raw),
            r#""file\name"\u{d}\u{a}\u{a}x\u{d}\u{fe00}\u{1b}"#
        );
        assert_eq!(
            display_lines(raw),
            "\"file\\name\"\n\nx\\u{d}\\u{fe00}\\u{1b}"
        );
        let warning = "\u{26a0}\u{fe0f} mirror unreachable";
        assert_eq!(display_line(warning), warning);
        assert_eq!(escaped_lines(warning), warning);
        let prefix = "x".repeat(1023);
        let long = format!("{prefix}é");
        for shown in [display_line(&long), display_lines(&long)] {
            assert_eq!(shown, format!("{prefix} (truncated)"));
        }
    }

    /// The master check can fail after a successful sign-in. Each step
    /// owns its status and only Hosts may show either invocation. A
    /// multibyte cause and a lookalike label from SSH exercise both offsets.
    #[farhelm_testtrace::test]
    fn two_commands_keep_their_status_and_only_hosts_gets_the_invocations() {
        use std::os::unix::process::ExitStatusExt as _;
        let ssh = OsStr::new("ssh");
        let args = [OsString::from("private.example")];
        let first = CommandFailure::new(
            "Sign-in",
            true,
            ssh,
            &args,
            Some(ExitStatus::from_raw(0)),
            b"Command: banner\r\n",
            &[],
        );
        let check = CommandFailure::new("Check", true, ssh, &args, None, b"denied\r\r\n", &[])
            .with_exit(Some(255), None)
            .stderr_truncated();
        let view = first
            .and_then_command(check)
            .with_cause("Échec \"ssh\"")
            .into_sign_in_view();
        let sign_in = "Échec \"ssh\"\nstderr: \"Command: banner\"\nSign-in · SSH started: yes · Exit status: 0";
        let check = "stderr: \"denied\\r\"\nCheck · SSH started: yes · Exit status: 255 · stderr [truncated]";
        let invocation = "Command: ssh private.example";
        assert_eq!(
            view.detail,
            format!("{sign_in}\n{invocation}\n{check}\n{invocation}")
        );
        assert_eq!(view.sign_in.unwrap(), format!("{sign_in}\n{check}"));
    }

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
