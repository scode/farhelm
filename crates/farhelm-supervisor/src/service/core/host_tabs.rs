//! Terminal tabs, each of which runs in a terminal host of its own (the
//! plan's PR 18): opening one, the tab strip and lookup, closing one, the
//! automatic reap of one whose shell exited, and finding them again after a
//! supervisor restart.
//!
//! ## What a host tab is
//!
//! A host whose child is today's tab chain (the forwarder, then
//! `farhelm internal tab-shell`, which enters the session's directory and
//! execs the user's login shell), inside the tab's own scope on Linux; its
//! environment is a host child's (`host_launch::host_child_env`: the supervisor's
//! environment with Farhelm's terminal variables and, on a Mac, a default
//! language), with the tab's markers and credential, which reach the child
//! only. The host itself
//! carries none, so no marker sweep ever ends it.
//!
//! Its client tag (R-30NDZ) names the session, the tab's id and stable
//! number (R-PEVNX), whether its child runs in a scope of its own,
//! and its creation time, which orders the session's host tabs. A new
//! tab is stamped past the session's newest, so a clock stepped backwards
//! cannot reorder them. A tab has no stored row. The tag is what a tab
//! host is recognized by, and the session's runtimes for its tab hosts live in its
//! session cells ([`HostTab`], `SessionCells::host_tabs`), where the tab
//! strip, lookup, the reap, Stop and Delete read them.
//! Stop closes them through the same per-tab close after reaping its agent;
//! Restart shares the cell and keeps them running.
//! Beside the tag, every tab host start writes a launch record (R-WBJ5C,
//! the agent launch's record under a tab's name, `host_launch`'s "The launch
//! record"), before its first stage is given the spec, under the supervisor's
//! `host_scan` fence as an agent start holds it.
//! It isn't a registry of tabs. It is how Close and Delete find a tab
//! host no runtime holds, and how a restarted supervisor
//! knows which socket to ask, cross-checked against the host's tag.
//!
//! ## Opening
//!
//! [`Supervisor::open_host_tab`], under the session's lifecycle claim on a
//! supervisor-owned task (`Supervisor::open_tab` decides the gate): the host
//! starts at the size of the agent's terminal (its host's emulator), so the
//! first attach repaints nothing; the open then
//! waits up to `TAB_LAUNCH_SETTLE` for the shell to die, from the runtime's
//! view of the child, and a shell dead by then is a refused open whose detail is
//! the emulator's screen once the host's exit record has been processed (its
//! last words); `host_scan` is let go as soon as the shell is seen not
//! alive. Any failure after the host started ends it (its `Shutdown`, else
//! the verified signal, `Supervisor::end_launch_host`), sweeps the tab's
//! scope and marker (with a root only when a runtime pinned the child, so
//! a failure before adoption sweeps without one), and removes its record,
//! so a failed open leaves nothing; what cannot be confirmed cleaned up is
//! in the refusal.
//!
//! ## Closing and reaping
//!
//! [`Supervisor::close_host_tab_under_claim`] closes the named tab only.
//! An adopted tab can be closed even when its host is frozen if the
//! handle knows which process it adopted. The child it pinned still
//! gives the sweep a root while that child runs. For a
//! startup placeholder, Close settles the launch record again. It checks
//! any readable tag against both ids and uses that connection to pin
//! the child and shut the host down. Without a readable answer it can
//! only end a verified process at the recorded socket (R-KW9AD, R-W9XEF).
//!
//! Sweep first, then detach the viewer and end the host. A final sweep
//! catches what outlived the hangup. For a host found gone that's the
//! only sweep. The tab and record stay until both the host's end and
//! cleanup are confirmed. An unconfirmed end or a failed final sweep
//! marks the tab for the reap ([`HostTab::end_failed`]). A failed first
//! sweep of a live tab doesn't give the reap permission to close it.
//! A restart loses that retry state. A tab found again can be closed
//! again, and Delete can still clean up the session (R-BV9CM).
//!
//! The automatic reap is driven by the host's exit event:
//! the runtime announces it on the supervisor's liveness notifier, which
//! wakes the ticker's reap pass, so an exited tab disappears without a poll
//! (`ticker::reap_dead_host_tabs`).
//!
//! ## After a restart
//!
//! [`adopt_tab_hosts`] runs in every reload beside the agent hosts'
//! attribution: for every session the store holds, each of its tab records
//! names a socket, and a live host there whose tag names that session and
//! tab is adopted as recovered. What cannot be used is kept as a placeholder
//! that lists the tab but cannot drive it. Close can still verify it
//! from the record (R-KW9AD). A gone host is dropped only once its record
//! is settled by the rules a retried create uses: a start its supervisor
//! did not finish may still bring its host up, during the scan or after it,
//! and that host is adopted rather than left running unseen. The settles
//! run all at once, so a reload pays for the slowest (for a first stage that
//! never finishes, about twenty seconds normally and longer when
//! process-table reads stall, R-NCAFY), not for their sum. Tab records of sessions the
//! store no longer holds are left for the startup reclaim of orphaned hosts
//! (`host_reclaim`), which `serve` runs once both reloads are done, and which
//! leaves their hosts running (the records keep those sessions known) and
//! removes a record once its host is gone; so is the record of a tab dropped
//! here as gone, which that reclaim removes, with any socket file its killed
//! host left, once its host is still gone.
//! While the supervisor runs, a placeholder or a runtime that became
//! unavailable is tried again when its reason may pass (`host_handover`,
//! "Adopting again"). The retry looks only at its socket, keeps the tab's
//! id, and preserves a known creation stamp, number and scope across outcomes. A
//! startup placeholder learns those from a readable tag. A host found gone
//! stays as a finished tab for the ordinary reap, which checks the adopted
//! process or settles the record before removing it. A tab marked for
//! retry by a failed close is never re-adopted.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use farhelm_proto::{ErrorKind, TabInfo};
use terminal_host::protocol::Size;
use tokio::task::JoinSet;
use tracing::{debug, info, warn};

use super::host_handover::{GoneHosts, absolute_hosts_dir, unavailability};
use super::host_launch::{
    AtRecordedSocket, HostLeft, LaunchHostRecord, host_child_env, read_launch_record,
    settle_launch_record_with,
};
use super::{
    KeyedGuard, RequestError, SessionEntry, Supervisor, TabCloseSweep, TabOpenStage, TabReapAnchor,
    error_kind,
};
use crate::hosts::terminal::{Child, pin_child};
use crate::hosts::{
    AdoptError, Adoption, ChildSpec, DEFAULT_JOURNAL_CAP, HostEvidence, HostRegistry, HostRole,
    HostTag, HostTerminal, HostTerminalOptions, LiveHost, Liveness, NamedHost, ScanOptions,
    SpawnError, Unavailability,
};
use crate::service::session_hosts::{RecordFor, RecordedHost};
use crate::service::sweep::{CleanupAction, ManagerQuery, Reaped, cleanup_failure};
use crate::service::terminals::{TAB_LAUNCH_SETTLE, TAB_LAUNCH_SETTLE_STEP};
use crate::terminal_process::TerminalProbe;

/// The main terminal may disappear between the click and the lifecycle claim.
/// Choose the shell hint from the launch under the claim (R-1B2H0).
/// For other launches this gate hasn't checked the restart offer (R-3XDE5).
pub(super) fn missing_terminal(launch: &farhelm_proto::SessionLaunch) -> RequestError {
    let advice = if launch.is_shell() {
        "Use Replace to start a fresh shell."
    } else {
        "Use Restart if available, or choose Replace with… to start fresh."
    };
    RequestError::new(
        ErrorKind::Conflict,
        format!("This session can no longer open new terminal tabs. {advice}"),
    )
}

/// Keep the remedy for common write failures without exposing the internal
/// record path. The caller logs the original I/O error with its context.
fn record_problem(kind: std::io::ErrorKind) -> &'static str {
    match kind {
        std::io::ErrorKind::StorageFull => {
            "The disk on this host is full. Free some space and try again."
        }
        std::io::ErrorKind::PermissionDenied => {
            "Farhelm doesn't have permission to save the new terminal's state on this host."
        }
        _ => "Farhelm couldn't save the new terminal's state.",
    }
}

/// Attach and New terminal ask about the same runtime. Only Attach can
/// target a shell tab or ask the app to stop reconnecting automatically.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::service) enum TerminalRequest {
    AttachMain,
    AttachShell,
    NewTab,
}

impl TerminalRequest {
    /// Explain the observed failure and tell Attach whether waiting can
    /// help. New terminal uses the explanation alone. A refused folder
    /// needs repair even while the supervisor keeps checking it.
    pub(in crate::service) fn unreadable(
        self,
        host: &crate::hosts::HostTerminal,
        entry: &SessionEntry,
        reason: &crate::hosts::Unavailability,
    ) -> (String, bool) {
        use crate::hosts::registry::ScanFailure;
        let subject = match self {
            Self::AttachMain => "this terminal",
            Self::AttachShell => "this shell tab",
            Self::NewTab => "a new terminal tab",
        };
        if let Unavailability::NotScanned(ScanFailure::UnsafeFolder(problem)) = reason {
            return (format!("Farhelm can't open {subject}. {problem}"), true);
        }
        if self != Self::AttachShell
            && entry.run.recovery == super::LaunchRecovery::FolderUnreadable
        {
            return (
                "Farhelm is still checking which terminal belongs to this session.".into(),
                false,
            );
        }
        let mut why = format!(
            "Farhelm can't open {subject} because {}.",
            reason.tab_problem()
        );
        if reason.may_pass() {
            why.push_str(match self {
                Self::AttachMain => " Farhelm keeps trying to connect.",
                Self::AttachShell => " Try Reconnect in a moment.",
                Self::NewTab => " Try again shortly.",
            });
            return (why, false);
        }
        if reason.is_from_newer_version() {
            if self == Self::NewTab {
                why.push_str(" Update Farhelm on this host.");
                return (why, true);
            }
            why.push_str(" Update Farhelm on this host to use it.");
        } else if self == Self::AttachShell {
            why.push_str(" Waiting won't fix this.");
        }
        if self != Self::AttachShell {
            if self == Self::NewTab {
                why.push_str(" The session's main program may still be running.");
            }
            // Delete has to verify ownership afresh (R-NNGTQ). A peer
            // at the socket alone isn't a lead. A tag can identify the
            // session even without peer credentials, but a replacement
            // invalidates it. A failed screen restore follows a tag match
            // even though its placeholder has neither tag nor process pin.
            let identified = matches!(reason, Unavailability::Snapshot(_))
                || (!matches!(reason, Unavailability::Replaced)
                    && host
                        .tag()
                        .is_some_and(|tag| tag.session_id == entry.info.id));
            if host.adopted_process().is_some() || identified {
                why.push_str(
                    " You can delete the session if Farhelm can verify the terminal and all open tabs.",
                );
                why.push_str(if self == Self::NewTab {
                    " This ends the program and any open tabs."
                } else {
                    " This ends the tabs too."
                });
            } else {
                why.push_str(" Farhelm can't confirm this terminal belongs to the session.");
            }
        }
        (why, true)
    }
}

// ---- The session's host tabs -----------------------------------------------------

/// One of a session's terminal tabs that runs in a terminal host, with what
/// its client tag says about it.
#[derive(Debug, Clone)]
pub(crate) struct HostTab {
    /// The tab's id (`TabInfo::id`), as its tag carries it.
    pub(crate) tab_id: String,
    /// The tag's stable number, absent on a version 1 tab or until a
    /// startup placeholder learns it. A temporary label belongs only
    /// to the listing that assigned it (R-PEVNX).
    pub(crate) number: Option<NonZeroU32>,
    /// The tag's creation stamp, which orders the session's host tabs.
    /// `u64::MAX` for a startup placeholder whose tag could not be read,
    /// which then lists last. Once learned, kept across re-adoptions even
    /// when a later retry cannot read the host.
    pub(crate) created_ns: u64,
    /// Whether the tab's program runs in the tab's own systemd scope, which
    /// closing it must then stop. Learned from the tag and kept across
    /// re-adoptions; unknown (`false`) for an unread startup placeholder.
    pub(crate) scoped: bool,
    /// The runtime that drives the tab's host, or a placeholder for a host a
    /// restarted supervisor could not use (`HostTerminal::unavailable`),
    /// or a gone-reading handle waiting for the reap to close the tab.
    pub(crate) host: HostTerminal,
    /// A checked placeholder reported a reaped shell. Hide it at once,
    /// but keep checking before cleanup. Its host can still be serving
    /// the final screen and no runtime processed an exit (R-YDVED).
    pub(crate) shell_reaped: bool,
    /// A close the reap may finish even without an exit notification.
    /// Ending the host can stop the runtime before it reports an exit,
    /// and a startup placeholder has no runtime to report one. The mark
    /// covers an unconfirmed end, a failed final sweep, and a failed
    /// first sweep of a tab the reap already knows finished. Never set
    /// it for a user's failed first sweep while the shell may still
    /// run (R-W9PAV).
    pub(crate) end_failed: bool,
    /// Whether a close of this tab confirmed its host ended, whatever the
    /// runtime's status says. A close that ends the host by its `Shutdown`
    /// leaves the runtime reading the host dead, but one that falls back to
    /// aborting the runtime and ending the adopted process by the verified
    /// signal (`Supervisor::end_launch_host`) leaves it reading whatever it
    /// last read, often "running". When the sweep after such an end fails,
    /// the tab stays for the reap to sweep again ([`Self::end_failed`]), and
    /// without this flag it would stay listed as a live tab and hold Stop's
    /// and Delete's open-tab guards (R-9BG71, R-FECXS) until a retry
    /// succeeded. Once set it is never cleared: the host it confirmed ended
    /// does not come back. Kept in memory only, like the rest of a failed
    /// close's state (R-BV9CM).
    pub(crate) host_ended: bool,
    /// Failed close attempts, including automatic checks that could
    /// not confirm a missing socket really meant the host was gone.
    pub(crate) failed_ends: u32,
    /// When the reap may check this tab again after a failed close: one
    /// second after the first failure, doubling with each further one, at
    /// most a minute apart ([`retry_delay`]), as re-adoption backs off.
    /// Without `end_failed`, a deadline asks only for a fresh liveness
    /// check. A placeholder has no runtime to announce its shell's exit.
    pub(crate) retry_at: Option<tokio::time::Instant>,
}

