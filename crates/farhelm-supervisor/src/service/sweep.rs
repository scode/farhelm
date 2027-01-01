//! Process-tree sweep, reap, and systemd-scope-kill machinery.
//!
//! Everything here answers one question honestly: is anything still
//! running under a session (or one of its tabs) that a stop, restart, or
//! delete needs to be sure is gone before it reports success? The
//! confirmed systemd scope is the containment boundary where one exists.
//! Otherwise the portable process-table sweep finds descendants and
//! marked daemons, subject to the marker residuals below. A surviving
//! explicit root, an already-gone or unconfirmed scope, or incomplete target
//! discovery also requires that sweep. Migrated user-tmux jobs may survive. See
//! [`reap_process_tree`] for the shared decision every caller uses.
//!
//! "Portable" is now literal rather than aspirational. Every read of the
//! process table goes through [`crate::procs`] — `/proc` on Linux,
//! `sysctl` on macOS — and NOTHING in this module knows which. The PPID
//! closure, the marker union, start-time validation, the escalation, and
//! the confirmation are one implementation on both platforms. Only the
//! availability of confirmed scope containment changes which mechanism runs.

use super::core::{SessionEntry, Supervisor};
use super::launch_artifacts::stopped_before_start;
use crate::hosts::terminal::ProcessRoot;
use crate::procs::{self, ProcessState};
use crate::store::Transition;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;
use tracing::{debug, info, warn};

#[cfg(target_os = "linux")]
mod podman;

/// Keep the full ID with its display label through sorting and truncation.
/// A name alone can refer to different containers in different stores.
#[derive(Debug)]
struct PodmanFailure {
    label: String,
    id: String,
}

impl PodmanFailure {
    /// Keep the label short when discovery already used the ID as the name.
    #[cfg(any(target_os = "linux", test))]
    fn new(name: &str, id: String) -> Self {
        let label = if name == id {
            id.clone()
        } else {
            format!("{name} ({id})")
        };
        Self { label, id }
    }
}

/// Podman failures are advisory even when the ordinary process reap
/// succeeds. Keep the same report on a reap error so a lifecycle caller
/// can warn the user about both failures.
#[derive(Debug)]
pub(crate) struct Reaped {
    podman_failures: Vec<PodmanFailure>,
}

impl Reaped {
    /// Read the advisory outcome without changing the caller's existing
    /// treatment of process-cleanup errors.
    pub(crate) fn from_result(result: &anyhow::Result<Self>) -> Option<&Self> {
        match result {
            Ok(report) => Some(report),
            Err(error) => Self::from_error(error),
        }
    }

    fn from_error(error: &anyhow::Error) -> Option<&Self> {
        error.downcast_ref::<ReapError>().map(|e| &e.reaped)
    }

    /// Both the warning and Copy use this prefix of the sorted report.
    fn named_containers(&self) -> &[PodmanFailure] {
        let shown = self
            .podman_failures
            .len()
            .min(farhelm_proto::PODMAN_NOTICE_LIMIT);
        &self.podman_failures[..shown]
    }

    /// Copy only the containers the user can see, in display order (R-1E79V).
    pub(crate) fn podman_container_ids(&self) -> Vec<String> {
        self.named_containers()
            .iter()
            .map(|failure| failure.id.clone())
            .collect()
    }

    /// Use the original storage settings and full IDs because a session
    /// can use several private Podman stores with colliding names.
    pub(crate) fn podman_notice(&self) -> Option<String> {
        if self.podman_failures.is_empty() {
            return None;
        }
        let named = self.named_containers();
        let mut containers = named
            .iter()
            .map(|failure| failure.label.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        if self.podman_failures.len() > named.len() {
            containers.push_str(&format!(
                " and {} more",
                self.podman_failures.len() - named.len()
            ));
        }
        Some(format!(
            "Farhelm could not confirm that Podman stopped {containers}, so they may still be \
             running. Check them with podman ps -a on the session's host, adding the storage options \
             the agent used if it chose its own, and remove any you no longer need with podman rm -f \
             and the container's ID."
        ))
    }
}

impl std::fmt::Display for Reaped {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            output,
            "Podman cleanup was incomplete for {} container(s)",
            self.podman_failures.len()
        )
    }
}

/// Keep the process error as the source so Stop, Restart and tab close
/// still show the count followed by the reason the cleanup failed. Delete
/// needs both values independently, even when it can recover from the error.
#[derive(Debug)]
struct ReapError {
    reaped: Reaped,
    cause: anyhow::Error,
}

impl std::fmt::Display for ReapError {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.reaped.fmt(output)
    }
}

impl std::error::Error for ReapError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.cause.as_ref())
    }
}

/// Split off the report before Delete looks for an [`OutOfReach`].
/// anyhow's downcast doesn't follow an arbitrary error's source.
pub(super) fn take_reaped(result: anyhow::Result<Reaped>) -> (Option<Reaped>, anyhow::Result<()>) {
    match result {
        Ok(report) => (Some(report), Ok(())),
        Err(error) => match error.downcast::<ReapError>() {
            Ok(error) => (Some(error.reaped), Err(error.cause)),
            Err(error) => (None, Err(error)),
        },
    }
}

/// The error of a sweep whose only fault is that processes of other users
/// are still running: `sudo`, say, and what runs as root below it.
///
/// This user may not signal them, so trying again changes nothing until
/// somebody ends them on the host, which is what the message says. Every
/// caller treats it as the unconfirmed cleanup it is (R-A2RY0), except
/// Delete: the end of the session's terminal, which comes after its sweep,
/// normally ends such a program too, so Delete goes on and asks
/// [`Self::confirm_gone`] afterwards. A sweep with any other fault never
/// returns this type. A scope confirmed still loaded may be waiting for
/// these same processes. Delete must confirm its retirement too (R-6NT3B).
#[derive(Debug)]
pub(crate) struct OutOfReach {
    /// The survivors, pid to start time; never empty. Ordered, so that the
    /// message reads the same each time.
    survivors: BTreeMap<u32, u64>,
    blocked_scopes: Vec<String>,
}

impl OutOfReach {
    /// `None` when nothing survived.
    pub(crate) fn new(survivors: impl IntoIterator<Item = (u32, u64)>) -> Option<Self> {
        let survivors: BTreeMap<_, _> = survivors.into_iter().collect();
        (!survivors.is_empty()).then_some(Self {
            survivors,
            blocked_scopes: Vec::new(),
        })
    }

    /// After the hosts end, allow these processes and any blocked scopes
    /// one [`KILL_GRACE`]. Processes that still run are the error again,
    /// and one that cannot be read counts as unconfirmed, never as gone
    /// (R-TMNM3).
    ///
    /// The bound is the polite grace, not the shorter wait after a SIGKILL:
    /// the kernel refused every signal of the sweep, so the hangup from the
    /// ending terminal is the first one that reaches such a program.
    pub(crate) async fn confirm_gone(
        &self,
        scopes: &crate::scope::ScopeManager,
    ) -> anyhow::Result<()> {
        let deadline = tokio::time::Instant::now() + KILL_GRACE;
        let found = self
            .survivors
            .iter()
            .map(|(&pid, &start)| (pid, start))
            .collect();
        // The terminal hung up once for all of them. A slow manager
        // must neither multiply that grace nor hide a surviving process.
        let ((remaining, errors), retired) = tokio::join!(
            poll_until_deadline(&found, deadline),
            self.confirm_retirement(scopes, deadline)
        );
        if !errors.is_empty() {
            anyhow::bail!(
                "checking other users' processes hit {}",
                summarize_errors(&errors)
            );
        }
        match Self::new(remaining) {
            Some(still_running) => Err(still_running.into()),
            None => retired,
        }
    }

    /// The last signal here was the terminal hangup. Use the remaining
    /// shared grace even for a manager that stops answering mid-query.
    async fn confirm_retirement(
        &self,
        scopes: &crate::scope::ScopeManager,
        deadline: tokio::time::Instant,
    ) -> anyhow::Result<()> {
        let mut pending: Vec<_> = self.blocked_scopes.iter().collect();
        while !pending.is_empty() {
            let mut unresolved = Vec::new();
            for unit in pending {
                let reason = match tokio::time::timeout_at(deadline, scopes.exists(unit)).await {
                    Ok(Ok(false)) => continue,
                    Ok(Ok(true)) => SweepDiagnostic::with_advice(
                        format!("systemd scope {unit} is still loaded after shutdown"),
                        format!(
                            "Check `systemctl --user status {unit}` on the host, end any remaining processes, and try again."
                        ),
                    ),
                    Ok(Err(error)) => SweepDiagnostic::with_advice(
                        format!("couldn't check systemd scope {unit} after shutdown ({error:#})"),
                        "Check `systemctl --user status` on the host and try again.",
                    ),
                    Err(_) => {
                        return Err(SweepDiagnostic::with_advice(
                            format!("timed out checking systemd scope {unit} after shutdown"),
                            "Try again.",
                        ));
                    }
                };
                unresolved.push((unit, reason));
            }
            if unresolved.is_empty() {
                break;
            }
            // Retry transient errors too. Preserve the final answer when
            // another poll would only start at an expired deadline.
            let next = tokio::time::Instant::now() + SCOPE_GRACE_POLL;
            if next < deadline {
                tokio::time::sleep_until(next).await;
            }
            if next >= deadline || tokio::time::Instant::now() >= deadline {
                return Err(unresolved.remove(0).1);
            }
            pending = unresolved.into_iter().map(|(unit, _)| unit).collect();
        }
        Ok(())
    }
}

/// The process IDs still matter after the seal, even though there's
/// no point asking the user to end the processes by hand.
struct SurvivorEvidence<'a>(&'a OutOfReach);

impl std::fmt::Display for SurvivorEvidence<'_> {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0.blocked_scopes.as_slice() {
            [] => {}
            [unit] => write!(output, "systemd scope {unit} is still loaded, and ")?,
            units => write!(
                output,
                "systemd scopes {} are still loaded, and ",
                units.join(", ")
            )?,
        }
        let pids: Vec<String> = self
            .0
            .survivors
            .keys()
            .take(MAX_REPORTED_ERRORS)
            .map(u32::to_string)
            .collect();
        match (pids.as_slice(), self.0.survivors.len() - pids.len()) {
            ([only], 0) => write!(
                output,
                "process {only} runs as another user, for example through sudo, so Farhelm can't stop it"
            ),
            (_, omitted) => {
                write!(output, "processes {}", pids.join(", "))?;
                if omitted > 0 {
                    write!(output, " and {omitted} more")?;
                }
                output.write_str(
                    " run as another user, for example through sudo, so Farhelm can't stop them",
                )
            }
        }
    }
}

impl std::fmt::Display for OutOfReach {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let object = if self.survivors.len() == 1 {
            "it"
        } else {
            "them"
        };
        write!(
            output,
            "{}. End {object} in a terminal on that host, then try again.",
            SurvivorEvidence(self)
        )
    }
}

impl std::error::Error for OutOfReach {}

/// Keep both bounded reports when aggregating would otherwise bury a
/// remedy inside the evidence. Neither is an OutOfReach verdict, so
/// Delete cannot recover from a partial failure (R-6NT3B).
#[derive(Debug, thiserror::Error)]
#[error("{ordinary}")]
struct SweepDiagnostic {
    ordinary: String,
    evidence: String,
}

impl SweepDiagnostic {
    /// Keep the ordinary remedy out of the evidence when a blocked
    /// scope fails its last check after the session's hosts end.
    fn with_advice(evidence: String, advice: impl std::fmt::Display) -> anyhow::Error {
        Self {
            ordinary: format!("{evidence}. {advice}"),
            evidence,
        }
        .into()
    }
}

/// Upper bound on the wait between `SIGTERM` and the SIGSTOP-quiesce step
/// in [`kill_process_tree`], and between `SIGTERM` and `SIGKILL` in
/// [`kill_scope`]. An upper bound, not a duration: both waits poll their
/// oracle (every signalled pid confirmed gone; the scope unit retired) and
/// end the moment it answers, so a well-behaved agent that exits on
/// SIGTERM costs a stop only as long as its own shutdown takes, and only
/// an agent that ignores SIGTERM pays the whole window. That is what makes
/// the window affordable at all: it is the time an MCP or dev-server child
/// gets to run its shutdown hooks, and it is paid only by processes that
/// use it. On the process-tree side the wait ends only when EVERY
/// signalled pid is gone, never when the root alone is: the grace is owed
/// to each process that received the SIGTERM, and a child still in its
/// shutdown hooks when its parent exits would otherwise be frozen and
/// killed mid-exit by the quiesce step that follows.
///
/// Five seconds, up from the half-second the fixed sleep could afford:
/// claude does not finish its own SIGTERM handling within half a second,
/// so with the shorter bound nearly every delete of a claude session
/// reached the SIGKILL — and, on systemd 255, the exit-status quirk that
/// rides on it (see [`kill_scope`]). A polite exit still ends the wait
/// at once; only an agent that ignores SIGTERM pays the full five.
const KILL_GRACE: Duration = Duration::from_secs(5);

/// Bounds how many SIGSTOP-and-re-enumerate rounds
/// [`kill_process_tree`]'s quiesce fixpoint runs before giving up on
/// convergence. Stopped processes cannot fork, so each round can only
/// discover pids that forked in the brief window before THIS round's
/// SIGSTOP landed; the set shrinks fast in practice, and this cap is a
/// backstop against a pathological fork storm rather than an expected
/// ceiling — exhausting it without converging is itself a reported sweep
/// failure (see that function's docs), not a silent "close enough".
///
/// Other users' processes refuse the SIGSTOP and may go on forking: a build
/// or a package installation under `sudo` can show new ones in every round.
/// [`Quiesce::OthersGrowing`] is that case.
const MAX_QUIESCE_PASSES: usize = 5;

/// Maximum number of newly found process identities retained from one
/// quiesce pass for a non-convergence error. The sweep still reports the
/// true count; this only bounds the diagnostic attached to the control reply.
const MAX_QUIESCE_IDENTITIES_PER_PASS: usize = 8;

/// Total time [`kill_process_tree`] polls for its SIGKILLed pids to
/// actually disappear before giving up and reporting survivors as a sweep
/// failure. `SIGKILL` cannot be blocked or ignored, so this is generous
/// purely for scheduler noise (a loaded host taking a moment to actually
/// schedule the kill), not because the kernel might refuse.
const KILL_CONFIRM_TIMEOUT: Duration = Duration::from_secs(2);

/// Poll interval within [`KILL_CONFIRM_TIMEOUT`].
const KILL_CONFIRM_STEP: Duration = Duration::from_millis(50);

/// Every farhelm marker one process's environment carries, decided in a
/// SINGLE pass over the process's environment block.
///
/// One pass rather than four because this is read for every same-uid
/// process on the host on every sweep round, and because four independent
/// reads would describe four different instants of a process that can
/// `exec` in between.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct EnvironMarkers {
    /// An exact `FARHELM_SESSION_ID=<session>` entry for the session being
    /// swept. Every farhelm-launched process of that session has this, and
    /// it is the only marker that has existed since M2 — which is why the
    /// legacy bucket below can lean on it alone.
    session: bool,
    /// An exact `FARHELM_AGENT_ID=<session>` entry: this process belongs
    /// to THIS session's agent launch.
    agent: bool,
    /// Any non-empty `FARHELM_AGENT_ID` entry, whatever session it names.
    ///
    /// Distinct from `agent` because it answers a different question: not
    /// "is this ours" but "has something already claimed this process for
    /// an agent". A process carrying another session's agent marker is not
    /// a pre-marker legacy process, so the legacy bucket must not claim it.
    any_agent: bool,
    /// An exact `FARHELM_TAB_ID=<tab>` entry for the tab being swept.
    /// Meaningful only when a tab is named.
    tab: bool,
    /// Any `FARHELM_TAB_ID` entry whose value is a complete minted-shaped
    /// id — the same "has something already claimed this" role `any_agent`
    /// plays. An empty or malformed value is deliberately NOT a claim: it
    /// would otherwise let anything that exports `FARHELM_TAB_ID=` shield
    /// itself from the legacy bucket.
    any_tab: bool,
}

/// Scan one process's raw environment for [`EnvironMarkers`].
///
/// Split out from [`environ_markers_of`] purely so this matching logic
/// is unit-testable against constructed byte buffers, without a real
/// process or a real process table behind it.
///
/// Every match is against a complete NUL-delimited entry, never a
/// substring: `environ` packs `KEY=VALUE\0KEY=VALUE\0...`, so a substring
/// match would count `FARHELM_SESSION_ID=abc-1` as containing session
/// `abc`, or misfire on an unrelated variable that merely embeds the same
/// text (`OTHER=FARHELM_SESSION_ID=abc`). The "any" forms additionally
/// require the `=`, so a variable merely PREFIXED with a marker's name
/// (`FARHELM_TAB_ID_ALT=...`) is not that marker.
fn environ_markers(environ: &[u8], session_id: &str, tab_id: Option<&str>) -> EnvironMarkers {
    let session_marker = format!("{}={session_id}", crate::launch::SESSION_ID_ENV_VAR);
    let agent_marker = format!("{}={session_id}", crate::launch::AGENT_ID_ENV_VAR);
    let agent_prefix = format!("{}=", crate::launch::AGENT_ID_ENV_VAR);
    let tab_prefix = format!("{}=", crate::launch::TAB_ID_ENV_VAR);
    let tab_marker = tab_id.map(|id| format!("{tab_prefix}{id}"));
    let mut found = EnvironMarkers::default();
    for entry in environ.split(|&b| b == 0) {
        if entry == session_marker.as_bytes() {
            found.session = true;
        }
        if entry == agent_marker.as_bytes() {
            found.agent = true;
        }
        if let Some(value) = entry.strip_prefix(agent_prefix.as_bytes())
            && !value.is_empty()
        {
            found.any_agent = true;
        }
        if let Some(value) = entry.strip_prefix(tab_prefix.as_bytes())
            && std::str::from_utf8(value).is_ok_and(crate::scope::is_uuid_shaped)
        {
            found.any_tab = true;
        }
        if tab_marker
            .as_deref()
            .is_some_and(|marker| entry == marker.as_bytes())
        {
            found.tab = true;
        }
    }
    found
}

/// Which of a session's processes one sweep claims — the marker split
/// PLAN_M4.md item 2 forces once tabs exist.
///
/// Before tabs, "the session's processes" was one set and the sweep was
/// keyed on the session's environment marker alone. Tabs break that in
/// three directions at once: R-RS0C3 says stopping or restarting the agent
/// leaves a tab's shell running, deleting takes everything
/// down, and closing ONE tab must reach that tab and nothing else. Those
/// are three different sets over the same marked processes, so the sweep
/// has to be told which one it is running.
///
/// ## Selection is POSITIVE, and why that matters
///
/// Each kind of launch marks itself — `FARHELM_AGENT_ID` for an agent,
/// `FARHELM_TAB_ID` for a tab — and each sweep names the marker it wants
/// rather than subtracting the marker it does not. An earlier cut did the
/// opposite (sweep the session marker, subtract anything wearing a tab
/// marker) and had a hole that appears the moment farhelm supervises
/// farhelm: an inner agent launched by a supervisor running inside
/// somebody's tab inherits that tab's marker, so exclusion filed it as a
/// tab process and its own session's stop never reaped it. See
/// [`crate::launch::AGENT_ID_ENV_VAR`] for the full argument and for the
/// scrub at each launch boundary that keeps an ambient marker from
/// crossing into a launch of the opposite kind.
///
/// ## The legacy bucket
///
/// Positive agent marking alone would silently stop reaching daemons left
/// by sessions launched BEFORE this build: they carry the session marker
/// and neither kind marker, so nothing would claim them and stop would
/// quietly get weaker on every host that upgraded. `AgentOnly` therefore
/// claims that exact shape as a third root set.
///
/// ## What the markers do NOT deliver
///
/// A process that scrubs its whole environment is invisible to every
/// variant here, and so is one that selectively scrubs exactly ONE farhelm
/// marker — a tab descendant that drops `FARHELM_TAB_ID` while keeping
/// `FARHELM_SESSION_ID` lands in the legacy bucket and is reaped by a
/// stop that was supposed to leave tabs alone. Both are the recorded
/// adversarial case: R-QVMJE says plainly that the
/// guarantee stops at ACCIDENTAL daemonization and that containing a
/// process determined to escape needs cgroups (and, past that, a
/// delegation boundary v1 does not build). Nothing here is claimed to
/// authenticate a marker's provenance; the markers describe what a
/// well-behaved process tree looks like, and the per-launch scopes are the
/// answer where that is not enough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SweepTarget {
    /// The agent and everything under it: what `StopSession` and the
    /// restart's pre-relaunch reap claim. Three root sets — the agent
    /// terminal root process's PPID closure (supplied by the caller), this
    /// session's agent marker, and the legacy bucket.
    AgentOnly,
    /// Delete claims every process carrying the session marker. Its pinned
    /// tab children get a hangup even when their markers are unreadable.
    WholeSession(HashSet<ProcessRoot>),
    /// One tab's own processes: what `CloseTab` claims. Selection requires
    /// the session marker AND that tab's exact minted id — never a tab
    /// marker on its own, which would let a process of an unrelated
    /// session be reaped by a close it has nothing to do with.
    Tab(String),
}

impl SweepTarget {
    /// The tab id whose marker this sweep selects on, if any.
    fn selects_tab(&self) -> Option<&str> {
        match self {
            SweepTarget::Tab(id) => Some(id.as_str()),
            _ => None,
        }
    }

    /// Whether `markers` put this process in the sweep's root set.
    ///
    /// The session marker is required by every variant, which is what
    /// keeps one session's sweep from ever reaching another's processes
    /// however their other markers read.
    fn claims(&self, markers: &EnvironMarkers) -> bool {
        if !markers.session {
            return false;
        }
        match self {
            SweepTarget::AgentOnly => markers.agent || (!markers.any_agent && !markers.any_tab),
            SweepTarget::WholeSession(_) => true,
            SweepTarget::Tab(_) => markers.tab,
        }
    }
}

/// Whether `pid`'s environment puts it in `target`'s root set for
/// `session_id` — the environment [`crate::launch::SESSION_ID_ENV_VAR`]
/// sets at launch and every descendant inherits automatically,
/// transitively, across any number of forks and execs, UNLESS a process
/// along the way deliberately scrubs or replaces its own environment
/// (`env -i`, an `exec` with an explicit empty/rebuilt envp, and the like)
/// — that residual is the one [`reap_process_tree`]'s cgroup kill closes,
/// alongside the reparented-daemon case documented on
/// [`kill_process_tree`], and remains open for a launch without a scope.
///
/// A process belonging to a different user makes its environment
/// unreadable on both platforms — that failure is silently treated as "no
/// marker", which is exactly the "same-user" scoping this scan is
/// supposed to have; no separate uid check is needed because the kernel
/// already enforces it ([`marked_in`] additionally never asks about another
/// user's process, so
/// this scoping is belt and braces, not the only place it happens). A
/// SAME-uid process escapes this scan too if it has called
/// `prctl(PR_SET_DUMPABLE, 0)` (directly, or via a setuid/setgid exec,
/// which clears dumpability as a kernel security measure): `environ`
/// requires `PTRACE_MODE_READ`-equivalent access even from the owning
/// user once a process is non-dumpable, so it becomes just as unreadable
/// as another user's. That is the same accepted-residual bucket as the
/// environment-scrubbing case above — a legitimate hardening choice by
/// the target process defeats the marker scan, and only cgroups (or
/// running as root) close it. Unlike [`procs::read_process`], this has no
/// error path at all: every failure mode here (gone, permission,
/// non-dumpable) is routine and expected for a host-wide scan of processes
/// this sweep does not necessarily own.
///
/// With System Integrity Protection on, macOS can withhold the environment
/// region of `KERN_PROCARGS2` for Apple PLATFORM binaries even from a
/// same-uid parent, so a reparented descendant exec'd into `/bin/sh` (or
/// any other platform binary) reads as marker-less there no matter what
/// its environment really holds. The PPID closure still finds such a
/// process while it remains in the terminal's tree, which is why Delete roots
/// its walk at every terminal the session has rather than the agent's alone;
/// once reparented it is
/// unreachable by this scan when the marker is hidden. The recorded follow-up is a
/// session-id membership channel (a terminal host's child is a session
/// leader, and a SID survives fork, exec, and reparenting), deliberately deferred —
/// see `procs::read_environ`'s docs for the observation itself.
///
/// What is scanned is the EXEC-TIME environment and only that, identically
/// on both platforms ([`crate::procs::read_environ`]'s contract): a
/// process cannot be claimed for the text on its command line, which on
/// macOS arrives in the same kernel buffer and is deliberately dropped
/// before it gets here.
///
/// An unreadable environment yielding `None` — which every caller treats
/// as "not claimed" — is the SAFE direction: a sweep never signals a
/// process it could not identify.
///
/// The markers come back whole rather than reduced to a claimed/unclaimed
/// verdict because the walk needs two answers from the one expensive
/// read: whether [`SweepTarget::claims`] the process at all, and whether
/// it is a tab's (see `ProcSnapshot::hangup`).
fn environ_markers_of(pid: u32, session_id: &str, target: &SweepTarget) -> Option<EnvironMarkers> {
    let bytes = procs::read_environ(pid)?;
    Some(environ_markers(&bytes, session_id, target.selects_tab()))
}

/// What a tab reap anchors its descendant walk on.
///
/// A close must use evidence for this tab alone. Looking up a terminal
/// again after destroying it used to let a sweep reach a sibling tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TabReapAnchor {
    /// Look the tab's terminal up and use its root process as the
    /// closure's root when it is alive — what a reap performed while the
    /// terminal still exists does.
    TerminalIfLive,
    /// The runtime may be unavailable. Recheck the child it pinned even
    /// if it last saw its host gone (R-KQHJK).
    PinnedChild,
    /// Look for survivors by scope and marker alone.
    MarkerOnly,
}

