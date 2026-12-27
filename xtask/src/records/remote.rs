//! What to say when the records remote fails: the server's own answer, every attempt, and what to do about it.
//!
//! The readers are unattended agents and the maintainer they call. Git's words alone (`RPC failed; HTTP 500 ... the
//! remote end hung up unexpectedly`) leave both guessing: they drop the server's explanation and the request id
//! Cloudflare support asks for, and look the same for an outage, an overloaded repository and a request that can never
//! succeed. Twice on 2026-12-27 such a message stopped the agents, for two different reasons, and telling them apart
//! took someone reproducing the requests by hand.
//!
//! Two parts: [`TraceFilter`] picks the server's answer out of git's curl trace, and [`failure`] builds the message
//! from the attempts a [`super::retry::Retries`] collected. The likely cause it names is a guess from the pattern of
//! the attempts and is worded as one. The facts it rests on are printed next to it.

use std::fmt::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::Failure;
use super::retry;

/// How much of a server's response text a message shows. Error texts seen so far are a few words; the limit keeps a
/// proxy's HTML page from filling an agent's log.
const MAX_SHOWN: usize = 600;
/// How much of it is collected. More than is shown, so that secrets are replaced before the cut (`error::redact`).
const MAX_BODY: usize = 8000;
/// A server error faster than this was not a server struggling under load: the slow failures seen took 7 seconds and
/// more, the ones that could never succeed under one.
const QUICK: Duration = Duration::from_secs(3);

/// An HTTP response with an error status, as far as git's trace showed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpError {
    pub status: u16,
    /// The status line's text, empty over HTTP/2.
    reason: String,
    /// Cloudflare's id for the request (`cf-ray`), which its support can look up.
    request_id: Option<String>,
    /// The start of the response text, empty when the server sent none, compressed it, or the trace left it out.
    body: String,
    compressed: bool,
}

impl HttpError {
    /// With everything the server wrote passed through `hide`, and the text cut to what a message shows.
    pub fn redacted(self, hide: impl Fn(&str) -> String) -> Self {
        Self {
            reason: hide(&self.reason),
            body: hide(&self.body).chars().take(MAX_SHOWN).collect(),
            ..self
        }
    }

    /// `HTTP 500 Internal Server Error, saying "..."`, without the request id.
    fn summary(&self) -> String {
        let mut text = format!("HTTP {} {}", self.status, self.reason);
        text.truncate(text.trim_end().len());
        // Git prints unprintable bytes, the final newline among them, as dots.
        let body = self.body.trim().trim_end_matches('.');
        if !body.is_empty() && body != self.reason {
            let _ = write!(text, ", saying \"{body}\"");
        }
        text
    }

    fn request(&self) -> String {
        self.request_id
            .as_ref()
            .map(|id| format!(" (Cloudflare request {id})"))
            .unwrap_or_default()
    }
}

/// Splits the stderr of a git run with `GIT_TRACE_CURL=1` into git's own messages and the last HTTP response.
///
/// It works line by line and keeps next to nothing, because the trace also spells out everything transferred. Lines
/// about what was sent are dropped, so the request's headers, the token's among them, cannot reach a message.
#[derive(Default)]
pub struct TraceFilter {
    messages: Vec<u8>,
    last: Option<HttpError>,
}

impl TraceFilter {
    /// Takes one line of stderr, with its newline if it had one.
    pub fn line(&mut self, line: &[u8]) {
        let text = String::from_utf8_lossy(line);
        let Some(event) = trace_event(&text) else {
            self.messages.extend_from_slice(line);
            return;
        };
        if let Some(header) = event.strip_prefix("<= Recv header: ") {
            self.header(header.trim_end());
        } else if let Some(data) = event.strip_prefix("<= Recv data: ")
            && let Some(last) = &mut self.last
            && !last.compressed
        {
            let room = MAX_BODY.saturating_sub(last.body.chars().count());
            last.body
                .extend(data.trim_end_matches(['\r', '\n']).chars().take(room));
        }
    }