impl HostTab {
    /// Report the stored number only. The app assigns temporary labels
    /// from the whole list, and only the ID identifies a tab for Close.
    pub(crate) fn tab_info(&self) -> TabInfo {
        TabInfo {
            id: self.tab_id.clone(),
            number: self.number.map(NonZeroU32::get),
        }
    }

    /// Whether the tab is over: its shell exited (the runtime processed
    /// the exit record or Close checked a placeholder's shell directly,
    /// [`Self::shell_reaped`]), or its host ended
    /// under it (killed, say), or a close confirmed its host ended
    /// ([`Self::host_ended`]), each of which leaves nothing to show. The
    /// state in which the tab strip and lookup hide it, and the reap closes
    /// it. A missing socket can hide a tab before we know its host
    /// ended. The reap still has to check the process (R-7FHN1).
    pub(crate) fn finished(&self) -> bool {
        if self.host_ended || self.shell_reaped {
            return true;
        }
        match self.host.evidence() {
            HostEvidence::Owned { dead, .. } => dead,
            HostEvidence::Absent => true,
            HostEvidence::Unattributed => false,
        }
    }

    /// A failed close owns the next check even when it can only
    /// recheck an exit. Re-adoption would lose the retry deadline and
    /// show the shell again until replay reaches the exit (R-NN9S9).
    pub(super) fn awaiting_cleanup(&self) -> bool {
        self.end_failed || self.shell_reaped
    }

    /// The reap needs evidence the shell exited or permission to finish
    /// a close. Either can have a retry time. A placeholder may read
    /// gone and yet have a live process at its recorded socket, in which
    /// case the reap backs off without acquiring permission to end it.
    pub(crate) fn reap_due(&self) -> bool {
        (self.end_failed || self.finished())
            && self
                .retry_at
                .is_none_or(|at| at <= tokio::time::Instant::now())
    }

    /// A failed check costs the same reap permit and lifecycle claim as
    /// a close. Both wait between attempts, even when we can't mark the
    /// tab for unconditional cleanup (R-7FHN1).
    fn back_off(&mut self) {
        self.failed_ends = self.failed_ends.saturating_add(1);
        self.retry_at = Some(tokio::time::Instant::now() + retry_delay(self.failed_ends));
    }

    /// A startup tab whose host cannot be used. Its creation stamp,
    /// number and scope are unknown, so it lists last. Re-adoption can learn
    /// them from the tag; a failed retry of a known tab keeps its old
    /// metadata instead of reverting to these defaults. Close and Delete
    /// settle its record afresh (R-KW9AD).
    fn placeholder(
        tab_id: &str,
        socket: &Path,
        reason: Unavailability,
        peer: Option<crate::hosts::HostProcess>,
    ) -> HostTab {
        HostTab {
            tab_id: tab_id.to_string(),
            number: None,
            created_ns: u64::MAX,
            scoped: false,
            host: HostTerminal::unavailable(socket, reason, peer),
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        }
    }

    /// Keep the tab's stamp, number and scope across a retry without reclassifying a
    /// successfully adopted runtime. Only a failed placeholder inherits
    /// the old pinned process; a new runtime owns its newly adopted peer,
    /// even if its task already made it unavailable before installation.
    pub(super) fn after_retry(mut self, old: &HostTab) -> HostTab {
        // Liveness can advance as soon as adoption spawns the runtime.
        // Construction provenance, rather than current liveness alone,
        // decides whether this is an adoption failure.
        if self.host.is_placeholder()
            && let Liveness::Unavailable { reason, peer } = self.host.liveness()
        {
            self.host = old.host.unavailable_again(reason, peer);
        }
        // A startup placeholder learns these facts from its first usable
        // tag. A number proves the tag was readable even for a stamp
        // that happens to equal the placeholder sentinel.
        if old.created_ns != u64::MAX || old.number.is_some() {
            self.created_ns = old.created_ns;
            self.number = old.number;
            self.scoped = old.scoped;
        }
        self
    }
}

/// A session's host tabs (`SessionCells::host_tabs`): a leaf mutex, held
/// across no await.
pub(crate) type HostTabs = Arc<std::sync::Mutex<Vec<HostTab>>>;

/// A [`HostTabs`] cell holding `tabs`.
pub(crate) fn host_tab_cell(tabs: Vec<HostTab>) -> HostTabs {
    Arc::new(std::sync::Mutex::new(tabs))
}

/// A copy of the cell's tabs, in creation order (the tag's stamp, then the
/// tab id for equal stamps, so repeated reads agree).
pub(crate) fn host_tabs_of(cell: &HostTabs) -> Vec<HostTab> {
    let mut tabs = cell.lock().unwrap_or_else(|e| e.into_inner()).clone();
    tabs.sort_by(|a, b| (a.created_ns, a.tab_id.as_str()).cmp(&(b.created_ns, b.tab_id.as_str())));
    tabs
}

/// The tabs of a session as its tab strip lists them, in creation order:
/// finished ones ([`HostTab::finished`]) left out unless `include_exited`
/// (the teardown's spelling).
/// An unavailable placeholder stays listed until its host is confirmed
/// ended. A gone-reading one is hidden while the reap checks its record.
pub(crate) fn listed_host_tabs(cell: &HostTabs, include_exited: bool) -> Vec<TabInfo> {
    host_tabs_of(cell)
        .into_iter()
        .filter(|tab| include_exited || !tab.finished())
        .map(|tab| tab.tab_info())
        .collect()
}

/// The host tab called `tab_id`, if the session has one.
pub(crate) fn find_host_tab(cell: &HostTabs, tab_id: &str) -> Option<HostTab> {
    cell.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|tab| tab.tab_id == tab_id)
        .cloned()
}

/// Remove the tab whose runtime is `host` from the cell, if it is still
/// there.
fn forget_host_tab(cell: &HostTabs, host: &HostTerminal) {
    cell.lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|tab| tab.host != *host);
}

/// The first wait before the reap closes a tab again after a failed end.
const RETRY_FIRST: std::time::Duration = std::time::Duration::from_secs(1);

/// The longest wait between two such closes.
const RETRY_MAX: std::time::Duration = std::time::Duration::from_secs(60);

/// How long the reap waits after failed end number `failures` (1 for the
/// first) before closing the tab again: 1 s doubling, at most a minute.
fn retry_delay(failures: u32) -> std::time::Duration {
    RETRY_FIRST
        .saturating_mul(1 << failures.saturating_sub(1).min(6))
        .min(RETRY_MAX)
}

/// Ask the reap to settle this placeholder again without authorizing
/// it to end a live shell. A new handle supersedes the observation
/// that prompted the check (R-7FHN1).
fn defer_exit_check(cell: &HostTabs, host: &HostTerminal) {
    let mut tabs = cell.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(current) = tabs.iter_mut().find(|current| current.host == *host) {
        current.back_off();
    }
}

/// Mark the tab whose runtime is `host` as one whose close could not
/// confirm its host ended or its sweeps ([`HostTab::end_failed`]), and set
/// when the reap may try again ([`HostTab::retry_at`]), one backoff step
/// later than the previous failure's. Never for a user's close of a live tab
/// whose first sweep failed: the mark lets the reap close a tab whatever its
/// shell is doing. `host_ended` says the close did confirm the host ended
/// (only the sweep after it failed), which hides the tab from then on
/// ([`HostTab::host_ended`]); a `false` never clears an earlier close's
/// confirmation.
///
/// Returns whether the mark took a tab out of the listing, the one change
/// here a viewer can see: the caller hints the sessions changed only then
/// (R-MQYER), since a tab its runtime already read ended, or one an earlier
/// close already hid, was not listed before the mark either.
fn mark_end_failed(cell: &HostTabs, host: &HostTerminal, host_ended: bool) -> bool {
    let mut hidden = false;
    for tab in cell
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter_mut()
        .filter(|tab| tab.host == *host)
    {
        let was_listed = !tab.finished();
        tab.end_failed = true;
        tab.host_ended |= host_ended;
        tab.back_off();
        hidden |= was_listed && tab.finished();
    }
    hidden
}

/// The ids of the session's host tabs the reap is to close
/// ([`HostTab::reap_due`]).
pub(crate) fn reap_due_host_tabs(cell: &HostTabs) -> Vec<String> {
    host_tabs_of(cell)
        .into_iter()
        .filter(HostTab::reap_due)
        .map(|tab| tab.tab_id)
        .collect()
}

/// The lifecycle claim serializes this choice with other opens. A hidden
/// tab can still be named by a cleanup failure, and an unnumbered tab can
/// already have a name on screen. Reserve both (R-PEVNX). If there
/// is no larger number, refuse the open before starting a shell.
fn next_tab_number(cell: &HostTabs) -> Option<NonZeroU32> {
    let tabs = host_tabs_of(cell);
    let listed: Vec<_> = tabs
        .iter()
        .filter(|tab| !tab.finished())
        .map(HostTab::tab_info)
        .collect();
    let highest = tabs
        .iter()
        .filter_map(|tab| tab.number.map(NonZeroU32::get))
        .chain(farhelm_proto::tab_numbers(&listed))
        .max()
        .unwrap_or(0);
    NonZeroU32::new(highest.checked_add(1)?)
}

/// The creation stamp for a new tab of the session whose host tabs `cell`
/// holds: now, but never at or below the newest stamp already there, so
/// that a wall clock stepped backwards between two opens cannot list the
/// later tab first (the stamp is the order, and it is kept in the tag for
/// good). Placeholders' unknown stamps (`u64::MAX`) are not counted.
fn next_creation_stamp(cell: &HostTabs) -> u64 {
    let newest = cell
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .map(|tab| tab.created_ns)
        .filter(|stamp| *stamp != u64::MAX)
        .max();
    let now = crate::hosts::tag::creation_stamp();
    match newest {
        Some(newest) => now.max(newest.saturating_add(1)),
        None => now,
    }
}

// ---- Opening ---------------------------------------------------------------------

/// The size a new tab starts at when the agent's terminal gives none: the
/// size every terminal Farhelm makes has before a viewer resizes it.
const DEFAULT_TAB_SIZE: Size = Size { cols: 80, rows: 24 };

/// Why [`Supervisor::start_tab_host`] did not start the tab.
enum TabStartFailure {
    /// The start failed; `left` says what it may have left at its socket,
    /// for [`Supervisor::unwind_unstarted_tab`].
    Unwind {
        /// Only a successful publication gives this attempt a file to
        /// unlink. A collision leaves the previous record untouched.
        record: Option<PathBuf>,
        error: anyhow::Error,
        /// Keep the address for diagnostics even after a confirmed exit.
        /// Only `left` authorizes a cleanup attempt there.
        socket: Option<PathBuf>,
        left: HostLeft,
    },
    /// The start was interrupted on purpose (`HostStartInterrupt`), as a
    /// supervisor crash would interrupt it: the open returns at once with
    /// no cleanup, leaving the record and the first stage.
    #[cfg(any(test, feature = "test-seams"))]
    Interrupted(anyhow::Error),
}

/// A tab host started and adopted, before it is published.
struct StartedTab {
    /// Exact path for unwind if the tab dies before publication.
    record: PathBuf,
    host: HostTerminal,
    /// `host_scan` held shared since just before the first stage started,
    /// until the tab is published in its session's cell (or given up, when
    /// it must be released first: ending the host takes the lock
    /// exclusively).
    spawning: tokio::sync::OwnedRwLockReadGuard<()>,
}

