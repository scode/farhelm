//! Riding out short failures of the records remote: how long to keep trying, and which failures are worth it.
//!
//! The remote (Cloudflare Artifacts) answers the odd request with a 5xx or drops a connection, and works again seconds
//! later. The tool's callers are unattended flows that stop and call the maintainer on any records failure, so without
//! a retry one such answer halts the landing monitor or an executor (seen 2026-12-22, when a single HTTP 500 stopped a
//! landing round after its last merge). Retries make those blips invisible.
//!
//! They are few and spread out on purpose: about a minute in all, so a real outage still fails the command, and a
//! struggling server is not hammered. Only failures that look temporary are retried ([`is_transient`]); a bad token or
//! a missing repo fails at once, because waiting cannot fix it.
//!
//! An overload can last longer than that minute: on 2026-12-27 three executors stopped on one that was over a few
//! minutes later. So the commands agents run get one more try after a longer wait ([`with_second_try`]). The wait is
//! random over a wide range, because agents that failed together would otherwise come back together and cause the next
//! overload.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::Failure;
use super::remote::Attempt;

/// The waits before the second and later attempts, before jitter. Their number is the number of retries.
const DELAYS: &[Duration] = &[
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(16),
    Duration::from_secs(30),
];

/// The retries one operation has left. Make a fresh one per operation, so one command's early blip does not use up the
/// patience of its later steps. It also keeps the failed attempts, so that the final error can show all of them.
pub struct Retries {
    delays: &'static [Duration],
    used: usize,
    attempts: Vec<Attempt>,
}

impl Retries {
    pub fn new() -> Self {
        Self {
            delays: DELAYS,
            used: 0,
            attempts: Vec::new(),
        }
    }

    /// The same number of retries without the waiting, for tests that use all of them.
    #[cfg(test)]
    pub fn without_waiting() -> Self {
        Self {
            delays: &[Duration::ZERO; DELAYS.len()],
            used: 0,
            attempts: Vec::new(),
        }
    }

    /// Waits before the next attempt and returns true, or returns false at once when no retry is left.
    pub fn wait(&mut self) -> bool {
        let Some(delay) = self.delays.get(self.used) else {
            return false;
        };
        self.used += 1;
        std::thread::sleep(with_jitter(*delay));
        true
    }

    /// Records a failed attempt, then waits like `wait` if it looks temporary. False means the operation has failed.
    pub fn wait_after(&mut self, attempt: Attempt) -> bool {
        let transient = attempt.is_transient();
        self.attempts.push(attempt);
        transient && self.wait()
    }

    /// Every attempt given to `wait_after`, oldest first.
    pub fn attempts(&self) -> &[Attempt] {
        &self.attempts
    }

    /// ` (after N attempts)` once anything was retried, to end a final error message with; empty otherwise.
    pub fn note(&self) -> String {
        match self.used {
            0 => String::new(),
            used => format!(" (after {} attempts)", used + 1),
        }
    }
}

/// `base` plus up to half that again, taken from the clock, so slots that failed together do not retry in lockstep.
pub fn with_jitter(base: Duration) -> Duration {
    let base = u64::try_from(base.as_millis()).unwrap_or(u64::MAX);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| u64::from(d.subsec_nanos()))
        .unwrap_or_default();
    Duration::from_millis(base.saturating_add(nanos % (base / 2 + 1)))
}

/// The shortest and longest wait before a command's second try.
const SECOND_TRY_WAIT: (Duration, Duration) = (Duration::from_secs(300), Duration::from_secs(900));

