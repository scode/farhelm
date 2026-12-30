//! Per-launch systemd transient scopes: Linux containment for lifecycle
//! cleanup.
//!
//! On Linux every launch and terminal tab runs in a scope of its own, and a
//! host whose user manager cannot provide one is refused
//! ([`ScopeManager::require`], R-CEY1Z). The portable process-tree sweep is
//! what macOS has instead, and what is left for a session or tab an earlier
//! release started without a scope.
//!
//! # What this buys — and the guarantee it does NOT make
//!
//! The sweep in `service::kill_process_tree` finds a session's descendants
//! two ways — the terminal's PPID closure and a scan of `/proc/*/environ` for
//! `FARHELM_SESSION_ID` — and lore/2026-07-27-m2-process-tree-stop.md
//! records the one shape both miss: a descendant that double-forked (so no
//! PPID walk reaches it) AND `exec`'d with a scrubbed environment (so the
//! marker scan cannot see it either). That shape is what this closes, and
//! it is the shape ACCIDENTAL daemonization produces: a dev server, an MCP
//! server, a build watcher. Cgroup membership is inherited across fork and
//! exec by the kernel, so a process that merely forgets its ancestry and
//! its environment is still in the cgroup and still dies with it.
//!
//! **The guarantee stops at accidental daemonization, and that boundary is
//! real rather than cautious wording.** A descendant that deliberately runs
//! `systemd-run --user --scope` on ITSELF migrates into a sibling unit
//! under the same user manager. Scope-only cleanup leaves it there even
//! if its marker remains; a scrubbed marker also hides it from a fallback
//! sweep. This migration was reproduced during review, not theorized. Nothing
//! at this layer can prevent it: containing a process that can talk to the
//! user manager needs a DELEGATION boundary — a parent slice this
//! supervisor owns, with the session's units confined inside it and the
//! manager refusing migrations out — which v1 does not build and
//! `CONTRACT/process-cleanup.md` does not promise. An agent's descendants
//! run with the user's own privileges by design (that is what the tool is FOR), so a descendant
//! determined to outlive its session can always arrange to; the honest
//! claim is that stop reaps what a normal program leaves behind, not that
//! it contains an adversary.
//!
//! Confirmed scopes can replace the machine-wide sweep. The shared reaper
//! (`service::sweep::reap_process_tree`) decides from complete containment,
//! collection of every named scope and the absence of surviving explicit
//! roots. Already-gone scopes, unscoped or uncertain work keep the portable
//! sweep. The maintainer's 2026-11-10 decision accepts user-run tmux pane
//! jobs outside these scopes surviving; their server inside a scope still ends.
//!
//! # Why the wrapper goes where it goes
//!
//! `systemd-run --user --scope` REPLACES ITSELF with the command it is
//! given. Verified empirically on systemd 255, and the audit claim is
//! exactly this and no more: the launched process is a direct child of the
//! invoking shell with no `systemd-run` left in the tree, the command's
//! exit status propagates unchanged, and the working directory and
//! environment are inherited — which is what the three observers that read
//! those facts need (the terminal host's report of its child's liveness
//! and exit code, and the sweep's PPID closure). It is NOT a claim that a
//! scoped process is indistinguishable from an unscoped one in general:
//! cgroup membership is plainly visible from inside (`/proc/self/cgroup`),
//! and that visibility is exactly what makes the escape above possible.
//!
//! # Unit naming
//!
//! One scope per LAUNCH, named from the session id and its generation
//! ([`unit_name`]) for the same reason launch specs and sentinels are
//! (`store::StoredSession::generation`): the name of a past run's artifact
//! must never collide with the current run's. The name is DERIVED at every
//! use rather than stored, so nothing the database holds can aim a kill at
//! a unit that does not belong to the session being stopped; the store
//! records only the boolean selection
//! (`store::StoredSession::launch_scoped`).

use anyhow::Context;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// How long any single `systemd-run`/`systemctl` QUERY may take before this
/// module gives up on it and falls back.
///
/// These are D-Bus round trips to the user manager, normally a few
/// milliseconds. The bound exists for the pathological case — a wedged or
/// overloaded manager — where waiting indefinitely would convert a
/// hardening feature into a hang on the stop path a user is waiting on.
/// A timed-out query never establishes cleanup. A launch whose probe times
/// out is refused; teardown retains the portable sweep, and an unconfirmed
/// recorded scope can still make the operation refuse.
///
/// The LAUNCH wrapper is the deliberate exception and is not run through
/// here at all: `systemd-run --scope` `exec`s into the agent, so its
/// "invocation" lasts exactly as long as the session does. Bounding it
/// would mean killing the agent.
const SYSTEMCTL_TIMEOUT: Duration = Duration::from_secs(5);

/// The most output, per stream, a user-manager query may write.
///
/// The queries read one property value, a short error line, or the list of
/// one session's own scope units (one line each). A mebibyte is far above
/// any of those, so a legitimate answer never meets it; it exists only so a
/// misbehaving manager cannot make the supervisor buffer without limit. It
/// is deliberately generous because a refused listing is not harmless: a
/// teardown treats an unanswered list as "could not ask", not as "none".
const SYSTEMCTL_OUTPUT_CAP: usize = 1024 * 1024;

/// Total time the availability probe may spend before reporting failure.
///
/// Covers create → show → kill → gone and the optional property check, so a manager that
/// accepts a unit and then stops answering cannot stall supervisor startup
/// (or a first create) indefinitely.
const PROBE_TIMEOUT: Duration = Duration::from_secs(15);

/// How long after a probe that ran out of time teardown may probe again. A
/// timeout is not an answer: a busy manager is not an absent one. Teardown
/// refuses inside the interval, for a recorded scope and for every Delete,
/// rather than probing again per teardown, which would cost each up to
/// [`PROBE_TIMEOUT`]; R-EJ80N records that decision and why. One fixed
/// interval, not a backoff.
///
/// Launches, Restarts and tab opens do not wait
/// ([`ScopeManager::require`]): each is one action somebody asked for, on a
/// host that is broken until the manager answers.
const TIMED_OUT_REPROBE_INTERVAL: Duration = Duration::from_secs(60);

/// Poll interval while waiting for a unit to appear or disappear.
const UNIT_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Prefix every farhelm-owned transient scope carries — the per-launch
/// units and the availability probe's own throwaway unit alike — so a unit
/// found on a host is recognizably ours.
const UNIT_PREFIX: &str = "farhelm-";

/// Decode only complete PID records from a bounded cgroup.procs read.
/// A byte cap can split a decimal PID into a different valid number, so an
/// unterminated final record at that boundary supplies no membership evidence.
fn parse_process_snapshot(text: &str, byte_cap_reached: bool) -> Option<(Vec<u32>, bool)> {
    let complete = if byte_cap_reached && !text.ends_with('\n') {
        &text[..text.rfind('\n').map_or(0, |end| end + 1)]
    } else {
        text
    };
    let mut pids = complete
        .lines()
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    pids.sort_unstable();
    pids.dedup();
    Some((pids, byte_cap_reached))
}

/// A bounded read of the scope's direct members. Container cleanup rechecks
/// the current cgroup of a pinned process before acting on this evidence.
pub(crate) struct ScopeMembers {
    pub(crate) pids: Vec<u32>,
    pub(crate) truncated: bool,
    #[cfg(target_os = "linux")]
    pub(crate) group: String,
}

/// The transient scope unit name for one launch of one session, or `None`
/// for a session id that cannot safely name a unit.
///
/// Generation-scoped, so a stale unit from a previous run can never be
/// mistaken for the current one; see the module docs.
///
/// The `None` arm is a real invariant check, not defensive decoration. Any
/// mapping from arbitrary ids onto unit names is non-injective (systemd's
/// name charset is smaller than a string's), and two live sessions sharing
/// a unit name would mean one session's stop killing the other's agent. So
/// rather than sanitize, this REFUSES anything that is not a plain
/// lowercase hyphenated UUID — the shape `service::new_session_identity`
/// mints for every session — which is injective by construction. An id
/// outside that shape can only come from a hand-edited or foreign database;
/// it gets no scope, and so no launch, Restart or tab on Linux, rather than a name
/// that might belong to somebody else.
pub fn unit_name(session_id: &str, generation: i64) -> Option<String> {
    is_uuid_shaped(session_id).then(|| format!("{UNIT_PREFIX}{session_id}-{generation}.scope"))
}

/// The transient scope unit name for one TERMINAL TAB (PLAN_M4.md item 2),
/// or `None` when either id cannot safely name a unit.
///
/// A tab's scope is keyed by (session, tab) rather than by generation,
/// because a tab is not a launch of the session: it has no generation
/// column, it survives the agent's own restarts, and its lifetime is
/// bounded by exactly one open/close pair. The tab id is minted per open
/// and never reused, which gives this name the same
/// unique-over-time property [`unit_name`]'s generation suffix gives
/// launches.
///
/// Both ids go through the same UUID-shape refusal `unit_name` documents,
/// and for the same reason — plus one this name has and that one does not:
/// a tab id is read back from places other processes can write (a process's
/// `FARHELM_TAB_ID`; see [`is_uuid_shaped`]). A unit name derived from
/// an id this supervisor did not mint could aim a kill at something else
/// entirely, so an unrecognized shape gets no name. On Linux no tab opens
/// under such an ID, and closing one relies on the marker sweep alone.
///
/// The `-tab-` infix keeps this namespace disjoint from `unit_name`'s
/// `<session>-<generation>` shape without needing a second prefix: a
/// generation is always digits, so no launch unit can ever spell `tab`.
pub fn tab_unit_name(session_id: &str, tab_id: &str) -> Option<String> {
    (is_uuid_shaped(session_id) && is_uuid_shaped(tab_id))
        .then(|| format!("{UNIT_PREFIX}{session_id}-tab-{tab_id}.scope"))
}

/// The glob every one of a session's TAB scopes matches, or `None` for a
/// session id that cannot safely name a unit.
///
/// Exists so a teardown can find a session's tab scopes WITHOUT asking
/// the terminals (`ScopeManager::units_matching`). That independence is the
/// point: a delete whose tab terminals are already gone (a crashed host, a
/// supervisor restart that lost a tab's record) would otherwise have no tab
/// ids to derive names from, and an environment-scrubbed tab daemon —
/// reachable only through its cgroup — would outlive a delete that
/// reported success. The manager knows its own units regardless of what
/// the terminals are doing.
///
/// Anchored on the same `-tab-` infix [`tab_unit_name`] builds, so it can
/// never match a LAUNCH unit of the same session (a generation is always
/// digits).
pub fn tab_unit_glob(session_id: &str) -> Option<String> {
    is_uuid_shaped(session_id).then(|| format!("{UNIT_PREFIX}{session_id}-tab-*.scope"))
}

/// Whether `unit` names a terminal tab's scope (as [`tab_unit_name`]
/// builds it) rather than a launch scope.
///
/// The teardown asks so it can hang up a tab's shell as well as terminate
/// it (see `service::sweep::kill_scope`). Anchored on the `-tab-` infix
/// within the farhelm prefix, which no launch unit can spell because a
/// generation is always digits.
pub fn is_tab_unit(unit: &str) -> bool {
    unit.strip_prefix(UNIT_PREFIX)
        .and_then(|rest| rest.strip_suffix(".scope"))
        .is_some_and(|body| body.contains("-tab-"))
}

/// The glob every generation of a session's LAUNCH scope matches, or `None`
/// for a session id that cannot safely name a unit.
///
/// Delete asks the manager for these names because the row only
/// records its current generation. A prior generation can still contain a
/// daemon after its portable sweep reported clean, and nothing else records
/// that scope once that generation's terminal is gone. The `[0-9]*` suffix is deliberately
/// narrower than `*`: launch generations are digits, so this cannot match a
/// tab scope's `-tab-` infix.
pub fn launch_unit_glob(session_id: &str) -> Option<String> {
    is_uuid_shaped(session_id).then(|| format!("{UNIT_PREFIX}{session_id}-[0-9]*.scope"))
}

/// Whether `id` is a plain lowercase hyphenated UUID (8-4-4-4-12 hex).
///
/// Deliberately stricter than "parses as a UUID": accepting uppercase or
/// braced forms would reintroduce two spellings of one id, and the only
/// producer this needs to accept is `uuid::Uuid::new_v4().to_string()`.
///
/// Public because it doubles as the ACCEPTANCE test for a tab id read from
/// something other processes can write: a process's `FARHELM_TAB_ID`
/// (`service::sweep`). A value that is not the
/// shape this supervisor mints is treated as not a tab at all, rather than
/// carried on into an attachment key, an error message, or a derived unit
/// name.
pub fn is_uuid_shaped(id: &str) -> bool {
    const GROUPS: [usize; 5] = [8, 4, 4, 4, 12];
    let mut parts = id.split('-');
    for len in GROUPS {
        match parts.next() {
            Some(part)
                if part.len() == len
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) => {}
            _ => return false,
        }
    }
    parts.next().is_none()
}

/// One operation this module performed, reported to a test's sink.
///
/// Lets tests observe scope escalation and its ordering before a required
/// portable fallback. An end-state check alone cannot distinguish which
/// mechanism killed a process reachable by both.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeOp {
    /// The availability probe ran.
    Probe,
    /// Existence of a unit was checked.
    Exists(String),
    /// Units matching a pattern were enumerated.
    List(String),
    /// A signal was sent to a unit's whole cgroup.
    Kill { unit: String, signal: String },
}

/// Where a [`ScopeManager::fake`] reports its operations.
#[cfg(test)]
pub type ScopeOpSink = std::sync::Arc<dyn Fn(&ScopeOp) + Send + Sync>;

/// Some fake units retire when a test's host ends. Counting queries
/// can't express that ordering or a manager dying after that point.
#[cfg(test)]
type ScopeAnswer = Box<dyn Fn(&str) -> anyhow::Result<bool> + Send + Sync>;