impl Supervisor {
    /// Open a terminal tab of `entry`'s session in a terminal host of its
    /// own, and publish it in the session's cell (module docs, "Opening").
    ///
    /// Called by `Supervisor::open_tab` on its supervisor-owned task, under
    /// the session's lifecycle claim, once the gate passed and the working
    /// directory was checked: `agent` is the session's agent terminal, which
    /// gives the tab's size (a directly integrated agent has none, and its
    /// tab starts at [`DEFAULT_TAB_SIZE`]), and `cwd` the directory the tab
    /// enters.
    pub(super) async fn open_host_tab(
        &self,
        entry: &SessionEntry,
        session_token: &str,
        agent: Option<&HostTerminal>,
        cwd: &str,
    ) -> Result<TabInfo, RequestError> {
        let session_id = entry.info.id.as_str();
        let tab_id = uuid::Uuid::new_v4().to_string();
        let number = next_tab_number(&entry.session.host_tabs).ok_or_else(|| {
            warn!(session = ?session_id, tab = %tab_id, "terminal tab numbers exhausted");
            RequestError::new(
                ErrorKind::Conflict,
                "No higher terminal tab number is available in this session.",
            )
        })?;
        // Before anything starts: without a scope there is no tab (R-CEY1Z).
        let scope_prefix = self.tab_scope_prefix(session_id, &tab_id).await.inspect_err(|error| {
            warn!(session = ?session_id, tab = %tab_id, %error, "preparing the terminal tab scope failed");
        })?;
        let scoped = !scope_prefix.is_empty();
        let env = self.tab_environment(session_id, session_token, &tab_id);
        let (argv, shell) = self.tab_command(cwd, scope_prefix).await;
        let size = agent
            .and_then(Self::agent_terminal_size)
            .unwrap_or(DEFAULT_TAB_SIZE);
        let record = crate::launch::tab_host_record_path(&self.state_dir, session_id, &tab_id);
        let tag = HostTag {
            session_id: session_id.to_string(),
            created_ns: next_creation_stamp(&entry.session.host_tabs),
            role: HostRole::Tab {
                tab_id: tab_id.clone(),
                number: Some(number),
                scoped,
            },
        };
        let StartedTab {
            host,
            spawning,
            record,
        } = match self
            .start_tab_host(&record, argv, &env, cwd, size, &tag, &shell)
            .await
        {
            Ok(started) => started,
            Err(TabStartFailure::Unwind {
                error,
                left,
                record,
                socket,
            }) => {
                warn!(session = ?session_id, tab = %tab_id, ?socket, error = %format_args!("{error:#}"),
                    "starting the terminal tab failed");
                return Err(self
                    .unwind_unstarted_tab(
                        session_id,
                        &tab_id,
                        scoped,
                        record.as_deref(),
                        left,
                        error,
                    )
                    .await);
            }
            #[cfg(any(test, feature = "test-seams"))]
            Err(TabStartFailure::Interrupted(error)) => {
                return Err(RequestError::new(ErrorKind::Internal, format!("{error:#}")));
            }
        };
        // Held until the tab is published, or given up as soon as its shell
        // is found not alive: the refusal below waits up to two more seconds
        // for the host's exit record, which no other session's host spawn or
        // socket removal should wait behind.
        let mut spawning = Some(spawning);
        let tab = HostTab {
            tab_id: tab_id.clone(),
            number: Some(number),
            created_ns: tag.created_ns,
            scoped,
            host,
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        };

        // The dead-at-reply refusal (`ControlMsg::OpenTab`'s contract).
        //
        // A bounded settle rather than one instantaneous read, and the
        // difference is the promise itself: a shell that cannot start dies
        // in microseconds, but a single check fired the moment the host is
        // adopted can race that death, and losing the race means reporting
        // a SUCCESSFUL open holding a corpse, which is exactly what this
        // refusal exists to prevent. "Already dead when the open would
        // reply" is a statement about when the supervisor chooses to reply,
        // so it chooses to reply late enough for the answer to mean
        // something. A healthy open pays the whole window, so it is sized
        // for a hand-driven operation; the settle ends early the moment the
        // shell IS dead. The wait reads the runtime's pinned child
        // (`Self::settled_host_tab`), which says dead as soon as the child
        // stops running, before the host has even reported it. The gate is
        // the test-only handle on the "already dead" side of that window
        // ([`super::TabSettleGate`]); production installs none.
        if let Some(gate) = self.seams.faults.tab_settle_gate() {
            gate().await;
        }
        let settled = self.settled_host_tab(&tab.host).await;
        if !matches!(settled, Ok(true)) {
            drop(spawning.take());
        }
        let refusal = match settled {
            Ok(true) => None,
            Ok(false) => {
                // The screen is final only once the host's exit record, sent
                // after the child's drained output, has been processed.
                let detail = if tab
                    .host
                    .holds_final_state(super::super::handlers::HOST_EXIT_RECORD_WAIT)
                    .await
                {
                    let words = tab.host.screen_tail(MAX_LAST_WORDS);
                    if words.trim().is_empty() {
                        " and printed nothing".to_string()
                    } else {
                        format!(": {}", words.trim())
                    }
                } else {
                    ", and Farhelm couldn't read its output in time".to_string()
                };
                Some(format!("The shell ({shell}) exited immediately{detail}"))
            }
            Err((cause, error)) => {
                warn!(session = ?session_id, tab = %tab_id, socket = %tab.host.socket().display(),
                    error = %format_args!("{error:#}"), "checking the new terminal tab failed");
                Some(format!(
                    "Farhelm couldn't confirm the shell is running because {cause}."
                ))
            }
        };
        // The seam stands in for any failure after the shell started and
        // before the tab is published, which no other input reaches.
        let refusal = refusal.or_else(|| match self.seams.faults.tab_open_fault() {
            Some(fault) => fault(TabOpenStage::BeforePublishing)
                .err()
                .map(|error| format!("{error:#}")),
            None => None,
        });
        if let Some(because) = refusal {
            drop(spawning.take());
            return Err(self
                .discard_failed_host_tab(session_id, &tab, &record, because)
                .await);
        }

        // Published under the session map, as a create publishes its host:
        // an orderly stop gathers every host runtime there under the same
        // lock, and one published after it began would be closed by
        // nothing, so it is stopped and a placeholder takes its place,
        // whose record the next supervisor adopts the host by.
        {
            let _sessions = self.sessions.lock().await;
            let published = match self.publishable(Some(tab.host.clone())) {
                Some(host) => HostTab {
                    host,
                    ..tab.clone()
                },
                None => tab.clone(),
            };
            entry
                .session
                .host_tabs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(published);
        }
        drop(spawning);
        info!(
            session = %session_id, tab = %tab_id, socket = %tab.host.socket().display(),
            scoped, cols = size.cols, rows = size.rows,
            "terminal tab opened in a terminal host"
        );
        Ok(tab.tab_info())
    }

    /// The size of the agent's terminal, for a new tab to start at: its
    /// host's emulator's. `None` when it cannot be read, which costs only a
    /// resize at the tab's first attach.
    fn agent_terminal_size(agent: &HostTerminal) -> Option<Size> {
        match agent.liveness() {
            Liveness::Running { .. } | Liveness::Exited { .. } => Some(agent.size()),
            Liveness::Gone | Liveness::Unavailable { .. } => None,
        }
    }

    /// Start a tab host running `argv` in `cwd` at `size`, tagged `tag`, and
    /// adopt it as freshly spawned, reporting to the liveness notifier: the
    /// tab counterpart of `Supervisor::spawn_agent_in_host`'s start, in the
    /// same order and for the same reasons (that function's docs and
    /// `host_launch`'s "The launch record"). The socket name is drawn first;
    /// `host_scan` is taken shared just before the first stage starts; the
    /// launch record derived from `record` names the socket and the first stage,
    /// pinned to its start identity, before that first stage is given its
    /// spec, and a start whose first stage cannot be pinned or whose record
    /// cannot be written is ended there, with nothing started.
    ///
    /// The child's environment is an agent host child's
    /// (`host_child_env`), with `env` (the tab's markers, credential and the
    /// launch environment) as its launch environment. `shell` is the login
    /// shell the helper runs, for `SHELL`.
    ///
    /// On failure the guard is released and what the start may have left is
    /// returned, for [`Self::unwind_unstarted_tab`]. The open's fault seam
    /// can fail it after the host reported ready and before its runtime
    /// adopts it (`TabOpenStage::BeforeAdoption`), a failure whose host may
    /// remain; the create's interrupt seam (`HostStartInterrupt`) can stop
    /// it as a crash would, with the record written and the first stage
    /// given its spec.
    #[allow(clippy::too_many_arguments)]
    async fn start_tab_host(
        &self,
        record: &Path,
        argv: Vec<String>,
        env: &[(String, String)],
        cwd: &str,
        size: Size,
        tag: &HostTag,
        shell: &str,
    ) -> Result<StartedTab, TabStartFailure> {
        let shell_variable = self.host_shell_variable(shell).await;
        // The managed value reaches the child's environment only, never the
        // host's command line or environment.
        let mut child_env = host_child_env(
            std::env::vars_os(),
            self.seams.session_start_path.as_deref(),
            env,
            &shell_variable,
            cwd,
        );
        let nothing = |error: anyhow::Error| TabStartFailure::Unwind {
            record: None,
            socket: None,
            error,
            left: HostLeft::Nothing,
        };
        // Both readers already keep private values out of their errors.
        // Wrapping them would hide the reason the file couldn't be used.
        crate::github_token::inject(
            &mut child_env,
            &crate::github_token::host_file(&self.state_dir),
        )
        .map_err(nothing)?;
        // Tabs inherit the recipe values without composing an agent command.
        crate::recipe_credentials::RecipeCredentials::read(&crate::recipe_credentials::host_file(
            &self.state_dir,
        ))
        .await
        .map_err(nothing)?
        .inject(&mut child_env);
        let child = ChildSpec {
            argv: argv.into_iter().map(OsString::from).collect(),
            cwd: PathBuf::from(cwd),
            env: child_env,
            size: Size {
                cols: size.cols.clamp(1, 10_000),
                rows: size.rows.clamp(1, 10_000),
            },
            journal_cap: DEFAULT_JOURNAL_CAP,
            initial_snapshot: None,
        };
        let name = crate::hosts::free_host_name(&self.state_dir).map_err(|e| nothing(e.into()))?;
        let socket = name.socket_in(&crate::hosts::hosts_dir(&self.state_dir));
        let before_record = |error| TabStartFailure::Unwind {
            record: None,
            socket: Some(socket.clone()),
            error,
            left: HostLeft::Nothing,
        };
        let spawning = self.host_scan.clone().read_owned().await;
        let starting =
            crate::hosts::start_host(&self.host_program(), &self.state_dir, name, child, tag)
                .map_err(|e| before_record(e.into()))?;
        let Some(starter) = starting.starter() else {
            return Err(before_record(anyhow::anyhow!(
                "Farhelm couldn't verify the process starting the terminal."
            )));
        };
        let recorded = super::host_launch::LaunchHostRecord {
            socket: starting.name().clone(),
            starter,
        };
        let record = crate::launch::publish_host_record(
            record,
            self.boot_tag(),
            recorded.encode().as_bytes(),
        )
        .await
        .map_err(|e| {
            let problem = record_problem(e.kind());
            before_record(anyhow::Error::new(e).context(problem))
        })?;
        #[cfg(any(test, feature = "test-seams"))]
        {
            if let Some(interrupt) = self.seams.faults.host_start_interrupt()
                && let Err(error) = interrupt()
            {
                if let Err(delivery) = starting.deliver_and_abandon_for_test().await {
                    warn!(session = %tag.session_id, error = %delivery,
                        "the interrupted tab start's spec was not delivered");
                }
                return Err(TabStartFailure::Interrupted(
                    error.context(super::SimulatedCrash),
                ));
            }
        }
        let spawned = match starting.finish().await {
            Ok(spawned) => spawned,
            Err(error) => {
                let left = match &error {
                    SpawnError::MayRemain { socket, .. } => HostLeft::MayRemain {
                        socket: socket.clone(),
                    },
                    SpawnError::StateDir(_)
                    | SpawnError::HostsDir(_)
                    | SpawnError::Tag(_)
                    | SpawnError::Name(_)
                    | SpawnError::Start { .. }
                    | SpawnError::Refused { .. }
                    | SpawnError::Abandoned { .. } => HostLeft::Nothing,
                };
                return Err(TabStartFailure::Unwind {
                    record: Some(record),
                    socket: Some(socket),
                    error: anyhow::Error::new(error),
                    left,
                });
            }
        };
        if let Some(fault) = self.seams.faults.tab_open_fault()
            && let Err(error) = fault(TabOpenStage::BeforeAdoption)
        {
            return Err(TabStartFailure::Unwind {
                record: Some(record),
                socket: Some(socket),
                error,
                left: HostLeft::MayRemain {
                    socket: spawned.socket,
                },
            });
        }
        let mut options = HostTerminalOptions {
            notifier: Some(self.host_liveness.clone()),
            ..Default::default()
        };
        if let Some(adjust) = self.seams.faults.host_terminal_options() {
            adjust(&mut options);
        }
        match HostTerminal::adopt(&spawned.socket, Adoption::Fresh, options).await {
            Ok(host) => Ok(StartedTab {
                host,
                spawning,
                record,
            }),
            Err(error) => {
                let left = match &error {
                    AdoptError::Gone(_) => HostLeft::Nothing,
                    AdoptError::Unavailable { .. } => HostLeft::MayRemain {
                        socket: spawned.socket.clone(),
                    },
                };
                Err(TabStartFailure::Unwind {
                    record: Some(record),
                    socket: Some(socket),
                    error: anyhow::Error::new(error),
                    left,
                })
            }
        }
    }

    /// Watch a new tab host's child until it is either seen dead or has
    /// survived [`TAB_LAUNCH_SETTLE`]: `Ok(true)` alive, `Ok(false)` dead.
    ///
    /// Reads the runtime's probe, which says dead as soon as the pinned
    /// child is no longer running (before the host's exit record arrives),
    /// so the settle ends on the death itself. A host that ended or cannot
    /// be read refuses the open. Return both a cause safe for the dialog
    /// and the underlying error for the supervisor log.
    async fn settled_host_tab(
        &self,
        host: &HostTerminal,
    ) -> Result<bool, (&'static str, anyhow::Error)> {
        let deadline = tokio::time::Instant::now() + TAB_LAUNCH_SETTLE;
        loop {
            // The runtime can change while we log the failure. Derive the
            // plain cause and the diagnostic from the same observation.
            let status = host.status();
            match status.probe() {
                Ok(TerminalProbe::Dead) => return Ok(false),
                Ok(TerminalProbe::Running(_)) => {}
                Ok(TerminalProbe::Gone) => {
                    return Err((
                        "the terminal ended",
                        anyhow::anyhow!("terminal gone during settle"),
                    ));
                }
                Err(error) => {
                    let cause = match &status.liveness {
                        Liveness::Unavailable { reason, .. } => reason.tab_problem(),
                        _ => "the process couldn't be verified",
                    };
                    return Err((cause, error));
                }
            }
            if tokio::time::Instant::now() >= deadline {
                return Ok(true);
            }
            tokio::time::sleep(TAB_LAUNCH_SETTLE_STEP).await;
        }
    }