/// Runs `command`, and once more after `SECOND_TRY_WAIT` if it failed in a way that may pass. `pause` does the waiting.
///
/// `command` must hold no lock when it returns, or the wait would block everyone else, and must be safe to repeat. The
/// first failure and the wait are announced on stderr, so an agent watching the command knows to leave it running.
pub fn with_second_try(
    command: impl Fn() -> Result<(), Failure>,
    pause: impl FnOnce(Duration),
) -> Result<(), Failure> {
    let first = match command() {
        Err(failure) if failure.temporary => failure,
        other => return other,
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let wait = second_try_wait(nanos);
    // Without its advice, which is for the end: running the command again is what happens next anyway.
    let story: Vec<&str> = first
        .message
        .lines()
        .filter(|line| !line.starts_with("  what to do: "))
        .collect();
    eprintln!(
        "records: {}\nrecords: the tool waits {} s and tries once more; leave it running",
        story.join("\n"),
        wait.as_secs()
    );
    pause(wait);
    command().map_err(|mut failure| {
        failure.message.push_str(&format!(
            "\n  note: this was the second try, {} s after the first one failed",
            wait.as_secs()
        ));
        failure
    })
}

/// A wait within `SECOND_TRY_WAIT`, spread evenly by the clock's sub-second part.
fn second_try_wait(nanos: u32) -> Duration {
    let (shortest, longest) = SECOND_TRY_WAIT;
    let range = (longest - shortest).as_secs() + 1;
    shortest + Duration::from_secs(u64::from(nanos) % range)
}

/// Whether an HTTP status says "try again later" rather than "this request is wrong": every 5xx, and 429.
pub fn is_transient_status(status: u16) -> bool {
    status == 429 || (500..600).contains(&status)
}

/// Whether git's stderr (in the C locale) describes a failure of the connection or the server that a later attempt may
/// not meet.
///
/// An HTTP status decides when git names one (`The requested URL returned error: 500`), because git adds the same
/// `the remote end hung up unexpectedly` to a refused token as to a server error. Without a status, the texts below
/// count: they are what git and curl print for a connection that failed or broke.
///
/// `Operation too slow` is left out on purpose. It means `http.lowSpeedTime` already waited five minutes (`git`
/// module), and repeating that would hold the clone's lock for half an hour.
pub fn is_transient(stderr: &str) -> bool {
    if let Some(status) = http_status(stderr) {
        return is_transient_status(status);
    }
    if stderr.contains("Operation too slow") {
        return false;
    }
    [
        "Could not resolve host",
        "Failed to connect",
        "Couldn't connect to server",
        "Connection refused",
        "Connection reset",
        "Connection timed out",
        "Recv failure",
        "Send failure",
        "Empty reply from server",
        "was not closed cleanly",
        "Operation timed out",
        "Resolving timed out",
        "bytes remaining to read",
        "gnutls_handshake() failed",
        "GnuTLS recv error",
        "SSL_connect",
        "SSL_read",
        "SSL connection timeout",
        "unexpected disconnect while reading sideband packet",
        "early EOF",
        "the remote end hung up unexpectedly",
    ]
    .iter()
    .any(|text| stderr.contains(text))
}

/// The HTTP status in git's stderr, from curl's `The requested URL returned error: <status>`.
pub fn http_status(stderr: &str) -> Option<u16> {
    let (_, rest) = stderr.split_once("The requested URL returned error: ")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temporary failure gets exactly one more try after a wait. A lasting one is reported at once, since waiting
    /// would only delay the maintainer hearing of it, and success never waits.
    #[test]
    fn only_a_temporary_failure_gets_a_second_try() {
        let run = |outcomes: &[Option<bool>]| {
            let (tries, waits) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
            let result = with_second_try(
                || {
                    let outcome = outcomes[tries.get()];
                    tries.set(tries.get() + 1);
                    match outcome {
                        None => Ok(()),
                        Some(temporary) => Err(Failure::failed("busy").temporary(temporary)),
                    }
                },
                |wait| {
                    assert!((300..=900).contains(&wait.as_secs()), "{wait:?}");
                    waits.set(waits.get() + 1);
                },
            );
            (result.map_err(|f| f.message), tries.get(), waits.get())
        };
        assert_eq!(run(&[None]), (Ok(()), 1, 0));
        assert_eq!(run(&[Some(true), None]), (Ok(()), 2, 1));
        assert_eq!(run(&[Some(false)]), (Err("busy".to_string()), 1, 0));
        let (result, tries, waits) = run(&[Some(true), Some(true)]);
        assert_eq!((tries, waits), (2, 1));
        assert!(result.unwrap_err().contains("this was the second try"));
    }

    /// The wait really comes from the clock: over a few tries it is not always the same.
    #[test]
    fn each_command_draws_its_own_wait() {
        let waits = std::cell::RefCell::new(std::collections::BTreeSet::new());
        for _ in 0..50 {
            let _ = with_second_try(
                || Err(Failure::failed("busy").temporary(true)),
                |wait| {
                    waits.borrow_mut().insert(wait);
                },
            );
        }
        assert!(waits.borrow().len() > 5, "{waits:?}");
    }

    /// The waits cover the whole range and spread out: agents that failed together must not return together.
    #[test]
    fn second_tries_are_spread_over_the_range() {
        let waits: std::collections::BTreeSet<u64> = (0..5000u32)
            .map(|i| second_try_wait(i * 199_999).as_secs())
            .collect();
        assert_eq!(waits.first(), Some(&300));
        assert_eq!(waits.last(), Some(&900));
        assert!(waits.len() > 500, "{}", waits.len());
    }

    /// The failures seen from Artifacts, and git's other ways of saying the connection broke, are retried. The first
    /// text is the one that stopped a landing round on 2026-12-22.
    #[test]
    fn server_errors_and_broken_connections_are_transient() {
        for stderr in [
            "error: RPC failed; HTTP 500 curl 22 The requested URL returned error: 500\nfatal: expected 'acknowledgments'",
            "fatal: unable to access 'https://h/r.git/': The requested URL returned error: 503",
            "fatal: unable to access 'https://h/r.git/': The requested URL returned error: 429",
            "fatal: unable to access 'https://h/r.git/': Could not resolve host: h",
            "fatal: unable to access 'https://h/r.git/': Failed to connect to h port 443 after 9 ms: Couldn't connect to server",
            "error: RPC failed; curl 56 Recv failure: Connection reset by peer\nfatal: expected flush after ref listing",
            "fatal: unable to access 'https://h/r.git/': gnutls_handshake() failed: The TLS connection was non-properly terminated.",
            "error: RPC failed; curl 18 transfer closed with 4966 bytes remaining to read",
            "fatal: the remote end hung up unexpectedly",
        ] {
            assert!(is_transient(stderr), "{stderr}");
        }
    }

    /// Failures that waiting cannot fix are reported at once: a refused or expired token, a missing repo, a local
    /// problem. A 4xx wins over the hang-up line git prints after it. A transfer that was already given five minutes is
    /// not given five more.
    #[test]
    fn refusals_and_local_failures_are_not_transient() {
        for stderr in [
            "fatal: unable to access 'https://h/r.git/': The requested URL returned error: 403",
            "error: RPC failed; HTTP 401 curl 22 The requested URL returned error: 401\nfatal: the remote end hung up unexpectedly",
            "fatal: repository 'https://h/r.git/' not found",
            "fatal: Authentication failed for 'https://h/r.git/'",
            "fatal: '/srv/r.git' does not appear to be a git repository",
            "error: RPC failed; curl 28 Operation too slow. Less than 1000 bytes/sec transferred the last 300 seconds\nfatal: the remote end hung up unexpectedly",
            "",
        ] {
            assert!(!is_transient(stderr), "{stderr}");
        }
    }

    /// The retries run out, and the waits grow and add up to about a minute: long enough for a blip, short enough that
    /// a real outage still fails the command. Jitter only ever lengthens a wait, by at most half.
    #[test]
    fn retries_are_few_and_back_off() {
        let mut retries = Retries::without_waiting();
        assert_eq!(retries.note(), "");
        let mut count = 0;
        while retries.wait() {
            count += 1;
            assert!(count <= DELAYS.len(), "the retries never run out");
        }
        assert_eq!(count, DELAYS.len());
        assert_eq!(retries.note(), format!(" (after {} attempts)", count + 1));

        assert!(DELAYS.windows(2).all(|pair| pair[0] < pair[1]));
        let total: Duration = DELAYS.iter().sum();
        assert!((45..=75).contains(&total.as_secs()), "{total:?}");
        let base = Duration::from_millis(1000);
        assert!((base..=base * 3 / 2).contains(&with_jitter(base)));
        assert_eq!(with_jitter(Duration::ZERO), Duration::ZERO);
    }
}