/// How a [`ScopeManager`] talks to the world.
///
/// The test double is many times the size of the two production variants
/// (it carries scripted answers and an operation log), which trips
/// `large_enum_variant` only in test builds. One `Mode` lives inside one
/// `ScopeManager` per supervisor, so the size difference costs nothing
/// worth boxing for.
#[cfg_attr(test, allow(clippy::large_enum_variant))]
enum Mode {
    /// The real `systemd-run`/`systemctl --user` pair.
    Systemd,
    /// This platform has no systemd scopes, so nothing is ever probed. macOS
    /// runs in this mode. On Linux only a test harness does, which is how it
    /// pins the process-tree sweep on a host that does have a user manager.
    ///
    /// Not the same as a Linux host whose manager is unusable
    /// ([`NoManager::Unusable`]): there a scope may exist that nobody can
    /// check, here none can.
    Disabled,
    /// A test double: availability is scripted by probe, nothing is actually signaled,
    /// and every operation is reported to `sink`. `kills_fail` stands in for
    /// the manager that is THERE but not working — the case stop must
    /// survive without losing anything M2 guaranteed. `vanishes_after`
    /// makes `exists` report each unit gone once that many checks for that
    /// unit have been answered, which is how the post-kill confirmation's
    /// two outcomes (converged, and timed out) are both reachable in a test.
    #[cfg(test)]
    Fake {
        probe_answers: std::sync::Mutex<std::collections::VecDeque<FakeProbe>>,
        available: std::sync::atomic::AtomicBool,
        kills_fail: bool,
        vanishes_after: Option<usize>,
        /// Report a unit gone once this signal (`"SIGTERM"` or `"SIGKILL"`)
        /// has been sent to it — an agent that exits politely, or one that
        /// dies only to the unignorable signal — expressed by EVENT rather
        /// than by check count so a test does not depend on how many times
        /// the teardown happens to ask in between.
        vanishes_after_signal: Option<&'static str>,
        /// Every `(unit, signal)` pair `kill` has been asked to send, whether
        /// or not it reported success.
        signalled: std::sync::Mutex<std::collections::HashSet<(String, String)>>,
        exists_calls: std::sync::Mutex<std::collections::HashMap<String, usize>>,
        answer: Option<ScopeAnswer>,
        matching_units: Vec<String>,
        sink: ScopeOpSink,
        /// A test-owned conmon in the fake unit. The real Podman
        /// discovery path still checks its argv, identity and cgroup.
        #[cfg(target_os = "linux")]
        monitor: Option<(u32, String)>,
        /// When set, each probe waits for a permit before answering, so a
        /// test can hold a probe in flight and cancel its caller there.
        probe_gate: Option<Arc<tokio::sync::Semaphore>>,
        /// How every question after the probe fails, if it does: a manager
        /// found usable that has died since, which the cached verdict cannot
        /// show.
        questions_fail: std::sync::Mutex<Option<NoManager>>,
    },
}

/// The user-manager binaries this supervisor will use, resolved once to
/// ABSOLUTE paths.
///
/// Resolved rather than invoked by bare name, and this is a trust property
/// rather than tidiness: the probe establishes that a specific
/// `systemd-run` works, and every later invocation must be that same
/// binary. Bare names are resolved against `$PATH` at each spawn, and a
/// session's login shell — which R-06JRG's environment contract invites the
/// user to configure freely — can prepend a directory containing a
/// `systemd-run` of its own between the probe and the launch. Absolute
/// paths make the probe's verdict describe the binary that actually runs.
struct Tools {
    systemd_run: PathBuf,
    systemctl: PathBuf,
    /// Whether this systemd accepts `--expand-environment=no`.
    ///
    /// Added in systemd 254; newer systemd expands `$`-references in a
    /// command's argv BY DEFAULT, which would mangle a perfectly legal
    /// working directory or agent path containing a dollar sign. Where the
    /// flag exists it is always passed; where it does not, the systemd is
    /// old enough that expansion is not the default either, so omitting it
    /// is equally safe. Probed rather than version-sniffed — the question is
    /// whether THIS binary takes the flag.
    expand_environment_flag: bool,
    /// A scope property the manager can accept even on systems without the argv flag.
    /// A missing answer also leaves this off until the next supervisor start.
    oom_continue: bool,
}

/// The throwaway scope must try the exact argument a real launch will use.
const OOM_CONTINUE: &str = "--property=OOMPolicy=continue";

/// This supervisor's access to a systemd user manager, and its cached
/// verdict on whether one is usable.
///
/// A "usable" verdict is cached because it is a property of the host's user
/// session rather than of a moment (PLAN_M3.md item 10's "probe once,
/// cache"), and because probing means creating and tearing down a real
/// transient unit — cheap, but not free, and not something to repeat on
/// every launch.
///
/// Any other verdict describes a broken host, which somebody may repair at
/// any moment, so nothing that depends on it treats it as final. What is
/// about to be started asks again at once ([`Self::require`]). Teardown asks
/// again after a definite negative ([`Self::reprobe`]), because an old
/// transient failure must not hide a scope that can hold a daemon the
/// process sweep cannot see, and waits [`TIMED_OUT_REPROBE_INTERVAL`] after
/// a time-out.
///
/// Residual, accepted and documented rather than engineered around: a user
/// manager that dies DURING a supervisor's lifetime leaves the cached
/// verdict saying "available", and the next launch's `systemd-run` then
/// fails inside the terminal. That failure is CLASSIFIED rather than silent —
/// `service.rs`'s `wrapper_failure_detail` recognizes the unconsumed-spec
/// shape it leaves and reports the session as `error` — but it is still a
/// failed launch. The next supervisor start re-probes. Restart and a tab
/// open ask one more question first ([`Self::confirm_answering`]), because
/// there the user would lose an agent or see a tab vanish; a create risks
/// neither, and does not pay for the question.
pub struct ScopeManager {
    mode: Mode,
    #[cfg(all(target_os = "linux", any(test, feature = "test-seams")))]
    podman: Option<PathBuf>,
    /// A synchronous mutex because every critical section is await-free, and
    /// because [`ProbeRollback`] must restore the verdict from `Drop`, where
    /// an async lock cannot be awaited.
    cache: std::sync::Mutex<Cache>,
    verdict_changed: tokio::sync::Notify,
}

/// Why there is no user manager to work with.
///
/// Only the first is an ordinary state of affairs. The other two are kept
/// apart because Delete goes ahead after a definite "no" when nothing says
/// the session had a scope, but never after a manager that was merely slow
/// (R-QTPAC, R-EJ80N), and because the user is told which one it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoManager {
    /// The platform has no systemd scopes ([`ScopeManager::disabled`]).
    NoScopes,
    /// The probe found the manager missing or broken.
    Unusable,
    /// The probe ran out of time, so nothing is known.
    TimedOut,
}

/// Reads as the opening of a refusal the user sees ("..., so the session was
/// kept"), which is why it is a sentence and not a bare cause.
impl std::fmt::Display for NoManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            NoManager::NoScopes => "This platform has no systemd scopes",
            NoManager::Unusable => "This host's systemd user manager isn't working",
            NoManager::TimedOut => "This host's systemd user manager didn't answer in time",
        })
    }
}

impl std::error::Error for NoManager {}

/// The verdict and how many probes have answered so far.
///
/// The count lets a caller that waited for somebody else's probe recognize
/// that probe's answer as new, and settle for it instead of probing again. A
/// cancelled probe does not count, so its waiters do probe.
struct Cache {
    verdict: Verdict,
    answers: u64,
}

impl Cache {
    /// Nothing asked yet.
    fn unprobed() -> std::sync::Mutex<Cache> {
        std::sync::Mutex::new(Cache {
            verdict: Verdict::Unprobed,
            answers: 0,
        })
    }
}

/// One process's cached user-manager answer.
///
/// Tools are shared by `Arc` so callers can run `systemctl` without holding
/// the cache mutex. `Probing` makes concurrent callers share one probe.
enum Verdict {
    Unprobed,
    Probing,
    Usable(Arc<Tools>),
    /// A definite "no usable manager" (missing binaries, a refused scope, a
    /// manager that answered no). See [`ScopeManager::reprobe`] for who asks
    /// again.
    Unusable,
    /// The last probe ran out of time: no answer yet. Only
    /// [`ScopeManager::require`] probes before [`TIMED_OUT_REPROBE_INTERVAL`]
    /// has passed since `at`; after it, the first caller does.
    TimedOut {
        at: tokio::time::Instant,
    },
}

/// Which cached negatives a caller settles for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Recheck {
    /// Every one, apart from a time-out older than
    /// [`TIMED_OUT_REPROBE_INTERVAL`].
    OldTimeout,
    /// Teardown: a definite negative is asked about again as well.
    Unusable,
    /// None at all: whoever cannot go on without a manager asks again, even
    /// right after a time-out.
    Any,
}

/// What one probe found: a usable manager, a definite absence, or no answer
/// within the time limits. Only the second is cached as a negative.
enum ProbeOutcome {
    Usable(Arc<Tools>),
    Absent,
    TimedOut,
}

/// A scripted probe answer for [`Mode::Fake`].
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FakeProbe {
    Usable,
    Absent,
    TimedOut,
}

/// Owner of a published `Probing` verdict until the probe's answer replaces
/// it.
///
/// Either [`Self::publish`] installs the probe's answer, or dropping the
/// guard (the probing future was cancelled) restores the verdict that was
/// there before. Both wake every caller parked on `Probing`, so no outcome
/// of the probe can leave them waiting forever.
struct ProbeRollback<'a> {
    manager: &'a ScopeManager,
    previous: Option<Verdict>,
}

impl ProbeRollback<'_> {
    /// Install the probe's verdict and release the waiters, who take it as
    /// their own answer.
    fn publish(mut self, verdict: Verdict) {
        self.previous = None;
        self.replace(verdict, 1);
    }

    fn replace(&self, verdict: Verdict, new_answers: u64) {
        // Poison is tolerated here because this also runs from `Drop`,
        // possibly while unwinding, where a second panic would abort.
        let mut cache = self
            .manager
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        cache.verdict = verdict;
        cache.answers += new_answers;
        drop(cache);
        self.manager.verdict_changed.notify_waiters();
    }
}

impl Drop for ProbeRollback<'_> {
    fn drop(&mut self) {
        if let Some(previous) = self.previous.take() {
            self.replace(previous, 0);
        }
    }
}

impl std::fmt::Debug for ScopeManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mode = match self.mode {
            Mode::Systemd => "systemd",
            Mode::Disabled => "disabled",
            #[cfg(test)]
            Mode::Fake { .. } => "fake",
        };
        f.debug_struct("ScopeManager").field("mode", &mode).finish()
    }
}

impl ScopeManager {
    /// The production manager for the platform this was built for: the
    /// host's systemd user instance on Linux, [`Self::disabled`] on macOS.
    ///
    /// Chosen by target and not by looking for `systemctl`, so that a Linux
    /// host without a working manager is never mistaken for a platform that
    /// has no scopes.
    pub fn for_platform() -> ScopeManager {
        if !cfg!(target_os = "linux") {
            return ScopeManager::disabled();
        }
        ScopeManager {
            mode: Mode::Systemd,
            #[cfg(all(target_os = "linux", any(test, feature = "test-seams")))]
            podman: None,
            cache: Cache::unprobed(),
            verdict_changed: tokio::sync::Notify::new(),
        }
    }

    /// A manager for a platform without scopes; see [`Mode::Disabled`].
    pub fn disabled() -> ScopeManager {
        ScopeManager {
            mode: Mode::Disabled,
            #[cfg(all(target_os = "linux", any(test, feature = "test-seams")))]
            podman: None,
            cache: Cache::unprobed(),
            verdict_changed: tokio::sync::Notify::new(),
        }
    }

    /// Whether this is the manager [`Self::disabled`] builds: a platform
    /// where no launch ever has a scope. Asks nothing of any manager, so
    /// unlike [`Self::require`] it does not say whether a scope could be made
    /// now.
    pub(crate) fn is_disabled(&self) -> bool {
        matches!(self.mode, Mode::Disabled)
    }

    /// Supply an executable to this test's scoped reaper without changing
    /// the PATH shared by all supervisors in the test process.
    #[cfg(all(target_os = "linux", any(test, feature = "test-seams")))]
    pub fn with_podman(mut self, podman: PathBuf) -> Self {
        self.podman = Some(podman);
        self
    }

    /// Stop always uses the supervisor's executable lookup. The scope's
    /// members supply storage coordinates and a container ID only.
    #[cfg(target_os = "linux")]
    pub(crate) fn podman_program(&self) -> Option<PathBuf> {
        #[cfg(any(test, feature = "test-seams"))]
        if let Some(path) = &self.podman {
            return Some(path.clone());
        }
        resolve_program("podman")
    }

    /// A test double reporting every operation to `sink`; see [`ScopeOp`].
    #[cfg(test)]
    pub fn fake(available: bool, sink: ScopeOpSink) -> ScopeManager {
        ScopeManager::fake_with(vec![available], false, None, Vec::new(), sink)
    }

    /// A fake whose probes answer `answers` in order, including probes that
    /// run out of time ([`FakeProbe::TimedOut`]); once they are spent, every
    /// further probe answers "absent".
    #[cfg(test)]
    pub(crate) fn fake_probing(answers: Vec<FakeProbe>, sink: ScopeOpSink) -> ScopeManager {
        let mut manager = ScopeManager::fake_with(Vec::new(), false, None, Vec::new(), sink);
        if let Mode::Fake { probe_answers, .. } = &mut manager.mode {
            *probe_answers = std::sync::Mutex::new(answers.into());
        }
        manager
    }

    /// A fake whose first two probes answer independently; any later one
    /// answers "absent".
    #[cfg(test)]
    pub(crate) fn fake_reprobing(first: bool, second: bool, sink: ScopeOpSink) -> ScopeManager {
        ScopeManager::fake_with(vec![first, second], false, None, Vec::new(), sink)
    }