    /// Undo a tab host start that failed before its runtime existed, and
    /// turn `error` into the open's refusal: end whatever the start may have
    /// left at its socket (only a host tagged as this session's is shut
    /// down, `Supervisor::end_launch_host`), then reap what the tab's shell
    /// may have started, in the tab's scope (`scope`, the selection the
    /// open made) and by the tab's marker, whatever the start left: even a
    /// start that left no host may have run its child for a moment
    /// (`HostLeft::Nothing`), and ending a host only hangs its child up,
    /// which a shell's background job can ignore. The sweep has no root:
    /// with no runtime there is no child pinned to its start identity, and a
    /// root is never taken from an unverified pid. The launch record goes
    /// once nothing can run at its socket; a host that cannot be confirmed
    /// ended keeps its record, which Delete finds it by. Whatever could not
    /// be confirmed cleaned up is in the refusal.
    async fn unwind_unstarted_tab(
        &self,
        session_id: &str,
        tab_id: &str,
        scoped: bool,
        record: Option<&Path>,
        left: HostLeft,
        error: anyhow::Error,
    ) -> RequestError {
        let ended = match &left {
            HostLeft::Nothing => Ok(()),
            HostLeft::MayRemain { socket } => self.end_launch_host(None, socket, session_id).await,
        };
        let swept = self
            .reap_tab_processes(session_id, tab_id, scoped, None)
            .await;
        if ended.is_ok()
            && let Some(record) = record
        {
            remove_tab_record(record).await;
        }
        if let Err(why) = &ended {
            warn!(session = ?session_id, tab = %tab_id, error = %why, "couldn't end the new terminal");
        }
        if let Err(why) = &swept {
            warn!(session = ?session_id, tab = %tab_id, error = %format_args!("{why:#}"),
                "couldn't sweep processes after a failed terminal start");
        }
        let mut message = tab_start_problem(&error);
        let kind = if let Some(tail) = cleanup_tail(ended.is_err(), swept.is_err()) {
            message.push_str(tail);
            ErrorKind::Internal
        } else {
            error_kind(&error)
        };
        RequestError::new(kind, message)
    }

    /// Tear down a tab host an open decided not to keep, and turn `because`
    /// into the error that open reports, aggregating what could not be
    /// cleaned up. The tab's process tree is reaped
    /// first (rooted at the child while it runs), then its host is ended,
    /// its record is removed once that end is confirmed, and what outlived
    /// the hangup is swept by the tab's marker and scope. The caller must
    /// not hold `host_scan`.
    pub(super) async fn discard_failed_host_tab(
        &self,
        session_id: &str,
        tab: &HostTab,
        record: &Path,
        because: String,
    ) -> RequestError {
        // Don't log `because`. A shell that died at startup may have
        // printed private text, which belongs only in the caller's reply.
        let tree = self
            .reap_tab_tree(
                session_id,
                &tab.host,
                &tab.tab_id,
                tab.scoped,
                TabReapAnchor::TerminalIfLive,
            )
            .await;
        let ended = self
            .end_launch_host(Some(&tab.host), tab.host.socket(), session_id)
            .await;
        if ended.is_ok() {
            remove_tab_record(record).await;
        }
        // The hangup may leave processes behind. As on Close, sweep by
        // marker and scope too, even if the first pass failed.
        let swept = self
            .reap_tab_processes(session_id, &tab.tab_id, tab.scoped, None)
            .await;
        warn!(session = ?session_id, tab = %tab.tab_id, socket = %tab.host.socket().display(),
            reason = "failed_open", tree_error = ?tree.as_ref().err(), end_error = ?ended.as_ref().err(),
            sweep_error = ?swept.as_ref().err(), "cleanup after a terminal tab failed to open");
        let tail = cleanup_tail(ended.is_err(), tree.is_err() || swept.is_err())
            .unwrap_or(" The tab was removed.");
        let period = if because.ends_with(['.', '!', '?']) {
            ""
        } else {
            "."
        };
        RequestError::new(ErrorKind::Internal, format!("{because}{period}{tail}"))
    }
}

/// Launch errors also serve other callers. Translate them only here, where
/// we know we're explaining New terminal and have already logged the chain.
/// In particular, the spawn's initial uncertainty isn't evidence of a
/// leftover. Only the subsequent cleanup can say that.
fn tab_start_problem(error: &anyhow::Error) -> String {
    if let Some(spawn) = error.downcast_ref::<SpawnError>() {
        const CHECK_LOG: &str = "Check the supervisor log on this session's host.";
        return match spawn {
            SpawnError::StateDir(_) => "Farhelm couldn't locate its state folder.".into(),
            SpawnError::HostsDir(dir) => dir.unsafe_folder().unwrap_or_else(|| {
                "Farhelm couldn't open the folder it uses to connect to terminals.".into()
            }),
            SpawnError::Tag(_) => "Farhelm couldn't identify the new terminal.".into(),
            SpawnError::Name(_) => {
                "Farhelm couldn't prepare a connection to the new terminal on this host.".into()
            }
            SpawnError::Start { source, .. } => {
                // Recover the OS explanation without displaying a custom error or the executable's path.
                let reason = source.raw_os_error().map_or_else(
                    || source.kind().to_string(),
                    |code| std::io::Error::from_raw_os_error(code).to_string(),
                );
                format!("Farhelm couldn't start the terminal program: {reason}.")
            }
            SpawnError::Refused { status, .. } => {
                format!("The terminal stopped during startup (exit code {status}). {CHECK_LOG}")
            }
            SpawnError::Abandoned { .. } => {
                format!("The terminal didn't finish starting. {CHECK_LOG}")
            }
            SpawnError::MayRemain { .. } => {
                format!("Farhelm couldn't confirm that the terminal started. {CHECK_LOG}")
            }
        };
    }
    if let Some(adoption) = error.downcast_ref::<AdoptError>() {
        return match adoption {
            AdoptError::Gone(_) => "The terminal ended before Farhelm could connect.".into(),
            AdoptError::Unavailable { reason, .. } => format!(
                "Farhelm couldn't connect to the new terminal because {}.",
                reason.tab_problem()
            ),
        };
    }
    // The outer message is safe to show, including credential readers'
    // own diagnostics. Following the chain could reveal a record path.
    error.to_string()
}

/// A failed sweep doesn't imply the terminal itself survived. Mention
/// Delete only when we kept the record it needs to find the terminal.
fn cleanup_tail(terminal: bool, processes: bool) -> Option<&'static str> {
    match (terminal, processes) {
        (false, false) => None,
        (false, true) => Some(" Some processes from the new terminal may still be running."),
        (true, false) => {
            Some(" The new terminal may still be running. Deleting the session may end it.")
        }
        (true, true) => Some(
            " The new terminal and its processes may still be running. Deleting the session may end them.",
        ),
    }
}

/// The longest refusal detail quoted from a dead tab's screen (its last
/// words): far below a replay's cap, since it ends up inside a protocol
/// error message.
const MAX_LAST_WORDS: usize = 4 * 1024;

/// Remove a tab host's launch record, once its host is confirmed ended (or
/// never started). Best effort: a record left behind names a socket nothing
/// serves, which Delete settles as gone, so a failure is only logged.
async fn remove_tab_record(record: &Path) {
    match tokio::fs::remove_file(record).await {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => warn!(record = %record.display(), %error,
            "could not remove an ended terminal tab host's launch record"),
    }
}

// ---- Closing ---------------------------------------------------------------------

/// Stop has already ended the main program, even if its exit hasn't
/// reached the listing yet. The ticker can act only on evidence of an
/// exit or a previous attempt to end the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CloseSource {
    User,
    Stop,
    Ticker,
}

/// Which Delete the app can offer for a tab with no adopted process.
/// A failed run still needs a guard even while the agent may be alive.
#[derive(Clone, Copy)]
enum MainProgram {
    Running,
    FailedRun,
    Ended,
}

/// A tab that hasn't reconnected since a restart can need the same
/// next step as one that lost its connection while we were running.
/// Neither path should suggest deleting a session to fix a version
/// mismatch or a failure that may pass.
fn recovery_advice(reason: &Unavailability) -> Option<&'static str> {
    if reason.is_from_newer_version() {
        Some(" Use a newer version of Farhelm.")
    } else if reason.may_pass() {
        Some(" Farhelm will keep trying to reconnect. Wait a moment, then close the tab again.")
    } else {
        None
    }
}

/// The record check handles damaged records first (R-M9NRD). For a
/// runtime with no adopted process, prefer upgrading or waiting over
/// losing a session (R-06A3M). Only then ask whether a later peer could
/// help Delete (R-9BG71, R-JTD92, R-FECXS, R-1P2ZG, R-EEMBV).
fn unreadable_tab_way_out(
    reason: &Unavailability,
    peer_known: bool,
    main: MainProgram,
    launch: &farhelm_proto::SessionLaunch,
) -> &'static str {
    if let Some(advice) = recovery_advice(reason) {
        return advice;
    }
    if !peer_known
        || matches!(
            reason,
            Unavailability::Unidentified(_)
                | Unavailability::UnreadableTabRecord(_)
                | Unavailability::Replaced
        )
    {
        return "";
    }
    match main {
        MainProgram::Running if launch.is_shell() => {
            " You can try deleting the session. This also ends the main shell."
        }
        MainProgram::Running => " You can try deleting the session. This also ends the agent.",
        MainProgram::Ended => " Deleting the session may end this terminal.",
        MainProgram::FailedRun => {
            " Deleting the session may end this terminal. It also stops the agent if it's still running."
        }
    }
}

/// A manager refusal can sit below both a scope failure and a Podman
/// report. Preserve the retryable conflict through those wrappers.
fn tab_cleanup_kind(error: &anyhow::Error) -> ErrorKind {
    if error
        .chain()
        .any(|cause| cause.is::<crate::scope::NoManager>())
    {
        ErrorKind::Conflict
    } else {
        ErrorKind::Internal
    }
}

impl Supervisor {
    /// Close exactly the tab resolved under the caller's lifecycle
    /// claim. The user and Stop can close a frozen tab through its
    /// adopted process or a fresh check of its launch record. Neither
    /// can take over another terminal (R-KW9AD, R-W9XEF).
    ///
    /// Recheck the ticker's evidence under the claim, since the tab
    /// could have been adopted again since the ticker picked it (R-7FHN1).
    pub(super) async fn close_host_tab_under_claim(
        self: &Arc<Self>,
        _lifecycle: &KeyedGuard,
        entry: &Arc<SessionEntry>,
        tab_id: &str,
        host: HostTerminal,
        source: CloseSource,
    ) -> Result<(), RequestError> {
        let only_if_dead = source == CloseSource::Ticker;
        let not_found = |why: &str| RequestError::new(ErrorKind::NotFound, why.to_string());
        let Some(tab) =
            find_host_tab(&entry.session.host_tabs, tab_id).filter(|tab| tab.host == host)
        else {
            return Err(not_found("the terminal tab was closed meanwhile"));
        };
        match &entry.terminal {
            Some(agent) if *agent == tab.host => {
                return Err(not_found("This is the session's main terminal."));
            }
            Some(_) | None => {}
        }
        if let Liveness::Unavailable { reason, peer } = tab.host.liveness()
            && !tab.end_failed
            && !only_if_dead
            && !tab.host.is_startup_placeholder()
            && tab.host.adopted_process().is_none()
        {
            warn!(session = %entry.info.id, tab = %tab_id, %reason, "cannot close an unreadable terminal");
            let info = crate::service::status::entry_info(entry);
            let main = if source == CloseSource::Stop || info.agent_known_ended() {
                MainProgram::Ended
            } else if info.failed_run_guard().is_some() {
                MainProgram::FailedRun
            } else {
                MainProgram::Running
            };
            let next = unreadable_tab_way_out(&reason, peer.is_some(), main, &info.launch);
            return Err(RequestError::new(
                ErrorKind::Conflict,
                format!(
                    "This terminal can't be read ({}), so Farhelm left it alone.{next}",
                    reason.tab_problem()
                ),
            ));
        }
        let closed = self.close_host_tab(entry, tab, only_if_dead).await;
        if closed.is_ok() {
            self.hint_sessions_changed();
        }
        closed
    }

    /// A connection takes the host away from its runtime. Check before
    /// fencing even the recorded starter, including the tabs a Restart
    /// has temporarily taken off the map (R-K6QFQ). Compare by basename,
    /// since the state directory can be spelled relative or absolute.
    async fn tab_socket_in_use(&self, entry: &SessionEntry, tab: &HostTab, socket: &Path) -> bool {
        let collides = |host: &HostTerminal| host.socket().file_name() == socket.file_name();
        let in_tabs = |cell: &HostTabs| {
            cell.lock()
                .unwrap_or_else(|e| e.into_inner())
                .iter()
                .any(|other| other.host != tab.host && collides(&other.host))
        };
        let sessions = self.sessions.lock().await;
        std::iter::once(entry)
            .chain(sessions.values().map(Arc::as_ref))
            .any(|other| {
                other.terminal.as_ref().is_some_and(collides) || in_tabs(&other.session.host_tabs)
            })
            || self
                .restarting_tabs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .values()
                .any(in_tabs)
    }