    fn header(&mut self, header: &str) {
        if let Some(rest) = header.strip_prefix("HTTP/") {
            // A status line starts a new response, whatever came before it (a redirect, `100 Continue`).
            let mut words = rest.splitn(3, ' ').skip(1);
            self.last = words
                .next()
                .and_then(|s| s.parse().ok())
                .map(|status| HttpError {
                    status,
                    reason: words.next().unwrap_or_default().trim().to_string(),
                    request_id: None,
                    body: String::new(),
                    compressed: false,
                });
        } else if let Some((name, value)) = header.split_once(':')
            && let Some(last) = &mut self.last
        {
            if name.eq_ignore_ascii_case("cf-ray") {
                last.request_id = Some(value.trim().to_string());
            }
            last.compressed |= name.eq_ignore_ascii_case("content-encoding");
        }
    }

    /// Git's own stderr, and the last response if it was an error. A run whose last response was fine failed for
    /// another reason, so an earlier error is not reported as the cause.
    pub fn finish(self) -> (Vec<u8>, Option<HttpError>) {
        (self.messages, self.last.filter(|r| r.status >= 400))
    }
}

/// The event in a trace line (`14:19:39.810199 http.c:804              <= Recv header: ...`), or `None` for a line that is
/// not one.
///
/// Any `<file>:<line>` counts, because builds differ in how they spell the path (`../http.c`), and a trace line taken for
/// a message would put request headers into the error.
fn trace_event(line: &str) -> Option<&str> {
    let (time, rest) = line.split_once(' ')?;
    let shaped = time.len() == 15
        && time.bytes().enumerate().all(|(i, b)| match i {
            2 | 5 => b == b':',
            8 => b == b'.',
            _ => b.is_ascii_digit(),
        });
    let (place, event) = rest.trim_start().split_once(' ').unwrap_or((rest, ""));
    let (_, number) = place.trim_end().rsplit_once(':')?;
    let numbered = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    (shaped && numbered).then_some(event.trim_start())
}

/// What an attempt was doing when it failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Asking for the branches and their commits: small, quick, and needs a working address and token.
    List,
    /// A fetch right after a `List` that worked.
    Fetch,
    /// A push, whose clone was brought up to date just before.
    Push,
    /// A fetch with nothing before it, so a failure says nothing about what else works.
    ListAndFetch,
}

/// One failed exchange with the remote.
#[derive(Debug, Clone)]
pub struct Attempt {
    pub step: Step,
    pub started: SystemTime,
    pub took: Duration,
    pub http: Option<HttpError>,
    /// Git's stderr without the trace.
    pub stderr: String,
}

impl Attempt {
    /// The HTTP status, from the trace or else from git's message.
    fn status(&self) -> Option<u16> {
        self.http
            .as_ref()
            .map(|h| h.status)
            .or_else(|| retry::http_status(&self.stderr))
    }

    pub fn is_transient(&self) -> bool {
        match self.status() {
            Some(status) => retry::is_transient_status(status),
            None => retry::is_transient(&self.stderr),
        }
    }

    /// Whether the same exchange may work some minutes later: a transient failure, or a transfer that git gave up on
    /// after it stood still for five minutes. The latter is not retried at once (`retry::is_transient`).
    ///
    /// Also what makes a failed push unclear: in all of these the server may have taken it.
    pub fn may_pass(&self) -> bool {
        self.is_transient() || self.stalled()
    }

    fn stalled(&self) -> bool {
        self.stderr.contains("Operation too slow")
    }

    /// The failure in a few words: the server's answer, or the first line of git's. For a refused push that is the line
    /// about the ref (`! ...`), which has the reason.
    fn summary(&self) -> String {
        match (&self.http, self.status()) {
            (Some(http), _) => http.summary(),
            (None, Some(status)) => format!("HTTP {status}"),
            (None, None) => self
                .stderr
                .lines()
                .find(|l| l.starts_with('!'))
                .or_else(|| self.stderr.lines().find(|l| !l.trim().is_empty()))
                .unwrap_or("git gave no reason")
                .trim()
                .to_string(),
        }
    }
}