    /// A re-probing fake whose kill confirmation can observe a gone unit.
    #[cfg(test)]
    pub(crate) fn fake_reprobing_vanishing(
        first: bool,
        second: bool,
        vanishes_after: usize,
        sink: ScopeOpSink,
    ) -> ScopeManager {
        ScopeManager::fake_with(
            vec![first, second],
            false,
            Some(vanishes_after),
            Vec::new(),
            sink,
        )
    }

    /// A re-probing fake that also lists `matching_units` for every glob and
    /// confirms killed units gone: the stale-negative host whose manager, once
    /// re-probed, can enumerate older generations and closed tabs.
    #[cfg(test)]
    pub(crate) fn fake_reprobing_with_matching_units_vanishing(
        first: bool,
        second: bool,
        matching_units: Vec<String>,
        vanishes_after: usize,
        sink: ScopeOpSink,
    ) -> ScopeManager {
        ScopeManager::fake_with(
            vec![first, second],
            false,
            Some(vanishes_after),
            matching_units,
            sink,
        )
    }

    /// A fake whose probes each wait for one permit from `gate` before
    /// answering from `probe_answers`.
    #[cfg(test)]
    pub(crate) fn fake_with_probe_gate(
        probe_answers: Vec<bool>,
        gate: Arc<tokio::sync::Semaphore>,
        sink: ScopeOpSink,
    ) -> ScopeManager {
        let mut manager = ScopeManager::fake_with(probe_answers, false, None, Vec::new(), sink);
        if let Mode::Fake { probe_gate, .. } = &mut manager.mode {
            *probe_gate = Some(gate);
        }
        manager
    }

    /// A fake manager that lists `matching_units` for every requested glob.
    #[cfg(test)]
    pub(crate) fn fake_with_matching_units(
        available: bool,
        matching_units: Vec<String>,
        sink: ScopeOpSink,
    ) -> ScopeManager {
        ScopeManager::fake_with(vec![available], false, None, matching_units, sink)
    }

    /// A listing fake whose returned units disappear during kill confirmation.
    #[cfg(test)]
    pub(crate) fn fake_with_matching_units_vanishing(
        available: bool,
        matching_units: Vec<String>,
        vanishes_after: usize,
        sink: ScopeOpSink,
    ) -> ScopeManager {
        ScopeManager::fake_with(
            vec![available],
            false,
            Some(vanishes_after),
            matching_units,
            sink,
        )
    }

    /// A test double for a manager that is present and answers questions but
    /// cannot actually kill anything.
    ///
    /// Its own constructor rather than a flag at every call site because it
    /// stands for a distinct claim: a present manager that cannot confirm a
    /// kill. Stop, Restart, Delete and tab close against this manager fail
    /// visibly rather than report success, because an unconfirmed scope may
    /// still hold processes the sweep cannot see (R-A2RY0, R-TMNM3).
    #[cfg(test)]
    pub fn fake_failing_kills(sink: ScopeOpSink) -> ScopeManager {
        ScopeManager::fake_with(vec![true], true, None, Vec::new(), sink)
    }

    /// A test double whose unit disappears after `vanishes_after` existence
    /// checks — the knob the post-kill confirmation needs, since "the cgroup
    /// emptied" and "it never emptied" are otherwise indistinguishable to a
    /// caller.
    #[cfg(test)]
    pub fn fake_vanishing(vanishes_after: usize, sink: ScopeOpSink) -> ScopeManager {
        ScopeManager::fake_with(vec![true], false, Some(vanishes_after), Vec::new(), sink)
    }

    /// Every kill REPORTS failure, yet the unit retires as soon as a
    /// `SIGKILL` has been sent to it.
    ///
    /// This is the systemd 255 shape `service::sweep::kill_scope` has to
    /// get right — `systemctl kill` exiting non-zero after a SIGKILL that
    /// killed everything in a multithreaded scope — and neither existing
    /// knob alone can express it: [`fake_failing_kills`](Self::fake_failing_kills)
    /// models a manager whose kills do nothing, and
    /// [`fake_vanishing`](Self::fake_vanishing) one whose kills work and
    /// say so. The distinction a caller must draw is between the report
    /// and the outcome, which is exactly what this fixture separates.
    #[cfg(test)]
    pub fn fake_failing_kills_vanishing_after_sigkill(sink: ScopeOpSink) -> ScopeManager {
        ScopeManager::fake_with(vec![true], true, None, Vec::new(), sink)
            .vanishing_after_signal("SIGKILL")
    }

    /// A test double whose kills succeed and whose units retire once
    /// `signal` (`"SIGTERM"` or `"SIGKILL"`) has been sent to them: an agent
    /// that exits politely, or one that dies only to the unignorable signal.
    /// Keyed on the event rather than a check count because the SIGTERM
    /// grace polls existence a timing-dependent number of times.
    #[cfg(test)]
    pub fn fake_vanishing_after_signal(signal: &'static str, sink: ScopeOpSink) -> ScopeManager {
        ScopeManager::fake_with(vec![true], false, None, Vec::new(), sink)
            .vanishing_after_signal(signal)
    }

    /// Make a fake's units retire once `signal` has been sent to them; see
    /// the `vanishes_after_signal` field.
    #[cfg(test)]
    fn vanishing_after_signal(mut self, signal: &'static str) -> ScopeManager {
        if let Mode::Fake {
            vanishes_after_signal,
            ..
        } = &mut self.mode
        {
            *vanishes_after_signal = Some(signal);
        }
        self
    }

    /// A manager that answers its probe and then dies: every later question
    /// fails, while the cached verdict goes on saying "usable".
    #[cfg(test)]
    pub(crate) fn fake_dead_after_probe(sink: ScopeOpSink) -> ScopeManager {
        let manager = ScopeManager::fake(true, sink);
        manager.fail_questions(Some(NoManager::Unusable));
        manager
    }

    /// Tie the fake manager's answer for each unit to a test event.
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn with_scope_answer(mut self, check: ScopeAnswer) -> Self {
        let Mode::Fake { answer, .. } = &mut self.mode else {
            panic!("only a fake manager can override scope answers");
        };
        *answer = Some(check);
        self
    }

    /// For a test of one fake scope, report a stand-in monitor on every
    /// query. Always pair it with the test's choice of Podman program.
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn with_monitor(mut self, pid: u32, podman: PathBuf) -> Self {
        let Mode::Fake { monitor, .. } = &mut self.mode else {
            panic!("only a fake manager takes a test monitor");
        };
        let groups = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap();
        let group = groups
            .lines()
            .find_map(|line| line.strip_prefix("0::"))
            .expect("unified cgroup");
        *monitor = Some((pid, group.into()));
        self.with_podman(podman)
    }

    /// Make this fake fail every question from now on the way `why` says, or
    /// answer them again.
    #[cfg(test)]
    pub(crate) fn fail_questions(&self, why: Option<NoManager>) {
        let Mode::Fake { questions_fail, .. } = &self.mode else {
            panic!("only a fake manager fails on demand");
        };
        *questions_fail.lock().unwrap() = why;
    }

    /// Put this fake in the state a supervisor that has just started finds:
    /// nothing asked yet, and its probes about to answer `answers` in order.
    #[cfg(test)]
    pub(crate) fn start_over(&self, answers: Vec<FakeProbe>) {
        let Mode::Fake { probe_answers, .. } = &self.mode else {
            panic!("only a fake manager starts over");
        };
        *probe_answers.lock().unwrap() = answers.into();
        self.cache.lock().unwrap().verdict = Verdict::Unprobed;
    }

    #[cfg(test)]
    fn fake_with(
        probe_answers: Vec<bool>,
        kills_fail: bool,
        vanishes_after: Option<usize>,
        matching_units: Vec<String>,
        sink: ScopeOpSink,
    ) -> ScopeManager {
        ScopeManager {
            mode: Mode::Fake {
                probe_answers: std::sync::Mutex::new(
                    probe_answers
                        .into_iter()
                        .map(|usable| {
                            if usable {
                                FakeProbe::Usable
                            } else {
                                FakeProbe::Absent
                            }
                        })
                        .collect(),
                ),
                available: std::sync::atomic::AtomicBool::new(false),
                kills_fail,
                vanishes_after,
                vanishes_after_signal: None,
                signalled: std::sync::Mutex::new(std::collections::HashSet::new()),
                exists_calls: std::sync::Mutex::new(std::collections::HashMap::new()),
                answer: None,
                matching_units,
                sink,
                #[cfg(target_os = "linux")]
                monitor: None,
                probe_gate: None,
                questions_fail: std::sync::Mutex::new(None),
            },
            #[cfg(target_os = "linux")]
            podman: None,
            cache: Cache::unprobed(),
            verdict_changed: tokio::sync::Notify::new(),
        }
    }

    /// Whether a usable systemd user manager exists, as far as is known:
    /// probed by the first caller and then answered from the cache, except
    /// that a probe which ran out of time is retried by the first caller
    /// after [`TIMED_OUT_REPROBE_INTERVAL`] (see [`Verdict::TimedOut`]).
    ///
    /// For questions where a stale "no" does no harm. Whatever is about to
    /// start something uses [`Self::require`], and teardown
    /// [`Self::reprobe`].
    ///
    /// "Usable" is deliberately a FUNCTIONAL question about the WHOLE
    /// interface, not a `which systemd-run` question: a container image can
    /// carry the binaries with no user manager behind them, `systemctl` can
    /// be absent where `systemd-run` is present, and a manager can accept a
    /// unit while refusing the `kill` that stop depends on — all of which
    /// look like success to a path lookup and fail at the one moment a wrong
    /// answer is expensive. So the probe runs a real transient scope, looks
    /// it up, kills it, and confirms it went away, believing only the exit
    /// statuses it saw.
    pub async fn available(&self) -> bool {
        self.tools(Recheck::OldTimeout).await.is_ok()
    }

    /// Teardown's question: is there a manager to ask about scopes, and if
    /// not, which kind of "no" is it?
    ///
    /// Asks again after every definite negative, so that a manager which was
    /// broken for a moment, or has been fixed, never makes a teardown pass
    /// over a scope. Inside [`TIMED_OUT_REPROBE_INTERVAL`] after a time-out
    /// it answers without probing (R-EJ80N). A positive verdict stays cached
    /// even if its manager dies later; that accepted residual is documented
    /// on [`ScopeManager`].
    pub async fn reprobe(&self) -> Result<(), NoManager> {
        self.tools(Recheck::Unusable).await.map(drop)
    }

    /// Would teardown still refuse on a previous timeout? Checking consent
    /// for an unconfirmed launch must not start a probe. A definite negative
    /// can be retried immediately, so only a recent timeout rules Delete out.
    pub(crate) fn teardown_timeout_active(&self) -> bool {
        let cache = self.cache.lock().expect("scope verdict mutex poisoned");
        matches!(&cache.verdict, Verdict::TimedOut { at } if at.elapsed() < TIMED_OUT_REPROBE_INTERVAL)
    }

    /// Whether something about to be started runs in a scope: `true` with a
    /// usable manager, `false` on a platform without scopes, and an error
    /// that must refuse the start otherwise.
    ///
    /// Probes again after any negative answer, however recent, so a host
    /// that recovers works again on the user's next try. That costs a user
    /// at most one probe (15 seconds) per action on a host that is broken
    /// anyway. A manager that was usable once is not asked again here; see
    /// [`Self::confirm_answering`].
    pub async fn require(&self) -> Result<bool, NoManager> {
        match self.tools(Recheck::Any).await {
            Ok(_) => Ok(true),
            Err(NoManager::NoScopes) => Ok(false),
            Err(why) => Err(why),
        }
    }

    /// Ask a manager believed usable whether it knows `unit`, and say how it
    /// failed to answer if it did (5 seconds at most).
    ///
    /// The cached verdict outlives the manager. Restart uses this before it
    /// stops the running agent, since a manager found dead only afterwards
    /// would leave the user with neither the old agent nor a new one. A tab
    /// open uses it because a tab whose scope cannot be made closes by
    /// itself without a word. Close of a tab whose tag was never read
    /// needs an answer before sweeping the shell (R-V4D35). Only a
    /// retried create cares whether the unit exists.
    pub(crate) async fn confirm_answering(&self, unit: &str) -> Result<bool, NoManager> {
        let error = match self.exists(unit).await {
            Ok(exists) => return Ok(exists),
            Err(error) => error,
        };
        let why = match classify_probe_failure(&error) {
            ProbeFailureShape::Timeout => NoManager::TimedOut,
            ProbeFailureShape::Error => NoManager::Unusable,
        };
        tracing::warn!(
            error = %format!("{error:#}"),
            "the systemd user manager was usable earlier and does not answer now"
        );
        Err(why)
    }