/// One process-table walk's findings: every readable process's (ppid,
/// start-time), plus which of those carry `session_id`'s environment
/// marker. The marker scan is driven BY the walk's own results — a pid
/// the walk could not read is never asked about its environment — which
/// is why the two halves cannot disagree about which processes exist, and
/// costs nothing: [`enumerate_tree`] drops a marked pid with no
/// start-time anyway, since there would be no identity to validate later.
/// Neither half is, importantly, taken at one consistent instant in time;
/// see [`snapshot_proc`]'s own docs on that.
struct ProcSnapshot {
    /// pid → (ppid, starttime). Absent means this process's row could not
    /// be read because it exited mid-scan — the ordinary, tolerated case
    /// ([`procs::listing`] simply omits it) — or because the host hides it,
    /// being another user's, or because it is this supervisor's own, which
    /// [`snapshot_proc`] leaves out (R-SRER9). Omitted rows only
    /// UNDER-collect candidates. Rows that were both read can still span
    /// different moments, however: an old parent row and a later child row
    /// can share a recycled PID number without describing one real edge.
    /// [`expand_ppid_closure`] closes that ownership gap by re-reading both
    /// endpoints after the scan and accepting the edge only while the child
    /// still names the recorded parent and both identities still match.
    /// [`signal_validated`] separately re-checks each selected process at the
    /// moment of signaling.
    stats: procs::ProcessTable,
    /// pids this sweep's markers CLAIMED in this same walk, per
    /// [`SweepTarget::claims`] — positive selection throughout, so a
    /// process is here because something said it belongs to this sweep,
    /// never merely because nothing excluded it.
    marked: HashSet<u32>,
    /// The subset of `marked` that wears a terminal-tab marker: a tab's
    /// shell and whatever it started. These are hung up as well as
    /// terminated (see [`kill_process_tree`]), because an interactive
    /// shell ignores SIGTERM and honours SIGHUP — the signal a terminal
    /// closing would have sent it.
    hangup: HashSet<u32>,
    /// pids of other users' processes ([`procs::ProcessListing`]).
    others: HashSet<u32>,
}

/// One enumeration's admitted identities and the PPIDs observed with them.
///
/// `identities` is the ownership result and the only map used for signaling.
/// `parents` is diagnostic evidence from the same sequential snapshot; it
/// must never be used to grant ownership because the relationship may already
/// have changed by the time a caller formats it.
#[derive(Clone)]
struct ProcessTree {
    /// Process identities this enumeration proved belong to the sweep.
    identities: HashMap<u32, u64>,
    /// Snapshot PPIDs retained only to explain bounded quiesce failures.
    parents: HashMap<u32, u32>,
    /// The claimed identities that wear a tab marker. [`kill_process_tree`]
    /// hangs these up in the polite phase (and, for a tab's own sweep,
    /// every identity regardless — that rule is applied where the signal
    /// is sent, so it holds even when an enumeration failed and the
    /// caller's seed stood in for it). Only the first round's value is ever
    /// used — later rounds signal nothing politely — so it is not
    /// re-derived. A tab-marked process reached only through the PPID
    /// closure, never claimed by the marker scan, is not in here.
    hangup: HashSet<u32>,
    /// The identities that are other users' processes. They cannot be
    /// frozen, so [`Quiesce`] judges their growth apart from the rest.
    others: HashSet<u32>,
}

/// Walk the process table once, in full, for `session_id`, and decide
/// which of the processes found carry this sweep's markers.
///
/// Fails closed, and that propagates straight out of [`procs::listing`]:
/// a problem that stops the walk from happening at all is an `Err`, never
/// an empty and falsely-clean snapshot — silently reporting "found
/// nothing" when the walk never actually ran is exactly the failure mode
/// this module exists to avoid. A problem confined to ONE process is
/// collected into the returned error list rather than aborting the whole
/// walk, so one unreadable row does not blind this scan to every other
/// process in the tree.
///
/// The walk itself is a plain sequential scan, not an atomic system-wide
/// snapshot: a fork happening WHILE it runs may or may not be visible to
/// it, so one walk can under-report a tree that is still actively forking
/// — a sequential-scan race, not (as an earlier version of this comment
/// mis-described) some impossible ordering between a parent and a child
/// that does not exist yet. [`kill_process_tree`] is what actually
/// compensates for this: it re-walks between each signal phase rather than
/// trusting one walk to see a tree that can still be growing.
///
/// This process, the supervisor running the sweep, is left out (R-SRER9).
fn snapshot_proc(
    session_id: &str,
    target: &SweepTarget,
) -> Result<(ProcSnapshot, Vec<String>), String> {
    let mut listing = procs::listing()?;
    let soft_errors = std::mem::take(&mut listing.soft_errors);
    // Dropping the row here, before anything is matched, covers every way in
    // at once: markers, a given root, a seed, and the parent-child walk, which
    // then does not pass through this process to its other children either. A
    // supervisor that signalled itself would stop halfway through the sweep,
    // or freeze itself with nothing left to resume it.
    listing.table.remove(&std::process::id());
    let snapshot = marked_in(listing, target, |pid| {
        environ_markers_of(pid, session_id, target)
    });
    Ok((snapshot, soft_errors))
}

/// Decide which of `listing`'s processes carry this sweep's markers, asking
/// `markers_of` about each process of this user.
///
/// Another user's process is never asked about its environment: reading it
/// is not this user's business (and is refused anyway). It keeps its row,
/// and so gets into the sweep only as a root its caller validated or as a
/// descendant of a process already claimed.
fn marked_in(
    listing: procs::ProcessListing,
    target: &SweepTarget,
    mut markers_of: impl FnMut(u32) -> Option<EnvironMarkers>,
) -> ProcSnapshot {
    let procs::ProcessListing {
        table: stats,
        others,
        ..
    } = listing;
    // Only pids the walk actually read are asked about their environment.
    // That read is the expensive half — one syscall and a kilobyte or so
    // per process, host-wide, on every round of every sweep — and a marked
    // pid the walk has no start-time for is discarded by `tree_in`
    // anyway, for want of an identity to re-validate before signaling.
    let mut marked = HashSet::new();
    let mut hangup = HashSet::new();
    for &pid in stats.keys().filter(|pid| !others.contains(pid)) {
        let Some(markers) = markers_of(pid) else {
            continue;
        };
        if !target.claims(&markers) {
            continue;
        }
        marked.insert(pid);
        if markers.any_tab {
            hangup.insert(pid);
        }
    }
    ProcSnapshot {
        stats,
        marked,
        hangup,
        others,
    }
}

/// Read one process identity at most once for a PPID-closure expansion.
///
/// Gone processes and read failures are cached as rejected identities. The
/// latter are also reported once, so a process with several candidate edges
/// cannot flood the sweep error with duplicates.
fn read_cached_process_identity(
    pid: u32,
    live_processes: &mut HashMap<u32, Option<(u32, u64)>>,
    soft_errors: &mut Vec<String>,
    read_process: &mut impl FnMut(u32) -> Result<Option<(u32, u64)>, String>,
) -> Option<(u32, u64)> {
    if let Some(&cached) = live_processes.get(&pid) {
        return cached;
    }
    let process = match read_process(pid) {
        Ok(process) => process,
        Err(error) => {
            soft_errors.push(format!(
                "re-validating pid {pid} before expanding process-tree edge: {error}"
            ));
            None
        }
    };
    live_processes.insert(pid, process);
    process
}

/// Expand a snapshot's PPID closure only through edges that still exist after
/// the host-wide scan has finished.
///
/// A PPID is only a number, and a sequential process-table walk can observe
/// either endpoint before PID reuse or reparenting and the other afterward.
/// Comparing rows within that same snapshot cannot prove the edge existed at
/// one instant. `read_process` supplies independent later reads: the candidate
/// child must still have its snapshot identity and parent, then the parent must
/// still have the identity already admitted into `found`. Each process is read
/// at most once per enumeration, regardless of how many candidate edges use
/// it.
///
/// Reusing a positive parent read later in the same expansion is safe because
/// the kernel reparents a surviving child before its parent can disappear and
/// that PID can be reused. The child's own later `(ppid, starttime)` check
/// therefore rejects the old edge; a replacement child fails the start-time
/// half of the same check.
///
/// A gone, changed, or reparented process simply closes the unproven edge. A
/// real read failure also closes it and is appended to `soft_errors`,
/// preserving the sweep's rule that an unreadable process it meant to trust
/// cannot disappear into a falsely clean result.
fn expand_ppid_closure(
    stats: &procs::ProcessTable,
    found: &mut HashMap<u32, u64>,
    soft_errors: &mut Vec<String>,
    mut read_process: impl FnMut(u32) -> Result<Option<(u32, u64)>, String>,
) {
    let mut live_processes: HashMap<u32, Option<(u32, u64)>> = HashMap::new();
    loop {
        let mut grew = false;
        for (&pid, &(ppid, starttime)) in stats {
            if found.contains_key(&pid) {
                continue;
            }
            let Some(&expected_parent_starttime) = found.get(&ppid) else {
                continue;
            };
            if read_cached_process_identity(
                pid,
                &mut live_processes,
                soft_errors,
                &mut read_process,
            ) != Some((ppid, starttime))
            {
                continue;
            }
            if !read_cached_process_identity(
                ppid,
                &mut live_processes,
                soft_errors,
                &mut read_process,
            )
            .is_some_and(|(_parent_ppid, parent_starttime)| {
                parent_starttime == expected_parent_starttime
            }) {
                continue;
            }
            found.insert(pid, starttime);
            grew = true;
        }
        if !grew {
            break;
        }
    }
}

/// One enumeration for [`kill_process_tree`]: the transitive PPID closure
/// expanded from EVERY root — the terminal root process (`root_pid`, only
/// ever meaningful on the very first call; see below), every process carrying
/// `session_id`'s environment marker, and every `(pid, starttime)`
/// identity in `seeds` (everything a PREVIOUS round of this same kill
/// already found).
///
/// Marker pids are folded into the closure's STARTING set, before the
/// closure expands — not appended as leaves afterward — because a
/// reparented daemon can itself have gone on to spawn further children
/// after reparenting; those children are only reachable if the daemon
/// itself is a root the closure walks from, not a leaf the walk never
/// continues past.
///
/// `root_pid` carries no prior identity to validate on its first use —
/// this is the moment its (pid, starttime) pair gets established, by
/// trusting whatever the snapshot reports for it right now (it was just
/// read fresh from the terminal). Every LATER round passes `root_pid: None`
/// and relies on `seeds` instead, because by then the root's identity, if
/// it was found, is already sitting in `seeds` (folded in by
/// `kill_process_tree` reusing its own previous result) — from that point
/// on it is validated exactly like any other seed: a seed pid whose
/// CURRENT starttime does not match the recorded one is dropped outright
/// (that process is gone, or a different one now wears its number), and
/// re-enters the result only if independently rediscovered via the PPID
/// closure or the marker scan this same round.
///
/// Returns every pid identity found in THIS one walk, the PPID observed with
/// each identity for bounded diagnostics, and any soft per-pid errors. A
/// caller re-validates identities via [`signal_validated`] before ever
/// signaling, so neither map is trusted past the moment it was read.
///
/// `target` decides which markers admit a process as a ROOT (PLAN_M4.md
/// item 2's marker split — see [`SweepTarget`] for the three sets and why
/// selection is positive rather than subtractive). It changes nothing
/// about the closure itself: a process reached only by walking down from
/// a root really is a descendant of something this sweep claims, whatever
/// markers it happens to wear.
fn enumerate_tree(
    root_pid: Option<u32>,
    session_id: &str,
    seeds: &HashMap<u32, u64>,
    target: &SweepTarget,
) -> Result<(ProcessTree, Vec<String>), String> {
    let (snapshot, mut soft_errors) = snapshot_proc(session_id, target)?;
    let tree = tree_in(&snapshot, root_pid, seeds, &mut soft_errors, |pid| {
        procs::read_process(pid)
            .map(|process| process.map(|(ppid, starttime, _state)| (ppid, starttime)))
    });
    Ok((tree, soft_errors))
}

/// [`enumerate_tree`]'s decision over one snapshot: its roots, and the
/// closure over them. `read_process` is the later read of one identity that
/// [`expand_ppid_closure`] needs.
fn tree_in(
    snapshot: &ProcSnapshot,
    root_pid: Option<u32>,
    seeds: &HashMap<u32, u64>,
    soft_errors: &mut Vec<String>,
    read_process: impl FnMut(u32) -> Result<Option<(u32, u64)>, String>,
) -> ProcessTree {
    let mut found: HashMap<u32, u64> = HashMap::new();

    // Marker pids first: roots the closure expands FROM.
    for &pid in &snapshot.marked {
        if let Some(&(_, starttime)) = snapshot.stats.get(&pid) {
            found.insert(pid, starttime);
        }
    }
    // The terminal root, establishing its identity fresh on round one only.
    // Always admitted: it is the terminal this sweep was called FOR, named
    // by the caller rather than discovered by a marker.
    if let Some(pid) = root_pid
        && let Some(&(_, starttime)) = snapshot.stats.get(&pid)
    {
        found.insert(pid, starttime);
    }
    // Every previously-found identity, re-validated against this walk.
    for (&pid, &starttime) in seeds {
        if snapshot.stats.get(&pid).map(|&(_, st)| st) == Some(starttime) {
            found.insert(pid, starttime);
        }
    }

    expand_ppid_closure(&snapshot.stats, &mut found, soft_errors, read_process);
    // Every admission path above begins with an entry in this snapshot,
    // including closure expansion. Keep that invariant explicit here: a new
    // off-snapshot path should not silently lose the parent used for diagnostics.
    let parents = found
        .keys()
        .map(|&pid| (pid, snapshot.stats[&pid].0))
        .collect();
    let hangup = found
        .keys()
        .copied()
        .filter(|pid| snapshot.hangup.contains(pid))
        .collect();
    let others = found
        .keys()
        .copied()
        .filter(|pid| snapshot.others.contains(pid))
        .collect();
    ProcessTree {
        identities: found,
        parents,
        hangup,
        others,
    }
}

/// Ask the kernel to deliver `signal` to `pid`, or with signal 0 whether
/// this user may.
///
/// The one place the sweep signals from. The functions around it take it as
/// an argument, because a process that refuses this user's signals is
/// another user's, and no test can start one.
fn send_signal(pid: u32, signal: i32) -> std::io::Result<()> {
    // SAFETY: `libc::kill` validates both arguments itself, and an answer it
    // gives for a process this one may not signal is an errno like any
    // other. No memory safety concern either way.
    match unsafe { libc::kill(pid as libc::pid_t, signal) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

/// Whether a refused signal means that the process is another user's.
fn is_out_of_reach(error: &std::io::Error) -> bool {
    error.raw_os_error() == Some(libc::EPERM)
}

/// Re-read `pid`'s start-time and signal it only if that read still
/// matches `expected_starttime` — the barrier that makes a pid recorded
/// at some earlier moment (before a sleep, a signal round, or a
/// re-enumeration) safe to act on now. If the original process already
/// exited and the kernel handed its number to something unrelated, the
/// start-time will have moved on (or the pid will be gone outright), and
/// this refuses to touch whatever now holds that number.
///
/// Returns whether the signal syscall succeeded. A false result means no
/// recipient was confirmed; it is not a failure worth
/// reporting: the pid being gone entirely, its start-time no longer
/// matching (pid reused), `ESRCH` from the signal call itself (a
/// benign race against the process's own concurrent exit — a DIFFERENT
/// check from the "gone" [`procs::read_process`] reports, since `ESRCH`
/// here is `kill`'s own "no such process" errno for a pid that was still
/// listed a moment ago), and `EPERM`, for a process of another user. The
/// last one may well end by itself, as `sudo` does once its program or its
/// terminal is gone, so the refusal is no verdict: [`confirm_gone`] gives
/// one at the end, and a process that still runs then fails the sweep. Any
/// other read failure or signal errno comes back as `Err`: both mean a
/// process this sweep was supposed to reach could not be confirmed
/// reachable, which the caller must learn about rather than silently
/// treat as handled.
fn signal_validated(
    pid: u32,
    expected_starttime: u64,
    signal: i32,
    send: &impl Fn(u32, i32) -> std::io::Result<()>,
) -> Result<bool, String> {
    match procs::read_process(pid) {
        Ok(Some((_, starttime, _state))) if starttime == expected_starttime => {
            match send(pid, signal) {
                Ok(()) => Ok(true),
                Err(err) if err.raw_os_error() == Some(libc::ESRCH) || is_out_of_reach(&err) => {
                    Ok(false)
                }
                Err(err) => Err(format!("signaling pid {pid} with signal {signal}: {err}")),
            }
        }
        // Gone, or a different process now wears this number: neither is
        // ours to signal, and neither is an error.
        Ok(_) => Ok(false),
        Err(e) => Err(format!("re-validating pid {pid} before signaling: {e}")),
    }
}

/// Validate-and-signal every `(pid, starttime)` pair, continuing through
/// the whole set even when some fail — a single process that cannot be read
/// must not stop the rest of the sweep from at least being
/// attempted — and returning every failure message collected along the
/// way for the caller to aggregate.
fn signal_all(pids: &HashMap<u32, u64>, signal: i32) -> Vec<String> {
    let mut errors = Vec::new();
    for (&pid, &starttime) in pids {
        if let Err(e) = signal_validated(pid, starttime, signal, &send_signal) {
            errors.push(e);
        }
    }
    errors
}

/// Record actual successful signal syscalls, without changing selection or
/// allowing a large tree to flood the log. PIDs that vanished or changed
/// identity before the syscall do not appear as signal recipients.
fn signal_sweep(
    pids: &HashMap<u32, u64>,
    signal: i32,
    session_id: &str,
    target: &SweepTarget,
    send: &impl Fn(u32, i32) -> std::io::Result<()>,
) -> Vec<String> {
    let mut errors = Vec::new();
    let mut signalled = Vec::new();
    for (&pid, &starttime) in pids {
        match signal_validated(pid, starttime, signal, send) {
            Ok(true) => signalled.push(pid),
            Ok(false) => {}
            Err(error) => errors.push(error),
        }
    }
    signalled.sort_unstable();
    let signalled_count = signalled.len();
    signalled.truncate(32);
    // The target can carry all of Delete's pinned tabs. Keep the diagnostic
    // bounded by logging the operation and the capped recipient sample.
    let label = match target {
        SweepTarget::AgentOnly => "AgentOnly",
        SweepTarget::WholeSession(_) => "WholeSession",
        SweepTarget::Tab(_) => "Tab",
    };
    info!(session = %session_id, tab = ?target.selects_tab(), target = label, signal,
        signalled_count, pids = ?signalled, truncated = signalled_count > signalled.len(),
        errors = errors.len(), "process-tree sweep signal completed");
    errors
}

/// Restores processes that were quiesced if cancellation interrupts the
/// narrow interval between SIGSTOP and SIGKILL. SIGKILL itself does not need
/// SIGCONT first, so the normal path disarms this guard immediately after
/// issuing the kill and keeps the established escalation sequence unchanged.
struct StoppedProcessGuard {
    identities: HashMap<u32, u64>,
    armed: bool,
}

impl StoppedProcessGuard {
    /// Start an armed cleanup scope with no identities recorded yet.
    fn new() -> Self {
        Self {
            identities: HashMap::new(),
            armed: true,
        }
    }

    /// Add identities targeted by a SIGSTOP round to the cleanup set.
    fn record(&mut self, identities: &HashMap<u32, u64>) {
        self.identities.extend(identities);
    }

    /// Make the guard inert once SIGKILL has been issued to every identity.
    fn disarm(&mut self) {
        self.armed = false;
    }

    /// Every identity this sweep froze, plus `last`, the final enumeration.
    ///
    /// The final SIGKILL and its confirmation cover this whole set rather
    /// than `last` alone. A process frozen in an earlier pass can be missing
    /// from the last enumeration while still alive (an unreadable process
    /// row); killing only `last` and then disarming would leave it stopped
    /// forever, with
    /// neither SIGKILL nor this guard's SIGCONT. Signalling a recorded
    /// identity that has since exited is harmless: `signal_validated`
    /// re-checks its start time first.
    fn kill_set(&self, last: &HashMap<u32, u64>) -> HashMap<u32, u64> {
        let mut all = self.identities.clone();
        all.extend(last);
        all
    }
}

impl Drop for StoppedProcessGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = signal_all(&self.identities, libc::SIGCONT);
        }
    }
}

/// Enumerate one round for [`kill_process_tree`], folding `fallback` (the
/// previous round's result) in as this round's seeds — see
/// [`enumerate_tree`]'s docs for what that buys. `root_pid` should be
/// `Some` only on the very first call; every later round passes `None`
/// and lets `fallback` carry the root's identity forward instead, exactly
/// like every other seed.
///
/// A hard enumeration failure (an unreadable process table, or the
/// blocking task itself panicking) is recorded into `errors` rather than
/// aborting the sweep, and `fallback` is returned unchanged so the caller
/// still has SOMETHING to signal. Reusing stale starttimes here is safe:
/// whoever actually signals re-validates them fresh via
/// [`signal_validated`] regardless of how old the value passed in is.
async fn enumerate_or_reuse(
    root_pid: Option<u32>,
    session_id: &str,
    fallback: &ProcessTree,
    target: &SweepTarget,
    errors: &mut Vec<String>,
) -> ProcessTree {
    let session_id = session_id.to_string();
    let seeds = fallback.identities.clone();
    let target = target.clone();
    match tokio::task::spawn_blocking(move || {
        enumerate_tree(root_pid, &session_id, &seeds, &target)
    })
    .await
    {
        Ok(Ok((found, soft_errors))) => {
            errors.extend(soft_errors);
            found
        }
        Ok(Err(e)) => {
            errors.push(format!("enumerating process tree: {e}"));
            fallback.clone()
        }
        Err(e) => {
            errors.push(format!("process enumeration task panicked: {e}"));
            fallback.clone()
        }
    }
}

/// Render one quiesce pass's new identities as stable, bounded numeric
/// evidence suitable for a user-visible sweep error.
///
/// Command lines and environments are deliberately absent: both can contain
/// prompts, credentials, and other terminal-owned data. PID, PPID, and the
/// opaque start-time token let maintainers correlate identities and parent
/// numbers across passes; they do not by themselves prove why an edge was
/// admitted. Sorting removes `HashMap` iteration noise, while the omission
/// count preserves the scale of a fork storm without allowing an unbounded
/// control reply.
fn format_quiesce_growth(
    pass: usize,
    newly_found: &HashMap<u32, u64>,
    parents: &HashMap<u32, u32>,
) -> String {
    let mut identities = newly_found
        .iter()
        .map(|(&pid, &starttime)| (pid, parents.get(&pid).copied(), starttime))
        .collect::<Vec<_>>();
    identities.sort_unstable_by_key(|&(pid, _ppid, _starttime)| pid);
    let total = identities.len();
    let shown = identities
        .into_iter()
        .take(MAX_QUIESCE_IDENTITIES_PER_PASS)
        .map(|(pid, ppid, starttime)| match ppid {
            Some(ppid) => format!("(pid={pid}, ppid={ppid}, starttime={starttime})"),
            None => format!("(pid={pid}, ppid=unknown, starttime={starttime})"),
        })
        .collect::<Vec<_>>()
        .join(", ");
    if total > MAX_QUIESCE_IDENTITIES_PER_PASS {
        format!(
            "pass {pass}: {shown}, {} more omitted",
            total - MAX_QUIESCE_IDENTITIES_PER_PASS
        )
    } else {
        format!("pass {pass}: {shown}")
    }
}

/// Record one quiesce pass and return the identities that still need stopping.
///
/// Identity comparison, parent pairing, and evidence accumulation live here
/// together so the process-free regression test exercises the same path as the
/// production fixpoint rather than only its string formatter.
fn record_quiesce_pass(
    pass: usize,
    previous: &ProcessTree,
    next: &ProcessTree,
    quiesce_growth: &mut Vec<String>,
) -> HashMap<u32, u64> {
    let newly_found = next
        .identities
        .iter()
        .filter(|&(&pid, &starttime)| previous.identities.get(&pid) != Some(&starttime))
        .map(|(&pid, &starttime)| (pid, starttime))
        .collect::<HashMap<_, _>>();
    if !newly_found.is_empty() {
        quiesce_growth.push(format_quiesce_growth(pass, &newly_found, &next.parents));
    }
    newly_found
}

/// What the last quiesce pass of [`kill_process_tree`] leaves to say about
/// how far the tree was frozen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quiesce {
    /// The pass found nothing new.
    Settled,
    /// Everything new belongs to other users. This user's processes are
    /// frozen; those could not be, so more of them may have started since.
    OthersGrowing,
    /// Something new belongs to this user.
    Growing,
}

impl Quiesce {
    /// Judge the pass that found `newly_found` in `next`.
    fn after_pass(newly_found: &HashMap<u32, u64>, next: &ProcessTree) -> Self {
        if newly_found.is_empty() {
            Quiesce::Settled
        } else if newly_found.keys().all(|pid| next.others.contains(pid)) {
            Quiesce::OthersGrowing
        } else {
            Quiesce::Growing
        }
    }