    /// A placeholder owns no connection. Re-read its record even if
    /// startup couldn't read it, and keep any checked connection from the
    /// tag check through the child pin and shutdown (R-W9XEF).
    async fn settle_tab_for_close(
        &self,
        entry: &SessionEntry,
        tab: &mut HostTab,
        only_if_dead: bool,
    ) -> Result<(RecordedHost, Option<(u32, u64)>), RequestError> {
        let id = entry.info.id.as_str();
        let retrying = tab.end_failed || only_if_dead || tab.shell_reaped;
        let refused = |why: &str| {
            let retry = if retrying {
                " Farhelm will keep trying."
            } else {
                ""
            };
            RequestError::new(ErrorKind::Conflict, format!("This terminal{why}.{retry}"))
        };
        if !self.owns_state_dir() {
            return Err(refused(
                " can't be closed because the supervisor doesn't have exclusive access to Farhelm's state folder",
            ));
        }
        let path = crate::launch::tab_host_record_path(&self.state_dir, id, &tab.tab_id);
        let path = crate::launch::lookup_host_record(&path, self.boot_tag())
            .await
            .map_err(|error| {
                warn!(session = %id, tab = %tab.tab_id, %error, "could not locate tab record");
                if error.kind() == std::io::ErrorKind::IsADirectory {
                    return RequestError::new(
                        ErrorKind::Conflict,
                        format!("Farhelm can't tell which terminal process belongs to this tab because {error}. Move the folder aside on this machine and restore the original record before trying to close the tab again."),
                    );
                }
                if error.kind() != std::io::ErrorKind::InvalidData {
                    return refused(&format!("'s saved record couldn't be located ({error})"));
                }
                // The lookup names the non-regular entry or reports multiple
                // matches. The base path may not exist, and neither case
                // proves a reboot can clear the obstruction (R-CKFZJ).
                RequestError::new(
                    ErrorKind::Conflict,
                    format!(
                        "Farhelm can't tell which terminal process belongs to this tab or whether it's still running \
                         ({error}). If a newer Farhelm wrote the record, update Farhelm on this machine. {}",
                        crate::service::session_hosts::DELETE_RECOVERY
                    ),
                )
            })?;
        let record = read_launch_record(&path)
            .await
            .map_err(|error| {
                warn!(session = %id, tab = %tab.tab_id, path = %path.display(), error = %format!("{error:#}"), "unreadable tab record");
                RequestError::new(
                    ErrorKind::Conflict,
                    format!(
                        "Farhelm can't tell which terminal process belongs to this tab. {}",
                        crate::service::session_hosts::damaged_record_message(&path, true)
                    ),
                )
            })?
            .ok_or_else(|| refused("'s saved record is missing"))?;
        // A fresh refusal about a foreign socket or damaged record
        // outweighs any earlier connection problem. Only a failed
        // verification can still benefit from the reconnect in progress.
        let unverified = |why: &str| {
            let mut error = refused(why);
            if !retrying
                && let Liveness::Unavailable { reason, .. } = tab.host.liveness()
                && let Some(advice) = recovery_advice(&reason)
            {
                error.message.push_str(advice);
            }
            error
        };
        let check_failed = |error: anyhow::Error| {
            warn!(session = %id, tab = %tab.tab_id, error = %format!("{error:#}"), "failed to verify the recorded terminal");
            if error.is::<crate::service::session_hosts::OtherTerminal>() {
                refused("'s saved record points to another terminal")
            } else if !retrying
                && let Some(advice) = error
                    .downcast_ref::<Unavailability>()
                    .and_then(recovery_advice)
            {
                // This probe reached a newer host. Waiting for the cached
                // connection problem to clear won't make it readable.
                let mut error = refused(" couldn't be verified from its saved record");
                error.message.push_str(advice);
                error
            } else {
                unverified(" couldn't be verified from its saved record")
            }
        };
        let state = std::path::absolute(&self.state_dir).map_err(|e| check_failed(e.into()))?;
        crate::hosts::existing_hosts_dir(&state).map_err(|error| {
            warn!(session = %id, tab = %tab.tab_id, %error, "couldn't verify the terminal directory");
            refused(" can't be closed until Farhelm can verify that its terminals folder is private (0700)")
        })?;
        let socket = self.recorded_socket(&record).map_err(check_failed)?;
        // A damaged record left its own path in the handle. Only then
        // can a repaired record supply a socket we didn't have at startup.
        if !matches!(
            tab.host.liveness(),
            Liveness::Unavailable {
                reason: Unavailability::UnreadableTabRecord(_),
                ..
            }
        ) && socket != tab.host.socket()
        {
            return Err(refused(
                "'s saved record now points to a different terminal address",
            ));
        }
        if self.tab_socket_in_use(entry, tab, &socket).await {
            return Err(refused(
                "'s saved record points to another terminal already in use",
            ));
        }
        let mut host = self
            .settle_recorded_host(RecordFor::Tab(id, &tab.tab_id), &path, &record, &socket)
            .await
            .map_err(check_failed)?;
        let mut root = None;
        if let RecordedHost::Ours { tag, .. } = &host {
            let HostRole::Tab { scoped, number, .. } = tag.role else {
                unreachable!("the checked tag names this tab")
            };
            // Remember even a first close's tag before pinning. A later
            // attempt may find the host silent or already gone.
            let listing_changed =
                (tab.created_ns != tag.created_ns || tab.number != number) && !tab.finished();
            tab.scoped = scoped;
            tab.number = number;
            tab.created_ns = tag.created_ns;
            {
                let mut tabs = entry
                    .session
                    .host_tabs
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if let Some(current) = tabs.iter_mut().find(|current| current.host == tab.host) {
                    current.scoped = scoped;
                    current.number = number;
                    current.created_ns = tag.created_ns;
                }
            }
            // Reading the tag can reorder or rename tabs even when
            // we refuse the close below (R-MQYER).
            if listing_changed {
                self.hint_sessions_changed();
            }
        }
        // Re-adoption can report Gone on a missing socket alone. When
        // the record proves otherwise, restore the tab to the strip so
        // the user can authorize a close (R-7FHN1). Retrying a missing
        // socket would immediately hide it again. An answering host can
        // instead be adopted once we release the checked connection.
        if (only_if_dead || tab.shell_reaped) && !tab.end_failed {
            let live = match &host {
                RecordedHost::Ours {
                    info, connection, ..
                } if info.child_exit.is_none() => Some((Unavailability::Busy, connection.peer())),
                // Silence cannot undo a verified exit or authorize
                // ending whatever now serves the socket. Leave the
                // handle in place for the next check (R-7FHN1).
                RecordedHost::Unreadable { .. } if tab.shell_reaped => {
                    return Err(refused(
                        " couldn't be read again to confirm its shell exited",
                    ));
                }
                RecordedHost::Unreadable { peer, why, .. } => {
                    Some((Unavailability::Unidentified(why.clone()), Some(*peer)))
                }
                RecordedHost::Gone { .. } | RecordedHost::Ours { .. } => None,
            };
            if let Some((reason, peer)) = live {
                let mut tabs = entry
                    .session
                    .host_tabs
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if let Some(current) = tabs.iter_mut().find(|current| current.host == tab.host) {
                    // A repaired record can be the first source of a
                    // socket. Carry that path into the relisted handle.
                    current.host = if socket == tab.host.socket() {
                        tab.host.unavailable_again(reason, peer)
                    } else {
                        HostTerminal::unavailable(&socket, reason, peer)
                    };
                    current.shell_reaped = false;
                    current.retry_at = None;
                    current.failed_ends = 0;
                    let retry = current.host.liveness().may_readopt();
                    drop(tabs);
                    self.hint_sessions_changed();
                    // No runtime exists to announce a passing failure.
                    // The worker may have parked while the reap owned
                    // the tab (R-WQRM7).
                    if retry {
                        self.readoption_wake.notify_one();
                    }
                }
                return Err(RequestError::new(
                    ErrorKind::Conflict,
                    "The shell may still be running. Try closing the tab again.".to_string(),
                ));
            }
        }
        if let RecordedHost::Ours {
            connection, info, ..
        } = &mut host
        {
            // A host runs only one shell. Once Info reports its exit,
            // another round trip can only lose that evidence.
            let child = if info.child_exit.is_some() {
                Child::Reaped
            } else {
                pin_child(&mut **connection).await.map_err(|e| {
                    warn!(session = %id, tab = %tab.tab_id, error = %e, "couldn't verify the shell process");
                    unverified(" was left alone because Farhelm couldn't verify its shell process")
                })?.0
            };
            root = match child {
                Child::Running(root) => Some((root.pid, root.start)),
                Child::Reaped => {
                    let mut tabs = entry
                        .session
                        .host_tabs
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    if let Some(current) = tabs.iter_mut().find(|current| current.host == tab.host)
                    {
                        let listed = !current.finished();
                        current.shell_reaped = true;
                        tab.shell_reaped = true;
                        drop(tabs);
                        if listed {
                            self.hint_sessions_changed();
                        }
                    }
                    None
                }
                Child::Unpinned => {
                    return Err(unverified(
                        " was left alone because Farhelm couldn't verify its shell process",
                    ));
                }
            };
        }
        Ok((host, root))
    }

    /// [`Self::close_host_tab_under_claim`]'s side-effecting half, on the
    /// supervisor-owned task.
    async fn close_host_tab(
        &self,
        entry: &SessionEntry,
        mut tab: HostTab,
        only_if_dead: bool,
    ) -> Result<(), RequestError> {
        let session_id = entry.info.id.as_str();
        if let Some(gate) = self.seams.faults.tab_close_gate() {
            gate().await;
        }
        if only_if_dead && !tab.reap_due() {
            return Err(RequestError::new(
                ErrorKind::NotFound,
                "the terminal tab is no longer confirmed dead; automatic cleanup was skipped",
            ));
        }
        info!(session = %session_id, tab = %tab.tab_id, socket = %tab.host.socket().display(),
            reason = if only_if_dead { "automatic_cleanup" } else { "user_close" },
            "closing terminal tab");
        let placeholder = tab.host.is_startup_placeholder();
        let (recorded, root) = if placeholder && !tab.host_ended {
            match self
                .settle_tab_for_close(entry, &mut tab, only_if_dead)
                .await
            {
                Ok((host, root)) => (Some(host), root),
                Err(error) => {
                    if tab.end_failed {
                        mark_end_failed(&entry.session.host_tabs, &tab.host, false);
                    } else if only_if_dead {
                        defer_exit_check(&entry.session.host_tabs, &tab.host);
                    }
                    return Err(error);
                }
            }
        } else {
            (None, None)
        };

        let tab_id = tab.tab_id.as_str();
        // A placeholder found gone has only the sweep after the end.
        // A retry after that end must not look at the socket again. In
        // either case a kept child can have outlived its host (R-KQHJK).
        let (ended, survivors) = if placeholder
            && (tab.host_ended || matches!(recorded, Some(RecordedHost::Gone { .. })))
        {
            let survivors = self
                .sweep_for_close(
                    TabCloseSweep::AfterEnd,
                    entry,
                    &tab,
                    TabReapAnchor::PinnedChild,
                    None,
                )
                .await;
            if let Some(RecordedHost::Gone { socket }) = recorded {
                self.detach_closed_tab(session_id, tab_id).await;
                self.remove_ended_socket(&socket).await;
            }
            (Ok(()), survivors)
        } else {
            // A retry through a stopped runtime has already swept from
            // its live child. A placeholder, in contrast, was checked
            // again for this very attempt, or still has an earlier pin.
            let anchor = match &recorded {
                Some(RecordedHost::Ours { .. }) => TabReapAnchor::MarkerOnly,
                Some(_) => TabReapAnchor::PinnedChild,
                None if tab.end_failed => TabReapAnchor::MarkerOnly,
                None if !only_if_dead && tab.host.adopted_process().is_some() => {
                    TabReapAnchor::PinnedChild
                }
                None => TabReapAnchor::TerminalIfLive,
            };
            if let Err(error) = self
                .sweep_for_close(TabCloseSweep::BeforeEnd, entry, &tab, anchor, root)
                .await
            {
                // An observed shell exit warrants a fresh check, never
                // permission to end a live replacement (R-W9PAV).
                if !tab.end_failed && tab.shell_reaped {
                    defer_exit_check(&entry.session.host_tabs, &tab.host);
                } else if tab.end_failed || only_if_dead {
                    mark_end_failed(&entry.session.host_tabs, &tab.host, false);
                }
                warn!(session = %session_id, tab = %tab_id, error = %format!("{error:#}"), "tab sweep before shutdown failed");
                let kind = tab_cleanup_kind(&error);
                // A live tab stays unmarked however many times this
                // step fails. Only a previous end attempt or evidence
                // of exit puts it on the ticker's list (R-W9PAV).
                return Err(RequestError::new(
                    kind,
                    cleanup_failure(
                        &error,
                        CleanupAction::Tab {
                            stage: "Farhelm couldn't clean up the shell's processes.",
                            retry: tab.end_failed || tab.finished() || only_if_dead,
                        },
                    ),
                ));
            }

            // Detach before the grid stream sees the host end, so the
            // viewer learns the tab was closed. Hanging up the pty can
            // leave survivors even if the end itself failed.
            self.detach_closed_tab(session_id, tab_id).await;
            let ended = self.end_tab_host(&tab, recorded).await;
            let survivors = self
                .sweep_for_close(
                    TabCloseSweep::AfterEnd,
                    entry,
                    &tab,
                    TabReapAnchor::MarkerOnly,
                    None,
                )
                .await;
            (ended, survivors)
        };
        match (ended, survivors) {
            (Ok(()), Ok(_)) => {
                let base = crate::launch::tab_host_record_path(&self.state_dir, session_id, tab_id);
                match crate::launch::lookup_host_record(&base, self.boot_tag()).await {
                    Ok(path) => remove_tab_record(&path).await,
                    Err(error) => {
                        warn!(session = %session_id, tab = %tab_id, %error, "could not locate the closed tab's record")
                    }
                }
                forget_host_tab(&entry.session.host_tabs, &tab.host);
                info!(session = %session_id, tab = %tab_id, "terminal tab closed");
                Ok(())
            }
            // A placeholder or an aborted runtime won't announce the
            // end. Hint when this mark hides a listed tab (R-MQYER).
            // The retry lives only in memory. A restart may find the
            // tab again, but won't resume this close (R-BV9CM).
            (Ok(()), Err(survivors)) => {
                if mark_end_failed(&entry.session.host_tabs, &tab.host, true) {
                    self.hint_sessions_changed();
                }
                warn!(session = %session_id, tab = %tab_id, error = %format!("{survivors:#}"), "tab sweep after shutdown failed");
                Err(RequestError::new(
                    ErrorKind::Internal,
                    cleanup_failure(
                        &survivors,
                        CleanupAction::Tab {
                            stage: "The terminal ended, but Farhelm couldn't confirm that all the shell's processes ended.",
                            retry: true,
                        },
                    ),
                ))
            }
            (Err(why), survivors) => {
                // No runtime can be counted on to report this end.
                mark_end_failed(&entry.session.host_tabs, &tab.host, false);
                // A successful first sweep can't speak for processes
                // left after the hangup. Report both failures.
                warn!(session = %session_id, tab = %tab_id, %why, "tab shutdown failed");
                let cause = if !placeholder && tab.host.adopted_process().is_none() {
                    "Farhelm couldn't confirm that the terminal ended because its process is unknown."
                } else {
                    "Farhelm couldn't confirm that the terminal ended."
                };
                let message = match survivors {
                    Ok(_) => format!("{cause} Farhelm will keep trying."),
                    Err(survivors) => {
                        warn!(session = %session_id, tab = %tab_id, error = %format!("{survivors:#}"), "tab sweep after failed shutdown failed");
                        cleanup_failure(
                            &survivors,
                            CleanupAction::Tab {
                                stage: &format!(
                                    "{cause} It also couldn't confirm that all the shell's processes ended."
                                ),
                                retry: true,
                            },
                        )
                    }
                };
                Err(RequestError::new(ErrorKind::Internal, message))
            }
        }
    }