    /// The usable manager's tools, from the cache or from a new probe.
    ///
    /// Callers that arrive while a probe runs wait for it and take its
    /// answer, whatever `recheck` says: it is as new as one of their own.
    async fn tools(&self, recheck: Recheck) -> Result<Arc<Tools>, NoManager> {
        if matches!(&self.mode, Mode::Disabled) {
            return Err(NoManager::NoScopes);
        }

        let notified = self.verdict_changed.notified();
        tokio::pin!(notified);
        let mut answers_at_arrival = None;
        loop {
            // Register before observing `Probing`, while the mutex still
            // orders us against the probe owner. `notify_waiters` otherwise
            // has no stored permit and could fire in the gap before await.
            notified.as_mut().enable();
            // The verdict this probe replaces, restored if it is cancelled,
            // or `None` when somebody else's probe is running.
            let previous = {
                let mut cache = self.cache.lock().expect("scope verdict mutex poisoned");
                let answered_since =
                    cache.answers != *answers_at_arrival.get_or_insert(cache.answers);
                match &cache.verdict {
                    Verdict::Usable(tools) => return Ok(Arc::clone(tools)),
                    Verdict::Unusable if answered_since || recheck == Recheck::OldTimeout => {
                        return Err(NoManager::Unusable);
                    }
                    Verdict::TimedOut { at }
                        if answered_since
                            || (recheck != Recheck::Any
                                && at.elapsed() < TIMED_OUT_REPROBE_INTERVAL) =>
                    {
                        return Err(NoManager::TimedOut);
                    }
                    Verdict::Probing => None,
                    Verdict::Unprobed | Verdict::Unusable | Verdict::TimedOut { .. } => {
                        Some(std::mem::replace(&mut cache.verdict, Verdict::Probing))
                    }
                }
            };
            let Some(previous) = previous else {
                notified.as_mut().await;
                notified.set(self.verdict_changed.notified());
                continue;
            };
            // `Probing` is now published, and the probe below can take many
            // seconds. If this future is dropped mid-probe (a caller running on
            // an aborted connection task), the rollback puts the previous
            // verdict back and wakes the waiters; without it `Probing` would
            // stay forever and every later scope operation would park on it.
            let rollback = ProbeRollback {
                manager: self,
                previous: Some(previous),
            };
            let (verdict, answer) = match self.probe().await {
                ProbeOutcome::Usable(tools) => (Verdict::Usable(Arc::clone(&tools)), Ok(tools)),
                ProbeOutcome::Absent => (Verdict::Unusable, Err(NoManager::Unusable)),
                ProbeOutcome::TimedOut => (
                    Verdict::TimedOut {
                        at: tokio::time::Instant::now(),
                    },
                    Err(NoManager::TimedOut),
                ),
            };
            rollback.publish(verdict);
            return answer;
        }
    }

    /// Probe the mode without retaining the verdict mutex across process I/O.
    async fn probe(&self) -> ProbeOutcome {
        match &self.mode {
            Mode::Disabled => ProbeOutcome::Absent,
            #[cfg(test)]
            Mode::Fake {
                probe_answers,
                available,
                sink,
                probe_gate,
                ..
            } => {
                sink(&ScopeOp::Probe);
                if let Some(gate) = probe_gate {
                    gate.acquire()
                        .await
                        .expect("the probe gate is never closed")
                        .forget();
                }
                let answer = probe_answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(FakeProbe::Absent);
                available.store(
                    answer == FakeProbe::Usable,
                    std::sync::atomic::Ordering::SeqCst,
                );
                match answer {
                    FakeProbe::Usable => ProbeOutcome::Usable(Arc::new(Tools {
                        systemd_run: PathBuf::new(),
                        systemctl: PathBuf::new(),
                        expand_environment_flag: false,
                        oom_continue: false,
                    })),
                    FakeProbe::Absent => ProbeOutcome::Absent,
                    FakeProbe::TimedOut => ProbeOutcome::TimedOut,
                }
            }
            Mode::Systemd => {
                let outcome = probe_systemd().await;
                match &outcome {
                    ProbeOutcome::Usable(tools) => tracing::info!(
                        systemd_run = %tools.systemd_run.display(),
                        systemctl = %tools.systemctl.display(),
                        expand_environment_flag = tools.expand_environment_flag,
                        oom_continue = tools.oom_continue,
                        "systemd user manager is usable; launches will run in their own \
                         transient scope, with the process-tree sweep where containment is uncertain"
                    ),
                    ProbeOutcome::Absent => tracing::warn!(
                        "no usable systemd user manager; sessions and terminal tabs cannot \
                         start until there is one"
                    ),
                    ProbeOutcome::TimedOut => tracing::warn!(
                        "the systemd user manager did not answer in time; sessions and terminal \
                         tabs cannot start until it does"
                    ),
                }
                outcome
            }
        }
    }

    /// The argv prefix that wraps a launch in `unit`: `None` on a platform
    /// without scopes, and an error when the manager a launch needs is not
    /// usable.
    ///
    /// Every element is load-bearing:
    ///
    /// - the ABSOLUTE `systemd-run` path, so the login shell's `$PATH`
    ///   cannot substitute the binary the probe approved (see [`Tools`]);
    /// - `--user` puts the scope under this user's own manager, the only one
    ///   an unprivileged supervisor can create units in;
    /// - `--scope` is what makes `systemd-run` `exec` in place instead of
    ///   spawning a service under the manager; a service would run detached
    ///   from the terminal host's child entirely and lose the terminal;
    /// - `--collect` has systemd garbage-collect the unit once it goes
    ///   inactive, including after a failure, so a host does not accumulate
    ///   dead scope units for every session ever launched;
    /// - `--quiet` suppresses the "Running scope as unit ..." banner, which
    ///   would otherwise be the first thing the user sees in their terminal;
    /// - `--expand-environment=no`, where supported, keeps a `$` in a path
    ///   from being expanded away (see [`Tools::expand_environment_flag`]);
    /// - `OOMPolicy=continue` asks the manager to leave the shell or agent
    ///   alone when the kernel kills one of its children for lack of memory;
    /// - `--unit` pins the generation-scoped name stop later derives;
    ///   without it systemd invents a random name nothing could find again;
    /// - `--` stops flag parsing before the shim's own argv.
    pub async fn launch_prefix(&self, unit: &str) -> Result<Option<Vec<String>>, NoManager> {
        let tools = match &self.mode {
            Mode::Systemd => self.tools(Recheck::Any).await?,
            // A fake never launches anything; a disabled manager has nothing
            // to wrap with. Both answer honestly rather than handing back a
            // prefix naming a binary they never probed.
            _ => return Ok(None),
        };
        // `resolve_program_in` only ever returns a UTF-8 path, so this never
        // changes the path; a lossy conversion here would silently launch a
        // file that does not exist.
        let systemd_run = tools
            .systemd_run
            .to_str()
            .expect("resolve_program_in only returns valid UTF-8 paths")
            .to_owned();
        let mut prefix = vec![
            systemd_run,
            "--user".to_string(),
            "--scope".to_string(),
            "--collect".to_string(),
            "--quiet".to_string(),
        ];
        if tools.expand_environment_flag {
            prefix.push("--expand-environment=no".to_string());
        }
        if tools.oom_continue {
            prefix.push(OOM_CONTINUE.to_owned());
        }
        prefix.push(format!("--unit={unit}"));
        prefix.push("--".to_string());
        Ok(Some(prefix))
    }