    /// Whether a sweep whose passes ran out in this state failed to freeze
    /// the tree, as a fault of its own.
    ///
    /// Growth among other users' processes is one only when none of them is
    /// reported as a survivor (`others_survived`). A reported survivor
    /// already fails the sweep, and a second fault would turn that into an
    /// ordinary sweep error: Delete would refuse before it ends the
    /// terminal, for as long as the program under `sudo` is busy
    /// (R-VWAAM). With no survivor to report, the ones that started after
    /// the last pass are unknown, and success would claim that they are
    /// gone.
    fn is_fault(self, others_survived: bool) -> bool {
        match self {
            Quiesce::Settled => false,
            Quiesce::OthersGrowing => !others_survived,
            Quiesce::Growing => true,
        }
    }
}

/// Build the bounded evidence that must lead an aggregated quiesce failure.
fn format_quiesce_failure(quiesce_growth: &[String]) -> String {
    format!(
        "quiesce did not converge within {MAX_QUIESCE_PASSES} passes; the process tree may \
         not be fully frozen; newly found identities by pass: {}",
        quiesce_growth.join("; ")
    )
}

/// Give non-convergence evidence a guaranteed place in the capped error list.
///
/// A noisy host may already have more per-process failures than
/// [`summarize_errors`] can show. Prepending here is part of the diagnostic
/// contract, so production and its regression share the ordering operation
/// instead of merely constructing the same final vector independently.
fn prioritize_quiesce_failure(errors: &mut Vec<String>, quiesce_growth: &[String]) {
    errors.insert(0, format_quiesce_failure(quiesce_growth));
}

/// Poll every identity in `found` until each has been CONFIRMED gone — a
/// starttime mismatch, an outright-gone process row, or a zombie still
/// awaiting an ancestor's reap (nothing this sweep does can force a reap,
/// and a zombie cannot run anything regardless, so waiting for one to be
/// reaped before declaring success would fail a sweep for a reason no
/// amount of signaling could ever fix) — or `timeout` elapses, whichever
/// comes first.
///
/// This exists because `SIGKILL` succeeding only proves the signal was
/// DELIVERED, not that the kernel has finished tearing the process down
/// by the time [`kill_process_tree`] returns; a caller trusting `Ok(())`
/// to mean "the tree is gone" deserves that to be actually true, not just
/// "the last signal in the sequence did not error".
///
/// The error direction matters as much as the confirmation logic: only
/// the three cases above count as confirmed-absent. A read failure
/// that is NOT one of those (a permission problem this process should not
/// see for a pid it is supposed to own, a malformed row) is a genuine
/// confirmation failure and is reported as an error — never silently
/// folded into "gone", which would let a sweep claim success over a pid
/// nobody actually confirmed dead. Likewise a panic in the polling task
/// itself aborts this function with a reported error rather than treating
/// the unexamined remainder as gone by default (the bug a bare
/// `.unwrap_or_default()` on the task join would otherwise hide).
///
/// Survivors this user may not signal come back on their own, beside the
/// errors, because SIGKILL never reached them and the caller has other words
/// (and Delete another plan) for them: see [`OutOfReach`]. The question
/// whether this user may signal one is asked after the last poll, so one that
/// ended in between is gone too: that is what `ESRCH` says.
async fn confirm_gone(
    found: &HashMap<u32, u64>,
    timeout: Duration,
    send: &impl Fn(u32, i32) -> std::io::Result<()>,
) -> (Option<OutOfReach>, Vec<String>) {
    let (remaining, mut errors) = poll_until_gone(found, timeout).await;
    let mut foreign = Vec::new();
    for (pid, start) in remaining {
        match send(pid, 0) {
            Err(error) if is_out_of_reach(&error) => foreign.push((pid, start)),
            Err(error) if error.raw_os_error() == Some(libc::ESRCH) => {}
            _ => errors.push(format!("pid {pid} still alive {timeout:?} after SIGKILL")),
        }
    }
    (OutOfReach::new(foreign), errors)
}

/// The polling core of [`confirm_gone`], also used as the bounded SIGTERM
/// grace in [`kill_process_tree`]: watch every identity in `found` until
/// ALL of them are confirmed gone or `timeout` elapses, returning whoever
/// is still there plus any read errors met along the way.
///
/// Survivors are returned, not reported: what a survivor MEANS depends on
/// the phase. After SIGKILL it is a failure ([`confirm_gone`] says so);
/// during the grace it is merely a process that has not finished with
/// SIGTERM yet, and the caller goes on to the quiesce step. The all-or-
/// nothing condition is the same in both phases and is load-bearing for
/// the grace: the grace is owed to EVERY process that was signalled, so
/// ending it because the root died while a child that received the same
/// SIGTERM is still running its shutdown hooks would SIGSTOP and SIGKILL
/// that child mid-exit, exactly what the grace exists to avoid. (A child
/// forked after the enumeration is a different matter and is what the
/// SIGSTOP-quiesce fixpoint after the grace handles, whatever this
/// condition does.) A pid that cannot be read is kept in the set as well
/// as reported, for the reason [`confirm_gone`]'s docs give: unknown is
/// not gone.
async fn poll_until_gone(
    found: &HashMap<u32, u64>,
    timeout: Duration,
) -> (HashMap<u32, u64>, Vec<String>) {
    let deadline = tokio::time::Instant::now() + timeout;
    poll_until_deadline(found, deadline).await
}

/// Delete shares its deadline with scope collection. As in the zero
/// duration case, always check each process at least once.
async fn poll_until_deadline(
    found: &HashMap<u32, u64>,
    deadline: tokio::time::Instant,
) -> (HashMap<u32, u64>, Vec<String>) {
    let mut remaining = found.clone();
    let mut errors = Vec::new();
    loop {
        let still_alive = remaining.clone();
        let poll = tokio::task::spawn_blocking(move || {
            let mut alive = HashMap::new();
            let mut poll_errors = Vec::new();
            for (pid, starttime) in still_alive {
                match procs::read_process(pid) {
                    // Identity still matches and the process has not yet
                    // become a zombie: genuinely still alive.
                    Ok(Some((_, st, state)))
                        if st == starttime && state != ProcessState::Zombie =>
                    {
                        alive.insert(pid, starttime);
                    }
                    // Gone outright, a different process now wears this
                    // pid, or a zombie: all three are confirmed absence.
                    Ok(_) => {}
                    // A real read/parse problem: not confirmed either
                    // way, so it stays in the polled set (an unreadable
                    // pid must never end a wait early as if it were gone)
                    // and is reported as an error besides.
                    Err(e) => {
                        poll_errors.push(format!("confirming pid {pid} is gone: {e}"));
                        alive.insert(pid, starttime);
                    }
                }
            }
            (alive, poll_errors)
        })
        .await;
        let (alive, poll_errors) = match poll {
            Ok(result) => result,
            Err(e) => {
                // The polling task itself panicked: nothing this round
                // was actually confirmed, which is a hard failure to
                // report, not license to assume success for whatever was
                // still pending.
                errors.push(format!("kill-confirmation polling task panicked: {e}"));
                errors.extend(remaining.keys().map(|&pid| {
                    format!("pid {pid} could not be confirmed gone: polling task panicked")
                }));
                return (remaining, errors);
            }
        };
        errors.extend(poll_errors);
        remaining = alive;
        if remaining.is_empty() || tokio::time::Instant::now() >= deadline {
            break;
        }
        tokio::time::sleep_until(deadline.min(tokio::time::Instant::now() + KILL_CONFIRM_STEP))
            .await;
    }
    (remaining, errors)
}

/// Kill one terminal's entire process tree (R-6EZDQ, R-1TMAS: stop/delete reap the
/// agent and every descendant — MCP servers, dev servers, anything it
/// started; close does the same for one tab's shell), per the sequence
/// lore/2026-07-27-m2-process-tree-stop.md settled on after simpler cuts
/// proved insufficient:
///
/// 1. Enumerate (PPID closure from the `roots` if any, unioned with the
///    environment-marker scan for `session_id`) and SIGTERM the result;
///    shell selections get SIGHUP as well. For a whole agent session,
///    tab-marked processes and pinned tab shells get the terminal's hangup.
/// 2. After a grace period — bounded by [`KILL_GRACE`], ended early only
///    once EVERY pid round 1 signalled is confirmed gone (see
///    [`poll_until_gone`] for why the root alone dying is not enough) —
///    re-enumerate (seeded with everything round 1
///    found, so a reparented survivor is not lost) and SIGSTOP it —
///    freezing every survivor before the fixpoint below closes the
///    fork-during-teardown race: a `SIGTERM` handler that forks a child
///    and then exits would otherwise let that child slip past a kill that
///    only ever looks at what existed at signal time.
/// 3. Re-enumerate to a bounded fixpoint (stopped processes cannot fork,
///    so this converges): any pid not seen in the previous round is new —
///    a fork that landed in the gap before this round's SIGSTOP — and
///    gets SIGSTOPped too, so nothing sneaks past quiescence. Exhausting
///    [`MAX_QUIESCE_PASSES`] while a pass STILL found something new is
///    itself a reported failure — a sweep that never converged cannot
///    honestly claim to have frozen the whole tree. Other users' processes
///    cannot be stopped and so may keep growing; [`Quiesce::is_fault`] says
///    when that is a failure of its own.
/// 4. SIGKILL everyone found, stopped or not (`SIGKILL` terminates a
///    stopped process unconditionally, so no `SIGCONT` step is needed
///    first), then poll until every one of them has actually disappeared
///    (see [`confirm_gone`]).
///
/// `target` selects the marker roots and the initial hangup recipients.
/// See [`SweepTarget`] for the agent, whole session and tab selections and
/// PLAN_M4.md item 2 for why they differ. The later cleanup phases are shared.
///
/// `roots` are terminal root processes' `(pid, starttime)` pairs as their
/// caller validated them: usually the one terminal the operation is about,
/// every live terminal of the session for Delete. They are empty for a dead
/// or absent terminal, or a terminal-less (restart-gap) entry with no
/// terminal found: there is no live pid worth trusting in any of those cases
/// (a dead terminal's remembered root pid may already be recycled),
/// but R-KSHJ6 still assigns reaping any leftover descendants of a PAST
/// run to the session's next stop or delete — and the environment-marker
/// scan is the only mechanism that can still find such a survivor once
/// there is no live root process to walk ancestry from at all. So this is
/// called on every stop and delete, not only when the terminal looks alive;
/// no roots simply means the PPID closure has nothing to seed itself with
/// beyond the marker scan's own findings.
///
/// Every signal is starttime-validated (`signal_validated`) — a pid
/// carried across the grace period, the quiesce fixpoint, or simply
/// reused between rounds is never signaled unless a fresh read of the
/// process table still agrees it is the same process this sweep found.
///
/// Errors accumulate rather than short-circuit: enumeration failures,
/// failed signals, non-convergence, and post-SIGKILL survivors
/// are all collected while the sweep otherwise runs to completion
/// (signaling everyone it can), and only then does this return the
/// aggregated failure — a caller must not conclude "half the tree died so
/// the rest can wait" from an early return. `Ok(())` is the caller's only
/// license to treat the sweep as complete. When the only fault is that
/// processes of other users survived, the error is an [`OutOfReach`]. It
/// names those the passes found. One that such a program starts after the
/// last pass is in nobody's list, and once its parent has ended nothing finds
/// it again, like any detached program (R-EWWP0).
///
/// Residual, and the reason [`reap_process_tree`] exists on top of this:
/// a descendant that `exec`'d with a scrubbed environment after
/// reparenting to init is invisible to both the PPID closure (wrong
/// parent) and the marker scan (marker gone), and survives this sweep. For
/// a launch in a scope the cgroup catches it before this ever runs; for one
/// without, that gap is open. This sweep is the whole mechanism for unscoped
/// launches (macOS, and Linux sessions and tabs from earlier releases), and
/// the fallback when a scope or an explicit root cannot be confirmed gone.
/// Confirmed scopes otherwise replace this machine-wide walk.
async fn kill_process_tree(
    roots: impl IntoIterator<Item = (u32, u64)>,
    session_id: &str,
    target: &SweepTarget,
    hangup_main: bool,
) -> anyhow::Result<()> {
    kill_process_tree_with_grace(
        roots,
        session_id,
        target,
        KILL_GRACE,
        hangup_main,
        &send_signal,
    )
    .await
}

/// [`kill_process_tree`] with the SIGTERM grace bound and the signalling
/// call as parameters.
///
/// Production always passes [`KILL_GRACE`]; the parameter exists so a test
/// can hand in a bound long enough that "the wait ended early" is a
/// margin of seconds rather than a race against scheduler noise, and one
/// short enough that "the wait ran its full length" does not slow the
/// suite. Nothing else about the escalation varies with it. `send` is
/// [`send_signal`] in production; a test passes one that refuses, to stand
/// for a process of another user.
async fn kill_process_tree_with_grace(
    roots: impl IntoIterator<Item = (u32, u64)>,
    session_id: &str,
    target: &SweepTarget,
    grace: Duration,
    hangup_main: bool,
    send: &(impl Fn(u32, i32) -> std::io::Result<()> + Sync),
) -> anyhow::Result<()> {
    let mut errors: Vec<String> = Vec::new();

    // The roots enter as SEEDS — identities, not bare numbers — so each is
    // validated exactly like every other carried-forward pid. The identities
    // were captured by the caller before anything was killed
    // (`reap_process_tree`), which matters now that a cgroup kill and its
    // grace period can run first: a root pid read before that window and
    // trusted after it could name a completely unrelated process by the
    // time this walk starts. There is usually one root, the terminal the
    // operation is about; Delete passes one per terminal its session still
    // has, and the PPID closure expands from all of them alike.
    let seed = ProcessTree {
        identities: roots.into_iter().collect(),
        parents: HashMap::new(),
        hangup: HashSet::new(),
        others: HashSet::new(),
    };
    let mut found = enumerate_or_reuse(None, session_id, &seed, target, &mut errors).await;
    errors.extend(signal_sweep(
        &found.identities,
        libc::SIGTERM,
        session_id,
        target,
        send,
    ));
    // Hang up the shell processes too. An interactive shell ignores SIGTERM
    // (bash does, absent a trap) but exits on SIGHUP, which is the signal
    // its terminal closing would have delivered. A shell reap hangs
    // up everything it holds, decided here rather than during
    // enumeration so the rule survives an enumeration failure, where the
    // caller's seed (the terminal root alone) stands in for the walk.
    let to_hang_up: HashMap<u32, u64> = match target {
        _ if hangup_main || matches!(target, SweepTarget::Tab(_)) => found.identities.clone(),
        _ => found
            .identities
            .iter()
            .filter(|&(&pid, &start)| {
                found.hangup.contains(&pid)
                    || matches!(target, SweepTarget::WholeSession(tabs) if tabs.contains(&ProcessRoot { pid, start }))
            })
            .map(|(&pid, &starttime)| (pid, starttime))
            .collect(),
    };
    errors.extend(signal_sweep(
        &to_hang_up,
        libc::SIGHUP,
        session_id,
        target,
        send,
    ));

    // The grace is a bounded wait on everything just signalled, not a
    // fixed sleep: it ends as soon as every one of those pids is confirmed
    // gone, and runs out the bound otherwise. Read errors met here are
    // dropped on purpose — nothing is decided during the grace, and the
    // post-SIGKILL confirmation re-reads every survivor and reports what it
    // still cannot read then. An empty `found` ends the wait at once.
    let _ = poll_until_gone(&found.identities, grace).await;

    found = enumerate_or_reuse(None, session_id, &found, target, &mut errors).await;
    errors.extend(signal_sweep(
        &found.identities,
        libc::SIGSTOP,
        session_id,
        target,
        send,
    ));
    let mut stopped = StoppedProcessGuard::new();
    stopped.record(&found.identities);

    let mut quiesce = Quiesce::Settled;
    let mut quiesce_growth = Vec::new();
    for pass in 1..=MAX_QUIESCE_PASSES {
        let next = enumerate_or_reuse(None, session_id, &found, target, &mut errors).await;
        // Identity, not just pid: a pid present in BOTH `found` and `next`
        // but with a DIFFERENT starttime is not the same process anymore
        // — the old one died and the kernel already recycled its number —
        // so it counts as newly found here and gets SIGSTOPped like any
        // other survivor, rather than being silently treated as already
        // handled because its number happened to repeat.
        let newly_found = record_quiesce_pass(pass, &found, &next, &mut quiesce_growth);
        quiesce = Quiesce::after_pass(&newly_found, &next);
        found = next;
        if quiesce == Quiesce::Settled {
            break;
        }
        stopped.record(&newly_found);
        errors.extend(signal_sweep(
            &newly_found,
            libc::SIGSTOP,
            session_id,
            target,
            send,
        ));
    }
    let kill_set = stopped.kill_set(&found.identities);
    errors.extend(signal_sweep(
        &kill_set,
        libc::SIGKILL,
        session_id,
        target,
        send,
    ));
    stopped.disarm();
    let (out_of_reach, unconfirmed) = confirm_gone(&kill_set, KILL_CONFIRM_TIMEOUT, send).await;
    errors.extend(unconfirmed);
    if quiesce.is_fault(out_of_reach.is_some()) {
        // This diagnostic explains why the bounded fixpoint failed. It leads
        // the list so earlier per-process failures cannot push it beyond
        // `summarize_errors`' detail cap on the noisy hosts that need it most.
        prioritize_quiesce_failure(&mut errors, &quiesce_growth);
    }

    match out_of_reach {
        Some(survivors) if errors.is_empty() => return Err(survivors.into()),
        // Beside another fault this is one more line of the report, first
        // because it is the one the user can act on.
        Some(survivors) => {
            errors.insert(0, survivors.to_string());
            let ordinary = format!("process-tree kill hit {}", summarize_errors(&errors));
            errors[0] = SurvivorEvidence(&survivors).to_string();
            let evidence = format!("process-tree kill hit {}", summarize_errors(&errors));
            return Err(SweepDiagnostic { ordinary, evidence }.into());
        }
        None => {}
    }
    if errors.is_empty() {
        Ok(())
    } else {
        anyhow::bail!("process-tree kill hit {}", summarize_errors(&errors))
    }
}

/// The scope unit one launch runs in, or `None` when it selected the
/// portable sweep alone (or when its id cannot name a unit at all).
///
/// The ONE place a unit name is produced for an existing launch, so the
/// derivation cannot drift between the code that records a selection and
/// the code that acts on it. Derived rather than read back from the store
/// on purpose: see `store::StoredSession::launch_scoped`.
pub(crate) fn launch_scope_unit(id: &str, generation: i64, scoped: bool) -> Option<String> {
    scoped
        .then(|| crate::scope::unit_name(id, generation))
        .flatten()
}

/// Scope names a teardown may try before its portable sweep.
///
/// `recorded` holds units the saved launch or tab state says actually existed.
/// That evidence is why a cached negative manager verdict is asked about
/// again each time. `derived` is rediscovered or re-derived state:
/// useful on a usable manager, but deliberately skippable where the manager
/// is absent because it does not prove a unit ever existed. Keeping the two
/// sets separate prevents a launch-glob result for the current generation
/// from downgrading the row's stronger evidence.
#[derive(Default)]
pub(crate) struct ScopeUnits {
    /// A test of Delete's combined verdict needs the portable failure
    /// before it is combined with a scope failure. The later survivor
    /// hook alone cannot distinguish those failures once flattened.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) sweep_error: Option<anyhow::Error>,
    recorded: Vec<String>,
    derived: Vec<String>,
    /// Scope names also encode re-probe policy, so even a `recorded` name
    /// is not proof every target was contained (legacy tabs are inferred).
    /// Required unscoped or uncertain targets keep this true across merges.
    needs_sweep: bool,
    /// A deleted launch can share its marker with a restored run. Its startup retry may
    /// inspect the recorded scope without examining the rest of the session's processes.
    scope_only: bool,
    /// Initial signal policy for the main launch, shared by scope and portable cleanup.
    hangup_main: bool,
}

impl ScopeUnits {
    /// First-class shells need a hangup to save history. Use the saved launch, so retries and both cleanup routes
    /// use the same policy without inspecting the command line or changing which processes the reap owns.
    pub(crate) fn with_main_launch(mut self, launch: &farhelm_proto::SessionLaunch) -> Self {
        self.hangup_main = launch.is_shell();
        self
    }

    /// Start with a scope selection read from a durable launch row.
    pub(crate) fn recorded(unit: Option<String>) -> Self {
        Self {
            needs_sweep: unit.is_none(),
            recorded: unit.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Start with names that a teardown inferred without durable evidence.
    pub(crate) fn derived(derived: Vec<String>) -> Self {
        Self {
            derived,
            needs_sweep: true,
            ..Self::default()
        }
    }

    /// A tab's own scope unit, by whether its tag records it was opened
    /// `scoped`: a scoped tab has its unit handled like a recorded one, while
    /// an unscoped tab's name is only a guess, and the portable sweep stays
    /// required for it.
    pub(crate) fn tab(unit: Option<String>, scoped: bool) -> Self {
        if scoped {
            Self::recorded(unit)
        } else {
            Self::derived(unit.into_iter().collect())
        }
    }

    /// Unreadable selection is not evidence of containment. Keep optional
    /// scope handles, but require the portable fallback for this target.
    pub(crate) fn require_sweep(&mut self) {
        self.needs_sweep = true;
    }

    /// A tab's recorded scope is evidence that Delete must confirm it.
    /// Names without that evidence can help cleanup on a usable manager.
    pub(crate) fn extend_tab(&mut self, unit: Option<String>, scoped: bool) {
        self.needs_sweep |= unit.is_none() || !scoped;
        if scoped {
            self.recorded.extend(unit);
        } else {
            self.derived.extend(unit);
        }
    }

    /// Whether anything on record says that a unit existed. Then a manager
    /// that is definitely unusable refuses a Delete instead of leaving it to
    /// the sweep (R-TMNM3).
    pub(crate) fn has_recorded(&self) -> bool {
        !self.recorded.is_empty()
    }

    /// Let caller-metadata tests observe the fact Delete must preserve,
    /// without launching real hosts just to test scope selection.
    #[cfg(test)]
    pub(crate) fn needs_sweep(&self) -> bool {
        self.needs_sweep
    }

    /// Add independently discovered names without changing their provenance.
    pub(crate) fn extend_derived(&mut self, units: impl IntoIterator<Item = String>) {
        self.derived.extend(units);
    }

    /// Remove duplicate work while retaining recorded precedence.
    ///
    /// The launch-generation glob includes the current launch. Removing a
    /// duplicate only from `derived` means a cached-negative host still sees
    /// that current unit as the durable row's evidence rather than as a
    /// speculative name.
    pub(crate) fn normalize(&mut self) {
        self.recorded.sort();
        self.recorded.dedup();
        self.derived.retain(|unit| !self.recorded.contains(unit));
        self.derived.sort();
        self.derived.dedup();
    }
}

/// Reap through confirmed scopes, falling back to the portable sweep when
/// containment or a carried process root is not enough to confirm cleanup.
///
/// This is the ONE entry point every stop, delete, and restart-reap goes
/// through, so callers cannot disagree about when a machine-wide walk is
/// necessary. Terminal cleanup remains each caller's responsibility.
///
/// # When the scope is enough
///
/// Complete containment of the required targets, at least one named scope,
/// a usable manager, every scope observed live then confirmed
/// collected, and no surviving validated explicit root permit skipping the
/// sweep. Root checks read only those pids, never the process table. This
/// preserves Restart's earlier-generation roots even when its named scope
/// covers only the current generation. An unreadable root takes the fallback.
/// An already-gone scope or incomplete target discovery keeps the sweep.
///
/// The maintainer chose this containment boundary on 2026-11-08 to avoid
/// reading every process's environment on scoped stops. A program that moves
/// itself into another group, or only carries a marker without belonging to
/// the scope, is outside that boundary. User-run tmux pane jobs moved outside
/// it may survive too (2026-11-10 decision). Unscoped launches keep the sweep.
///
/// # When a scope failure fails the operation
///
/// An operation whose cleanup cannot be
/// confirmed fails visibly (R-A2RY0), and confirmed means confirmed under
/// every mechanism used (R-TMNM3): a scope that could not be confirmed gone,
/// or could not be checked at all, may still hold a scrubbed daemon the sweep
/// cannot see, so a clean sweep is not enough. There is deliberately no
/// lenient mode a caller could pick. One that has nothing left to refuse
/// still says in its error or its log what was not confirmed. Delete
/// alone gets a second chance to confirm a still-loaded unit when the
/// sweep found only other users' processes. See [`OutOfReach`].
///
/// `units.recorded` holds scopes recorded by the main launch or terminal
/// tabs. `units.derived` contains names inferred later from manager globs or
/// launch and tab identities. Existence
/// is still re-checked before every kill because no name proves its unit was
/// retained rather than collected. When the cached verdict is negative, the
/// recorded set earns a new probe; it is evidence that this host had a
/// manager for the launch, whereas the derived set is not. A still-negative
/// result skips derived names quietly, but turns each recorded name into a
/// scope error, which fails the reap, since that scope may still hold
/// processes; the sweep runs either way.
///
/// `roots` are terminal root process identities, each captured by the
/// caller immediately after it observes a live terminal and before any
/// asynchronous teardown work. Most callers pass at most one (an `Option` is
/// an iterator); Delete passes every live terminal of the session, because
/// when a terminal's root process shows no marker (macOS platform binaries
/// can hide theirs) and no scope holds it, a walk from that root is the only way
/// to reach its descendants. This function validates each pair again before
/// the process walk; a changed or vanished identity is dropped as a root
/// while marker and scope discovery continue, but an unreadable one fails
/// the sweep.
pub(crate) async fn reap_process_tree(
    scopes: &crate::scope::ScopeManager,
    units: ScopeUnits,
    roots: impl IntoIterator<Item = (u32, u64)>,
    session_id: &str,
    target: &SweepTarget,
) -> anyhow::Result<Reaped> {
    reap_process_tree_with_podman_deadline(scopes, units, roots, session_id, target, None).await
}

/// Startup supplies an earlier deadline for the optional Podman pass so it
/// leaves time within startup's outer budget for ordinary process cleanup.
pub(crate) async fn reap_process_tree_with_podman_deadline(
    scopes: &crate::scope::ScopeManager,
    units: ScopeUnits,
    roots: impl IntoIterator<Item = (u32, u64)>,
    session_id: &str,
    target: &SweepTarget,
    podman_deadline: Option<tokio::time::Instant>,
) -> anyhow::Result<Reaped> {
    reap_process_tree_on_start(
        scopes,
        units,
        roots,
        session_id,
        target,
        podman_deadline,
        || {},
    )
    .await
}

/// A failed reap can still have signalled the agent. Notify callers
/// once all roots have passed preflight, before any cleanup can cause
/// an exit, including on the path that never needs a portable sweep.
pub(super) async fn reap_process_tree_on_start(
    scopes: &crate::scope::ScopeManager,
    units: ScopeUnits,
    roots: impl IntoIterator<Item = (u32, u64)>,
    session_id: &str,
    target: &SweepTarget,
    podman_deadline: Option<tokio::time::Instant>,
    on_start: impl FnOnce(),
) -> anyhow::Result<Reaped> {
    let hangup_main = units.hangup_main;
    #[cfg(all(test, target_os = "linux"))]
    let (units, sweep_error) = {
        let mut units = units;
        let error = units.sweep_error.take();
        (units, error)
    };
    reap_process_tree_with_sweep(
        scopes,
        units,
        roots,
        session_id,
        podman_deadline,
        on_start,
        |roots| async move {
            kill_process_tree(roots, session_id, target, hangup_main).await?;
            #[cfg(all(test, target_os = "linux"))]
            if let Some(error) = sweep_error {
                return Err(error);
            }
            Ok(())
        },
    )
    .await
}

/// Retry only the named scope of a deleted launch. A restored session can share the old
/// session marker, so even an empty or unconfirmed scope cannot authorize a process walk.
pub(crate) async fn reap_recorded_scope(
    scopes: &crate::scope::ScopeManager,
    unit: String,
    session_id: &str,
    podman_deadline: tokio::time::Instant,
) -> anyhow::Result<Reaped> {
    reap_process_tree_with_podman_deadline(
        scopes,
        ScopeUnits {
            scope_only: true,
            ..ScopeUnits::recorded(Some(unit))
        },
        None,
        session_id,
        &SweepTarget::AgentOnly,
        Some(podman_deadline),
    )
    .await
}

/// A failed manager probe has a retry cache. An unanswered check of an
/// individual unit does not, even when that check also timed out.
#[derive(Debug, Default)]
struct ScopeCleanup {
    manager: Option<crate::scope::NoManager>,
    units: Vec<String>,
    loaded: bool,
    timed_out: bool,
    unanswered: bool,
    swept_clean: bool,
    sweep_error: Option<anyhow::Error>,
    diagnostic: String,
}

/// Keep the complete operational detail for logs and non-interactive
/// callers. Only the manager probe is a source: exposing a partial
/// OutOfReach verdict here would let Delete recover from an unknown unit.
impl std::fmt::Display for ScopeCleanup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.diagnostic)
    }
}