/// The failure to report after `attempts` (at least one), the last of which ended the operation.
///
/// `doing` says what failed in the tool's terms. `token_expires` is when the token in use runs out, in Unix seconds,
/// when it says so.
///
/// The first line stands on its own, for a caller that quotes only that. The details follow, one per line.
pub fn failure(doing: &str, attempts: &[Attempt], token_expires: Option<u64>) -> Failure {
    let last = attempts.last().expect("a failed operation has an attempt");
    let request = last
        .http
        .as_ref()
        .map(HttpError::request)
        .unwrap_or_default();
    let mut text = format!("{doing} failed: {}{request}", last.summary());
    if attempts.len() > 1 {
        let span = last
            .started
            .duration_since(attempts[0].started)
            .unwrap_or_default()
            + last.took;
        let _ = write!(
            text,
            " (after {} attempts in {} s)",
            attempts.len(),
            span.as_secs()
        );
    }
    text.push_str(&history(attempts));
    if matches!(last.step, Step::Fetch | Step::Push) {
        text.push_str(
            "\n  what works: listing the branches just before this succeeded, so the network, the remote's address and \
             the token are good for reading",
        );
    }
    let _ = write!(text, "\n  {}", advice(attempts, last, token_expires));
    let _ = write!(
        text,
        "\n  git said: {}",
        last.stderr.trim().replace('\n', "\n    ")
    );
    Failure::failed(text).temporary(last.may_pass())
}

/// One line per attempt, under a heading, each starting on a new line.
pub fn history(attempts: &[Attempt]) -> String {
    let mut text = "\n  attempts (UTC):".to_string();
    for attempt in attempts {
        let step = match attempt.step {
            Step::List => "list branches",
            Step::Fetch | Step::ListAndFetch => "fetch",
            Step::Push => "push",
        };
        let request = attempt
            .http
            .as_ref()
            .map(HttpError::request)
            .unwrap_or_default();
        let _ = write!(
            text,
            "\n    {} {step}: {} after {:.1} s{request}",
            clock(attempt.started),
            attempt.summary(),
            attempt.took.as_secs_f64(),
        );
    }
    text
}

/// The likely cause and the next step.
fn advice(attempts: &[Attempt], last: &Attempt, token_expires: Option<u64>) -> String {
    let after_listing = matches!(last.step, Step::Fetch | Step::Push);
    let ids = if attempts
        .iter()
        .any(|a| a.http.as_ref().is_some_and(|h| h.request_id.is_some()))
    {
        ", with the request ids above"
    } else {
        ""
    };
    let (cause, action) = match last.status() {
        Some(401 | 403) => {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let cause = match token_expires {
                Some(at) if at <= now => {
                    format!("the repo token expired {} hours ago", (now - at) / 3600)
                }
                _ => "the server refused the repo token (revoked, wrong, or without the scope this needs)"
                    .to_string(),
            };
            (
                cause,
                "trying again is unlikely to help; the maintainer has to check the token (.agents/agent-records.md, \
                 \"Tokens\")"
                    .to_string(),
            )
        }
        Some(404) if !after_listing => (
            "the config's `remote` names a repository that does not exist, or the token is for another one".to_string(),
            "trying again is unlikely to help; the maintainer has to check the config".to_string(),
        ),
        Some(429) => (
            "too many requests to the records service in a short time".to_string(),
            "wait about 10 minutes, then run the same command again".to_string(),
        ),
        // Only a plain 500: 503 and the gateway errors are how servers say they are busy, however quickly.
        Some(500)
            if after_listing
                && attempts.len() > 2
                && attempts
                    .iter()
                    .all(|a| a.step == last.step && a.status() == Some(500) && a.took < QUICK) =>
        {
            (
                "the server cannot handle this particular request, since it failed quickly and the same way every time \
                 while other requests worked"
                    .to_string(),
                format!("waiting may not help; tell the maintainer{ids}"),
            )
        }
        Some(status) if retry::is_transient_status(status) => (
            if last.step == Step::List {
                "the records service is down or failing, since even listing the branches failed"
            } else {
                "the records service is overloaded or failing for a while"
            }
            .to_string(),
            format!("run the same command again in about 10 minutes; if it still fails, tell the maintainer{ids}"),
        ),
        None if last.stalled() => (
            "the transfer stalled for five minutes".to_string(),
            "run the same command again".to_string(),
        ),
        None if last.is_transient() && after_listing => (
            "the connection broke during the transfer, on the way or at the service".to_string(),
            "run the same command again; if it keeps happening, tell the maintainer".to_string(),
        ),
        None if last.is_transient() => (
            "the connection to the service failed: this host's network or DNS, or the service itself".to_string(),
            "check that this host is online, then run the same command again".to_string(),
        ),
        _ => {
            return "what to do: this does not look temporary, so read git's message below before trying again"
                .to_string();
        }
    };
    format!("likely cause: {cause}\n  what to do: {action}")
}