    /// Whether `unit` is still known to the manager.
    ///
    /// Checked before every use of a unit name, because the name is
    /// re-derived from durable state (id + generation) rather than
    /// remembered from the launch: a supervisor restart, a `--collect`
    /// garbage collection after the agent exited on its own, or a manual
    /// `systemctl --user stop` can all have removed it. A gone unit is not an
    /// error — it is a session whose stop is sweep-only — so this is `false`
    /// rather than a failure in that case, and a failure ONLY when the
    /// manager could not be asked at all.
    pub async fn exists(&self, unit: &str) -> anyhow::Result<bool> {
        match &self.mode {
            Mode::Disabled => Ok(false),
            #[cfg(test)]
            Mode::Fake {
                available,
                vanishes_after,
                vanishes_after_signal,
                signalled,
                exists_calls,
                answer,
                questions_fail,
                sink,
                ..
            } => {
                sink(&ScopeOp::Exists(unit.to_string()));
                fake_answer(questions_fail)?;
                if let Some(check) = answer {
                    // A real manager can't answer on the first poll. An
                    // immediate reply would hide queries started too late.
                    tokio::task::yield_now().await;
                    return check(unit);
                }
                let mut calls = exists_calls
                    .lock()
                    .expect("fake scope existence log poisoned");
                let seen = calls.entry(unit.to_string()).or_insert(0);
                let prior = *seen;
                *seen += 1;
                let retired_by_signal = vanishes_after_signal.is_some_and(|signal| {
                    signalled
                        .lock()
                        .expect("fake scope signal log poisoned")
                        .contains(&(unit.to_string(), signal.to_string()))
                });
                Ok(available.load(std::sync::atomic::Ordering::SeqCst)
                    && vanishes_after.is_none_or(|after| prior < after)
                    && !retired_by_signal)
            }
            Mode::Systemd => {
                let tools = self
                    .tools(Recheck::OldTimeout)
                    .await
                    .with_context(|| format!("cannot ask about scope {unit}"))?;
                let out = run_with_timeout(
                    tokio::process::Command::new(&tools.systemctl)
                        .arg("--user")
                        .arg("show")
                        .arg("-p")
                        .arg("LoadState")
                        .arg("--value")
                        .arg(unit),
                )
                .await
                .with_context(|| format!("asking the user manager about scope {unit}"))?;
                if !out.status.success() {
                    anyhow::bail!(
                        "systemctl --user show {unit} exited {:?}: {}",
                        out.status.code(),
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                // `not-found` is systemd's own word for a unit it has no
                // record of; anything else (loaded, masked, ...) means the
                // manager still has state for this name.
                Ok(String::from_utf8_lossy(&out.stdout).trim() != "not-found")
            }
        }
    }

    /// Every unit this manager knows whose name matches `pattern` — the
    /// terminal-independent half of a session teardown (see [`tab_unit_glob`]
    /// and [`launch_unit_glob`]).
    ///
    /// `Ok(vec![])` means the manager answered and has none, which is the
    /// ordinary case and a real answer. An `Err` means the manager could
    /// not be asked, which a teardown must NOT flatten into "there are
    /// none": the whole reason this exists is the case where the terminal
    /// is already gone and the cgroup is the only remaining handle on a
    /// scrubbed daemon.
    ///
    /// `--all` is deliberate: a scope whose processes have all exited is
    /// still worth naming (it costs one no-op kill), while omitting it
    /// would hide units in states this code has no reason to enumerate.
    /// `--plain --no-legend` strips systemd's table decoration so the
    /// first field of each line is the unit name and nothing else.
    pub async fn units_matching(&self, pattern: &str) -> anyhow::Result<Vec<String>> {
        match &self.mode {
            Mode::Disabled => Ok(Vec::new()),
            #[cfg(test)]
            Mode::Fake {
                matching_units,
                questions_fail,
                sink,
                ..
            } => {
                sink(&ScopeOp::List(pattern.to_string()));
                fake_answer(questions_fail)?;
                Ok(matching_units
                    .iter()
                    .filter(|unit| unit_matches_pattern(pattern, unit))
                    .cloned()
                    .collect())
            }
            Mode::Systemd => {
                let tools = self
                    .tools(Recheck::OldTimeout)
                    .await
                    .with_context(|| format!("cannot list units matching {pattern}"))?;
                let out = run_with_timeout(
                    tokio::process::Command::new(&tools.systemctl)
                        .arg("--user")
                        .arg("list-units")
                        .arg("--all")
                        .arg("--plain")
                        .arg("--no-legend")
                        .arg("--type=scope")
                        .arg(pattern),
                )
                .await
                .with_context(|| format!("listing user units matching {pattern}"))?;
                if !out.status.success() {
                    anyhow::bail!(
                        "systemctl --user list-units {pattern} exited {:?}: {}",
                        out.status.code(),
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                Ok(String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .filter_map(|line| line.split_whitespace().next())
                    .filter(|name| name.starts_with(UNIT_PREFIX))
                    .map(str::to_string)
                    .collect())
            }
        }
    }

    /// Best-effort evidence of direct scope membership. A concurrent fork,
    /// exit or cgroup move may change it. Signal confirmation still comes
    /// from the manager, and callers must never use a partial PID record.
    pub(crate) async fn process_members(&self, unit: &str) -> Option<ScopeMembers> {
        #[cfg(all(test, target_os = "linux"))]
        if let Mode::Fake {
            monitor: Some((pid, group)),
            ..
        } = &self.mode
        {
            return Some(ScopeMembers {
                pids: vec![*pid],
                truncated: false,
                group: group.clone(),
            });
        }
        #[cfg(test)]
        if matches!(self.mode, Mode::Fake { .. }) {
            return Some(ScopeMembers {
                pids: Vec::new(),
                truncated: false,
                #[cfg(target_os = "linux")]
                group: String::new(),
            });
        }
        if !matches!(self.mode, Mode::Systemd) {
            return None;
        }
        let tools = self.tools(Recheck::OldTimeout).await.ok()?;
        let out = run_with_timeout(tokio::process::Command::new(&tools.systemctl).args([
            "--user",
            "show",
            "--property=ControlGroup",
            "--value",
            unit,
        ]))
        .await
        .ok()?;
        if !out.status.success() {
            return None;
        }
        let group = std::str::from_utf8(&out.stdout).ok()?.trim();
        let relative = group.strip_prefix('/')?;
        if relative.is_empty()
            || std::path::Path::new(relative)
                .components()
                .any(|part| !matches!(part, std::path::Component::Normal(_)))
        {
            return None;
        }
        let path = std::path::Path::new("/sys/fs/cgroup").join(relative);
        #[cfg(target_os = "linux")]
        let group = group.to_owned();
        tokio::task::spawn_blocking(move || {
            use std::io::Read;
            let mut text = String::new();
            std::fs::File::open(path.join("cgroup.procs"))
                .ok()?
                .take(16 * 1024)
                .read_to_string(&mut text)
                .ok()?;
            let (pids, truncated) = parse_process_snapshot(&text, text.len() == 16 * 1024)?;
            Some(ScopeMembers {
                pids,
                truncated,
                #[cfg(target_os = "linux")]
                group,
            })
        })
        .await
        .ok()
        .flatten()
    }

    /// Limit a lifecycle log to 32 PIDs even when a scope contains more.
    pub(crate) async fn process_snapshot(&self, unit: &str) -> Option<(Vec<u32>, bool)> {
        let ScopeMembers {
            mut pids,
            truncated,
            ..
        } = self.process_members(unit).await?;
        let truncated = truncated || pids.len() > 32;
        pids.truncate(32);
        Some((pids, truncated))
    }

    /// Send `signal` to EVERY process in `unit`'s cgroup.
    ///
    /// The whole point of the mechanism: `systemctl kill` with the default
    /// `--kill-whom=all` reaches every member of the scope, including the
    /// double-forked, environment-scrubbed descendant the sweep provably
    /// cannot find. `signal` is a systemd signal name (`SIGTERM`, `SIGKILL`).
    ///
    /// A unit that is already gone reports an error here, which callers
    /// treat as information rather than failure. The shared reaper judges
    /// confirmed collection, rather than this syscall's exit status; its
    /// Warn/Refuse policy still governs a scope that cannot be confirmed gone.
    ///
    /// More generally, an `Err` from this call is a REPORT, not the
    /// outcome: `systemctl kill` can exit non-zero after delivering the
    /// signal to everything in the cgroup (systemd 255 does exactly that
    /// for SIGKILL against a scope holding a multithreaded process, see
    /// `service::sweep::kill_scope`'s docs). Callers that need to know
    /// whether the kill WORKED ask [`exists`](Self::exists) afterwards
    /// and let the unit's disappearance decide.
    pub async fn kill(&self, unit: &str, signal: &str) -> anyhow::Result<()> {
        match &self.mode {
            Mode::Disabled => {
                Err(NoManager::NoScopes).with_context(|| format!("cannot kill scope {unit}"))
            }
            #[cfg(test)]
            Mode::Fake {
                kills_fail,
                signalled,
                sink,
                ..
            } => {
                sink(&ScopeOp::Kill {
                    unit: unit.to_string(),
                    signal: signal.to_string(),
                });
                // Recorded BEFORE the failure report, deliberately: the
                // `vanishes_after_signal` shape is a kill that worked while
                // its report said otherwise, so the event must count even
                // when this call is about to return an error.
                signalled
                    .lock()
                    .expect("fake scope signal log poisoned")
                    .insert((unit.to_string(), signal.to_string()));
                if *kills_fail {
                    anyhow::bail!("injected failure sending {signal} to scope {unit}");
                }
                Ok(())
            }
            Mode::Systemd => {
                let tools = self
                    .tools(Recheck::OldTimeout)
                    .await
                    .with_context(|| format!("cannot kill scope {unit}"))?;
                let out = run_with_timeout(
                    tokio::process::Command::new(&tools.systemctl)
                        .arg("--user")
                        .arg("kill")
                        .arg(format!("--signal={signal}"))
                        .arg(unit),
                )
                .await
                .with_context(|| format!("sending {signal} to scope {unit}"))?;
                if !out.status.success() {
                    anyhow::bail!(
                        "systemctl --user kill --signal={signal} {unit} exited {:?}: {}",
                        out.status.code(),
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                Ok(())
            }
        }
    }
}

/// Match the two session-scope glob shapes the fake needs to model.
///
/// This is deliberately not a general systemd glob implementation. Production
/// passes its pattern straight to `systemctl`; the fake only needs to keep the
/// test boundary honest by distinguishing the tab `*` suffix from the launch
/// `[0-9]*` suffix that must reject `-tab-` names.
#[cfg(test)]
fn unit_matches_pattern(pattern: &str, unit: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix("[0-9]*.scope") {
        return unit
            .strip_prefix(prefix)
            .and_then(|suffix| suffix.strip_suffix(".scope"))
            .is_some_and(|generation| {
                !generation.is_empty() && generation.bytes().all(|b| b.is_ascii_digit())
            });
    }
    if let Some(prefix) = pattern.strip_suffix("*.scope") {
        return unit
            .strip_prefix(prefix)
            .and_then(|suffix| suffix.strip_suffix(".scope"))
            .is_some_and(|suffix| !suffix.is_empty());
    }
    unit == pattern
}

/// Resolve `name` to an absolute path by walking the supervisor's `$PATH`,
/// or `None`. See [`resolve_program_in`] for which candidates count.
pub(crate) fn resolve_program(name: &str) -> Option<PathBuf> {
    resolve_program_in(name, &std::env::var_os("PATH")?)
}

/// Resolve `name` against the directory list `search_path` (in `$PATH`
/// syntax), returning the first usable candidate, or `None`.
///
/// Only regular-file candidates with an execute bit are accepted, and only
/// ABSOLUTE entries are considered: a relative entry (including the empty
/// string, which POSIX reads as the current directory) would resolve
/// against whatever directory the supervisor happens to be running in.
///
/// A candidate whose path is not valid UTF-8 is skipped, and the walk
/// continues to later entries. Such locations are unsupported (R-039HR),
/// and for `systemd-run` it matters
/// concretely: its resolved path ends up as text on the agent's launch
/// command line ([`ScopeManager::launch_prefix`]), which cannot carry such
/// a path without changing it. `systemctl` is only ever run by path, so it
/// would work from there, but both tools follow the one rule. Skipping
/// rather than failing is the maintainer's call (2026-10-01): an odd
/// directory early on `$PATH` must not stop the lookup from finding the
/// ordinary `/usr/bin` copy. When the only copy lives under such a
/// directory, the tool counts as absent, which is how an unsupported
/// location is treated; the skip is logged so that outcome is not a
/// mystery.
fn resolve_program_in(name: &str, search_path: &std::ffi::OsStr) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;

    for dir in std::env::split_paths(search_path) {
        if !dir.is_absolute() {
            continue;
        }
        let candidate = dir.join(name);
        let Ok(meta) = std::fs::metadata(&candidate) else {
            continue;
        };
        if !(meta.is_file() && meta.permissions().mode() & 0o111 != 0) {
            continue;
        }
        if candidate.to_str().is_none() {
            tracing::warn!(
                candidate = %candidate.to_string_lossy(),
                "skipping a {name} whose path is not valid UTF-8; such paths are not supported"
            );
            continue;
        }
        return Some(candidate);
    }
    None
}

/// Prove the manager can run and clean up a scope before testing optional properties.
/// Only the proof determines availability. The second scope shares its deadline.
///
/// The sequence is create → show → kill → gone, because those are exactly
/// the four things a launch and a stop later depend on, and each can fail
/// independently of the others: a manager that creates units but refuses
/// `kill` would otherwise be discovered only when a user's stop silently did
/// nothing. The probe's own unit is NAMED, like every other farhelm scope,
/// so a leftover is recognizable; `--collect` disposes of it either way.
///
/// `/bin/sh` is the probe command. That is a Linux deployment assumption
/// rather than a portability claim — POSIX standardizes the name `sh`, not
/// the path — and a safe one here, because this whole module only ever
/// matters on a host running a systemd user manager.
///
/// A proof that runs out of time, overall or on one `systemctl` query, is
/// [`ProbeOutcome::TimedOut`] rather than a negative: the manager may just
/// have been busy (`crates/farhelm/tests/e2e/harness.rs` records two probes
/// of one loaded manager reaching different verdicts).
async fn probe_systemd() -> ProbeOutcome {
    let (Some(systemd_run), Some(systemctl)) =
        (resolve_program("systemd-run"), resolve_program("systemctl"))
    else {
        return ProbeOutcome::Absent;
    };
    let deadline = tokio::time::Instant::now() + PROBE_TIMEOUT;
    match tokio::time::timeout_at(deadline, probe_round_trip(&systemd_run, &systemctl)).await {
        Ok(Ok(expand_environment_flag)) => {
            let oom_continue = probe_oom_continue(&systemd_run, deadline).await;
            ProbeOutcome::Usable(Arc::new(Tools {
                systemd_run,
                systemctl,
                expand_environment_flag,
                oom_continue,
            }))
        }
        Ok(Err(e)) => {
            // warn!, not debug!: until this is fixed nothing can start on
            // this host, and the refusals the user sees say only that the
            // manager is not working.
            // The named shape tells an operator what to do about it — a
            // "timeout" points at an overloaded manager, a "retry_failed"
            // at both attempts failing (read the attached error for which
            // step; a healthy old systemd rejects the flag and then
            // SUCCEEDS unflagged, producing no warning at all), and a
            // bare "error" at something this module did not anticipate.
            let shape = describe_probe_failure(&e);
            tracing::warn!(
                error = %format!("{e:#}"),
                shape,
                "the systemd user-manager probe failed"
            );
            if classify_probe_failure(&e) == ProbeFailureShape::Timeout {
                ProbeOutcome::TimedOut
            } else {
                ProbeOutcome::Absent
            }
        }
        Err(_) => {
            tracing::warn!(
                shape = "timeout",
                "the systemd user-manager probe did not finish within {PROBE_TIMEOUT:?}"
            );
            ProbeOutcome::TimedOut
        }
    }
}

/// Marks a [`run_with_timeout`] failure whose cause was its own
/// [`SYSTEMCTL_TIMEOUT`] elapsing, as distinct from the query completing and
/// reporting a real failure (a non-zero exit, a rejected flag).
///
/// Carried purely as an entry in the `anyhow::Error` cause chain so
/// [`classify_probe_failure`] can downcast for it: "the manager is slow" and
/// "the manager said no" are the two shapes [`should_retry_without_flag`]
/// must tell apart, and a chain-walk is the only way to find this cause
/// again after [`probe_once`] has wrapped it in several layers of
/// `.context(...)`.
#[derive(Debug)]
struct QueryTimedOut;

impl std::fmt::Display for QueryTimedOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the systemd user manager did not answer within {SYSTEMCTL_TIMEOUT:?}"
        )
    }
}

impl std::error::Error for QueryTimedOut {}

/// Wraps a `probe_once` failure that happened on the RETRIED (unflagged)
/// attempt, once the flagged attempt had ALSO already failed — i.e. the
/// fallback the flag retry exists for was actually exercised and still came
/// up empty, rather than the flagged attempt failing without ever being
/// retried (see [`ProbeFailureShape::Timeout`]).
///
/// A plain `.context(...)` cannot be used for this marker the way
/// [`QueryTimedOut`] is used: `Context::context`'s argument only supplies
/// `Display` text for the NEW wrapping error, it is not itself pushed onto
/// the cause chain as a distinct, downcastable link. Wrapping the retried
/// error directly and forwarding `source()` to it is what keeps this type
/// visible to [`describe_probe_failure`]'s chain walk while leaving the
/// original message intact for humans (`Display` just forwards to it).
#[derive(Debug)]
struct BothProbeAttemptsFailed(anyhow::Error);

impl std::fmt::Display for BothProbeAttemptsFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}

impl std::error::Error for BothProbeAttemptsFailed {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&*self.0 as &(dyn std::error::Error + 'static))
    }
}

/// Why one `probe_once` attempt failed, coarse enough to be exactly what
/// [`should_retry_without_flag`] needs and no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProbeFailureShape {
    /// A per-query [`SYSTEMCTL_TIMEOUT`] elapsed: the manager is slow to
    /// answer, which says nothing about whether it would have accepted
    /// `--expand-environment=no`.
    Timeout,
    /// Any other failure — a non-zero exit, a spawn error, or the flag
    /// rejection the retry in [`probe_round_trip`] exists to route around.
    Error,
}

/// Classify a `probe_once` failure by walking its cause chain for the
/// [`QueryTimedOut`] marker, so callers can react to "the manager is slow"
/// differently from every other failure shape.
pub(crate) fn classify_probe_failure(err: &anyhow::Error) -> ProbeFailureShape {
    if err.chain().any(|cause| cause.is::<QueryTimedOut>()) {
        ProbeFailureShape::Timeout
    } else {
        ProbeFailureShape::Error
    }
}

/// Whether [`probe_round_trip`] should retry `probe_once` without
/// `--expand-environment=no`, given that the flagged attempt failed with
/// `shape`.
///
/// Pulled out as a pure function because this decision is the crux of the
/// fix: a flag rejection is exactly the case the retry exists for, but a
/// [`ProbeFailureShape::Timeout`] means the manager just proved itself slow
/// — retrying would spend what is left of [`PROBE_TIMEOUT`] on a second
/// attempt against that SAME overloaded manager, for strictly worse odds
/// (less budget) and no new information. Letting the probe fail fast there
/// is more honest than a doomed second round trip.
fn should_retry_without_flag(shape: ProbeFailureShape) -> bool {
    !matches!(shape, ProbeFailureShape::Timeout)
}

/// Label a failed probe for the operator log, distinguishing the shapes
/// that call for different reactions:
///
/// - `"timeout"` — the manager is slow, possibly just under load; a retry
///   would not have helped (see [`should_retry_without_flag`]).
/// - `"retry_failed"` — both the flagged and unflagged attempts failed, the
///   scenario the flag's fallback exists to catch (a systemd too old for
///   `--expand-environment=no`, or a manager broken outright).
/// - `"error"` — the sole attempt failed for some other reason without a
///   retry. Not reachable under today's always-retry-on-non-timeout policy;
///   kept so this function stays correct if that policy ever narrows.
fn describe_probe_failure(err: &anyhow::Error) -> &'static str {
    let timed_out = err.chain().any(|cause| cause.is::<QueryTimedOut>());
    let retried = err
        .chain()
        .any(|cause| cause.is::<BothProbeAttemptsFailed>());
    match (timed_out, retried) {
        (true, _) => "timeout",
        (false, true) => "retry_failed",
        (false, false) => "error",
    }
}

/// Try the property on a separate, short-lived scope within the remaining probe budget.
/// A refusal or timeout here must leave both the manager proof and the argv decision intact.
/// Trying it first on a real launch would leave us guessing whether it was safe to retry.
async fn probe_oom_continue(systemd_run: &Path, deadline: tokio::time::Instant) -> bool {
    let mut command = tokio::process::Command::new(systemd_run);
    command
        .args(["--user", "--scope", "--collect", "--quiet", OOM_CONTINUE])
        .arg(format!(
            "--unit={UNIT_PREFIX}probe-{}.scope",
            uuid::Uuid::new_v4()
        ))
        .args(["--", "/bin/sh", "-c", "exit 0"]);
    match tokio::time::timeout_at(deadline, run_with_timeout(&mut command)).await {
        Ok(Ok(output)) => output.status.success(),
        result => {
            tracing::warn!(
                ?result,
                "could not check OOMPolicy, omitting it until supervisor restart"
            );
            false
        }
    }
}