impl std::error::Error for ScopeCleanup {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.manager.as_ref().map(|why| why as _)
    }
}

/// A positive probe can outlive the manager. A subsequent unit query
/// still fails with NoManager, but its timeout never enters the probe cache.
#[derive(Debug, thiserror::Error)]
#[error("checking whether the user manager still answers")]
pub(crate) struct ManagerQuery;

/// Restart probes immediately. A tab may already be on the supervisor's
/// retry list, and its internal name must stay out of the reply.
#[derive(Clone, Copy)]
pub(crate) enum CleanupAction<'a> {
    Stop,
    Restart,
    Delete,
    /// A second Delete returns the seal without repeating cleanup (R-YNYEV).
    SealedDelete,
    Tab {
        stage: &'a str,
        retry: bool,
    },
}

impl CleanupAction<'_> {
    /// A scope failure supplies its own retry timing. Keep the manual
    /// step for other users' processes, but omit it too after the seal
    /// (R-YNYEV). A blocked scope's final check happens after shutdown,
    /// so only a survivor can contribute a nested SweepDiagnostic here.
    fn sweep_detail(self, error: &anyhow::Error) -> String {
        let evidence = if let Some(survivors) = error.downcast_ref::<OutOfReach>() {
            SurvivorEvidence(survivors).to_string()
        } else if let Some(report) = error.downcast_ref::<SweepDiagnostic>() {
            report.evidence.clone()
        } else {
            return format!("{error:#}");
        };
        if matches!(self, Self::SealedDelete) {
            evidence
        } else {
            format!(
                "{evidence}. Use a terminal on that host to end any listed process running as another user"
            )
        }
    }

    /// Only a timed-out probe delays a second attempt (R-EJ80N).
    pub(crate) fn retry_advice(self, manager: Option<crate::scope::NoManager>) -> &'static str {
        use crate::scope::NoManager::*;
        match (self, manager) {
            (Self::SealedDelete, _) => {
                "Deleting the sandbox or container will end any remaining processes."
            }
            (Self::Tab { retry: true, .. }, _) => "Farhelm will keep trying.",
            (Self::Tab { .. }, Some(TimedOut)) => "Try closing the tab again in a minute.",
            (Self::Tab { .. }, Some(Unusable | NoScopes)) => {
                "Once `systemctl --user status` works on the host, try closing the tab again."
            }
            (Self::Tab { .. }, None) => "Try closing the tab again.",
            (Self::Stop | Self::Delete, Some(TimedOut)) => "Try again in a minute.",
            (_, Some(Unusable | NoScopes)) => {
                "Once `systemctl --user status` works on the host, try again."
            }
            _ => "Try again.",
        }
    }
}

/// The sweep can miss even the foreground program (R-TMNM3). Say what
/// it found and leave the unit names at the end for diagnosis.
pub(crate) fn cleanup_failure(error: &anyhow::Error, action: CleanupAction<'_>) -> String {
    use CleanupAction::*;
    let manager = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<crate::scope::NoManager>())
        .copied();
    let scope = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<ScopeCleanup>());
    let mut parts = Vec::new();
    if let Tab { stage, .. } = action {
        parts.push(stage.to_owned());
    } else {
        // A generic error below already includes the entire cause chain.
        // Only a translated failure needs its Podman report restored.
        if (scope.is_some() || manager.is_some())
            && let Some(report) = error
                .chain()
                .find_map(|cause| cause.downcast_ref::<ReapError>())
        {
            parts.push(format!("{report}."));
        }
        if matches!(action, Restart) {
            parts.push("Nothing was restarted.".into());
        }
        if scope.is_none() && manager.is_none() {
            let detail = match action {
                SealedDelete => format!(
                    "Farhelm couldn't confirm that everything this session started has ended. {} Details: {}",
                    action.retry_advice(None),
                    action.sweep_detail(error)
                ),
                Delete => format!(
                    "Farhelm couldn't confirm that everything this session started has ended, so the session was kept: {error:#}"
                ),
                _ => format!(
                    "Farhelm couldn't confirm that everything this session started has ended: {error:#}"
                ),
            };
            parts.push(detail);
            return parts.join(" ");
        }
        parts.push(if scope.is_some_and(|s| s.swept_clean) {
            "Farhelm found no remaining processes it could identify, but couldn't confirm that everything this session started has ended.".into()
        } else {
            "Farhelm couldn't confirm that everything this session started has ended.".into()
        });
        if matches!(action, Delete) {
            parts.push("The session was kept.".into());
        }
    }
    if let Some(why) = manager {
        parts.push(format!("{why}."));
    }
    if let Some(scope) = scope {
        if scope.loaded {
            parts.push(
                "The host still reports a group of processes after Farhelm tried to stop it."
                    .into(),
            );
        }
        if scope.timed_out {
            parts.push("The host took too long to answer a check for remaining processes.".into());
        }
        if scope.unanswered {
            parts.push("The host couldn't report whether processes remain.".into());
        }
        if !matches!(action, Tab { .. })
            && let Some(other) = &scope.sweep_error
        {
            parts.push(format!(
                "Farhelm also couldn't finish checking processes: {}.",
                action.sweep_detail(other).trim_end_matches('.')
            ));
        }
    }
    let retry = manager
        .filter(|why| *why != crate::scope::NoManager::TimedOut || !error.is::<ManagerQuery>());
    parts.push(action.retry_advice(retry).into());
    if !matches!(action, Tab { .. })
        && let Some(scope) = scope
    {
        parts.push(format!("Systemd: {}", scope.units.join(", ")));
    }
    parts.join(" ")
}

/// Keep the machine-wide walk lazy and injectable: tests can refuse any
/// invocation, proving that scope-only cleanup does not enumerate processes.
/// Production supplies the unchanged portable sweep through the sole wrapper.
async fn reap_process_tree_with_sweep<F, Fut>(
    scopes: &crate::scope::ScopeManager,
    units: ScopeUnits,
    roots: impl IntoIterator<Item = (u32, u64)>,
    session_id: &str,
    _podman_deadline: Option<tokio::time::Instant>,
    on_start: impl FnOnce(),
    sweep: F,
) -> anyhow::Result<Reaped>
where
    F: FnOnce(Vec<(u32, u64)>) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<()>>,
{
    // The caller captured these pairs at its terminal liveness boundary,
    // before any asynchronous teardown work. Re-read each here before
    // adopting its root process as a PPID root: if that process exited and
    // the kernel recycled its number during that gap, the replacement must
    // never seed this sweep.
    let mut validated = Vec::new();
    for identity in roots {
        validated.extend(validate_root_identity(Some(identity), session_id)?);
    }
    on_start();

    if units.recorded.is_empty() && units.derived.is_empty() {
        debug!(
            session = %session_id,
            "no cgroup scope recorded for this teardown; the process-tree sweep is the \
             whole mechanism"
        );
    }
    // A derived name proves nothing by itself: delete names tabs without
    // knowing whether that launch used a scope.
    // A unit recorded by the launch or tab
    // proves a manager existed when it started, so the manager is asked
    // again when the cached answer is negative.
    // If it still says no, the sweep below remains the whole
    // mechanism; if it says yes, `kill_scope` settles every name normally.
    // A recorded unit that cannot be checked is an unconfirmed cleanup, not a
    // clean one: the launch ran in a scope, the scope may still hold a
    // scrubbed daemon, and nothing here can look. It becomes a scope error,
    // which fails the reap (R-TMNM3: believing there is no user manager does
    // not excuse skipping a scope the launch had). The sweep still runs.
    let mut needs_sweep = units.needs_sweep;
    let scope_only = units.scope_only;
    let mut failure = ScopeCleanup::default();
    let mut scope_errors: Vec<String> = Vec::new();
    let hangup_main = units.hangup_main;
    let usable = if units.has_recorded() {
        failure.manager = scopes.reprobe().await.err();
        failure.manager.is_none()
    } else {
        scopes.available().await
    };
    let units: Vec<&String> = if usable {
        units.recorded.iter().chain(&units.derived).collect()
    } else {
        if !units.derived.is_empty() {
            debug!(
                session = %session_id,
                "this host has no systemd user manager, so derived scope names are skipped; \
                 the process-tree sweep is the whole mechanism"
            );
        }
        for unit in &units.recorded {
            warn!(
                session = %session_id, unit = %unit,
                "this launch or tab ran in a scope but this host's systemd user manager is not \
                 usable now, so the scope cannot be checked"
            );
            failure.units.push(unit.clone());
            scope_errors.push(format!(
                "scope {unit} could not be checked because this host's systemd user manager is \
                     not usable now, so its cgroup may still hold processes"
            ));
        }
        Vec::new()
    };
    // Podman's own stop gives conmon time to update its records before the
    // same scope is signalled. A failed stop leaves the usual reaper in charge.
    #[cfg(target_os = "linux")]
    let podman_failures =
        podman::stop_before_signals(scopes, &units, session_id, _podman_deadline).await;
    #[cfg(not(target_os = "linux"))]
    let podman_failures = Vec::new();
    let report = Reaped { podman_failures };

    // Every unit is killed even when an earlier one failed, for
    // `kill_scope`'s own accumulate-never-short-circuit reason one level
    // up: a delete that stopped at the first unresponsive tab scope would
    // skip the agent's, which is the one most likely to have worked.
    let had_scopes = !units.is_empty();
    let mut blocked_scopes = Vec::new();
    for unit in units {
        match kill_scope(scopes, unit, session_id, hangup_main).await {
            Ok(was_live) => needs_sweep |= !was_live,
            Err(e) => {
                if e.still_loaded {
                    blocked_scopes.push(unit.clone());
                }
                failure.units.push(unit.clone());
                failure.loaded |= e.still_loaded;
                match e.query_failure {
                    Some(crate::scope::ProbeFailureShape::Timeout) => failure.timed_out = true,
                    Some(crate::scope::ProbeFailureShape::Error) => failure.unanswered = true,
                    None => {}
                }
                scope_errors.push(e.message);
            }
        }
    }
    let scope_error = (!scope_errors.is_empty()).then(|| scope_errors.join("; "));

    if scope_only {
        return match scope_error {
            Some(error) => {
                failure.diagnostic =
                    format!("the recorded scope could not be confirmed gone ({error})");
                Err(failure.into())
            }
            None => Ok(report),
        };
    }

    if !needs_sweep && had_scopes && scope_error.is_none() {
        // Reuse the confirmation oracle with no wait: only these identities
        // are read. Zombies and reused pids are gone; unreadable roots remain
        // unconfirmed and therefore require the portable fallback.
        let roots = validated.iter().copied().collect();
        let (survivors, errors) = poll_until_gone(&roots, Duration::ZERO).await;
        if survivors.is_empty() && errors.is_empty() {
            return Ok(report);
        }
    }

    let swept = match (sweep(validated).await, scope_error) {
        (Ok(()), Some(e)) => {
            failure.swept_clean = true;
            failure.diagnostic = format!(
                "the process-tree sweep found no survivors, but the named cgroup scope(s) could not be confirmed gone ({e})"
            );
            Err(failure.into())
        }
        (Ok(()), None) => Ok(()),
        (Err(mut sweep), Some(e)) => {
            // A single unknown scope, or a sweep that couldn't inspect a
            // process, must keep Delete from closing the hosts. The nested
            // error is for display only, never a source or a partial verdict.
            if usable
                && blocked_scopes.len() == scope_errors.len()
                && let Some(survivors) = sweep.downcast_mut::<OutOfReach>()
            {
                warn!(session = %session_id, error = %e, "scopes stayed loaded beside another user's processes");
                survivors.blocked_scopes = blocked_scopes;
                Err(sweep)
            } else {
                failure.diagnostic =
                    format!("a cgroup scope also could not be fully torn down ({e}): {sweep:#}");
                failure.sweep_error = Some(sweep);
                Err(failure.into())
            }
        }
        (Err(sweep), None) => Err(sweep),
    };
    match swept {
        Ok(()) => Ok(report),
        Err(cause) if !report.podman_failures.is_empty() => Err(ReapError {
            reaped: report,
            cause,
        }
        .into()),
        Err(error) => Err(error),
    }
}

/// A process's `(pid, start time)` identity as a sweep root, for tests that
/// root a sweep at a process they started, the way a lifecycle verb roots it
/// at a terminal host's pinned child (`HostTerminal::sweep_root`). `Ok(None)` for
/// a process that is gone.
#[cfg(test)]
pub(crate) fn capture_process_identity(pid: u32) -> anyhow::Result<Option<(u32, u64)>> {
    match procs::read_process(pid) {
        Ok(Some((_, starttime, _))) => Ok(Some((pid, starttime))),
        Ok(None) => Ok(None),
        Err(error) => Err(anyhow::anyhow!("could not read process {pid}: {error}")),
    }
}

/// Admit a carried root identity only while the process table still reports
/// the same `(pid, start time)` pair. A missing or changed row deliberately
/// returns `Ok(None)`, leaving marker and scope discovery to reap what it can
/// without walking a recycled root. A row that cannot be read is an
/// `Err`: the root may still be running, and sweeping without it could report
/// a clean result while its unmarked descendants live on (R-TMNM3:
/// unexamined is unconfirmed, never gone).
fn validate_root_identity(
    identity: Option<(u32, u64)>,
    session_id: &str,
) -> anyhow::Result<Option<(u32, u64)>> {
    let Some((pid, expected_starttime)) = identity else {
        return Ok(None);
    };
    root_from_read(
        pid,
        expected_starttime,
        procs::read_process(pid),
        session_id,
    )
}

/// [`validate_root_identity`]'s decision over one process-table read, split
/// out so the unreadable case can be tested without an unreadable process.
fn root_from_read(
    pid: u32,
    expected_starttime: u64,
    read: Result<Option<(u32, u64, procs::ProcessState)>, String>,
    session_id: &str,
) -> anyhow::Result<Option<(u32, u64)>> {
    match read {
        Ok(Some((_, starttime, _))) if starttime == expected_starttime => {
            Ok(Some((pid, starttime)))
        }
        Ok(Some((_, actual_starttime, _))) => {
            debug!(
                session = %session_id,
                pid,
                expected_starttime,
                actual_starttime,
                "root process identity changed before reaping; refusing it as the sweep root"
            );
            Ok(None)
        }
        Ok(None) => {
            debug!(
                session = %session_id,
                pid,
                expected_starttime,
                "root process disappeared before reaping; relying on marker and scope discovery"
            );
            Ok(None)
        }
        Err(error) => Err(anyhow::anyhow!(
            "could not re-read the terminal's process {pid} before reaping it ({error}); \
             refusing to report its process tree cleaned up"
        )),
    }
}

/// How long [`kill_scope`] waits for a killed unit to actually go away
/// before reporting the cgroup unconfirmed.
///
/// `systemctl kill` returns once the signals are DELIVERED, which is not
/// the same as the cgroup being empty — the same distinction
/// [`confirm_gone`] exists for on the sweep's side, and for the same
/// reason: an uncollected unit means processes this stop was supposed to
/// end may still be running. Generous enough for an ordinary teardown,
/// bounded because the caller (a user waiting on a stop, or a restart
/// about to relaunch) cannot wait forever on a manager that has stopped
/// collecting units.
const SCOPE_CONFIRM_TIMEOUT: Duration = Duration::from_secs(2);

/// Poll interval within [`SCOPE_CONFIRM_TIMEOUT`].
const SCOPE_CONFIRM_POLL: Duration = Duration::from_millis(50);

/// Poll interval of the SIGTERM grace in [`kill_scope`]. Coarser than
/// [`SCOPE_CONFIRM_POLL`] because every poll is a `systemctl` process,
/// and a grace that runs out (an agent that ignores SIGTERM) would at the
/// confirmation cadence spawn a hundred of them per stop; a stop that ends
/// up to 200 ms after the unit retired is not a latency anyone notices.
const SCOPE_GRACE_POLL: Duration = Duration::from_millis(200);

/// SIGTERM the whole scope, wait up to the same grace the sweep gives for
/// the unit to retire on its own, SIGKILL it if it has not, and confirm
/// the unit actually went away — the existing escalation, mapped onto
/// cgroup operations.
///
/// The mapping is deliberately partial, and honestly so. `kill_process_tree`
/// has five phases (TERM, grace, SIGSTOP-quiesce to a fixpoint, KILL,
/// confirm); this has four, because quiescing has nothing to do here:
/// it exists to stop a dying process from forking a child the NEXT
/// enumeration would miss, and a cgroup needs no enumeration — a child
/// forked during teardown lands in the same cgroup its parent is in and
/// dies to the same `systemctl kill`. Every other phase carries its
/// meaning across: a well-behaved agent still gets up to [`KILL_GRACE`]
/// to exit on SIGTERM before anything unkillable happens to it (and the
/// wait ends the moment the unit retires, so a quick exit costs a quick
/// stop), and the unit's disappearance is confirmed rather than assumed,
/// because `systemctl kill` returning only proves delivery.
///
/// # Errors accumulate; nothing short-circuits
///
/// Every step runs even when an earlier one failed, and the failures are
/// aggregated. This is not defensive style — a transient failure at the
/// existence check or the SIGTERM used to `?` straight out of this
/// function, skipping the SIGKILL that is the step most likely to have
/// worked, and leaving a cgroup full of processes the caller was told
/// nothing about. The one exception is a unit the manager reports as
/// ALREADY GONE, which is a definitive answer rather than a failure and
/// ends the escalation with nothing to do.
///
/// # The unit's disappearance is the verdict; exit statuses are advisory
///
/// `systemctl kill`'s exit status is NOT trusted as the outcome of the
/// kill. It is evidence, kept for the diagnostic when the teardown is
/// genuinely unconfirmed, but a unit the manager has retired outranks
/// it: a `--collect` scope is gone only once its cgroup is empty, so
/// "the unit no longer exists" is the strongest proof available that
/// every process it held is dead, whatever any earlier step reported.
///
/// The concrete reason this rule exists: on systemd 255 with cgroup v2,
/// a SIGKILL delivered through `systemctl kill` to a scope holding a
/// MULTITHREADED process kills everything and retires the unit, yet the
/// command exits 1 with "Failed to send signal SIGKILL to auxiliary
/// processes: Invalid argument" (systemd additionally walks the cgroup's
/// thread list on SIGKILL, and opening a pid reference for a non-leader
/// thread fails with EINVAL on kernels of that era; reproduced on
/// 255.4 / Linux 6.8). Every node-based agent is multithreaded, and an
/// agent that does not exit within [`KILL_GRACE`] reaches the SIGKILL,
/// so on such hosts this was the COMMON path for a delete, not an edge
/// case; treating that exit status as a failed teardown is what refused
/// every Replace of a running claude session on 0.6.0-rc.4 (an unconfirmed
/// scope fails the reap, which is correct for a unit that SURVIVES and must
/// stay).
/// The error text is deliberately not matched anywhere; the shape of
/// the decision — retired unit wins, surviving unit refuses — is what
/// stays true across systemd versions.
///
/// "Retired means empty" is systemd's ordinary `--collect` behavior, not
/// a law: an operator's `systemctl stop` running past its timeout, or a
/// user manager restarted without its state, can drop a unit whose
/// processes still run. `reap_process_tree` checks its carried roots, but
/// otherwise trusts collection after signalling. The returned boolean is true
/// only when the unit was observed live first; already-gone or initially
/// unconfirmed units retain the portable sweep, even if escalation succeeds.
async fn kill_scope(
    scopes: &crate::scope::ScopeManager,
    unit: &str,
    session_id: &str,
    hangup_main: bool,
) -> Result<bool, ScopeFailure> {
    kill_scope_with_grace(scopes, unit, session_id, KILL_GRACE, hangup_main).await
}

/// Describe only the derived target scope, never broad host process state.
/// Membership is a capped best-effort snapshot; systemd selects recipients at
/// its later signal call, so these diagnostics do not claim exact delivery.
async fn signal_scope(
    scopes: &crate::scope::ScopeManager,
    unit: &str,
    session_id: &str,
    signal: &str,
) -> anyhow::Result<()> {
    let snapshot = scopes.process_snapshot(unit).await;
    let tab = unit
        .strip_prefix(&format!("farhelm-{session_id}-tab-"))
        .and_then(|tail| tail.strip_suffix(".scope"));
    info!(session = %session_id, tab = ?tab, unit, signal,
        member_snapshot = ?snapshot.as_ref().map(|(pids, _)| pids),
        snapshot_available = snapshot.is_some(),
        snapshot_truncated = snapshot.as_ref().is_some_and(|(_, capped)| *capped),
        "signalling cgroup scope; member snapshot can race delivery");
    scopes.kill(unit, signal).await
}

/// [`kill_scope`] with the SIGTERM grace bound as a parameter, for the
/// same reason [`kill_process_tree_with_grace`] has one: a test can make
/// "ended early" and "ran the full bound" each unambiguous.
async fn kill_scope_with_grace(
    scopes: &crate::scope::ScopeManager,
    unit: &str,
    session_id: &str,
    grace: Duration,
    hangup_main: bool,
) -> Result<bool, ScopeFailure> {
    // Two buckets on purpose. `advisory` holds what `systemctl` REPORTED
    // (a failed existence check, a non-zero kill exit); the confirmation
    // below decides whether those reports were about anything real.
    let mut advisory: Vec<String> = Vec::new();
    let was_live = match scopes.exists(unit).await {
        Ok(false) => {
            // Ordinary, not exceptional: `--collect` disposes of a scope
            // the moment its last process exits, so every stop of an
            // already-exited agent takes this path.
            debug!(
                session = %session_id, unit,
                "the launch's cgroup scope is already gone"
            );
            return Ok(false);
        }
        Ok(true) => true,
        // "Cannot tell" is not "gone": the escalation proceeds, because
        // refusing to signal a unit that may well be full of processes is
        // the strictly worse failure.
        Err(e) => {
            advisory.push(format!("checking whether scope {unit} still exists: {e:#}"));
            false
        }
    };
    info!(
        session = %session_id, unit,
        "killing the launch's cgroup scope before checking whether a process-tree sweep is needed"
    );
    if let Err(e) = signal_scope(scopes, unit, session_id, "SIGTERM").await {
        advisory.push(format!("{e:#}"));
    }
    // A tab or first-class shell ignores SIGTERM and can save its history
    // on the hangup its terminal closing would send. An agent's graceful
    // SIGTERM handling needs the grace period.
    if (hangup_main || crate::scope::is_tab_unit(unit))
        && let Err(e) = signal_scope(scopes, unit, session_id, "SIGHUP").await
    {
        advisory.push(format!("{e:#}"));
    }
    // The grace is a bounded wait for the unit to retire on its own, not a
    // fixed sleep, and its final answer doubles as the re-check before
    // SIGKILL. Re-checked rather than killed unconditionally, unlike the
    // sweep's own SIGKILL (which signals pids, where an already-dead one is
    // a harmless ESRCH): here the polite case is the COMMON case — an agent
    // that exits on SIGTERM empties its cgroup, `--collect` retires the
    // unit immediately, and a SIGKILL aimed at a retired unit is a hard
    // `systemctl` error, which would make every clean stop report a scope
    // failure. A check that itself fails counts as "still there", since the
    // honest response to "cannot tell" is to try.
    if !wait_for_scope_to_retire(scopes, unit, grace).await
        && let Err(e) = signal_scope(scopes, unit, session_id, "SIGKILL").await
    {
        advisory.push(format!("{e:#}"));
    }
    match confirm_scope_gone(scopes, unit).await {
        Ok(()) => {
            // The unit retired, so its cgroup emptied: whatever the
            // signalling steps reported, the teardown happened. Logged
            // rather than dropped, because on an affected systemd this
            // fires on every SIGKILLed multithreaded agent, and the
            // journal is where someone chasing "why does every delete
            // warn" will look.
            if !advisory.is_empty() {
                warn!(
                    session = %session_id, unit,
                    error = %summarize_errors(&advisory),
                    "the cgroup scope retired after its kill, so the teardown succeeded; the \
                     manager's report(s) along the way — a failed existence check or a kill \
                     exit status — are advisory, since neither is trusted over the unit's \
                     disappearance"
                );
            }
            Ok(was_live)
        }
        Err(e) => {
            // Unconfirmed: the unit is still loaded, or the manager
            // stopped answering. Now every earlier report is evidence
            // about a teardown that may not have happened, and all of it
            // goes to the caller.
            let mut errors = vec![e.message];
            errors.extend(advisory);
            Err(ScopeFailure {
                still_loaded: e.still_loaded,
                query_failure: e.query_failure,
                message: format!(
                    "tearing down cgroup scope {unit} hit {}",
                    summarize_errors(&errors)
                ),
            })
        }
    }
}