/// The time of day in UTC, `22:12:05`.
fn clock(at: SystemTime) -> String {
    let seconds = at
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() % 86_400);
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(step: Step, status: u16, seconds: u64) -> Attempt {
        Attempt {
            step,
            started: UNIX_EPOCH + Duration::from_secs(79_925),
            took: Duration::from_secs(seconds),
            http: Some(HttpError {
                status,
                reason: "Oops".to_string(),
                request_id: Some("a70b-SEA".to_string()),
                body: "worker exceeded memory.".to_string(),
                compressed: false,
            }),
            stderr: format!(
                "error: RPC failed; HTTP {status}\nfatal: the remote end hung up unexpectedly"
            ),
        }
    }

    /// The server's status, text and request id come out of the trace, git's own lines pass through untouched, and
    /// nothing about the request survives. The trace lines are git 2.43's.
    #[test]
    fn the_servers_answer_is_read_from_the_trace() {
        let mut filter = TraceFilter::default();
        for line in [
            "14:19:39.807801 http.c:804              => Send header: Authorization: Bearer hunter2\n",
            "14:19:39.807900 http.c:804              <= Recv header: HTTP/1.1 100 Continue\n",
            "14:19:39.810199 http.c:804              <= Recv header: HTTP/1.1 500 Internal Server Error\n",
            "14:19:39.810232 http.c:804              <= Recv header: CF-Ray: abc-SEA\n",
            "14:19:39.810256 http.c:818              <= Recv data, 0000000022 bytes (0x00000016)\n",
            "14:19:39.810258 http.c:833              <= Recv data: out of memory.\n",
            "14:19:39.810274 http.c:845              == Info: Closing connection\n",
            "fatal: the remote end hung up unexpectedly\n",
        ] {
            filter.line(line.as_bytes());
        }
        let (messages, http) = filter.finish();
        assert_eq!(messages, b"fatal: the remote end hung up unexpectedly\n");
        let http = http.expect("an error response");
        assert_eq!(
            http.summary(),
            "HTTP 500 Internal Server Error, saying \"out of memory\""
        );
        assert_eq!(http.request(), " (Cloudflare request abc-SEA)");
    }

    /// A run whose last response was fine did not fail because of an earlier one, and HTTP/2's status line has no text.
    #[test]
    fn only_the_last_response_counts() {
        let mut filter = TraceFilter::default();
        let status =
            |s: &str| format!("14:19:39.810199 http.c:804     <= Recv header: HTTP/2 {s}\n");
        filter.line(status("503 ").as_bytes());
        filter.line(status("200 ").as_bytes());
        assert_eq!(filter.finish().1, None);
        let mut filter = TraceFilter::default();
        filter.line(status("503").as_bytes());
        assert_eq!(filter.finish().1.unwrap().summary(), "HTTP 503");
    }

    /// A long response is cut, so a proxy's error page cannot fill an agent's log.
    #[test]
    fn long_responses_are_cut() {
        let mut filter = TraceFilter::default();
        filter.line(b"14:19:39.810199 http.c:804     <= Recv header: HTTP/2 500\n");
        for _ in 0..100 {
            filter.line(
                format!(
                    "14:19:39.810258 http.c:833     <= Recv data: {}\n",
                    "x".repeat(60)
                )
                .as_bytes(),
            );
        }
        let http = filter.finish().1.unwrap().redacted(str::to_string);
        assert_eq!(http.body.len(), MAX_SHOWN);
    }

    /// Secrets are replaced before the text is cut. The account id here straddles the cut, where half of it would no
    /// longer match.
    #[test]
    fn the_response_text_is_redacted_before_it_is_cut() {
        let mut filter = TraceFilter::default();
        filter.line(b"14:19:39.810199 http.c:804     <= Recv header: HTTP/2 500\n");
        let body = format!("{}SECRETSECRET", "x".repeat(MAX_SHOWN - 4));
        filter.line(format!("14:19:39.810258 http.c:833     <= Recv data: {body}\n").as_bytes());
        let http = filter.finish().1.unwrap();
        let shown = http.redacted(|t| t.replace("SECRETSECRET", "<id>")).body;
        assert!(shown.ends_with("x<id>"), "{shown}");
    }

    /// Trace lines are recognized whatever path the build gives the file and whichever file they come from, since one
    /// that passed as a message would carry request headers. Git's own lines with colons in them are not trace lines.
    #[test]
    fn every_trace_line_is_kept_out_of_messages() {
        let mut filter = TraceFilter::default();
        for line in [
            "14:19:39.807801 ../http.c:804           => Send header: Authorization: Bearer hunter2\n",
            "14:19:39.807801 http.c:845              == Info: h2h3 [authorization: Bearer hunter2]\n",
            "14:19:39.807801 run-command.c:655       trace: run_command: hunter2\n",
            "14:19:39.810199 ../http.c:804           <= Recv header: HTTP/1.1 500 X\n",
            "14:19:39.810199 http.c:804\n",
        ] {
            filter.line(line.as_bytes());
        }
        let message = b"fatal: unable to access 'https://h:80/': 12:00 is not a time\n";
        filter.line(message);
        let (messages, http) = filter.finish();
        assert_eq!(messages, message);
        assert_eq!(http.unwrap().status, 500);
    }

    /// A compressed answer would show up as noise, so only its status and request id are used.
    #[test]
    fn compressed_text_is_left_out() {
        let mut filter = TraceFilter::default();
        filter.line(b"14:19:39.810199 http.c:804     <= Recv header: HTTP/2 502\n");
        filter.line(b"14:19:39.810199 http.c:804     <= Recv header: Content-Encoding: gzip\n");
        filter.line(b"14:19:39.810258 http.c:833     <= Recv data: ......A.. ...\n");
        assert_eq!(filter.finish().1.unwrap().summary(), "HTTP 502");
    }

    /// The message carries the facts an agent or Cloudflare support needs: the server's text, each attempt with its
    /// time, duration and request id, and that reading still worked.
    #[test]
    fn the_message_tells_the_whole_story() {
        let attempts = [attempt(Step::Fetch, 500, 8), attempt(Step::Fetch, 500, 31)];
        let text = failure("fetching", &attempts, None).message;
        for needle in [
            "fetching failed: HTTP 500 Oops, saying \"worker exceeded memory\" (Cloudflare request a70b-SEA) (after 2 attempts",
            "22:12:05 fetch: HTTP 500 Oops, saying \"worker exceeded memory\" after 8.0 s",
            "after 31.0 s",
            "listing the branches just before this succeeded",
            "overloaded",
            "again in about 10 minutes",
            "git said: error: RPC failed",
        ] {
            assert!(text.contains(needle), "{needle:?} missing from:\n{text}");
        }
    }

    /// The advice follows the pattern. Quick identical failures are a request that cannot succeed, where waiting is
    /// wrong advice; a failed listing is the service or the network; a refused token needs a person.
    #[test]
    fn the_advice_fits_the_failure() {
        let say = |attempts: &[Attempt], expires| failure("x", attempts, expires).message;
        let quick = vec![attempt(Step::Fetch, 500, 0); 7];
        assert!(say(&quick, None).contains("cannot handle this particular request"));
        // Waiting is the cure for these two, however quickly they come back.
        for (status, needle) in [(429, "too many requests"), (503, "overloaded")] {
            let text = say(&vec![attempt(Step::Fetch, status, 0); 7], None);
            assert!(text.contains(needle), "{text}");
            assert!(text.contains("10 minutes"), "{text}");
        }
        let listing = vec![attempt(Step::List, 500, 0); 7];
        let text = say(&listing, None);
        assert!(text.contains("even listing the branches failed"), "{text}");
        assert!(!text.contains("what works"), "{text}");
        let refused = [attempt(Step::List, 401, 0)];
        assert!(!failure("x", &refused, None).temporary);
        assert!(failure("x", &quick, None).temporary);
        assert!(say(&refused, None).contains("refused the repo token"));
        assert!(say(&refused, Some(1)).contains("the repo token expired"));
        let offline = [Attempt {
            http: None,
            stderr: "fatal: unable to access 'u': Could not resolve host: h".to_string(),
            ..attempt(Step::List, 0, 0)
        }];
        assert!(say(&offline, None).contains("check that this host is online"));
        // Listing worked a moment before, so blaming the network would contradict the message's own facts.
        let cut = [Attempt {
            http: None,
            stderr: "fatal: early EOF".to_string(),
            ..attempt(Step::Fetch, 0, 0)
        }];
        let text = say(&cut, None);
        assert!(text.contains("broke during the transfer"), "{text}");
        assert!(!text.contains("online"), "{text}");
    }
}