/// One full create/show/kill/gone round trip, reporting whether
/// `--expand-environment=no` was accepted.
///
/// The flag is tried FIRST and the whole round trip repeated without it on
/// failure, rather than probed separately: "does this binary accept the
/// flag" and "does this manager work" are the same experiment, and a systemd
/// too old for the flag is also too old to expand argv by default (see
/// [`Tools::expand_environment_flag`]), so dropping it there is safe.
///
/// The retry is skipped for a [`ProbeFailureShape::Timeout`]
/// ([`should_retry_without_flag`]): a manager that just took longer than
/// [`SYSTEMCTL_TIMEOUT`] to answer has not told us anything about the flag,
/// and a second attempt against it would only spend down [`PROBE_TIMEOUT`]
/// for nothing.
async fn probe_round_trip(systemd_run: &Path, systemctl: &Path) -> anyhow::Result<bool> {
    let with_flag = match probe_once(systemd_run, systemctl, true).await {
        Ok(()) => return Ok(true),
        Err(e) => e,
    };
    if !should_retry_without_flag(classify_probe_failure(&with_flag)) {
        return Err(with_flag);
    }
    match probe_once(systemd_run, systemctl, false).await {
        Ok(()) => Ok(false),
        // Wrapped in `BothProbeAttemptsFailed` (see its doc comment for why
        // a plain `.context(...)` will not do) purely so
        // `describe_probe_failure` can name this "retry_failed" rather than a
        // less informative "error"; the message text is unchanged.
        Err(without_flag) => Err(anyhow::Error::new(BothProbeAttemptsFailed(without_flag))
            .context(format!(
                "and the same probe with --expand-environment=no failed too ({with_flag:#})"
            ))),
    }
}

/// Create a throwaway scope holding a sleeping shell, confirm the manager
/// reports it, kill it, and confirm it went away.
async fn probe_once(
    systemd_run: &Path,
    systemctl: &Path,
    expand_environment_flag: bool,
) -> anyhow::Result<()> {
    let unit = format!("{UNIT_PREFIX}probe-{}.scope", uuid::Uuid::new_v4());
    let mut cmd = tokio::process::Command::new(systemd_run);
    cmd.arg("--user")
        .arg("--scope")
        .arg("--collect")
        .arg("--quiet");
    if expand_environment_flag {
        cmd.arg("--expand-environment=no");
    }
    // `kill_on_drop` matters here specifically: every `?` below abandons
    // this child, and without it a failed probe would leave a sleeping shell
    // behind for the rest of the supervisor's life.
    let mut child = cmd
        .arg(format!("--unit={unit}"))
        .arg("--")
        .arg("/bin/sh")
        .arg("-c")
        .arg("sleep 30")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("running {}", systemd_run.display()))?;

    let result = async {
        // `systemd-run --scope` execs the probe shell in place, so while the
        // scope exists the child is still running. A child that exits first
        // means the scope could not be started (the manager refused it, or
        // `systemd-run` failed outright): that is an answer now, not after
        // the rest of [`PROBE_TIMEOUT`] spent polling for a unit that will
        // never appear.
        tokio::select! {
            visible = wait_for_unit(systemctl, &unit, true) => {
                visible.context("the probe scope never became visible to the user manager")?;
            }
            exited = child.wait() => {
                let status = exited.with_context(|| format!("waiting for {}", systemd_run.display()))?;
                anyhow::bail!(
                    "{} exited ({status}) before the probe scope became visible to the user manager",
                    systemd_run.display()
                );
            }
        }
        let killed = run_with_timeout(
            tokio::process::Command::new(systemctl)
                .arg("--user")
                .arg("kill")
                .arg("--signal=SIGKILL")
                .arg(&unit),
        )
        .await
        .context("killing the probe scope")?;
        if !killed.status.success() {
            anyhow::bail!(
                "systemctl --user kill on the probe scope exited {:?}: {}",
                killed.status.code(),
                String::from_utf8_lossy(&killed.stderr).trim()
            );
        }
        wait_for_unit(systemctl, &unit, false)
            .await
            .context("the probe scope was killed but never went away")
    }
    .await;

    // Reaped either way: on success the kill already ended it, and on failure
    // this is what actually stops it.
    let _ = child.kill().await;
    let _ = child.wait().await;
    result
}