/// Poll `unit`'s existence at the [`SCOPE_GRACE_POLL`] cadence until it
/// is gone (`true`) or `timeout` elapses (`false`) — the SIGTERM grace of
/// [`kill_scope`].
///
/// Unlike [`confirm_scope_gone`], a manager that cannot be asked is not an
/// error here: nothing is decided during the grace except whether the
/// SIGKILL is still needed, and "cannot tell" resolves to "send it", the
/// direction that never leaves a live cgroup behind. The first check is
/// immediate, so an agent that died to SIGTERM before this is even asked
/// costs no wait at all.
async fn wait_for_scope_to_retire(
    scopes: &crate::scope::ScopeManager,
    unit: &str,
    timeout: Duration,
) -> bool {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        if let Ok(false) = scopes.exists(unit).await {
            return true;
        }
        if tokio::time::Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(SCOPE_GRACE_POLL).await;
    }
}

/// Only an affirmative last answer can justify trying a terminal
/// hangup. Earlier failures to signal another user's processes are
/// advisory and don't change that answer.
#[derive(Debug)]
struct ScopeFailure {
    still_loaded: bool,
    query_failure: Option<crate::scope::ProbeFailureShape>,
    message: String,
}

/// Poll until `unit` is gone, or [`SCOPE_CONFIRM_TIMEOUT`] elapses.
///
/// A unit that outlives its SIGKILL is a cgroup that still holds
/// processes — systemd retires a `--collect` scope as soon as its last
/// member exits — so "still there" is the one answer that must not be
/// read as success. A manager that cannot be ASKED is reported for the
/// same reason: an unconfirmed teardown is unconfirmed either way.
async fn confirm_scope_gone(
    scopes: &crate::scope::ScopeManager,
    unit: &str,
) -> Result<(), ScopeFailure> {
    let deadline = tokio::time::Instant::now() + SCOPE_CONFIRM_TIMEOUT;
    loop {
        // Carried out of the match rather than accumulated across rounds, so
        // the message on timeout describes THIS round's reason — a unit that
        // is still loaded, or a manager that stopped answering — and never a
        // stale one from a condition that has since changed.
        let why_not_gone = match scopes.exists(unit).await {
            Ok(false) => return Ok(()),
            Ok(true) => None,
            Err(e) => Some(e),
        };
        if tokio::time::Instant::now() >= deadline {
            let still_loaded = why_not_gone.is_none();
            let query_failure = why_not_gone
                .as_ref()
                .map(crate::scope::classify_probe_failure);
            let error = match why_not_gone {
                Some(e) => e.context(format!(
                    "could not confirm scope {unit} was collected within \
                     {SCOPE_CONFIRM_TIMEOUT:?}"
                )),
                None => anyhow::anyhow!(
                    "scope {unit} was still loaded {SCOPE_CONFIRM_TIMEOUT:?} after its SIGKILL, \
                     so its cgroup may still hold processes"
                ),
            };
            return Err(ScopeFailure {
                still_loaded,
                query_failure,
                message: format!("{error:#}"),
            });
        }
        tokio::time::sleep(SCOPE_CONFIRM_POLL).await;
    }
}

/// Bounds how many individual error strings [`summarize_errors`] includes
/// verbatim, so a pathological process table (a fork storm producing thousands
/// of unsignalable pids, say) cannot build an unbounded — and, chained
/// through `ControlMsg::Error`, potentially oversized — reply out of this
/// module's own error aggregation. The total count is always reported
/// even when the detail list is truncated, so a caller still learns HOW
/// BAD the sweep was, just not every last message.
const MAX_REPORTED_ERRORS: usize = 20;

/// Render an aggregated error list as `"N error(s): msg; msg; ..."`,
/// truncating the detail strings at [`MAX_REPORTED_ERRORS`] while always
/// stating the true total.
fn summarize_errors(errors: &[String]) -> String {
    let total = errors.len();
    let shown = errors
        .iter()
        .take(MAX_REPORTED_ERRORS)
        .cloned()
        .collect::<Vec<_>>()
        .join("; ");
    if total > MAX_REPORTED_ERRORS {
        format!(
            "{total} error(s), first {MAX_REPORTED_ERRORS} shown: {shown} \
             ({} more omitted)",
            total - MAX_REPORTED_ERRORS
        )
    } else {
        format!("{total} error(s): {shown}")
    }
}

/// Why a stop of a LIVE agent did not complete cleanly, split by what the
/// caller may still conclude about the agent — see [`stop_live_agent`].
///
/// The three are genuinely different answers, not shades of one failure:
/// after `Unrecorded` nothing was killed at all, after `Sweep` the agent
/// may still be running, and after `UnrecordedOutcome` it is provably
/// stopped and only the bookkeeping is behind. A restart may proceed past
/// none of the first two and (with a warning) past the third.
pub(crate) enum StopFailure {
    /// The durable stop intent could not be written, so the sweep never
    /// ran. This is the window the intent exists to close (a crash mid-kill
    /// silently converting "the user stopped this" into "the agent finished
    /// on its own"), which is why it refuses rather than killing anyway.
    Unrecorded(anyhow::Error),
    /// The kill sweep itself could not be confirmed complete — not "nothing
    /// was found to kill". A caller must be able to tell those apart
    /// (`ControlMsg::StopSession`'s docs).
    Sweep(anyhow::Error),
    /// The tree IS stopped; recording that outcome failed, so the session
    /// may list as a plain exit rather than an annotated one.
    UnrecordedOutcome(anyhow::Error),
}

impl StopFailure {
    /// Both Stop and Restart report what stopped. The action determines
    /// whether a second attempt must wait for a cached timeout to expire.
    pub(crate) fn message(&self, action: CleanupAction<'_>) -> String {
        match self {
            StopFailure::Unrecorded(e) => {
                if matches!(action, CleanupAction::Restart) {
                    format!("Farhelm couldn't record the stop, so nothing was restarted: {e:#}")
                } else {
                    format!("recording the stop failed, so nothing was killed: {e:#}")
                }
            }
            StopFailure::Sweep(e) => cleanup_failure(e, action),
            StopFailure::UnrecordedOutcome(e) => format!(
                "the session was stopped, but recording that outcome failed, so it may list \
                 as a plain exit: {e:#}"
            ),
        }
    }
}

/// Stop targets the agent whose scope the session records. Only Restart
/// settles outstanding launches and can bring more scopes to the reap.
pub(crate) async fn stop_live_agent(
    sup: &Supervisor,
    session_id: &str,
    entry: &SessionEntry,
    roots: impl IntoIterator<Item = (u32, u64)>,
) -> Result<(), StopFailure> {
    stop_live_agent_in_scopes(
        sup,
        session_id,
        entry,
        roots,
        ScopeUnits::recorded(entry.scope.clone()),
    )
    .await
}