    /// Run both kinds of host through the same close sweeps, including
    /// the fault seams and notices. A child pinned on the checked
    /// connection supplies its root directly. Otherwise `anchor` says
    /// what evidence, if any, to take from the handle.
    async fn sweep_for_close(
        &self,
        sweep: TabCloseSweep,
        entry: &SessionEntry,
        tab: &HostTab,
        anchor: TabReapAnchor,
        root: Option<(u32, u64)>,
    ) -> anyhow::Result<Reaped> {
        // Unknown and unscoped both read false. Only a tag tells us
        // which. Without one we require a manager on platforms with
        // scopes for both passes, and still keep the portable sweep:
        // a guessed unit name proves no containment (R-V4D35).
        if tab.host.is_startup_placeholder() && tab.created_ns == u64::MAX {
            match self.seams.scopes.reprobe().await {
                Ok(()) if sweep == TabCloseSweep::BeforeEnd => {
                    // A positive probe stays cached even if the manager
                    // dies. Ask once before the portable sweep can end
                    // the shell, even when no unit exists (R-V4D35).
                    let unit = crate::scope::tab_unit_name(&entry.info.id, &tab.tab_id)
                        .ok_or(crate::scope::NoManager::Unusable)?;
                    self.seams
                        .scopes
                        .confirm_answering(&unit)
                        .await
                        .map_err(|why| anyhow::Error::new(why).context(ManagerQuery))?;
                }
                Ok(()) | Err(crate::scope::NoManager::NoScopes) => {}
                Err(why) => return Err(why.into()),
            }
        }
        if let Some(fault) = self.seams.faults.tab_close_sweep_fault() {
            fault(sweep).map_err(anyhow::Error::msg)?;
        }
        let session_id = entry.info.id.as_str();
        let reaped = if root.is_some() {
            self.reap_tab_processes(session_id, &tab.tab_id, tab.scoped, root)
                .await
        } else {
            self.reap_tab_tree(session_id, &tab.host, &tab.tab_id, tab.scoped, anchor)
                .await
        };
        self.notify_podman_cleanup(entry, Reaped::from_result(&reaped))
            .await;
        reaped
    }

    /// End only the host checked before the sweep. Reconnecting here
    /// would let a replacement at the same socket take its place.
    async fn end_tab_host(
        &self,
        tab: &HostTab,
        recorded: Option<RecordedHost>,
    ) -> Result<(), String> {
        if tab.host_ended {
            return Ok(());
        }
        if let Some(fault) = self.seams.faults.tab_host_end_fault() {
            fault()?;
        }
        match recorded {
            Some(host) => host.end(self).await,
            None => self.end_runtime_host(&tab.host, tab.host.socket()).await,
        }
    }
}

// ---- Adopting again --------------------------------------------------------------

impl Supervisor {
    /// Retry one unavailable tab under its session's lifecycle claim, taken
    /// without waiting. The tab must still hold `old` in the same cell when
    /// the result is installed; an agent Restart may change the entry and
    /// generation while keeping that cell, because the tab belongs to the
    /// session. A successful runtime adoption ends this retry episode.
    pub(super) async fn readopt_tab_one(&self, id: &str, tab_id: &str, old: &HostTerminal) -> bool {
        let Some(_claim) = self.lifecycle_locks.try_claim(id) else {
            debug!(session = %id, tab = %tab_id,
                "a session's lifecycle is busy; retrying its tab host later");
            return false;
        };
        let current = {
            let sessions = self.sessions.lock().await;
            sessions
                .get(id)
                .filter(|_| !self.hosts_stopping())
                .and_then(|entry| {
                    find_host_tab(&entry.session.host_tabs, tab_id)
                        .filter(|tab| tab.host == *old && !tab.awaiting_cleanup())
                        .map(|tab| (Arc::clone(&entry.session.host_tabs), tab))
                })
        };
        let Some((cell, tab)) = current else {
            return false;
        };
        let replacement = self.probe_readopted_tab(id, &tab).await;
        let recovered = replacement.host != *old && !replacement.host.is_placeholder();
        self.install_readopted_tab(id, &cell, old, replacement)
            .await
            && recovered
    }

    /// What is at this tab's one socket now, without touching any other
    /// host. A readable matching tag is adopted as recovered; a failure
    /// leaves a placeholder with its new reason. A gone host leaves a
    /// finished handle for the reap rather than discarding the tab and
    /// leaking its record, any process its old runtime adopted, or the child
    /// it pinned.
    ///
    /// The caller holds the session's lifecycle claim throughout the probe
    /// and install. That socket was drawn for this tab's start, so a scan
    /// restricted to it cannot take over another runtime here or race a
    /// new start at the same socket.
    pub(super) async fn probe_readopted_tab(&self, id: &str, old: &HostTab) -> HostTab {
        let socket = old.host.socket();
        let Some(name) = socket.file_name().map(OsString::from) else {
            return old.clone();
        };
        let options = Self::host_reload_options(&self.seams, &self.host_liveness);
        let scan = ScanOptions {
            deadlines: options.deadlines,
            skip: HashSet::new(),
            only: Some(HashSet::from([name.clone()])),
        };
        let placeholder = |reason, peer| HostTab::placeholder(&old.tab_id, socket, reason, peer);
        let gone = || HostTab {
            host: HostTerminal::gone(socket, Some(&old.host)),
            ..old.clone()
        };
        let replacement = match HostRegistry::scan(&self.state_dir, &scan).await {
            Err(error) => placeholder(Unavailability::NotScanned(error.into()), None),
            Ok(mut registry) => {
                if registry.gone().iter().any(|host| host.name == name) {
                    self.gone_hosts
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(name.clone());
                }
                match registry.by_name(&name) {
                    Some(NamedHost::Live(host)) if names_tab(&host.tag, id, &old.tab_id) => {
                        let host = registry
                            .take(&name)
                            .expect("the matching tab host was scanned");
                        adopt_tab(id, &old.tab_id, socket, host, options)
                            .await
                            .unwrap_or_else(gone)
                    }
                    Some(NamedHost::Live(host)) => placeholder(
                        Unavailability::Unidentified(format!(
                            "the host at its socket is tagged for another terminal ({:?})",
                            host.tag
                        )),
                        host.peer(),
                    ),
                    Some(NamedHost::Unavailable(host)) => {
                        placeholder(unavailability(&host.why), host.peer)
                    }
                    Some(NamedHost::Gone(_)) => gone(),
                    None => match tokio::fs::symlink_metadata(socket).await {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => gone(),
                        Ok(_) | Err(_) => placeholder(
                            Unavailability::NotScanned(crate::hosts::registry::ScanFailure::Other(
                                "the scan did not reach its socket".into(),
                            )),
                            None,
                        ),
                    },
                }
            }
        };
        replacement.after_retry(old)
    }

    /// Install a tab retry only while its exact cell, tab id and old handle
    /// remain current and no orderly stop has begun. A close that already
    /// failed owns the tab through the reap instead. The session map is
    /// held for this check and swap, matching the orderly stop's fence;
    /// host_adoption also prevents a reload from replacing this map.
    /// A runtime made for a result that loses the fence is aborted, leaving
    /// its host running for whoever now owns the tab.
    pub(super) async fn install_readopted_tab(
        &self,
        id: &str,
        cell: &HostTabs,
        old: &HostTerminal,
        replacement: HostTab,
    ) -> bool {
        let installed = {
            let _adoption = self.host_adoption.lock().await;
            let sessions = self.sessions.lock().await;
            let current = sessions.get(id).filter(|entry| {
                !self.hosts_stopping() && Arc::ptr_eq(&entry.session.host_tabs, cell)
            });
            current.is_some_and(|entry| {
                let mut tabs = entry
                    .session
                    .host_tabs
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let Some(tab) = tabs.iter_mut().find(|tab| {
                    tab.tab_id == replacement.tab_id && tab.host == *old && !tab.awaiting_cleanup()
                }) else {
                    return false;
                };
                *tab = replacement.clone();
                true
            })
        };
        if installed {
            self.hint_sessions_changed();
        } else {
            replacement.host.abort();
        }
        installed
    }
}

// ---- After a restart -------------------------------------------------------------

/// What [`adopt_tab_hosts`] works with: `HostDiscovery`'s settings, and the
/// tab runtimes this supervisor already holds.
pub(super) struct TabDiscovery {
    /// Sockets driven outside the set of sessions whose tabs we are loading.
    pub(super) skip: HashSet<OsString>,
    /// Whether this supervisor holds the state directory's lock; without it
    /// nothing is scanned or settled, as for agent hosts.
    pub(super) owns_state_dir: bool,
    /// What each adopted runtime is made with.
    pub(super) options: HostTerminalOptions,
    /// The host tabs this supervisor already holds, by session: `serve`'s
    /// second reload keeps the constructor's, and never contacts their
    /// sockets.
    pub(super) held: HashMap<String, Vec<HostTab>>,
    /// The `host_scan` lock, taken exclusively around the scan, the settling
    /// and the adoptions; `None` before the supervisor exists.
    pub(super) no_spawns: Option<Arc<tokio::sync::RwLock<()>>>,
    /// Sockets found gone earlier, never scanned again.
    pub(super) gone: GoneHosts,
    /// The supervisor's test hooks, for settling an interrupted start's
    /// record (`host_launch::settle_launch_record_with`).
    pub(super) faults: super::FaultHooks,
}

/// One tab record of a session the store holds.
struct TabRecord {
    session_id: String,
    tab_id: String,
    /// What the record says, or why it could not be read.
    read: Result<LaunchHostRecord, String>,
    /// The record's own path, which names the tab when its socket is not
    /// known.
    path: PathBuf,
}

/// A tab record whose socket is known, waiting for the scan's answer.
struct Pending {
    session_id: String,
    tab_id: String,
    record: LaunchHostRecord,
    name: OsString,
    socket: PathBuf,
}