/// Poll `systemctl show` until `unit`'s existence matches `want`.
///
/// Unbounded on purpose: [`probe_systemd`]'s own [`PROBE_TIMEOUT`] bounds the
/// whole sequence, and a second bound per step would only be a second number
/// to keep in agreement with the first.
async fn wait_for_unit(systemctl: &Path, unit: &str, want: bool) -> anyhow::Result<()> {
    loop {
        let out = run_with_timeout(
            tokio::process::Command::new(systemctl)
                .arg("--user")
                .arg("show")
                .arg("-p")
                .arg("LoadState")
                .arg("--value")
                .arg(unit),
        )
        .await?;
        if !out.status.success() {
            anyhow::bail!(
                "systemctl --user show exited {:?}: {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        if (String::from_utf8_lossy(&out.stdout).trim() != "not-found") == want {
            return Ok(());
        }
        tokio::time::sleep(UNIT_POLL_INTERVAL).await;
    }
}

/// The error a [`Mode::Fake`] that has died gives in place of an answer,
/// with a real time-out's cause when it stands for one.
#[cfg(test)]
fn fake_answer(questions_fail: &std::sync::Mutex<Option<NoManager>>) -> anyhow::Result<()> {
    match *questions_fail.lock().unwrap() {
        None => Ok(()),
        Some(NoManager::TimedOut) => {
            Err(anyhow::Error::new(QueryTimedOut)).context("asking the fake user manager")
        }
        Some(_) => anyhow::bail!("the fake user manager has died"),
    }
}

/// Run `cmd` to completion under [`SYSTEMCTL_TIMEOUT`] and
/// [`SYSTEMCTL_OUTPUT_CAP`], killing it and erroring out past either bound.
///
/// Every QUERY into the user manager goes through here: a wedged manager must
/// not be able to hang a stop, and `Command::output` on its own has no bound
/// at all. The launch wrapper deliberately does not (see
/// [`SYSTEMCTL_TIMEOUT`]).
///
/// The timeout branch's error carries the [`QueryTimedOut`] marker rather
/// than being an anonymous string: [`probe_round_trip`] needs to tell "this
/// query merely took too long" apart from every other failure shape, and it
/// can only do that by downcasting for something more specific than text.
async fn run_with_timeout(
    cmd: &mut tokio::process::Command,
) -> anyhow::Result<std::process::Output> {
    use crate::bounded_command::{Ended, OutputCaps, run};
    // A bounded capture as well as a bounded wait: the answers read here are
    // a unit's properties and a short error line, and a manager that
    // printed without end must cost an error, not the supervisor's memory.
    const CAPS: OutputCaps = OutputCaps {
        stdout: SYSTEMCTL_OUTPUT_CAP,
        stderr: Some(SYSTEMCTL_OUTPUT_CAP),
    };
    match run(cmd, tokio::time::Instant::now() + SYSTEMCTL_TIMEOUT, CAPS)
        .await
        .context("running a systemd user-manager command")?
    {
        Ended::Exited(output) => Ok(output),
        // `QueryTimedOut` rather than a bare `anyhow::anyhow!`: its identity
        // (not just its text) is what lets `classify_probe_failure` tell a
        // timeout apart from every other failure shape further up the call
        // chain.
        Ended::TimedOut => Err(anyhow::Error::new(QueryTimedOut)),
        Ended::OutputOverCap => anyhow::bail!(
            "a systemd user-manager command wrote more than {SYSTEMCTL_OUTPUT_CAP} bytes of output"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// A byte-capped diagnostic must never invent membership from a PID
    /// prefix. Complete records survive, and truncation remains explicit even
    /// when the partial suffix contains no newline at all.
    #[test]
    fn process_snapshot_discards_a_pid_split_by_the_byte_cap() {
        let records = "8\n123456\n";
        let captured = &records[..4];
        assert_eq!(captured, "8\n12", "fixture cap cuts the second PID");
        assert_eq!(
            parse_process_snapshot(captured, true),
            Some((vec![8], true))
        );
        assert_eq!(parse_process_snapshot("12", true), Some((vec![], true)));
        assert_eq!(parse_process_snapshot("8\n", true), Some((vec![8], true)));
        assert_eq!(
            parse_process_snapshot(records, false),
            Some((vec![8, 123456], false))
        );
    }
    /// The program lookup skips a copy under a directory whose path is not
    /// valid UTF-8 and keeps walking, so junk early on the supervisor's
    /// `$PATH` cannot hide the ordinary copy; with only the unusable copy
    /// present, the tool counts as absent. Before this, the lookup returned
    /// the first copy regardless, and the launch command line then carried
    /// a mangled path to a file that does not exist, so every agent launch
    /// on the host failed while the systemd probe (which runs the real
    /// path) reported the manager usable.
    // APFS refuses to create a non-UTF-8 file name, the same reason the
    // non-UTF-8 working-directory test in `service/core.rs` is skipped there.
    #[cfg(not(target_os = "macos"))]
    #[farhelm_testtrace::test]
    fn program_lookup_skips_copies_under_non_utf8_directories() {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::PermissionsExt;

        // Write an executable stub named `name` into `dir`, creating `dir`.
        let plant_executable = |dir: &Path, name: &str| {
            std::fs::create_dir_all(dir).unwrap();
            let file = dir.join(name);
            std::fs::write(&file, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        };

        let root = tempfile::tempdir().unwrap();
        let bad = root.path().join(std::ffi::OsStr::from_bytes(b"bad-\xff"));
        let good = root.path().join("good");
        plant_executable(&bad, "systemd-run");
        plant_executable(&good, "systemd-run");

        let both = std::env::join_paths([&bad, &good]).unwrap();
        assert_eq!(
            resolve_program_in("systemd-run", &both),
            Some(good.join("systemd-run")),
            "the lookup must pass over the non-UTF-8 directory and find the later copy"
        );

        let only_bad = std::env::join_paths([&bad]).unwrap();
        assert_eq!(
            resolve_program_in("systemd-run", &only_bad),
            None,
            "a copy reachable only through a non-UTF-8 path must count as absent"
        );
    }

    const UUID_A: &str = "2b1f0e4c-0000-4000-8000-000000000001";

    /// Unit names must be generation-scoped and may only ever be derived from
    /// a UUID-shaped id. Both halves are load-bearing: a name shared across
    /// generations would let a stop signal a PREVIOUS run's scope (the same
    /// class of bug the launch spec's generation suffix excludes), and any
    /// sanitizing of a non-UUID id would be non-injective — two live sessions
    /// could map onto one unit, so stopping one would kill the other's agent.
    /// Refusing is what makes that unconstructible.
    #[farhelm_testtrace::test]
    fn unit_names_are_generation_scoped_and_only_ever_derived_from_uuids() {
        assert_eq!(
            unit_name(UUID_A, 0).as_deref(),
            Some("farhelm-2b1f0e4c-0000-4000-8000-000000000001-0.scope")
        );
        assert_ne!(unit_name(UUID_A, 0), unit_name(UUID_A, 1));
        // Everything that is not the exact shape `new_session_identity` mints
        // gets no name rather than one that might collide.
        for bad in [
            "s1",
            "a/b c@d",
            "2B1F0E4C-0000-4000-8000-000000000001",
            "{2b1f0e4c-0000-4000-8000-000000000001}",
            "2b1f0e4c00004000800000000000001",
            "2b1f0e4c-0000-4000-8000-000000000001-extra",
            "",
        ] {
            assert_eq!(unit_name(bad, 0), None, "{bad:?} must not name a unit");
        }
    }

    /// A tab's unit name must be keyed by BOTH ids and must refuse either
    /// one that is not the shape this supervisor mints.
    ///
    /// The tab id is the half that matters most, and for a reason the
    /// session id does not share: it is read back from markers other
    /// processes can write (a process's `FARHELM_TAB_ID`). A name
    /// derived from an attacker-chosen (or merely corrupted) marker would aim a `systemctl kill` at whatever unit that marker
    /// spelled. Refusing is what makes that unconstructible, exactly as
    /// for [`unit_name`].
    #[farhelm_testtrace::test]
    fn tab_unit_names_are_keyed_by_both_ids_and_refuse_anything_else() {
        const UUID_B: &str = "9c3d5a71-0000-4000-8000-0000000000ff";
        assert_eq!(
            tab_unit_name(UUID_A, UUID_B).as_deref(),
            Some(
                "farhelm-2b1f0e4c-0000-4000-8000-000000000001-tab-\
                 9c3d5a71-0000-4000-8000-0000000000ff.scope"
            )
        );
        // Two tabs of one session, and one tab id under two sessions, must
        // all be distinct names — a collision either way would have one
        // close kill another terminal's processes.
        assert_ne!(tab_unit_name(UUID_A, UUID_B), tab_unit_name(UUID_A, UUID_A));
        assert_ne!(tab_unit_name(UUID_A, UUID_B), tab_unit_name(UUID_B, UUID_B));
        // Disjoint from the LAUNCH namespace: a generation is always
        // digits, so no launch unit can spell `-tab-`.
        assert_ne!(tab_unit_name(UUID_A, UUID_B), unit_name(UUID_A, 0));
        for bad in ["", "not-a-uuid", "../../etc", "9c3d5a71 0000 4000 8000"] {
            assert_eq!(
                tab_unit_name(UUID_A, bad),
                None,
                "tab id {bad:?} must not name a unit"
            );
            assert_eq!(
                tab_unit_name(bad, UUID_B),
                None,
                "session id {bad:?} must not name a unit"
            );
        }
    }

    /// Real UUIDs from the real minter must always be nameable — the other
    /// direction of the invariant above, and the one whose failure would
    /// silently disable the whole feature rather than announce itself.
    #[farhelm_testtrace::test]
    fn every_minted_session_id_can_name_a_unit() {
        for _ in 0..64 {
            let id = uuid::Uuid::new_v4().to_string();
            assert!(unit_name(&id, 0).is_some(), "{id} must name a unit");
        }
    }

    /// A disabled manager must be inert in every direction: unavailable, no
    /// unit ever exists, no prefix, and a kill through it is an error rather
    /// than a silent success. This is the shape CI's whole fallback proof
    /// rests on — if `disabled()` ever reported a unit as existing, the
    /// fallback tests would start exercising the scope path without saying so.
    #[farhelm_testtrace::test]
    async fn a_disabled_manager_reports_nothing_and_refuses_to_kill() {
        let scopes = ScopeManager::disabled();
        assert!(!scopes.available().await);
        assert!(!scopes.exists("farhelm-x-0.scope").await.unwrap());
        assert_eq!(scopes.launch_prefix("farhelm-x-0.scope").await, Ok(None));
        assert!(scopes.kill("farhelm-x-0.scope", "SIGTERM").await.is_err());
        assert_eq!(scopes.reprobe().await, Err(NoManager::NoScopes));
        assert_eq!(scopes.require().await, Ok(false));
    }

    /// The production manager asks systemd on Linux, whatever this machine's
    /// user manager is like, and nothing at all elsewhere.
    ///
    /// Why: "no scopes here" and "no usable manager" lead to opposite answers.
    /// If a Linux host without `systemctl` were taken for a platform without
    /// scopes, a Delete there would skip a recorded scope without a word.
    #[test]
    fn the_production_manager_is_chosen_by_platform() {
        assert_eq!(
            ScopeManager::for_platform().is_disabled(),
            !cfg!(target_os = "linux")
        );
    }

    /// Record every operation a fake reports, for a test that counts probes.
    fn recorded_ops() -> (Arc<std::sync::Mutex<Vec<ScopeOp>>>, ScopeOpSink) {
        let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let ops = Arc::clone(&ops);
            Arc::new(move |op: &ScopeOp| ops.lock().unwrap().push(op.clone())) as ScopeOpSink
        };
        (ops, sink)
    }

    /// The availability verdict is cached, which PLAN_M3.md item 10 asks for
    /// explicitly ("probe once, cache"). Pinned through the fake's sink
    /// because caching is otherwise invisible: a second probe would return the
    /// same answer and look identical.
    #[farhelm_testtrace::test]
    async fn availability_is_probed_at_most_once() {
        let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let ops = Arc::clone(&ops);
            Arc::new(move |op: &ScopeOp| ops.lock().unwrap().push(op.clone())) as ScopeOpSink
        };
        let scopes = ScopeManager::fake(true, sink);
        assert!(scopes.available().await);
        assert!(scopes.available().await);
        assert!(scopes.available().await);
        assert_eq!(*ops.lock().unwrap(), vec![ScopeOp::Probe]);
    }

    /// A probe whose caller is cancelled mid-probe does not leave the
    /// verdict stuck: the next caller probes again and gets an answer.
    ///
    /// Why it matters: the probe publishes `Probing` and can take seconds,
    /// and restart's reap runs on a connection task that is aborted when the
    /// client goes away. A cancelled probe that left `Probing` in place parked
    /// every later stop, delete, restart and scoped create forever. Spec: the
    /// previous verdict is restored and waiters are woken.
    #[farhelm_testtrace::test]
    async fn a_cancelled_probe_restores_the_verdict_for_the_next_caller() {
        let probes = Arc::new(tokio::sync::Notify::new());
        let sink = {
            let probes = Arc::clone(&probes);
            Arc::new(move |op: &ScopeOp| {
                if matches!(op, ScopeOp::Probe) {
                    probes.notify_one();
                }
            }) as ScopeOpSink
        };
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let scopes = Arc::new(ScopeManager::fake_with_probe_gate(
            vec![true, true],
            Arc::clone(&gate),
            sink,
        ));

        let owner = tokio::spawn({
            let scopes = Arc::clone(&scopes);
            async move { scopes.available().await }
        });
        tokio::time::timeout(std::time::Duration::from_secs(5), probes.notified())
            .await
            .expect("fixture premise: the first caller owns an in-flight probe");
        owner.abort();
        assert!(
            owner
                .await
                .expect_err("the owner was aborted")
                .is_cancelled(),
            "fixture premise: the probe owner was cancelled, not finished"
        );

        gate.add_permits(1);
        let answer = tokio::time::timeout(std::time::Duration::from_secs(5), scopes.available())
            .await
            .expect("a caller after a cancelled probe must not wait forever");
        assert!(answer, "the next caller probes again and gets the answer");
    }

    /// Teardown asks again after a definite negative, and a manager that has
    /// come back is used and remembered.
    ///
    /// Why: a check that failed once, during start-up say, must not make a
    /// later Delete pass over a scope. The sink is the observable that
    /// matters, since availability alone cannot tell a fresh probe from a
    /// cached answer.
    #[farhelm_testtrace::test]
    async fn teardown_reprobes_a_negative_verdict_and_can_find_the_manager_usable() {
        let (ops, sink) = recorded_ops();
        let scopes = ScopeManager::fake_reprobing(false, true, sink);

        assert!(
            !scopes.available().await,
            "the first probe must stay negative"
        );
        assert_eq!(
            scopes.reprobe().await,
            Ok(()),
            "the re-probe must use its fresh answer"
        );
        assert!(
            scopes.available().await,
            "a positive re-probe must be cached"
        );
        assert_eq!(
            *ops.lock().unwrap(),
            vec![ScopeOp::Probe, ScopeOp::Probe],
            "one probe for the first question, one for the teardown"
        );
    }

    /// Every teardown asks again after a definite negative, however often the
    /// answer was "no" before; `available()` in between does not.
    ///
    /// Why: a second negative used to be final for the supervisor's life, so
    /// a host whose manager was fixed later kept refusing or skipping scopes
    /// until Farhelm restarted.
    #[farhelm_testtrace::test]
    async fn a_negative_verdict_is_never_final_for_teardown() {
        let (ops, sink) = recorded_ops();
        let scopes = ScopeManager::fake_probing(
            vec![
                FakeProbe::Absent,
                FakeProbe::Absent,
                FakeProbe::Absent,
                FakeProbe::Usable,
            ],
            sink,
        );

        assert!(!scopes.available().await);
        assert_eq!(scopes.reprobe().await, Err(NoManager::Unusable));
        assert!(
            !scopes.available().await,
            "`available()` uses the cached answer"
        );
        assert_eq!(scopes.reprobe().await, Err(NoManager::Unusable));
        assert_eq!(ops.lock().unwrap().len(), 3, "one probe per teardown");
        assert_eq!(scopes.reprobe().await, Ok(()));
    }

    /// Teardowns that overlap share one probe, and a teardown whose shared
    /// probe is cancelled asks for itself.
    ///
    /// Why: a probe can take 15 seconds on a slow host, so ten Deletes at
    /// once must not queue ten of them. The cancelled case is the other edge:
    /// restoring the old negative is not an answer to the waiter's question,
    /// and taking it for one would skip the very check this exists for.
    #[farhelm_testtrace::test]
    async fn overlapping_teardowns_share_a_probe_but_not_a_cancelled_one() {
        for cancelled in [false, true] {
            let (ops, sink) = recorded_ops();
            let gate = Arc::new(tokio::sync::Semaphore::new(1));
            let scopes = Arc::new(ScopeManager::fake_with_probe_gate(
                vec![false, false],
                Arc::clone(&gate),
                sink,
            ));
            assert!(
                !scopes.available().await,
                "fixture premise: a cached negative"
            );
            let teardown = || {
                let scopes = Arc::clone(&scopes);
                tokio::spawn(async move { scopes.reprobe().await })
            };
            let probes = || ops.lock().unwrap().len();
            let owner = teardown();
            tokio::time::timeout(Duration::from_secs(5), async {
                while probes() < 2 {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .expect("fixture premise: the first teardown's probe is in flight");
            // The test runtime has one thread, so a yield runs the waiter up
            // to its park on the probe in flight.
            let waiter = teardown();
            tokio::task::yield_now().await;
            assert!(
                !waiter.is_finished() && probes() == 2,
                "fixture premise: the second teardown waits for the first one's probe"
            );

            if cancelled {
                owner.abort();
                assert!(owner.await.expect_err("aborted").is_cancelled());
            }
            gate.add_permits(2);
            let waited = tokio::time::timeout(Duration::from_secs(5), waiter)
                .await
                .expect("the waiter must get an answer")
                .expect("the waiter must not panic");
            // The answer is "no" either way, so only the count says whose
            // probe it came from.
            assert_eq!(waited, Err(NoManager::Unusable));
            assert_eq!(probes(), if cancelled { 3 } else { 2 });
        }
    }

    /// A probe that runs out of time is not an answer: teardown callers
    /// within the re-probe interval do not probe again, and the first one
    /// after it does, with its answer cached.
    ///
    /// Why: a timeout used to be cached as "no manager" for the whole
    /// supervisor lifetime, so a manager that was merely busy once was never
    /// asked again until a restart. The interval is what keeps a manager
    /// that keeps timing out from costing every Stop, Delete and tab close a
    /// probe (R-EJ80N). Launches do not wait it out; see
    /// `a_start_reprobes_any_negative_at_once_and_teardown_shares_the_answer`.
    #[farhelm_testtrace::test]
    async fn a_timed_out_probe_is_retried_after_the_interval_not_cached() {
        tokio::time::pause();
        let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let ops = Arc::clone(&ops);
            Arc::new(move |op: &ScopeOp| ops.lock().unwrap().push(op.clone())) as ScopeOpSink
        };
        let scopes = ScopeManager::fake_probing(vec![FakeProbe::TimedOut, FakeProbe::Usable], sink);

        assert_eq!(scopes.reprobe().await, Err(NoManager::TimedOut));
        tokio::time::advance(TIMED_OUT_REPROBE_INTERVAL / 2).await;
        assert_eq!(
            scopes.reprobe().await,
            Err(NoManager::TimedOut),
            "within the interval, teardown refuses without probing"
        );
        assert_eq!(*ops.lock().unwrap(), vec![ScopeOp::Probe]);
        tokio::time::advance(TIMED_OUT_REPROBE_INTERVAL).await;
        assert_eq!(
            scopes.reprobe().await,
            Ok(()),
            "the first teardown after the interval probes and uses the answer"
        );
        assert_eq!(scopes.reprobe().await, Ok(()), "and the answer is cached");
        assert_eq!(*ops.lock().unwrap(), vec![ScopeOp::Probe, ScopeOp::Probe]);
    }

    /// A definite negative after a timeout is cached for `available()` like any
    /// other, however long ago it was found, and teardown asks about it again.
    ///
    /// Why: the timeout path must not bypass the rules for a definite "no".
    /// The minute belongs to time-outs only, so it must neither hold a
    /// teardown back here nor expire this answer for `available()`.
    #[farhelm_testtrace::test]
    async fn a_definite_negative_after_a_timeout_follows_the_negative_rules() {
        tokio::time::pause();
        let (ops, sink) = recorded_ops();
        let scopes = ScopeManager::fake_probing(
            vec![FakeProbe::TimedOut, FakeProbe::Absent, FakeProbe::Usable],
            sink,
        );

        assert!(!scopes.available().await);
        tokio::time::advance(TIMED_OUT_REPROBE_INTERVAL).await;
        assert!(
            !scopes.available().await,
            "the retried probe finds no manager"
        );
        tokio::time::advance(TIMED_OUT_REPROBE_INTERVAL).await;
        assert!(
            !scopes.available().await,
            "a definite negative is cached, however long ago it was found"
        );
        assert_eq!(ops.lock().unwrap().len(), 2);
        assert_eq!(scopes.reprobe().await, Ok(()), "teardown asks again");
        assert_eq!(ops.lock().unwrap().len(), 3);
    }

    /// A `systemd-run` that exits before its scope appears fails the probe at
    /// once, rather than after the rest of the probe's time limit.
    ///
    /// Why: `systemd-run --scope` execs its command in place, so a child
    /// that exits first means the scope was never started. The probe used
    /// to poll `systemctl show` for a unit that could not appear until
    /// [`PROBE_TIMEOUT`] ran out, spending the whole budget and then
    /// reporting a timeout instead of the refusal it actually got. The fake
    /// `systemctl` here always answers "not-found", so only the exit race
    /// can end this probe early.
    #[farhelm_testtrace::test]
    async fn a_systemd_run_that_exits_early_fails_the_probe_without_waiting() {
        use std::os::unix::fs::PermissionsExt;
        let dir = farhelm_teststate::tempdir().expect("scratch dir");
        let script = |name: &str, body: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write fake");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                .expect("chmod fake");
            path
        };
        let systemd_run = script("systemd-run", "echo refused >&2; exit 3");
        let systemctl = script("systemctl", "echo not-found");

        let started = std::time::Instant::now();
        let error =
            tokio::time::timeout(PROBE_TIMEOUT, probe_once(&systemd_run, &systemctl, false))
                .await
                .expect("the probe must end on the exit, not run into its time limit")
                .expect_err("a scope that never started is a failed probe");
        assert!(
            format!("{error:#}").contains("before the probe scope became visible"),
            "the failure must say the scope never started: {error:#}"
        );
        assert_eq!(
            classify_probe_failure(&error),
            ProbeFailureShape::Error,
            "an exit is a definite answer, not a timeout"
        );
        assert!(
            started.elapsed() < SYSTEMCTL_TIMEOUT,
            "the probe must not wait out a query budget: {:?}",
            started.elapsed()
        );
    }

    /// Teardown waits out the minute after a time-out without probing, a new
    /// time-out starts a new minute, and a definite "no" ends the wait.
    ///
    /// Why: probing for every teardown would cost each of them up to 15
    /// seconds while the manager stays slow (R-EJ80N). The answer has to say
    /// which "no" it is throughout, because Delete refuses after a time-out
    /// and may go ahead after a definite one.
    #[farhelm_testtrace::test]
    async fn a_new_timeout_restarts_teardowns_wait_and_a_definite_negative_ends_it() {
        tokio::time::pause();
        let (ops, sink) = recorded_ops();
        let scopes = ScopeManager::fake_probing(
            vec![
                FakeProbe::TimedOut,
                FakeProbe::TimedOut,
                FakeProbe::Absent,
                FakeProbe::Usable,
            ],
            sink,
        );
        let half = TIMED_OUT_REPROBE_INTERVAL / 2;

        assert_eq!(scopes.reprobe().await, Err(NoManager::TimedOut));
        tokio::time::advance(half).await;
        assert_eq!(scopes.reprobe().await, Err(NoManager::TimedOut));
        assert_eq!(ops.lock().unwrap().len(), 1, "no probe within the minute");

        tokio::time::advance(half).await;
        assert_eq!(scopes.reprobe().await, Err(NoManager::TimedOut));
        assert_eq!(ops.lock().unwrap().len(), 2, "the minute is over");
        tokio::time::advance(half).await;
        assert_eq!(scopes.reprobe().await, Err(NoManager::TimedOut));
        assert_eq!(ops.lock().unwrap().len(), 2, "and a new one has started");

        tokio::time::advance(half).await;
        assert_eq!(scopes.reprobe().await, Err(NoManager::Unusable));
        assert_eq!(
            scopes.reprobe().await,
            Ok(()),
            "after a definite negative there is nothing to wait out"
        );
        assert_eq!(ops.lock().unwrap().len(), 4);
    }

    /// What is about to be started asks again after any "no", even within the
    /// minute after a time-out. A new time-out starts teardown's minute
    /// again, and a usable manager ends it.
    ///
    /// Why: a user who has just fixed the manager tries again at once, and a
    /// cached answer would tell them it still isn't working (R-YR8KD). The
    /// teardown side shows that the two share one verdict (R-EJ80N).
    #[farhelm_testtrace::test]
    async fn a_start_reprobes_any_negative_at_once_and_teardown_shares_the_answer() {
        tokio::time::pause();
        let (ops, sink) = recorded_ops();
        let scopes = ScopeManager::fake_probing(
            vec![
                FakeProbe::Absent,
                FakeProbe::TimedOut,
                FakeProbe::TimedOut,
                FakeProbe::Usable,
            ],
            sink,
        );
        let probes = || ops.lock().unwrap().len();
        let most = TIMED_OUT_REPROBE_INTERVAL * 3 / 4;

        assert_eq!(scopes.require().await, Err(NoManager::Unusable));
        assert_eq!(scopes.require().await, Err(NoManager::TimedOut));
        tokio::time::advance(most).await;
        assert_eq!(scopes.require().await, Err(NoManager::TimedOut));
        assert_eq!(probes(), 3, "each start probed for itself");

        tokio::time::advance(most).await;
        assert_eq!(scopes.reprobe().await, Err(NoManager::TimedOut));
        assert_eq!(probes(), 3, "teardown waits out the latest time-out");
        assert_eq!(scopes.require().await, Ok(true));
        assert_eq!(scopes.reprobe().await, Ok(()), "and its wait is over");
        assert_eq!(scopes.require().await, Ok(true));
        assert_eq!(probes(), 4, "a usable manager is not probed again");
    }

    /// A manager that died after its probe is noticed by the one question,
    /// which says how it failed, and believed again as soon as it answers.
    ///
    /// Why: the cached verdict goes on saying "usable", so nothing else would
    /// tell a Restart that it is about to stop an agent it cannot replace.
    #[farhelm_testtrace::test]
    async fn one_question_finds_a_manager_that_died_after_its_probe() {
        let scopes = ScopeManager::fake(true, Arc::new(|_| {}));
        assert_eq!(scopes.require().await, Ok(true));
        for gone in [NoManager::Unusable, NoManager::TimedOut] {
            scopes.fail_questions(Some(gone));
            assert_eq!(scopes.require().await, Ok(true), "the verdict is cached");
            assert_eq!(
                scopes.confirm_answering("farhelm-x-0.scope").await,
                Err(gone)
            );
            scopes.fail_questions(None);
            assert_eq!(
                scopes.confirm_answering("farhelm-x-0.scope").await,
                Ok(true)
            );
        }
    }

    /// A positive probe stays cached even if the manager dies later.
    /// Callers that need a fresh answer before taking action must use
    /// `confirm_answering` separately.
    #[farhelm_testtrace::test]
    async fn a_positive_verdict_is_never_reprobed() {
        let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let ops = Arc::clone(&ops);
            Arc::new(move |op: &ScopeOp| ops.lock().unwrap().push(op.clone())) as ScopeOpSink
        };
        let scopes = ScopeManager::fake_reprobing(true, false, sink);

        assert!(scopes.available().await);
        assert_eq!(scopes.reprobe().await, Ok(()));
        assert_eq!(*ops.lock().unwrap(), vec![ScopeOp::Probe]);
    }

    /// The launch glob may find prior generations, but it must not reach tab
    /// scopes. Both shapes share the session prefix, so this test exercises
    /// the fake's bracket-class matcher instead of merely comparing strings.
    #[farhelm_testtrace::test]
    async fn launch_scope_glob_refuses_bad_ids_and_excludes_tab_names() {
        let previous = unit_name(UUID_A, 3).expect("the fixture UUID names a launch scope");
        let tab = tab_unit_name(UUID_A, UUID_A).expect("the fixture UUIDs name a tab scope");
        let scopes = ScopeManager::fake_with_matching_units(
            true,
            vec![previous.clone(), tab],
            Arc::new(|_| {}),
        );
        let glob = launch_unit_glob(UUID_A).expect("the fixture UUID names a glob");

        assert_eq!(scopes.units_matching(&glob).await.unwrap(), vec![previous]);
        assert_eq!(launch_unit_glob("not-a-uuid"), None);
    }

    /// The wrapper's flags are the contract with the launch chain, and several
    /// are silently load-bearing (`--quiet` keeps the banner out of the user's
    /// terminal, `--collect` keeps dead units from accumulating, `--` stops
    /// flag parsing before the shim's argv, and the absolute path is what a
    /// hostile `$PATH` must not be able to redirect). Pinned as a whole
    /// against the REAL probe, so it also proves the prefix names a binary
    /// that actually exists.
    ///
    /// Skipped loudly without a user manager: there is nothing to probe, and
    /// asserting on a hand-built prefix would only test the test.
    #[farhelm_testtrace::test]
    async fn the_probed_launch_prefix_pins_every_load_bearing_flag() {
        let scopes = ScopeManager::for_platform();
        if !scopes.available().await {
            eprintln!(
                "SKIPPED the_probed_launch_prefix_pins_every_load_bearing_flag: no usable \
                 systemd user manager on this host"
            );
            return;
        }
        let prefix = scopes
            .launch_prefix("farhelm-x-0.scope")
            .await
            .expect("an available manager must yield a prefix")
            .expect("a platform with scopes wraps its launches");
        assert!(
            Path::new(&prefix[0]).is_absolute() && Path::new(&prefix[0]).exists(),
            "the prefix must name the probed binary by absolute path, got {:?}",
            prefix[0]
        );
        assert!(prefix[0].ends_with("systemd-run"));
        assert_eq!(&prefix[1..5], ["--user", "--scope", "--collect", "--quiet"]);
        assert_eq!(prefix[prefix.len() - 2], "--unit=farhelm-x-0.scope");
        assert_eq!(prefix[prefix.len() - 1], "--");
    }

    /// A successful bare scope says nothing about OOMPolicy. Have the stand-in accept
    /// only the property we need, then check a refusal as on an older manager.
    #[farhelm_testtrace::test]
    async fn oom_probe_needs_the_property_and_a_successful_exit() {
        use std::os::unix::fs::PermissionsExt;
        let dir = farhelm_teststate::tempdir().unwrap();
        let run = dir.path().join("systemd-run");
        std::fs::write(
            &run,
            "#!/bin/sh\n[ \"$5\" = --property=OOMPolicy=continue ]\n",
        )
        .unwrap();
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();
        let deadline = || tokio::time::Instant::now() + PROBE_TIMEOUT;
        assert!(probe_oom_continue(&run, deadline()).await);
        std::fs::write(&run, "#!/bin/sh\nexit 1\n").unwrap();
        assert!(!probe_oom_continue(&run, deadline()).await);
    }

    /// A missing scope property must not cost the launch its scope or dollar protection.
    /// Exercise both unit shapes with every combination, including those our host can't produce.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn session_and_tab_scopes_select_optional_settings_independently() {
        for expand_environment_flag in [false, true] {
            for oom_continue in [false, true] {
                let scopes = ScopeManager::for_platform();
                scopes.cache.lock().unwrap().verdict = Verdict::Usable(Arc::new(Tools {
                    systemd_run: "/usr/bin/systemd-run".into(),
                    systemctl: "/usr/bin/systemctl".into(),
                    expand_environment_flag,
                    oom_continue,
                }));
                for unit in [
                    unit_name(UUID_A, 1).unwrap(),
                    tab_unit_name(UUID_A, UUID_A).unwrap(),
                ] {
                    let prefix = scopes.launch_prefix(&unit).await.unwrap().unwrap();
                    let mut expected = vec![
                        "/usr/bin/systemd-run",
                        "--user",
                        "--scope",
                        "--collect",
                        "--quiet",
                    ];
                    if expand_environment_flag {
                        expected.push("--expand-environment=no");
                    }
                    if oom_continue {
                        expected.push("--property=OOMPolicy=continue");
                    }
                    let name = format!("--unit={unit}");
                    expected.extend([name.as_str(), "--"]);
                    assert_eq!(prefix, expected);
                }
            }
        }
    }

    /// A dollar sign in an argument must survive the wrapper. systemd ≥254
    /// expands `$`-references in a command's argv by default, so a perfectly
    /// legal working directory or agent path containing one would otherwise be
    /// mangled into something else — or into nothing at all, which is how a
    /// launch fails with no useful message.
    ///
    /// Run against the REAL binary because the whole question is what THIS
    /// systemd does with the flag; skipped loudly where there is none.
    #[farhelm_testtrace::test]
    async fn a_dollar_sign_in_an_argument_survives_the_wrapper() {
        let scopes = ScopeManager::for_platform();
        if !scopes.available().await {
            eprintln!(
                "SKIPPED a_dollar_sign_in_an_argument_survives_the_wrapper: no usable systemd \
                 user manager on this host"
            );
            return;
        }
        let unit = format!("{UNIT_PREFIX}test-{}.scope", uuid::Uuid::new_v4());
        let prefix = scopes
            .launch_prefix(&unit)
            .await
            .expect("a usable manager")
            .expect("prefix");
        let out = tokio::process::Command::new(&prefix[0])
            .args(&prefix[1..])
            .arg("/bin/sh")
            .arg("-c")
            .arg("printf %s \"$1\"")
            .arg("sh")
            .arg("/tmp/lit$HOME/x")
            .output()
            .await
            .expect("running the wrapped command");
        assert!(
            out.status.success(),
            "the wrapped command must run at all: {out:?}"
        );
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "/tmp/lit$HOME/x",
            "the wrapper must not expand a literal $ in an argument"
        );
    }

    /// The whole point of this fix: a per-query timeout must not trigger
    /// the `--expand-environment=no` fallback retry, because retrying
    /// spends what is left of `PROBE_TIMEOUT` against a manager that JUST
    /// proved itself slow, for strictly worse odds. Every other failure
    /// shape keeps retrying, unchanged from before this fix.
    #[farhelm_testtrace::test]
    fn only_a_timeout_shape_skips_the_flag_retry() {
        assert!(
            !should_retry_without_flag(ProbeFailureShape::Timeout),
            "a timeout must not spend remaining budget on a doomed retry"
        );
        assert!(
            should_retry_without_flag(ProbeFailureShape::Error),
            "a non-timeout failure must still get the flag-rejection retry"
        );
    }

    /// `classify_probe_failure` is what `probe_round_trip` actually calls to
    /// make the retry decision above, so its downcast has to survive being
    /// buried under the layers of `.context(...)` every real probe error
    /// picks up on the way out (`probe_once`'s "the probe scope never became
    /// visible..." and friends). A chain walk rather than a top-level check
    /// is what makes that survive.
    #[farhelm_testtrace::test]
    fn classifies_a_wrapped_timeout_marker_regardless_of_context_depth() {
        let bare = anyhow::Error::new(QueryTimedOut);
        assert_eq!(classify_probe_failure(&bare), ProbeFailureShape::Timeout);

        let wrapped = anyhow::Error::new(QueryTimedOut)
            .context("killing the probe scope")
            .context("the outer probe_once call");
        assert_eq!(
            classify_probe_failure(&wrapped),
            ProbeFailureShape::Timeout,
            "a timeout buried under unrelated context must still classify as Timeout"
        );

        let ordinary = anyhow::anyhow!("systemctl --user kill exited 1: unit not loaded")
            .context("killing the probe scope");
        assert_eq!(classify_probe_failure(&ordinary), ProbeFailureShape::Error);
    }

    /// `describe_probe_failure` drives the operator-facing log field, so its
    /// three labels each need their own pinned case: a lone timeout must
    /// read "timeout" even without a retry ever having been attempted, two
    /// failed attempts must read "retry_failed" (the scenario the flag retry
    /// exists for), and a single non-timeout failure defaults to "error".
    #[farhelm_testtrace::test]
    fn describes_each_probe_failure_shape_by_its_own_marker() {
        let lone_timeout =
            anyhow::Error::new(QueryTimedOut).context("the probe scope never became visible");
        assert_eq!(describe_probe_failure(&lone_timeout), "timeout");

        let both_failed = anyhow::Error::new(BothProbeAttemptsFailed(anyhow::anyhow!(
            "systemctl --user kill exited 1"
        )))
        .context("and the same probe with --expand-environment=no failed too (...)");
        assert_eq!(describe_probe_failure(&both_failed), "retry_failed");

        let lone_error = anyhow::anyhow!("running /usr/bin/systemd-run: permission denied");
        assert_eq!(describe_probe_failure(&lone_error), "error");
    }
}