/// Stop an agent this caller has just observed ALIVE: the durable intent,
/// the process-tree sweep, and the outcome — PLAN_M3.md item 4's stop
/// lifecycle, shared by `StopSession` and by item 9's restart.
///
/// The ORDER is the contract, and it is why this is one function rather
/// than three calls each caller makes for itself:
///
/// - The intent commits BEFORE a single signal is sent. `kill_process_tree`
///   runs for seconds — SIGTERM, a grace period, re-enumeration, SIGKILL —
///   and a crash anywhere in there used to leave a session the next startup
///   read as a plain exit, silently converting "the user stopped this" into
///   "the agent finished on its own". With the intent recorded first,
///   reload reconciles it: a dead terminal means the stop landed (annotated
///   exit), a live one means it never did (intent cleared), and a reboot
///   straddling it interrupts like any other live session.
/// - The outcome commits BEFORE the caller does anything else with its
///   success — the kill has already happened, so any crash from here on
///   must find a record that says so.
///
/// The exit code is read from the host's exit record rather than assumed.
/// A killed process usually leaves no plain code, but where it does, that
/// code is worth keeping. A record that has not arrived yet costs the code,
/// not the annotation, and a later tick's observation can still enrich the
/// record (the store's transitions are monotonic).
///
/// `roots` are the `(pid, start time)` pairs the caller captured at its own
/// liveness check: the agent's, and for a Restart also the programs that
/// earlier host starts of the session left running
/// (`Supervisor::settle_outstanding_launches`). They are passed in rather
/// than re-derived here so the sweep validates the exact processes the
/// liveness decision authorized.
///
/// Restart may also have found jobs from a launch whose host is gone.
/// Reap those scopes in the same stop, so StopCompleted still means
/// the whole sweep succeeded.
pub(super) async fn stop_live_agent_in_scopes(
    sup: &Supervisor,
    session_id: &str,
    entry: &SessionEntry,
    roots: impl IntoIterator<Item = (u32, u64)>,
    units: ScopeUnits,
) -> Result<(), StopFailure> {
    super::core::require_active_launch(&entry.info.launch)
        .map_err(|error| StopFailure::Sweep(error.into()))?;
    sup.record(session_id, entry, Transition::StopRequested)
        .await
        .map_err(StopFailure::Unrecorded)?;
    // Restart shares this agent reap and must keep tabs running. Stop's
    // handler closes tabs separately under its lifecycle claim, through
    // their own close paths, so their live roots remain available to sweep.
    let reaped = reap_process_tree(
        &sup.seams.scopes,
        units.with_main_launch(&entry.info.launch),
        roots,
        session_id,
        &SweepTarget::AgentOnly,
    )
    .await;
    let report = match reaped {
        Ok(report) => report,
        Err(error) => {
            sup.notify_podman_cleanup(entry, Reaped::from_error(&error))
                .await;
            return Err(StopFailure::Sweep(error));
        }
    };
    // The host's exit record may not have arrived right after the sweep,
    // which reads as no code; the store's monotonic enrichment lets a later
    // tick fill it in.
    let exit_code = entry.exit_code();
    // The cleanup above ended this launch's writers. Sample its spec before any
    // cleanup can remove the startup evidence; an observer may already have
    // committed the same choice, which the store preserves monotonically.
    let stopped_before_start =
        stopped_before_start(&sup.state_dir, session_id, entry.generation).await;
    let outcome = sup
        .record(
            session_id,
            entry,
            Transition::StopCompleted {
                stopped_before_start,
                exit_code,
            },
        )
        .await
        .map_err(StopFailure::UnrecordedOutcome);
    sup.notify_podman_cleanup(entry, Some(&report)).await;
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Only a manager probe timeout is cached. The same timeout on a
    /// unit query must never tell the user to wait or imply a survivor.
    /// Restart always probes afresh, even after a cached timeout.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn cleanup_advice_distinguishes_manager_probes_from_unit_queries() {
        use crate::scope::{FakeProbe, NoManager, ScopeManager};
        use CleanupAction::*;
        for probe in [true, false] {
            for why in [NoManager::TimedOut, NoManager::Unusable] {
                let answer = match (probe, why) {
                    (false, _) => FakeProbe::Usable,
                    (true, NoManager::TimedOut) => FakeProbe::TimedOut,
                    _ => FakeProbe::Absent,
                };
                let scopes = ScopeManager::fake_probing(vec![answer], Arc::new(|_| {}));
                if !probe {
                    assert!(scopes.available().await);
                    scopes.fail_questions(Some(why));
                }
                let error = reap_process_tree_with_sweep(
                    &scopes,
                    ScopeUnits::recorded(Some("private.scope".into())),
                    None,
                    "test",
                    None,
                    || {},
                    |_| async { Ok(()) },
                )
                .await
                .expect_err("the recorded group was never confirmed gone");
                assert_eq!(error.chain().any(|cause| cause.is::<NoManager>()), probe);
                for action in [
                    Stop,
                    Restart,
                    Delete,
                    Tab {
                        stage: "Tab cleanup failed.",
                        retry: false,
                    },
                ] {
                    let message = cleanup_failure(&error, action);
                    let tab = matches!(action, Tab { .. });
                    assert_eq!(
                        message.contains("in a minute"),
                        probe && why == NoManager::TimedOut && !matches!(action, Restart),
                        "{message}"
                    );
                    assert_eq!(
                        message.contains("systemctl --user status"),
                        probe && why == NoManager::Unusable,
                        "{message}"
                    );
                    assert_eq!(message.contains("private.scope"), !tab, "{message}");
                    assert!(
                        !message.contains("still loaded") && !message.contains("still reports"),
                        "{message}"
                    );
                    if !probe {
                        assert_eq!(
                            message.contains("took too long"),
                            why == NoManager::TimedOut,
                            "{message}"
                        );
                    }
                }
            }
        }
    }

    /// A recorded-only cleanup has no process sweep. A second failure
    /// during a full sweep must also survive alongside the probe result.
    #[farhelm_testtrace::test]
    async fn incomplete_cleanup_never_claims_the_program_stopped() {
        for scope_only in [true, false] {
            let scopes = crate::scope::ScopeManager::fake(false, Arc::new(|_| {}));
            let mut units = ScopeUnits::recorded(Some("private.scope".into()));
            units.scope_only = scope_only;
            let error = reap_process_tree_with_sweep(
                &scopes,
                units,
                None,
                "test",
                None,
                || {},
                |_| async {
                    assert!(!scope_only);
                    anyhow::bail!("could not read process information.")
                },
            )
            .await
            .unwrap_err();
            let message = cleanup_failure(&error, CleanupAction::Delete);
            assert!(!message.contains("program stopped"), "{message}");
            assert!(
                message.contains("session was kept") && message.contains("systemctl --user status"),
                "{message}"
            );
            assert_eq!(
                message.contains("could not read process information"),
                !scope_only,
                "{message}"
            );
        }
    }

    /// A cleanup can span several stores. Copying a name or an unseen fifth
    /// ID could direct the user's manual cleanup at the wrong container.
    /// Return exactly the four displayed IDs, in order, even if names collide.
    #[farhelm_testtrace::test]
    fn podman_warning_copies_only_the_four_ids_it_names() {
        let ids = ["a", "b", "c", "d", "e"].map(|digit| digit.repeat(64));
        let report = Reaped {
            podman_failures: ids
                .iter()
                .map(|id| PodmanFailure::new("job", id.clone()))
                .collect(),
        };
        let text = report.podman_notice().unwrap();
        assert!(text.contains(&format!(
            "job ({}), job ({}), job ({}), job ({}) and 1 more",
            ids[0], ids[1], ids[2], ids[3]
        )));
        assert!(!text.contains(&ids[4]));
        assert_eq!(report.podman_container_ids(), ids[..4]);
    }

    /// A recycled parent number must not turn the replacement process's
    /// children into members of the session being swept.
    ///
    /// This models the non-atomic Linux walk directly: the snapshot retained
    /// parent `10` at start-time `100`, then observed a later child whose PPID
    /// is also `10`, while the post-snapshot single-PID read sees that `10`
    /// now has start-time `999`. Comparing only values inside the snapshot
    /// would admit the child; the independent live identity must reject it.
    #[farhelm_testtrace::test]
    fn ppid_closure_rejects_children_of_a_recycled_parent_number() {
        let stats = HashMap::from([
            (10, (1, 100)),
            (20, (10, 200)),
            (21, (10, 210)),
            (30, (20, 300)),
        ]);
        let mut found = HashMap::from([(10, 100)]);
        let mut errors = Vec::new();
        let mut reads = Vec::new();

        expand_ppid_closure(&stats, &mut found, &mut errors, |pid| {
            reads.push(pid);
            Ok(match pid {
                10 => Some((1, 999)),
                20 => Some((10, 200)),
                _ => stats.get(&pid).copied(),
            })
        });

        assert_eq!(found, HashMap::from([(10, 100)]));
        reads.sort_unstable();
        assert_eq!(reads, vec![10, 20, 21], "each identity is read only once");
        assert!(
            errors.is_empty(),
            "PID reuse is ordinary churn, not an error"
        );
    }

    /// A stale child row must not attach to an independently owned process
    /// that reused its former parent's PID later in the same snapshot.
    ///
    /// This is the reverse ordering of the preceding race: the scan sees the
    /// child before reparenting, then sees the replacement parent. Parent-only
    /// validation accepts that false edge, so the fresh child read is the
    /// safety fence this case specifically pins.
    #[farhelm_testtrace::test]
    fn ppid_closure_rejects_a_reparented_child_of_a_recycled_parent() {
        let stats = HashMap::from([(10, (1, 999)), (20, (10, 200)), (30, (20, 300))]);
        let mut found = HashMap::from([(10, 999)]);
        let mut errors = Vec::new();
        let mut reads = Vec::new();

        expand_ppid_closure(&stats, &mut found, &mut errors, |pid| {
            reads.push(pid);
            Ok(match pid {
                20 => Some((1, 200)),
                _ => stats.get(&pid).copied(),
            })
        });

        assert_eq!(found, HashMap::from([(10, 999)]));
        assert_eq!(reads, vec![20], "a stale child cannot reach its parent");
        assert!(errors.is_empty());
    }

    /// A reused child PID must not be admitted on a matching parent number
    /// alone.
    ///
    /// The snapshot identity has start-time `200`, while the live process now
    /// wearing PID `20` has start-time `999` under the same parent. Requiring
    /// the full child identity prevents a stale row from joining the closure.
    #[farhelm_testtrace::test]
    fn ppid_closure_rejects_a_recycled_child_identity() {
        let stats = HashMap::from([(10, (1, 100)), (20, (10, 200)), (30, (20, 300))]);
        let mut found = HashMap::from([(10, 100)]);
        let mut errors = Vec::new();
        let mut reads = Vec::new();

        expand_ppid_closure(&stats, &mut found, &mut errors, |pid| {
            reads.push(pid);
            Ok(match pid {
                20 => Some((10, 999)),
                _ => stats.get(&pid).copied(),
            })
        });

        assert_eq!(found, HashMap::from([(10, 100)]));
        assert_eq!(reads, vec![20], "a reused child cannot reach its parent");
        assert!(errors.is_empty());
    }

    /// Live parent identities still admit the complete transitive tree.
    ///
    /// This is the completeness fence around the PID-reuse fix: requiring a
    /// fresh identity read must narrow only stale edges, not stop the ordinary
    /// root-child-grandchild walk or re-read one parent for every child.
    #[farhelm_testtrace::test]
    fn ppid_closure_expands_transitively_through_live_parents() {
        let stats = HashMap::from([
            (10, (1, 100)),
            (20, (10, 200)),
            (21, (10, 210)),
            (30, (20, 300)),
        ]);
        let mut found = HashMap::from([(10, 100)]);
        let mut errors = Vec::new();
        let mut reads = Vec::new();

        expand_ppid_closure(&stats, &mut found, &mut errors, |pid| {
            reads.push(pid);
            Ok(stats.get(&pid).copied())
        });

        assert_eq!(
            found,
            HashMap::from([(10, 100), (20, 200), (21, 210), (30, 300)])
        );
        reads.sort_unstable();
        assert_eq!(
            reads,
            vec![10, 20, 21, 30],
            "one live read per process participating in an admitted edge"
        );
        assert!(errors.is_empty());
    }

    /// A cached live parent must not override the child's later evidence that
    /// the edge disappeared.
    ///
    /// The closure admits and caches parent `20`, then observes that the same
    /// child `30` has been reparented. This pins the lineage invariant that
    /// makes one live read per PID safe across a transitive expansion.
    #[farhelm_testtrace::test]
    fn ppid_closure_rejects_reparented_child_despite_cached_live_parent() {
        let stats = HashMap::from([(10, (1, 100)), (20, (10, 200)), (30, (20, 300))]);
        let mut found = HashMap::from([(10, 100)]);
        let mut errors = Vec::new();
        let mut reads = Vec::new();

        expand_ppid_closure(&stats, &mut found, &mut errors, |pid| {
            reads.push(pid);
            Ok(match pid {
                30 => Some((1, 300)),
                _ => stats.get(&pid).copied(),
            })
        });

        assert_eq!(found, HashMap::from([(10, 100), (20, 200)]));
        reads.sort_unstable();
        assert_eq!(reads, vec![10, 20, 30]);
        assert!(errors.is_empty());
    }

    /// An unreadable branch must fail closed without hiding a healthy branch.
    ///
    /// One failed identity read is reported exactly once, while an independent
    /// readable root still admits its child and grandchild transitively. This
    /// keeps a local process-table failure from aborting the rest of the sweep.
    #[farhelm_testtrace::test]
    fn ppid_closure_reports_an_unreadable_parent_and_rejects_its_children() {
        let stats = HashMap::from([
            (10, (1, 100)),
            (20, (10, 200)),
            (30, (20, 300)),
            (40, (1, 400)),
            (50, (40, 500)),
            (60, (50, 600)),
        ]);
        let mut found = HashMap::from([(10, 100), (40, 400)]);
        let mut errors = Vec::new();

        expand_ppid_closure(&stats, &mut found, &mut errors, |pid| {
            if pid == 10 {
                Err("fixture read failed".to_string())
            } else {
                Ok(stats.get(&pid).copied())
            }
        });

        assert_eq!(
            found,
            HashMap::from([(10, 100), (40, 400), (50, 500), (60, 600)])
        );
        assert_eq!(
            errors,
            ["re-validating pid 10 before expanding process-tree edge: fixture read failed"]
        );
    }

    /// A parent disappearing after the snapshot is ordinary churn, not an
    /// ownership proof or a sweep failure.
    ///
    /// The matching child row is rejected when its parent is gone, descendants
    /// remain unreachable, and the cached absence avoids repeated reads.
    #[farhelm_testtrace::test]
    fn ppid_closure_quietly_rejects_children_of_a_gone_parent() {
        let stats = HashMap::from([
            (10, (1, 100)),
            (20, (10, 200)),
            (21, (10, 210)),
            (30, (20, 300)),
        ]);
        let mut found = HashMap::from([(10, 100)]);
        let mut errors = Vec::new();
        let mut reads = Vec::new();

        expand_ppid_closure(&stats, &mut found, &mut errors, |pid| {
            reads.push(pid);
            Ok((pid != 10).then(|| stats[&pid]))
        });

        assert_eq!(found, HashMap::from([(10, 100)]));
        reads.sort_unstable();
        assert_eq!(
            reads,
            vec![10, 20, 21],
            "siblings share the gone parent's one cached read"
        );
        assert!(errors.is_empty(), "ordinary process exit is not an error");
    }

    /// One sweep round over a made-up table in which processes 20 and 21 are
    /// another user's: `sudo` below the agent's shell 10, and the program it
    /// runs. Process 30 below them is this user's again, and 40 is a
    /// stranger. Nothing wears a marker, and asking another user's process
    /// for one fails the test.
    fn tree_through_another_user(seeds: &[(u32, u64)]) -> HashMap<u32, u64> {
        let listing = procs::ProcessListing {
            table: HashMap::from([
                (10, (1, 100)),
                (20, (10, 200)),
                (21, (20, 210)),
                (30, (21, 300)),
                (40, (1, 400)),
            ]),
            others: HashSet::from([20, 21]),
            soft_errors: Vec::new(),
        };
        let snapshot = marked_in(listing, &SweepTarget::AgentOnly, |pid| {
            assert!(
                pid != 20 && pid != 21,
                "another user's environment is not this user's to read"
            );
            None
        });
        let mut errors = Vec::new();
        let seeds = seeds.iter().copied().collect();
        let tree = tree_in(&snapshot, None, &seeds, &mut errors, |pid| {
            Ok(snapshot.stats.get(&pid).copied())
        });
        assert!(errors.is_empty(), "{errors:?}");
        tree.identities
    }

    /// The walk follows a session's tree through another user's processes.
    ///
    /// Why: leaving `sudo` out of the listing also hid everything below it,
    /// so Stop ended the agent, reported success, and left a program the user
    /// had started through `sudo` running, with whatever it had started.
    /// Specified: from the agent's shell the round reaches `sudo`, its root
    /// child and this user's process below that, and nothing else.
    #[farhelm_testtrace::test]
    fn the_walk_reaches_this_users_processes_below_another_users() {
        assert_eq!(
            tree_through_another_user(&[(10, 100)]),
            HashMap::from([(10, 100), (20, 200), (21, 210), (30, 300)])
        );
    }

    /// A root its caller validated stays in the result when it is another
    /// user's process.
    ///
    /// Why: that is an agent started through `sudo`. Dropping it left the
    /// sweep with nothing to stop and nothing to report.
    #[farhelm_testtrace::test]
    fn a_validated_root_of_another_user_stays_in_the_tree() {
        assert_eq!(
            tree_through_another_user(&[(20, 200)]),
            HashMap::from([(20, 200), (21, 210), (30, 300)])
        );
    }

    /// What the kernel answers for a signal to another user's process.
    fn refused() -> std::io::Result<()> {
        Err(std::io::Error::from_raw_os_error(libc::EPERM))
    }

    /// Sweep the processes marked for `session_id` with a short grace,
    /// signalling through `send`.
    async fn sweep_marked(
        session_id: &str,
        send: &(impl Fn(u32, i32) -> std::io::Result<()> + Sync),
    ) -> anyhow::Result<()> {
        let grace = Duration::from_millis(100);
        kill_process_tree_with_grace(
            None,
            session_id,
            &SweepTarget::AgentOnly,
            grace,
            false,
            send,
        )
        .await
    }

    /// The same evidence reaches both kinds of Delete. Only an ordinary
    /// Delete can act on the advice to end a process and try again.
    fn assert_sealed_evidence(error: &anyhow::Error, evidence: &str) {
        let ordinary = cleanup_failure(error, CleanupAction::Delete);
        assert_eq!(
            ordinary.to_lowercase().matches("try again").count(),
            1,
            "{ordinary}"
        );
        assert!(!ordinary.contains(".."), "{ordinary}");
        let sealed = cleanup_failure(error, CleanupAction::SealedDelete);
        assert!(
            sealed.contains(evidence)
                && sealed.contains("Deleting the sandbox or container")
                && !sealed.to_lowercase().contains("try again")
                && !sealed.contains("a terminal"),
            "{sealed}"
        );
    }

    /// A process that refuses this user's signals and still runs at the end
    /// fails the sweep, with words that name it and say what to do.
    ///
    /// Why: nothing Farhelm does ends such a process, so "try again" alone
    /// would send the user in circles, and success would be false
    /// (R-A2RY0). Specified: the error is an [`OutOfReach`], and a second
    /// look gives the same error while the process runs and none once it is
    /// gone, which is what Delete decides on.
    #[farhelm_testtrace::test]
    async fn a_survivor_that_refuses_signals_fails_the_sweep_and_says_so() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = FixtureChild(spawn_marked_process(&session_id));
        let pid = child.0.id();

        let error = sweep_marked(&session_id, &|_, _| refused())
            .await
            .expect_err("the process still runs");
        assert!(
            !marked_process_gone(pid),
            "premise: no signal reached the process"
        );
        let words = format!(
            "process {pid} runs as another user, for example through sudo, so Farhelm can't stop \
             it. End it in a terminal on that host, then try again."
        );
        assert_eq!(format!("{error:#}"), words);

        let survivors = error
            .downcast::<OutOfReach>()
            .expect("the error says that nothing else failed");
        let scopes = crate::scope::ScopeManager::disabled();
        let again = survivors
            .confirm_gone(&scopes)
            .await
            .expect_err("it still runs");
        assert_eq!(again.to_string(), words);
        assert_sealed_evidence(&again, &format!("process {pid} runs as another user"));
        child.0.kill().expect("end the fixture");
        child.0.wait().expect("reap the fixture");
        survivors
            .confirm_gone(&scopes)
            .await
            .expect("it is gone now");
    }

    /// A process that refuses the signals and then ends by itself does not
    /// fail the sweep.
    ///
    /// Why: that is what `sudo` normally does once its program or its
    /// terminal is gone. A refusal counted as a failure would then fail a
    /// Stop that left nothing running.
    #[farhelm_testtrace::test]
    async fn a_process_that_refuses_signals_and_then_ends_does_not_fail_the_sweep() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let child = FixtureChild(spawn_marked_process(&session_id));
        let pid = child.0.id();

        sweep_marked(&session_id, &|pid, signal| {
            if signal == libc::SIGTERM {
                send_signal(pid, libc::SIGKILL).expect("the fixture ends");
            }
            refused()
        })
        .await
        .expect("nothing is left running");
        assert!(marked_process_gone(pid));
    }

    /// Next to any other fault, a survivor of another user is only one more
    /// line of an ordinary sweep error.
    ///
    /// Why: Delete goes on past an [`OutOfReach`] and ends the session's
    /// hosts. It may do that only when nothing else went wrong. Specified: a
    /// signal that failed for another reason, and a manager that could
    /// not answer, each give an error that is no [`OutOfReach`] and
    /// still names both faults.
    #[farhelm_testtrace::test]
    async fn another_fault_beside_a_foreign_survivor_is_an_ordinary_sweep_error() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let foreign = FixtureChild(spawn_marked_process(&session_id));
        let odd = FixtureChild(spawn_marked_process(&session_id));
        let (foreign_pid, odd_pid) = (foreign.0.id(), odd.0.id());
        let error = sweep_marked(&session_id, &|pid, signal| {
            if pid == foreign_pid {
                refused()
            } else if signal == libc::SIGTERM {
                Err(std::io::Error::from_raw_os_error(libc::EINVAL))
            } else {
                send_signal(pid, signal)
            }
        })
        .await
        .expect_err("two faults");
        assert!(error.downcast_ref::<OutOfReach>().is_none(), "{error:#}");
        assert_sealed_evidence(
            &error,
            &format!("process {foreign_pid} runs as another user"),
        );
        assert!(
            cleanup_failure(&error, CleanupAction::SealedDelete)
                .contains(&format!("signaling pid {odd_pid}"))
        );
        let error = format!("{error:#}");
        assert!(
            error.contains(&format!("process {foreign_pid} runs as another user"))
                && error.contains(&format!("signaling pid {odd_pid}")),
            "{error}"
        );

        let unit = crate::scope::unit_name(&session_id, 0).expect("a UUID names a unit");
        let error = reap_process_tree_with_sweep(
            &crate::scope::ScopeManager::fake_dead_after_probe(Arc::new(|_| {})),
            ScopeUnits::recorded(Some(unit.clone())),
            None,
            &session_id,
            None,
            || {},
            |_| async { Err(OutOfReach::new([(4242, 1)]).expect("a survivor").into()) },
        )
        .await
        .expect_err("two faults");
        assert!(error.downcast_ref::<OutOfReach>().is_none(), "{error:#}");
        assert_sealed_evidence(&error, "process 4242 runs as another user");
        let message = cleanup_failure(&error, CleanupAction::Delete);
        assert!(message.contains("Use a terminal on that host"), "{message}");
        assert!(cleanup_failure(&error, CleanupAction::SealedDelete).contains(&unit));
        let error = format!("{error:#}");
        assert!(
            error.contains(&unit) && error.contains("process 4242 runs as another user"),
            "{error}"
        );
    }

    /// A failed kill of a scope holding another user's processes is
    /// advisory when the manager can still answer. Only Delete can use
    /// that answer to go on. Everyone else needs both facts in the error.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_loaded_scope_preserves_the_foreign_survivor() {
        let id = uuid::Uuid::new_v4().to_string();
        let unit = crate::scope::unit_name(&id, 0).unwrap();
        let error = reap_process_tree_with_sweep(
            &crate::scope::ScopeManager::fake_failing_kills(Arc::new(|_| {})),
            ScopeUnits::recorded(Some(unit.clone())),
            None,
            &id,
            None,
            || {},
            |_| async { Err(OutOfReach::new([(4242, 1)]).unwrap().into()) },
        )
        .await
        .expect_err("still loaded");
        let message = format!("{error:#}");
        assert!(
            message.contains(&unit) && message.contains("process 4242 runs as another user"),
            "{message}"
        );
        let survivors = error.downcast::<OutOfReach>().unwrap();
        assert_eq!(survivors.blocked_scopes, std::slice::from_ref(&unit));

        // A scope that outlives the terminal's hangup has its own
        // diagnosis. Keep its name even when retrying can't help.
        let manager = crate::scope::ScopeManager::fake(true, Arc::new(|_| {}));
        // Retirement queries use the probe result cached during the sweep.
        // This fresh manager hasn't seen that sweep.
        assert!(manager.available().await);
        let error = survivors
            .confirm_retirement(&manager, tokio::time::Instant::now() + KILL_GRACE)
            .await
            .unwrap_err();
        assert_sealed_evidence(&error, &format!("scope {unit} is still loaded"));
    }

    /// A process that ends between the last look and the question whether
    /// this user may signal it counts as gone.
    ///
    /// Why: `sudo` ending late is the ordinary case here, and "still alive
    /// after SIGKILL" about a process that just ended would be false and
    /// would stop a Delete before the session's hosts.
    #[farhelm_testtrace::test]
    async fn a_process_that_ends_right_after_the_last_look_is_gone() {
        let child = FixtureChild(spawn_marked_process(&uuid::Uuid::new_v4().to_string()));
        let (pid, start) = capture_process_identity(child.0.id())
            .expect("read the fixture")
            .expect("the fixture runs");
        let answers = |errno| move |_, _| Err(std::io::Error::from_raw_os_error(errno));
        let found = HashMap::from([(pid, start)]);

        let (survivors, errors) = confirm_gone(&found, Duration::ZERO, &answers(libc::ESRCH)).await;
        assert!(survivors.is_none() && errors.is_empty(), "{errors:?}");

        let (survivors, _) = confirm_gone(&found, Duration::ZERO, &answers(libc::EPERM)).await;
        assert!(
            survivors.is_some(),
            "premise: the last look still found the process"
        );
    }

    /// A busy program of another user does not turn its survivor report into
    /// an ordinary sweep error.
    ///
    /// Why: `sudo make -j8` starts processes faster than the passes can
    /// settle, and none of them can be frozen. If that counted as a fault
    /// beside the survivor, Delete would refuse before it ends the terminal,
    /// and a session whose agent runs through `sudo` could not be deleted
    /// while it is busy (R-VWAAM). Specified: growth among other users'
    /// processes alone is a fault only when no survivor is reported, because
    /// then nothing else says that some may still run; growth that includes a
    /// process of this user always is one.
    #[farhelm_testtrace::test]
    fn growth_among_other_users_processes_is_a_fault_only_without_a_survivor() {
        let tree = |others: &[u32]| ProcessTree {
            identities: HashMap::from([(20, 200), (21, 210)]),
            parents: HashMap::new(),
            hangup: HashSet::new(),
            others: others.iter().copied().collect(),
        };
        let after = |grown: &[(u32, u64)], others| {
            Quiesce::after_pass(&grown.iter().copied().collect(), &tree(others))
        };
        let both = [(20, 200), (21, 210)];

        let foreign = after(&both, &[20, 21]);
        assert_eq!(foreign, Quiesce::OthersGrowing);
        assert!(!foreign.is_fault(true));
        assert!(foreign.is_fault(false));

        let mixed = after(&both, &[20]);
        assert_eq!(mixed, Quiesce::Growing);
        assert!(mixed.is_fault(true) && mixed.is_fault(false));

        let settled = after(&[], &[20, 21]);
        assert_eq!(settled, Quiesce::Settled);
        assert!(!settled.is_fault(true) && !settled.is_fault(false));
    }

    /// Several survivors are named together, in order, and a flood of them is
    /// cut to a count.
    #[farhelm_testtrace::test]
    fn several_foreign_survivors_are_named_together() {
        let words = |pids: std::ops::RangeInclusive<u32>| {
            OutOfReach::new(pids.map(|pid| (pid, 1)))
                .expect("survivors")
                .to_string()
        };
        assert_eq!(
            words(7..=8),
            "processes 7, 8 run as another user, for example through sudo, so Farhelm can't stop \
             them. End them in a terminal on that host, then try again."
        );
        let many = words(1..=25);
        assert!(many.contains("19, 20 and 5 more run as"), "{many}");
        assert!(OutOfReach::new([]).is_none());
    }

    /// Non-convergence errors retain stable identity evidence without letting
    /// a fork storm create an unbounded control reply.
    #[farhelm_testtrace::test]
    fn quiesce_growth_diagnostics_are_sorted_and_bounded() {
        let newly_found = (1..=MAX_QUIESCE_IDENTITIES_PER_PASS as u32 + 2)
            .map(|pid| (pid, u64::from(pid) * 10))
            .collect::<HashMap<_, _>>();
        let parents = newly_found
            .keys()
            .map(|&pid| (pid, pid + 100))
            .collect::<HashMap<_, _>>();

        let rendered = format_quiesce_growth(3, &newly_found, &parents);

        assert_eq!(
            rendered,
            "pass 3: (pid=1, ppid=101, starttime=10), \
             (pid=2, ppid=102, starttime=20), \
             (pid=3, ppid=103, starttime=30), \
             (pid=4, ppid=104, starttime=40), \
             (pid=5, ppid=105, starttime=50), \
             (pid=6, ppid=106, starttime=60), \
             (pid=7, ppid=107, starttime=70), \
             (pid=8, ppid=108, starttime=80), 2 more omitted"
        );
    }

    /// A PID reused between quiesce passes is a new identity that still needs
    /// SIGSTOP.
    ///
    /// Comparing only PID numbers would incorrectly declare convergence and
    /// leave the replacement able to fork before the final kill phase. The
    /// returned stop set and diagnostic must both carry its new start time.
    #[farhelm_testtrace::test]
    fn quiesce_pass_treats_a_reused_pid_as_new() {
        let previous = ProcessTree {
            identities: HashMap::from([(42, 100)]),
            parents: HashMap::from([(42, 1)]),
            hangup: HashSet::new(),
            others: HashSet::new(),
        };
        let next = ProcessTree {
            identities: HashMap::from([(42, 999)]),
            parents: HashMap::from([(42, 7)]),
            hangup: HashSet::new(),
            others: HashSet::new(),
        };
        let mut growth = Vec::new();

        let newly_found = record_quiesce_pass(2, &previous, &next, &mut growth);

        assert_eq!(newly_found, HashMap::from([(42, 999)]));
        assert_eq!(growth, ["pass 2: (pid=42, ppid=7, starttime=999)"]);
    }

    /// Every nonempty quiesce pass must survive the real aggregate-error cap.
    ///
    /// The teardown flake was opaque because only the final failure was known.
    /// This drives the production accumulator through all five allowed passes,
    /// then proves that twenty earlier per-process failures cannot hide any of
    /// the bounded identity trail.
    #[farhelm_testtrace::test]
    fn quiesce_failure_preserves_all_passes_ahead_of_capped_errors() {
        let mut previous = ProcessTree {
            identities: HashMap::new(),
            parents: HashMap::new(),
            hangup: HashSet::new(),
            others: HashSet::new(),
        };
        let mut growth = Vec::new();
        for pass in 1..=MAX_QUIESCE_PASSES {
            let mut identities = previous.identities.clone();
            let mut parents = previous.parents.clone();
            let first_pid = pass as u32 * 100 + 1;
            for offset in 0..MAX_QUIESCE_IDENTITIES_PER_PASS as u32 + 2 {
                let pid = first_pid + offset;
                identities.insert(pid, u64::from(pid) * 10);
                parents.insert(pid, pid + 1_000);
            }
            let next = ProcessTree {
                identities,
                parents,
                hangup: HashSet::new(),
                others: HashSet::new(),
            };
            let newly_found = record_quiesce_pass(pass, &previous, &next, &mut growth);
            assert_eq!(newly_found.len(), MAX_QUIESCE_IDENTITIES_PER_PASS + 2);
            assert!(growth[pass - 1].ends_with("2 more omitted"));
            previous = next;
        }

        let mut errors = (0..MAX_REPORTED_ERRORS)
            .map(|index| format!("earlier error {index}"))
            .collect::<Vec<_>>();
        prioritize_quiesce_failure(&mut errors, &growth);
        let rendered = summarize_errors(&errors);

        for pass in 1..=MAX_QUIESCE_PASSES {
            assert!(rendered.contains(&growth[pass - 1]));
        }
        assert!(rendered.starts_with("21 error(s), first 20 shown: quiesce did not converge"));
        assert!(rendered.ends_with("(1 more omitted)"));
    }

    /// The environment-marker scanner's whole job: match COMPLETE, exact
    /// NUL-delimited entries and nothing looser.
    ///
    /// A substring match would misfire on a session whose id is a prefix
    /// of another's, or on an unrelated variable that happens to embed
    /// the marker text — either would make `kill_process_tree` reap or
    /// spare the wrong session's processes. Constructed byte buffers, not
    /// a real process, since `environ_markers` is factored exactly so
    /// this needs neither.
    #[farhelm_testtrace::test]
    fn environ_markers_match_exact_entries_only() {
        let session = "abc-123";
        let read = |environ: &[u8]| environ_markers(environ, session, None);

        let mut buf = b"PATH=/bin\0".to_vec();
        buf.extend_from_slice(b"FARHELM_SESSION_ID=abc-123\0");
        buf.extend_from_slice(b"HOME=/root\0");
        assert!(read(&buf).session);

        // A value merely PREFIXED by the id ("abc-123" is a proper prefix
        // of "abc-1234", a DIFFERENT session) must not match.
        assert!(!read(b"FARHELM_SESSION_ID=abc-1234\0").session);
        // A different variable that merely embeds the marker text must
        // not match — only a complete NUL-delimited entry counts.
        assert!(!read(b"OTHER_VAR=FARHELM_SESSION_ID=abc-123\0").session);
        // A variable merely PREFIXED with a marker's NAME is not that
        // marker, which is why the "any" forms require the `=` too.
        assert!(!read(b"FARHELM_SESSION_ID_ALT=abc-123\0").session);
        assert!(!read(b"FARHELM_AGENT_ID_ALT=abc-123\0").any_agent);
        assert!(!read(b"FARHELM_TAB_ID_ALT=abc-123\0").any_tab);
        // No markers at all.
        assert_eq!(read(b"PATH=/bin\0HOME=/root\0"), EnvironMarkers::default());
    }

    /// Marker parsing returns only match flags and retains no environment
    /// bytes, including the spawn credential beside the session id.
    ///
    /// This is deliberately a parser-boundary claim. It does not claim to
    /// capture every future tracing call in the surrounding process scan; it
    /// proves that no credential bytes survive in the value that scan code
    /// can inspect or format after parsing.
    #[farhelm_testtrace::test]
    fn environ_marker_results_retain_no_spawn_credential_bytes() {
        let secret = "credential-that-must-not-reach-logs";
        let environ = format!(
            "{}=abc-123\0{}={secret}\0",
            crate::launch::SESSION_ID_ENV_VAR,
            crate::launch::SESSION_TOKEN_ENV_VAR,
        );
        let markers = environ_markers(environ.as_bytes(), "abc-123", None);
        assert!(markers.session);
        assert!(
            !format!("{markers:?}").contains(secret),
            "the parser result contains match flags, never environment bytes"
        );
    }

    /// The two "any" flags answer a different question from their exact
    /// siblings — not "is this ours" but "has something already claimed
    /// this process for a kind of terminal" — and that difference is what
    /// keeps the legacy bucket from swallowing another session's agent.
    ///
    /// The tab flag additionally demands a COMPLETE minted-shaped value:
    /// an empty or malformed `FARHELM_TAB_ID` is not a claim, or anything
    /// that exported the name could shield itself from a stop.
    #[farhelm_testtrace::test]
    fn the_any_marker_flags_require_a_real_claim() {
        let session = "abc-123";
        let tab = "9c3d5a71-0000-4000-8000-0000000000ff";

        let other_agent = environ_markers(b"FARHELM_AGENT_ID=other-session\0", session, None);
        assert!(
            other_agent.any_agent,
            "another session's agent marker is still a claim"
        );
        assert!(!other_agent.agent, "but it is not THIS session's");

        assert!(!environ_markers(b"FARHELM_AGENT_ID=\0", session, None).any_agent);
        assert!(!environ_markers(b"FARHELM_TAB_ID=\0", session, None).any_tab);
        assert!(
            !environ_markers(b"FARHELM_TAB_ID=not-a-uuid\0", session, None).any_tab,
            "a malformed tab value is not a claim either"
        );

        let real_tab = format!("FARHELM_TAB_ID={tab}\0");
        assert!(environ_markers(real_tab.as_bytes(), session, None).any_tab);
        // The EXACT tab flag only lights for the tab actually being swept.
        assert!(environ_markers(real_tab.as_bytes(), session, Some(tab)).tab);
        assert!(!environ_markers(real_tab.as_bytes(), session, Some("other-tab")).tab);
    }

    /// The three sweeps' selection rules, pinned as a table so the split
    /// reads as one decision rather than three scattered matches.
    ///
    /// Every row starts from the SESSION marker, which every variant
    /// requires: that is what keeps one session's sweep from ever reaching
    /// another session's processes however their other markers read.
    #[farhelm_testtrace::test]
    fn each_sweep_target_claims_exactly_what_its_operation_promises() {
        let markers = |agent: bool, any_agent: bool, any_tab: bool, tab: bool| EnvironMarkers {
            session: true,
            agent,
            any_agent,
            any_tab,
            tab,
        };
        let agent_launch = markers(true, true, false, false);
        let tab_launch = markers(false, false, true, true);
        let other_tab = markers(false, false, true, false);
        // A daemon left by a session launched before either kind marker
        // existed: session-marked and nothing else.
        let legacy = markers(false, false, false, false);
        // An INNER agent launched by a supervisor running inside somebody
        // else's tab, if the launch scrub ever regressed: it carries its
        // own agent marker AND an ambient outer tab marker.
        let inner_agent_with_ambient_tab = markers(true, true, true, false);

        let agent_reap = SweepTarget::AgentOnly;
        assert!(agent_reap.claims(&agent_launch));
        assert!(
            agent_reap.claims(&legacy),
            "a pre-marker daemon must stay reachable, or stop silently weakens on upgrade"
        );
        assert!(
            !agent_reap.claims(&tab_launch) && !agent_reap.claims(&other_tab),
            "Restart keeps tabs; Stop closes them through their own rooted reap afterwards"
        );
        assert!(
            agent_reap.claims(&inner_agent_with_ambient_tab),
            "a positive agent marker outranks an ambient tab marker — the dogfooding hole \
             exclusion-only selection left open"
        );

        let delete = SweepTarget::WholeSession(HashSet::new());
        assert!(delete.claims(&agent_launch) && delete.claims(&tab_launch));
        assert!(delete.claims(&legacy));

        let close = SweepTarget::Tab("9c3d5a71-0000-4000-8000-0000000000ff".to_string());
        assert_eq!(
            close.selects_tab(),
            Some("9c3d5a71-0000-4000-8000-0000000000ff")
        );
        assert!(close.claims(&tab_launch));
        assert!(
            !close.claims(&other_tab) && !close.claims(&agent_launch) && !close.claims(&legacy),
            "closing one tab reaches that tab and nothing else"
        );

        // And nothing at all without the session marker, whatever else is
        // set — the cross-session boundary.
        let foreign = EnvironMarkers {
            session: false,
            agent: true,
            any_agent: true,
            any_tab: true,
            tab: true,
        };
        for target in [agent_reap, delete, close] {
            assert!(
                !target.claims(&foreign),
                "{target:?} claimed a process carrying no session marker"
            );
        }
    }

    /// Keep an owned sleeper bounded even when an assertion unwinds before
    /// the expected sweep can end it. Child retains its waited status, so
    /// cleanup remains safe after a successful test already reaped it.
    struct FixtureChild(std::process::Child);

    impl Drop for FixtureChild {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// Spawn a process carrying `FARHELM_SESSION_ID=<id>`, returning its
    /// pid — the only thing the marker sweep can find in a unit test.
    ///
    /// The child is the test binary in sleeper mode rather than a `sh`
    /// child: on macOS the kernel can withhold a PLATFORM binary's
    /// environment from `KERN_PROCARGS2`, so a shell child can be invisible to
    /// the very scan these tests exist to exercise — see
    /// [`crate::procs::sleeper`] for the full story, and
    /// `environ_markers_of`'s docs for what that means in production.
    fn spawn_marked_process(session_id: &str) -> std::process::Child {
        crate::procs::sleeper::spawn(&[(crate::launch::SESSION_ID_ENV_VAR, session_id)])
    }

    /// Whether `pid` is gone in the sense a kill test means it: no row in
    /// the process table, or a zombie still waiting to be reaped.
    ///
    /// The zombie case is not pedantry here — it is the ONLY outcome these
    /// tests produce. The marked process is a direct child of the test
    /// process, which does not `wait()` on it until the assertions are
    /// done, so a successfully SIGKILLed victim keeps its row until then;
    /// a bare "does the pid exist" check would call every successful sweep
    /// a failure.
    ///
    /// Deliberately routed through [`procs::read_process`] rather than
    /// reading `/proc` itself, which is what makes every kill test in this
    /// module a macOS regression suite for free: these tests spawn real
    /// processes and go through the real sweep, so the only thing that had
    /// to become portable for them to pin the Mac path too was this
    /// helper. A read ERROR (as opposed to "gone") reports "still there",
    /// so an unreadable process table fails the assertion loudly rather
    /// than passing it by accident.
    fn marked_process_gone(pid: u32) -> bool {
        match procs::read_process(pid) {
            Ok(None) => true,
            Ok(Some((_, _, state))) => state == ProcessState::Zombie,
            Err(_) => false,
        }
    }

    /// A cancellation between quiescence and SIGKILL must resume the owned
    /// process, because a dropped sweep cannot leave an otherwise live agent
    /// permanently stopped. The fixture is marked and spawned by this test,
    /// so the identity passed to the guard cannot name an unrelated process.
    #[farhelm_testtrace::test]
    async fn stopped_process_guard_resumes_a_stopped_owned_process() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = FixtureChild(spawn_marked_process(&session_id));
        let pid = child.0.id();
        let (_, starttime, _) = procs::read_process(pid)
            .expect("the owned fixture must be readable")
            .expect("the owned fixture must be alive after spawn");

        let result = unsafe { libc::kill(pid as libc::pid_t, libc::SIGSTOP) };
        assert_eq!(result, 0, "SIGSTOP must reach the owned fixture");
        let stopped_deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        loop {
            let mut status = 0;
            let waited = unsafe {
                libc::waitpid(
                    pid as libc::pid_t,
                    &mut status,
                    libc::WNOHANG | libc::WUNTRACED,
                )
            };
            if waited == pid as libc::pid_t && libc::WIFSTOPPED(status) {
                break;
            }
            assert!(
                tokio::time::Instant::now() < stopped_deadline,
                "owned fixture never reached the stopped state"
            );
            // sleep-ok: poll the kernel's observable process state after SIGSTOP.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }

        let mut guard = StoppedProcessGuard::new();
        guard.record(&HashMap::from([(pid, starttime)]));
        drop(guard);

        // Request a second stop. A stopped child does not produce a new
        // WUNTRACED event for a repeated SIGSTOP, whereas a child resumed by
        // the guard does; this makes the post-drop assertion independent of
        // the abstract ProcessState classification used by the sweep.
        let result = unsafe { libc::kill(pid as libc::pid_t, libc::SIGSTOP) };
        assert_eq!(result, 0, "SIGSTOP must reach the owned fixture again");
        let running_deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        loop {
            let mut status = 0;
            let waited = unsafe {
                libc::waitpid(
                    pid as libc::pid_t,
                    &mut status,
                    libc::WNOHANG | libc::WUNTRACED,
                )
            };
            if waited == pid as libc::pid_t && libc::WIFSTOPPED(status) {
                break;
            }
            assert!(
                tokio::time::Instant::now() < running_deadline,
                "the resumed fixture did not accept a second stop"
            );
            // sleep-ok: poll for the second SIGSTOP's waitpid event.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }

        let result = unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
        assert_eq!(result, 0, "SIGKILL must reach the owned fixture");
        child.0.wait().expect("the owned fixture must be reaped");
    }

    /// A root outside the confirmed scope still requires the portable
    /// sweep, after scope cleanup finishes. Restart can carry a root from
    /// an earlier generation, so a successful current-scope kill is not
    /// enough. The owned marked child stays alive through every fake scope
    /// operation, then dies in the real sweep, distinguishing both phases.
    ///
    /// The escalation itself is pinned in the same pass, including the
    /// post-SIGKILL confirmation: `systemctl kill` returning proves delivery,
    /// not that the cgroup emptied, so a stop that skipped the confirmation
    /// could report a tree reaped while processes it was meant to end were
    /// still running.
    ///
    /// Runs everywhere, systemd or not: the manager is a fake, and the only
    /// real process involved is one this test spawns itself.
    #[farhelm_testtrace::test]
    async fn a_surviving_root_requires_the_sweep_after_the_scope_kill() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = spawn_marked_process(&session_id);
        let decoy = child.id();
        let root_identity = capture_process_identity(decoy)
            .expect("the spawned root fixture must be readable")
            .expect("the spawned root fixture must have a readable identity");

        // Each recorded op carries whether the sweep's victim was still
        // alive when it happened.
        let observed: Arc<std::sync::Mutex<Vec<(crate::scope::ScopeOp, bool)>>> =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                let alive = !marked_process_gone(decoy);
                observed.lock().unwrap().push((op.clone(), alive));
            }) as crate::scope::ScopeOpSink
        };
        // The unit outlives SIGTERM (so the grace runs its bound and the
        // SIGKILL is sent) and retires once the SIGKILL has gone out — the
        // shape a real teardown of a SIGTERM-ignoring agent produces.
        let scopes = crate::scope::ScopeManager::fake_vanishing_after_signal("SIGKILL", sink);

        let unit = crate::scope::unit_name(&session_id, 0).expect("a UUID id must name a unit");
        reap_process_tree(
            &scopes,
            ScopeUnits::recorded(Some(unit.clone())),
            Some(root_identity),
            &session_id,
            &SweepTarget::AgentOnly,
        )
        .await
        .expect("the sweep must confirm the marked process is gone");

        let observed = observed.lock().expect("op sink mutex poisoned");
        let ops: Vec<crate::scope::ScopeOp> = observed.iter().map(|(op, _)| op.clone()).collect();
        assert_escalation_shape(&ops, &unit, true);
        assert!(
            observed.iter().all(|(_, alive)| *alive),
            "the sweep must not have run yet at any point during the scope kill: {observed:?}"
        );
        assert!(
            marked_process_gone(decoy),
            "the surviving-root fallback must run after scope cleanup and reap the marked process"
        );
        let _ = child.wait();
    }

    /// The optimization must omit the machine-wide mechanism itself, not
    /// merely leave an outside process unsignalled after scanning it. The
    /// callback is the only route to enumeration and fails on invocation.
    /// Multiple confirmed scopes model Delete's agent and tab combination.
    /// Once the optional Podman deadline expires, the ordinary scope signals
    /// must still run, as they do under the startup cleanup budget.
    #[farhelm_testtrace::test]
    async fn complete_confirmed_scopes_never_invoke_the_portable_sweep() {
        let session = uuid::Uuid::new_v4().to_string();
        // The runtime needs to know about a user exit before a scope
        // signal, even if the portable fallback never runs.
        let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = started.clone();
        let scopes = crate::scope::ScopeManager::fake_vanishing_after_signal(
            "SIGTERM",
            Arc::new(move |_| {
                assert!(observed.load(std::sync::atomic::Ordering::SeqCst));
            }),
        );
        let mut units = ScopeUnits::recorded(crate::scope::unit_name(&session, 0));
        units.extend_tab(
            crate::scope::tab_unit_name(&session, &uuid::Uuid::new_v4().to_string()),
            true,
        );
        reap_process_tree_with_sweep(
            &scopes,
            units,
            None,
            &session,
            Some(tokio::time::Instant::now()),
            || started.store(true, std::sync::atomic::Ordering::SeqCst),
            |_| async { panic!("confirmed containment must not read the process table") },
        )
        .await
        .expect("every scope was confirmed collected");
    }

    /// A scope gone before cleanup supplies no live containment evidence.
    /// Even without roots or other targets, it must retain the portable sweep.
    #[farhelm_testtrace::test]
    async fn an_already_gone_scope_keeps_the_portable_sweep() {
        use crate::scope::ScopeOp;
        let session = uuid::Uuid::new_v4().to_string();
        let agent = crate::scope::unit_name(&session, 0).unwrap();
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &ScopeOp| observed.lock().unwrap().push(op.clone()))
                as crate::scope::ScopeOpSink
        };
        let scopes = crate::scope::ScopeManager::fake_vanishing(0, sink);
        let error = reap_process_tree_with_sweep(
            &scopes,
            ScopeUnits::recorded(Some(agent.clone())),
            None,
            &session,
            None,
            || {},
            |_| async { anyhow::bail!("portable fallback reached") },
        )
        .await
        .expect_err("an already-gone scope requires the sweep");
        assert_eq!(error.to_string(), "portable fallback reached");
        let observed = observed.lock().unwrap();
        assert!(observed.contains(&ScopeOp::Exists(agent)));
        assert!(!observed.iter().any(|op| matches!(op, ScopeOp::Kill { .. })));
    }

    /// Scope-name success must never erase an unscoped target.
    /// Independently confirmed scopes cannot prove that every target was
    /// contained; keep them live until signalling to isolate that condition.
    /// The explicit callback error proves fallback without real signalling.
    #[farhelm_testtrace::test]
    async fn unscoped_targets_keep_the_sweep_when_the_manager_is_usable() {
        let session = uuid::Uuid::new_v4().to_string();
        for (agent_scoped, tab) in [(false, None), (false, Some(true)), (true, Some(false))] {
            let scopes = crate::scope::ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(|_| {}),
            );
            let mut units = ScopeUnits::recorded(
                agent_scoped.then(|| crate::scope::unit_name(&session, 0).unwrap()),
            );
            if let Some(scoped) = tab {
                units.extend_tab(
                    crate::scope::tab_unit_name(&session, &uuid::Uuid::new_v4().to_string()),
                    scoped,
                );
            }
            units.normalize();
            let error = reap_process_tree_with_sweep(
                &scopes,
                units,
                None,
                &session,
                None,
                || {},
                |_| async { anyhow::bail!("portable fallback reached") },
            )
            .await
            .expect_err("an uncontained target requires the sweep");
            assert_eq!(error.to_string(), "portable fallback reached");
        }
        let scopes =
            crate::scope::ScopeManager::fake_vanishing_after_signal("SIGTERM", Arc::new(|_| {}));
        let units = ScopeUnits::tab(
            crate::scope::tab_unit_name(&session, &uuid::Uuid::new_v4().to_string()),
            false,
        );
        let error = reap_process_tree_with_sweep(
            &scopes,
            units,
            None,
            &session,
            None,
            || {},
            |_| async { anyhow::bail!("portable fallback reached") },
        )
        .await
        .expect_err("a guessed tab scope cannot suppress the sweep");
        assert_eq!(error.to_string(), "portable fallback reached");
    }

    /// An earlier-generation root may survive the current scope. Checking
    /// only carried identities must notice it and preserve that exact root
    /// for the fallback; no process is signalled in this controlled test.
    #[farhelm_testtrace::test]
    async fn a_surviving_explicit_root_invokes_the_portable_sweep() {
        let session = uuid::Uuid::new_v4().to_string();
        let root = capture_process_identity(std::process::id())
            .unwrap()
            .unwrap();
        let scopes =
            crate::scope::ScopeManager::fake_vanishing_after_signal("SIGTERM", Arc::new(|_| {}));
        let error = reap_process_tree_with_sweep(
            &scopes,
            ScopeUnits::recorded(crate::scope::unit_name(&session, 0)),
            Some(root),
            &session,
            None,
            || {},
            |roots| async move {
                assert_eq!(roots, vec![root]);
                anyhow::bail!("portable fallback reached")
            },
        )
        .await
        .expect_err("the current scope does not contain the carried root");
        assert_eq!(error.to_string(), "portable fallback reached");
    }

    /// A cgroup that never empties must not be reported as reaped, even when
    /// every signal was delivered without complaint and the sweep came up
    /// clean. Skipping the confirmation would let `systemctl kill`'s "signals
    /// delivered" pass for "processes gone" (R-TMNM3). The companion below
    /// covers a manager whose kills fail; here only the confirmation can tell.
    /// Without a pinned root, reaping the marked process tells us nothing
    /// about whether the foreground program stopped.
    #[farhelm_testtrace::test]
    async fn a_scope_that_never_goes_away_fails_the_reap_after_a_clean_sweep() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = spawn_marked_process(&session_id);
        let decoy = child.id();

        // Never vanishes: every existence check answers "still loaded", so
        // the confirmation runs out its bound.
        let scopes = crate::scope::ScopeManager::fake(true, Arc::new(|_| {}));
        let unit = crate::scope::unit_name(&session_id, 0).expect("a UUID id must name a unit");
        let error = reap_process_tree(
            &scopes,
            ScopeUnits::recorded(Some(unit.clone())),
            None,
            &session_id,
            &SweepTarget::AgentOnly,
        )
        .await
        .expect_err("an unconfirmed scope must fail the reap");
        let message = cleanup_failure(&error, CleanupAction::Stop);
        assert!(
            message.contains("no remaining processes it could identify")
                && !message.contains("program stopped")
                && message.contains("still reports")
                && message.ends_with(&unit),
            "{message}"
        );
        let error = format!("{error:#}");
        assert!(
            error.contains(&unit) && error.contains("scope(s) could not be confirmed gone"),
            "the error must name the unit it could not confirm: {error}"
        );
        assert!(
            marked_process_gone(decoy),
            "the sweep must still have reaped the marked process"
        );
        let _ = child.wait();
    }

    /// A manager that is present but cannot kill fails the reap even though
    /// the sweep came up clean (R-A2RY0, R-TMNM3): the unconfirmed cgroup may
    /// still hold processes, so the error stays visible, naming the unit and
    /// the verdict the manager could not confirm.
    #[farhelm_testtrace::test]
    async fn a_broken_user_manager_fails_the_reap_after_a_clean_sweep() {
        let scopes = crate::scope::ScopeManager::fake_failing_kills(Arc::new(|_| {}));
        let refusal_session_id = uuid::Uuid::new_v4().to_string();
        let mut refusal_child = spawn_marked_process(&refusal_session_id);
        let refusal_decoy = refusal_child.id();
        let refusal_unit =
            crate::scope::unit_name(&refusal_session_id, 0).expect("a UUID id must name a unit");
        let error = reap_process_tree(
            &scopes,
            ScopeUnits::recorded(Some(refusal_unit.clone())),
            None,
            &refusal_session_id,
            &SweepTarget::AgentOnly,
        )
        .await
        .expect_err("a clean sweep must not hide a failed scope-kill verdict");
        let error = format!("{error:#}");
        assert!(
            error.contains(&refusal_unit),
            "error must name the unit: {error}"
        );
        assert!(
            error.contains("scope(s) could not be confirmed gone"),
            "error must explain what cleanup could not confirm: {error}"
        );
        // The refusal is for a unit that SURVIVED its SIGKILL, and the
        // error must say so — the confirmation timeout is the finding, with
        // the kill's own failure report attached as evidence. A refusal
        // carrying only the exit status would be the rc.4 defect (see
        // `a_failed_kill_exit_status_is_forgiven_once_the_unit_is_confirmed_gone`)
        // wearing a different message.
        assert!(
            error.contains("still loaded") && error.contains("after its SIGKILL"),
            "the refusal must be grounded in the unit outliving its SIGKILL: {error}"
        );
        assert!(
            error.contains("injected failure sending SIGKILL"),
            "the kill's own failure report must accompany the refusal as evidence: {error}"
        );
        assert!(
            marked_process_gone(refusal_decoy),
            "the refusal must happen only after the process-tree sweep confirms gone"
        );
        let _ = refusal_child.wait();
    }

    /// A kill whose `systemctl` exit status reports failure, but whose unit
    /// then RETIRES, is a successful teardown. An unconfirmed scope fails the
    /// reap, so reading the exit status alone would turn this shape into a
    /// user-visible refusal.
    ///
    /// The shape is real, not hypothetical: on systemd 255 with cgroup v2,
    /// SIGKILL through `systemctl kill` on a scope holding a multithreaded
    /// process (every node-based agent) kills everything and retires the
    /// unit, yet exits 1 with "Failed to send signal SIGKILL to auxiliary
    /// processes: Invalid argument". On 0.6.0-rc.4 that exit status alone
    /// made every Replace and delete of a running claude session
    /// refuse with "the named cgroup scope(s) could not be torn down ...
    /// the session is kept", both sessions left in place. The e2e suite pins
    /// the same contract against the real manager
    /// (`a_multithreaded_sigterm_ignoring_agent_can_still_be_deleted_through_the_cgroup`);
    /// this is the fast, everywhere-runnable version with the fake.
    ///
    /// What is specified: the full escalation still runs (existence check,
    /// TERM, re-check, KILL, confirmation — the failing reports must not
    /// short-circuit it), the reap returns `Ok`, and the sweep still reaps
    /// the explicitly carried surviving root. The fake scope never contains that owned child, so this
    /// intentionally tests required fallback after successful collection,
    /// not the scope-only omission tested above. The
    /// companion assertion in
    /// `a_broken_user_manager_fails_the_reap_after_a_clean_sweep` pins
    /// the other half: the same failing kills against a unit that never
    /// retires still refuse, grounded in the unit outliving its SIGKILL.
    #[farhelm_testtrace::test]
    async fn a_failed_kill_exit_status_is_forgiven_once_the_unit_is_confirmed_gone() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = FixtureChild(spawn_marked_process(&session_id));
        let decoy = child.0.id();
        let root = capture_process_identity(decoy)
            .expect("owned child is readable")
            .expect("owned child is alive before the reap");

        let observed: Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>> =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        // Loaded until the SIGKILL is sent and gone from then on — an
        // agent that ignores SIGTERM — while every kill reports failure,
        // which is the systemd 255 shape.
        let scopes = crate::scope::ScopeManager::fake_failing_kills_vanishing_after_sigkill(sink);
        let unit = crate::scope::unit_name(&session_id, 0).expect("a UUID id must name a unit");

        reap_process_tree(
            &scopes,
            ScopeUnits::recorded(Some(unit.clone())),
            Some(root),
            &session_id,
            &SweepTarget::AgentOnly,
        )
        .await
        .unwrap_or_else(|e| panic!("a retired unit must make failed kill reports advisory: {e:#}"));

        let observed = observed.lock().expect("op sink mutex poisoned");
        assert_escalation_shape(&observed, &unit, true);
        assert!(
            marked_process_gone(decoy),
            "the surviving-root fallback must reap the marked process"
        );
        let _ = child.0.wait();
    }

    /// Assert the ORDER of a scope escalation without pinning how many times
    /// it asked whether the unit still exists: probe first, then an
    /// existence check, SIGTERM, at least one check during the grace, then
    /// (when `expect_sigkill`) SIGKILL followed by at least one confirming
    /// check — or, when the unit retired on SIGTERM, no SIGKILL at all.
    ///
    /// The count is deliberately not asserted: the grace polls until the
    /// unit retires or the bound elapses, so the number of checks between
    /// TERM and KILL is a function of timing, and a test that pinned it
    /// would flake on a loaded host without testing anything the order
    /// does not already test.
    fn assert_escalation_shape(ops: &[crate::scope::ScopeOp], unit: &str, expect_sigkill: bool) {
        use crate::scope::ScopeOp;
        let kill_of = |signal: &str| ScopeOp::Kill {
            unit: unit.to_string(),
            signal: signal.to_string(),
        };
        assert_eq!(
            ops.first(),
            Some(&ScopeOp::Probe),
            "the availability probe must come before any manager operation: {ops:?}"
        );
        let term = ops
            .iter()
            .position(|op| *op == kill_of("SIGTERM"))
            .unwrap_or_else(|| panic!("SIGTERM must be sent: {ops:?}"));
        assert!(
            ops[1..term].contains(&ScopeOp::Exists(unit.to_string())),
            "existence must be checked before SIGTERM: {ops:?}"
        );
        let kill = ops.iter().position(|op| *op == kill_of("SIGKILL"));
        match (expect_sigkill, kill) {
            (true, Some(kill)) => {
                assert!(kill > term, "SIGKILL must follow SIGTERM: {ops:?}");
                assert!(
                    ops[term + 1..kill].contains(&ScopeOp::Exists(unit.to_string())),
                    "the grace must re-check existence before SIGKILL: {ops:?}"
                );
                assert!(
                    ops[kill + 1..].contains(&ScopeOp::Exists(unit.to_string())),
                    "the unit's disappearance must be confirmed after SIGKILL: {ops:?}"
                );
            }
            (true, None) => panic!("SIGKILL must be sent when the unit outlives SIGTERM: {ops:?}"),
            (false, Some(_)) => {
                panic!("a unit that retired on SIGTERM must not be SIGKILLed: {ops:?}")
            }
            (false, None) => assert!(
                ops[term + 1..].contains(&ScopeOp::Exists(unit.to_string())),
                "the unit's disappearance must be observed after SIGTERM: {ops:?}"
            ),
        }
        let sent = |signal: &str| ops.iter().filter(|op| **op == kill_of(signal)).count();
        assert_eq!(sent("SIGTERM"), 1, "exactly one SIGTERM: {ops:?}");
        assert!(sent("SIGKILL") <= 1, "at most one SIGKILL: {ops:?}");
    }

    /// An agent that exits on SIGTERM ends the scope grace the moment its
    /// unit retires: no SIGKILL is sent, and the stop returns long before
    /// the grace bound — the whole reason the grace is a bounded wait
    /// rather than a fixed sleep.
    ///
    /// Specified with a bound of several seconds so the assertion "returned
    /// well inside it" is a margin of seconds, not a race against the
    /// scheduler; the production bound is [`KILL_GRACE`] and is not what
    /// this test is about.
    #[farhelm_testtrace::test]
    async fn a_scope_that_retires_on_sigterm_ends_the_grace_early_without_a_sigkill() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let observed: Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>> =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let scopes = crate::scope::ScopeManager::fake_vanishing_after_signal("SIGTERM", sink);
        // The probe is what `reap_process_tree` would run first; it is run
        // here so the recorded shape matches the other escalation tests.
        assert!(scopes.available().await, "the fake must probe available");
        let unit = crate::scope::unit_name(&session_id, 0).expect("a UUID id must name a unit");

        let grace = Duration::from_secs(5);
        let started = tokio::time::Instant::now();
        kill_scope_with_grace(&scopes, &unit, &session_id, grace, false)
            .await
            .expect("a unit that retired on SIGTERM is a clean teardown");
        let elapsed = started.elapsed();
        assert!(
            elapsed < grace / 2,
            "the grace must end as soon as the unit retires, but the teardown took {elapsed:?} \
             against a {grace:?} bound"
        );
        let observed = observed.lock().expect("op sink mutex poisoned");
        assert_escalation_shape(&observed, &unit, false);
    }

    /// A unit that outlives SIGTERM makes the scope grace run its whole
    /// bound before the SIGKILL: the early exit is for a retired unit
    /// only, never for impatience.
    #[farhelm_testtrace::test]
    async fn a_scope_that_outlives_sigterm_waits_the_whole_grace_before_the_sigkill() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let observed: Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>> =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let scopes = crate::scope::ScopeManager::fake_vanishing_after_signal("SIGKILL", sink);
        assert!(scopes.available().await, "the fake must probe available");
        let unit = crate::scope::unit_name(&session_id, 0).expect("a UUID id must name a unit");

        let grace = Duration::from_millis(300);
        let started = tokio::time::Instant::now();
        kill_scope_with_grace(&scopes, &unit, &session_id, grace, false)
            .await
            .expect("a unit that retired on SIGKILL is a clean teardown");
        let elapsed = started.elapsed();
        assert!(
            elapsed >= grace,
            "the SIGKILL must not be sent before the grace bound elapses, but the teardown took \
             only {elapsed:?} against a {grace:?} bound"
        );
        let observed = observed.lock().expect("op sink mutex poisoned");
        assert_escalation_shape(&observed, &unit, true);
    }

    /// The process-tree grace ends early only when EVERY signalled pid is
    /// gone — a set with one survivor waits the whole bound even though the
    /// other member died at once — and a set that all died ends it at once.
    ///
    /// This pins [`poll_until_gone`]'s all-or-nothing condition directly,
    /// because the grace is owed to every signalled process: ending it
    /// because the root died while a child is still in its shutdown hooks
    /// would hand that child to the SIGSTOP-quiesce step mid-exit. Nothing
    /// is signalled in this test, so the survivor is simply a sleeper that
    /// is still running; the "prompt" member is killed and reaped by the
    /// test itself before the poll starts.
    #[farhelm_testtrace::test]
    async fn the_process_tree_grace_waits_for_the_whole_set_not_just_the_root() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut survivor = spawn_marked_process(&session_id);
        let mut prompt = spawn_marked_process(&session_id);
        let identity = |pid: u32| -> (u32, u64) {
            match procs::read_process(pid) {
                Ok(Some((_, starttime, _))) => (pid, starttime),
                other => panic!("test setup: reading pid {pid}: {other:?}"),
            }
        };
        let survivor_id = identity(survivor.id());
        let prompt_id = identity(prompt.id());
        prompt
            .kill()
            .expect("test setup: SIGKILL the prompt member");
        let _ = prompt.wait();
        assert!(
            marked_process_gone(prompt.id()),
            "test setup: the prompt member must be gone before the poll starts"
        );

        let found: HashMap<u32, u64> = [survivor_id, prompt_id].into_iter().collect();
        let grace = Duration::from_millis(300);
        let started = tokio::time::Instant::now();
        let (remaining, errors) = poll_until_gone(&found, grace).await;
        let elapsed = started.elapsed();
        assert!(
            elapsed >= grace,
            "one survivor must hold the grace to its bound, but it ended after {elapsed:?}"
        );
        assert_eq!(
            remaining.keys().copied().collect::<Vec<_>>(),
            vec![survivor_id.0],
            "only the live survivor may remain"
        );
        assert!(errors.is_empty(), "no read errors expected: {errors:?}");

        survivor.kill().expect("cleanup: SIGKILL the survivor");
        let _ = survivor.wait();
        let found: HashMap<u32, u64> = [survivor_id, prompt_id].into_iter().collect();
        let bound = Duration::from_secs(5);
        let started = tokio::time::Instant::now();
        let (remaining, _) = poll_until_gone(&found, bound).await;
        assert!(
            remaining.is_empty(),
            "everything is gone now: {remaining:?}"
        );
        assert!(
            started.elapsed() < bound / 2,
            "an all-gone set must end the wait at once"
        );
    }

    /// End to end through [`kill_process_tree_with_grace`]: a marked process
    /// that dies to SIGTERM is reaped well inside a long grace bound, so a
    /// well-behaved agent's stop costs its own exit time and no more.
    ///
    /// The exit signal is asserted too: a sweep that ended the grace early
    /// for the wrong reason and SIGKILLed the process would also finish
    /// fast, and only the child's own exit status tells the two apart.
    #[farhelm_testtrace::test]
    async fn a_tree_that_dies_to_sigterm_is_reaped_well_inside_the_grace_bound() {
        use std::os::unix::process::ExitStatusExt as _;
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = spawn_marked_process(&session_id);
        let grace = Duration::from_secs(5);
        let started = tokio::time::Instant::now();
        kill_process_tree_with_grace(
            None,
            &session_id,
            &SweepTarget::AgentOnly,
            grace,
            false,
            &send_signal,
        )
        .await
        .expect("the sweep must confirm the marked process gone");
        let elapsed = started.elapsed();
        assert!(
            marked_process_gone(child.id()),
            "the marked process must have been reaped"
        );
        assert!(
            elapsed < grace / 2,
            "a process that exits on SIGTERM must not pay the grace bound, but the sweep took \
             {elapsed:?} against a {grace:?} bound"
        );
        let status = child.wait().expect("reaping the marked process");
        assert_eq!(
            status.signal(),
            Some(libc::SIGTERM),
            "the process must have died to the SIGTERM, not to a premature SIGKILL: {status:?}"
        );
    }

    /// A tab's scope is hung up as well as terminated, an agent's launch scope is
    /// spared: the shell in a tab ignores SIGTERM and exits on SIGHUP, while
    /// the agent in a launch scope must keep its graceful SIGTERM handling.
    ///
    /// Pinned on the fake by op order — SIGHUP after SIGTERM and before any
    /// SIGKILL — because the real manager's behaviour here is systemd's,
    /// and what this code owns is which signals it asks for.
    #[farhelm_testtrace::test]
    async fn a_tab_scope_is_hung_up_after_sigterm_and_a_launch_scope_is_not() {
        for (unit, expect_hangup) in [
            (
                crate::scope::tab_unit_name(
                    &uuid::Uuid::new_v4().to_string(),
                    &uuid::Uuid::new_v4().to_string(),
                )
                .expect("UUIDs name a tab unit"),
                true,
            ),
            (
                crate::scope::unit_name(&uuid::Uuid::new_v4().to_string(), 0)
                    .expect("a UUID names a launch unit"),
                false,
            ),
        ] {
            let observed: Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>> =
                Arc::new(std::sync::Mutex::new(Vec::new()));
            let sink = {
                let observed = Arc::clone(&observed);
                Arc::new(move |op: &crate::scope::ScopeOp| {
                    observed.lock().unwrap().push(op.clone());
                }) as crate::scope::ScopeOpSink
            };
            let scopes = crate::scope::ScopeManager::fake_vanishing_after_signal("SIGKILL", sink);
            assert!(scopes.available().await, "the fake must probe available");
            kill_scope_with_grace(&scopes, &unit, "session", Duration::from_millis(50), false)
                .await
                .expect("a unit that retires on SIGKILL is a clean teardown");
            let ops = observed.lock().expect("op sink mutex poisoned");
            let position = |signal: &str| {
                ops.iter().position(|op| {
                    *op == crate::scope::ScopeOp::Kill {
                        unit: unit.clone(),
                        signal: signal.to_string(),
                    }
                })
            };
            let term = position("SIGTERM").expect("SIGTERM is always sent");
            let kill = position("SIGKILL").expect("this unit outlives SIGTERM, so SIGKILL is sent");
            match (expect_hangup, position("SIGHUP")) {
                (true, Some(hup)) => assert!(
                    term < hup && hup < kill,
                    "a tab scope is hung up after SIGTERM and before SIGKILL: {ops:?}"
                ),
                (true, None) => panic!("a tab scope must be hung up: {ops:?}"),
                (false, Some(_)) => panic!("an agent launch scope must never be hung up: {ops:?}"),
                (false, None) => {}
            }
        }
    }

    /// A tab process that ignores SIGTERM (as an interactive shell does)
    /// still ends inside the grace, because the sweep hangs it up too —
    /// and it ends by that hangup, not by the SIGKILL a run-out grace would
    /// have reached. The agent-marked process beside it, which never gets
    /// the hangup, ends by its SIGTERM.
    ///
    /// Two targets are exercised: a tab's own sweep, where everything found
    /// is hung up, and a whole-session sweep, where only the tab-marked
    /// process is. Timing is asserted against a long bound so "ended early"
    /// is a margin of seconds; the exit signals are what actually pin the
    /// mechanism.
    #[farhelm_testtrace::test]
    async fn a_sigterm_ignoring_tab_process_ends_by_hangup_inside_the_grace() {
        use std::os::unix::process::ExitStatusExt as _;
        let session_id = uuid::Uuid::new_v4().to_string();
        let tab_id = uuid::Uuid::new_v4().to_string();
        let grace = Duration::from_secs(5);

        for target in [
            SweepTarget::Tab(tab_id.clone()),
            SweepTarget::WholeSession(HashSet::new()),
        ] {
            let mut shell = crate::procs::sleeper::spawn(&[
                (crate::launch::SESSION_ID_ENV_VAR, &session_id),
                (crate::launch::TAB_ID_ENV_VAR, &tab_id),
                (crate::procs::sleeper::SLEEPER_IGNORE_TERM_ENV, "1"),
            ]);
            let mut agent = spawn_marked_process(&session_id);
            let started = tokio::time::Instant::now();
            kill_process_tree_with_grace(None, &session_id, &target, grace, false, &send_signal)
                .await
                .unwrap_or_else(|e| {
                    panic!("the sweep must confirm both gone under {target:?}: {e:#}")
                });
            let elapsed = started.elapsed();
            assert!(
                elapsed < grace / 2,
                "a hung-up shell must end the grace early under {target:?}, but the sweep took \
                 {elapsed:?} against a {grace:?} bound"
            );
            let shell_status = shell.wait().expect("reaping the shell stand-in");
            assert_eq!(
                shell_status.signal(),
                Some(libc::SIGHUP),
                "the SIGTERM-ignoring tab process must have died to the hangup, not to a SIGKILL: \
                 {shell_status:?} under {target:?}"
            );
            match target {
                // A tab's own sweep never claims the agent at all: it must
                // still be running afterwards, and is this test's to end.
                SweepTarget::Tab(_) => {
                    assert!(
                        !marked_process_gone(agent.id()),
                        "a tab sweep must leave the agent alone"
                    );
                    agent.kill().expect("cleanup: SIGKILL the agent stand-in");
                    let _ = agent.wait();
                }
                _ => {
                    let agent_status = agent.wait().expect("reaping the agent stand-in");
                    assert_eq!(
                        agent_status.signal(),
                        Some(libc::SIGTERM),
                        "the agent must have died to its SIGTERM, never a hangup: {agent_status:?}"
                    );
                }
            }
        }
    }

    /// Delete can identify a tab from its host even when macOS hides the shell's
    /// environment. A markerless tab that ignores SIGTERM must die by hangup.
    #[farhelm_testtrace::test]
    async fn delete_hangs_up_a_pinned_tab_shell_without_markers() {
        use std::os::unix::process::ExitStatusExt as _;

        let id = uuid::Uuid::new_v4().to_string();
        let mut shell = FixtureChild(crate::procs::sleeper::spawn(&[(
            crate::procs::sleeper::SLEEPER_IGNORE_TERM_ENV,
            "1",
        )]));
        let pid = shell.0.id();
        let (_, start, state) = procs::read_process(pid)
            .unwrap()
            .expect("read the tab shell");
        assert_eq!(state, ProcessState::Running, "the tab shell is alive");
        let target = SweepTarget::WholeSession(HashSet::from([ProcessRoot { pid, start }]));
        assert!(
            !environ_markers_of(pid, &id, &target).is_some_and(|markers| target.claims(&markers))
        );
        reap_process_tree(
            &crate::scope::ScopeManager::disabled(),
            ScopeUnits::default(),
            [(pid, start)],
            &id,
            &target,
        )
        .await
        .expect("Delete confirms the tab shell is gone");
        assert_eq!(shell.0.wait().unwrap().signal(), Some(libc::SIGHUP));
    }

    /// The saved shell choice must reach both mechanisms. A scope can retire
    /// at the hangup without a portable walk, and an unscoped shell must
    /// still receive the same signal before forced cleanup.
    #[farhelm_testtrace::test]
    async fn a_sigterm_ignoring_main_shell_ends_by_hangup() {
        use std::os::unix::process::ExitStatusExt as _;
        let id = uuid::Uuid::new_v4().to_string();
        let launch: farhelm_proto::SessionLaunch = serde_json::from_str(
            r#"{"kind":"agent","selection":{"harness":"bash"},"start":["bash","{farhelm_args}"],"resume":null}"#,
        )
        .unwrap();
        launch.validate_new().expect("a valid shell launch");
        let reap = async |scopes: &crate::scope::ScopeManager, unit, target: &SweepTarget| {
            let units = ScopeUnits::recorded(unit).with_main_launch(&launch);
            reap_process_tree(scopes, units, None, &id, target).await
        };
        let scope = crate::scope::unit_name(&id, 0).unwrap();
        let scoped =
            crate::scope::ScopeManager::fake_vanishing_after_signal("SIGHUP", Arc::new(|_| {}));
        reap(&scoped, Some(scope), &SweepTarget::AgentOnly)
            .await
            .expect("the scoped shell must retire after a hangup");
        let mut shell = FixtureChild(crate::procs::sleeper::spawn(&[
            (crate::launch::SESSION_ID_ENV_VAR, &id),
            (crate::launch::AGENT_ID_ENV_VAR, &id),
            (crate::procs::sleeper::SLEEPER_IGNORE_TERM_ENV, "1"),
        ]));
        assert!(shell.0.try_wait().unwrap().is_none(), "the shell is alive");
        reap(
            &crate::scope::ScopeManager::disabled(),
            None,
            &SweepTarget::WholeSession(HashSet::new()),
        )
        .await
        .expect("the unscoped shell must be reaped");
        assert_eq!(
            shell.0.try_wait().unwrap().unwrap().signal(),
            Some(libc::SIGHUP)
        );
    }

    /// A host with NO user manager must not be asked about derived scope
    /// names at all: no per-unit errors, no `SCOPE_CONFIRM_TIMEOUT` polls —
    /// and the sweep still reaps.
    ///
    /// This pins the scope half of a real macOS delete failure (2026-08):
    /// delete derives every open tab's unit name unconditionally, so on a
    /// manager-less host `reap_process_tree` received real unit names and
    /// `kill_scope` turned each into four "no systemd user manager" errors
    /// plus a two-second confirm poll. The sweep's own (separate) macOS
    /// failure then promoted that noise into a user-visible delete error.
    /// Skipping units when the availability probe already answered "no
    /// manager" is safe precisely because the sweep below remains the whole
    /// mechanism — which this test also re-asserts by watching the marked
    /// process die.
    #[farhelm_testtrace::test]
    async fn an_absent_user_manager_is_never_asked_about_derived_scope_units() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = spawn_marked_process(&session_id);
        let decoy = child.id();

        let observed: Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>> =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let scopes = crate::scope::ScopeManager::fake(false, sink);
        let unit = crate::scope::unit_name(&session_id, 0).expect("a UUID id must name a unit");
        reap_process_tree(
            &scopes,
            ScopeUnits::derived(vec![unit.clone()]),
            None,
            &session_id,
            &SweepTarget::AgentOnly,
        )
        .await
        .expect("scope names on a manager-less host must not fail a stop the sweep confirmed");
        assert!(
            marked_process_gone(decoy),
            "the sweep must still have reaped the marked process"
        );
        let observed = observed.lock().expect("op sink mutex poisoned");
        assert!(
            observed
                .iter()
                .all(|op| matches!(op, crate::scope::ScopeOp::Probe)),
            "an absent manager must only ever see the availability probe, got: {observed:?}"
        );
        assert_eq!(observed.as_slice(), [crate::scope::ScopeOp::Probe]);
        let _ = child.wait();
    }

    /// Durable launch evidence overrides a cached negative manager verdict.
    /// A row that says its launch was scoped proves the first probe might be
    /// stale; once a new probe succeeds, every named unit is again safe to
    /// ask about, including the derived one.
    #[farhelm_testtrace::test]
    async fn a_recorded_scope_reprobes_and_restores_the_full_kill_set() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let recorded = crate::scope::unit_name(&session_id, 0).expect("UUID scope name");
        let derived = crate::scope::unit_name(&session_id, 1).expect("UUID scope name");
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let scopes = crate::scope::ScopeManager::fake_reprobing_vanishing(false, true, 3, sink);
        let mut units = ScopeUnits::recorded(Some(recorded.clone()));
        units.extend_derived(vec![derived.clone()]);
        assert!(
            !scopes.available().await,
            "fixture premise: the cached verdict is a stale negative"
        );

        reap_process_tree(&scopes, units, None, &session_id, &SweepTarget::AgentOnly)
            .await
            .expect("a fake scope that confirms gone must leave a successful sweep");

        let observed = observed.lock().expect("op sink mutex poisoned");
        assert_eq!(
            &observed[..2],
            [crate::scope::ScopeOp::Probe, crate::scope::ScopeOp::Probe],
            "one new probe for the durable unit, and none after it was answered"
        );
        for unit in [&recorded, &derived] {
            assert!(
                observed.iter().any(|op| matches!(
                    op,
                    crate::scope::ScopeOp::Kill { unit: killed, .. } if killed == unit
                )),
                "a successful re-probe must restore {unit} to the kill set: {observed:?}"
            );
        }
    }

    /// A second negative answer still leaves the portable sweep usable, but
    /// a row-recorded scope is never silently discarded: nothing could look
    /// inside it, so the reap fails and names it (R-TMNM3), without having
    /// asked an absent manager to kill anything. The reap itself probes once:
    /// asking twice in a row learns nothing and can cost 15 seconds.
    #[farhelm_testtrace::test]
    async fn a_still_negative_reprobe_skips_a_recorded_scope_without_killing() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let recorded = crate::scope::unit_name(&session_id, 0).expect("UUID scope name");
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let scopes = crate::scope::ScopeManager::fake_reprobing(false, false, sink);
        assert!(
            !scopes.available().await,
            "fixture premise: the first check found no manager"
        );

        let error = reap_process_tree(
            &scopes,
            ScopeUnits::recorded(Some(recorded.clone())),
            None,
            &session_id,
            &SweepTarget::AgentOnly,
        )
        .await
        .expect_err("a recorded scope nobody could check is unconfirmed");
        assert!(error.to_string().contains(&recorded), "{error:#}");

        assert_eq!(
            *observed.lock().expect("op sink mutex poisoned"),
            vec![crate::scope::ScopeOp::Probe, crate::scope::ScopeOp::Probe],
            "a still-negative manager must not receive a scope kill"
        );
    }

    /// The reap behind Delete must fail when it cannot check a recorded tab
    /// scope, even when the main launch had no scope and the portable sweep
    /// was clean. A real Delete refuses earlier, while preparing its
    /// teardown, when the scope listing fails; this pins the reap's own
    /// refusal, which still holds if a scope becomes uncheckable after that.
    #[farhelm_testtrace::test]
    async fn a_recorded_tab_scope_the_manager_cannot_check_fails_the_reap() {
        let session = uuid::Uuid::new_v4().to_string();
        let tab = crate::scope::tab_unit_name(&session, &uuid::Uuid::new_v4().to_string()).unwrap();
        let scopes = crate::scope::ScopeManager::fake_reprobing(false, false, Arc::new(|_| {}));
        let mut units = ScopeUnits::recorded(None);
        units.extend_tab(Some(tab.clone()), true);
        let error = reap_process_tree_with_sweep(
            &scopes,
            units,
            None,
            &session,
            None,
            || {},
            |_| async { Ok(()) },
        )
        .await
        .expect_err("the recorded tab scope can still contain survivors");
        assert!(error.to_string().contains(&tab), "{error:#}");
    }

    /// A scope kill must never leave the sweep seeding itself from a pid the
    /// kill's own grace window let the kernel recycle.
    ///
    /// The window is real: `kill_scope` sends SIGTERM and waits up to
    /// [`KILL_GRACE`], and the terminal's root process is precisely the one
    /// most likely to die inside it. Passing a bare pid through that window and
    /// then walking the PPID closure from it would mean sweeping — and
    /// signaling — a completely unrelated process tree that happened to
    /// inherit the number.
    ///
    /// Reproduced without racing the kernel for a recycled pid: the root
    /// handed in has the pid of a live process that has nothing to do with
    /// the session, with another start time than that process has. To the
    /// sweep this is a dead root whose number was reused, and the process
    /// must still run afterwards. That a root the sweep accepts does die is
    /// proven by `delete_hangs_up_a_pinned_tab_shell_without_markers`.
    ///
    /// `validate_root_identity` refuses such a root first. `tree_in` and
    /// `signal_validated` compare the start time again, so this test can
    /// still pass when only a later check is lost, or when the first is
    /// skipped and the pair is passed on unchanged.
    /// `changed_root_identity_is_refused_as_a_sweep_root` covers the first
    /// two by themselves.
    #[farhelm_testtrace::test]
    async fn a_dead_root_pid_is_never_seeded_into_the_sweep() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut unrelated = FixtureChild(crate::procs::sleeper::spawn(&[]));
        let (pid, starttime) = capture_process_identity(unrelated.0.id())
            .expect("the child must be readable")
            .expect("the child must be running");

        let scopes = crate::scope::ScopeManager::disabled();
        reap_process_tree(
            &scopes,
            ScopeUnits::default(),
            Some((pid, starttime.wrapping_add(1))),
            &session_id,
            &SweepTarget::AgentOnly,
        )
        .await
        .expect("a dead root pid must not fail the sweep");
        assert!(
            unrelated
                .0
                .try_wait()
                .expect("look at the unrelated process")
                .is_none(),
            "the process that now has the dead root's pid must survive the sweep"
        );
    }

    /// A sweep never finds the supervisor running it, nor anything it could
    /// reach only through that supervisor (R-SRER9).
    ///
    /// Why it matters: on a Mac, a supervisor whose app was opened from inside
    /// a session is a descendant of that session. It used to find itself when
    /// the session was stopped, and ended or froze itself, which left every
    /// other session without a manager. Specified: with this process given
    /// both as the root and as an identity from an earlier round, the
    /// enumeration contains neither it nor an unmarked child of it, and still
    /// contains a child that carries the session's marker. Nothing is
    /// signalled.
    #[farhelm_testtrace::test]
    fn a_sweep_passes_over_the_supervisor_running_it() {
        let session_id = uuid::Uuid::new_v4().to_string();
        let marked = FixtureChild(spawn_marked_process(&session_id));
        let unmarked = FixtureChild(crate::procs::sleeper::spawn(&[]));
        let own = std::process::id();
        let read = |pid: u32| match procs::read_process(pid) {
            Ok(Some((parent, starttime, _))) => (parent, starttime),
            other => panic!("test setup: reading pid {pid}: {other:?}"),
        };
        assert_eq!(
            read(unmarked.0.id()).0,
            own,
            "test setup: the unmarked process must be this one's child"
        );

        let (tree, _unreadable) = enumerate_tree(
            Some(own),
            &session_id,
            &HashMap::from([(own, read(own).1)]),
            &SweepTarget::AgentOnly,
        )
        .expect("the process table must be readable");
        assert_eq!(
            tree.identities.keys().copied().collect::<Vec<_>>(),
            vec![marked.0.id()],
            "only the marked child belongs to the session"
        );
        assert!(
            !marked_process_gone(unmarked.0.id()),
            "the unmarked child must have been there to find"
        );
    }

    /// A root identity captured before teardown remains eligible when the
    /// same process is still present at sweep entry. This pins the normal
    /// path so the recycled-pid guard does not accidentally disable a live
    /// terminal root.
    #[farhelm_testtrace::test]
    fn matching_root_identity_is_admitted_as_a_sweep_root() {
        let pid = std::process::id();
        let identity = capture_process_identity(pid)
            .expect("the test process must be readable")
            .expect("the test process must exist");
        assert_eq!(
            validate_root_identity(Some(identity), "matching").expect("readable"),
            Some(identity)
        );
    }

    /// A root process that exists but cannot be read fails the teardown
    /// instead of being treated as gone at the re-validation step.
    ///
    /// Why it matters: dropping an unreadable root let Stop, Delete and Close
    /// Tab skip walking the terminal's process tree and still report "nothing
    /// left running"; R-TMNM3 counts a process Farhelm
    /// tried to reap but could not examine as unconfirmed, never as gone.
    /// Specified: a read error yields `Err`, while a missing row stays
    /// `Ok(None)`.
    #[farhelm_testtrace::test]
    fn an_unreadable_root_process_is_unconfirmed_not_gone() {
        assert!(root_from_read(42, 7, Err("malformed stat".to_string()), "unreadable").is_err());
        assert!(matches!(
            root_from_read(42, 7, Ok(None), "vanished"),
            Ok(None)
        ));
    }

    /// A changed start time must remove the root before enumeration can
    /// walk its descendants. The marker and scope paths are exercised by the
    /// surrounding reap tests; this direct boundary test isolates the
    /// identity decision without signaling the test process. A round of the
    /// walk makes the same decision about an identity it was handed, since
    /// the number can change hands after the first check, too.
    #[farhelm_testtrace::test]
    fn changed_root_identity_is_refused_as_a_sweep_root() {
        let pid = std::process::id();
        let (_, actual_starttime, _) = procs::read_process(pid)
            .expect("the test process must be readable")
            .expect("the test process must have a process row");
        let changed = (pid, actual_starttime.wrapping_add(1));
        assert_eq!(
            validate_root_identity(Some(changed), "changed").expect("readable"),
            None
        );
        assert_eq!(
            tree_through_another_user(&[(10, 101)]),
            HashMap::new(),
            "process 10 started at 100"
        );
    }

    /// The final SIGKILL covers every identity the sweep froze, including
    /// one that dropped out of the last enumeration.
    ///
    /// Why it matters: a stopped process that the last enumeration could not
    /// see (an unreadable process row, or a setuid exec that changed its
    /// owner on a host that hides other users' processes) used to receive neither SIGKILL nor the guard's SIGCONT, and
    /// stayed frozen holding its ports and files after stop or delete.
    #[test]
    fn the_final_kill_set_includes_identities_frozen_in_earlier_passes() {
        let mut stopped = StoppedProcessGuard::new();
        stopped.record(&HashMap::from([(100, 1), (200, 2)]));
        stopped.record(&HashMap::from([(300, 3)]));
        let last = HashMap::from([(100, 1), (400, 4)]);

        let kill_set = stopped.kill_set(&last);

        assert_eq!(
            kill_set,
            HashMap::from([(100, 1), (200, 2), (300, 3), (400, 4)]),
            "every frozen identity and every finally enumerated one must be killed"
        );
        stopped.disarm();
    }

    /// `signal_validated`'s entire reason to exist: a pid whose CURRENT
    /// start-time does not match what was recorded earlier must be left
    /// alone, even under a signal as unblockable as `SIGKILL`.
    /// Uses a REAL child process (there is no way to fabricate a process
    /// table row) and a starttime that cannot possibly be correct, then
    /// confirms the child is still alive before cleaning it up for real.
    #[farhelm_testtrace::test]
    fn signal_validated_skips_a_pid_whose_starttime_does_not_match() {
        let mut child = std::process::Command::new("sleep")
            .arg("5")
            .spawn()
            .expect("spawn a real child to validate against");
        let pid = child.id();
        let (_, real_starttime, _state) = procs::read_process(pid)
            .expect("reading a just-spawned child must not error")
            .expect("a just-spawned child must have a readable process row");

        // Any starttime other than the real one proves the point; adding
        // a large offset makes collision with the real value effectively
        // impossible without needing to reason about clock/jiffy units.
        let bogus_starttime = real_starttime.wrapping_add(999_999_999);
        signal_validated(pid, bogus_starttime, libc::SIGKILL, &send_signal)
            .expect("a starttime mismatch is a skip, not an error");

        // sleep-ok: preserve the survival observation window; a wrongly delivered SIGKILL need not be visible to try_wait immediately.
        std::thread::sleep(Duration::from_millis(200));
        assert!(
            matches!(child.try_wait(), Ok(None)),
            "child must survive a signal validated against the wrong starttime"
        );

        // Clean up for real, with the correct identity this time —
        // otherwise this test leaks a `sleep 5` process.
        signal_validated(pid, real_starttime, libc::SIGKILL, &send_signal)
            .expect("signaling with the correct starttime must succeed");
        let _ = child.wait();
    }

    /// A signal receipt names its exact tab and only successful recipients.
    /// The owned child establishes a real syscall outcome, while a stale
    /// identity must not be described as a process that received the signal.
    #[farhelm_testtrace::test]
    fn sweep_signal_log_distinguishes_recipients_from_stale_candidates() {
        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let pid = child.id();
        let (_, identity, _) = procs::read_process(pid)
            .unwrap()
            .expect("owned child is live");
        let target = SweepTarget::Tab("sample-tab".into());
        let stale = HashMap::from([(pid, identity.wrapping_add(1))]);
        let sweep = |pids: &HashMap<u32, u64>| {
            signal_sweep(pids, libc::SIGKILL, "sample-session", &target, &send_signal)
        };
        assert!(sweep(&stale).is_empty());
        assert!(
            child.try_wait().unwrap().is_none(),
            "stale identity must not signal the child"
        );
        let live = HashMap::from([(pid, identity)]);
        assert!(sweep(&live).is_empty());
        child.wait().unwrap();
        let lines = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("process-tree sweep signal completed")
            .unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].fields["signalled_count"], "0");
        assert_eq!(lines[1].fields["signalled_count"], "1");
        assert_eq!(lines[1].fields["pids"], format!("[{pid}]"));
        assert_eq!(lines[1].fields["tab"], format!("{:?}", Some("sample-tab")));
        assert_eq!(lines[1].fields["truncated"], "false");
    }
}