/// The host tabs of every session in `sessions` (session ids the store
/// holds), by session: the ones this supervisor already holds, kept, and
/// for every other tab record of those sessions, what its socket holds
/// (module docs, "After a restart"):
///
/// - a live host whose tag names that session and tab is adopted as
///   recovered;
/// - nothing (the scan found the socket gone, did not reach it, or its file
///   is missing) is a finished tab only once the record is settled, by the
///   rules a retried create uses (`host_launch::settle_launch_record_with`:
///   the first stage waited for and then fenced, the socket looked at again
///   while a forked second stage may still bind it): a start interrupted by
///   its supervisor's end leaves a first stage that has its spec and may
///   still bind the socket and start the shell, possibly during the scan
///   itself, and a host that comes up there is adopted like any other;
/// - anything that may run and cannot be used, a tag naming anything else,
///   a start that cannot be settled, or a record that cannot be read, is a
///   placeholder. Close and Delete settle its record afresh, so a repaired
///   record works at once. Both refuse while it can't be read (R-M9NRD).
///
/// A false second result means the listing was incomplete. Keep held tabs
/// and retry the listing before treating any other tab as absent.
/// Every record whose socket the scan found nothing at is
/// settled, all at once ([`settle_tab`] says what that costs).
pub(super) async fn adopt_tab_hosts(
    state_dir: &Path,
    discovery: TabDiscovery,
    sessions: &HashSet<String>,
) -> (HashMap<String, Vec<HostTab>>, bool) {
    let TabDiscovery {
        skip,
        owns_state_dir,
        options,
        held,
        no_spawns,
        gone,
        faults,
    } = discovery;
    let mut found: HashMap<String, Vec<HostTab>> = HashMap::new();
    let mut held_names = skip;
    let mut held_ids: HashSet<(String, String)> = HashSet::new();
    for (session_id, tabs) in held {
        for tab in tabs {
            if !sessions.contains(&session_id) {
                tab.host.abort();
                continue;
            }
            if let Some(name) = tab.host.socket().file_name() {
                held_names.insert(name.to_os_string());
            }
            held_ids.insert((session_id.clone(), tab.tab_id.clone()));
            found.entry(session_id.clone()).or_default().push(tab);
        }
    }
    let hosts_dir = absolute_hosts_dir(state_dir);
    let mut pending = Vec::new();
    let Some(records) = tab_records(state_dir, sessions).await else {
        return (found, false);
    };
    for TabRecord {
        session_id,
        tab_id,
        read,
        path,
    } in records
    {
        if held_ids.contains(&(session_id.clone(), tab_id.clone())) {
            continue;
        }
        let tab = match read {
            Err(why) => {
                warn!(session = %session_id, tab = %tab_id, %why,
                    "a terminal tab's launch record cannot be read; leaving the tab unknown");
                HostTab::placeholder(
                    &tab_id,
                    &path,
                    Unavailability::UnreadableTabRecord(why),
                    None,
                )
            }
            Ok(record) if !owns_state_dir => HostTab::placeholder(
                &tab_id,
                &record.socket.socket_in(&hosts_dir),
                Unavailability::Unidentified(
                    "this supervisor does not hold its state directory, so it leaves the \
                     terminal hosts there to the one that does"
                        .into(),
                ),
                None,
            ),
            Ok(record) => {
                let name = OsString::from(record.socket.to_string());
                if held_names.contains(&name) {
                    continue;
                }
                let socket = hosts_dir.join(&name);
                pending.push(Pending {
                    session_id,
                    tab_id,
                    record,
                    name,
                    socket,
                });
                continue;
            }
        };
        found.entry(session_id).or_default().push(tab);
    }
    if pending.is_empty() {
        return (found, true);
    }
    let earlier_gone = gone.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let scan = ScanOptions {
        deadlines: options.deadlines,
        skip: held_names.iter().chain(&earlier_gone).cloned().collect(),
        only: Some(pending.iter().map(|record| record.name.clone()).collect()),
    };
    let _no_spawns = match &no_spawns {
        Some(lock) => Some(lock.clone().write_owned().await),
        None => None,
    };
    let mut registry = match HostRegistry::scan(state_dir, &scan).await {
        Ok(registry) => registry,
        Err(error) => {
            warn!(error = %error,
                "could not look for the sessions' terminal tab hosts; leaving those tabs unknown");
            let why = crate::hosts::registry::ScanFailure::from(error);
            for record in pending {
                let tab = HostTab::placeholder(
                    &record.tab_id,
                    &record.socket,
                    Unavailability::NotScanned(why.clone()),
                    None,
                );
                found.entry(record.session_id).or_default().push(tab);
            }
            return (found, true);
        }
    };
    {
        let mut gone = gone.lock().unwrap_or_else(|e| e.into_inner());
        for host in registry.gone() {
            gone.insert(host.name.clone());
        }
    }
    // One task per record from here, all at once: an adoption, or a settle
    // followed by an adoption, each bounded by its own waits, so several
    // interrupted starts cost the slowest one rather than their sum.
    let mut resolving: JoinSet<(Pending, Option<HostTab>)> = JoinSet::new();
    for record in pending {
        match registry.by_name(&record.name) {
            Some(NamedHost::Live(host))
                if names_tab(&host.tag, &record.session_id, &record.tab_id) =>
            {
                let Some(host) = registry.take(&record.name) else {
                    continue;
                };
                let options = options.clone();
                resolving.spawn(async move {
                    let tab = adopt_tab(
                        &record.session_id,
                        &record.tab_id,
                        &record.socket,
                        host,
                        options,
                    )
                    .await;
                    (record, tab)
                });
            }
            Some(NamedHost::Live(host)) => {
                let tab = HostTab::placeholder(
                    &record.tab_id,
                    &record.socket,
                    Unavailability::Unidentified(format!(
                        "the host at its socket is tagged for another terminal ({:?})",
                        host.tag
                    )),
                    host.peer(),
                );
                found.entry(record.session_id).or_default().push(tab);
            }
            Some(NamedHost::Unavailable(host)) => {
                let tab = HostTab::placeholder(
                    &record.tab_id,
                    &record.socket,
                    unavailability(&host.why),
                    host.peer,
                );
                found.entry(record.session_id).or_default().push(tab);
            }
            // Nothing there at the scan (or not looked at): settled, so that
            // a start the scan raced (a first stage that bound the socket
            // during or after it, and may have ended since) is found by its
            // own record rather than read as gone or as unreachable.
            Some(NamedHost::Gone(_)) | None => {
                let options = options.clone();
                let faults = faults.clone();
                resolving.spawn(async move {
                    let tab = settle_tab(&record, options, &faults).await;
                    (record, tab)
                });
            }
        }
    }
    while let Some(joined) = resolving.join_next().await {
        // The tasks are this function's own and never aborted; a panic in
        // one is a bug, surfaced where reload was called.
        let (record, tab) = match joined {
            Ok(resolved) => resolved,
            Err(error) => std::panic::resume_unwind(error.into_panic()),
        };
        match tab {
            Some(tab) => found.entry(record.session_id).or_default().push(tab),
            None => info!(session = %record.session_id, tab = %record.tab_id,
                "a terminal tab's host ended while no supervisor was running"),
        }
    }
    (found, true)
}

/// Startup, re-adoption and Close all require the same exact match.
/// A sibling tab of the same session must survive this close.
pub(in crate::service) fn names_tab(tag: &HostTag, session_id: &str, wanted_tab: &str) -> bool {
    tag.session_id == session_id
        && matches!(&tag.role, HostRole::Tab { tab_id, .. } if tab_id.as_str() == wanted_tab)
}

/// Adopt the live host the scan or a settle found for this tab at `socket`, as
/// recovered: its runtime, a placeholder when it cannot be used, or `None`
/// when it ended first. Identity was checked by [`names_tab`] before this
/// call, so the tab's creation stamp, number and scope come from its tag.
async fn adopt_tab(
    session_id: &str,
    tab_id: &str,
    socket: &Path,
    host: LiveHost,
    options: HostTerminalOptions,
) -> Option<HostTab> {
    let (created_ns, number, scoped) = match &host.tag.role {
        HostRole::Tab { scoped, number, .. } => (host.tag.created_ns, *number, *scoped),
        HostRole::Agent { .. } => (u64::MAX, None, false),
    };
    let host = match HostTerminal::adopt_found(host, Adoption::Recovered, options).await {
        Ok(host) => {
            info!(session = %session_id, tab = %tab_id,
                socket = %socket.display(),
                "found a terminal tab's host again and adopted it");
            host
        }
        Err(AdoptError::Gone(why)) => {
            info!(session = %session_id, tab = %tab_id, %why,
                "a terminal tab's host ended before it could be adopted");
            return None;
        }
        Err(AdoptError::Unavailable { reason, peer }) => {
            warn!(session = %session_id, tab = %tab_id, %reason,
                "could not adopt a terminal tab's host; leaving it as it is");
            HostTerminal::unavailable(socket, reason, peer)
        }
    };
    Some(HostTab {
        tab_id: tab_id.to_string(),
        number,
        created_ns,
        scoped,
        host,
        shell_reaped: false,
        end_failed: false,
        host_ended: false,
        failed_ends: 0,
        retry_at: None,
    })
}

/// What `record`'s socket holds when the scan found nothing there: settled
/// by the rules a retried create uses (`settle_launch_record_with`), then
/// adopted ([`adopt_tab`]) when a host tagged as this tab answers, `None`
/// when nothing is there and nothing can start it, and a placeholder for
/// everything else.
///
/// Cheap in the ordinary case: a first stage long gone is checked once, a
/// missing socket file is gone at once, and a socket file a killed host
/// left costs the client's refusal window (three seconds). The worst case,
/// a first stage that does not finish, costs the settle's waits: five
/// seconds for the first stage, then the verified signal's graces (up to
/// ten), then up to five for a forked second stage. Every record is settled
/// at once, so a reload pays the slowest record's, not their sum.
async fn settle_tab(
    record: &Pending,
    options: HostTerminalOptions,
    faults: &super::FaultHooks,
) -> Option<HostTab> {
    let placeholder = |reason: Unavailability, peer| {
        Some(HostTab::placeholder(
            &record.tab_id,
            &record.socket,
            reason,
            peer,
        ))
    };
    match settle_launch_record_with(&record.record, &record.socket, faults).await {
        Ok(AtRecordedSocket::Gone) => None,
        Ok(AtRecordedSocket::Answered { connection, info }) => match HostTag::decode(&info.tag) {
            Ok(tag) if names_tab(&tag, &record.session_id, &record.tab_id) => {
                let host = LiveHost {
                    name: record.name.clone(),
                    socket: record.socket.clone(),
                    tag,
                    info,
                    connection: *connection,
                };
                adopt_tab(
                    &record.session_id,
                    &record.tab_id,
                    &record.socket,
                    host,
                    options,
                )
                .await
            }
            Ok(tag) => placeholder(
                Unavailability::Unidentified(format!(
                    "the host at its socket is tagged for another terminal ({tag:?})"
                )),
                connection.peer(),
            ),
            Err(unreadable) => {
                placeholder(Unavailability::UnreadableTag(unreadable), connection.peer())
            }
        },
        Ok(AtRecordedSocket::NoAnswer(error)) => {
            let peer = match &error {
                crate::hosts::ConnectError::Busy { peer }
                | crate::hosts::ConnectError::Unavailable { peer, .. } => *peer,
                crate::hosts::ConnectError::Gone(_) => None,
            };
            placeholder(
                Unavailability::Unidentified(format!(
                    "its socket does not answer usefully: {error}"
                )),
                peer,
            )
        }
        Ok(AtRecordedSocket::NoInfo { error, peer }) => {
            placeholder(Unavailability::Request(error), peer)
        }
        Err(why) => {
            warn!(session = %record.session_id, tab = %record.tab_id, %why,
                "an interrupted terminal tab start could not be settled; leaving the tab \
                 unknown");
            placeholder(
                Unavailability::Unidentified(format!(
                    "its interrupted start (process {}) could not be confirmed ended: {why}",
                    record.record.starter.pid
                )),
                None,
            )
        }
    }
}

/// Every tab record in `state_dir`'s launch directory whose session is in
/// `sessions`, read. Return None even on a partial listing. A missed
/// record might hide a shell that Stop needs permission to close.
async fn tab_records(state_dir: &Path, sessions: &HashSet<String>) -> Option<Vec<TabRecord>> {
    let launch_dir = state_dir.join("launch");
    let mut entries = match tokio::fs::read_dir(&launch_dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(error) => {
            warn!(dir = %launch_dir.display(), %error,
                "could not list the launch directory for terminal tab hosts");
            return None;
        }
    };
    let mut records = Vec::new();
    loop {
        let entry = match entries.next_entry().await {
            Ok(Some(entry)) => entry,
            Ok(None) => break,
            Err(error) => {
                warn!(dir = %launch_dir.display(), %error,
                    "listing the launch directory for terminal tab hosts stopped early");
                return None;
            }
        };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Some((session_id, crate::launch::LaunchFileOf::Tab(tab_id))) =
            crate::launch::parse_launch_file_name(&name)
        else {
            continue;
        };
        if !sessions.contains(session_id) {
            continue;
        }
        let path = entry.path();
        let read = match read_launch_record(&path).await {
            Ok(Some(record)) => Ok(record),
            Ok(None) => continue,
            Err(error) => Err(format!("{error:#}")),
        };
        records.push(TabRecord {
            session_id: session_id.to_string(),
            tab_id: tab_id.to_string(),
            read,
            path,
        });
    }
    records.sort_by(|a, b| (&a.session_id, &a.tab_id).cmp(&(&b.session_id, &b.tab_id)));
    Some(records)
}

/// Every host tab runtime in `sessions`' cells, placeholders included: what
/// the orderly stop (`host_handover`) gathers beside the agents' runtimes,
/// to checkpoint the ones still driving their hosts and close them all.
pub(super) fn tab_runtimes<'a>(
    sessions: impl IntoIterator<Item = &'a Arc<SessionEntry>>,
) -> Vec<HostTerminal> {
    let mut all = Vec::new();
    for entry in sessions {
        for tab in host_tabs_of(&entry.session.host_tabs) {
            if !all.contains(&tab.host) {
                all.push(tab.host);
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    //! The tab strip's order and filter over a session's host tabs, and what
    //! the reap picks, with stand-in hosts in the test process
    //! (`hosts::terminal::test_host`) and placeholders. Re-adoption's
    //! schedule, cell fences and record cleanup are pinned against those
    //! stand-ins in `core::tests::host_terminals`; actual host opening,
    //! closing and process cleanup run in
    //! `crates/farhelm/tests/e2e/host_tabs.rs`.

    use super::*;
    use crate::hosts::terminal::test_host::adopt_test_host;

    /// A launch refusal needs a cause or a way to find it. Only the log
    /// can include paths and raw diagnostics. An unfinished start alone
    /// can't tell the user whether cleanup left a terminal running.
    #[farhelm_testtrace::test]
    fn tab_spawn_failures_keep_the_cause_or_point_to_the_log() {
        let cause = std::io::Error::from_raw_os_error(libc::EMFILE);
        let reason = cause.to_string();
        let start = SpawnError::Start {
            program: "private-program".into(),
            source: cause,
        };
        let message = tab_start_problem(&start.into());
        assert!(message.contains(&reason), "{message}");
        assert!(!message.contains("private-program"));

        for error in [
            SpawnError::Refused {
                status: 1,
                message: "private-details".into(),
            },
            SpawnError::Abandoned {
                reason: "private-reason".into(),
            },
            SpawnError::MayRemain {
                reason: "private-reason".into(),
                socket: "private-socket".into(),
            },
        ] {
            let message = tab_start_problem(&error.into());
            assert!(
                message.contains("supervisor log on this session's host"),
                "{message}"
            );
            assert!(!message.contains("private-"), "{message}");
            assert!(!message.contains("may still be running"), "{message}");
        }
    }

    /// Private record paths stay in logs, but a full disk and denied access
    /// call for different repairs when New terminal fails.
    #[farhelm_testtrace::test]
    fn tab_record_failures_keep_the_actionable_cause() {
        use std::io::ErrorKind::{PermissionDenied, StorageFull};
        for (kind, cause) in [(StorageFull, "disk"), (PermissionDenied, "permission")] {
            let error = std::io::Error::new(kind, "private-record-path");
            let refusal =
                tab_start_problem(&anyhow::Error::new(error).context(record_problem(kind)));
            assert!(refusal.contains(cause), "{refusal}");
            assert!(!refusal.contains("private-record-path"));
        }
    }

    /// The recorded scope's probe error is a source, not the outer error.
    /// Preserve the conflict code and retry advice without leaking a tab ID.
    #[farhelm_testtrace::test]
    async fn recorded_tab_cleanup_keeps_the_probe_refusal_private_and_retryable() {
        use crate::scope::{FakeProbe, ScopeManager};
        let scopes = ScopeManager::fake_probing(vec![FakeProbe::TimedOut], Arc::new(|_| {}));
        let error = crate::service::sweep::reap_recorded_scope(
            &scopes,
            "private-tab.scope".into(),
            "test",
            tokio::time::Instant::now() + std::time::Duration::from_secs(1),
        )
        .await
        .unwrap_err()
        .context("closing private-tab");
        assert_eq!(tab_cleanup_kind(&error), ErrorKind::Conflict);
        for retry in [false, true] {
            let message = cleanup_failure(
                &error,
                CleanupAction::Tab {
                    stage: "Cleanup failed.",
                    retry,
                },
            );
            assert!(!message.contains("private-tab"), "{message}");
            assert_eq!(message.contains("keep trying"), retry, "{message}");
            assert_eq!(message.contains("in a minute"), !retry, "{message}");
        }
    }

    /// A placeholder tab `tab_id` stamped `created_ns`.
    fn placeholder(tab_id: &str, created_ns: u64) -> HostTab {
        HostTab {
            created_ns,
            ..HostTab::placeholder(
                tab_id,
                Path::new("/nonexistent/hosts/abcdefgh"),
                Unavailability::Busy,
                None,
            )
        }
    }

    /// A lost connection can recover even after adoption, and a newer
    /// format needs a newer reader. Neither warrants losing the session.
    /// For lasting failures check what Delete could do with a later peer,
    /// even when the main program ended or never identified its run.
    #[farhelm_testtrace::test]
    fn a_refused_close_advises_only_a_delete_that_would_end_the_tab() {
        use crate::hosts::{Unavailable, UnreadableTag};
        use MainProgram::{Ended, FailedRun, Running};
        use farhelm_proto::{LaunchHarness, LaunchSelection, SessionLaunch};
        use farhelm_terminal_emulator::SnapshotError;

        // Advice about the main program that would end must distinguish
        // a shell from an agent.
        let launch = |harness| SessionLaunch::Agent {
            selection: LaunchSelection {
                guarded_reviewer: None,
                harness,
                custom_agent: None,
                model: None,
                effort: None,
                permissions: None,
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: vec!["agent".into()],
            resume: Some(vec![
                "agent".into(),
                "{conversation}".into(),
                "{farhelm_args}".into(),
            ]),
            custom_reporting: None,
        };
        let agent = launch(LaunchHarness::Claude);
        let advice =
            |reason: &Unavailability, peer| unreadable_tab_way_out(reason, peer, Running, &agent);
        for reason in [
            Unavailability::Busy,
            Unavailability::Connect(Unavailable::Closed),
            Unavailability::ChildUnpinned { pid: 2 },
            Unavailability::NotScanned(crate::hosts::registry::ScanFailure::Other(
                "no scan".into(),
            )),
        ] {
            for peer in [true, false] {
                assert_eq!(
                    advice(&reason, peer),
                    " Farhelm will keep trying to reconnect. Wait a moment, then close the tab again.",
                    "{reason:?}"
                );
            }
        }

        for reason in [
            Unavailability::UnreadableTag(UnreadableTag::UnknownVersion(
                crate::hosts::tag::TAG_VERSION + 1,
            )),
            Unavailability::Connect(Unavailable::UnsupportedVersion(
                terminal_host::protocol::PROTOCOL_VERSION + 1,
            )),
            Unavailability::Snapshot(SnapshotError::UnknownVersion(
                farhelm_terminal_emulator::FORMAT_VERSION + 1,
            )),
        ] {
            assert_eq!(advice(&reason, true), " Use a newer version of Farhelm.");
            assert_eq!(advice(&reason, false), " Use a newer version of Farhelm.");
        }
        for reason in [
            Unavailability::UnreadableTag(UnreadableTag::UnknownVersion(0)),
            Unavailability::Connect(Unavailable::UnsupportedVersion(0)),
            Unavailability::Snapshot(SnapshotError::UnknownVersion(0)),
        ] {
            assert!(!reason.is_from_newer_version(), "{reason:?}");
        }

        let lasting = Unavailability::Connect(Unavailable::Malformed("bad reply".into()));
        assert_eq!(advice(&lasting, false), "");
        assert_eq!(
            advice(&lasting, true),
            " You can try deleting the session. This also ends the agent."
        );
        let shell = launch(LaunchHarness::Bash);
        // A missing main terminal calls for the same distinction as a failed close.
        assert!(missing_terminal(&shell).message.contains("Replace"));
        assert!(missing_terminal(&agent).message.contains("Restart"));
        assert_eq!(
            unreadable_tab_way_out(&lasting, true, Running, &shell),
            " You can try deleting the session. This also ends the main shell."
        );
        let bad_tag = Unavailability::UnreadableTag(UnreadableTag::NotFarhelm);
        assert_eq!(advice(&bad_tag, false), "");
        assert_eq!(
            unreadable_tab_way_out(&bad_tag, true, Ended, &agent),
            " Deleting the session may end this terminal."
        );
        // Delete can ask to end whatever is still running. It does
        // not need a Restart to make the session deletable.
        for session in [&agent, &shell] {
            assert_eq!(
                unreadable_tab_way_out(&lasting, true, Ended, session),
                " Deleting the session may end this terminal."
            );
        }
        // An Error row alone doesn't prove the agent exited.
        assert_eq!(
            unreadable_tab_way_out(&lasting, true, FailedRun, &agent),
            " Deleting the session may end this terminal. It also stops the agent if it's still running."
        );
        for reason in [
            Unavailability::Unidentified("tagged for another terminal".into()),
            Unavailability::UnreadableTabRecord("damaged".into()),
            Unavailability::Replaced,
        ] {
            assert_eq!(advice(&reason, true), "", "{reason:?}");
        }
        // Only the explicit close and Delete read the record again. A
        // re-adoption would look for a host at the record path (R-NN9S9).
        assert!(!Unavailability::UnreadableTabRecord("damaged".into()).may_pass());
    }

    /// The tab `tab_id` stamped `created_ns` whose runtime is `host`.
    fn driven(tab_id: &str, created_ns: u64, host: &HostTerminal) -> HostTab {
        HostTab {
            tab_id: tab_id.to_string(),
            number: None,
            created_ns,
            scoped: false,
            host: host.clone(),
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        }
    }

    /// Host tabs list in the order they were opened, whatever order the
    /// session's cell holds them in; an exited tab is left out unless asked
    /// for and is what the reap closes; a tab whose host could not be read
    /// is listed (last when its stamp is unknown) and never reaped; a tab
    /// whose earlier close failed is reaped again, once its retry time has
    /// come, while still listed.
    ///
    /// Why: R-F9MX6 relies on a tab strip in opening order, and host tabs
    /// have no window ids to order them by; their tags' creation stamps are
    /// the order (the cell's own order changes as tabs are adopted after a
    /// restart, all at once). An exited tab must vanish from the strip and be
    /// reaped, a placeholder's host may still
    /// run so hiding or reaping it would lose a running tab, and a tab whose
    /// close could not confirm its host ended would otherwise sit with a
    /// stopped runtime forever. Spec: a cell holding a running stand-in
    /// stamped 30, an exited one stamped 10, placeholders stamped 20, 10
    /// (id "a") and unknown, lists "a", "d", "c", "unknown" without exited
    /// tabs and "a", "b", "d", "c", "unknown" with them; the reap picks only
    /// the exited "b"; a lookup finds a tab by id and nothing for an unknown
    /// id; once "c" is marked as a failed close, the reap still picks only
    /// "b" until "c"'s retry time, and then "b" and "c", while the strip
    /// still lists "c"; once a further failed close of "c" confirmed its host
    /// ended (only the sweep after it failed), the strip hides "c" though its
    /// runtime reads the host running, lookup and the full listing still
    /// find it, the reap waits for its next retry time, and a later failed
    /// close that confirmed nothing keeps it hidden (R-9BG71: an ended tab
    /// must not hold Stop's open-tab guard).
    #[farhelm_testtrace::test]
    async fn host_tabs_list_in_creation_order_and_the_reap_picks_finished_ones() {
        let (running, _running_host) = adopt_test_host(None).await;
        let (exited, exited_host) = adopt_test_host(None).await;
        exited_host.exit(0);
        let mut status = exited.subscribe();
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while !matches!(exited.evidence(), HostEvidence::Owned { dead: true, .. }) {
                status.changed().await.expect("the runtime runs");
            }
        })
        .await
        .expect("premise: the stand-in's exit is processed");
        let cell = host_tab_cell(vec![
            driven("c", 30, &running),
            driven("b", 10, &exited),
            placeholder("unknown", u64::MAX),
            placeholder("d", 20),
            placeholder("a", 10),
        ]);
        let ids = |tabs: Vec<TabInfo>| tabs.into_iter().map(|tab| tab.id).collect::<Vec<_>>();
        assert_eq!(
            ids(listed_host_tabs(&cell, false)),
            vec!["a", "d", "c", "unknown"]
        );
        assert_eq!(
            ids(listed_host_tabs(&cell, true)),
            vec!["a", "b", "d", "c", "unknown"]
        );
        assert_eq!(reap_due_host_tabs(&cell), vec!["b"]);
        assert_eq!(
            find_host_tab(&cell, "d").map(|tab| tab.created_ns),
            Some(20)
        );
        assert!(find_host_tab(&cell, "z").is_none());

        mark_end_failed(&cell, &running, false);
        assert_eq!(
            reap_due_host_tabs(&cell),
            vec!["b"],
            "a failed close waits for its retry time"
        );
        for tab in cell.lock().unwrap().iter_mut() {
            if tab.tab_id == "c" {
                tab.retry_at = Some(tokio::time::Instant::now());
            }
        }
        assert_eq!(reap_due_host_tabs(&cell), vec!["b", "c"]);
        assert_eq!(
            ids(listed_host_tabs(&cell, false)),
            vec!["a", "d", "c", "unknown"]
        );

        // A close that confirmed "c"'s host ended, though its runtime still
        // reads it running, hides it at once; it stays findable, waits for
        // its next retry, and a later close that confirmed nothing does not
        // bring it back.
        assert!(
            matches!(running.evidence(), HostEvidence::Owned { dead: false, .. }),
            "premise: the runtime still reads the host running"
        );
        assert!(
            mark_end_failed(&cell, &running, true),
            "the mark is what hid the tab"
        );
        assert_eq!(
            ids(listed_host_tabs(&cell, false)),
            vec!["a", "d", "unknown"]
        );
        assert_eq!(
            ids(listed_host_tabs(&cell, true)),
            vec!["a", "b", "d", "c", "unknown"]
        );
        assert!(
            find_host_tab(&cell, "c").is_some(),
            "Close and the reap still find it"
        );
        assert_eq!(
            reap_due_host_tabs(&cell),
            vec!["b"],
            "the hidden tab waits for its next retry time"
        );
        assert!(
            !mark_end_failed(&cell, &running, false),
            "a tab already hidden is not hidden again"
        );
        assert_eq!(
            ids(listed_host_tabs(&cell, false)),
            vec!["a", "d", "unknown"]
        );
    }

    /// A failed end's retry waits 1 s, doubling, at most a minute.
    ///
    /// Why: an end that keeps failing would otherwise be retried on every
    /// reap pass, holding its session's lifecycle claim and a reap permit
    /// almost continuously. Spec: after failure 1 the wait is 1 s, after 2
    /// it is 2 s, after 3 it is 4 s, and from failure 7 on it is 60 s.
    #[test]
    fn a_failed_ends_retry_backs_off_to_a_minute() {
        let secs = |failures| retry_delay(failures).as_secs();
        assert_eq!([1, 2, 3, 6, 7, 40].map(secs), [1, 2, 4, 32, 60, 60]);
    }

    /// A hidden tab still holds its number until cleanup finishes. A
    /// version 1 tab holds only its displayed number. Reusing either one
    /// would give a notice or the strip two tabs with the same name.
    /// With the last tab removed the session starts again at 1.
    #[farhelm_testtrace::test]
    async fn a_new_tab_numbers_past_hidden_and_displayed_tabs() {
        let mut hidden = placeholder("hidden", 1);
        hidden.number = NonZeroU32::new(7);
        hidden.host_ended = true;
        let cell = host_tab_cell(vec![hidden, placeholder("legacy", 2)]);
        let listed = listed_host_tabs(&cell, false);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "legacy");
        assert_eq!(listed[0].number, None);
        assert_eq!(next_tab_number(&cell), NonZeroU32::new(8));
        cell.lock().unwrap()[0].number = Some(NonZeroU32::MAX);
        assert_eq!(next_tab_number(&cell), None, "never wrap back to zero");
        cell.lock().unwrap().remove(0);
        assert_eq!(next_tab_number(&cell), NonZeroU32::new(2));
        cell.lock().unwrap().clear();
        assert_eq!(next_tab_number(&cell), NonZeroU32::new(1));
    }

    /// A new tab's stamp is past every stamp already in the session, even
    /// when the clock reads earlier.
    ///
    /// Why: the stamp is the tab strip's order, kept in the tag for the
    /// host's life; a clock stepped backwards between two opens would
    /// otherwise list the later tab first, for good. Spec: with a tab
    /// stamped far in the future, the next stamp is one past it; an unknown
    /// stamp is not counted; with no tabs, the stamp is now.
    #[farhelm_testtrace::test]
    async fn a_new_tab_is_stamped_after_the_sessions_newest() {
        let future = crate::hosts::tag::creation_stamp() + 3_600_000_000_000;
        let cell = host_tab_cell(vec![placeholder("x", future), placeholder("y", u64::MAX)]);
        assert_eq!(next_creation_stamp(&cell), future + 1);
        let before = crate::hosts::tag::creation_stamp();
        let stamp = next_creation_stamp(&host_tab_cell(Vec::new()));
        assert!(stamp >= before && stamp <= crate::hosts::tag::creation_stamp());
    }
}
